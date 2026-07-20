# Self-review — cortex-indexer

Audit: `crate-audit-2026-07-20-cac866a7`

## Critical findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| C1 | Partial discovery mass-deletes graph | **addressed** | Complete-scan gate + regression test |

## Important findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| I1 | IMPORTS missing Module endpoints | **addressed** | Module placeholder upsert before edge flush |

**Open Critical/Important count: 0**

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| resolve `unwrap_or(0)` | memory advice |
| mtime skip without hash | intentional; AGENTS note |
| delete-only full discover | perf; memory advice |

## Verification

```text
cargo test -p cortex-indexer -- --test-threads=1
# 112 unit + 6 doctest ok
```

## Docs delivered

- README + AGENTS.md
- Audit artifacts under `…/crates/cortex-indexer/`
