# Findings — cortex-mcp

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline: lib **251 pass**; `mcp_semantic_description` 2/2; `tool_surface_matrix` 9/9; `contract_tests` 26/26

---

## [Important] `calculate_cyclomatic_complexity` unscoped Analyzer

**Evidence:** `handler.rs` used `Analyzer::new(...)` without `scoped_analyzer_for_filters`.

**Impact:** On multi-repo FalkorDB, top-N complexity mixed projects; rankings polluted.

**Status:** addressed — uses `scoped_analyzer_for_filters`

---

## [Important] `find_tests` filtered with `path STARTS WITH` + string-escaped Cypher

**Evidence:** `handler.rs` `find_tests` pre-fix

- Filtered `t.path STARTS WITH '{repo}'` while graph contract keys isolation by **`repository_path`** (and `path` may be repo-relative).
- Built Cypher via `format!` + `escape_cypher` (quote-only), not parameters.

**Impact:** Empty/wrong results when path shape ≠ absolute repo prefix; weaker injection safety than params.

**Status:** addressed — parameterized queries on `t.repository_path = $repo`

---

## [Important] `get_test_context` unscoped `find_tests_for`

**Evidence:** `handler.rs` built bare `Analyzer::new` then `find_tests_for`.

**Impact:** Cross-repo test name hits on shared FalkorDB.

**Status:** addressed — `with_repository_scope(repo_path, None)`

---

## [Verified OK] `analyze_architecture` freshness + ProjectAnalysisContext

**Evidence:** handler builds context with repo scope; freshness guard; oracle present in `oracles.json`.

**Status:** no fix needed

---

## [Verified OK] Destructive tools require confirm/dry_run

**Evidence:** `delete_repository` / `vector_delete_repository` gate on `confirm` or `dry_run`.

**Status:** no fix needed

---

## [Verified OK] A2A get_task returns hub wire (primary_workflow_artifact inside a2a hub)

**Evidence:** hub sets `resp.result = primary_workflow_artifact(...)`; MCP surfaces wire.

**Status:** no fix needed

---

## [Minor] `coverage_estimate` in `find_tests` is a heuristic (0.85 when ≥3 hits)

Not real coverage — agents may over-trust.

**Status:** open

---

## [Minor] `summarize_module` still unscoped `find_code`

Uses path pattern filter only.

**Status:** open

---

## [Minor] `escape_cypher` only escapes `'`

Remaining format!-based Cypher sites should migrate to params over time.

**Status:** open
