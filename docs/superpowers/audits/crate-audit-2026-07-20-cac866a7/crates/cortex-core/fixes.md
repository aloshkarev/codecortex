# Fixes — cortex-core

Audit: `crate-audit-2026-07-20-cac866a7`  
Post-fix tests: **pass** (`cargo test -p cortex-core -- --test-threads=1` — 166 unit + 9 integration + 5 doctest; 1 ignored)

## Summary

| Severity | Finding | Action |
| --- | --- | --- |
| Important | `include_hidden` inverted | Fixed |
| Important | `CortexConfig::load` clobbers TOML indexer fields | Fixed |
| Important | `insight_id` DefaultHasher | Fixed |
| Minor / Nit | Memgraph docs, A2A re-exports, HOME, globs, etc. | Deferred (memory advice) |

---

### 1. include_hidden → WalkBuilder::hidden polarity

**File:** `crates/cortex-core/src/ignore.rs`

- Changed both `walk_builder` and `walk_builder_unfiltered` to  
  `builder.hidden(!self.options.include_hidden)`.
- Added unit tests:
  - `include_hidden_false_skips_dot_dirs_and_dotfiles`
  - `include_hidden_true_collects_dot_dirs_and_dotfiles`

### 2. Preserve explicit TOML indexer overrides after profile apply

**File:** `crates/cortex-core/src/config.rs`

- Extracted `CortexConfig::from_toml_str` (used by `load`).
- After `apply_indexing_profile`, call `overlay_explicit_indexing_fields` for keys present in the TOML table:
  - `max_batch_size`, `falkordb_unwind_batch_max`, `graph_node_source_max_bytes`
  - `indexer_parse_threads`, `indexer_parse_pipeline_depth`, `indexer_parse_batch_size`
  - `falkordb_write_pool_size`, `index_force_delete_branch_before_parse`
- Profile-only TOML still applies full profile defaults.
- Tests: `from_toml_profile_only_applies_conservative_defaults`,  
  `from_toml_explicit_indexer_fields_survive_profile_apply`.

### 3. Stable insight_id (FNV-1a 64)

**File:** `crates/cortex-core/src/a2a_blackboard.rs`

- Replaced `std::collections::hash_map::DefaultHasher` with fixed FNV-1a 64-bit and field domain separators.
- Test: `insight_id_is_stable_and_domain_separated`.

**Note:** Existing blackboard `AgentInsight` ids computed under DefaultHasher will not match new ids (same as a rustc hasher change would have). Fresh sessions / rewrites remain idempotent under the new algorithm.
