# 5. Building Block View

The Building Block View describes the static decomposition of CodeCortex into crates, modules, components, and interfaces. It adheres to the arc42 hierarchical decomposition pattern:

- **Level 1 (System Decomposition)**: Overall system architecture diagram illustrating all 13 workspace and shared crates across 5 logical architectural tiers, including complete inter-crate dependency relationships.
- **Level 2 (Building Block Breakdown)**: Comprehensive Crate Summary Matrix and detailed per-crate module breakdowns listing file paths, public structs, traits, enumerations, primary responsibilities, and interface contracts for every crate in the codebase.
- **Level 3 (Subsystem Deep-Dives)**: Low-level architectural specifications, internal component structures, and visual sequence/flow diagrams for three critical subsystems:
  - `cortex-indexer`: 6-phase parallel indexing pipeline, symbol link resolution passes, and disk edge spill streaming.
  - `cortex-analyzer`: Cypher query engine, Martin package architecture metrics ($C_a, C_e, I, A, D$), Maintainability Index engine, and 20+ code smell rules.
  - `cortex-a2a`: `A2aHub` orchestrator, `A2aBus` pub-sub broadcast, persistent `sled` task store, role manifest registry, and multi-agent consensus workflows.

---

## 5.1 Level 1 System Decomposition

The CodeCortex architecture is composed of **9 workspace crates** and **4 shared infrastructure crates** organized into 5 logical tiers. The following Mermaid `graph TD` diagram illustrates the system decomposition and inter-crate dependency relationships:

```mermaid
graph TD
    subgraph Tier 1: Interface & Communication
        CLI[cortex-cli]
        MCP[cortex-mcp]
        A2A[cortex-a2a]
    end

    subgraph Tier 2: Analysis & Workflows
        ANALYZER[cortex-analyzer]
        PIPELINE[cortex-pipeline]
        BENCHES[cortex-benches]
    end

    subgraph Tier 3: Indexing Engine
        INDEXER[cortex-indexer]
    end

    subgraph Tier 4: Shared Services & Frontends
        PARSER[cortex-parser]
        CLANG[cortex-clang]
        GRAPH[cortex-graph]
        VECTOR[cortex-vector]
        WATCHER[cortex-watcher]
    end

    subgraph Tier 5: Core Domain & Foundations
        CORE[cortex-core]
    end

    %% Tier 1 Dependencies
    CLI --> INDEXER
    CLI --> ANALYZER
    CLI --> MCP
    CLI --> WATCHER
    CLI --> CORE
    CLI --> A2A
    CLI --> GRAPH
    CLI --> VECTOR

    MCP --> A2A
    MCP --> ANALYZER
    MCP --> CORE
    MCP --> GRAPH
    MCP --> INDEXER
    MCP --> PARSER
    MCP --> VECTOR
    MCP --> WATCHER

    A2A --> CORE

    %% Tier 2 Dependencies
    ANALYZER --> GRAPH
    ANALYZER --> CORE

    BENCHES --> CORE
    BENCHES --> MCP
    BENCHES --> PARSER
    BENCHES --> PIPELINE
    BENCHES --> VECTOR
    BENCHES --> WATCHER

    %% Tier 3 Dependencies
    INDEXER --> ANALYZER
    INDEXER --> CORE
    INDEXER --> GRAPH
    INDEXER --> PARSER
    INDEXER --> CLANG

    %% Tier 4 Dependencies
    PARSER --> CORE
    CLANG --> PARSER
    CLANG --> CORE
    GRAPH --> CORE
    WATCHER --> INDEXER
    WATCHER --> CORE
```

---

## 5.2 Level 2 Building Blocks

### 5.2.1 Crate Summary Matrix

