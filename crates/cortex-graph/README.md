# cortex-graph

FalkorDB graph client and query helpers for CodeCortex code intelligence.

## Overview

Stores code entities as `:CodeNode` plus a PascalCase type label (`:Function`, `:Struct`, …), relationships with uppercase types (`CALLS`, `CONTAINS`, …), branch index metadata, and optional A2A blackboard nodes.

## Features

- **GraphClient** — connect (single or write pool), Cypher, health check
- **Bulk indexing** — `UNWIND` node/edge upserts; optional concurrent node chunks via `NodeWriter`
- **Schema** — indexes/constraints, branch index, file tombstones, A2A schema
- **BlackboardWriter** — `AgentInsight` / `A2aSession` / `MUTATION_HINT`
- **BundleStore** — MessagePack `.ccx` export/import
- **Timeouts** — each `GRAPH.QUERY` defaults to **300s**; `TimeoutExecutor` available for caller-side typed budgets
- **Cross-project** — multi-repo Cypher helpers (`CrossProjectQueryBuilder`)

## Kind / label casing

| Surface | Format | Example |
| --- | --- | --- |
| Cypher labels | PascalCase `cypher_label()` | `:Function` |
| Property `n.kind` | same PascalCase | `"Function"` |
| Rel types | SCREAMING | `:CALLS` |
| Property `r.kind` | PascalCase Debug-style | `"Calls"` |

Do **not** filter `n.kind = 'FUNCTION'` against a graph written by this crate — use `'Function'` (or dual-accept both if reading legacy data).

## Usage

### Connect

```rust
use cortex_graph::GraphClient;
use cortex_core::CortexConfig;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let config = CortexConfig::default();
    let client = GraphClient::connect(&config).await?;
    let _ = client.health_check().await?;
    Ok(())
}
```

### Bulk write

```rust
use cortex_graph::{GraphClient, NodeWriter};

async fn index(client: GraphClient, nodes: &[cortex_core::CodeNode]) -> cortex_core::Result<()> {
    let writer = NodeWriter::new(client, 512);
    writer.write_nodes_concurrent(nodes, 4).await
}
```

### Blackboard

```rust
use cortex_graph::BlackboardWriter;

async fn insight(bb: &BlackboardWriter) -> cortex_core::Result<()> {
    bb.ensure_schema().await?;
    bb.upsert_session("s1", "c1", "working").await
}
```

## Configuration

`~/.cortex/config.toml`:

```toml
backend_type = "falkordb"
falkordb_uri = "falkor://127.0.0.1:6379"
falkordb_graph = "codecortex"
falkordb_write_pool_size = 4
falkordb_bulk_index_include_source = false
```

## Tests

```bash
cargo test -p cortex-graph -- --test-threads=1
```

Docker bulk smoke:

```bash
RUN_DOCKER_INTEGRATION=1 cargo test -p cortex-graph --test falkordb_bulk_upsert_smoke -- --ignored
```

## Security

Prefer parameterized APIs (`query_with_param`, bulk `$batch`). Avoid string-interpolating untrusted input into Cypher.

## Recent updates

- `n.kind` writes use `EntityKind::cypher_label()` (PascalCase).
- Cross-project repo stats count `Function` / `Class` kinds correctly.
- FalkorDB `GRAPH.QUERY` wall timeout default 300s (`DEFAULT_GRAPH_QUERY_TIMEOUT`).
- BranchIndex dual freshness labels for MCP `index_status`.
