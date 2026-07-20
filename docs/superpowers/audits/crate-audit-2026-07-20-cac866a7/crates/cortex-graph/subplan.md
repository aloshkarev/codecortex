# Subplan — cortex-graph (Wave 2)

**Crate:** `crates/cortex-graph`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit FalkorDB client / bulk write / blackboard / timeouts. Map public API, verify tests (unit + live when available), fix high-severity defects, actualize README + create AGENTS.md, append A2A memory.

## Focus

- bulk upsert (`UNWIND`, write pool sharding)
- labels vs `n.kind` property casing
- A2A blackboard writer
- query timeouts (TimeoutExecutor + live GRAPH.QUERY)

## Checklist

- [x] Baseline tests: `cargo test -p cortex-graph -- --test-threads=1`
- [x] Deep-read client, falkordb, writer, blackboard, timeout, cross_project, schema
- [x] Write findings.md
- [x] Fix Critical + Important
- [x] Re-run tests after fixes
- [x] Write fixes.md
- [x] Actualize README.md
- [x] Create AGENTS.md
- [x] Append memory.md
- [x] Write review.md

## Exit criteria

1. Critical/Important addressed
2. Tests green
3. README + AGENTS current
4. memory.md constraints for indexer/analyzer/a2a
