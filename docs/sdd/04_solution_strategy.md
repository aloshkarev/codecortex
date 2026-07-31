# 4. Solution Strategy

This section describes the core architectural decisions and fundamental solution approaches adopted by CodeCortex to achieve its requirements and quality goals.

---

## 4.1 Core Architectural Decisions

### Architectural Decision 1: Multi-Crate Rust Workspace Hierarchy
- **Decision**: Architect CodeCortex as a modular multi-crate Rust workspace with strict responsibility isolation.
- **Strategy**: Separate core domain models ([cortex-core](../../crates/cortex-core)), parallel indexing ([cortex-indexer](../../crates/cortex-indexer)), static analysis Cypher queries ([cortex-analyzer](../../crates/cortex-analyzer)), MCP server tool handlers ([cortex-mcp](../../crates/cortex-mcp)), A2A multi-agent hub ([cortex-a2a](../../crates/cortex-a2a)), and CLI binary ([cortex-cli](../../crates/cortex-cli)). The root `Cargo.toml` `members` array explicitly defines 9 workspace member crates, while 4 shared crates ([cortex-parser](../../crates/cortex-parser), [cortex-graph](../../crates/cortex-graph), [cortex-vector](../../crates/cortex-vector), [cortex-watcher](../../crates/cortex-watcher)) are path dependencies maintained under `crates/`.
- **Rationale**: Ensures compile-time dependency isolation, allows individual crate testing, and prevents cyclic dependencies.

### Architectural Decision 2: Parallel Dual-Engine AST Parsing Pipeline
- **Decision**: Combine Tree-sitter polyglot parsing with libclang C/C++ compiler-grade extraction under a Rayon parallel worker pool.
- **Strategy**: Dispatches file parsing across all available CPU threads using Rayon. Tree-sitter handles 14 languages via [cortex-parser](../../crates/cortex-parser); [cortex-clang](../../crates/cortex-clang) handles C/C++ AST overrides and Basic Block Control Flow Graphs (CFG) guarded by a process-wide `CLANG_MUTEX`. Sled DB (`hashes.db`) caches file hashes to skip unchanged files.
- **Rationale**: Delivers high indexing throughput ($>10,000\text{ LOC/sec}$) while retaining compiler-grade accuracy for complex C/C++ systems.

### Architectural Decision 3: High-Throughput FalkorDB UNWIND Sharding & Disk Edge Spill
- **Decision**: Persist property graph nodes and edges using UNWIND Cypher batching sharded over connection pools with fallback disk spill.
- **Strategy**: Nodes are written in batches of up to 4096 items directly to FalkorDB (listening by default at `falkor://127.0.0.1:6379`, host mapped to `6380:6379` in docker-compose) sharded across `falkordb_write_pool_size` connection handles. Edges generated during parsing are streamed to temporary disk spill files (`EdgeSpill`), sorted, and replayed in sharded UNWIND batches during post-processing via [cortex-graph](../../crates/cortex-graph).
- **Rationale**: Prevents memory exhaustion (OOM) during large repository indexing while maximizing Redis RESP socket write saturation.

### Architectural Decision 4: Token Bounding & In-Process Context Buffering
- **Decision**: Wrap all tool outputs in strict token envelope metadata (`Envelope<T>`) and buffer payloads $\ge 1\text{ KiB}$ to an in-process ring buffer.
- **Strategy**: Large tool outputs return a `response_id` handle with lightweight metadata. Downstream AI agents inspect and slice payload content on-demand via `ctx_peek`, `ctx_grep`, `ctx_slice`, and `ctx_stats` tools in [cortex-mcp](../../crates/cortex-mcp).
- **Rationale**: Completely eliminates LLM token bloat and context window saturation, saving millions of unnecessary tokens.

### Architectural Decision 5: Reciprocal Rank Fusion (RRF) Hybrid Search
- **Decision**: Fuse LanceDB vector similarity search with lexical BM25/TF-IDF keyword search using Reciprocal Rank Fusion.
- **Strategy**: Vector search in [cortex-vector](../../crates/cortex-vector) provides 1536-dimensional semantic matches; `tfidf.rs` in [cortex-mcp](../../crates/cortex-mcp/src/tfidf.rs) provides exact symbol keyword matches. The system combines ranks using:
  $$RRF(d) = \frac{1}{k + r_{vec}(d)} + \frac{1}{k + r_{lex}(d)}$$
  Resulting ranks are weighted by intent (`vector.rerank_weights` in `CortexConfig` in [config.rs](../../crates/cortex-core/src/config.rs)) and penalized if index freshness is stale.