| Crate Name | Repository Path | Tier | Primary Responsibilities | Key Public Structs & Traits | Interface Contracts |
|---|---|---|---|---|---|
| **cortex-core** | [`cortex-core`](../../crates/cortex-core) | Core | Domain entities (`CodeNode`, `CodeEdge`), entity/edge kinds, configuration schema, error types, git operations, `.cortexignore` walker, path normalization. | `CodeNode`, `CodeEdge`, `EntityKind`, `EdgeKind`, `CortexConfig`, `CortexError`, `GitOperations`, `CortexIgnoreWalker` | Base domain definitions used across all workspace crates. Zero internal workspace dependencies. |
| **cortex-indexer** | [`cortex-indexer`](../../crates/cortex-indexer) | Indexing | 6-phase parallel indexing pipeline, build system detection, sled file hash caching, Rayon parallel parsing, UNWIND graph writes, disk edge spill, symbol link resolution passes. | `Indexer`, `IndexConfig`, `IndexReport`, `IndexPhase`, `BuildDetector`, `IncrementalIndexer`, `SkeletonBuilder`, `EdgeSpill` | Accepts repo path & config; writes property graph to FalkorDB and vector embeddings to LanceDB. |
| **cortex-analyzer** | [`cortex-analyzer`](../../crates/cortex-analyzer) | Analysis | Parameterized Cypher query engine, Martin architecture metrics ($C_a, C_e, I, A, D$), Maintainability Index, 20+ code smell rules, symbol navigation. | `Analyzer`, `ArchitectureAnalyzer`, `CouplingAnalyzer`, `SmellDetector`, `NavigationEngine`, `SymbolResolver`, `RefactoringEngine` | Queries FalkorDB via `GraphClient`; emits structured scorecards, metric reports, and symbol traces. |
| **cortex-mcp** | [`cortex-mcp`](../../crates/cortex-mcp) | Interface | Exposes 64+ bounded MCP tools, `Envelope<T>` wrappers, in-process ring buffer ($\ge 1\text{ KiB}$), auto-configurator for 7 editor targets (cursor, hermes, grok, codex, zed, claude, gemini), token savings ledger. | `CortexHandler`, `ToolMetadata`, `Envelope<T>`, `ResponseBuffer`, `SavingsLedger`, `QualityRegistry`, `McpServer` | Implements Model Context Protocol spec v1.0 over stdio/HTTP/WS transports. |
| **cortex-cli** | [`cortex-cli`](../../crates/cortex-cli) | Interface | CLI binary (`cortex`) handling subcommand routing (`index`, `analyze`, `doctor`, `mcp`, `workspace`), scope normalization (`resolve_repo_scope`), and diagnostic health checks. | `Cli`, `Commands`, `ProjectScope`, `OutputFormat`, `run_doctor` | CLI user entry point; parses terminal arguments and formats outputs as JSON/YAML/table. |
| **cortex-benches** | [`cortex-benches`](../../crates/cortex-benches) | Verification | Criterion benchmark suite matching `perf_budget.json` p95 targets, hermetic tempdir isolation, benchmark freshness gates. | `TWAG_BENCH_ENV`, `VECTOR_BENCH_ENV`, `require_env`, `freshness_blocks_high_confidence`, `reject_stale_freshness` | Gated in CI via `make perf-regression` and `check_perf_regression.py`. |
| **cortex-pipeline** | [`cortex-pipeline`](../../crates/cortex-pipeline) | Workflows | Experimental Extract-Cognify-Embed-Load (ECL) 4-stage pipeline framework (reference implementation). | `Pipeline`, `PipelineContext`, `Stage`, `ExtractStage`, `CognifyStage`, `EmbedStage`, `LoadStage` | Modular pipeline framework interface for stage-based file ingestion and processing. |
| **cortex-a2a** | [`cortex-a2a`](../../crates/cortex-a2a) | Interface | Agent-to-Agent v1.0 protocol hub (`A2aHub`), pub-sub broadcast bus (`A2aBus`), persistent task store (`sled`), gRPC/HTTP/SSE endpoints, multi-agent workflows. | `A2aHub`, `A2aBus`, `A2aEnvelope`, `A2aPayload`, `AgentRole`, `SledTaskStore`, `RoleManifestRegistry`, `A2aService` | Inter-agent communication over Protobuf/gRPC and HTTP/SSE REST protocols. |
| **cortex-clang** | [`cortex-clang`](../../crates/cortex-clang) | Shared | System `libclang` FFI bindings for C/C++ AST parsing, method override extraction, Basic Block Control Flow Graph (CFG) generation. | `probe_libclang`, `parse_cpp_file`, `ClangParseOptions`, `ParseResult`, `clang_args_from_compile_argv`, `CLANG_MUTEX` | Provides C/C++ AST/CFG parsing fallback to `cortex-indexer` when `libclang` is available. |
| **cortex-parser** | [`cortex-parser`](../../crates/cortex-parser) | Shared | Polyglot tree-sitter AST parsing engine covering 14 languages, signature extraction (`SignatureExtractor`). | `ParserRegistry`, `Parser`, `ParseResult`, `SignatureExtractor`, `Signature`, `Parameter`, `Visibility` | Shared parsing library converting source code strings into language AST nodes. |
| **cortex-graph** | [`cortex-graph`](../../crates/cortex-graph) | Shared | FalkorDB Redis RESP client (`GraphClient`), batch node writer (`NodeWriter`), connection pooling (`ConnectionPool`), schema migrations (`MigrationManager`), `.ccx` bundle store. | `GraphClient`, `NodeWriter`, `QueryEngine`, `BundleStore`, `ConnectionPool`, `MigrationManager`, `TimeoutExecutor`, `FalkorDbClient` | Low-level Redis RESP network client executing Cypher queries on FalkorDB. |
| **cortex-vector** | [`cortex-vector`](../../crates/cortex-vector) | Shared | Embedded LanceDB store (`LanceStore`, 1536-dim), embedding providers (OpenAI, Ollama, HashEmbedder), hybrid RRF reranker (`HybridSearch`). | `VectorStore`, `LanceStore`, `JsonStore`, `Embedder`, `OpenAIEmbedder`, `OllamaEmbedder`, `HashEmbedder`, `HybridSearch`, `VectorDocument` | Vector database abstraction storing float embeddings and executing ANN search. |
| **cortex-watcher** | [`cortex-watcher`](../../crates/cortex-watcher) | Shared | Continuous filesystem watching service (`WatchSession`) built on `notify-debouncer-mini`, smart debouncing, event filtering, backpressure management, background daemon. | `WatchSession`, `SmartWatchSession`, `SmartDebouncer`, `DebounceConfig`, `EventFilter`, `PerformanceManager`, `ProjectRegistry` | Event stream producer detecting filesystem modifications and notifying daemon jobs. |

