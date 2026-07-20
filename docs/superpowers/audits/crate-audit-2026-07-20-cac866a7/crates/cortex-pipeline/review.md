# Self-review — cortex-pipeline

Audit: `crate-audit-2026-07-20-cac866a7`

## Important findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| I1 | Unbounded directory extract | **addressed** | `max_files` default 50k + warning + test |
| I2 | `context.complete` only LoadStage | **addressed** | `Pipeline::run` sets complete on success |

**Open Important count: 0**

## Critical

None found.

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| entity_type `"module"` lowercase | stub contract; AGENTS note |
| Cognify substring heuristics | experimental; memory advice |
| Ignored doctest | memory advice |

## Verification

```text
cargo test -p cortex-pipeline -- --test-threads=1
# 46 unit ok
```

## Docs delivered

- README + AGENTS.md
- Audit artifacts under `…/crates/cortex-pipeline/`