- **Rationale**: Combines the precision of exact symbol lookups with the semantic recall of vector embeddings.

---

## 4.2 Fundamental Solution Approaches Matrix

| Goal / Requirement | Technical Approach | Components Involved | Architectural Trade-off |
|---|---|---|---|
| **Low Latency & High Throughput (QG-1)** | Rayon multi-threaded parsing + UNWIND connection sharding + sled hash caching + live filesystem watching. | [cortex-indexer](../../crates/cortex-indexer), [cortex-parser](../../crates/cortex-parser), [cortex-graph](../../crates/cortex-graph), [cortex-watcher](../../crates/cortex-watcher), `sled` | Increased disk I/O for sled hash DB and edge spill, but achieves $<50\text{ms}$ query latency. |
| **Zero Token Bloat (QG-2)** | Token envelope wrappers + ring response buffering for payloads $\ge 1\text{ KiB}$. | [cortex-mcp](../../crates/cortex-mcp) (`Envelope<T>`, `response_buffer.rs`) | Agents must issue explicit `ctx_peek`/`ctx_slice` calls for large results, trading an extra round-trip for massive token savings. |
| **Index Freshness & Safety (QG-3)** | Per-file hash watermarks + mandatory pre-edit `get_patch_context` guardrails. | [cortex-core](../../crates/cortex-core), [cortex-indexer](../../crates/cortex-indexer), [cortex-analyzer](../../crates/cortex-analyzer) | High-confidence tools reject execution when graph is stale, requiring index update. |
| **Multi-Agent Consensus (QG-4)** | In-process `A2aBus` + persistent Sled task store (`~/.cortex/a2a/tasks`) + gRPC/HTTP endpoints. | [cortex-a2a](../../crates/cortex-a2a) (`A2aHub`, `A2aBus`, `SledTaskStore`) | Slightly higher memory footprint for in-memory ring event log (10,000 events max). |
| **Compiler-Grade Accuracy (QG-5)** | Libclang C FFI integration with process-wide `CLANG_MUTEX`. | [cortex-clang](../../crates/cortex-clang) | Requires system `libclang` library; falls back to tree-sitter if absent. |

---

## 4.3 Architecture Solution Overview Diagram

The following sequence flowchart illustrates how source code flows through discovery, dual parsing, persistence, analysis, and token-bounded delivery:

```mermaid
flowchart TD
    subgraph Ingest & Parsing
        A[Git Repository Source Files] --> B[CortexIgnoreWalker / Sled Hash Check]
        B -->|Unchanged| C[Skip File]
        B -->|Changed / New| D[Rayon Parallel Batch Parser Pool]
        D -->|Polyglot| E[Tree-Sitter Parser Registry]
        D -->|C / C++| F[Cortex-Clang libclang AST/CFG Visitor]
    end

    subgraph Dual Persistence
        E --> G[CodeNode & CodeEdge Extractor]
        F --> G
        G -->|UNWIND Batches <= 4096| H[(FalkorDB Graph Store Port 6379 / Host 6380)]
        G -->|Edge Disk Spill Replay| H
        G -->|Code Snippet Embeddings| I[(LanceDB Vector Store 1536-dim)]
    end

    subgraph Intelligence & Analysis
        H --> J[Cortex-Analyzer Cypher Queries]
        J --> K[Martin Coupling & Architecture Scorecard]
        J --> L[Code Smell & Refactoring Engine]
        J & I --> M[RRF Hybrid Search Reranker]
    end

    subgraph Protocol & Delivery
        K & L & M --> N[Cortex-MCP Server: Envelope & Ring Buffer]
        K & L & M --> O[Cortex-A2A Hub: gRPC / HTTP / Bus]
        N --> P[AI Host Assistants: Cursor / Claude / Zed]
        O --> Q[Peer Subagents & Multi-Agent Consensus]
    end
```
