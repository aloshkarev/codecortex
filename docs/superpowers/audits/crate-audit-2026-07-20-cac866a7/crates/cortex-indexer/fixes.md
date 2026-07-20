# Fixes — cortex-indexer

Audit: `crate-audit-2026-07-20-cac866a7`

## Critical — partial discovery deletion gate

**File:** `crates/cortex-indexer/src/indexer.rs`

Hash-cache deletion inference now requires a complete repo scan:

```rust
let discovery_is_complete_repo_scan = change_plan.changed_files.is_empty()
    && config.include_files.is_empty()
    && !change_plan.truncated;
```

Plus existing `mode == Incremental && deleted_files.is_empty() && !force`.

**Test:** `partial_discovery_must_not_infer_deletions`

## Important — Module placeholders for IMPORTS

**Files:** `edge_spill.rs`, `indexer.rs`

- `EdgeSpill` tracks `module_target_ids` for `EdgeKind::Imports` → `module:*`
- `take_module_target_pairs()` drained before edge flush
- Module `CodeNode`s upserted via `NodeWriter` so edge MATCH endpoints exist

**Test:** `edge_spill_tracks_module_and_call_targets`

## Verification

```bash
cargo test -p cortex-indexer -- --test-threads=1
# 112 unit + 6 doctest ok
```
