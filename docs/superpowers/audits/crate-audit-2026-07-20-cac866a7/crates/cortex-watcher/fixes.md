# Fixes — cortex-watcher

Audit: `crate-audit-2026-07-20-cac866a7`

## Critical — max_parallel throttle off-by-one

**File:** `crates/cortex-watcher/src/daemon.rs`

```rust
// before
if (running_for_repo as usize) >= policy.max_parallel_index_jobs {

// after
if (running_for_repo as usize) > policy.max_parallel_index_jobs {
```

Self-inclusive running count is allowed up to the policy cap.

**Test:** `single_job_under_default_max_parallel_is_not_throttled`  
Existing `throttled_job_does_not_consume_attempt_or_started_at` still covers over-capacity.

## Verification

```bash
cargo test -p cortex-watcher -- --test-threads=1
# 105 unit + 3 doctest ok
```
