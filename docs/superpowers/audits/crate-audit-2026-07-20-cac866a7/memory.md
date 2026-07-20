# A2A shared memory — crate-audit-2026-07-20-cac866a7

## Protocol
Agents append sections after each crate. Downstream crates MUST read relevant excerpts.

Format:
```
## ISO-time | crate | role
### Decision
### Finding
### Constraint for downstream
### Advice
```

## Bootstrap
### Decision
Audit started. Wave order follows dependency foundation → surfaces.
### Advice
Prefer evidence at file:line. Do not invent APIs. Keep NullA2aServices for unit tests; graph for live only.

## 2026-07-20T15:30:00Z | cortex-core | Wave0-auditor
### Decision
- Foundation crate audited; three Important defects fixed in-tree (`include_hidden` polarity, config profile/TOML overlay, stable `insight_id` FNV-1a).
- Default features remain `full` + `exact-tokens`. Graph scope key defaults to **scan path**, not git root.
- Severity gate respected: Minors not code-fixed.
### Finding
- `WalkBuilder::hidden(true)` means ignore hidden; was wired as `hidden(include_hidden)` (inverted) — fixed.
- `CortexConfig::load` always re-applied indexing profile and wiped explicit TOML knobs — fixed with key-presence overlay + `from_toml_str`.
- `insight_id` used `DefaultHasher` (toolchain-unstable) — fixed to FNV-1a; old blackboard rows may orphan under prior ids.
- Tests: `cargo test -p cortex-core -- --test-threads=1` green (166 unit + integrations + doctests).
### Constraint for downstream
- Treat `AnalyzePathFilters::validate()` as mandatory before match.
- Do not reintroduce `DefaultHasher` for blackboard insight ids; keep `cortex_core::insight_id`.
- Indexer/watcher must keep `include_hidden: false` unless intentionally scanning dotdirs; polarity is now correct.
- Explicit TOML indexer fields override profile; profile-only configs still expand full profile defaults.
- Cypher labels/rel types live in `EntityKind`/`EdgeKind`; backend is FalkorDB (ignore legacy “Memgraph” comments).
### Advice
- Minor cleanup later: rewrite Memgraph → FalkorDB in `model.rs` docs; consider root re-exports for `A2aPushConfig` / host_guard; multi-platform home dir (`USERPROFILE`).
- Complexity helpers are heuristics — analyzer architecture metrics should document approximation when reusing them.
- Prefer crate `AGENTS.md` before deep-reading all of `cortex-core` sources.

## 2026-07-20T22:45:00Z | cortex-parser | Wave1-auditor
### Decision
- Leaf parser audited; Important variable ID casing fixed to `entity_id` / PascalCase cypher labels.
- Tests: `cargo test -p cortex-parser -- --test-threads=1` green (79 unit + 5 integration + 1 doctest).
### Finding
- Variable pass used `var:` while all other entities used `Function:`/`Struct:` via `entity_id` — fixed.
- Static `Query::new().expect` per extract remains (Minor); not data-dependent panics.
### Constraint for downstream
- Entity node IDs use **PascalCase** prefixes from `EntityKind::cypher_label()` (`Function:`, `Variable:`, …).
- After upgrade, **re-index** if old graphs stored `var:…` variable nodes.
- Unresolved callees remain `call_target:{name}`; files `file:{path}`; imports `module:{name}`.
### Advice
- Consider OnceLock query cache for extract throughput (Minor).
- Param IDs stay hierarchical `{fn_id}:param:…` — document if analyzer starts parsing prefixes.

