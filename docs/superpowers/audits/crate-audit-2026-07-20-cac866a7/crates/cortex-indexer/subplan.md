# Subplan — cortex-indexer (Wave 3)

**Crate:** `crates/cortex-indexer`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit production index orchestration: discovery, incremental hash cache, branch wipe/defer, edge spill, call/module target resolution, reports. Fix high-severity correctness defects, actualize README + create AGENTS.md, append A2A memory.

## Focus areas

- Incremental correctness (hash cache, deletions, partial change plans)
- Branch wipe (before-parse vs deferred post-parse)
- Edge spill (rmp binary + legacy JSON; call/module target collection)
- Call target resolve (CallTarget upsert + Cypher rewire)
- IMPORTS / Module placeholders (edge MATCH requires endpoints)

## Checklist

- [x] Baseline tests: `cargo test -p cortex-indexer -- --test-threads=1`
- [x] Deep-read `indexer.rs`, `incremental.rs`, `edge_spill.rs`, `hash.rs`, `scoped_freshness.rs`
- [x] Map public API
- [x] Write `findings.md`
- [x] Fix Critical + Important
- [x] Re-run tests after fixes (112 unit + 6 doctest)
- [x] Write `fixes.md`
- [x] Actualize README + create AGENTS.md
- [x] Append memory.md
- [x] Write `review.md`

## Exit criteria

1. All Critical/Important addressed.
2. Tests green.
3. README + AGENTS.md current.
4. memory.md section present.
