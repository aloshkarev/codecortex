# Findings — cortex-core

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (161 unit + 9 integration + 5 doctest; 1 ignored git oracle)

---

## [Important] include_hidden inverted for WalkBuilder::hidden

**Evidence:** `crates/cortex-core/src/ignore.rs:99`, `ignore.rs:115`

```rust
builder.hidden(self.options.include_hidden);
```

`ignore::WalkBuilder::hidden(true)` means **ignore** hidden entries (crate docs: "Enables ignoring hidden files"). With default `include_hidden: false`, code passes `hidden(false)`, so hidden directories (e.g. `.secret/keys.json`) are walked. Leaf filter `is_hidden_entry` only checks the final component, so files under hidden dirs are collected and can be indexed.

**Impact:** Unexpected indexing of content under dot-directories when gitignore does not already exclude them.

**Fix sketch:** Use `builder.hidden(!self.options.include_hidden)` in both walk builders; add regression test for `.secret/x.rs` and `.env`.

**Status:** addressed

---

## [Important] CortexConfig::load clobbers TOML indexer field overrides

**Evidence:** `crates/cortex-core/src/config.rs:466-489`, `config.rs:427-441`

After deserializing `~/.cortex/config.toml`, `load()` always calls `apply_indexing_profile`, which overwrites:

- `max_batch_size`, `falkordb_unwind_batch_max`, `graph_node_source_max_bytes`
- `indexer_parse_threads`, `indexer_parse_pipeline_depth`, `indexer_parse_batch_size`
- `falkordb_write_pool_size`, `index_force_delete_branch_before_parse`

Explicit TOML knobs (and post-`save` values) are discarded on every process start.

**Impact:** Production tuning via config.toml is silently ineffective; doctor/CLI show profile values only.

**Fix sketch:** After applying profile, re-overlay fields whose keys are present in the raw TOML table. Keep profile as default source when only `indexing_profile` is set.

**Status:** addressed

---

## [Important] insight_id uses std DefaultHasher (not stable)

**Evidence:** `crates/cortex-core/src/a2a_blackboard.rs:26-32`

```rust
let mut h = DefaultHasher::new();
```

Rust docs: default hasher algorithm is not guaranteed across versions/platforms. `insight_id` is documented for idempotent blackboard writes and is re-exported via `cortex_graph`.

**Impact:** After rustc upgrade, MERGE-by-id can create duplicate AgentInsight rows instead of idempotent upserts.

**Fix sketch:** Replace with a fixed FNV-1a 64-bit (or other documented stable hash) with domain separators between fields.

**Status:** addressed

---

## [Minor] model docs still say "Memgraph"

**Evidence:** `crates/cortex-core/src/model.rs:30`, `model.rs:86`

Comments on `cypher_label` / `cypher_rel_type` refer to Memgraph; backend is FalkorDB-only.

**Fix sketch:** Reword to "Cypher node label / relationship type (FalkorDB)".

**Status:** open

---

## [Minor] Invalid globs fail closed only if validate() is called

**Evidence:** `crates/cortex-core/src/path_scope.rs:190-196`, `path_scope.rs:33-39`

`glob_match` returns `false` on invalid patterns; `validate()` surfaces `InvalidArgument`. Callers that skip validate get silent include misses.

**Fix sketch:** Document invariant: always `validate()` before use (AGENTS.md); optional harden later.

**Status:** open

---

## [Minor] Incomplete crate-root re-exports of A2A sub-configs

**Evidence:** `crates/cortex-core/src/lib.rs:94-97` vs `a2a_config.rs` (`A2aPushConfig`, `A2aHostGuardConfig`, `A2aPatchPlanConfig`, …)

Types are reachable via `cortex_core::a2a_config::…` but not the root prelude.

**Status:** open

---

## [Minor] HOME-only path resolution (no USERPROFILE)

**Evidence:** `config.rs:451-453`, `a2a_config.rs:107`, `ignore.rs:23-26`

Config and global ignore paths use `$HOME` only.

**Status:** open

---

## [Minor] Cyclomatic heuristic double-counts "else if"

**Evidence:** `complexity.rs:1-11`, test `complexity_with_if_else_if` expects 4

Substring tokens `"if "` and `"else if"` both match; accepted as cheap heuristic, not Sonar-accurate.

**Status:** open

---

## [Nit] normalize_root not in crate-root re-exports

**Evidence:** `index_scope.rs:71`, used as `cortex_core::index_scope::normalize_root` by indexer.

**Status:** open

---

## [Nit] README lists navigation edges but omits SimilarTo / full feature matrix

**Evidence:** `crates/cortex-core/README.md` vs `model.rs:81-82`, `lib.rs:59-63`

**Status:** open
