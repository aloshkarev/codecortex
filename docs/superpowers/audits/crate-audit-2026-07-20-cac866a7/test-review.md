# Test correctness review — crate-audit-2026-07-20-cac866a7

## Unit / integration (no live graph required)

| Crate | Result |
| --- | --- |
| cortex-core | pass |
| cortex-a2a | pass |
| cortex-analyzer (lib) | 176 pass |
| cortex-indexer | pass |
| cortex-pipeline | pass |
| cortex-benches | pass |
| cortex-cli (tests) | pass (ignored = env-gated only) |
| cortex-mcp (tests) | **fixed** then pass |
| cortex-parser | 78+ pass |
| cortex-graph | pass (ignored = optional live) |
| cortex-vector | 51+ pass |
| cortex-watcher | 104 pass |

## Failures found and fixed

### 1. cortex-mcp — `oracles_cover_all_exported_tools`

- **Cause:** Tool `analyze_architecture` exported in `tool_names()` but missing from `tests/mcp_semantic/oracles.json`.
- **Fix:** Added oracle entry (tier graph, pr+nightly) after `calculate_cyclomatic_complexity`.
- **Verify:** `cargo test -p cortex-mcp --test mcp_semantic_description` → 2/2 pass.

### 2. Live architecture / analyze matrix — empty graph

- **Cause:** FalkorDB `codecortex` graph had only 2 Function nodes (index wiped / incomplete), not a logic bug.
- **Fix:** `cortex-cli index . --project <codecortex> --force` → ~5k functions, 53k symbols.
- **Verify:**
  - `architecture_live` 3/3 pass
  - `analyze_codecortex_live` 1/1 pass (16 tools)

## A2A e2e (correctness of host contracts)

| Test | Result |
| --- | --- |
| a2a_workflows_e2e (patch_plan, impact_review, pr_review) | pass |
| a2a_consensus_deadlock | pass |
| impact_review graph-backed (`CORTEX_TEST_GRAPH=1`) | pass |

## Test quality notes (not bugs)

- Live tests **correctly fail** when index empty (`functions=0`) — preferred over silent skip when `CORTEX_LIVE_*=1`.
- Integration language matrix / real integration remain env-gated (`CORTEX_INTEGRATION_ENABLE`).
- `shared-deps` empty with single-repo / no IMPORTS is expected.

## Per-crate action items remaining (docs audit)

Wave agents may still be writing AGENTS.md/findings; code tests are green after the above fixes.