---

### 5.2.2 Detailed Crate Specifications & Module Breakdowns

#### 1. `cortex-core` ([`crates/cortex-core`](../../crates/cortex-core))
- **File Location**: `crates/cortex-core/src/`
- **Module Breakdown**:
  - `model.rs`: Core domain models (`CodeNode`, `CodeEdge`, `IndexedFile`, `ProjectProfile`, `Repository`, `FreshnessReport`). Defines `EntityKind` (20 variants: `Repository`, `Directory`, `File`, `Module`, `Class`, `Struct`, `Interface`, `Trait`, `Function`, `Method`, `Field`, `Enum`, `EnumVariant`, `Macro`, `Constant`, `Variable`, `TypeAlias`, `Parameter`, `Property`, `BasicBlock`) and `EdgeKind` (22 variants: `Contains`, `Calls`, `Imports`, `Inherits`, `Implements`, `HasParameter`, `DefinedIn`, `References`, `Uses`, `Throws`, `Returns`, `HasField`, `HasMethod`, `HasProperty`, `Documents`, `Annotates`, `MemberOf`, `TypeReference`, `FieldAccess`, `SimilarTo`, `Overrides`, `ControlFlow`).
  - `error.rs`: `CortexError` enum (14 variants: `UnsupportedLanguage`, `Config`, `Parse`, `Database`, `Io`, `InvalidArgument`, `Timeout`, `Runtime`, `NotFound`, `AlreadyExists`, `Unauthorized`, `Connection`, `Embedding`, `Index`) and `Result<T>` type alias.
  - `language.rs`: `Language` enum supporting 14 programming languages (`Rust`, `C`, `Cpp`, `Python`, `Go`, `TypeScript`, `JavaScript`, `Java`, `Php`, `Ruby`, `Kotlin`, `Swift`, `Json`, `Shell`).
  - `complexity.rs`: Cyclomatic and cognitive complexity algorithms (`compute_cyclomatic_complexity`, `compute_cognitive_complexity`).
  - `config.rs`: `CortexConfig` schema managing graph database URLs, vector settings, LLM providers, and indexing policies.
  - `git.rs`: `GitOperations` trait and implementations (`GitInfo`, `BranchInfo`, `CommitInfo`, `BlameLine`, `BranchDiff`, `FileDiff`).
  - `ignore.rs`: `CortexIgnoreWalker` filtering files against `.gitignore` and `.cortexignore` policy rules.
  - `index_scope.rs`: Path normalizers (`graph_repository_path_for_index`, `canonicalize_lossy`, `normalize_root`).
  - `path_scope.rs`: `AnalyzePathFilters` path inclusion/exclusion matching using `globset`.
  - `project.rs`: `ProjectState`, `ProjectRef`, `ProjectConfig`, `BranchIndexInfo`, `ProjectSummary`.
  - `tokens.rs`: `count_tokens`, `estimate_baseline_from_sample`, `tokenizer_name`.
  - `a2a_config.rs` & `a2a_blackboard.rs`: `A2aConfig`, `AgentInsightRecord`, `A2aBlackboard` trait.
  - `mcp_config.rs`: `McpConfig`, `McpProfileKind`, `McpNetworkConfig`, `McpToolsConfig`.

