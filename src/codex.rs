use crate::clear::ClearTarget;
use crate::errors::{AcsError, ConfigError};
use std::path::PathBuf;
use toml::Value;

use crate::config::{expand_path, Provider};
const CLEAR_CONTENT_DIRS: &[&str] = &[
    "sessions",
    "shell_snapshots",
    "tmp",
    "archived_sessions",
    ".sandbox",
    ".tmp",
];

pub fn config_path(home: &str) -> Result<PathBuf, AcsError> {
    Ok(PathBuf::from(expand_path(home)?).join("config.toml"))
}

pub fn read_config(home: &str) -> Result<Value, AcsError> {
    let path = config_path(home)?;
    if !path.exists() {
        return Ok(Value::Table(toml::Table::new()));
    }
    let content = std::fs::read_to_string(&path).map_err(|e| ConfigError::load(&path, e))?;
    let value: Value =
        toml::from_str(&content).map_err(|e| ConfigError::parse(&path, e.to_string()))?;
    Ok(value)
}

pub fn write_config(home: &str, value: &Value) -> Result<(), AcsError> {
    let path = config_path(home)?;
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| ConfigError::dir_create(parent, e))?;
    }
    let content =
        toml::to_string_pretty(value).map_err(|e| ConfigError::serialize(e.to_string()))?;
    std::fs::write(&path, content).map_err(|e| ConfigError::save(&path, e))?;
    Ok(())
}

pub fn apply_provider(home: &str, provider: &Provider) -> Result<(), AcsError> {
    let path = config_path(home)?;
    let context_window = provider
        .get("model_context_window")
        .map(|value| parse_positive_limit("model_context_window", value, &path))
        .transpose()?;
    let auto_compact_limit = provider
        .get("model_auto_compact_token_limit")
        .map(|value| parse_positive_limit("model_auto_compact_token_limit", value, &path))
        .transpose()?;
    if let (Some(auto_compact_limit), Some(context_window)) = (auto_compact_limit, context_window) {
        if auto_compact_limit >= context_window {
            return Err(ConfigError::parse(
                &path,
                "model_auto_compact_token_limit must be less than model_context_window",
            )
            .into());
        }
    }
    let mut value = read_config(home)?;
    let table = value
        .as_table_mut()
        .ok_or_else(|| ConfigError::parse(&path, "config.toml is not a TOML table"))?;

    // Clear stale top-level fields. Provider transport and bearer credentials
    // live in [model_providers.name].
    for key in &[
        "model",
        "model_provider",
        "model_reasoning_effort",
        "model_reasoning_summary",
        "model_verbosity",
        "model_context_window",
        "model_auto_compact_token_limit",
        "model_auto_compact_token_limit_scope",
        "base_url",
    ] {
        table.remove(*key);
    }

    // Top-level model selection and context fields.
    let key_map = [
        ("model", false),
        ("model_provider", false),
        ("model_reasoning_effort", false),
    ];
    for &(toml_key, is_bool) in &key_map {
        if let Some(val) = provider.fields.get(toml_key) {
            if !val.is_empty() {
                if is_bool {
                    table.insert(toml_key.to_string(), Value::Boolean(val == "true"));
                } else {
                    table.insert(toml_key.to_string(), Value::String(val.clone()));
                }
            }
        }
    }
    for key in [
        "model_reasoning_summary",
        "model_verbosity",
        "model_auto_compact_token_limit_scope",
    ] {
        if let Some(value) = provider.get(key).filter(|value| !value.is_empty()) {
            table.insert(key.to_string(), Value::String(value.to_string()));
        }
    }
    if let Some(value) = context_window {
        table.insert("model_context_window".to_string(), Value::Integer(value));
    }
    if let Some(value) = auto_compact_limit {
        table.insert(
            "model_auto_compact_token_limit".to_string(),
            Value::Integer(value),
        );
    }

    // [model_providers.<name>] section.
    let base_url = provider.get("base_url").ok_or_else(|| {
        ConfigError::parse(config_path(home).unwrap_or_default(), "provider missing required field: base_url")
    })?;
    let provider_name = provider
        .get("model_provider")
        .filter(|s| !s.is_empty())
        .ok_or_else(|| {
            ConfigError::parse(config_path(home).unwrap_or_default(), "provider missing required field: model_provider")
        })?;
    let wire_api = provider.get("wire_api");

    let mp = table
        .entry("model_providers".to_string())
        .or_insert_with(|| Value::Table(toml::Table::new()));
    let mp_table = mp.as_table_mut()
        .ok_or_else(|| ConfigError::parse(config_path(home).unwrap_or_default(), "model_providers is not a TOML table"))?;
    let provider_entry = mp_table
        .entry(provider_name.to_string())
        .or_insert_with(|| Value::Table(toml::Table::new()));
    let pt = provider_entry.as_table_mut()
        .ok_or_else(|| ConfigError::parse(config_path(home).unwrap_or_default(), "model_providers entry is not a TOML table"))?;
    pt.insert("name".to_string(), Value::String(provider_name.to_string()));
    pt.insert("base_url".to_string(), Value::String(base_url.to_string()));
    for key in ["requires_openai_auth", "auth", "env_key", "experimental_bearer_token", "http_headers"] {
        pt.remove(key);
    }
    if let Some(w) = wire_api {
        if !w.is_empty() {
            pt.insert("wire_api".to_string(), Value::String(w.to_string()));
        }
    }
    if let Some(token) = provider.get("experimental_bearer_token") {
        let token = crate::keyring::decode_api_key(token).unwrap_or_else(|e| {
            eprintln!("Warning: failed to read bearer token from keyring: {}. Using value as-is.", e);
            token.to_string()
        });
        pt.insert("experimental_bearer_token".to_string(), Value::String(token));
    }
    if let Some(headers) = provider.get("http_headers") {
        let json: serde_json::Value = serde_json::from_str(headers)
            .map_err(|e| ConfigError::parse(&path, format!("http_headers must be a JSON object: {e}")))?;
        let object = json.as_object().ok_or_else(|| {
            ConfigError::parse(&path, "http_headers must be a JSON object with string values")
        })?;
        let mut table_headers = toml::Table::new();
        for (key, value) in object {
            let value = value.as_str().ok_or_else(|| {
                ConfigError::parse(&path, "http_headers must be a JSON object with string values")
            })?;
            table_headers.insert(key.clone(), Value::String(value.to_string()));
        }
        pt.insert("http_headers".to_string(), Value::Table(table_headers));
    }

    let features = table
        .entry("features".to_string())
        .or_insert_with(|| Value::Table(toml::Table::new()));
    let features = features
        .as_table_mut()
        .ok_or_else(|| ConfigError::parse(&path, "features is not a TOML table"))?;
    for key in ["api_key_model_discovery", "image_generation", "goals"] {
        features.insert(key.to_string(), Value::Boolean(true));
    }

    write_config(home, &value)
}

