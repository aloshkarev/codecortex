# Subplan — cortex-a2a (Wave 2)

**Crate:** `crates/cortex-a2a`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit A2A hub, bus, external roles, cooperation artifacts, workflows. Keep `a2a_workflows_e2e` green. Fix high-severity defects, actualize README + create AGENTS.md, append memory.

## Focus

- `primary_workflow_artifact` (already correct — verify)
- bus drops / backpressure
- external role HTTP paths
- workflow e2e host contract

## Checklist

- [x] Baseline tests: `cargo test -p cortex-a2a -- --test-threads=1`
- [x] `cargo test -p cortex-cli --test a2a_workflows_e2e` green
- [x] Deep-read hub, bus, cooperation, gateway, external, supervisor
- [x] Write findings.md
- [x] Fix Critical + Important
- [x] Re-run tests
- [x] Write fixes.md / review.md
- [x] README + AGENTS
- [x] memory.md

## Exit criteria

1. Critical/Important closed
2. a2a crate tests + workflows e2e green
3. Docs + memory constraints for mcp/cli
