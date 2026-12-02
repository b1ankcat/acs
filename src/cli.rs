use clap::{Args, Parser, Subcommand};

#[derive(Parser)]
#[command(name = "acs", version, about = "AI CLI Switch — switch between Claude Code, Codex CLI, and agy accounts")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[derive(Subcommand)]
pub enum Command {
    /// Manage Claude Code configuration
    Claude { #[command(subcommand)] action: ClaudeAction },
    /// Manage Codex CLI configuration
    Codex  { #[command(subcommand)] action: CodexAction  },
    /// Manage agy account configuration
    Agy { #[command(subcommand)] action: AgyAction },
    /// Show current active configuration for all tools
    Status,
    /// Import providers from a TOML config file
    Import { path: String, #[arg(long)] force: bool },
    /// Export current configuration to a TOML file
    Export { path: String },
}

// ── Per-tool field args ────────────────────────────────────────────────────

#[derive(Args, Clone, Default)]
pub struct ClaudeArgs {
    /// ANTHROPIC_BASE_URL
    #[arg(long)] pub base_url: Option<String>,
    /// ANTHROPIC_API_KEY
    #[arg(long)] pub api_key: Option<String>,
    /// ANTHROPIC_AUTH_TOKEN
    #[arg(long)] pub auth_token: Option<String>,
    /// ANTHROPIC_MODEL
    #[arg(long)] pub model: Option<String>,
    /// ANTHROPIC_DEFAULT_MODEL
    #[arg(long)] pub default_model: Option<String>,
    /// CLAUDE_CODE_SUBAGENT_MODEL
    #[arg(long)] pub subagent_model: Option<String>,
    /// CLAUDE_CODE_SUBAGENT_MODEL_FORCE
    #[arg(long)] pub subagent_model_force: Option<String>,
    /// CLAUDE_CODE_MAX_CONTEXT_TOKENS
    #[arg(long)] pub max_context_tokens: Option<String>,
    /// ANTHROPIC_DEFAULT_HAIKU_MODEL
    #[arg(long)] pub haiku_model: Option<String>,
    /// ANTHROPIC_DEFAULT_SONNET_MODEL
    #[arg(long)] pub sonnet_model: Option<String>,
    /// ANTHROPIC_DEFAULT_OPUS_MODEL
    #[arg(long)] pub opus_model: Option<String>,
    /// Add a fallback URL (repeatable)
    #[arg(long, value_name = "URL")] pub add_fallback_url: Vec<String>,
    /// Remove a fallback URL (repeatable)
    #[arg(long, value_name = "URL")] pub remove_fallback_url: Vec<String>,
    /// Store API key in system keyring
    #[arg(long)] pub use_keyring: bool,
    /// Store API key in plaintext (skip keyring)
    #[arg(long)] pub no_keyring: bool,
}

#[derive(Args, Clone, Default)]
pub struct CodexArgs {
    /// base_url
    #[arg(long)] pub base_url: Option<String>,
    /// experimental_bearer_token
    #[arg(long)] pub experimental_bearer_token: Option<String>,
    /// http_headers as a JSON object with string values
    #[arg(long)] pub http_headers: Option<String>,
    /// model
    #[arg(long)] pub model: Option<String>,
    /// model_reasoning_effort
    #[arg(long)] pub reasoning_effort: Option<String>,
    /// model_reasoning_summary
    #[arg(long)] pub reasoning_summary: Option<String>,
    /// model_verbosity
    #[arg(long)] pub verbosity: Option<String>,
    /// model_context_window
    #[arg(long)] pub model_context_window: Option<String>,
    /// model_auto_compact_token_limit
    #[arg(long)] pub model_auto_compact_token_limit: Option<String>,
    /// model_auto_compact_token_limit_scope
    #[arg(long)] pub model_auto_compact_token_limit_scope: Option<String>,
    /// Add a fallback URL (repeatable)
    #[arg(long, value_name = "URL")] pub add_fallback_url: Vec<String>,
    /// Remove a fallback URL (repeatable)
    #[arg(long, value_name = "URL")] pub remove_fallback_url: Vec<String>,
    /// Store API key in system keyring
    #[arg(long)] pub use_keyring: bool,
    /// Store API key in plaintext (skip keyring)
    #[arg(long)] pub no_keyring: bool,
}

#[derive(Args, Clone, Default)]
pub struct AgyArgs {
    /// auth_method in antigravity-oauth-token
    #[arg(long)] pub auth_method: Option<String>,
    /// id_token_email in antigravity-oauth-token
    #[arg(long)] pub id_token_email: Option<String>,
    /// OAuth token in antigravity-oauth-token
    #[arg(long)] pub token: Option<String>,
    /// Store the token in the system keyring
    #[arg(long)] pub use_keyring: bool,
    /// Store the token in plaintext
    #[arg(long)] pub no_keyring: bool,
}

// ── Unified ProviderArgs for main.rs → HashMap conversion ─────────────────

pub struct ProviderArgs {
    pub base_url: Option<String>,
    pub api_key: Option<String>,
    pub experimental_bearer_token: Option<String>,
    pub http_headers: Option<String>,
    pub auth_token: Option<String>,
    pub model: Option<String>,
    pub default_model: Option<String>,
    pub subagent_model: Option<String>,
    pub subagent_model_force: Option<String>,
    pub max_context_tokens: Option<String>,
    pub haiku_model: Option<String>,
    pub sonnet_model: Option<String>,
    pub opus_model: Option<String>,
    pub reasoning_effort: Option<String>,
    pub reasoning_summary: Option<String>,
    pub verbosity: Option<String>,
    pub model_context_window: Option<String>,
    pub model_auto_compact_token_limit: Option<String>,
    pub model_auto_compact_token_limit_scope: Option<String>,
    pub auth_method: Option<String>,
    pub id_token_email: Option<String>,
    pub token: Option<String>,
    pub add_fallback_url: Vec<String>,
    pub remove_fallback_url: Vec<String>,
    pub use_keyring: bool,
    pub no_keyring: bool,
}

impl From<ClaudeArgs> for ProviderArgs {
    fn from(a: ClaudeArgs) -> Self {
        Self { base_url: a.base_url, api_key: a.api_key, experimental_bearer_token: None, http_headers: None, auth_token: a.auth_token, model: a.model, default_model: a.default_model, subagent_model: a.subagent_model,
               subagent_model_force: a.subagent_model_force, max_context_tokens: a.max_context_tokens,
               haiku_model: a.haiku_model, sonnet_model: a.sonnet_model,
               opus_model: a.opus_model, reasoning_effort: None, reasoning_summary: None, verbosity: None, model_context_window: None, model_auto_compact_token_limit: None, model_auto_compact_token_limit_scope: None,
               auth_method: None, id_token_email: None, token: None,
               add_fallback_url: a.add_fallback_url, remove_fallback_url: a.remove_fallback_url,
               use_keyring: a.use_keyring, no_keyring: a.no_keyring }
    }
}
impl From<CodexArgs> for ProviderArgs {
    fn from(a: CodexArgs) -> Self {
        Self { base_url: a.base_url, api_key: None, experimental_bearer_token: a.experimental_bearer_token, http_headers: a.http_headers, auth_token: None, model: a.model, default_model: None,
               reasoning_effort: a.reasoning_effort, reasoning_summary: a.reasoning_summary, verbosity: a.verbosity, model_context_window: a.model_context_window, model_auto_compact_token_limit: a.model_auto_compact_token_limit, model_auto_compact_token_limit_scope: a.model_auto_compact_token_limit_scope,
               subagent_model: None, subagent_model_force: None, max_context_tokens: None,
               haiku_model: None, sonnet_model: None, opus_model: None,
               auth_method: None, id_token_email: None, token: None,
               add_fallback_url: a.add_fallback_url, remove_fallback_url: a.remove_fallback_url,
               use_keyring: a.use_keyring, no_keyring: a.no_keyring }
    }
}
impl From<AgyArgs> for ProviderArgs {
    fn from(a: AgyArgs) -> Self {
        Self { base_url: None, api_key: None, experimental_bearer_token: None, http_headers: None, auth_token: None, model: None, default_model: None,
               haiku_model: None, sonnet_model: None, opus_model: None, reasoning_effort: None,
               reasoning_summary: None, verbosity: None, model_context_window: None, model_auto_compact_token_limit: None, model_auto_compact_token_limit_scope: None, subagent_model: None, subagent_model_force: None, max_context_tokens: None,
               auth_method: a.auth_method, id_token_email: a.id_token_email, token: a.token,
               add_fallback_url: vec![], remove_fallback_url: vec![],
               use_keyring: a.use_keyring, no_keyring: a.no_keyring }
    }
}

// ── Action enums ───────────────────────────────────────────────────────────

#[derive(Subcommand)]
pub enum ClaudeAction {
    /// List all configured providers
    List,
    /// Switch to a provider (interactive, or pass provider name directly)
    Use    { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Add a new provider (interactive, or pass all fields as arguments)
    Add    { #[arg(long, help="Provider name")] name: Option<String>, #[command(flatten)] fields: ClaudeArgs, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Remove a provider (interactive, or pass provider name directly)
    Remove { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Edit configuration for a provider (interactive, or pass fields as arguments)
    #[command(override_usage = "acs claude config [PROVIDER] [OPTIONS]")]
    Config { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(long, help="~/.claude home directory")] home: Option<String>, #[command(flatten)] fields: ClaudeArgs, #[arg(long, help="Rename this provider")] rename: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Clear local sessions, history, and cache files
    Clear  { #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Test all URLs for the active provider and select one interactively
    Test,
}

#[derive(Subcommand)]
pub enum CodexAction {
    /// List all configured providers
    List,
    /// Switch to a provider (interactive, or pass provider name directly)
    Use    { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Add a new provider (interactive, or pass all fields as arguments)
    Add    { #[arg(long, help="Provider name")] name: Option<String>, #[command(flatten)] fields: CodexArgs, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Remove a provider (interactive, or pass provider name directly)
    Remove { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Edit configuration for a provider (interactive, or pass fields as arguments)
    #[command(override_usage = "acs codex config [PROVIDER] [OPTIONS]")]
    Config { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(long, help="~/.codex home directory")] home: Option<String>, #[command(flatten)] fields: CodexArgs, #[arg(long, help="Rename this provider")] rename: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Clear local sessions, history, and cache files
    Clear  { #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Test all URLs for the active provider and select one interactively
    Test,
}

#[derive(Subcommand)]
pub enum AgyAction {
    /// List all configured providers
    List,
    /// Switch to a provider (interactive, or pass provider name directly)
    Use    { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Add a new provider (interactive, or pass all fields as arguments)
    Add    { #[arg(long, help="Account name")] name: Option<String>, #[command(flatten)] fields: AgyArgs, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Remove a provider (interactive, or pass provider name directly)
    Remove { #[arg(value_name="PROVIDER", help="Provider name")] provider: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
    /// Edit configuration for a provider (interactive, or pass fields as arguments)
    #[command(override_usage = "acs agy config [ACCOUNT] [OPTIONS]")]
    Config { #[arg(value_name="ACCOUNT", help="Account name")] provider: Option<String>, #[arg(long, help="agy credential directory") ] home: Option<String>, #[command(flatten)] fields: AgyArgs, #[arg(long, help="Rename this account")] rename: Option<String>, #[arg(short='y', long="yes", help="Skip confirmation")] yes: bool },
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::Parser;

    #[test]
    fn test_parse_status() {
        let cli = Cli::try_parse_from(["acs", "status"]).unwrap();
        assert!(matches!(cli.command, Command::Status));
    }

    #[test]
    fn test_parse_import() {
        let cli = Cli::try_parse_from(["acs", "import", "config.toml"]).unwrap();
        assert!(matches!(cli.command, Command::Import { path, force: false } if path == "config.toml"));
    }

    #[test]
    fn test_parse_import_force() {
        let cli = Cli::try_parse_from(["acs", "import", "config.toml", "--force"]).unwrap();
        assert!(matches!(cli.command, Command::Import { path, force: true } if path == "config.toml"));
    }

    #[test]
    fn test_parse_export() {
        let cli = Cli::try_parse_from(["acs", "export", "out.toml"]).unwrap();
        assert!(matches!(cli.command, Command::Export { path } if path == "out.toml"));
    }

    #[test]
    fn test_parse_claude_list() {
        let cli = Cli::try_parse_from(["acs", "claude", "list"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::List }));
    }

    #[test]
    fn test_parse_claude_use_direct() {
        let cli = Cli::try_parse_from(["acs", "claude", "use", "my-prov"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Use { provider: Some(ref p), .. } } if p == "my-prov"));
    }

    #[test]
    fn test_parse_claude_add_noninteractive() {
        let cli = Cli::try_parse_from(["acs", "claude", "add", "--name", "prod", "--base-url", "https://api.anthropic.com", "--api-key", "sk", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Add { yes: true, .. } }));
    }

    #[test]
    fn test_parse_claude_config_noninteractive() {
        let cli = Cli::try_parse_from(["acs", "claude", "config", "my-prov", "--model", "claude-opus-4-8", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Config { yes: true, .. } }));
    }

    #[test]
    fn test_parse_claude_config_rename() {
        let cli = Cli::try_parse_from(["acs", "claude", "config", "old", "--rename", "new", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Config { rename: Some(ref r), .. } } if r == "new"));
    }

    #[test]
    fn test_parse_claude_clear() {
        let cli = Cli::try_parse_from(["acs", "claude", "clear"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Clear { yes: false } }));
    }

    #[test]
    fn test_parse_codex_add_with_reasoning_effort() {
        let cli = Cli::try_parse_from(["acs", "codex", "add", "--name", "n", "--base-url", "https://x", "--reasoning-effort", "high", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Codex { action: CodexAction::Add { yes: true, .. } }));
    }

    #[test]
    fn test_parse_new_model_limits() {
        let cli = Cli::try_parse_from(["acs", "codex", "add", "--name", "n", "--base-url", "https://x", "--model-context-window", "123", "--model-auto-compact-token-limit", "100", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Codex { action: CodexAction::Add { .. } }));
    }

    #[test]
    fn test_parse_codex_config_model_limits() {
        let cli = Cli::try_parse_from(["acs", "codex", "config", "n", "--model-context-window", "123", "--model-auto-compact-token-limit", "100", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Codex { action: CodexAction::Config { .. } }));
    }

    #[test]
    fn test_parse_codex_provider_credentials() {
        let cli = Cli::try_parse_from([
            "acs", "codex", "add", "--name", "gateway",
            "--base-url", "https://gateway.example.com",
            "--experimental-bearer-token", "token",
            "--http-headers", r#"{"X-Key":"value"}"#,
        ])
        .unwrap();
        assert!(matches!(cli.command, Command::Codex { action: CodexAction::Add { .. } }));
    }

    #[test]
    fn test_parse_claude_subagent_model() {
        let cli = Cli::try_parse_from(["acs", "claude", "add", "--name", "n", "--base-url", "https://x", "--subagent-model", "claude-haiku", "-y"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Add { .. } }));
    }

    #[test]
    fn test_parse_agy_use() {
        let cli = Cli::try_parse_from(["acs", "agy", "use", "work"]).unwrap();
        assert!(matches!(cli.command, Command::Agy { action: AgyAction::Use { provider: Some(ref p), .. } } if p == "work"));
    }

    #[test]
    fn test_codex_no_haiku_model() {
        assert!(Cli::try_parse_from(["acs", "codex", "add", "--name", "n", "--haiku-model", "h"]).is_err());
    }

    #[test]
    fn test_parse_claude_haiku_model() {
        let cli = Cli::try_parse_from(["acs", "claude", "add", "--name", "n", "--base-url", "u", "--haiku-model", "h"]).unwrap();
        assert!(matches!(cli.command, Command::Claude { action: ClaudeAction::Add { .. } }));
    }

    #[test]
    fn test_agy_no_model_flag() {
        assert!(Cli::try_parse_from(["acs", "agy", "add", "--name", "n", "--model", "m"]).is_err());
    }
}
