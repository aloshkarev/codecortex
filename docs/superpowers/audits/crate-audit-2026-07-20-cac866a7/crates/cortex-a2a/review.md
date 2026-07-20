# Self-review — cortex-a2a

Audit: `crate-audit-2026-07-20-cac866a7`  
Reviewer role: Wave 2 auditor (same agent)

## Important findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| I1 | External base_path hardcode vs config | **addressed** | Shared helpers; config-driven |

**Open Important count: 0**

## Critical

None found.

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| Async external dispatch no poll | memory: workflows use dispatch_sync |
| Hub 10k event ring | memory advice |

## Verification

```text
cargo test -p cortex-a2a -- --test-threads=1   # green
cargo test -p cortex-cli --test a2a_workflows_e2e -- --test-threads=1  # 3 pass
```

## Docs delivered

- `crates/cortex-a2a/README.md` actualized
- `crates/cortex-a2a/AGENTS.md` created
- Audit artifacts under `docs/superpowers/audits/crate-audit-2026-07-20-cac866a7/crates/cortex-a2a/`
