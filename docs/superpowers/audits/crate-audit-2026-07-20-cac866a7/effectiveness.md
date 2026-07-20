# Project effectiveness synthesis — crate-audit-2026-07-20-cac866a7

**Repo:** CodeCortex (`codecortex`)  
**Audit waves:** 0–6 (foundation → benches)  
**Date:** 2026-07-20  
**Scope:** All workspace crates (core → surfaces → benches)

This document synthesizes residual system risk after Critical/Important fixes across the audit. It is written for maintainers prioritizing the next three PRs and for agents operating the stack efficiently.

---

## 1. Top 10 system bottlenecks / residual risks

| # | Risk | Why it still matters | Primary crates |
| ---: | --- | --- | --- |
| 1 | **Stale / partial index trust** | High-confidence tools gate on freshness, but **unknown** still flows with warnings only. Agents can over-trust MI/architecture/capsule results when index metadata is missing or never written. | mcp, a2a, indexer, watcher |
| 2 | **Multi-repo isolation regressions** | Several Important bugs this audit were unscoped Analyzer / path-prefix filters. Remaining Minors (`summarize_module`, blackboard OPTIONAL MATCH by path) still risk cross-repo hits on shared FalkorDB. | analyzer, mcp, graph |
| 3 | **Call/import graph completeness** | Module placeholders + IMPORTS fixed only after re-index; CALLS remain name-based resolve; call_target shells persist. Architecture and impact packs under-report without a full re-index. | indexer, parser, analyzer |
| 4 | **End-to-end latency unmeasured** | CI `perf-regression` gates **in-memory** MCP builders only. Index write path, GRAPH.QUERY bulk UNWIND under 300s, Lance hybrid I/O, daemon debounce→index are not budgeted. | benches, indexer, graph, vector |
| 5 | **Heuristic metrics as “grades”** | Cyclomatic / Halstead / MI / `coverage_estimate` are approximations. Agents treat numbers as health scores without freshness + sampling caveats. | analyzer, mcp |
| 6 | **Daemon / watch partial plans** | Indexer mass-delete Critical fixed; delete-only watch plans still full-discover (perf). Coalesce keeps first event_kind. Wrong plan construction remains the blast radius for graph integrity. | watcher, indexer |
| 7 | **HybridSearch is not graph fusion** | Vector crate never joins CALLS/INHERITS. Agents that assume structural enrichment from hybrid search miss true impact context. | vector, mcp |
| 8 | **A2A external / artifact selection** | `primary_workflow_artifact` is fixed and documented, but async external `dispatch` remains fire-and-forget; hosts that ignore the helper still get planning blobs as “results.” | a2a, mcp, cli |
| 9 | **Config / profile footguns** | Config overlay fixed, but multi-platform home (`USERPROFILE`), Memgraph wording drift, and profile vs explicit TOML still confuse operators. | core, cli |
| 10 | **Pipeline confusion** | Experimental `cortex-pipeline` is not production index; stub embed/load (`hash-v1-stub`). Agents/docs that route “index” through pipeline produce fake vectors. | pipeline, indexer |

---

## 2. Token-efficiency opportunities for agents

| Opportunity | Guidance | Evidence / harness |
| --- | --- | --- |
| Prefer **skeleton + API contract** over full file reads | Use `get_skeleton` + `get_api_contract` with tight `budget_tokens` | `token_efficiency_twag` bin (`CORTEX_TEST_TWAG=1`) |
| Prefer **context capsules** over unbounded `find_code` dumps | `get_context_capsule` with intent + threshold; avoid large corpus clones in agents | capsule benches / MCP intelligence packs |
| Scope every graph tool to **repository_path** | Always pass `repo_path` / `set_current_project`; never rely on path CONTAINS alone | MCP/CLI Important fixes this audit |
| Architecture: use **budgets** | `top_n` + `budget_tokens`; `0` means full project — intentional, expensive | analyzer architecture path |
| Impact before edit | `get_impact_graph` / patch context with freshness gate instead of full-repo search | mcp intelligence |
| Vector as **recall**, graph as **truth** | Hybrid search for candidates; join CALLS/deps via analyzer tools | vector HybridSearch docs fix |
| Avoid re-embedding whole repos | Lance smoke is opt-in heavy; prefer incremental index + revision metadata | vector / indexer |
| Cache tool results by **revision** | L1/L2 hierarchy is revision-keyed; agents should not bypass MCP cache with raw Cypher loops | mcp cache |
| TWAG lab workflow | Index once → freshness check → bounded MCP tools → write token report | docs/TWAG_INTEGRATION.md |
| Do not treat coverage_estimate as coverage | Heuristic only — Minor residual | mcp find_tests |

