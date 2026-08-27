# Section 11: Risks and Technical Debt

This document details the architectural risks, operational trade-offs, and technical debt accumulated within the **CodeCortex** platform. It provides a formal Risk Inventory & Assessment Matrix, an itemized Technical Debt Catalog with affected crate paths, and an actionable Remediation Roadmap to guide platform hardening.

Related SDD sections:
- [01 Introduction & Goals](01_introduction_and_goals.md) — System requirements and quality goals.
- [02 Architecture Constraints](02_architecture_constraints.md) — Technical and environment constraints.
- [03 Context & Scope](03_context_and_scope.md) — System boundaries and external interfaces.
- [04 Solution Strategy](04_solution_strategy.md) — Core architectural patterns and dual-engine persistence.
- [05 Building Block View](05_building_block_view.md) — Crate decomposition and module structures.
- [06 Runtime View](06_runtime_view.md) — Dynamic execution scenarios and sequence flows.
- [07 Deployment View](07_deployment_view.md) — Infrastructure requirements and Docker sidecars.
- [08 Crosscutting Concepts](08_crosscutting_concepts.md) — Domain model, error handling, and freshness.
- [09 Architecture Decisions](09_architecture_decisions.md) — Architectural Decision Records (ADRs).
- [10 Quality Requirements](10_quality_requirements.md) — Quality tree and scenario matrix.
- [12 Glossary](12_glossary.md) — Terminology, acronyms, and index definitions.
- [README / Sitemap](README.md) — SDD sitemap and navigation index.

---

## 1. Risk Inventory & Assessment Matrix

The risk matrix categorizes identified architectural and operational risks based on their **Probability** (High, Medium, Low) and **Impact** (Critical, High, Medium, Low) on platform stability, performance, and correctness.

```mermaid
graph TD
    subgraph Critical Risk Quadrant
        R1["R-01: Vector-Graph Index Drift"]
        R2["R-02: FalkorDB Daemon Connection Loss"]
    end

    subgraph High Risk Quadrant
        R3["R-03: Stdio Transport Buffer Saturation"]
        R5["R-05: High RSS Growth on Large Repos (> 1M LOC)"]
    end

    subgraph Medium Risk Quadrant
        R4["R-04: Libclang Dynamic Library Missing"]
        R6["R-06: Sled Key-Value Storage Lock Contention"]
        R7["R-07: Upstream Tree-Sitter Grammar API Drift"]
    end

    style R1 fill:#ff9999,stroke:#cc0000,stroke-width:2px
    style R2 fill:#ff9999,stroke:#cc0000,stroke-width:2px
    style R3 fill:#ffcc99,stroke:#ff6600,stroke-width:2px
    style R5 fill:#ffcc99,stroke:#ff6600,stroke-width:2px
    style R4 fill:#ffff99,stroke:#cccc00,stroke-width:1px
    style R6 fill:#ffff99,stroke:#cccc00,stroke-width:1px
    style R7 fill:#ffff99,stroke:#cccc00,stroke-width:1px
```

### Risk Assessment Matrix Table

