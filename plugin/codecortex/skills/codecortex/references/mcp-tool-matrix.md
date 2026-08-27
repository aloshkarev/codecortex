# MCP tool matrix (compact)

Authoritative per-tool metadata lives in `codecortex://tools/catalog`, `get_tool_guidance`, and `cortex mcp tools --metadata`. This table is for quick routing only.

| Category | Start here | Minimum index tier | Notes |
| --- | --- | --- | --- |
| Preflight / trust | `check_health` → `index_status` | `none` | Always before impact claims |
| Routing help | `recommend_tools` | `none` | Cheaper than full catalog |
| Indexing / watch | `add_code_to_graph`, `watch_directory` | `none` (writes index) | Background class |
| Search / localize | `find_code` | `graph` | Bounded snippets |
| Relationships | `analyze_code_relationships` or thin: `find_overrides`, `class_hierarchy`, `module_dependencies`, `find_call_chain` | `graph` | Expensive; scope with include_paths |
| Impact | `get_impact_graph`, `search_logic_flow` | `graph` | Scope first |
| Navigation | `go_to_definition`, `find_all_usages`, `quick_info` | `graph` | Cheap to bounded |
| Architecture | `analyze_architecture`, `check_architecture_drift` | `graph` | `top_n:0` + `budget_tokens:0` = full project; drift is shrink-only and freshness-gated |
| Telemetry | `find_span_emitters`, `list_telemetry_spans`, `check_span_coverage` | `graph` | span name → file/name/line; coverage reports `dynamic_span_sites` |
| Implementer pack | `build_fix_task` | `graph` | one call: symbols + blast + tests + forbidden_paths; respect freshness |
| Quality | `analyze_code_smells`, `find_dead_code`, `calculate_cyclomatic_complexity`, `analyze_refactoring` | `none`/`graph` | Smells scan source; dead-code needs graph |
| Vector / hybrid | `vector_search_hybrid` | `vector` | NL discovery; graph_context is optional CALLS enrichment |
| Agent context | `get_patch_context`, `get_delta_context`, `get_context_capsule` | `graph` or hybrid | Token budgets |
| Workspace autoconfig | `manage_codecortex` actions: bootstrap, update, status, detect_editors | `none` | Cursor merge + Hermes `~/.hermes/config.yaml` |
| Project / multi-repo | `list_projects`, cross-project tools | `project` / `graph` | Set project first |
| Jobs / diagnostics | `list_jobs`, `diagnose`, `explain_index_freshness` | `none` | After background index |

## CLI analyze ↔ MCP

| CLI `cortex analyze …` | MCP |
| --- | --- |
| architecture | `analyze_architecture` / `check_architecture_drift` |
| smells | `analyze_code_smells` |
| complexity | `calculate_cyclomatic_complexity` |
| dead-code | `find_dead_code` |
| callers / callees | `analyze_code_relationships` query_type |
| overrides | `find_overrides` |
| hierarchy | `class_hierarchy` |
| deps | `module_dependencies` |
| chain | `find_call_chain` |
| review | `pr_review` |
| branch-diff | `branch_structural_diff` |

Cost classes: `cheap` < `bounded` < `expensive` < `background`. Prefer the cheapest tool that can answer the question.

## Editor update

```bash
cortex workspace update --targets cursor,hermes
cortex mcp config --for hermes -w --update
cortex workspace status
```
