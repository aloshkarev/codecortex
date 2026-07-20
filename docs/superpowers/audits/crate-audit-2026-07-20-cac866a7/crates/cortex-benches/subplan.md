# Subplan — cortex-benches (Wave 6)

**Crate:** `crates/cortex-benches`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit Criterion benches, CI perf gate, TWAG token harness, env/freshness guards. Fix high-severity defects, actualize README + create AGENTS.md, write project-wide `effectiveness.md`, close ledger.

## Focus areas

- Hermeticity of `CacheHierarchy` (must not write `~/.cortex/cache`)
- `l2_hit` measurement correctness (L1 promote)
- `check_perf_regression.py` p95 vs median
- Empty parse fixture silent false green
- Env gates / freshness helpers alignment with system contracts
- Coverage map of benches vs production hot paths

## Checklist

- [x] Baseline `cargo test -p cortex-benches` green
- [x] Deep-read benches + perf checker + README
- [x] Write findings / fixes / review
- [x] Fix Critical + Important
- [x] README + AGENTS.md
- [x] effectiveness.md + ledger + memory

## Exit criteria

1. Critical/Important closed.
2. Unit tests green; fixed benches compile.
3. Docs current; effectiveness synthesis complete; all crates DONE in ledger.