| Risk ID | Risk Title | Probability | Impact | Affected Subsystems / Crates | Primary Exposure & Symptom | Mitigation Strategy & Safeguards |
|---|---|---|---|---|---|---|
| **R-01** | Vector-Graph Index Desynchronization | **Medium** | **Critical** | [`cortex-indexer`](../../crates/cortex-indexer), [`cortex-graph`](../../crates/cortex-graph), [`cortex-vector`](../../crates/cortex-vector) | Graph index updated while LanceDB vector embeddings fail or lag, producing `partial` freshness state and mismatched hybrid search results. | Atomic dual-index watermarking in [`crates/cortex-indexer`](../../crates/cortex-indexer); explicit `explain_index_freshness` repair commands; strict tool refusal on `partial` freshness. |
| **R-02** | FalkorDB Daemon Connection Failure | **Medium** | **Critical** | [`cortex-graph`](../../crates/cortex-graph), [`cortex-cli`](../../crates/cortex-cli) | FalkorDB Redis daemon not running or TCP port 6379 occupied, preventing graph initialization and symbol graph traversal. | Unix domain socket support; automatic Redis container startup via CLI; `cortex doctor` preflight checks; exponential reconnect backoff. |
| **R-03** | Stdio Pipe Saturation & Transport Deadlocks | **Medium** | **High** | [`cortex-mcp`](../../crates/cortex-mcp) | Large MCP tool payloads ($\ge 1\text{ KiB}$) saturating OS stdio pipes during JSON-RPC tool tracing, causing client agent hangs. | Payload buffering in [`crates/cortex-mcp/src/response_buffer.rs`](../../crates/cortex-mcp/src/response_buffer.rs) returning lightweight URI handles (`codecortex://buffer/<id>`); strict token envelopes (`Envelope<T>`). |
| **R-04** | Libclang System Dependency Missing | **High** | **Medium** | [`cortex-clang`](../../crates/cortex-clang) | Host OS lacks `libclang.so` or `libclang.dylib`, preventing deep C/C++ AST indexing. | Fallback automatically to Tree-Sitter C/C++ grammars in [`crates/cortex-parser`](../../crates/cortex-parser); clear error diagnostics in `cortex doctor`. |
| **R-05** | High RSS Growth on Monorepos ($> 1\text{M LOC}$) | **Low** | **High** | [`cortex-indexer`](../../crates/cortex-indexer), [`cortex-analyzer`](../../crates/cortex-analyzer) | In-memory graph construction exhausting RAM (exceeding 250MB RSS) on massive multi-language monorepos. | Streaming batch indexing; paginated node insertion in FalkorDB; memory-mapped Arrow tables in LanceDB. |
| **R-06** | Sled Lock Contention under Concurrent Multi-Agent Writes | **Low** | **Medium** | [`cortex-a2a`](../../crates/cortex-a2a/src/task_store/sled_store.rs) | Concurrent agents in `A2aHub` writing task state simultaneously causing Sled database lock contention or disk flush stalls. | Read-heavy lock-free Sled access; async task queuing; automatic WAL log flushing policies. |
| **R-07** | Upstream Tree-Sitter Grammar API Drift | **Low** | **Medium** | [`cortex-parser`](../../crates/cortex-parser) | Updating tree-sitter crate versions breaking AST node type mappings for specific languages. | Pinned tree-sitter crate versions; comprehensive grammar integration unit test suite. |

---

## 2. Detailed Architectural Risk Breakdown

### 2.1 R-01: Vector-Graph Index Desynchronization
- **Context**: CodeCortex maintains a property graph in FalkorDB and vector embeddings in LanceDB. Because these databases run as distinct storage engines, an unexpected failure during indexing (e.g., embedding API rate limit, LanceDB disk write error) can cause FalkorDB to record new AST graph nodes while LanceDB retains older vector embeddings.
- **Consequences**: Hybrid search (`hybrid_search`) returns graph nodes whose semantic embeddings correspond to obsolete code states, leading autonomous agents to draw incorrect architectural inferences.
- **Mitigation & Safeguards**:
  - `cortex-core` enforces a two-phase freshness model (`ScopedPathFreshness`). Index operations commit watermarks to Sled only after *both* FalkorDB graph nodes and LanceDB vectors complete successfully.
  - If one modality succeeds and the other fails, the overall index freshness resolves to `partial`. `get_impact_graph` / `get_patch_context` refuse high-confidence edit/blast-radius claims when freshness is `stale`; `partial`/`unknown` disclose `high_confidence_claims=limited` and still return rows.

### 2.2 R-02: FalkorDB Daemon Dependency & Redis Port Collision
- **Context**: FalkorDB operates as a Redis module communicating over Redis Serialization Protocol (RESP) on default port `6379`. If an existing Redis instance is running on the developer's machine without the FalkorDB module loaded, port binding fails or graph queries return `ERR unknown command 'GRAPH.QUERY'`.
- **Consequences**: Graph indexing and Cypher queries fail instantly, disabling symbol call graphs and blast-radius impact analysis.
- **Mitigation & Safeguards**:
  - `cortex doctor` inspects port 6379 and executes a lightweight test query (`GRAPH.EXPLAIN`) during preflight checks.
  - `cortex-graph` supports connecting over Unix domain sockets (`/var/run/falkordb.sock`), isolating CodeCortex from system Redis instances.
  - `cortex cli` includes daemon management commands to spawn isolated containerized FalkorDB sidecars automatically.

### 2.3 R-03: Stdio Transport Buffer Saturation & Deadlocks
- **Context**: When running as an MCP server over stdio pipes, large JSON-RPC tool responses (e.g. whole-repository call graphs or massive context dumps) can exceed stdio OS pipe buffer capacity (typically 64 KiB on Linux/macOS).
- **Consequences**: The MCP server blocks waiting for the client to read stdio, while the client agent blocks waiting for the server to finish writing, resulting in a total deadlock.
- **Mitigation & Safeguards**:
  - `cortex-mcp` implements payload buffering in [`crates/cortex-mcp/src/response_buffer.rs`](../../crates/cortex-mcp/src/response_buffer.rs). Any payload $\ge 1\text{ KiB}$ is saved to in-memory ring storage, returning a lightweight URI handle (`codecortex://buffer/<id>`). Agents retrieve buffered content incrementally via `resources/read`.

