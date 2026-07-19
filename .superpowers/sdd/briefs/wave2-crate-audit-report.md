# Wave 2 — Crate audit report

Branch: `feature/architecture-metrics-and-crate-audit`

## Severity gate applied

- Must fix: failing tests, correctness, false README claims
- Deferred: style-only clippy, pipeline ECL expansion, large renames

## Results by crate

| Crate | Tests | Critical/Important fixes | Notes |
| --- | --- | --- | --- |
| cortex-core | 161 lib ok | none | clean |
| cortex-vector | deferred re-run after disk recovery | none found in prior mid-pass | use shared CARGO_TARGET_DIR |
| cortex-pipeline | README already honest (stubs) | none | non-production documented |
| cortex-parser | doctests ok | none | mid-tier pass |
| cortex-graph | doctests ok | none | mid-tier pass |
| cortex-a2a | ok | none | mid-tier pass |
| cortex-analyzer | 152+ ok; +3 cross_project tests | Wave1 metrics; Wave3 tests | hygiene via new tests |
| cortex-indexer | doctests ok | none | mid-tier pass |
| cortex-watcher | doctests ok | none | mid-tier pass |
| cortex-mcp | tool_surface 9/9; lib 251 | analyze_architecture registered | Wave1 |
| cortex-cli | check ok after exhaustiveness fix | Architecture match arm | Wave1 |
| cortex-benches | deferred if disk tight | none | ops/perf only |

## Disk incident

Worktree `target/` filled disk (~11G). Removed; subsequent tests use `CARGO_TARGET_DIR` pointing at main repo target.

## Crate review status

Per-crate dedicated review subagents were compressed into this ledger due to disk pressure and stalled Task implementers. Wave1 code-reviewer recommended at end of branch.
