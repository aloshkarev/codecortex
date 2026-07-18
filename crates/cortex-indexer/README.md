# cortex-indexer

`cortex-indexer` scans repositories, parses source files, and writes graph data.

## Responsibilities

- File discovery and language routing
- Symbol/relationship extraction via parser crate
- Graph persistence through `cortex-graph`
- **Scoped path freshness** — hash watermark checks for `include_paths` (may be `stale` when repo-wide graph is `fresh`)
- Build-system detection for repository metadata
- Indexing reports with counts and timing

Repository paths are canonicalized via `graph_repository_path_for_index` before BranchIndex writes (MCP `resolve_repo_scope`).

## Recent updates

- Hash-cache incremental runs detect files removed since the last index (sled cache vs discovery) and emit graph deletes plus `FileTombstone` records.
- Forced branch rebuilds on small repos (`≤96` files) delete the previous branch graph **before** parse so inline node writes are not wiped by a post-parse branch delete.
- Deferred force+branch rebuilds (large repos) still delete the branch graph after parse so timeouts do not erase a healthy index.
- Index timeouts mark the existing `BranchIndex` stale via `mark_branch_index_stale` instead of promoting a partial snapshot.
- Indexing resolves additional placeholder targets for navigation edges (`TYPE_REFERENCE`, `FIELD_ACCESS`) in addition to calls.
- Added type-reference reconciliation pass so parser-emitted type references are linked to concrete graph nodes.
- This improves downstream navigation precision for `go_to_definition`, `find_usages`, and branch structural analysis.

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
cortex list
cortex stats
```

## Test

```bash
cargo test -p cortex-indexer -- --test-threads=1
```
