# Subplan — cortex-analyzer (Wave 4)

**Crate:** `crates/cortex-analyzer`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit graph-backed analysis (callers/deps/architecture/smells/navigation/review). Fix high-severity correctness defects, actualize README + create AGENTS.md, append A2A memory.

## Focus areas

- Cypher scoping (`with_repository_scope` / `raw_query_scoped`)
- Architecture metrics (already delivered earlier this program — verify)
- Kind casing dual-accept (PascalCase writes from graph)
- IMPORTS fallbacks after indexer Module placeholders
- Public API surface for MCP/CLI

## Checklist

- [x] Baseline tests: `cargo test -p cortex-analyzer --lib` (176 → 178)
- [x] Deep-read `analyzer.rs`, `architecture.rs`, `context.rs`, `coupling.rs`
- [x] Map public API (`lib.rs` re-exports)
- [x] Write `findings.md`
- [x] Fix Critical + Important
- [x] Re-run tests after fixes
- [x] Write `fixes.md`
- [x] Actualize README + create AGENTS.md
- [x] Append memory.md
- [x] Write `review.md`

## Exit criteria

1. All Critical/Important addressed.
2. Tests green.
3. README + AGENTS.md current.
4. memory.md section present.
