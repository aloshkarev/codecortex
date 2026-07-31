# Section 12: Glossary

This document serves as the comprehensive domain dictionary and technical glossary for the **CodeCortex** platform. It defines core abstractions, domain entities, indexing terms, protocols, architectural metrics, databases, and acronyms used across the codebase and arc42 specification documents.

Related SDD sections:
- [01 Introduction & Goals](01_introduction_and_goals.md) — System requirements and quality goals.
- [02 Architecture Constraints](02_architecture_constraints.md) — Technical constraints and conventions.
- [03 Context & Scope](03_context_and_scope.md) — External interfaces and system boundaries.
- [04 Solution Strategy](04_solution_strategy.md) — Core architectural patterns and design principles.
- [05 Building Block View](05_building_block_view.md) — Crate decomposition and subsystem structure.
- [06 Runtime View](06_runtime_view.md) — Dynamic execution sequence flows.
- [07 Deployment View](07_deployment_view.md) — Infrastructure and binary distribution models.
- [08 Crosscutting Concepts](08_crosscutting_concepts.md) — Domain model, error handling, and freshness.
- [09 Architecture Decisions](09_architecture_decisions.md) — Architectural Decision Records (ADRs).
- [10 Quality Requirements](10_quality_requirements.md) — Quality tree and scenario matrix.
- [11 Risks & Technical Debt](11_risks_and_technical_debt.md) — Risk assessment and technical debt catalog.
- [README / Sitemap](README.md) — SDD sitemap and navigation index.

---

## Quick Reference Index

