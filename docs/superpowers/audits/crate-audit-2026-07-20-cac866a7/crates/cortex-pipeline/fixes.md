# Fixes — cortex-pipeline

Audit: `crate-audit-2026-07-20-cac866a7`  
Post-fix tests: **pass** (`cargo test -p cortex-pipeline -- --test-threads=1` — 46 unit)

## Summary

| Severity | Finding | Action |
| --- | --- | --- |
| Important | Unbounded directory extract | `max_files` cap + warning |
| Important | `context.complete` only via LoadStage | Set in `Pipeline::run` |
| Minor | entity_type casing / cognify heuristics | Deferred |

---

### 1. ExtractStage `max_files`

**File:** `crates/cortex-pipeline/src/stage.rs`

- Field `max_files` default `DEFAULT_MAX_FILES = 50_000`
- Builder `with_max_files`
- Directory walk skips remaining files after cap with one `max_files` warning
- Test: `extract_directory_respects_max_files_cap`

### 2. Pipeline marks context complete

**File:** `crates/cortex-pipeline/src/pipeline.rs`

- After all stages succeed: `context.complete = true` (alongside `state.is_complete`)