---

## 3. Freshness / index trust gaps

| Gap | Detail | Mitigation today | Residual |
| --- | --- | --- | --- |
| **unknown freshness** | High-confidence guards block stale/partial only | Warning path; tools still answer | Agents may act on empty/unknown index as if live |
| **Partial discovery deletes** | Critical fixed: no auto mass-delete on partial plans | Explicit `deleted_files` required | Operators on old binaries still vulnerable until upgrade |
| **mtime fast-path** | Same size+mtime can skip re-hash | Documented tradeoff | Silent stale content on same-second edits |
| **Vector freshness key** | `freshness` metadata label via `IndexFreshness::as_str()` | Present in vector contract | Must be written consistently on upsert |
| **Daemon throttle** | Critical fixed (`>` not `>=`) | Jobs complete under default parallel=1 | Old daemons loop forever until upgrade |
| **Module/IMPORTS graph** | Placeholders now written | Needs **re-index** | Legacy graphs lack Module nodes |
| **Variable IDs** | `Variable:` PascalCase | Needs re-index for old `var:` | Orphan / miss on mixed graphs |
| **Blackboard insight_id** | FNV-1a stable | Old DefaultHasher rows orphan | One-time cleanup or re-write insights |
| **CI does not prove freshness** | `performance_scenarios` is fixture-only | TWAG/live tests env-gated | False confidence from green unit CI |

**Operator checklist after this audit:**

1. Upgrade all crates (indexer + watcher + surfaces together).  
2. Full re-index of multi-repo FalkorDB graphs (Module, Variable IDs, kind PascalCase).  
3. Confirm daemon `max_parallel_index_jobs` jobs complete (no claim→pending loop).  
4. `index_status` shows `fresh` before architecture/A2A high-confidence work.  
5. Prefer `repository_path` filters everywhere; ban path-prefix isolation.

---

## 4. A2A workflow gaps

| Gap | Detail | Severity residual |
| --- | --- | --- |
| Host must use **`primary_workflow_artifact`** | First artifact with a `workflow` field is often planning | Contract fixed; host mistakes still possible |
| External **async dispatch** is fire-and-forget | Use `dispatch_sync` for reply collection | Documented Minor |
| External **base_path** consistency | Important fixed (`send_and_collect_replies` vs gateway) | Custom base_path OK after upgrade |
| Bus supervisor **force_in_process** | External roles need HTTP path, not inbox only | By design; document for MCP hosts |
| Hub event ring **10k** hard-coded | Long sessions drop history | Minor |
| Blackboard multi-repo ambiguity | OPTIONAL MATCH by path/qname | Minor |
| e2e coverage | `a2a_workflows_e2e` 3/3 pass; graph-backed ignored without `CORTEX_TEST_GRAPH` | Live path under-exercised in default CI |
| Freshness gate in workflows | Block stale/partial; unknown warns | Same as MCP residual |

**Agent host rule (non-negotiable):** always select results via `cortex_a2a::primary_workflow_artifact` (or the MCP wire that already applies it). Never “first artifact.”

---

## 5. Recommended next 3 PRs (ordered)

### PR-1 — Index trust + re-index tooling (highest leverage)

**Goal:** Make freshness and graph completeness operable after audit fixes.

- CLI/MCP: `cortex doctor` / `index_status` report: Module count, Variable ID scheme sample, freshness, daemon job stuck detection.  
- Document one-shot **full re-index** playbook (Module placeholders, PascalCase kinds, Variable: IDs).  
- Optional: migrate or tombstone old blackboard insight_ids.  
- Add live smoke: after re-index, `find_tests` + IMPORTS + complexity scoped return non-empty on fixture repo.

**Why first:** Fixes already landed are inert without re-index and operator visibility.

### PR-2 — End-to-end perf + live regression gate

**Goal:** Extend beyond in-memory microbenches.

- Budgeted scenarios (opt-in env): index N files → bulk write → sample GRAPH.QUERY p95; hybrid search against Lance fixture; daemon single-file incremental plan.  
- Keep unit CI fast; run heavy gate nightly or `CORTEX_PERF_LIVE=1`.  
- Align budgets with true sample p95 (already fixed in checker).  
- Surface resolve errors instead of `unwrap_or(0)` on indexer resolve (Minor→Important if silent zero misleads).

**Why second:** Production bottlenecks are graph I/O and index, not TF-IDF microbench.

### PR-3 — Agent surface hygiene (token + safety)

