# Subplan — cortex-watcher (Wave 3)

**Crate:** `crates/cortex-watcher`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only

## Mission

Audit FS watch, smart debounce, project registry, daemon SQLite job queue/index enqueue, event path filters. Fix high-severity defects, actualize README + AGENTS.md, append memory.

## Focus areas

- Debounce (adaptive delay, coalesce, rate limit, drops)
- Registry (canonical paths, branch index bookkeeping)
- Daemon index enqueue (dedupe, claim, throttle, git poll)
- Path filters (extensions, dirs, cortexignore walker)

## Checklist

- [x] Baseline tests
- [x] Deep-read daemon/debounce/filter/registry/watcher
- [x] findings.md
- [x] Fix Critical + Important
- [x] Re-test (105 unit + 3 doctest)
- [x] fixes.md / review.md
- [x] README + AGENTS.md
- [x] memory.md

## Exit criteria

All Critical/Important closed; docs + memory updated.