## 2026-07-20T22:45:00Z | cortex-vector | Wave1-auditor
### Decision
- Vector leaf audited; Important docs drift fixed (HybridSearch is **not** a GraphClient).
- Tests: `cargo test -p cortex-vector -- --test-threads=1` green (51 lib; Lance I/O ~90s).
### Finding
- Architecture/module docs claimed graph fusion; `graph_context` always None in-crate.
- Stores enforce 1536-dim; JsonStore is unbounded in-memory (Minor/by design).
### Constraint for downstream
- Do not assume structural graph enrichment from `HybridSearch` — join graph in MCP/CLI.
- Vector metadata `kind` is free-form (prefer lowercase); filters must match write casing.
- Freshness key: `FRESHNESS_METADATA_KEY` = `"freshness"` with `IndexFreshness::as_str()` labels.
### Advice
- Prefer LanceStore for production; JsonStore for tiny fixtures only.
- If multi-dim embeddings are required, extend store schema + validate together.

## 2026-07-20T22:45:00Z | cortex-pipeline | Wave1-auditor
### Decision
- Pipeline skeleton audited (non-production); fixed unbounded directory extract + `context.complete`.
- Tests: `cargo test -p cortex-pipeline -- --test-threads=1` green (46 unit).
### Finding
- Extract directory walk had no file-count cap (only per-file size) — `max_files` default 50_000.
- `context.complete` only set by LoadStage; now also set by successful `Pipeline::run`.
### Constraint for downstream
- **Do not** route production index through this crate; use `cortex-indexer`.
- Embed/Load always emit stub warnings; vectors are `hash-v1-stub`.
- `entity_type` here is free-form lowercase (`module`), not graph EntityKind.
### Advice
- Wire real embed/load as custom Stages calling cortex-vector / graph rather than expanding stubs silently.

## 2026-07-20T23:55:00Z | cortex-indexer | Wave3-auditor
### Decision
- Production indexer audited; Critical partial-discovery mass-delete fixed; Important Module placeholders for IMPORTS fixed.
- Tests: `cargo test -p cortex-indexer -- --test-threads=1` green (112 unit + 6 doctest).
### Finding
- Hash-cache deletion inference treated partial discovery (watch/git-diff `changed_files`, include_files, max_files truncate) as full scan → wiped graph for non-listed paths.
- IMPORTS edges (`file:…`→`module:…`) never got Module nodes; edge MATCH dropped them (analyzer “IMPORTS often missing”).
- Branch wipe paths (before-parse vs deferred) and call-target resolve path reviewed OK for Critical.
### Constraint for downstream
- Partial `IndexChangePlan` must list `deleted_files` explicitly; do not rely on auto deletion inference.
- After upgrade, re-index to materialize Module nodes + IMPORTS edges.
- Call targets still name-based resolve; Module placeholders have no repository_path (global id `module:{name}`).
### Advice
- Consider surfacing resolve errors instead of `unwrap_or(0)` (Minor).
- Delete-only watch plans still full-discover (perf Minor).
- Prefer AGENTS.md before deep-reading `indexer.rs` (~2.7k LOC).

## 2026-07-20T23:55:00Z | cortex-watcher | Wave3-auditor
### Decision
- Watcher/daemon audited; Critical max_parallel throttle off-by-one fixed (`>` not `>=` after claim).
- Tests: `cargo test -p cortex-watcher -- --test-threads=1` green (105 unit + 3 doctest).
### Finding
- Solo daemon jobs with default `max_parallel_index_jobs=1` were always re-queued pending (self counted in running).
- Debounce/filter/registry generally sound; live index uses Indexer change plans (now safe post indexer fix).
### Constraint for downstream
- Daemon parallel cap semantics: running count includes claimed job; throttle only when **>** max.
- Path keys: `canonical_display_path` for daemon/watch registration (match graph scope).
- Git poll enqueues on commit change only; file-level needs SmartWatchSession.
### Advice
- coalesce keeps first event_kind; coalesce_window_ms unused (Minor).
- FilterStats not updated on should_process (Minor).

