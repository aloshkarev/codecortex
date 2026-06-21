# AI Config Sync Workspace

Monorepo for unified AI-agent configuration management across editors (Cursor, Zed, Grok, Gemini, Codex/Hermes, Claude, etc.) and CLI agents.

**CodeCortex integration (profile-driven)**: Use `get_project_profile` (tech stack: enhanced deps/frameworks/signals) + shared `recommended_activation` + catalogs to populate `.ai-sync.toml`. Run `cortex workspace bootstrap` or MCP `manage_codecortex(bootstrap)`. Preflights + `get_patch_context` before edits. A2A uses catalog lookup. See root `docs/INTEGRATION.md`.

## Crates

- `crates/sync-core`: shared engine for stack detection, rendering, planning, apply/rollback.
- `crates/rulesync`: rules-oriented CLI (`plan`, `apply`, `diff`, `doctor`, `rollback`, `init`).
- `crates/agentsync`: MCP and agent config sync CLI.
- `crates/instructionkit`: package-style manager for instruction bundles and lock file generation.
- `crates/policyctl`: policy-as-code validation and enforcement.
- `crates/impactctl`: symbol/module impact analysis helper.
- `crates/driftctl`: drift detection and remediation wrapper.
- `crates/migrationctl`: migration rollout/rollback lifecycle.
- `crates/auditctl`: audit trail and governance snapshots.

## Global Source-of-Truth Layout

- `instructions/global/security.md`
- `instructions/global/developer-workflow.md`
- `instructions/global/mcp-operations.md`
- `instructions/global/context-discipline.md`
- `instructions/lang/{c,cpp,go,python,rust,typescript}.md`
- `mcp/servers.toml`
- `mcp/policies.toml`
- `mcp/index.json`
- `governance/policies/`
- `migrations/`
- `audit/`
- `skills/`
- `skills/index.json`
- `agents/index.json`
- `templates/ai-sync.project.toml`
- `templates/profiles/*.toml`

## Daily Commands

```bash
make sync-plan
make sync-apply
make sync-agent
make doctor
make lock
make export-json
make status
make completions
make tools-doctor
make policy-validate
make policy-enforce
make drift-scan
make drift-fix
make mcp-ensure
make mcp-doctor
make install-shell
make check
```

## Quick Start

```bash
cargo run -p rulesync -- --project-root . --global-root ~/.ai-workspace init --project-name demo
cargo run -p rulesync -- --project-root . --global-root ~/.ai-workspace plan
cargo run -p rulesync -- --project-root . --global-root ~/.ai-workspace apply
cargo run -p rulesync -- --project-root . --global-root ~/.ai-workspace bootstrap --profile rust-backend
cargo run -p agentsync -- --project-root . --global-root ~/.ai-workspace sync
cargo run -p agentsync -- --project-root . --global-root ~/.ai-workspace mcp ensure
cargo run -p agentsync -- --project-root . --global-root ~/.ai-workspace mcp doctor
cargo run -p rulesync -- completions zsh
cargo run -p agentsync -- completions bash
cargo run -p instructionkit -- completions fish
cargo run -p policyctl -- --project-root . --global-root ~/.ai-workspace enforce
cargo run -p driftctl -- --project-root . --global-root ~/.ai-workspace scan --fail-on-drift
cargo run -p impactctl -- --project-root . symbol "SyncContext"
cargo run -p migrationctl -- --project-root . --global-root ~/.ai-workspace plan --migration-id policy-v2
cargo run -p auditctl -- --project-root . trail --limit 20
```

Instruction packages:

```bash
cargo run -p instructionkit -- install --name org-security --source git+ssh://example/repo --version v1
cargo run -p instructionkit -- install --name team-rules --source "registry+https://registry.example/packages/{name}/{version}.bin" --version 1.2.3
cargo run -p instructionkit -- list
cargo run -p instructionkit -- status
cargo run -p instructionkit -- lock
cargo run -p instructionkit -- export-json
```

- `git+...` sources are fetched with `git`, pinned by resolved commit, and checksummed.
- `registry+...` sources are fetched over HTTP(S), saved into `.instructionkit/cache`, and checksummed.
- `registry+...` templates are validated strictly: absolute `http/https` URL, host required, both `{name}` and `{version}` placeholders required, unknown placeholders rejected.
- Lock rebuild uses partial-update: unchanged package entries with valid cache/checksum are reused without re-fetch.
- Lock file includes transport, resolved reference, checksum, and installed path.
- `export-json` produces machine-readable `instructionkit.lock.json` (or custom `--output`) for CI policy checks.

Profiles:

- `templates/profiles/rust-backend.toml`
- `templates/profiles/go-service.toml`
- `templates/profiles/python-ml.toml`
- `templates/profiles/cpp-systems.toml`
- `templates/profiles/staff-platform.toml`
- `templates/profiles/mcp-policy-sync.toml`
- `templates/profiles/feature-delivery.toml`
- Profiles can declare `activation.mcp_servers`, `activation.skills`, `activation.agents`, and `targets.codex`.
- Profiles and project manifests can declare:
  - `[project_profile]` (`enabled`, `description`, `structure`, `tasks`, `language_hints`)
  - `[memory_bank]` (`enabled`, `path`, `preserve_overrides`)
