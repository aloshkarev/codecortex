# Implementation Plan — Architecture Metrics + Crate Audit

**Branch:** `feature/architecture-metrics-and-crate-audit`  
**Worktree:** `.worktrees/architecture-metrics-and-crate-audit`  
**Spec:** `docs/superpowers/specs/2026-07-19-architecture-quality-metrics-design.md`

## Wave 0

- [x] Worktree + branch
- [ ] Design spec (this folder)
- [ ] SDD ledger reset for this program
- [ ] Index repair

## Wave 1 — Metrics (SDD tasks)

### Task 1: Fix abstractness + strengthen from_context
- Compute A from type kinds in module
- Improve dependency/field-access wiring; document approximations in warnings
- Tests: stable core vs unstable leaf golden modules
- Files: `crates/cortex-analyzer/src/coupling.rs`, possibly `context.rs`

### Task 2: Halstead + Maintainability Index
- Add `crates/cortex-analyzer/src/metrics/{mod.rs,halstead.rs,maintainability.rs}`
- Reuse cortex-core cyclomatic/cognitive where possible
- Unit tests with fixed snippets → expected MI
- Files: new metrics module, `lib.rs` exports

### Task 3: ArchitectureQualityReport aggregator
- `ArchitectureAnalyzer::analyze(context, filters, budget) -> Report`
- Hotspots: high D, rigid (high Ca+I), low MI, cycles
- Cap by budget_tokens
- Files: `crates/cortex-analyzer/src/architecture.rs` (new)

### Task 4: CLI `cortex analyze architecture`
- Path filter parity, JSON + human table
- Files: `crates/cortex-cli/src/main.rs` (analyze subcommands)

### Task 5: MCP `analyze_architecture`
- Schema + freshness gating; catalog/recommend_tools
- Files: `crates/cortex-mcp/` handlers + tool registration

### Task 6: Contract tests
- Analyzer + CLI smoke + MCP handler shape/freshness

## Wave 2 — Crate audits (one task each)

7. cortex-core  
8. cortex-vector  
9. cortex-pipeline (document stubs only)  
10. cortex-parser  
11. cortex-graph  
12. cortex-a2a  
13. cortex-analyzer (hygiene only)  
14. cortex-indexer  
15. cortex-watcher  
16. cortex-mcp  
17. cortex-cli  
18. cortex-benches  

Severity gate: Must fix Critical/Important only.

## Wave 3 — Effectiveness (max 3 Important per crate from ledger)

19+. Per-crate effectiveness tasks from Wave 2 notes

## Wave 4 — Docs

- AGENTS.md (local), DEVPLAN.md, README.md, crate READMEs
- Final whole-branch review
