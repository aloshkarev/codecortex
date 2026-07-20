# Self-review — cortex-vector

Audit: `crate-audit-2026-07-20-cac866a7`

## Important findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| I1 | HybridSearch docs claimed GraphClient | **addressed** | Docs rewritten; GraphContext reserved for upper layers |

**Open Important count: 0**

## Critical

None found.

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| JsonStore full rewrite / unbounded | Prefer LanceStore; memory advice |
| Fixed 1536 embedding dim | Contract in AGENTS.md |
| Free-form kind strings | Document casing contract |

## Verification

```text
cargo test -p cortex-vector -- --test-threads=1
# 51 lib ok (Lance I/O ~90s)
```

## Docs delivered

- README + AGENTS.md actualized/created
- Audit artifacts under `…/crates/cortex-vector/`
