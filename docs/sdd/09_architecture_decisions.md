# Section 09: Architectural Decision Records (ADRs)

This document collects the key Architectural Decision Records (ADRs) that shape the technical design, technology choices, and architectural boundaries of the **CodeCortex** platform. Each ADR follows the standard Nygard / arc42 structure: Title, Status, Context, Decision, Options Considered, Rationale, Consequences, and Code References.

Related SDD sections:
- [01 Introduction & Goals](01_introduction_and_goals.md) — High-level goals and quality targets.
- [02 Architecture Constraints](02_architecture_constraints.md) — Technical, organizational, and convention constraints.
- [03 Context & Scope](03_context_and_scope.md) — System boundaries and external interfaces.
- [04 Solution Strategy](04_solution_strategy.md) — Core architectural patterns and design principles.
- [05 Building Block View](05_building_block_view.md) — Crate decomposition and component boundaries.
- [06 Runtime View](06_runtime_view.md) — Dynamic sequence flows and tool execution.
- [07 Deployment View](07_deployment_view.md) — Distribution models, Docker containers, and environment bounds.
- [08 Crosscutting Concepts](08_crosscutting_concepts.md) — Domain model, error handling, async runtime, state management, freshness semantics.
- [10 Quality Requirements](10_quality_requirements.md) — Quality tree and scenario matrix.
- [11 Risks & Technical Debt](11_risks_and_technical_debt.md) — Technical debt and mitigation strategies.
- [12 Glossary](12_glossary.md) — Terminology and acronym definitions.

---

## ADR Index