#### 2. `cortex-indexer` ([`crates/cortex-indexer`](../../crates/cortex-indexer))
- **File Location**: `crates/cortex-indexer/src/`
- **Module Breakdown**:
  - `indexer.rs`: Top-level orchestrator (`Indexer`) driving the 6-phase parallel indexing pipeline (`IndexConfig`, `IndexReport`, `IndexProgress`, `IndexPhase`).
  - `build_detector.rs`: `BuildDetector` detecting workspace build systems (`Cargo`, `CMake`, `Make`, `GoModules`, `Python`, `Npm`, `Yarn`, `Pnpm`, `Mixed`) and extracting `compile_commands.json`.
  - `incremental.rs`: `IncrementalIndexer` managing `file_hash` state in `sled` (`hashes.db`) to enable skip-unchanged file processing.
  - `skeleton.rs`: `SkeletonBuilder` generating AST skeleton representations and docstring truncations.
  - `parallel.rs`: `AdaptiveBatcher` managing Rayon worker thread pools and batch sizing.
  - `reach.rs`: `ReachAccumulator` computing 3-level incoming caller reachability scores.
  - `clones.rs`: `CloneAccumulator` computing MinHash LSH code clone pairs.
  - `scoped_freshness.rs` & `hash.rs`: `ScopedPathFreshness`, `file_hash`, `path_hash_watermark_with_deletions`.
  - `edge_spill.rs`: `EdgeSpill` disk streaming container deferring graph relationship writes to prevent RAM exhaustion.
  - Symbol Link Resolution Passes: `mod_resolve.rs`, `include_resolve.rs`, `implements_resolve.rs`, `member_of_resolve.rs`, `prototype_link.rs`.

#### 3. `cortex-analyzer` ([`crates/cortex-analyzer`](../../crates/cortex-analyzer))
- **File Location**: `crates/cortex-analyzer/src/`
- **Module Breakdown**:
  - `analyzer.rs`: Parameterized Cypher query engine (`Analyzer`) constructing safe Cypher queries (`find_code`, `callers`, `callees`, `call_chain`, `class_hierarchy`, `dead_code`, `complexity`, `overrides`, `module_dependencies`).
  - `architecture.rs`: `ArchitectureAnalyzer` evaluating package stability, abstractness, and distance from the main sequence ($C_a, C_e, I, A, D$).
  - `coupling.rs`: `CouplingAnalyzer` calculating efferent/afferent coupling and cohesion metrics.
  - `metrics/`: `metrics/halstead.rs` (`HalsteadMetrics`), `metrics/maintainability.rs` (`maintainability_index`).
  - `code_smells.rs` & `smells/`: `SmellDetector` enforcing 20+ code smell rules across 5 categories (`bloaters.rs`, `change_preventers.rs`, `couplers.rs`, `dispensables.rs`, `oo_abusers.rs`).
  - `navigation.rs`: `NavigationEngine`, `QuickInfo` tracking symbol definitions and usages.
  - `symbol_resolve.rs`: `SymbolResolver` executing exact and fuzzy symbol resolution.
  - `duplication.rs` & `clones.rs`: `DuplicationDetector`.
  - `refactoring.rs`: `RefactoringEngine` generating automated refactoring suggestions.

#### 4. `cortex-mcp` ([`crates/cortex-mcp`](../../crates/cortex-mcp))
- **File Location**: `crates/cortex-mcp/src/`
- **Module Breakdown**:
  - `handler.rs`: `CortexHandler` implementation of the `rmcp` tool handler trait.
  - `tools.rs`: Static registry of 64+ tool metadata definitions (`ToolMetadata`, `ToolCostClass`, `TimeoutTier`, `IndexTier`, `TokenPolicy`, `PrivacyRisk`).
  - `response_buffer.rs`: `ResponseBuffer` ring buffer managing payloads $\ge 1\text{ KiB}$ with handles (`response_id`) and tool operators (`ctx_peek`, `ctx_grep`, `ctx_slice`, `ctx_stats`).
  - `savings.rs` & `quality.rs`: `SavingsLedger` tracking token savings; `QualityRegistry` checking system health gates.
  - `cache.rs`: `CacheHierarchy` providing multi-tiered response caching (L1 memory, L2 disk).
  - `editor_config/`: Editor auto-configuration modules for 7 editor targets: Cursor, Hermes, Grok, Codex, Zed, Claude, and Gemini.
  - `handlers/`: Tool execution sub-modules dispatching requests to analyzer, indexer, vector, and graph crates.