---

## 3. Technical Debt Catalog

Technical debt items represent implementation compromises, temporary staging code, or refactoring opportunities within the workspace crates.

| Debt ID | Debt Category | Affected Crates & Primary Files | Debt Description | Architectural Impact | Refactoring Priority |
|---|---|---|---|---|---|
| **TD-01** | Stubs / Staging Code | [`cortex-pipeline`](../../crates/cortex-pipeline/src/stage.rs) | `stage.rs`, `embed.rs`, and `load.rs` contain ECL pipeline stubs rather than production indexing logic. | Production indexing runs exclusively through `cortex-indexer` and `cortex-vector`. `cortex-pipeline` remains unused staging code, creating architectural confusion. | **High** |
| **TD-02** | Architecture / Resilience | [`cortex-graph`](../../crates/cortex-graph/src/lib.rs) | Absence of an in-process fallback graph engine when FalkorDB Redis daemon is unavailable. | Disables all graph capabilities in environments where Redis/FalkorDB cannot be spawned or installed. | **High** |
| **TD-03** | Concurrency / I/O | [`cortex-parser`](../../crates/cortex-parser/src/lib.rs) | Legacy synchronous file reading (`std::fs::read_to_string`) used inside worker threads. | May block worker threads in Tokio multi-threaded async runtime during heavy batch ingestion. | **Medium** |
| **TD-04** | Code Quality / Performance | [`cortex-graph`](../../crates/cortex-graph/src/lib.rs) | Cypher query strings constructed using format macro concatenation (`format!("MATCH ...")`). | Increased GC/allocation overhead and potential Cypher query syntax error risk under complex parameters. | **Medium** |
| **TD-05** | Test Isolation | [`cortex-a2a`](../../crates/cortex-a2a/tests/) | Integration test suites write directly to disk storage paths instead of temporary isolated test directories (`tempfile`). | Flaky test behavior or file collision during parallel `cargo test` execution. | **Medium** |
| **TD-06** | Data Modeling | [`cortex-mcp`](../../crates/cortex-mcp), [`cortex-cli`](../../crates/cortex-cli) | Duplicate DTO struct definitions and manual conversion logic between MCP tool payloads and CLI output formatters. | Redundant code maintenance; potential field divergence when updating core models. | **Low** |
| **TD-07** | Governance Extensibility | [`cortex-analyzer`](../../crates/cortex-analyzer/src/cross_project.rs) | Rule-sync parser only partially supports non-Claude agent prompt rule formats (e.g. Cursor `.cursorrules` or Windsurf). | Restricts policy-as-code governance enforcement across diverse multi-agent platforms. | **Low** |
| **TD-08** | Benchmarking Realism | [`cortex-benches`](../../crates/cortex-benches/benches/performance_scenarios.rs) | Benchmark suite relies on synthetic code snippets rather than real-world large repository snapshots. | Benchmark metrics may understate cache misses or lock contention on 1M+ LOC codebases. | **Low** |

---

## 4. Itemized Technical Debt Analysis

### 4.1 TD-01: Non-Production Stubs in `cortex-pipeline`
- **Location**: [`crates/cortex-pipeline/src/stage.rs`](../../crates/cortex-pipeline/src/stage.rs)
- **Description**: The `cortex-pipeline` crate was initially designed for an Extract-Cognify-Embed-Load (ECL) architecture. However, production indexing logic was consolidated into [`crates/cortex-indexer`](../../crates/cortex-indexer) and [`crates/cortex-vector`](../../crates/cortex-vector). The `EmbedStage` and `LoadStage` implementations in `cortex-pipeline` are non-production stubs.
- **Architectural Impact**: Creates developer confusion regarding which crate owns index ingestion.
- **Remediation**: Deprecate or refactor `cortex-pipeline` to act as a lightweight wrapper over `cortex-indexer`, or merge ECL abstractions cleanly into `cortex-indexer`.

### 4.2 TD-02: Absence of Native In-Memory Graph Fallback
- **Location**: [`crates/cortex-graph/src/lib.rs`](../../crates/cortex-graph/src/lib.rs)
- **Description**: `cortex-graph` relies entirely on FalkorDB over Redis RESP protocol. There is currently no in-memory graph fallback (e.g., `petgraph` or an embedded Rust property graph engine) for environments where running Redis/FalkorDB is prohibited.
- **Architectural Impact**: Prevents lightweight zero-dependency CLI execution on constrained developer setups.
- **Remediation**: Implement a `GraphEngine` trait with `FalkorDbEngine` and `InMemGraphEngine` backends, allowing seamless fallback when FalkorDB is unreachable.

