# 🔀 acs — AI CLI Switch

> Switch between Claude Code, Codex CLI, and agy accounts in one command.

`acs` stores named credentials in `~/.config/acs/config.toml` and applies the
selected account to the native CLI configuration when you run `use`.

## Installation

```bash
cargo install --path .
```

## Usage

```text
acs <TOOL> <COMMAND> [OPTIONS]
```

`TOOL` is `claude`, `codex`, or `agy`.

Every tool supports `list`, `use`, `add`, `remove`, and `config`. Claude and
Codex also support `clear` and `test`. `import` and `export` operate on the
whole configuration.

### Claude and Codex

```bash
acs claude add --name work \
  --base-url https://api.anthropic.com \
  --api-key sk-ant-... -y
acs codex use work -y
```

Claude fields are `--base-url`, `--api-key`, `--auth-token`, `--model`,
`--default-model`, `--subagent-model`, `--subagent-model-force`,
`--max-context-tokens`, `--haiku-model`, `--sonnet-model`, and `--opus-model`.
Codex fields are `--base-url`, `--experimental-bearer-token`,
`--http-headers`, `--model`, `--reasoning-effort`, `--reasoning-summary`,
`--verbosity`, `--model-context-window`, `--model-auto-compact-token-limit`,
and `--model-auto-compact-token-limit-scope`.

Codex writes the bearer token and headers under
`[model_providers.<account>]` in `config.toml`. It also enables the documented
`[features]` flags `api_key_model_discovery`, `image_generation`, and `goals`.

Both tools accept repeatable fallback URL flags and keyring flags.

### agy accounts

agy accounts are backed by the native `antigravity-oauth-token` JSON file
under `~/.gemini/antigravity-cli`. The supported fields are `auth_method`,
`id_token_email`, and `token`.

```bash
acs agy add --name work \
  --auth-method consumer \
  --id-token-email user@example.com \
  --token '<oauth-token>' -y
acs agy list
acs agy use work -y
```

`acs agy use` writes only the selected account credential file. It does not
change agy settings, conversations, projects, plugins, or model selection.

## Security

API keys and agy tokens are masked in prompts. Use `--use-keyring` to store a
credential as a system-keyring reference, or `--no-keyring` to keep it in the
ACS TOML file. Exported TOML files contain credential values and should be
handled as secrets.

## Development

```bash
cargo test
```

The test suite uses temporary home directories for native configuration files.

## Contributing

Run `cargo test` before opening a pull request.

## License

This project is licensed under the GNU General Public License v3.0. See
[`LICENSE`](LICENSE).
