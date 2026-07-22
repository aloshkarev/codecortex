# cortex-cli (v1.2)

`cortex-cli` is the main command-line interface for CodeCortex.

It runs indexing, queries, analysis, project operations, vector workflows, and MCP server startup. Includes `cortex workspace bootstrap|update|status` and `mcp config` for profile-driven autoconfig (editor detect + Cursor merge + Hermes `~/.hermes/config.yaml` mcp_servers + recommended_activation for .ai-sync + pack). Preflights and get_patch_context emphasized for quality.

## Command areas

- repository: `index`, `list`, `delete`, `stats`
- search/query: `find`, `query`, `skeleton`, `signature`, `goto`, `usages`, `info`
- analyze: callers, callees, chain, hierarchy, deps, dead-code, complexity, overrides, smells, refactoring, branch-diff, review, architecture (Martin metrics / MI; `--top-n 0 --budget-tokens 0` = whole project), similar, shared-deps, compare-api
- vector: `vector-index`, `search`
- project: `project ...`
- mcp: `mcp start`, `mcp tools`
- ops: `doctor`, `config`, `jobs`, `debug`, `daemon`, `interactive`

## Cargo features

Default builds enable everything (`full` = `gitlab` + `interactive` + `rich-formats`):

- `gitlab` — GitLab MR review (`reqwest` + rustls)
- `interactive` — `cortex interactive` REPL (`rustyline`)
- `rich-formats` — `--format yaml` and `--format table` (`serde_yml`, `comfy-table`)

Minimal build (no optional HTTP/TLS, REPL, or rich output):

```bash
cargo build -p cortex-cli --no-default-features
```

Restore full CLI:

```bash
cargo build -p cortex-cli --features full
```

## Agent contract

See [`AGENTS.md`](./AGENTS.md) for scope rules, architecture budgets, live-test env gates, and A2A host contracts.

## Scope behavior

- Inside a known project: defaults to single-project scope.
- Outside known projects: `find`/`search` default to all-project scope.
- Graph `repository_path` keys use `graph_repository_path_for_index` / `canonical_display_path` (aligned with indexer, daemon, and MCP) — not raw cwd strings or `"."`.
- Single-project `find` and `analyze` apply `Analyzer::with_repository_scope` (property equality), not merely path CONTAINS of the root string.
- Architecture analysis loads the project-root graph key; subdirectory paths become include filters.
- Overrides:
  - `--all-projects` to force multi-project mode
  - `--project <path>` to force explicit single-project mode

Navigation commands (`goto`, `usages`, `info`) require single-project scope.

## Navigation and review updates

- Added CLI navigation commands:
  - `cortex goto <symbol>`
  - `cortex usages <symbol>`
  - `cortex info <symbol>`
- Enhanced branch diff with structural mode:
  - `cortex analyze branch-diff <source> <target> --structural`
- Review flow can use graph intelligence when context is available:
  - impact warnings for changed symbols
  - potential new dead code signals

## MCP serve modes

`cortex mcp start` keeps backward-compatible stdio defaults.
Network transports and stdio share the same underlying `CortexHandler` tool routing path.

Network serve flags:

- `--transport stdio|http-sse|websocket|multi`
- `--listen 127.0.0.1:3001` (default loopback)
- `--allow-remote` (required for non-loopback bind)
- `--token <value>` or `--token-env <ENV_NAME>`
- `--max-clients <N>`
- `--idle-timeout-secs <N>`
- `--enable <TOOL>` (repeatable) to force on tool groups if disabled via `CORTEX_FLAG_MCP_*_ENABLED=0` (all tools are on by default)

Examples:

```bash
# Existing stdio behavior
cortex mcp start
cortex mcp start --enable memory --enable context-capsule

# HTTP+SSE on localhost
cortex mcp start --transport http-sse --listen 127.0.0.1:3001

# WebSocket + HTTP+SSE with bearer token
cortex mcp start --transport multi --listen 0.0.0.0:3001 --allow-remote --token "$CORTEX_MCP_TOKEN"
```

## Examples

```bash
cortex index /path/to/repo --force
cortex find name GraphClient
cortex analyze callers authenticate
cortex analyze complexity --top 20
cortex mcp tools
```

## Analyze filter flags

- `--file` (alias to `--include-file`)
- `--folder` (aliases: `--dir`, `--directory`; alias to `--include-path`)
- `--include-path`
- `--include-file`
- `--include-glob`
- `--exclude-path`
- `--exclude-file`
- `--exclude-glob`

## Integration tests

Per-language integration tests:

- `crates/cortex-cli/tests/language_matrix_integration.rs`
- `crates/cortex-cli/tests/integration/`

Real remote-fixture matrix currently runs 12 languages (10 baseline + Kotlin + Swift). JSON and Shell runtime support is covered via parser/vector/analyzer unit and contract tests.

Run one language:

```bash
CORTEX_INTEGRATION_ENABLE=1 CORTEX_REAL_INTEGRATION=1 \
cargo test -p cortex-cli --test language_matrix_integration integration_rust -- --ignored --nocapture --test-threads=1
```

Run all languages in order:

```bash
CORTEX_INTEGRATION_ENABLE=1 CORTEX_REAL_INTEGRATION=1 \
cargo test -p cortex-cli --test language_matrix_integration integration_all_languages_ordered_one_by_one -- --ignored --nocapture --test-threads=1
```

## Test

```bash
cargo test -p cortex-cli -- --test-threads=1
```
