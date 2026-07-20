# Fixes — cortex-vector

Audit: `crate-audit-2026-07-20-cac866a7`  
Post-fix tests: **pass** (`cargo test -p cortex-vector -- --test-threads=1` — 51 lib)

## Summary

| Severity | Finding | Action |
| --- | --- | --- |
| Important | HybridSearch false graph claims | Docs fixed (`lib.rs`, `hybrid.rs`) |
| Minor | JsonStore unbounded / rewrite | Deferred |
| Minor | Fixed 1536 dim | Deferred / contract |

---

### 1. Accurate HybridSearch / architecture docs

**Files:** `crates/cortex-vector/src/lib.rs`, `src/hybrid.rs`

- Architecture diagram lists LanceStore|JsonStore and notes no graph client.
- Module docs describe RRF/intent/freshness re-ranking only.
- `GraphContext` documented as reserved for higher layers.
- Kind/freshness contracts documented at crate root.
