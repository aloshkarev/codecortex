# Subplan — cortex-cli (Wave 5)

**Crate:** `crates/cortex-cli`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit CLI binary: find/analyze scoping, index/MCP entrypoints, A2A e2e host contracts. Fix high-severity defects, actualize README + create AGENTS.md, append memory.

## Focus areas

- `run_find` / `run_analyze` repository scope
- Architecture analyze path (project root vs path filter)
- A2A workflows e2e (`primary_workflow_artifact`)
- Live analyze matrix (env-gated)

## Checklist

- [x] Baseline tests green (non-live + a2a e2e)
- [x] Deep-read find/analyze scope
- [x] findings / fixes / review
- [x] Fix Critical + Important
- [x] README + AGENTS.md
- [x] memory.md

## Exit criteria

1. Critical/Important closed.
2. Tests green.
3. Docs current.
