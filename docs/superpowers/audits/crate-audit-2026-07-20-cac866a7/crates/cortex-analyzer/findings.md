# Findings — cortex-analyzer

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (176 unit → 178 after fix)

---

## [Important] `raw_query_scoped` emitted invalid double-WHERE Cypher

**Evidence:** `crates/cortex-analyzer/src/analyzer.rs` `raw_query_scoped` (pre-fix)

Naive inject always inserted `WHERE {filter}` after the first `MATCH` line. For queries whose next non-empty clause was already `WHERE` (notably `find_tests`), the result was:

```
MATCH (f:Function)
WHERE f.repository_path = $repo
 WHERE f.name STARTS WITH 'test_'
```

Invalid Cypher → scoped `find_tests` / any similarly structured query fails when `with_repository_scope` is set (CLI analyze/MCP always scope).

Dead code / entry_points / unused_imports luckily had `OPTIONAL MATCH` or `WITH` before their filter WHERE, so inject was valid there.

**Impact:** Repository-scoped test discovery broken; silent empty results or FalkorDB syntax errors on multi-project graphs.

**Fix sketch:** Merge into existing post-MATCH `WHERE` (`WHERE filter AND …`); else insert new `WHERE` line.

**Status:** addressed (`inject_repo_where` + unit tests)

---

## [Important] Several analyzer helpers ignored `repository_path` scope

**Evidence:** `find_in_module`, `find_similar`, `find_tests_for`, `analyze_module` used bare `query_with_param` without `merge_repo_params`.

**Impact:** When MCP/CLI call these with a scoped `Analyzer`, queries still scan the entire multi-repo graph → wrong hits / polluted rankings.

**Status:** addressed

---

## [Verified OK] Architecture metrics path

**Evidence:** `architecture.rs` unlimited budget semantics (`top_n=0` / `budget_tokens=0`), Martin zones, MI sampling, `ProjectAnalysisContext` dual-case type kinds via `type_definition_kind_cypher_predicate`. Live suite `architecture_live` green when graph indexed.

**Status:** no fix needed this wave

---

## [Verified OK] Relationship queries use parameterized Cypher + CodeNode CALLS

**Evidence:** `callers`/`callees`/`call_chain`/`complexity` use `query_with_params`; CallTarget fallback on callers; complexity excludes shell completion noise.

**Status:** no fix needed

---

## [Minor] Module deps still rely on CALLS path fallback when IMPORTS sparse

Post-indexer Module placeholder fix, IMPORTS should populate after re-index. Fallback remains for legacy graphs.

**Status:** open (by design)

---

## [Minor] Complexity / Halstead / MI are heuristics

Documented approximations; agents should not treat as definitive health grades without freshness.

**Status:** open (documented)

---

## [Nit] Some smells modules use `unwrap` on HashMap after key insert

Not data-dependent panics in practice.

**Status:** open
