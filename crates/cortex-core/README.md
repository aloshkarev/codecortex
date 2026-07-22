# cortex-core (v1.2)

Shared foundation crate for CodeCortex: graph/model types, config, path filters, ignore walking, git helpers, complexity/token utilities, and A2A/MCP config contracts.

## What runs today

| Surface | Feature | Notes |
| --- | --- | --- |
| Models + errors + language + complexity | always on | No network I/O |
| `CortexConfig`, ignore, git, project, path scope, index scope, MCP/A2A config, tokens | `full` (default) | Local FS + `git` CLI for git helpers |
| Exact cl100k token counts | `exact-tokens` (default, needs `full`) | Falls back to chars/4 if BPE unavailable |

Default features: `["full", "exact-tokens"]`.

## Public surface (high level)

- **Models:** `CodeNode`, `CodeEdge`, `EntityKind`, `EdgeKind` (incl. `MemberOf`, `TypeReference`, `FieldAccess`, `SimilarTo`), `IndexedFile`, `Repository`, `ProjectProfile`
- **Freshness:** `IndexFreshness`, `FreshnessReport` (graph / vector / overall) — shared by CLI & MCP
- **Language:** `Language::from_path` / `FromStr` (14 languages: Rust, C, C++, Python, Go, TS, JS, Java, PHP, Ruby, Kotlin, Swift, JSON, Shell)
- **Config:** `CortexConfig` (`~/.cortex/config.toml`), `IndexingProfile` (`highspeed` / `conservative`), `migrate_config_file`, `validate_falkordb_uri`, `CortexConfig::from_toml_str`
- **Path filters:** `AnalyzePathFilters` (include/exclude paths, files, globs) — call `validate()` before use
- **Index scope:** `graph_repository_path_for_index`, `canonical_display_path`, `canonicalize_lossy` (module also has `normalize_root`)
- **Ignore:** `CortexIgnoreWalker`, `.cortexignore` + gitignore + policy excludes; `include_hidden` defaults **false** (dot dirs/files skipped)
- **Git / project:** `GitOperations`, `ProjectState`, branch index types (shells out to `git`)
- **A2A:** `A2aConfig`, workflows/roles/validate build plan, `A2aBlackboard` trait, `insight_id`, `AgentInsightRecord`
- **MCP:** `McpConfig` (network + per-tool flags)
- **Complexity / tokens:** cyclomatic + cognitive heuristics; `count_tokens` / `estimate_baseline_from_sample`

## Dependencies (workspace)

Runtime (default features): `serde`, `thiserror`, `ignore`, `toml`, `chrono`, `async-trait`, `globset`, `tiktoken-rs`.

Dev: `serde_json`, `tempfile`.

No graph DB client lives here — FalkorDB access is in `cortex-graph`.

## Limits / non-goals

- Complexity metrics are **token heuristics**, not tree-sitter / Sonar implementations.
- Config paths use `$HOME` (Linux/macOS oriented).
- `insight_id` is FNV-1a stable across toolchains; not a cryptographic hash.
- Git helpers require a `git` binary on `PATH` for most operations.
- Does not start MCP/A2A servers or open FalkorDB connections.

## Examples

```rust
use cortex_core::Language;
use std::path::Path;

let lang = Language::from_path(Path::new("src/main.rs"));
assert_eq!(lang, Some(Language::Rust));
```

```rust
use cortex_core::compute_cyclomatic_complexity;

let c = compute_cyclomatic_complexity("fn f() { if ok { a() } else { b() } }");
assert_eq!(c, 2);
```

## Test

```bash
cargo test -p cortex-core -- --test-threads=1
```

Optional ignored oracle (needs `git`):

```bash
cargo test -p cortex-core --test gitignore_oracle -- --ignored --test-threads=1
```