**Goal:** Reduce agent misuse and residual scope bugs.

- Parameterize remaining `escape_cypher` format! sites in MCP.  
- Scope `summarize_module`; remove or relabel fake `coverage_estimate`.  
- MCP tool guidance: hybrid ≠ graph; architecture heuristics; token budgets.  
- Split CLI `main.rs` further (maintainability).  
- OnceLock parser queries (throughput Minor).

**Why third:** Improves day-2 agent effectiveness once index trust and perf baselines exist.

---

## 6. Metrics to track

### Quality / correctness

| Metric | Source | Target direction |
| --- | --- | --- |
| Scoped tool false cross-repo rate | Multi-repo integration tests | → 0 |
| IMPORTS edge count / file with imports | Graph stats after index | stable > 0 post re-index |
| Variable nodes with `Variable:` prefix % | Graph sample query | → 100% |
| `index_status.freshness` distribution | Telemetry / doctor | maximize `fresh` |
| Daemon jobs completed / claimed | SQLite index_jobs | no permanent pending loop |
| Live analyze matrix pass (when env set) | CLI live tests | fail-not-skip when enabled |

### Performance

| Metric | Source | Target direction |
| --- | --- | --- |
| `performance_scenarios` sample p95 vs `perf_budget.json` | `make perf-regression` | under budget |
| Index files/sec (full + incremental) | Nightly live bench | trend up / alert down |
| Bulk UNWIND batch time vs 300s query timeout | graph live tests | headroom > 20% |
| Lance open + hybrid p95 | `CORTEX_BENCH_VECTOR` / hybrid bench | track; no surprise 10× |
| Watch debounce→index latency | watcher perf + daemon logs | p95 under product SLO |

### Agent token efficiency

| Metric | Source | Target direction |
| --- | --- | --- |
| TWAG bounded vs full-file savings % | `token_efficiency_twag` JSON | high savings, stable |
| Capsule token size vs budget | MCP capsule meta | within budget |
| Architecture report tokens at default top_n | analyze_architecture | within product caps |
| Tools that return unscoped full-graph scans | audit of MCP catalog | → 0 |

### Reliability / process

| Metric | Source | Target direction |
| --- | --- | --- |
| Critical/Important open after audits | ledger.md | 0 |
| Oracles cover exported MCP tools | mcp contracts | 100% |
| A2A e2e pass (in-process + optional graph) | cli/mcp tests | 3/3 + live when available |

---

## 7. Audit outcome snapshot

| Crate | Wave | Critical fixed | Important fixed | Residual notes |
| --- | --- | ---: | ---: | --- |
| cortex-core | 0 | 0 | 3 | Minors: Memgraph docs, home path |
| cortex-parser | 1 | 0 | 1 | Query OnceLock Minor |
| cortex-vector | 1 | 0 | 1 | JsonStore unbounded Minor |
| cortex-pipeline | 1 | 0 | 2 | Non-production stubs |
| cortex-graph | 2 | 0 | 3 | Blackboard serial, timeout plumb Minor |
| cortex-a2a | 2 | 0 | 1 | External async FO, hub ring Minor |
| cortex-indexer | 3 | 1 | 1 | Resolve swallow, delete-only discover Minor |
| cortex-watcher | 3 | 1 | 0 | Coalesce / FilterStats Minors |
| cortex-analyzer | 4 | 0 | 2 | Heuristics, IMPORTS fallback Minor |
| cortex-mcp | 5 | 0 | 3 | coverage_estimate, summarize_module Minor |
| cortex-cli | 5 | 0 | 1 | main.rs size Minor |
| cortex-benches | 6 | 0 | 4 | black_box deprecation Minor |

**All crates: DONE.** Open Critical/Important across the workspace (this audit gate): **0**.

---

## 8. Constraints for future agents (carry forward)

1. Entity **`n.kind`** and IDs: PascalCase cypher labels (`Function`, `Variable:`…).  
2. Rel types SCREAMING (`CALLS`); property `r.kind` PascalCase (`Calls`).  
3. Partial index plans must list **`deleted_files`** explicitly.  
4. Daemon parallel throttle: running count includes self; throttle only when **>** max.  
5. Prefer `inject_repo_where` / `with_repository_scope` — never naive double-WHERE.  
6. Hosts use **`primary_workflow_artifact`**.  
7. Production index path = **cortex-indexer**, not cortex-pipeline.  
8. Benches: hermetic L2 cache; CI p95 from Criterion samples.  
9. Prefer crate `AGENTS.md` before deep-reading large sources (`indexer.rs`, `main.rs`).
