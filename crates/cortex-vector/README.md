# cortex-vector

Vector storage and embedding providers for CodeCortex semantic retrieval.

> **Workspace note:** Not in root `[workspace].members`, but path-dep of CLI/MCP/benches. Test with `cargo test -p cortex-vector` or `--manifest-path crates/cortex-vector/Cargo.toml`.

## Core pieces

| Piece | Role |
| --- | --- |
| `VectorStore` | Async trait: upsert, search, filter, delete, health |
| `LanceStore` | Default embedded backend (`lancedb` feature, on by default) |
| `JsonStore` | Simple JSON file store (dev / small corpora) |
| `Embedder` | OpenAI, Ollama, hash/test, static, fallback |
| `HybridSearch` | Vector search + **in-crate** RRF / intent / freshness re-ranking |

**Not in this crate:** FalkorDB graph traversal. `HybridResult.graph_context` is always `None` here; MCP/CLI may join graph hits after the fact.

**Graph vs vector freshness:** structural tools can be `fresh` while vector is `unknown`/`stale` → overall `partial` until `cortex vector-index` completes.

## Metadata contracts

| Field | Convention |
| --- | --- |
| `kind` | Free-form string; tests/index paths often use **lowercase** (`function`, `file`). Filters must match write casing. Hybrid ranking lowercases before intent match. |
| `freshness` | Key `FRESHNESS_METADATA_KEY` (`"freshness"`); values align with `IndexFreshness::as_str()` (`fresh`, `stale`, `partial`, `warming`, `unknown`) |
| embedding dim | Stores validate **`EMBEDDING_DIMENSION` = 1536** |

## Typical flow

1. Embed code chunks (`Embedder`).
2. `mark_documents_fresh` / upsert (batch evicts prior revision for same repo/path/branch).
3. Search by similarity; optional `HybridSearch` re-rank.
4. Cross-repo helpers: `search_across_repositories`, `find_similar_across_projects`, `search_in_repository_and_branch`.

## Example

```rust
use cortex_vector::{LanceStore, VectorStore, MetadataValue};
use std::collections::HashMap;

#[tokio::main]
async fn main() -> Result<(), cortex_vector::VectorError> {
    let store = LanceStore::open("./vectors").await?;
    let mut meta = HashMap::new();
    meta.insert("name".to_string(), MetadataValue::from("authenticate"));
    meta.insert("kind".to_string(), MetadataValue::from("function"));
    store.upsert("node-1", vec![0.1; 1536], meta).await?;
    let _hits = store.search(vec![0.1; 1536], 10).await?;
    Ok(())
}
```

## CLI / MCP entrypoints

- `cortex vector-index`, `cortex search`
- MCP: `vector_index_repository`, `vector_search`, etc.

## Tests

```bash
cargo test -p cortex-vector -- --test-threads=1
# LanceDB tests touch disk; allow ~2 minutes on cold cache
```

## Features

| Feature | Default | Notes |
| --- | --- | --- |
| `lancedb` | yes | LanceDB + Arrow |
