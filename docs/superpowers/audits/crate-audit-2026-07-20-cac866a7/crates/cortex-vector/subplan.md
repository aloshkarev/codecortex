# Subplan — cortex-vector (Wave 1)

**Crate:** `crates/cortex-vector`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only

## Mission

Audit embedding providers + vector stores (LanceDB / JSON) + hybrid ranking. Verify kind/freshness metadata contracts, unbounded growth notes, docs accuracy vs “graph hybrid” claims.

## Checklist

- [x] Baseline tests: `cargo test -p cortex-vector -- --test-threads=1`
- [x] Deep-read `lib.rs`, `schema.rs`, `json_store.rs`, `lancedb_store.rs`, `hybrid.rs`, `embedder.rs`
- [x] Write findings / fixes / review
- [x] Fix Critical + Important
- [x] README + AGENTS.md
- [x] Append memory.md

## Public API map

| Area | Key exports |
| --- | --- |
| Store trait | `VectorStore` (upsert, search, filter, evict) |
| Backends | `LanceStore` (feature `lancedb`), `JsonStore` |
| Embedders | `OpenAIEmbedder`, `OllamaEmbedder`, `HashEmbedder`, `StaticEmbedder`, `FallbackEmbedder` |
| Hybrid | `HybridSearch`, `HybridResult`, `SearchType` |
| Schema | `VectorDocument`, `VectorMetadata`, `FRESHNESS_METADATA_KEY` |
| Helpers | `mark_documents_fresh`, `evict_stale_chunks_for_documents`, `evict_paths_from_store` |

## Test baseline

- Lib: 51 passed (LanceDB tests ~90s wall with I/O)
