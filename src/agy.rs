use crate::config::{expand_path, Provider};
use crate::errors::{AcsError, ConfigError, ImportError};
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

const TOKEN_FILE: &str = "antigravity-oauth-token";

pub fn token_path(home: &str) -> Result<PathBuf, AcsError> {
    Ok(PathBuf::from(expand_path(home)?).join(TOKEN_FILE))
}

pub fn apply_provider(home: &str, provider: &Provider) -> Result<(), AcsError> {
    let path = token_path(home)?;
    let token = provider
        .get("token")
        .ok_or_else(|| ConfigError::parse(&path, "account is missing required field: token"))?;
    let email = provider.get("id_token_email").ok_or_else(|| {
        ConfigError::parse(&path, "account is missing required field: id_token_email")
    })?;
    let auth_method = provider.get("auth_method").unwrap_or("consumer");

    let token = crate::keyring::decode_api_key(token).unwrap_or_else(|e| {
        eprintln!(
            "Warning: failed to read token from keyring: {}. Using value as-is.",
            e
        );
        token.to_string()
    });

    let mut value = Map::new();
    value.insert(
        "auth_method".to_string(),
        Value::String(auth_method.to_string()),
    );
    value.insert(
        "id_token_email".to_string(),
        Value::String(email.to_string()),
    );
    value.insert("token".to_string(), Value::String(token));

    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ConfigError::dir_create(parent, e))?;
    }
    let content = serde_json::to_string_pretty(&Value::Object(value))
        .map_err(|e| ConfigError::serialize(e.to_string()))?;
    std::fs::write(&path, content).map_err(|e| ConfigError::save(&path, e))?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut permissions = std::fs::metadata(&path)
            .map_err(|e| ConfigError::permissions(&path, e))?
            .permissions();
        permissions.set_mode(0o600);
        std::fs::set_permissions(&path, permissions)
            .map_err(|e| ConfigError::permissions(&path, e))?;
    }
    Ok(())
}

pub fn parse_native(dir: &Path) -> Result<Option<Provider>, AcsError> {
    let path = dir.join(TOKEN_FILE);
    if !path.exists() {
        return Ok(None);
    }
    let content = std::fs::read_to_string(&path).map_err(|e| ImportError::read(&path, e))?;
    let value: Value =
        serde_json::from_str(&content).map_err(|e| ImportError::parse(&path, e.to_string()))?;
    let object = value
        .as_object()
        .ok_or_else(|| ImportError::parse(&path, "credential file is not a JSON object"))?;

    let mut fields = std::collections::HashMap::new();
    for key in ["auth_method", "id_token_email", "token"] {
        if let Some(value) = object.get(key).and_then(Value::as_str) {
            if !value.is_empty() {
                fields.insert(key.to_string(), value.to_string());
            }
        }
    }
    if fields.contains_key("id_token_email") && fields.contains_key("token") {
        Ok(Some(Provider {
            fields,
            ..Default::default()
        }))
    } else {
        Ok(None)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::env;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn home_lock() -> std::sync::MutexGuard<'static, ()> {
        crate::HOME_MUTEX.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn setup_home() -> std::path::PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = env::temp_dir().join(format!("acs_agy_test_{id}"));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn provider(token: &str, email: &str) -> Provider {
        Provider {
            fields: [
                ("auth_method".to_string(), "consumer".to_string()),
                ("id_token_email".to_string(), email.to_string()),
                ("token".to_string(), token.to_string()),
            ]
            .into(),
            fallback_urls: vec![],
        }
    }

    #[test]
    fn test_apply_provider_writes_native_token_fields() {
        let dir = setup_home();
        let _guard = home_lock();
        env::set_var("HOME", &dir);

        apply_provider(
            "~/.gemini/antigravity-cli",
            &provider("token-a", "a@example.com"),
        )
        .unwrap();
        let content =
            fs::read_to_string(dir.join(".gemini/antigravity-cli/antigravity-oauth-token"))
                .unwrap();
        let value: Value = serde_json::from_str(&content).unwrap();
        assert_eq!(value["auth_method"], "consumer");
        assert_eq!(value["id_token_email"], "a@example.com");
        assert_eq!(value["token"], "token-a");
        assert_eq!(value.as_object().unwrap().len(), 3);
    }

    #[test]
    fn test_parse_native_requires_email_and_token() {
        let dir = setup_home();
        fs::write(
            dir.join("antigravity-oauth-token"),
            r#"{"auth_method":"consumer","id_token_email":"a@example.com"}"#,
        )
        .unwrap();
        assert!(parse_native(&dir).unwrap().is_none());
    }
}
