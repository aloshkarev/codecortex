# Findings — cortex-cli

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline: non-live tests **pass**; `a2a_workflows_e2e` 3/3 pass (1 graph-gated ignored)

---

## [Important] `run_find` did not apply `with_repository_scope`

**Evidence:** `main.rs` `run_find` built bare `Analyzer::new` and passed `repository_path` only as `find_code` **path CONTAINS** filter.

**Impact:** Isolation depended on `n.path CONTAINS absolute_repo`. If node paths are relative (or do not contain the full repo string), finds return empty; multi-repo false positives possible when paths share suffixes.

**Fix sketch:** `with_repository_scope(repository_path, branch)` and drop redundant path CONTAINS for single-project finds.

**Status:** addressed

---

## [Verified OK] `run_analyze` relationship tools are scoped

**Evidence:** `run_analyze` applies `navigation_scope` → `with_repository_scope` for callers/deps/dead-code/complexity/etc.

**Status:** no fix needed

---

## [Verified OK] Architecture uses ProjectScope root, not PATH subdirectory

**Evidence:** `run_analyze_architecture` comment + `build_project_context(config, scope)`; path filters via include_paths.

**Status:** no fix needed

---

## [Verified OK] A2A e2e host uses `primary_workflow_artifact`

**Evidence:** `tests/a2a_workflows_e2e.rs` imports and uses helper (not first artifact with workflow field).

**Status:** no fix needed

---

## [Minor] Large `main.rs` (~8.7k LOC) concentrates CLI surface

Harder to review; extraction already partial (`scope.rs`, `cli_indexing.rs`, `commands/`).

**Status:** open

---

## [Minor] Live tests skip silently when env unset; fail hard when env set + empty index

Preferred over silent false green when `CORTEX_LIVE_*=1`.

**Status:** open (by design)
