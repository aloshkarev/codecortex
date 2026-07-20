# Subplan — cortex-mcp (Wave 5)

**Crate:** `crates/cortex-mcp`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit MCP tool surface, repo scoping, A2A host wiring, destructive safety. Fix high-severity defects, actualize README + create AGENTS.md, append memory.

## Focus areas

- Analyzer tool scoping (`scoped_analyzer_for_filters`)
- `find_tests` Cypher (path vs repository_path, parameterization)
- Freshness gates / architecture tool (already fixed earlier)
- Oracles cover exported tools (already fixed)
- A2A hub uses `primary_workflow_artifact` via cortex-a2a

## Checklist

- [x] Baseline lib + critical integration tests green
- [x] Deep-read handler scoping + find_tests + complexity
- [x] Write findings / fixes / review
- [x] Fix Critical + Important
- [x] README + AGENTS.md
- [x] memory.md

## Exit criteria

1. Critical/Important closed.
2. Tests green (lib + semantic description + surface matrix + contracts).
3. Docs current.
