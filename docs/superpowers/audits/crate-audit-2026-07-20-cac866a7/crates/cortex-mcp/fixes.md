# Fixes — cortex-mcp

## Important — scope complexity tool

| Item | Detail |
| --- | --- |
| Files | `crates/cortex-mcp/src/handler.rs` `calculate_cyclomatic_complexity` |
| Change | Use `scoped_analyzer_for_filters(req.include_paths)` |

## Important — `find_tests` repository_path + params

| Item | Detail |
| --- | --- |
| Files | `handler.rs` `find_tests` |
| Change | Replace path STARTS WITH + escape_cypher format strings with `query_with_params` on `repository_path = $repo`; symbol/pattern parameterized; LIMIT remains clamped integer. |

## Important — scope `get_test_context`

| Item | Detail |
| --- | --- |
| Files | `handler.rs` `get_test_context` |
| Change | `Analyzer::with_repository_scope(repo_path, None)` before `find_tests_for` |

## Verification

```bash
cargo test -p cortex-mcp --lib -- --test-threads=1   # 251
cargo test -p cortex-mcp --test mcp_semantic_description --test tool_surface_matrix --test contract_tests -- --test-threads=1
```
