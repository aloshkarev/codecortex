# Fixes — cortex-benches

Audit: `crate-audit-2026-07-20-cac866a7`

## Important — hermetic CacheHierarchy + correct L2 hit

**Files:**

- `crates/cortex-benches/benches/cache_benchmark.rs`
- `crates/cortex-benches/benches/performance_scenarios.rs`

**Change:**

- Added `hermetic_hierarchy()` helper using `tempfile::TempDir` + `CacheHierarchy::with_settings`.
- Replaced all `CacheHierarchy::new()` uses in hierarchy benches.
- `l2_hit`: clear L1 inside each Criterion iteration; `debug_assert_eq!(hit, "l2")`.

## Important — true p95 in CI checker

**File:** `scripts/measurement/check_perf_regression.py`

**Change:**

- Prefer `sample.json` nearest-rank p95.
- Fall back to estimates median only when samples are missing.
- Collect measurements by walking both `sample.json` and `estimates.json`.

## Important — empty parse fixture guard

**File:** `crates/cortex-benches/benches/parse_batch_benchmark.rs`

**Change:** Assert non-empty `*.rs` collection before registering the bench.

## Docs

- Created `crates/cortex-benches/AGENTS.md`
- Updated `crates/cortex-benches/README.md` (p95 metric, hermetic cache notes)

## Verification

```bash
cargo test -p cortex-benches -- --test-threads=1
cargo test -p cortex-benches --bench cache_benchmark --bench performance_scenarios --bench parse_batch_benchmark --no-run
python3 -m py_compile scripts/measurement/check_perf_regression.py
```

All green.
