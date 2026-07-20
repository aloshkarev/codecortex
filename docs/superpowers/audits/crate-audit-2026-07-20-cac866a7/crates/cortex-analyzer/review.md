# Review — cortex-analyzer

Audit: `crate-audit-2026-07-20-cac866a7`

## Critical findings — closure

None raised.

## Important findings — closure

| Finding | Status |
| --- | --- |
| `raw_query_scoped` double WHERE | addressed |
| Unscoped helper queries | addressed |

**Open Critical/Important count: 0**

## Critical

None.

## Minors left open

- IMPORTS CALLS fallback for legacy graphs
- Metric approximations (documented)
- Smell detector HashMap unwrap nits

## Test evidence

- `cargo test -p cortex-analyzer --lib -- --test-threads=1` → **178 passed**
- Prior session: live architecture / analyze matrix green when FalkorDB index populated

## Docs

- README actualized (architecture surfaces already accurate)
- `AGENTS.md` created
