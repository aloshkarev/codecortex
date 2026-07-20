# Subplan — cortex-core (Wave 0)

**Crate:** `crates/cortex-core`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit the foundation crate for CodeCortex: shared models, config, path scope, A2A/MCP config types, ignore walking, git helpers, complexity/tokens. Map public API, verify tests, fix high-severity defects, actualize README + create AGENTS.md, append A2A memory.

## Checklist

- [x] Baseline tests: `cargo test -p cortex-core -- --test-threads=1`
- [x] Deep-read `lib.rs`, `config.rs`, `path_scope.rs`, `a2a_config.rs`, `model.rs` (+ related modules)
- [x] Map public API (feature-gated `full` / `exact-tokens`)
- [x] Write `findings.md` with severity + file:line evidence
- [x] Fix Critical + Important in workspace main tree
- [x] Re-run tests after fixes
- [x] Write `fixes.md`
- [x] Actualize `crates/cortex-core/README.md`
- [x] Create `crates/cortex-core/AGENTS.md`
- [x] Append cortex-core section to audit `memory.md`
- [x] Write `review.md` (zero open Important)

## Exit criteria

1. All Critical/Important findings Status: addressed (or documented wontfix with rationale in review).
2. `cargo test -p cortex-core -- --test-threads=1` passes.
3. README reflects what runs today (surface, deps, limits, test command).
4. AGENTS.md present with when-to-use, invariants, entrypoints, tests, handoff.
5. memory.md has Decision/Finding/Constraint/Advice for cortex-core.
6. review.md closes every Important finding.

## Public API map (pre-fix)

| Area | Module | Key exports |
| --- | --- | --- |
| Always | `model`, `language`, `error`, `complexity` | `CodeNode`, `CodeEdge`, `EntityKind`, `EdgeKind`, `IndexFreshness`, `Language`, `CortexError`, cyclomatic/cognitive |
| `full` | `config` | `CortexConfig`, profiles, pool/vector/llm, migrate/validate |
| `full` | `path_scope` | `AnalyzePathFilters` |
| `full` | `a2a_config` / `a2a_blackboard` | `A2aConfig`, roles/workflows, `A2aBlackboard`, `insight_id` |
| `full` | `mcp_config` | `McpConfig`, tools/network |
| `full` | `ignore` / `index_scope` | `CortexIgnoreWalker`, `graph_repository_path_for_index` |
| `full` | `git` / `project` | `GitOperations`, `ProjectState`, branch index types |
| `exact-tokens` | `tokens` | `count_tokens` (cl100k or chars/4) |

## Test baseline (pre-fix)

- Unit: 161 passed
- Integration: cortexignore 5, gitignore_oracle 1 (+1 ignored), graph_index_scope 3
- Doc-tests: 5 passed
- Overall: **ok**
