# Findings — cortex-parser

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (77 unit → 79 after fix; 5 integration; 1 doctest)

---

## [Important] Variable node IDs used `var:` instead of `entity_id` PascalCase prefix

**Evidence:** `crates/cortex-parser/src/languages/common.rs:501` (pre-fix)

```rust
let var_id = format!("var:{}:{}:{}", path.display(), var_name, line);
```

All other definition nodes use `entity_id`, which prefixes with `EntityKind::cypher_label()` (**PascalCase**: `Function:`, `Struct:`, `Variable:`). Variable pass hard-coded a lowercase short form `var:`.

Unit fixtures in the same file used `struct:` / `var:` IDs that never matched production `Struct:` / `Variable:` prefixes.

**Impact:** Same-file navigation / local symbol maps and any consumer that keys on ID prefix treat variables inconsistently vs other entities. Downstream that assumes one ID scheme for all `EntityKind` values can miss variable targets.

**Fix sketch:** Use `entity_id(&EntityKind::Variable, path, &var_name, line)`; update tests to PascalCase; add contract tests.

**Status:** addressed

---

## [Minor] Tree-sitter `Query::new(...).expect` on every `extract` call

**Evidence:** e.g. `languages/rust.rs:104-109`, same pattern in all language modules

Static query strings panic if grammar capture names break after a tree-sitter crate bump. Queries are also rebuilt per file (no cache).

**Fix sketch:** `OnceLock` per language query set; return `CortexError` instead of expect on setup failure.

**Status:** open (static-invariant panics; not data-dependent)

---

## [Minor] `parse_pool` expects on `set_language`

**Evidence:** `parse_pool.rs:63-65`

Language setup is static; panic only if grammar ABI mismatches.

**Status:** open

---

## [Nit] README / workspace membership comment

**Evidence:** root `Cargo.toml` comments parser as “extracted” while path deps still live under `crates/cortex-parser`. `cargo test -p cortex-parser` still resolves via the package graph.

**Status:** open (docs only)

---

## [Nit] Parameter IDs use nested `{fn_id}:param:{name}:{line}` not `entity_id`

**Evidence:** `common.rs:457`

Different from definition IDs; acceptable for hierarchical params but undocumented.

**Status:** open
