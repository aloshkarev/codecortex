# Findings — cortex-watcher

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (104 unit → 105 after fix; 3 doctest)

---

## [Critical] Daemon max_parallel throttle off-by-one

**Evidence:** `crates/cortex-watcher/src/daemon.rs` `process_next_pending_job`

After `claim_next_pending_job`, status is already `running`. Count:

```sql
SELECT COUNT(*) FROM index_jobs WHERE repository_path = ? AND status = 'running'
```

includes **this** job. Policy default `max_parallel_index_jobs = 1` used:

```rust
if (running_for_repo as usize) >= policy.max_parallel_index_jobs
```

With a solo job: `1 >= 1` → always re-queue as pending (reset attempts/started_at). **No index job ever completed under default parallel=1.**

**Impact:** Daemon git-poll enqueue appeared to work (pending jobs) but workers looped claim→throttle forever; graphs never refreshed via daemon.

**Fix sketch:** Use `>` so self is allowed within the cap; only throttle when concurrent runners **exceed** max.

**Status:** addressed

---

## [Minor] coalesce keeps first event_kind, not last

**Evidence:** `debounce.rs` `get_ready_events`

Create→Delete coalesces to Created. `SmartWatchSession::run` / `index_changed_path` mostly use `exists()`, so production path is OK.

**Status:** open

---

## [Minor] `coalesce_window_ms` unused

**Evidence:** `DebounceConfig.coalesce_window_ms` never read; coalescing is path-global on flush.

**Status:** open

---

## [Minor] `SmartWatchSession::run` maps all notify events to Modified

**Evidence:** `watcher.rs` always `FileEventKind::Modified`

Delete detection relies on `path.exists()` after debounce — works, but kind metadata is lost.

**Status:** open

---

## [Minor] Filter `should_process` does not increment FilterStats

Stats APIs exist but process path does not update counters.

**Status:** open

---

## [Nit] Registry `add_project` requires canonicalize success; remove uses lossy

Asymmetric; fine for normal ops.

**Status:** open
