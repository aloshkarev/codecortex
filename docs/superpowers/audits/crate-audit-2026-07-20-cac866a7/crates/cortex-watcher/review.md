# Self-review — cortex-watcher

Audit: `crate-audit-2026-07-20-cac866a7`

## Critical findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| C1 | max_parallel `>=` throttles all solo jobs | **addressed** | `>` + regression test |

## Important findings — closure

None additional beyond C1 (daemon enqueue path).

**Open Critical/Important count: 0**

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| coalesce first-kind | SmartWatch uses exists(); memory |
| unused coalesce_window_ms | memory |
| notify → always Modified | memory |
| FilterStats not updated | memory |

## Verification

```text
cargo test -p cortex-watcher -- --test-threads=1
# 105 unit + 3 doctest ok
```

## Docs delivered

- README + AGENTS.md
- Audit artifacts under `…/crates/cortex-watcher/`