[A](#a) | [B](#b) | [C](#c) | [D](#d) | [E](#e) | [F](#f) | [G](#g) | [H](#h) | [I](#i) | [L](#l) | [M](#m) | [N](#n) | [P](#p) | [Q](#q) | [R](#r) | [S](#s) | [T](#t) | [U](#u) | [V](#v) | [W](#w)

---

## A

### A2A (Agent-to-Agent Protocol)
A standardized inter-agent communication protocol and orchestration subsystem implemented in [`crates/cortex-a2a`](../../crates/cortex-a2a). Enables autonomous AI agents to discover peer capabilities via **Agent Cards**, publish tasks onto an in-process pub-sub bus (`A2aBus`), persist task state in Sled key-value storage, and participate in multi-agent iterative consensus review loops.

### Abstractness ($A$)
An architectural metric measuring the ratio of abstract entities (traits, interfaces, abstract classes) to total entities within a module or crate:
$$A = \frac{N_a}{N_c}$$
where $N_a$ is abstract types and $N_c$ is total concrete + abstract types. Managed in [`crates/cortex-analyzer`](../../crates/cortex-analyzer/src/coupling.rs).

### Afferent Coupling ($C_a$)
An architectural coupling metric representing the number of external crates or modules that depend on types defined inside a target crate. High afferent coupling indicates high responsibility.

### Agent Card
A structured JSON metadata descriptor declared in [`crates/cortex-a2a/src/agent_card.rs`](../../crates/cortex-a2a/src/agent_card.rs) that advertises an AI agent's roles, supported skills, tool constraints, and protocol endpoints to the `A2aHub`.

### AST (Abstract Syntax Tree)
A hierarchical tree representation of the structural syntax of source code files produced during parsing by Tree-Sitter grammars or libclang. AST nodes are translated by `cortex-parser` into standardized CodeCortex `CodeNode` entities.

---

## B

### BasicBlock
An entity kind (`EntityKind::BasicBlock`) representing a linear sequence of program instructions with a single entry point and single exit point, used during static program analysis and control flow graph construction.

### Blast Radius
The complete set of downstream source files, functions, structures, and modules affected by a proposed modification to a target symbol, computed via multi-hop Cypher call graph traversal in `cortex-analyzer`.

### BM25 (Best Matching 25)
A probabilistic term-frequency ranking algorithm used during sparse lexical keyword retrieval to score document relevance against search terms, complementary to dense vector embeddings.

### BufferHandle
A lightweight URI handle format (`codecortex://buffer/<id>`) returned by `cortex-mcp` when a tool response payload exceeds $\ge 1\text{ KiB}$, preventing stdio transport pipe overflow by storing content in ring memory buffers.

---

## C

### Capsule (Context Capsule)
A token-bounded, structured JSON context payload containing targeted source code snippets, caller-callee call graphs, type definitions, and architectural constraints assembled by `cortex-mcp` for LLM prompt context injection.

### Code Edge (`CodeEdge`)
The foundational property graph edge representation in [`crates/cortex-core/src/model.rs:173-178`](../../crates/cortex-core/src/model.rs), connecting two `CodeNode` entities via a specific `EdgeKind` (e.g., `CALLS`, `IMPORTS`, `INHERITS`, `OVERRIDES`).

### Code Node (`CodeNode`)
The foundational property graph node entity in [`crates/cortex-core/src/model.rs:160-170`](../../crates/cortex-core/src/model.rs), representing a code construct (`EntityKind`) with unique ID, symbol name, language, line range, docstring, and properties.

### Code Smell
A structural design defect detected by [`crates/cortex-analyzer/src/code_smells.rs`](../../crates/cortex-analyzer/src/code_smells.rs) (such as God Class, Long Method, Deep Inheritance, Circular Dependency, High Coupling, or Feature Envy).

### Cypher
A declarative graph query language used by FalkorDB (`GRAPH.QUERY`) to create, match, and traverse nodes and edges in property graph knowledge bases.

---

## D

### Daemon
A background service process spawned via `cortex daemon start` that continuously monitors workspace file changes using `cortex-watcher`, maintains graph and vector index freshness, and serves MCP tool requests over HTTP/SSE or sockets.

### Distance from Main Sequence ($D$)
An architectural balance metric quantifying a module's deviation from the ideal balance between abstractness ($A$) and instability ($I$):
$$D = |A + I - 1|$$
Modules near $D = 0$ achieve optimal design balance, whereas modules near $D = 1$ fall into either the "Zone of Pain" (rigid, highly coupled concrete code) or "Zone of Uselessness" (abstract code with no dependents).

### Dual-Engine Persistence
The hybrid storage architecture of CodeCortex, combining **FalkorDB** (Redis RESP property graph engine for structural relationships) and **LanceDB** (embedded vector database for 1536-dimensional semantic embeddings).

---

## E

### EdgeKind
An enumeration in [`crates/cortex-core/src/model.rs:61-90`](../../crates/cortex-core/src/model.rs) declaring 22 distinct structural relationship types:
`Contains`, `Calls`, `Imports`, `Inherits`, `Implements`, `HasParameter`, `DefinedIn`, `References`, `Uses`, `Throws`, `Returns`, `HasField`, `HasMethod`, `HasProperty`, `Documents`, `Annotates`, `MemberOf`, `TypeReference`, `FieldAccess`, `SimilarTo`, `Overrides`, `ControlFlow`.

### Efferent Coupling ($C_e$)
An architectural coupling metric measuring the number of external crates or modules that a target crate depends upon. High efferent coupling indicates high vulnerability to external breaking changes.

### EntityKind
An enumeration in [`crates/cortex-core/src/model.rs:7-29`](../../crates/cortex-core/src/model.rs) declaring 20 distinct construct categories:
`Repository`, `Directory`, `File`, `Function`, `Method`, `Class`, `Struct`, `Trait`, `Interface`, `Enum`, `EnumVariant`, `Macro`, `Variable`, `Constant`, `Parameter`, `TypeAlias`, `Module`, `Property`, `Field`, `BasicBlock`.

### Envelope (`Envelope<T>`)
A generic wrapper struct in [`crates/cortex-mcp/src/contracts.rs`](../../crates/cortex-mcp/src/contracts.rs) enclosing tool execution results, token budget consumption, payload byte size, secret scrubbing status, and cumulative token savings metadata.

### ETag
An entity tag hash generated for index snapshots or HTTP API responses to verify client cache freshness without re-transmitting whole data payloads.

---

## F

### FalkorDB
A high-performance C-based property graph database running as a Redis module (successor to RedisGraph). Uses sparse matrix linear algebra (GraphBLAS) over standard Redis RESP protocol to perform microsecond Cypher query traversals.

### IndexFreshness (`IndexFreshness`)
An enumeration in [`crates/cortex-core/src/model.rs:134-141`](../../crates/cortex-core/src/model.rs) defining five index synchronization states:
- `Fresh`: Index matches worktree disk file hashes and active git branch.
- `Warming`: Background indexing job queued or processing.
- `Stale`: Worktree files modified since last index run.
- `Partial`: One indexing modality (e.g. Graph) is fresh while the other (Vector) is stale or missing.
- `Unknown`: Repository unregistered or daemon service unavailable.

---

## G

### God Class
A severe code smell detected when a single class, struct, or module accumulates excessive responsibilities, exceeding thresholds for LOC ($> 500$), methods ($> 20$), and afferent coupling.

---

## H

### HNSW (Hierarchical Navigable Small World)
An approximate nearest-neighbor vector graph indexing algorithm implemented in LanceDB, enabling sub-millisecond vector similarity lookups over high-dimensional embeddings.

### Hybrid Search
A multi-modal retrieval technique in [`crates/cortex-vector`](../../crates/cortex-vector) combining dense vector similarity scores (LanceDB) with sparse lexical keyword matches (BM25 / TF-IDF) and structural graph constraints using Reciprocal Rank Fusion (RRF).

---

## I

### Index Watermark (`ScopedPathFreshness`)
A SHA-256 hash watermark stored in Sled key-value storage per source file path and git branch, used by `cortex-indexer` to evaluate index freshness instantly without re-parsing unmodified files.

### Instability ($I$)
An architectural metric measuring a crate's vulnerability to change, calculated as:
$$I = \frac{C_e}{C_a + C_e}$$
$I = 0$ represents completely stable crates (high afferent, zero efferent), while $I = 1$ represents completely unstable crates (zero afferent, high efferent).

### ISO/IEC 25010
The international standard for software product quality evaluation, categorizing quality requirements into six primary domains: Performance Efficiency, Functional Correctness, Reliability, Security, Maintainability, and Usability.

---

## L

### LanceDB
An embedded, developer-friendly vector database written in Rust/Arrow used by [`crates/cortex-vector`](../../crates/cortex-vector) for zero-dependency local vector storage and HNSW vector index search.

### Language Grammar
A language-specific syntax definition loaded by Tree-Sitter in [`crates/cortex-parser`](../../crates/cortex-parser), supporting 14 languages: Rust, TypeScript, JavaScript, Python, Go, Java, C, C++, C#, Ruby, PHP, Swift, Kotlin, HTML/CSS.

### libclang
The official C interface library for Clang/LLVM, utilized by [`crates/cortex-clang`](../../crates/cortex-clang) for parsing C and C++ header files, macro expansions, and template type instantiations.

---

## M

### Maintainability Index (MI)
A composite code quality metric calculated in [`crates/cortex-analyzer/src/metrics/maintainability.rs`](../../crates/cortex-analyzer/src/metrics/maintainability.rs):
$$MI = 171 - 5.2 \ln(V) - 0.23 \cdot G - 16.2 \ln(LOC)$$
where $V$ is Halstead Volume, $G$ is Cyclomatic Complexity, and $LOC$ is Lines of Code. Scores above 75 indicate good maintainability.

### Martin Coupling Metrics
Software metrics formulated by Robert C. Martin evaluating crate dependency structure: Afferent Coupling ($C_a$), Efferent Coupling ($C_e$), Instability ($I$), Abstractness ($A$), and Distance from Main Sequence ($D$).

### MCP (Model Context Protocol)
An open protocol developed by Anthropic allowing AI models to interact with local tool servers. Implemented in [`crates/cortex-mcp`](../../crates/cortex-mcp) exposing 91 bounded tools across stdio, HTTP/SSE, and WebSocket transports.

### Modality
An indexing dimension in CodeCortex. The platform tracks two distinct modalities: **Graph modality** (FalkorDB property graph) and **Vector modality** (LanceDB 1536-dim embeddings).

---

## N

### Nix Flake
A declarative build and development environment specification file (`flake.nix`) providing reproducible toolchain dependencies (Rust, FalkorDB, LanceDB, libclang) across development machines and CI runners.

---

## P

### Property Graph
A graph data model where nodes and edges possess distinct labels/kinds and arbitrary key-value property key pairs (e.g., symbol name, line number, file path, access visibility).

---

## Q

### Quality Goals (QG-1 to QG-5)
The five foundational quality targets defined in [01_introduction_and_goals.md](01_introduction_and_goals.md): QG-1 (Latency & Throughput), QG-2 (Context & Token Efficiency), QG-3 (Index Freshness & Integrity), QG-4 (Multi-Agent Protocol Safety), and QG-5 (Compiler-Grade Extensibility).

### QueryEngine
The Cypher and graph traversal engine defined in [`crates/cortex-graph`](../../crates/cortex-graph) for executing parameterized graph queries on FalkorDB.

---

## R

### Reciprocal Rank Fusion (RRF)
A ranking algorithm used in hybrid search to combine ranked result lists from vector search and graph keyword search:
$$RRF\_Score(d) = \sum_{m \in M} \frac{1}{k + r_m(d)}$$
where $k = 60$ and $r_m(d)$ is the rank of document $d$ in search modality $m$.

### redact_secrets
A core security function in [`crates/cortex-mcp/src/intelligence/types.rs`](../../crates/cortex-mcp/src/intelligence/types.rs) re-exported in `handler.rs`. Sanitizes environment variables, API keys, AWS credentials, and authorization headers from tool output strings before serializing to an `Envelope<T>` response payload.

### resolve_repo_scope
A path normalization function in [`crates/cortex-mcp/src/repo_scope.rs`](../../crates/cortex-mcp/src/repo_scope.rs). Resolves workspace paths into canonical forms used as keys for `BranchIndex` maps, preventing path duplication when evaluating index freshness across symlinks or working directory aliases.

### RESP (Redis Serialization Protocol)
The binary/text wire protocol used over TCP or Unix domain sockets to communicate Cypher commands (`GRAPH.QUERY`) to the FalkorDB Redis module.

### Ring Memory Buffer (`RingBuffer`)
An in-memory payload storage pool in `cortex-mcp` that buffers tool response payloads $\ge 1\text{ KiB}$, releasing memory under LRU eviction policies and returning resource handles to agents.

### rmcp
The underlying Rust SDK crate used by `cortex-mcp` to implement Model Context Protocol RPC handlers, tool registration, and stdio/SSE server event loops.

### Rule-Sync
A policy-as-code governance framework in `cortex-analyzer` that synchronizes architectural rules and security constraints (`AGENTS.md`) across diverse AI agent runtime files (`.ai-sync.toml`, `.cursorrules`, `CLAUDE.md`).

---

## S

### SavingsLedger
An accounting structure declared in [`crates/cortex-mcp/src/contracts.rs`](../../crates/cortex-mcp/src/contracts.rs) tracking cumulative LLM prompt tokens saved through context capsule compression and ring memory payload handles.

### ScopedPathFreshness
A core struct in [`crates/cortex-indexer/src/scoped_freshness.rs`](../../crates/cortex-indexer/src/scoped_freshness.rs) containing per-path file hash watermarks, git commit hashes, and freshness evaluation routines across graph and vector modalities.

### Sled
An embedded, high-performance lock-free key-value database written in Rust. Used by CodeCortex for local watermark persistence, agent task queue storage (`A2aHub`), and configuration caching.

### Symbol Graph
A structural code graph connecting functions, types, variables, and modules through call (`CALLS`), import (`IMPORTS`), inheritance (`INHERITS`), and implementation (`IMPLEMENTS`) relationships.

---

## T

### TF-IDF (Term Frequency-Inverse Document Frequency)
A numerical statistic intended to reflect how important a word is to a document in a collection or corpus, used in `cortex-analyzer` for static symbol reranking.

### Token Envelope
A strict token budget wrapper enforced by `cortex-mcp` on tool outputs, truncating or buffering payloads to ensure LLM prompt contexts remain strictly within allocated budgets (e.g., 8,000 tokens).

### Tree-Sitter
An incremental syntax parsing library used by [`crates/cortex-parser`](../../crates/cortex-parser) to construct concrete syntax trees for source files in real time with high fault tolerance.

---

## U

### UNWIND Batching
A Cypher query pattern used in [`crates/cortex-graph`](../../crates/cortex-graph) where array parameters are unrolled using the `UNWIND` clause to perform bulk node and edge insertions in single database round-trips (batches up to 4096 items).

### URI Handle (`codecortex://buffer/<id>`)
A lightweight resource identifier returned by `cortex-mcp` when tool output payloads exceed $1\text{ KiB}$, allowing client agents to stream or slice response content on demand.

---

## V

### Vector Embedding
A 1536-dimensional floating-point numerical vector representing the semantic meaning of a code snippet or docstring, stored and queried inside LanceDB.

---

## W

### Watermark
A cryptographic file hash (SHA-256) recorded at index time to track whether source files on disk match stored database states. See [Index Watermark](#index-watermark-scopedpathfreshness).

---

## Workspace Crates Inventory

The CodeCortex workspace comprises 13 distinct Rust crates partitioned across four architectural tiers:

| Crate Name | Filesystem Path | Architectural Tier | Core Responsibilities & Functionality |
|---|---|---|---|
| `cortex-core` | [`crates/cortex-core`](../../crates/cortex-core) | Core Foundation Tier | Foundational domain models (`CodeNode`, `CodeEdge`), `IndexFreshness` enumeration, SHA-256 `ScopedPathFreshness` watermarking, and common error types. |
| `cortex-parser` | [`crates/cortex-parser`](../../crates/cortex-parser) | Storage & Support Tier | Tree-Sitter incremental syntax parsing frontend supporting 14 programming language grammars. |
| `cortex-clang` | [`crates/cortex-clang`](../../crates/cortex-clang) | Storage & Support Tier | Native C/C++ AST parser integrating `libclang` for deep macro expansion and template instantiation extraction. |
| `cortex-graph` | [`crates/cortex-graph`](../../crates/cortex-graph) | Storage & Support Tier | Property graph database abstraction layer interfacing with FalkorDB over Redis RESP protocol (`GRAPH.QUERY`). |
| `cortex-vector` | [`crates/cortex-vector`](../../crates/cortex-vector) | Storage & Support Tier | Embedded vector database wrapper around LanceDB for 1536-dimensional HNSW embeddings and BM25 reranking. |
| `cortex-watcher` | [`crates/cortex-watcher`](../../crates/cortex-watcher) | Storage & Support Tier | Async filesystem monitor wrapping `notify` to observe worktree file modifications and invalidate index watermarks. |
| `cortex-indexer` | [`crates/cortex-indexer`](../../crates/cortex-indexer) | Core Analysis Engine Tier | Dual-index orchestration pipeline managing file ingestion, AST node conversion, and dual-engine persistence synchronization. |
| `cortex-analyzer` | [`crates/cortex-analyzer`](../../crates/cortex-analyzer) | Core Analysis Engine Tier | Static code analysis engine evaluating call graph blast radius, Maintainability Index, Martin coupling metrics, and rule-sync policy governance. |
| `cortex-pipeline` | [`crates/cortex-pipeline`](../../crates/cortex-pipeline) | Core Analysis Engine Tier | Extract-Cognify-Embed-Load (ECL) staging pipeline abstractions for modular index transformations. |
| `cortex-a2a` | [`crates/cortex-a2a`](../../crates/cortex-a2a) | Protocol & Transport Tier | Agent-to-Agent communication subsystem (`A2aHub`, `A2aBus`), Agent Card discovery, and Sled-backed task persistence. |
| `cortex-mcp` | [`crates/cortex-mcp`](../../crates/cortex-mcp) | Protocol & Transport Tier | Model Context Protocol server exposing 91 tools, ring payload buffering (`response_buffer.rs`), credential scrubbing (`redact_secrets`), and path scoping (`resolve_repo_scope`). |
| `cortex-cli` | [`crates/cortex-cli`](../../crates/cortex-cli) | Client Runtimes Tier | Developer CLI binary providing `cortex doctor`, `cortex index run`, `cortex analyze architecture`, `cortex workspace bootstrap`, and daemon administration. |
| `cortex-benches` | [`crates/cortex-benches`](../../crates/cortex-benches) | Client Runtimes Tier | Criterion performance benchmarking suite evaluating latency budgets against `perf_budget.json`. |