- Use CLI overlays with `--profile <name>` and inspect available templates via `--list-profiles`.
- Recommendation catalogs:
  - `mcp/index.json` (MCP recommendations and aliases)
  - `skills/index.json` (skill recommendations and aliases)
  - `agents/index.json` (agent recommendations and aliases)

MCP behavior:

- Editor mcp configs (e.g. .cursor/mcp.json, .grok/...) are merged; targets in .ai-sync.toml control which (cursor, zed, grok etc.).
- User sections/top-level keys are preserved.
- Managed server entries are updated from `mcp/servers.toml` without dropping user-defined servers.
- Required managed servers are validated using `mcp/policies.toml` (`healthcheck.required_servers`).
- Required MCP set:
  - `context7` (up-to-date docs MCP)
  - `docker_mcp` (container/tooling bridge)
  - `codecortex` (default code index provider)
- Alternative index provider:
  - `sdl_mcp` (fallback when Codecortex is unavailable)
- `rulesync init/bootstrap` ensures MCP config and attempts code index creation automatically.
- MCP server `codecortex` is configured to run `cortex mcp start`.
- During `rulesync init/bootstrap` with Codecortex provider, indexing runs via `cortex index --force <project-path>`.

Claude plugin + Codex subagents:

- Claude plugin assets live in:
  - `.claude-plugin/plugin.json`
  - `.claude-plugin/marketplace.json`
  - `.claude/commands/{mcp-policy-sync,feature-delivery,subagent-dispatch}.md`
- Codex subagent orchestration guide: `AGENTS.md`
- Daily workflow runbooks:
  - `docs/runbooks/mcp-policy-sync.md`
  - `docs/runbooks/feature-delivery.md`
- Daily command cheatsheet:
  - `docs/daily-cheatsheet.md`
- Command catalog: `docs/claude-plugin-command-catalog.md`

Quick scenario entry points:

- Rust project:
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile rust-backend plan`
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile rust-backend apply`
- C++ project:
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile cpp-systems plan`
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile cpp-systems apply`
- New project:
  - `rulesync --project-root . --global-root ~/.ai-workspace init --project-name <name>`
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery plan`
- Documentation flow:
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery plan`
  - `policyctl --project-root . --global-root ~/.ai-workspace validate`
- Idea/research flow:
  - `rulesync --project-root . --global-root ~/.ai-workspace --profile mcp-policy-sync plan`
  - `agentsync --project-root . --global-root ~/.ai-workspace mcp ensure`

Memory bank behavior:

- When `[memory_bank].enabled = true`, sync materializes `init_memory_bank.mdc` (default often under .cursor/ or per-target).
- Generated baseline includes project profiling metadata and active MCP/skills/agents.
- Local project overrides are preserved between markers:
  - `<!-- memory-bank-overrides:start -->`
  - `<!-- memory-bank-overrides:end -->`

CI:

- Workflow at `.github/workflows/ai-config-ci.yml` enforces fmt/clippy/tests.
- CI regenerates lock + JSON export and fails on config drift.

Terminal access on macOS/Ubuntu (bash, zsh, fish):

```bash
./scripts/install-shell-integration.sh
```

If this is a fresh machine, install Rust first (required for binary build):

```bash
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
rustup default stable
```

For `codecortex` MCP checks/indexing, install the CodeCortex CLI:

```bash
cargo install --git https://github.com/aloshkarev/codecortex cortex
```

or build from source:

```bash
git clone https://github.com/aloshkarev/codecortex
cd codecortex
cargo install --path .
```

Installer behavior:

- Builds release binaries and installs `rulesync`, `agentsync`, `instructionkit` into `~/.ai-workspace/.local/bin`.
- Installs shell snippets to `~/.ai-workspace/.shell`.
- Generates completions for `rulesync`, `agentsync`, `instructionkit`:
  - bash: `~/.ai-workspace/.local/share/bash-completion/completions/`
  - zsh: `~/.ai-workspace/.local/share/zsh/site-functions/`
  - fish: `~/.ai-workspace/.local/share/fish/vendor_completions.d/`
- Idempotently updates `~/.bashrc`, `~/.bash_profile` (macOS), `~/.zshrc`, and `~/.config/fish/config.fish`.
- Adds helper aliases: `rsync-ai`, `async-ai`, `ikit`.
- Installs helper command: `tools` (supports `tools doctor`).
- Installs additional binaries: `policyctl`, `impactctl`, `driftctl`, `migrationctl`, `auditctl`.
- Runs `agentsync mcp ensure` with a 45s timeout to avoid hanging installers on slow/unavailable MCP dependencies.
- Syncs Claude plugin assets into `~/.ai-workspace/.claude-plugin` and `~/.ai-workspace/.claude/commands` when needed.
- Runs post-install readiness checks for `agentsync mcp doctor`, `policyctl validate`, and profile rendering via `rulesync --profile rust-backend plan`.
- Includes preflight checks for `python3/pip`, `node/npx`, `docker`, and `cortex`.
- Optional `--bootstrap-toolchains` prints install hints for C/C++/Rust/Python/Go dependencies.

Quality checks:

```bash
cargo fmt --all
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
```