fn parse_positive_limit(key: &str, value: &str, path: &std::path::Path) -> Result<i64, AcsError> {
    let parsed = value
        .parse::<i64>()
        .map_err(|_| ConfigError::parse(path, format!("{key} must be a positive integer")))?;
    if parsed <= 0 {
        return Err(ConfigError::parse(path, format!("{key} must be a positive integer")).into());
    }
    Ok(parsed)
}

pub fn clear_targets(home: &str) -> Vec<ClearTarget> {
    let tool_home = match expand_path(home) {
        Ok(path) => PathBuf::from(path),
        Err(_) => return vec![],
    };
    let mut targets = vec![ClearTarget::file_or_dir(tool_home.join("history.jsonl"))];

    targets.extend(
        CLEAR_CONTENT_DIRS
            .iter()
            .map(|name| ClearTarget::dir_contents(tool_home.join(name))),
    );

    targets
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::clear;
    use std::env;
    use std::fs;
    use std::sync::atomic::{AtomicU64, Ordering};

    static TEST_COUNTER: AtomicU64 = AtomicU64::new(0);

    fn home_lock() -> std::sync::MutexGuard<'static, ()> {
        crate::HOME_MUTEX.lock().unwrap_or_else(|e| e.into_inner())
    }

    fn setup_temp_home() -> PathBuf {
        let id = TEST_COUNTER.fetch_add(1, Ordering::SeqCst);
        let dir = env::temp_dir().join(format!("acp_codex_test_{}", id));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    fn make_provider(fields: std::collections::HashMap<String, String>) -> Provider {
        Provider { fields, fallback_urls: vec![] }
    }

    #[test]
    fn test_read_config_missing_returns_empty_table() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());
        let value = read_config("~/.codex").unwrap();
        assert!(value.is_table());
        assert!(value.as_table().unwrap().is_empty());
    }

    #[test]
    fn test_write_read_roundtrip_preserves_all_fields() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        let toml_val: toml::Value = toml::from_str(
            r#"
model_provider = "openai"
base_url = "https://api.openai.com/v1"
requires_openai_auth = true
experimental_bearer_token = "sk-old-key"
model = "gpt-4"
"#,
        )
        .unwrap();
        write_config("~/.codex", &toml_val).unwrap();

        let loaded = read_config("~/.codex").unwrap();
        assert_eq!(loaded["model_provider"].as_str().unwrap(), "openai");
        assert_eq!(
            loaded["base_url"].as_str().unwrap(),
            "https://api.openai.com/v1"
        );
        assert!(loaded["requires_openai_auth"].as_bool().unwrap());
        assert_eq!(loaded["experimental_bearer_token"].as_str().unwrap(), "sk-old-key");
        assert_eq!(loaded["model"].as_str().unwrap(), "gpt-4");
    }

    #[test]
    fn test_apply_provider_updates_core_fields() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        let toml_val: toml::Value = toml::from_str("").unwrap();
        write_config("~/.codex", &toml_val).unwrap();

        let provider = make_provider({
            let mut f = std::collections::HashMap::new();
            f.insert(
                "base_url".to_string(),
                "https://custom.api.com/v1".to_string(),
            );
            f.insert("experimental_bearer_token".to_string(), "sk-custom-key".to_string());
            f.insert("http_headers".to_string(), r#"{"X-API-Key":"header-key"}"#.to_string());
            f.insert("model_provider".to_string(), "custom-provider".to_string());
            f.insert("requires_openai_auth".to_string(), "true".to_string());
            f
        });
        apply_provider("~/.codex", &provider).unwrap();

        let loaded = read_config("~/.codex").unwrap();
        // Top-level fields
        assert_eq!(
            loaded["model_provider"].as_str().unwrap(),
            "custom-provider"
        );
        // base_url, requires_openai_auth only in [model_providers.custom-provider]
        assert!(loaded.get("base_url").is_none());
        assert!(loaded.get("requires_openai_auth").is_none());
        assert!(loaded.get("experimental_bearer_token").is_none());
        let mp = &loaded["model_providers"]["custom-provider"];
        assert_eq!(
            mp["base_url"].as_str().unwrap(),
            "https://custom.api.com/v1"
        );
        assert_eq!(mp["experimental_bearer_token"].as_str(), Some("sk-custom-key"));
        assert_eq!(mp["http_headers"]["X-API-Key"].as_str(), Some("header-key"));
        assert!(loaded["features"]["api_key_model_discovery"].as_bool().unwrap());
        assert!(loaded["features"]["image_generation"].as_bool().unwrap());
        assert!(loaded["features"]["goals"].as_bool().unwrap());
        assert!(!home_dir.join("auth.json").exists());
    }

    #[test]
    fn test_apply_provider_preserves_existing_model_providers_section() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        let toml_val: toml::Value = toml::from_str(
            r#"
[model_providers]
[model_providers.rightcode]
name = "rightcode"
base_url = "https://rightcode.example.com"
requires_openai_auth = true
"#,
        )
        .unwrap();
        write_config("~/.codex", &toml_val).unwrap();

        let provider = make_provider({
            let mut f = std::collections::HashMap::new();
            f.insert("base_url".to_string(), "https://new.api.com/v1".to_string());
            f.insert("experimental_bearer_token".to_string(), "sk-new".to_string());
            f.insert("model_provider".to_string(), "new-provider".to_string());
            f.insert("requires_openai_auth".to_string(), "true".to_string());
            f
        });
        apply_provider("~/.codex", &provider).unwrap();

        let loaded = read_config("~/.codex").unwrap();
        // Top-level model_provider set
        assert_eq!(loaded["model_provider"].as_str().unwrap(), "new-provider");
        // No top-level base_url, requires_openai_auth
        assert!(loaded.get("base_url").is_none());
        // Existing model_providers section preserved
        let mp = &loaded["model_providers"];
        assert!(mp.get("rightcode").is_some());
        assert_eq!(mp["rightcode"]["name"].as_str().unwrap(), "rightcode");
        // New provider in model_providers section
        assert!(mp.get("new-provider").is_some());
        assert_eq!(
            mp["new-provider"]["base_url"].as_str().unwrap(),
            "https://new.api.com/v1"
        );
    }

    #[test]
    fn test_apply_provider_with_model_reasoning_effort() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        let toml_val: toml::Value = toml::from_str("").unwrap();
        write_config("~/.codex", &toml_val).unwrap();

        let provider = make_provider({
            let mut f = std::collections::HashMap::new();
            f.insert(
                "base_url".to_string(),
                "https://api.example.com".to_string(),
            );
            f.insert("experimental_bearer_token".to_string(), "sk-key".to_string());
            f.insert("model_provider".to_string(), "p".to_string());
            f.insert("model_reasoning_effort".to_string(), "high".to_string());
            f.insert("requires_openai_auth".to_string(), "true".to_string());
            f
        });
        apply_provider("~/.codex", &provider).unwrap();

        let loaded = read_config("~/.codex").unwrap();
        assert_eq!(loaded["model_reasoning_effort"].as_str().unwrap(), "high");
    }

    #[test]
    fn test_apply_provider_leaves_context_limits_unset_for_legacy_provider() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        write_config("~/.codex", &toml::Value::Table(toml::Table::new())).unwrap();
        let provider = make_provider({
            let mut f = std::collections::HashMap::new();
            f.insert("base_url".to_string(), "https://api.example.com".to_string());
            f.insert("model_provider".to_string(), "p".to_string());
            f
        });
        apply_provider("~/.codex", &provider).unwrap();

        let loaded = read_config("~/.codex").unwrap();
        assert!(loaded.get("model_context_window").is_none());
        assert!(loaded.get("model_auto_compact_token_limit").is_none());
    }

    #[test]
    fn test_apply_provider_rejects_invalid_context_limits() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        let provider = make_provider({
            let mut f = std::collections::HashMap::new();
            f.insert("base_url".to_string(), "https://api.example.com".to_string());
            f.insert("model_provider".to_string(), "p".to_string());
            f.insert("model_context_window".to_string(), "900000".to_string());
            f.insert("model_auto_compact_token_limit".to_string(), "900000".to_string());
            f
        });

        assert!(apply_provider("~/.codex", &provider).is_err());
    }

    #[test]
    fn test_apply_provider_sets_model_from_provider() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        let toml_val: toml::Value = toml::from_str("").unwrap();
        write_config("~/.codex", &toml_val).unwrap();

        let provider = make_provider({
            let mut f = std::collections::HashMap::new();
            f.insert(
                "base_url".to_string(),
                "https://api.example.com".to_string(),
            );
            f.insert("experimental_bearer_token".to_string(), "sk-key".to_string());
            f.insert("model".to_string(), "gpt-5.5".to_string());
            f.insert("model_provider".to_string(), "p".to_string());
            f.insert("requires_openai_auth".to_string(), "true".to_string());
            f
        });
        apply_provider("~/.codex", &provider).unwrap();

        let loaded = read_config("~/.codex").unwrap();
        assert_eq!(loaded["model"].as_str().unwrap(), "gpt-5.5");
    }

    #[test]
    fn test_config_path_expands_home() {
        let dir = setup_temp_home();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());
        let path = config_path("~/.codex").unwrap();
        assert!(path.to_str().unwrap().starts_with(dir.to_str().unwrap()));
        assert!(path.to_str().unwrap().ends_with(".codex/config.toml"));
    }

    #[test]
    fn test_clear_state_removes_codex_sessions_and_cache() {
        let dir = setup_temp_home();
        let home_dir = dir.join(".codex");
        fs::create_dir_all(&home_dir).unwrap();
        let _guard = home_lock();
        env::set_var("HOME", dir.to_str().unwrap());

        fs::write(home_dir.join("config.toml"), "model = \"gpt-5\"\n").unwrap();
        fs::write(home_dir.join("history.jsonl"), "history").unwrap();
        fs::write(home_dir.join("keep.txt"), "keep").unwrap();

        for name in CLEAR_CONTENT_DIRS.iter().copied() {
            let target = home_dir.join(name);
            fs::create_dir_all(target.join("nested")).unwrap();
            fs::write(target.join("entry.txt"), "entry").unwrap();
            fs::write(target.join("nested").join("entry.txt"), "nested").unwrap();
        }

        let targets = clear_targets("~/.codex");
        let stats = clear::clear_targets(&targets).unwrap();

        assert_eq!(stats.removed, 13);
        assert!(home_dir.join("config.toml").exists());
        assert!(!home_dir.join("history.jsonl").exists());
        assert!(home_dir.join("keep.txt").exists());
        for name in CLEAR_CONTENT_DIRS.iter().copied() {
            let target = home_dir.join(name);
            assert!(target.exists());
            assert!(fs::read_dir(target).unwrap().next().is_none());
        }
    }
}
