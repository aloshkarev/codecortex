# cortex-mcp (v1.1)

`cortex-mcp` exposes CodeCortex functionality as MCP tools.

It receives MCP JSON-RPC requests and routes them into graph, analyzer, vector, project, and memory operations. Includes workspace_setup and manage_codecortex for profile-driven autoconfig (recommended_activation + catalogs for skills/agents/hooks from tech stack).

Language coverage follows runtime parser/indexer support (including Kotlin, Swift, JSON, and Shell).

## Tool coverage areas

- repository/index
- search/analysis
- context/impact
- vector
- project
- watch/jobs
- memory
- bundle/LSP
- advanced queries

## Recent updates

- Added cross-project tools:
  - `find_similar_across_projects`
  - `find_shared_dependencies`
  - `compare_api_surface`
  - `search_across_projects`
- Added navigation and review tools:
  - `go_to_definition`
  - `find_all_usages`
  - `quick_info`
  - `branch_structural_diff`
  - `pr_review`
- `pr_review` now supports diff-aware local input loading for branch/PR-style review scenarios.

## Serve transports

`cortex-mcp` now supports:

- `stdio` (default, backward-compatible)
- `http-sse` via `POST /mcp` (SSE-framed MCP responses)
- `websocket` via `GET /ws`
- `multi` to expose both network endpoints together

All transports route through the same `CortexHandler` RMCP tool path (stdio, HTTP+SSE, and WebSocket), so tool behavior and schemas stay consistent across clients.

Security baseline:

- default bind is loopback (`127.0.0.1`)
- non-loopback requires explicit `--allow-remote`
- optional bearer token auth (`Authorization: Bearer <token>`) for HTTP and WebSocket

All MCP tools are **enabled by default**. Disable a surface with
`CORTEX_FLAG_MCP_<NAME>_ENABLED=0` (for example `CORTEX_FLAG_MCP_IMPACT_GRAPH_ENABLED=0`).
`CORTEX_MCP_PROFILE=strict` still disables memory, vector write, and context capsule on top of env.

Repeatable `--enable` flags on `cortex mcp start` force named groups on when you previously
disabled them in the environment:

```bash
cortex mcp start --enable memory --enable context-capsule
```

Useful `--enable` values include `memory`, `memory-read`, `memory-write`,
`context-capsule`, `impact-graph`, `logic-flow`, `index-status`, `skeleton`,
`workspace-setup`, `manage-codecortex`, and `lsp-ingest`.

## Filter support

Analyzer tools support:

- `include_paths`
- `include_files`
- `include_globs`
- `exclude_paths`
- `exclude_files`
- `exclude_globs`

CLI shorthand parity:

- CLI `--folder` (also `--dir`, `--directory`) maps to MCP `include_paths`
- CLI `--file` maps to MCP `include_files`

This keeps MCP payload filters and CLI analyze scope guidance 1:1.

## Freshness and trust

- `index_status` and `explain_index_freshness` return `graph`, `vector`, and `overall` freshness labels.
- Response envelopes include per-tool `freshness`; high-confidence impact tools refuse blast-radius narrative when not `fresh`.
- `unknown` means repository not registered or backend unavailable — not a skipped check.
- `warming` is set when index jobs are queued or processing.
- Scoped `include_paths` use hash watermarks via `path_freshness` (may differ from repo-wide graph).
- All handlers resolve repository scope through canonical `resolve_repo_scope` (`graph_repository_path_for_index`).

## Development checks

```bash
cargo test -p cortex-mcp -- --test-threads=1
cargo test -p cortex-mcp --test tool_surface_matrix -- --nocapture
```

## Related docs

- root usage: `README.md`
- client integrations: `docs/INTEGRATION.md`
- test runbook: `docs/INTEGRATION_TEST_MATRIX.md`