#### 5. `cortex-cli` ([`crates/cortex-cli`](../../crates/cortex-cli))
- **File Location**: `crates/cortex-cli/src/`
- **Module Breakdown**:
  - `main.rs`: CLI entry point parsing terminal arguments via `clap` (`Cli`, `Commands`) and initiating subcommand handlers.
  - `cli_indexing.rs`: CLI-driven graph and vector indexing execution logic.
  - `scope.rs`: `resolve_project_scope`, `resolve_repo_scope` handling repository path normalization and branch scope resolution.
  - `output.rs`: Terminal output formatting supporting JSON, YAML, and ANSI tables (`comfy-table`) (`OutputFormat`, `print_formatted`).
  - `setup_wizard.rs`: Interactive setup wizard (`cortex setup`).
  - `commands/`: Contains `doctor.rs` (with `run_doctor`) and `mod.rs`, while subcommand handlers are defined in `main.rs` and `cli_indexing.rs`.

#### 6. `cortex-benches` ([`crates/cortex-benches`](../../crates/cortex-benches))
- **File Location**: `crates/cortex-benches/src/` & `crates/cortex-benches/benches/`
- **Module Breakdown**:
  - `lib.rs` & `bench_guards.rs`: Opt-in environment variable gates (`TWAG_BENCH_ENV`, `VECTOR_BENCH_ENV`) and freshness guard functions (`freshness_blocks_high_confidence`, `reject_stale_freshness`).
  - `benches/`: 11 Criterion benchmark target suites (`performance_scenarios.rs`, `capsule_benchmark.rs`, `impact_benchmark.rs`, `cache_benchmark.rs`, `tfidf_benchmark.rs`, `parse_batch_benchmark.rs`, `pipeline_stage_benchmark.rs`, `watcher_perf_benchmark.rs`, `vector_smoke_benchmark.rs`, `graph_bulk_benchmark.rs`, `hybrid_search_benchmark.rs`).
  - `src/bin/token_efficiency_twag.rs`: Binary benchmark harness measuring token efficiency.

#### 7. `cortex-pipeline` ([`crates/cortex-pipeline`](../../crates/cortex-pipeline))
- **File Location**: `crates/cortex-pipeline/src/`
- **Module Breakdown**:
  - `pipeline.rs`: `Pipeline` struct managing execution order and stage registration.
  - `context.rs`: `PipelineContext` shared state container tracking extracted entity counters.
  - `stage.rs`: Stage implementations: `ExtractStage`, `CognifyStage`, `EmbedStage` (stub emitting `hash-v1-stub`), `LoadStage` (stub updating counters).

#### 8. `cortex-a2a` ([`crates/cortex-a2a`](../../crates/cortex-a2a))
- **File Location**: `crates/cortex-a2a/src/`
- **Module Breakdown**:
  - `hub.rs`: `A2aHub` orchestrator managing task execution, agent role registration, and workflow routines.
  - `bus.rs`: `A2aBus` in-process pub-sub broadcast bus using `tokio::sync::broadcast` and role MPSC channels.
  - `envelope.rs` & `payload.rs`: `A2aEnvelope`, `A2aPayload` tagged enum message definitions.
  - `roles.rs`: `AgentRole` enum (`Gateway`, `Indexer`, `Analyzer`, `PatchPlanner`, `PrReviewer`, `Validator`, `TestbedRunner`, `DpiSpecialist`, `TemporalCorrelator`, `Implementer`).
  - `closed_loop.rs`: `closed_loop_sdd` stages, stop rules, idempotency keys, write-scope gate.
  - `wire.rs` & `spec_codec.rs`: Spec-compliant A2A JSON wire codecs.
  - `task_store/`: `SledTaskStore` persistent task database.
  - `cooperation.rs`: Workflow routines (`consensus_review`, `patch_plan`, `impact_review`, `pr_review`, `closed_loop_sdd`).

#### 9. `cortex-clang` ([`crates/cortex-clang`](../../crates/cortex-clang))
- **File Location**: `crates/cortex-clang/src/`
- **Module Breakdown**:
  - `lib.rs`: Entry point containing `probe_libclang()`, `parse_cpp_file()`, `ClangParseOptions`, and process-wide `CLANG_MUTEX`.
  - `ids.rs`: Unique identifier generators (`file_id`, `entity_id`).
  - Visitors: C++ AST visitors extracting classes, methods, inheritance (`BaseSpecifier`), overrides (`visit_overrides`), calls (`visit_calls`), and basic block CFGs (`emit_cfg_for_fn`).

#### 10. `cortex-parser` ([`crates/cortex-parser`](../../crates/cortex-parser))
- **File Location**: `crates/cortex-parser/src/`
- **Module Breakdown**:
  - `registry.rs`: `ParserRegistry` mapping file extensions to tree-sitter language grammars across 14 languages.
  - `parser_impl.rs`: `Parser` struct and `ParseResult` AST output container.
  - `signature.rs`: `SignatureExtractor`, `Signature`, `Parameter`, `Visibility`, `SelfType`.
  - `languages/`: Language-specific query configurations across 14 languages.