### 4.3 TD-03: Synchronous File I/O in Parser Routines
- **Location**: [`crates/cortex-parser/src/lib.rs`](../../crates/cortex-parser/src/lib.rs)
- **Description**: Several parsing helper functions use synchronous `std::fs::read_to_string` to load source files before passing buffers to Tree-Sitter.
- **Architectural Impact**: Executing synchronous disk I/O within Tokio worker threads can induce thread pool starvation during parallel workspace re-indexing.
- **Remediation**: Migrate file reads to `tokio::fs::read_to_string` or use mmap-backed file buffers for large source files.

### 4.4 TD-04: String-Concatenated Cypher Statements
- **Location**: [`crates/cortex-graph/src/lib.rs`](../../crates/cortex-graph/src/lib.rs)
- **Description**: Cypher queries are assembled using Rust `format!()` macro invocations rather than a structured parameter binding query builder.
- **Architectural Impact**: High string allocation churn during batch ingestion; risk of Cypher injection or escaping errors when file paths contain special characters.
- **Remediation**: Introduce a Cypher Query Builder struct in `cortex-graph` supporting parameter bindings (`$path`, `$name`, `$kind`).

---

## 5. Remediation Roadmap & Mitigation Strategies

The remediation roadmap outlines a phased strategy to address technical debt and mitigate operational risks over upcoming release cycles.

```mermaid
gantt
    title CodeCortex Technical Debt Remediation Roadmap
    dateFormat  YYYY-MM-DD
    section Phase 1: Near-Term Hardening
    TD-01 Clean up cortex-pipeline stubs       :active, p1_1, 2026-08-01, 2026-08-15
    TD-03 Migrate parser I/O to tokio::fs        :p1_2, 2026-08-05, 2026-08-20
    TD-04 Parameterized Cypher query builder     :p1_3, 2026-08-10, 2026-08-25
    section Phase 2: Architectural Resilience
    TD-02 In-memory petgraph fallback backend    :p2_1, 2026-09-01, 2026-09-30
    TD-05 Isolated tempdir integration tests     :p2_2, 2026-09-15, 2026-10-05
    R-01 Automated dual-index auto-repair        :p2_3, 2026-09-20, 2026-10-15
    section Phase 3: Platform Evolution
    TD-06 Unified DTO struct conversions        :p3_1, 2026-10-15, 2026-11-05
    TD-07 Cross-agent rule-sync parsers          :p3_2, 2026-11-01, 2026-11-20
    TD-08 Snapshot-based benchmark suites       :p3_3, 2026-11-15, 2026-12-05
```

### Remediation Phase Breakdown

1. **Phase 1: Near-Term Hardening (M5/M6)**:
   - Resolve **TD-01**: Refactor `cortex-pipeline` to align cleanly with `cortex-indexer`.
   - Resolve **TD-03**: Replace synchronous file reads with `tokio::fs` async I/O.
   - Resolve **TD-04**: Build a parameterized Cypher query builder in `cortex-graph`.

2. **Phase 2: Architectural Resilience**:
   - Resolve **TD-02**: Add `petgraph` in-memory graph fallback in `cortex-graph` for zero-dependency execution.
   - Resolve **TD-05**: Migrate all integration tests in `cortex-a2a` to `tempfile::tempdir()`.
   - Mitigate **R-01**: Implement automated background auto-repair routines triggering `cortex vector-index` repair whenever `partial` freshness is detected.

3. **Phase 3: Platform Evolution**:
   - Resolve **TD-06**: Extract shared DTO conversion traits into `cortex-core`.
   - Resolve **TD-07**: Extend `cortex-analyzer` rule-sync parsers for Cursor, Windsurf, and AGY agent manifests.
   - Resolve **TD-08**: Populate `cortex-benches` with real-world open-source repository snapshots.

---

## 6. Verification & Automated Debt Prevention

To prevent new technical debt from accumulating, CodeCortex enforces strict CI governance checks:

1. **Architecture & Coupling Compliance**:
   - `cortex analyze architecture` runs during CI pull-request checks, verifying that shared crate instability remains $I \le 0.80$ and maintainability indices satisfy $MI \ge 75.0$.

2. **Rule-Sync Policy Governance**:
   - `AGENTS.md` context discipline and security rules are validated via `cortex analyze rule-sync`, ensuring no unauthorized dependencies or raw unsafe pointers are introduced.

3. **Freshness Watermark Integrity Verification**:
   - Unit tests in `cortex-indexer` verify that any code edit invalidates stored watermarks, triggering explicit `stale` states until re-indexed.

