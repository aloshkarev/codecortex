# Fixes — cortex-cli

## Important — scope `run_find`

| Item | Detail |
| --- | --- |
| Files | `crates/cortex-cli/src/main.rs` `run_find` |
| Change | Apply `with_repository_scope(repository_path, branch)` for Single/Explicit project; `find_code` no longer relies on path CONTAINS of the absolute repo key. |

## Verification

```bash
cargo test -p cortex-cli --tests -- --test-threads=1
# a2a e2e 3 pass; live matrix env-gated
```