#### 11. `cortex-graph` ([`crates/cortex-graph`](../../crates/cortex-graph))
- **File Location**: `crates/cortex-graph/src/`
- **Module Breakdown**:
  - `client.rs` & `falkordb.rs`: `GraphClient` and `FalkorDbClient` Redis RESP client wrappers.
  - `writer.rs`: `NodeWriter` UNWIND batch insertion engine.
  - `pool.rs`: `ConnectionPool`, `PoolConfig`, `PooledConnection`.
  - `query_engine.rs` & `scoped_query.rs`: `QueryEngine`, `ScopedQueryBuilder`.
  - `migration.rs`: `MigrationManager` schema migration executor.
  - `bundle.rs`: `BundleStore` export/import engine for `.ccx` graph bundles.

#### 12. `cortex-vector` ([`crates/cortex-vector`](../../crates/cortex-vector))
- **File Location**: `crates/cortex-vector/src/`
- **Module Breakdown**:
  - `lancedb_store.rs`: `LanceStore` embedded LanceDB vector database store.
  - `embedder.rs`: `Embedder` trait and implementations (`OpenAIEmbedder`, `OllamaEmbedder`, `HashEmbedder`).
  - `hybrid.rs`: `HybridSearch` Reciprocal Rank Fusion (RRF) reranking engine.
  - `schema.rs`: `VectorDocument`, `VectorMetadata`, `FRESHNESS_METADATA_KEY`.

#### 13. `cortex-watcher` ([`crates/cortex-watcher`](../../crates/cortex-watcher))
- **File Location**: `crates/cortex-watcher/src/`
- **Module Breakdown**:
  - `watcher.rs`: `WatchSession` and `SmartWatchSession` filesystem watcher wrappers.
  - `debounce.rs`: `SmartDebouncer`, `DebounceConfig`, event priority calculator.
  - `filter.rs`: `EventFilter`, `EventFilterBuilder` path and extension filter rules.
  - `perf.rs`: `PerformanceManager`, `BackpressureController`, `BoundedEventQueue`.
  - `daemon.rs`: Background daemon event loop and job runner functions.

---

## 5.3 Level 3 Building Blocks

Level 3 provides deep-dive architectural specifications, internal component structures, and visual sequence/flow diagrams for three primary subsystems: `cortex-indexer`, `cortex-analyzer`, and `cortex-a2a`.

---

### 5.3.1 Subsystem 1: `cortex-indexer` (Indexing Engine Pipeline)

`cortex-indexer` transforms raw local Git repository source files into property graph nodes/edges in FalkorDB and 1536-dimensional vector embeddings in LanceDB.

#### Architectural Breakdown
1. **6 Indexing Phases (`IndexPhase`)**:
   - **Phase 1: Preflight (`BuildDetector`)**: Inspects repository root for build manifests (`Cargo.toml`, `CMakeLists.txt`, `go.mod`, `package.json`, `pyproject.toml`) and reads `compile_commands.json` for C/C++.
   - **Phase 2: Discovery (`CortexIgnoreWalker`)**: Traverses source directories filtering files against `.gitignore`, `.cortexignore`, global policy exclusions, file size caps ($<10\text{ MiB}$), and sled hash database (`hashes.db`) cache records.
   - **Phase 3: Parsing (`AdaptiveBatcher`)**: Dispatches discoverable files to Rayon thread pool worker threads. Invokes `cortex-parser` for tree-sitter AST extraction across 14 languages, or `cortex-clang` for C/C++ AST/CFG parsing.
   - **Phase 4: Persistence (`NodeWriter` & `EdgeSpill`)**: Writes `CodeNode` items in UNWIND batches (up to 4096 items) sharded across `falkordb_write_pool_size` connections. Streams relationship edges (`CodeEdge`) to disk spill files (`EdgeSpill`), sorting and replaying them in post-processing.
   - **Phase 5: Linking (Resolution Passes)**: Executes 5 cross-file symbol resolution passes:
     - `mod_resolve`: Connects module import trees (`MODULE` $\xrightarrow{\text{IMPORTS}}$ `MODULE`).
     - `include_resolve`: Resolves C/C++ header inclusions (`FILE` $\xrightarrow{\text{INCLUDES}}$ `FILE`).
     - `implements_resolve`: Links struct implementations to interface traits (`STRUCT` $\xrightarrow{\text{IMPLEMENTS}}$ `INTERFACE`).
     - `member_of_resolve`: Binds functions and fields to parent structs/classes (`FUNCTION` $\xrightarrow{\text{MEMBER_OF}}$ `CLASS`).
     - `prototype_link`: Connects function declarations to definition implementations (`DECLARATION` $\xrightarrow{\text{DEFINES}}$ `FUNCTION`).
   - **Phase 6: Precomputation**: Computes 3-level incoming caller reach counts (`reach.rs`), MinHash LSH code clone pairs (`clones.rs`), and pre-computed skeleton summaries (`skeleton.rs`). Marks `BranchIndexRecord` fresh.