## 2026-07-20T23:50:00Z | cortex-graph | Wave2-auditor
### Decision
- FalkorDB graph crate audited; Important kind casing + GRAPH.QUERY timeout + cypher_label kind writes fixed.
- Tests: `cargo test -p cortex-graph -- --test-threads=1` green (101 unit + 18 live + 3 doctests).
### Finding
- `CrossProjectQueryBuilder::list_repositories_with_stats` filtered `n.kind = 'FUNCTION'|'CLASS'` while writes store PascalCase → stats always 0.
- Live path had no per-query wall timeout; TimeoutExecutor was dead code relative to FalkorDbClient.
- Bulk/single node kind used `format!("{:?}", kind)`; now explicit `cypher_label()`.
### Constraint for downstream
- **`n.kind` is PascalCase** matching `EntityKind::cypher_label()` (`Function`, not `FUNCTION`). Analyzers must dual-accept or use PascalCase.
- Rel types are SCREAMING (`CALLS`); property `r.kind` is PascalCase (`Calls`).
- Each `GRAPH.QUERY` times out after **300s** by default (`DEFAULT_GRAPH_QUERY_TIMEOUT`); bulk UNWIND must finish under that budget or raise timeout.
- Blackboard uses `insight_id` FNV-1a MERGE keys; serial insight batch (not UNWIND).
- Production index path: indexer → NodeWriter/bulk upsert — not cortex-pipeline.
### Advice
- Plumb BackendConfig.query_timeout / typed TimeoutExecutor if operators need tighter budgets.
- Blackboard OPTIONAL MATCH by path/qname is multi-repo ambiguous — scope by repository_path later.
- Prefer crate AGENTS.md for casing contracts before writing Cypher in analyzer/mcp.

## 2026-07-20T23:50:00Z | cortex-a2a | Wave2-auditor
### Decision
- A2A orchestration audited; Important external base_path consistency fixed; primary_workflow_artifact verified.
- Tests: `cargo test -p cortex-a2a -- --test-threads=1` green; `a2a_workflows_e2e` 3/3 pass (graph-backed ignored without CORTEX_TEST_GRAPH).
### Finding
- `send_and_collect_replies` hard-coded `/a2a/v1` while `dispatch_external` used config base_path — shared helpers now.
- Bus drops only on closed inboxes; full uses backpressure await.
- Bus supervisor force_in_process; external roles need dispatch_sync for reply collection.
### Constraint for downstream
- Hosts **must** use `primary_workflow_artifact` — never first artifact with `workflow` field (planning wins otherwise).
- Keep NullA2aServices for unit tests; graph services for live only.
- External HTTP path = `A2aConfig.server.base_path` (default `/a2a/v1`) + origin from agent_card_url.
- Do not re-break `a2a_workflows_e2e` when changing spawn artifacts or result kinds.
- Freshness gate: block stale/partial only; unknown is warning.
### Advice
- Async external `dispatch` is fire-and-forget — document for MCP if adding non-sync external fanout.
- Hub 10k event ring is hard-coded (Minor).

## 2026-07-20T24:30:00Z | cortex-analyzer | Wave4-auditor
### Decision
- Analyzer audited; Important raw_query_scoped double-WHERE + unscoped helper queries fixed.
- Tests: `cargo test -p cortex-analyzer --lib -- --test-threads=1` green (178 unit).
### Finding
- `raw_query_scoped` always inserted WHERE after first MATCH → invalid Cypher when next clause was already WHERE (`find_tests`).
- `find_in_module` / `find_similar` / `find_tests_for` / `analyze_module` ignored `with_repository_scope`.
- Architecture metrics path verified OK (unlimited budget 0 semantics).
### Constraint for downstream
- Prefer `inject_repo_where` semantics: merge into existing post-MATCH WHERE; do not reintroduce naive splice.
- MCP/CLI **must** call `with_repository_scope` / `scoped_analyzer_for_filters` for multi-repo graphs.
- Architecture: `top_n==0` or `budget_tokens==0` = full project.
- Entity kinds PascalCase; dual-case predicates for kind filters.
### Advice
- After Module placeholder indexer fix, re-index for File-IMPORTS→Module; CALLS path fallback remains for legacy.
- MI/Halstead are heuristics — keep freshness gates on agent-facing architecture claims.

