# Fixes — cortex-analyzer

## Important — `inject_repo_where` for scoped raw queries

| Item | Detail |
| --- | --- |
| Severity | Important |
| Files | `crates/cortex-analyzer/src/analyzer.rs` |
| Change | Replaced brittle `raw_query_scoped` string splice with `inject_repo_where` that merges into an existing post-MATCH `WHERE` or inserts a new `WHERE` line before OPTIONAL/WITH. |
| Tests | `inject_repo_where_merges_existing_where`, `inject_repo_where_inserts_before_optional_match` |

## Important — repo scope on helper queries

| Item | Detail |
| --- | --- |
| Severity | Important |
| Files | `analyzer.rs` (`find_in_module`, `find_similar`, `find_tests_for`, `analyze_module`) |
| Change | All honor `merge_repo_params` when `with_repository_scope` is set. |

## Verification

```bash
cargo test -p cortex-analyzer --lib -- --test-threads=1
# 178 passed
```
