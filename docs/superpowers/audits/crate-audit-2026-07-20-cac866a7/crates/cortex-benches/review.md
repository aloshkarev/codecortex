# Review — cortex-benches

Audit: `crate-audit-2026-07-20-cac866a7`

## Critical findings — closure

None raised.

## Important findings — closure

| Finding | Status |
| --- | --- |
| Hierarchy benches wrote `~/.cortex/cache` | addressed |
| `l2_hit` measured L1 after promote | addressed |
| Perf checker used median as “p95” | addressed |
| Empty parse fixture silent no-op | addressed |

**Open Critical/Important count: 0**

## Minors left open

- `criterion::black_box` deprecation warnings
- Synthetic `fn:` bulk node IDs
- Vector smoke runtime-per-iter overhead
- Machine-local default TWAG path

## Test evidence

- `cargo test -p cortex-benches -- --test-threads=1` → 3 pass
- Fixed benches compile under test profile
- `check_perf_regression.py` syntax-checked

## Docs

- README actualized; AGENTS.md created