1. [ADR-001: FalkorDB for Property Knowledge Graph Engine](#adr-001-falkordb-for-property-knowledge-graph-engine)
2. [ADR-002: LanceDB Embedded Store for Vector Embeddings & Hybrid Search](#adr-002-lancedb-embedded-store-for-vector-embeddings-hybrid-search)
3. [ADR-003: Sled Embedded Key-Value Database for Watermarks & Persistence](#adr-003-sled-embedded-key-value-database-for-watermarks-persistence)
4. [ADR-004: rmcp SDK Framework for Model Context Protocol (MCP) Server](#adr-004-rmcp-sdk-framework-for-model-context-protocol-mcp-server)
5. [ADR-005: axum Framework for HTTP REST and SSE Streaming](#adr-005-axum-framework-for-http-rest-and-sse-streaming)
6. [ADR-006: tokio Multi-Threaded Async Runtime Strategy](#adr-006-tokio-multi-threaded-async-runtime-strategy)
7. [ADR-007: Tree-Sitter & libclang for Multi-Language AST Parsing](#adr-007-tree-sitter-libclang-for-multi-language-ast-parsing)
8. [ADR-008: Rule-Sync & Policy-as-Code Governance Architecture](#adr-008-rule-sync-policy-as-code-governance-architecture)
9. [ADR-009: A2A Inter-Agent Communication Protocol](#adr-009-a2a-inter-agent-communication-protocol)

---

## ADR-001: FalkorDB for Property Knowledge Graph Engine

### Status
**Accepted**

### Context
CodeCortex requires a property graph engine capable of indexing millions of code entities (`EntityKind`) and structural edges (`EdgeKind`) per repository. Key requirements include low-latency multi-hop Cypher queries (`GRAPH.QUERY`), symbol caller/callee traversal, inheritance tree tracking, and fast change blast-radius analysis.

### Options Considered
1. **Neo4j**: Industry standard Cypher property graph engine.
   - *Pros*: Mature ecosystem, full Cypher support.
   - *Cons*: Heavy JVM dependency, high memory overhead, difficult to package as a lightweight local sidecar.
2. **Memgraph**: High-performance C++ graph database with Cypher support.
   - *Pros*: Fast in-memory execution, Cypher compatible.
   - *Cons*: Larger binary footprint, complex container orchestration.
3. **FalkorDB**: C-based Redis module property graph engine (successor to RedisGraph).
   - *Pros*: Extremely low latency (microsecond graph traversal via sparse matrix linear algebra), standard Redis RESP protocol, lightweight Docker/process footprint, full Cypher query support.
   - *Cons*: Requires running a local Redis daemon with FalkorDB module loaded.

### Decision
Use **FalkorDB** as the primary knowledge graph storage engine, managed via [`crates/cortex-graph`](../../crates/cortex-graph/src/lib.rs).

### Rationale
FalkorDB leverages sparse-matrix graph algorithms built on GraphBLAS, providing unmatched query performance for multi-hop symbol lookups and change impact analysis. Operating over standard Redis RESP protocol over TCP or Unix sockets allows seamless async integration with Rust async Redis clients.

### Consequences
- **Positive**: Microsecond-level Cypher query execution for symbol call graphs and blast-radius analysis.
- **Negative**: Requires FalkorDB Redis module running locally or in Docker sidecar container.
- **Neutral**: Graph entities (`CodeNode`) and edges (`CodeEdge`) must implement strict Cypher label mapping (`cypher_label()`, `cypher_rel_type()`).

### Code References
- Crate: [`crates/cortex-graph`](../../crates/cortex-graph/src/lib.rs)
- Node/Edge Cypher mapping: [`crates/cortex-core/src/model.rs:33-56`](../../crates/cortex-core/src/model.rs) (EntityKind), [`crates/cortex-core/src/model.rs:92-120`](../../crates/cortex-core/src/model.rs) (EdgeKind).

---

## ADR-002: LanceDB Embedded Store for Vector Embeddings & Hybrid Search

### Status
**Accepted**

### Context
CodeCortex needs a high-performance vector store for indexing dense vector embeddings of source code chunks and documentation strings to support natural language code search, semantic concept retrieval, and hybrid Reciprocal Rank Fusion (RRF).

### Options Considered
1. **Qdrant / Milvus**: External dedicated vector databases.
   - *Pros*: Advanced filtering, distributed scaling.
   - *Cons*: Mandates external daemon management, high resource footprint for local developer CLI workflows.
2. **pgvector**: PostgreSQL vector extension.
   - *Pros*: Relational database integration.
   - *Cons*: Heavy dependency requiring full PostgreSQL server setup.
3. **LanceDB**: In-process embedded columnar vector database built on Apache Arrow / Lance format (`lancedb = "0.26"`).
   - *Pros*: Zero external database server dependencies, embedded Rust process execution, fast vector similarity search, native Apache Arrow integration.
   - *Cons*: Newer ecosystem than SQLite or Qdrant.

### Decision
Adopt **LanceDB** as the embedded vector database engine in [`crates/cortex-vector`](../../crates/cortex-vector/src/lib.rs).

### Rationale
LanceDB runs fully in-process without requiring external database services, aligning with CodeCortex's local-first design goal. Disk storage uses the columnar Lance format, providing high throughput for vector nearest-neighbor search and hybrid keyword + semantic queries.

### Consequences
- **Positive**: Zero background daemon requirement for vector search; embedded execution within CLI and MCP binaries.
- **Negative**: Vector index freshness must be tracked and updated separately from graph index.
- **Neutral**: Vector dataset schemas must be managed via Apache Arrow schema definitions.

### Code References
- Crate: [`crates/cortex-vector`](../../crates/cortex-vector/src/lib.rs)
- Dependency: `lancedb = "0.26"` in workspace `Cargo.toml`.

---

## ADR-003: Sled Embedded Key-Value Database for Watermarks & Persistence

### Status
**Accepted**

### Context
CodeCortex requires a fast, embedded key-value storage layer to persist incremental hash cache watermarks, precomputed AST skeletons, and A2A inter-agent task records across process restarts.

### Options Considered
1. **RocksDB**: C++ embedded KV store.
   - *Pros*: Production battle-tested, high write throughput.
   - *Cons*: Requires C++ toolchain (`bindgen`/`cmake`), complex cross-compilation for Mac/Linux/Windows targets.
2. **SQLite**: Relational embedded database.
   - *Pros*: Universal compatibility.
   - *Cons*: SQL overhead for simple key-value watermark lookups; single-writer locking constraints under multi-threaded parallel indexing.
3. **Sled**: Pure Rust embedded B-tree key-value store (`sled = "0.34"`).
   - *Pros*: 100% pure Rust, zero external C dependencies, lock-free architecture with high concurrent read/write throughput, thread-safe `Arc<Db>` sharing.
   - *Cons*: Storage format stability undergoing active development (sled 0.34).

### Decision
Use **Sled** as the embedded KV storage engine across [`crates/cortex-indexer`](../../crates/cortex-indexer/src/scoped_freshness.rs) and [`crates/cortex-a2a`](../../crates/cortex-a2a/src/task_store/sled_store.rs).

### Rationale
Sled enables pure-Rust cross-compilation without C toolchain dependencies. Its atomic prefix scanning (`scan_prefix`) and lock-free concurrency allow instant incremental file hashing and path-scoped index freshness checks without locking main execution threads.

### Consequences
- **Positive**: Zero C dependencies; instant path-scoped watermark lookups; persistent A2A task event logging.
- **Negative**: Database files require periodic compaction or recovery logic if process is ungracefully killed.
- **Neutral**: Shared in-process Sled instances are managed via `acquire_shared_hash_cache`.

### Code References
- Scoped Freshness: [`crates/cortex-indexer/src/scoped_freshness.rs:24-37`](../../crates/cortex-indexer/src/scoped_freshness.rs)
- A2A Task Store: [`crates/cortex-a2a/src/task_store/sled_store.rs:14-36`](../../crates/cortex-a2a/src/task_store/sled_store.rs)

---

## ADR-004: rmcp SDK Framework for Model Context Protocol (MCP) Server

### Status
**Accepted**

### Context
CodeCortex exposes codebase intelligence, symbol lookup, blast-radius analysis, and patch context tools to AI agents (Claude, Cursor, Antigravity, VSCode) via Anthropic's Model Context Protocol (MCP). A standardized, ergonomic Rust MCP framework is required.

### Options Considered
1. **Custom JSON-RPC Handler**: Writing a custom JSON-RPC 2.0 parser and protocol transport state machine.
   - *Pros*: Full control over protocol internals.
   - *Cons*: High maintenance burden, risk of protocol specification drift.
2. **`rmcp` Framework**: Standardized Rust implementation of Model Context Protocol (`rmcp = "1.1.0"`).
   - *Pros*: Officially aligned with MCP specifications, native support for stdio and streamable HTTP transports, macro-driven tool definition, built-in async request handling.
   - *Cons*: Tied to `rmcp` crate update cycles.

### Decision
Adopt **`rmcp`** (`rmcp = "1.1.0"`) as the core framework for implementing the CodeCortex MCP server in [`crates/cortex-mcp`](../../crates/cortex-mcp/src/lib.rs).

### Rationale
`rmcp` provides seamless macro attributes (`#[tool]`) and protocol serialization for stdio and HTTP transports. It abstracts JSON-RPC transport handling, letting CodeCortex focus on intelligence tool logic, scope canonicalization, and secret redaction.

### Consequences
- **Positive**: Full compliance with Anthropic MCP standards; rapid tool registration; multi-transport support (stdio / HTTP).
- **Negative**: Must adapt to upstream `rmcp` API updates.
- **Neutral**: Tools return standardized JSON-RPC responses containing freshness metadata and scope framing.

### Code References
- Crate: [`crates/cortex-mcp`](../../crates/cortex-mcp/src/lib.rs)
- Dependency: `rmcp = "1.1.0"` in workspace `Cargo.toml`.

---

## ADR-005: axum Framework for HTTP REST and SSE Streaming

### Status
**Accepted**

### Context
CodeCortex requires a lightweight, high-performance web framework to host HTTP REST APIs and Server-Sent Events (SSE) streams for daemon operations, MCP HTTP transport, and A2A inter-agent messaging hubs.

### Options Considered
1. **Actix-web**: High-performance actor-based web framework.
   - *Pros*: Outstanding benchmark speed.
   - *Cons*: Uses its own custom async runtime abstraction rather than pure Tokio types.
2. **Warp**: Filter-combinator web framework.
   - *Pros*: Tokio native.
   - *Cons*: Complex filter type signatures; steep learning curve for route composition.
3. **Axum**: Tokio-native web framework built by the Tokio team (`axum = "0.8"`).
   - *Pros*: 100% Tokio integration, ergonomic router syntax, native SSE streaming (`axum::response::Sse`), hyper-based performance, clean middleware tower ecosystem.
   - *Cons*: Moderate macro usage for extractors.

### Decision
Adopt **Axum** (`axum = "0.8"`) as the standard HTTP server framework across [`crates/cortex-mcp`](../../crates/cortex-mcp) and [`crates/cortex-a2a`](../../crates/cortex-a2a).

### Rationale
Axum seamlessly integrates with Tokio, Tower middleware, and Serde. Its native SSE extractor simplifies real-time task progress notifications and streaming A2A envelope dispatch to client agents.

### Consequences
- **Positive**: Direct compatibility with Tokio async ecosystem; clean route definitions; built-in SSE streaming support.
- **Negative**: None significant.
- **Neutral**: Standardized error responses wrap `A2aErrorBody` into Axum HTTP response tuples.

### Code References
- A2A HTTP Server endpoints: [`crates/cortex-mcp/src/a2a_http.rs`](../../crates/cortex-mcp/src/a2a_http.rs) and [`crates/cortex-mcp/src/network_server.rs`](../../crates/cortex-mcp/src/network_server.rs)
- A2A Spec Errors: [`crates/cortex-a2a/src/a2a_errors.rs:55-59`](../../crates/cortex-a2a/src/a2a_errors.rs)

---

## ADR-006: tokio Multi-Threaded Async Runtime Strategy

### Status
**Accepted**

### Context
CodeCortex performs concurrent network requests, file system watching, daemon HTTP serving, and multi-agent message routing. A robust async runtime strategy is needed to coordinate background tasks without blocking execution.

### Options Considered
1. **async-std**: Alternative async runtime.
   - *Pros*: Mirrors standard library API.
   - *Cons*: Smaller ecosystem adoption than Tokio.
2. **smol**: Lightweight async runtime.
   - *Pros*: Minimal footprint.
   - *Cons*: Lacks built-in multi-threaded task management features required for heavy server workloads.
3. **Tokio**: De facto industry standard async runtime (`tokio = "1"`).
   - *Pros*: Multi-threaded work-stealing scheduler, rich ecosystem (hyper, axum, reqwest, tracing), explicit blocking task delegation (`spawn_blocking`), robust timer/signal utilities.
   - *Cons*: Careful handling required to avoid blocking async event loops with synchronous CPU operations.

### Decision
Standardize on **Tokio** (`features = ["rt-multi-thread", "sync", "time", "net", "process", "io-util"]`) across all workspace crates.

### Rationale
Tokio is the foundation of modern Rust networking. Explicit separation between async I/O tasks and CPU-bound blocking tasks (`spawn_blocking` / Rayon thread pools) ensures zero event loop starvation.

### Consequences
- **Positive**: Ecosystem compatibility across Axum, Reqwest, and RMCP; efficient I/O multiplexing.
- **Negative**: CPU-heavy tasks must be explicitly offloaded using `spawn_blocking` or Rayon.
- **Neutral**: Cancellation is coordinated using `tokio_util::sync::CancellationToken`.

### Code References
- Dependency: `tokio = "1"` in workspace `Cargo.toml`.
- Offloading pattern: [`crates/cortex-indexer/src/indexer.rs:1382`](../../crates/cortex-indexer/src/indexer.rs)

---

## ADR-007: Tree-Sitter & libclang for Multi-Language AST Parsing

### Status
**Accepted**

### Context
CodeCortex must parse and extract symbol definitions, import calls, type structures, and control-flow basic blocks across 14 programming languages with fault tolerance for incomplete or syntactically invalid code.

### Options Considered
1. **Language-Specific Native Parsers** (e.g. `syn` for Rust, `libcst` for Python).
   - *Pros*: Deep language semantics.
   - *Cons*: Fragile when encountering syntax errors; requires maintaining 14 separate parsing toolchains.
2. **Tree-Sitter**: Incremental, fault-tolerant parser generator ecosystem.
   - *Pros*: Supports 14+ languages via uniform C API; parse error resilience (`parse_has_error`); rapid AST query execution via S-expressions.
   - *Cons*: Requires language grammar C bindings.
3. **Hybrid Tree-Sitter + libclang**: Tree-Sitter for general multi-language parsing + libclang (`crates/cortex-clang`) for deep C/C++ AST control-flow basic block analysis.
   - *Pros*: Combines fast multi-language parsing with exact C/C++ control-flow graph (CFG) extraction.

### Decision
Adopt a **Hybrid Parsing Strategy**: Tree-Sitter (`crates/cortex-parser`) as the primary multi-language parser across 14 languages, complemented by **libclang** (`crates/cortex-clang`) for advanced C/C++ CFG extraction.

### Rationale
Tree-Sitter continues parsing even when encountering syntax errors in active developer worktrees, setting `parse_has_error: true` on `IndexedFile` without dropping successfully extracted symbols. Libclang provides exact control-flow basic block nodes (`BasicBlock`) for C/C++ analysis.

### Consequences
- **Positive**: Resilient parsing of non-compiling source files; unified node/edge extraction; deep C/C++ CFG support.
- **Negative**: Requires linking C grammar libraries and optional libclang headers.
- **Neutral**: Parsed outputs map to standardized `CodeNode` and `CodeEdge` structs.

### Code References
- Tree-Sitter Parser Crate: [`crates/cortex-parser/src/lib.rs`](../../crates/cortex-parser/src/lib.rs)
- libclang Crate: [`crates/cortex-clang/src/lib.rs`](../../crates/cortex-clang/src/lib.rs)

---

## ADR-008: Rule-Sync & Policy-as-Code Governance Architecture

### Status
**Accepted**

### Context
AI agents operating in developer workspaces require consistent governance, prompt constraints, and workspace setup rules. Without automated policy enforcement, context drift occurs across different AI agent platforms (Cursor, Antigravity, Claude Desktop, VSCode).

### Options Considered
1. **Manual Markdown Instructions**: Expecting developers to manually copy rules into every agent configuration file.
   - *Pros*: Simple setup.
   - *Cons*: High drift risk; instructions become outdated immediately.
2. **Rule-Sync Policy-as-Code**: Automated rule distribution engine (`crates/cortex-core`, `workspace/crates/rulesync`) driven by `.ai-sync.toml` manifest files.
   - *Pros*: Centralized manifest configuration; automated synchronization into target agent rule files (`AGENTS.md`, `.cursorrules`, `.windsurfrules`); freshness-gated rule validation.
   - *Cons*: Requires maintaining file target adapters.

### Decision
Adopt **Rule-Sync Policy-as-Code** architecture managed via `cortex workspace bootstrap` and `.ai-sync.toml` manifests.

### Rationale
Rule-Sync enforces single-source-of-truth governance across developer workspaces. Updating `.ai-sync.toml` automatically updates agent instructions across all installed IDE plugins and CLI runners, preventing instruction drift.

### Consequences
- **Positive**: Guaranteed governance consistency across agent tools; automated preflight rule checks.
- **Negative**: Developers must maintain `.ai-sync.toml` manifest definitions.
- **Neutral**: Policy excludes explicitly prevent indexing managed agent config paths.

### Code References
- Policy Excludes & Walker: [`crates/cortex-core/src/ignore.rs:39-55`](../../crates/cortex-core/src/ignore.rs)
- Rule-Sync Engine: `workspace/crates/rulesync`

---

## ADR-009: A2A Inter-Agent Communication Protocol

### Status
**Accepted**

### Context
Complex software engineering tasks require multi-agent collaboration (e.g. Orchestrator, Explorer, Worker, Auditor roles). A standardized protocol is required for inter-agent discovery, task delegation, patch sharing, and consensus verification.

### Options Considered
1. **Ad-Hoc Message Passing**: Unstructured string messages between agents.
   - *Pros*: Flexible.
   - *Cons*: Lacks schema validation, state tracking, and auditability; prone to missing context.
2. **A2A (Agent-to-Agent) Protocol**: Standardized inter-agent protocol specification implemented in [`crates/cortex-a2a`](../../crates/cortex-a2a/src/lib.rs).
   - *Pros*: Standard envelope format (`A2aEnvelope`), role discovery cards (`RoleManifest`), task state machine (`TaskState`), persistent event store (`SledTaskStore`), REST + SSE endpoints.
   - *Cons*: Imposes strict payload structure overhead.

### Decision
Adopt the **A2A Protocol Specification** implemented in [`crates/cortex-a2a`](../../crates/cortex-a2a/src/lib.rs) for all multi-agent coordination.

### Rationale
A2A provides structured envelope routing, role-based card discovery, task assignment, and consensus review workflows. The Sled-backed task store (`SledTaskStore`) guarantees crash resilience and restart recovery for long-running multi-agent tasks.

### Consequences
- **Positive**: Auditable, schema-validated multi-agent collaboration; persistent task event logging; hub restart recovery.
- **Negative**: Message payloads must adhere to `A2aEnvelope` and `A2aPayload` JSON schemas.
- **Neutral**: Standardized errors use `A2aErrorBody` with spec-compliant HTTP status codes.

### Code References
- Crate: [`crates/cortex-a2a/src/lib.rs`](../../crates/cortex-a2a/src/lib.rs)
- Envelope: [`crates/cortex-a2a/src/envelope.rs`](../../crates/cortex-a2a/src/envelope.rs)
- Sled Store: [`crates/cortex-a2a/src/task_store/sled_store.rs`](../../crates/cortex-a2a/src/task_store/sled_store.rs)
- Errors: [`crates/cortex-a2a/src/a2a_errors.rs`](../../crates/cortex-a2a/src/a2a_errors.rs)