#### 6-Phase Indexing Sequence Diagram
```mermaid
sequenceDiagram
    autonumber
    participant CLI as cortex-cli / User
    participant Indexer as Indexer Engine
    participant Sled as Sled Hashes DB
    participant Rayon as Rayon Worker Pool
    participant Spill as EdgeSpill Disk Storage
    participant FalkorDB as FalkorDB Graph Store
    participant LanceDB as LanceDB Vector Store

    CLI->>Indexer: run_index(repo_path, config)
    activate Indexer

    Note over Indexer: Phase 1: Preflight
    Indexer->>Indexer: BuildDetector::detect_build_system()

    Note over Indexer: Phase 2: Discovery
    Indexer->>Sled: Check file_hash(path)
    Sled-->>Indexer: Return cached hashes (filter unchanged files)

    Note over Indexer: Phase 3: Parsing
    Indexer->>Rayon: Dispatch changed files to batch workers
    activate Rayon
    Rayon->>Rayon: Parse AST via cortex-parser / cortex-clang
    Rayon-->>Indexer: Return (CodeNodes, CodeEdges)
    deactivate Rayon

    Note over Indexer: Phase 4: Persistence
    Indexer->>FalkorDB: UNWIND upsert CodeNodes (batch <= 4096)
    Indexer->>Spill: Write CodeEdges to temporary disk spill file
    Indexer->>Spill: Replay sorted EdgeSpill streams to FalkorDB UNWIND
    Indexer->>LanceDB: Upsert code snippet embeddings (1536-dim)

    Note over Indexer: Phase 5: Linking
    Indexer->>FalkorDB: Execute resolution passes (mod, include, implements, member_of, prototype)

    Note over Indexer: Phase 6: Precomputation
    Indexer->>FalkorDB: Compute Reachability (D1..D3) & MinHash Clone Pairs
    Indexer->>FalkorDB: Mark BranchIndexRecord freshness = "fresh"

    Indexer-->>CLI: Return IndexReport
    deactivate Indexer
```

---

### 5.3.2 Subsystem 2: `cortex-analyzer` (Static Analysis & Architecture Quality Engine)

`cortex-analyzer` performs parameterized graph analytics, architecture quality scorecard evaluation, and code smell detection.

#### Architectural Breakdown
1. **Parameterized Cypher Query Engine (`Analyzer`)**:
   - Wraps `GraphClient` and constructs safe parameterized Cypher queries scoped to `repository_path` and `branch`.
   - Key query methods: `find_code`, `callers`, `callees`, `call_chain`, `class_hierarchy`, `dead_code`, `complexity`, `overrides`, `module_dependencies`.
2. **Martin Package Architecture Metrics & Scorecard (`ArchitectureAnalyzer`)**:
   - Computes Robert C. Martin's package metrics for module stability and abstractness:
     - **Afferent Coupling ($C_a$)**: Number of external modules depending on this module.
     - **Efferent Coupling ($C_e$)**: Number of external modules this module depends on.
     - **Instability ($I$)**: $I = \frac{C_e}{C_a + C_e}$ (0 = max stability, 1 = max instability).
     - **Abstractness ($A$)**: $A = \frac{\text{Abstract Symbols}}{\text{Total Symbols}}$.
     - **Distance from Main Sequence ($D$)**: $D = |A + I - 1|$ (0 = ideal balance).
   - Categorizes modules into Architectural Zones:
     - **Main Sequence Zone**: $D \approx 0$ (Balanced stability & abstractness).
     - **Zone of Pain**: $I \approx 0, A \approx 0$ (Highly stable, rigid, concrete code).
     - **Zone of Uselessness**: $I \approx 1, A \approx 1$ (Highly abstract, unused code).
3. **Maintainability Index Engine (`metrics/maintainability.rs`)**:
   - Calculates Coleman-Oman Maintainability Index ($MI$):
     $$MI = 171 - 5.2 \ln V - 0.23 G - 16.2 \ln L$$
     where $V$ is Halstead Volume, $G$ is Cyclomatic Complexity, and $L$ is Lines of Code (LOC). Normalized to 0–100 score.
