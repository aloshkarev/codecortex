# Fixes — cortex-parser

Audit: `crate-audit-2026-07-20-cac866a7`  
Post-fix tests: **pass** (`cargo test -p cortex-parser -- --test-threads=1` — 79 unit + 5 integration + 1 doctest)

## Summary

| Severity | Finding | Action |
| --- | --- | --- |
| Important | Variable IDs `var:` vs `entity_id` | Fixed |
| Minor | Query rebuild / expect | Deferred (memory advice) |
| Minor | parse_pool set_language expect | Deferred |
| Nit | param ID format, workspace comment | Deferred |

---

### 1. Variable IDs use `entity_id` (PascalCase cypher label)

**File:** `crates/cortex-parser/src/languages/common.rs`

- Replaced `format!("var:{}:{}:{}", …)` with  
  `entity_id(&EntityKind::Variable, path, &var_name, line)` → `Variable:path:name:line`.
- Updated navigation unit fixtures from `struct:` / `var:` to `Struct:` / `Variable:`.
- Added `entity_id_uses_pascal_case_cypher_label_prefix` contract test.
- Added `languages/rust.rs` `test_variable_id_uses_entity_id_prefix` extraction regression.

**Note:** Existing graphs that already stored `var:…` nodes will not join new `Variable:…` IDs until re-index. Full re-index recommended after upgrade.
