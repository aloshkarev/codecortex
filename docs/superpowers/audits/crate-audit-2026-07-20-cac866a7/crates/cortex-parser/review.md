# Self-review — cortex-parser

Audit: `crate-audit-2026-07-20-cac866a7`  
Reviewer role: Wave 1 leaf auditor (same agent)

## Important findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| I1 | Variable IDs used lowercase `var:` not `entity_id` | **addressed** | All variables go through `entity_id` → `Variable:`; fixtures + rust extract test |

**Open Important count: 0**

## Critical

None found.

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| Query::new expect per extract | memory advice; static invariant |
| parse_pool set_language expect | memory advice |
| param ID nested format | memory advice |
| workspace “extracted” comment | memory advice |

## Verification

```text
cargo test -p cortex-parser -- --test-threads=1
# 79 unit + 5 integration + 1 doctest — all ok
```

## Docs delivered

- `crates/cortex-parser/README.md` actualized
- `crates/cortex-parser/AGENTS.md` created
- Audit artifacts under `docs/superpowers/audits/crate-audit-2026-07-20-cac866a7/crates/cortex-parser/`