## 2026-07-20T24:30:00Z | cortex-mcp | Wave5-auditor
### Decision
- MCP audited; Important complexity/find_tests/get_test_context scoping fixed.
- Tests: lib 251; semantic description 2; surface matrix 9; contracts 26 — green.
### Finding
- `calculate_cyclomatic_complexity` used unscoped Analyzer.
- `find_tests` used `path STARTS WITH` + escape_cypher format! — wrong isolation key vs `repository_path`.
- `get_test_context` unscoped `find_tests_for`.
- Oracles/architecture/A2A primary_workflow already OK from earlier session work.
### Constraint for downstream
- Graph tools: filter `repository_path = $repo` (canonical key), not path prefix of absolute root alone.
- Keep oracles in sync with `tool_names()` for every export.
- Destructive tools keep confirm/dry_run gate.
### Advice
- Migrate remaining escape_cypher format! sites to params (Minor).
- `coverage_estimate` is fake heuristic — document or remove later (Minor).
- `summarize_module` still lightly scoped (Minor).

## 2026-07-20T24:30:00Z | cortex-cli | Wave5-auditor
### Decision
- CLI audited; Important `run_find` repository scope fixed.
- Tests: non-live suite green; a2a_workflows_e2e 3/3 pass.
### Finding
- `run_find` relied on path CONTAINS of absolute repo without `with_repository_scope`.
- `run_analyze` already scoped; architecture uses project root; e2e uses `primary_workflow_artifact`.
### Constraint for downstream
- Single-project find/analyze always set Analyzer repository_path + branch from ProjectScope.
- Live analyze matrix requires populated FalkorDB when CORTEX_LIVE_ANALYZE=1 (fail, don't skip).
### Advice
- Continue extracting main.rs (Minor).

## 2026-07-20T26:00:00Z | cortex-benches + effectiveness | Wave6-auditor
### Decision
- Bench crate audited; four Important defects fixed (hermetic CacheHierarchy, L2-hit promote, true sample p95 in check_perf_regression.py, empty parse fixture assert).
- Tests: `cargo test -p cortex-benches -- --test-threads=1` green (3 unit); fixed benches compile.
- README + AGENTS.md written; **effectiveness.md** synthesizes all crates; ledger all **DONE**.
### Finding
- `CacheHierarchy::new()` → `~/.cortex/cache` polluted by CI `performance_scenarios` hierarchy scenario and local cache benches — fixed via tempdir `with_settings`.
- `l2_hit` cleared L1 once; hierarchy promotes to L1 so iters 2+ were L1 — clear L1 inside iter.
- Perf checker preferred estimates **median** while budgets/docs claimed **p95** — prefer sample.json p95.
- Empty parse fixture would silently microbench zero files — assert non-empty.
### Constraint for downstream
- Hierarchy / L2 benches **must** use hermetic temp paths; never `CacheHierarchy::new()` in benches or CI gates.
- `check_perf_regression.py` contracts on sample **p95** ns (median fallback only).
- Prefer crate AGENTS.md maps before inventing new budget keys.
- effectiveness.md top risks: freshness unknown, multi-repo isolation, graph completeness after re-index, e2e perf unmeasured.
### Advice
- Next PRs (ordered): (1) re-index tooling + doctor freshness/Module/Variable checks, (2) live/nightly e2e perf gate (index+graph+vector), (3) MCP residual scope + heuristic labeling + Cypher params cleanup.
- Minor: criterion black_box → std::hint; graph_bulk synthetic IDs `Function:`; vector smoke runtime reuse.
- Operators: full re-index after this audit wave for Module placeholders, Variable: IDs, PascalCase kinds.