4. **Code Smell Engine (`SmellDetector`)**:
   - Evaluates 20+ smell categories grouped into 5 families:
     - **Bloaters**: Long Method, Large Class, Primitive Obsession, Long Parameter List.
     - **Change Preventers**: Divergent Change, Shotgun Surgery, Parallel Inheritances.
     - **Couplers**: Feature Envy, Inappropriate Intimacy, Message Chains, Middle Man.
     - **Dispensables**: Dead Code, Speculative Generality, Duplicate Code, Data Class.
     - **OO Abusers**: Switch Statements, Refused Bequest, Alternative Classes.

#### Architecture Analysis Flowchart
```mermaid
flowchart TD
    subgraph Request & Scope
        REQ[CLI / MCP Query] --> SCOPE[Scope Resolver: repo_path + branch]
    end

    subgraph Cypher Graph Analytics
        SCOPE --> QUERY[Analyzer: Cypher Parameterized Query]
        QUERY --> GRAPH[(FalkorDB Graph Store)]
        GRAPH --> RAW[Raw Cypher Record Stream]
    end

    subgraph Metrics & Analysis Computation
        RAW --> MARTIN[ArchitectureAnalyzer: Ca, Ce, I, A, D]
        RAW --> HALSTEAD[metrics/halstead.rs: Halstead Volume V]
        RAW --> MI_ENG[metrics/maintainability.rs: Maintainability Index MI]
        RAW --> SMELL[SmellDetector: 20+ Code Smell Rules]
    end

    subgraph Scorecard Aggregation
        MARTIN --> REPORT[ArchitectureQualityReport]
        HALSTEAD --> REPORT
        MI_ENG --> REPORT
        SMELL --> REPORT
    end

    REPORT --> OUT[JSON / ANSI Table Output]
```

---

### 5.3.3 Subsystem 3: `cortex-a2a` (Multi-Agent Protocol Hub)

`cortex-a2a` provides inter-agent task delegation, state persistence, and consensus negotiation for autonomous agent swarms.

#### Architectural Breakdown
1. **Multi-Agent Orchestration Hub (`A2aHub`)**:
   - Central hub managing task state, agent role configurations (`RoleManifestRegistry`), in-memory ring event log (`MAX_HUB_EVENTS = 10,000`), and role gateway routing (`RoleGateway`).
2. **In-Process Pub-Sub Broadcast Bus (`A2aBus`)**:
   - Asynchronous broadcast channel built on `tokio::sync::broadcast` (capacity 1024) and role-specific `mpsc` channels (`DashMap<AgentRole, Sender<Arc<A2aEnvelope>>>`).
3. **Persistent Task Store (`SledTaskStore`)**:
   - Embedded `sled` database storing task records (`TaskWire`), state transitions, and event logs across process restarts (`~/.cortex/a2a/tasks`).
4. **4 Multi-Agent Workflow Routines (`cooperation.rs`)**:
   - `consensus_review`: Iterative negotiation loop between `PatchPlanner`, `Analyzer`, `Validator`, and `Gateway` roles up to `consensus_max_rounds`.
   - `patch_plan`: Constructs structured patch plans with risk evaluations by querying `get_patch_context` and `get_api_contract`.
   - `impact_review`: Traces blast radius and signals `GraphMutationSignal` events to peer agents.
   - `pr_review`: Executes diff-aware PR reviews combining structural diffs and graph metrics.

#### Multi-Agent Consensus Review Sequence Diagram
```mermaid
sequenceDiagram
    autonumber
    participant Gateway as AgentRole::Gateway
    participant Hub as A2aHub & SledTaskStore
    participant Planner as AgentRole::PatchPlanner
    participant Analyzer as AgentRole::Analyzer
    participant Validator as AgentRole::Validator

    Gateway->>Hub: spawn_session(consensus_review, task_desc)
    activate Hub
    Hub->>Hub: Persist initial TaskState::Pending in Sled

    Hub->>Planner: Dispatch TaskDelegation via A2aBus
    activate Planner
    Planner->>Planner: Build PatchPlan (get_patch_context)
    Planner-->>Hub: Emit StrategyProposal payload
    deactivate Planner

    Hub->>Analyzer: Dispatch StrategyProposal
    activate Analyzer
    Analyzer->>Analyzer: Evaluate structural impact & code smells
    Analyzer-->>Hub: Emit CodeInsight (risk_level, suggested_action)
    deactivate Analyzer

    Hub->>Validator: Dispatch CodeInsight for validation
    activate Validator
    Validator->>Validator: Run build plan & test verification
    Validator-->>Hub: Emit Accept / Reject vote
    deactivate Validator

    alt Vote == Accept
        Hub->>Hub: Update TaskState::Completed
        Hub-->>Gateway: Return CooperationArtifact (Consensus Approved)
    else Vote == Reject & round < max_rounds
        Hub->>Planner: Re-dispatch TaskDelegation with feedback
    end
    deactivate Hub
```
