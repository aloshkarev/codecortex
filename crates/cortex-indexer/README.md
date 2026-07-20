# cortex-indexer

Production indexing: discover sources, parse with tree-sitter, write FalkorDB graph data, maintain sled hash cache and branch watermarks.

## Responsibilities

- File discovery (`CortexIgnoreWalker`, include/exclude, language gate)
- Parallel parse batches (Rayon + optional parse/write pipeline)
- Incremental hash-cache skips and **complete-scan** deletion inference
- Explicit change plans (`IndexChangePlan`) for watch / git-diff partial updates
- Branch-aware force rebuilds (wipe-before-parse vs deferred node spill)
- Edge spill (MessagePack) + CallTarget / **Module** placeholder upserts before edge flush
- Call / type-reference / field-access resolution
- Optional reach index and clone detection
- Scoped path freshness for agent include_paths
- Build-system detection metadata
- Indexing reports with phase timings

Repository paths are canonicalized via `graph_repository_path_for_index` before BranchIndex writes (MCP `resolve_repo_scope`).

## Incremental correctness

| Mode | Discovery | Auto-delete from hash cache |
| --- | --- | --- |
| Full / force full tree | full scan | **yes** (paths missing from discovery) |
| Incremental, no plan | full scan | **yes** (paths missing from discovery) |
| Explicit `changed_files` (watch / git-diff) | only listed files | **no** — use `deleted_files` |
| `include_files` / max_files truncated | partial | **no** |

Timeouts skip reach/clones/edge materialization and call resolve, skip cache/BranchIndex promotion, and mark the branch index stale. Branch watermarks cover the full non-deleted hash-cache set for the branch, not only files reparsed in the run.

## Branch wipe

- Forced branch rebuilds on small repos (`≤96` files) or `index_force_delete_branch_before_parse` / `wipe_branch_first`: delete previous branch graph **before** parse.
- Deferred force+branch (large repos without wipe-first): delete **after** parse so timeouts do not erase a healthy index; nodes spill then replay.

## Graph edge endpoints

- `call_target:*` → bulk CallTarget upsert, then resolve CALLS / TYPE_REFERENCE / FIELD_ACCESS
- `module:*` (IMPORTS) → Module `CodeNode` upsert so edge MATCH does not drop imports

## Example

```rust
use cortex_indexer::{Indexer, IndexConfig};
use cortex_graph::GraphClient;

async fn run(client: GraphClient) -> anyhow::Result<()> {
    let indexer = Indexer::with_config(
        client,
        IndexConfig {
            timeout_secs: 300,
            batch_size: 500,
            max_files: 0,
            ..Default::default()
        },
    )?;
    let report = indexer.index_path("/path/to/repo").await?;
    println!("Indexed {} files", report.indexed_files);
    Ok(())
}
```

## CLI usage

```bash
cortex index /path/to/repo --force
cortex index /path/to/repo --mode incremental-diff
cortex list
cortex stats
```

## Test

```bash
cargo test -p cortex-indexer -- --test-threads=1
```

Current: **114** unit tests + **6** doctests.

See also: [AGENTS.md](./AGENTS.md).
