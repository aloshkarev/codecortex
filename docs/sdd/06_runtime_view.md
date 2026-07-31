# 6. Runtime View

The Runtime View describes the dynamic behavior, interaction flows, sequence diagrams, and runtime component interactions of CodeCortex across key operational scenarios. It details how the architectural components defined in [Section 05: Building Block View](05_building_block_view.md) collaborate to perform repository indexing, hybrid search queries, MCP tool execution, multi-agent proposal protocols, and patch context lifecycles.

---

## 6.1 Section 6.1: Full Repository Indexing Workflow

### 6.1.1 Overview & Architecture
Full repository indexing is the core ingestion workflow that transforms raw source repositories into an indexed semantic representation across FalkorDB (property graph) and LanceDB (vector embeddings). Triggered either by a file system modification detected by [`cortex-watcher`](../../crates/cortex-watcher) or an explicit CLI command (`cortex index`), the workflow is driven by [`Indexer::index_path_with_config_and_plan`](../../crates/cortex-indexer/src/indexer.rs). It executes six sequential phases with high-throughput parallelism, low memory footprint via disk edge spilling, and incremental state watermark tracking.

### 6.1.2 Sequence Diagram

```mermaid
sequenceDiagram
    autonumber
    participant FS as File System / CLI Trigger
    participant CW as cortex-watcher (notify)
    participant IDX as Indexer (cortex-indexer)
    participant DET as BuildDetector (cortex-indexer)
    participant SLD as Sled Hash Cache (hashes.db)
    participant PRS as Rayon Pool (cortex-parser / cortex-clang)
    participant PIP as cortex-pipeline (Extract / Cognify)
    participant GDB as NodeWriter / FalkorDB (cortex-graph)
    participant SPILL as EdgeSpill (DeferredIndexedSpill)
    participant VDB as EmbedStage / LanceStore (cortex-vector)

    FS->>CW: File System Event / CLI Command (cortex index)
    CW->>CW: Debounce file change events (2-second window)
    CW->>IDX: Transmit PathBuf vector over async mpsc channel
    IDX->>GDB: is_branch_index_current(repository, branch, commit)
    alt Index is already current (skip_if_current=true)
        GDB-->>IDX: Return true
        IDX-->>FS: Return IndexReport (Mode: Skipped, Freshness: Fresh)
    else Indexing required
        GDB-->>IDX: Return false
        IDX->>DET: detect(root) -> ProjectConfig & compile_commands.json
        DET-->>IDX: Return loaded project build configurations
        IDX->>SLD: Query path hash watermark (acquire_shared_hash_cache)
        
        loop Parallel Parsing & AST Extraction
            IDX->>PRS: Dispatch source files to Rayon ThreadPool
            PRS->>SLD: Check file content hash & metadata timestamp
            alt Cache Hit (Hash Unchanged)
                SLD-->>PRS: Return cached FileIndexState (Skip re-parse)
            else Cache Miss (File Modified / Created)
                PRS->>PRS: Detect language via Language::from_path_with_source
                alt C/C++ Header / Implementation
                    PRS->>PRS: Parse AST & CFG via cortex-clang libclang
                else Polyglot Source (Rust, TS, Python, Go, Java, C#, etc.)
                    PRS->>PRS: Parse CST via Tree-sitter (cortex-parser ParserRegistry)
                end
                PRS->>PIP: Run ExtractStage & CognifyStage
                PIP-->>PRS: Extract CodeNodes & CodeEdges into IndexedFile
                PRS->>SLD: Update path hash watermark entry
            end
        end

        loop Node Batching & Disk Edge Spilling
            IDX->>GDB: write_nodes / write_nodes_concurrent(CodeNode batch)
            GDB->>GDB: UNWIND node batch Cypher query (batch_size=4096)
            alt Edge buffer exceeds memory threshold
                IDX->>SPILL: Spill edge batch to disk (DeferredIndexedSpill)
            end
        end

        loop Deferred Edge Replay & Multi-Pass Resolution
            IDX->>SPILL: Stream spilled edges from disk
            SPILL-->>IDX: Return CodeEdge relationship batches
            IDX->>GDB: UNWIND edge batch Cypher queries (CALLS, DEFINES, IMPORTS)
            IDX->>GDB: resolve_call_targets (records phase_resolve_call_targets_secs)
            IDX->>IDX: Record phase_resolve_type_references_secs & phase_resolve_field_accesses_secs
            IDX->>IDX: Replay link_prototypes_to_definitions, include_resolve, & mod_resolve passes
        end

        loop Vector Embedding & Load Stage
            IDX->>VDB: Submit symbol docstrings & excerpts to EmbedStage / Embedder
            VDB->>VDB: Generate 1536-d vector embeddings (OpenAI / Ollama)
            VDB->>VDB: LoadStage: Upsert vectors into LanceStore with FRESHNESS_METADATA_KEY
        end

        IDX->>GDB: create_branch_index(repository, branch, commit_hash)
        GDB->>GDB: Upsert BranchIndexRecord into FalkorDB
        IDX->>SLD: Commit state watermark transaction to Sled DB
        IDX->>IDX: Promote index state to IndexFreshness::Fresh
        IDX-->>FS: Return IndexReport (Mode: Full/Incremental, Freshness: Fresh)
    end
```

### 6.1.3 Detailed Step-by-Step Execution Sequence

1. **Trigger & Change Detection**:
   - In daemon mode, [`cortex-watcher`](../../crates/cortex-watcher) captures operating system file system events using `notify_debouncer_mini` with a 2-second debounce window. Paths are transmitted via an async `mpsc::channel::<PathBuf>(128)`.
   - In CLI mode, the user invokes `cortex index`, passing target repository path and configuration flags.

2. **Preflight Verification & Branch Skip Guard**:
   - The indexer invokes [`Indexer::index_path_with_config_and_plan`](../../crates/cortex-indexer/src/indexer.rs).
   - If `skip_if_current` is enabled, the indexer queries FalkorDB via [`is_branch_index_current`](../../crates/cortex-graph/src/schema.rs). If the recorded commit hash matches working tree HEAD, indexing short-circuits immediately returning [`IndexRunMode::Skipped`](../../crates/cortex-indexer/src/incremental.rs).
   - Otherwise, [`BuildDetector::detect`](../../crates/cortex-indexer/src/build_detector.rs) scans the repository for build manifests (`Cargo.toml`, `CMakeLists.txt`, `compile_commands.json`, `package.json`).
   - Workspace paths are filtered using [`CortexIgnoreWalker`](../../crates/cortex-core/src/ignore.rs), and path hash watermarks are calculated via [`path_hash_watermark_with_deletions`](../../crates/cortex-indexer/src/hash.rs).

3. **Parallel AST Extraction**:
   - The indexer submits source files to a Rayon thread pool (`parse_rayon_pool`).
   - Each thread queries the Sled key-value store (`acquire_shared_hash_cache`). If file modification time and SHA-256 hash match the stored watermark, re-parsing is skipped.
   - On a cache miss, source code is read into memory, and [`Language::from_path_with_source`](../../crates/cortex-core/src/language.rs) identifies the grammar.
   - Polyglot files (Rust, TS, Python, Go, Java, C#) are parsed by [`ParserRegistry`](../../crates/cortex-parser/src/registry.rs).
   - C/C++ files (when `clang-cpp` is active) are parsed by [`cortex-clang`](../../crates/cortex-clang) using libclang under a process-wide `CLANG_MUTEX`.
   - The pipeline stages [`ExtractStage`](../../crates/cortex-pipeline/src/pipeline.rs) and [`CognifyStage`](../../crates/cortex-pipeline/src/pipeline.rs) convert CST nodes into [`CodeNode`](../../crates/cortex-core/src/model.rs) entities and [`CodeEdge`](../../crates/cortex-core/src/model.rs) relationships.

4. **Node Ingestion & Disk Edge Spilling**:
   - Extracted [`CodeNode`](../../crates/cortex-core/src/model.rs) items are pushed into [`NodeWriter`](../../crates/cortex-graph/src/writer.rs) via [`write_nodes`](../../crates/cortex-graph/src/writer.rs) / [`write_nodes_concurrent`](../../crates/cortex-graph/src/writer.rs) and ingested into FalkorDB in parameter-batched Cypher `UNWIND` queries (4,096 nodes/batch).
   - High-volume [`CodeEdge`](../../crates/cortex-core/src/model.rs) items (`CALLS`, `DEFINES`, `CONTAINS`, `FIELD_ACCESS`) are accumulated in memory.
   - When edge count exceeds configured memory limits, [`EdgeSpill`](../../crates/cortex-indexer/src/edge_spill.rs) writes edge batches to temporary disk spill files (`DeferredIndexedSpill`).

5. **Deferred Edge Replay & Cross-File Symbol Resolution**:
   - Spilled edge files are re-opened and streamed back into memory. Edges are ingested into FalkorDB via Cypher `UNWIND` queries.
   - The indexer runs multi-pass resolution passes, tracking stage durations in [`IndexReport`](../../crates/cortex-indexer/src/indexer.rs) metrics:
     1. *Call Target Resolution* ([`resolve_call_targets`](../../crates/cortex-indexer/src/indexer.rs), recorded in `phase_resolve_call_targets_secs`): Connects function calls to definitions.
     2. *Type Reference Resolution* (recorded in `phase_resolve_type_references_secs`): Links declarations and signatures to type nodes.
     3. *Field Access Resolution* (recorded in `phase_resolve_field_accesses_secs`): Connects field accesses for LCOM metrics.
     4. *Prototype Link Resolution* ([`link_prototypes_to_definitions`](../../crates/cortex-indexer/src/prototype_link.rs) in `prototype_link.rs`): Binds C/C++ forward declarations to implementations.
     5. *Include & Module Resolution* ([`include_resolve.rs`](../../crates/cortex-indexer/src/include_resolve.rs), [`mod_resolve.rs`](../../crates/cortex-indexer/src/mod_resolve.rs)): Maps `#include`, `use`, and `import` statements to target modules.

6. **Vector Embedding & Load Stage**:
   - [`EmbedStage`](../../crates/cortex-pipeline/src/pipeline.rs) extracts docstrings, signatures, and symbol body text from indexed nodes.
   - Texts are submitted to [`Embedder`](../../crates/cortex-vector/src/embedder.rs) ([`OpenAIEmbedder`](../../crates/cortex-vector/src/embedder.rs) or [`OllamaEmbedder`](../../crates/cortex-vector/src/embedder.rs)) to generate 1536-dimensional float vectors.
   - [`LoadStage`](../../crates/cortex-pipeline/src/pipeline.rs) upserts vectors into [`LanceStore`](../../crates/cortex-vector/src/lancedb_store.rs) or [`JsonStore`](../../crates/cortex-vector/src/json_store.rs), tagged with `FRESHNESS_METADATA_KEY = "fresh"`.

7. **State Watermark Commit & Freshness Promotion**:
   - The indexer constructs a [`BranchIndexRecord`](../../crates/cortex-graph/src/schema.rs) and commits it to FalkorDB via `create_branch_index`.
   - Sled DB hash cache watermarks are committed to disk.
   - Repository freshness status transitions to [`IndexFreshness::Fresh`](../../crates/cortex-core/src/model.rs).

---

## 6.2 Section 6.2: Hybrid Search & Code Intelligence Query

### 6.2.1 Overview & Intent-Driven Fusion
Hybrid search combines structural graph retrieval with high-dimensional vector semantic similarity. Orchestrated by [`HybridSearch::search`](../../crates/cortex-vector/src/hybrid.rs) and `cortex-mcp` ([`VectorService::hybrid_search`](../../crates/cortex-mcp/src/vector_service.rs)), with [`cortex-analyzer`](../../crates/cortex-analyzer/src/analyzer.rs) handling AST analysis and code intelligence ([`find_code`](../../crates/cortex-analyzer/src/analyzer.rs), [`analyze_structure`](../../crates/cortex-analyzer/src/analyzer.rs)), the query engine accepts user natural language prompts or code pattern queries, searches FalkorDB and LanceDB concurrently, fuses candidate rankings using Reciprocal Rank Fusion (RRF), applies intent prior weights, and redacts sensitive data via [`redact_secrets`](../../crates/cortex-mcp/src/handler.rs) prior to client delivery.

### 6.2.2 Sequence Diagram

```mermaid
sequenceDiagram
    autonumber
    participant Client as User / MCP Tool Client
    participant MCP as MCP Server / VectorService (cortex-mcp)
    participant ANZ as Analyzer (cortex-analyzer)
    participant GDB as GraphClient (cortex-graph / FalkorDB)
    participant HS as HybridSearch (cortex-vector)
    participant EMB as Embedder (OpenAI / Ollama)
    participant VDB as LanceStore (cortex-vector)
    participant SEC as Secret Redactor (cortex-mcp)

    Client->>MCP: Submit search request (query_text, limits, include_paths)
    MCP->>MCP: detect_intent(query_text) -> Intent (BugFix | Refactor | Architecture | Definition)

    par Concurrent Graph & Vector Retrieval
        MCP->>ANZ: find_code(query_text, SearchKind::Pattern, None)
        ANZ->>GDB: query_with_params(Cypher MATCH CodeNode with pattern/symbol)
        GDB->>GDB: Execute Cypher property graph query on FalkorDB
        GDB-->>ANZ: Return Vec<GraphSearchResult> (Exact symbol matches & topology)
        ANZ-->>MCP: Return candidate graph symbol nodes
    and Vector Embed & ANN Retrieval
        MCP->>HS: search(query_text, SearchType::Hybrid, k=40)
        HS->>EMB: embed(query_text) -> Vec<f32> (1536-dimensional query vector)
        EMB-->>HS: Return dense query vector
        HS->>VDB: search_with_filter(query_vector, k=40, freshness_filter)
        VDB-->>HS: Return Vec<SearchResult> (Cosine similarity candidates)
        HS->>HS: Compute BM25 full-text & lexical metadata hint scores
        HS-->>MCP: Return fused vector & BM25 search candidates
    end

    MCP->>MCP: Perform Reciprocal Rank Fusion (rrf_fuse_ids, k=60.0):
    Note over MCP: RRF_Score(d) = (w_graph / (60 + r_graph(d))) + (w_vec / (60 + r_vec(d)))
    MCP->>MCP: Apply Intent Prior Weight Matrix & Token Cost Penalties
    MCP->>MCP: Apply IndexFreshness Penalty Multiplier for stale targets
    MCP->>MCP: Filter candidate file paths against include_paths / exclude_paths
    
    loop Excerpt Sanitization
        MCP->>SEC: redact_secrets(source_snippet) -> Sanitized string
        SEC-->>MCP: Return sanitized source excerpt
    end

    MCP-->>Client: Return Vec<HybridResult> (Ranked, Sanitized, Token-Bounded)
```

### 6.2.3 Detailed Step-by-Step Execution Sequence

1. **Query Intake & Intent Classification**:
   - The user or MCP tool submits a query string along with scope filters (`include_paths`, `exclude_paths`) and result limits.
   - [`detect_intent`](../../crates/cortex-mcp/src/handler.rs) analyzes query syntax and keywords to classify task intent (`BugFix`, `Refactor`, `Architecture`, `Definition`, `Test`).

2. **Concurrent Full-Text / Vector Search & Graph Traversal**:
   - **Branch A (Graph Traversal)**: [`cortex-analyzer`](../../crates/cortex-analyzer/src/analyzer.rs) and [`GraphClient::query_with_params`](../../crates/cortex-graph/src/client.rs) execute Cypher queries on FalkorDB matching exact symbol names, module boundaries, signatures, and relationship paths (`CALLS`, `DEFINES`, `IMPORTS`).
   - **Branch B (Vector & BM25 Search)**: [`VectorService::hybrid_search`](../../crates/cortex-mcp/src/vector_service.rs) delegates to [`HybridSearch::search`](../../crates/cortex-vector/src/hybrid.rs), submitting query text to [`Embedder::embed`](../../crates/cortex-vector/src/embedder.rs) to generate a 1536-d float vector. [`LanceStore::search_with_filter`](../../crates/cortex-vector/src/lancedb_store.rs) executes approximate nearest neighbor (ANN) cosine similarity search against LanceDB tables. Concurrently, BM25 full-text scores are computed over symbol docstrings and metadata text hints.

3. **Reciprocal Rank Fusion (RRF) & Metadata Re-Ranking**:
   - Candidate result sets from graph search and vector/BM25 search are combined by symbol ID.
   - RRF scores are computed using [`rrf_fuse_ids`](../../crates/cortex-vector/src/hybrid.rs) with rank constant $k = 60.0$:
     $$RRF(d) = \frac{w_{\text{graph}}}{60.0 + r_{\text{graph}}(d)} + \frac{w_{\text{vec}}}{60.0 + r_{\text{vec}}(d)}$$
   - Weights $w_{\text{graph}}$ and $w_{\text{vec}}$ are dynamically adjusted based on detected intent (e.g. $w_{\text{graph}} = 0.8, w_{\text{vec}} = 0.2$ for `Definition`; $w_{\text{graph}} = 0.3, w_{\text{vec}} = 0.7$ for `Architecture`).
   - Candidates receive metadata penalties for token length (`token_cost_penalty`) and stale index status (`freshness_penalty`).

4. **Scope Filtering, Secret Redaction & Response Formatting**:
   - Candidate file paths are validated against user-defined scope bounds (`path_matches_scope`).
   - Source code snippets pass through [`redact_secrets`](../../crates/cortex-mcp/src/handler.rs) to sanitize credentials, API keys, and JWT tokens.
   - Formatted [`HybridResult`](../../crates/cortex-vector/src/hybrid.rs) records are returned to the caller.

---

## 6.3 Section 6.3: MCP Tool Execution & Routing Protocol

### 6.3.1 Overview & Architecture
CodeCortex integrates with LLM hosts (Claude Desktop, Cursor, Grok, ZED, Antigravity) via the Model Context Protocol (MCP) using [`CortexHandler`](../../crates/cortex-mcp/src/handler.rs) built on `rmcp` 1.1.0. The MCP server handles JSON-RPC tool calls, validates host permissions, enforces dynamic token budgets, performs L1 cache lookups, routes requests using `#[tool_router]` macro-decorated handlers ([`handlers/capsule.rs`](../../crates/cortex-mcp/src/handlers/capsule.rs), [`vector_service.rs`](../../crates/cortex-mcp/src/vector_service.rs), [`handlers/impact.rs`](../../crates/cortex-mcp/src/handlers/impact.rs)) through functions in the [`tool_router`](../../crates/cortex-mcp/src/intelligence/tool_router.rs) module (`spawn_tools_for_workflow`, `next_tools`), and returns structured response envelopes containing intelligence payloads and suggested follow-up tools.

### 6.3.2 Sequence Diagram

```mermaid
sequenceDiagram
    autonumber
    participant LLM as LLM Client (Claude / Cursor)
    participant RMCP as rmcp Server (cortex-mcp)
    participant HG as Host Guard & Profile
    participant HND as CortexHandler (cortex-mcp)
    participant CACHE as L1Cache (cortex-mcp)
    participant TR as tool_router module (intelligence::tool_router)
    participant ENG as CodeCortex Engine (Analyzer / Graph)
    participant ENV as EnvelopeBuilder (cortex-mcp)

    LLM->>RMCP: JSON-RPC tools/call {name: "get_patch_context", arguments: {...}}
    RMCP->>HND: call_tool(name, arguments)
    
    HND->>HG: Validate host permissions & mcp_profile feature flags
    alt Feature disabled or host unauthorized
        HG-->>HND: Access Denied / Feature Disabled
        HND-->>RMCP: Return Error CallToolResult (FEATURE_DISABLED)
    else Access Authorized
        HG-->>HND: Access Granted
        HND->>HND: resolve_repo_scope(repo_path)
        HND->>HND: mcp_scaled_budget(requested_tokens, min=256, max=12000)
        
        opt L1 Cache ETag Lookup
            HND->>CACHE: make_key("get_patch_context", scope, query_hash)
            CACHE-->>HND: Return Option<(Value, ETag)>
            alt Cache Hit & ETag matches If-None-Match
                HND-->>RMCP: Return 304 Not Modified Response Envelope
            end
        end

        HND->>ENG: Execute compute_patch_context(task, budget_tokens, scope)
        ENG->>ENG: Retrieve target symbol nodes & dependent unit tests
        ENG-->>HND: Return PatchContextData & target snippets

        HND->>TR: Request tool recommendations (tool_router::next_tools)
        TR-->>HND: Return ["get_api_contract", "get_test_context", "get_delta_context"]

        HND->>ENV: EnvelopeBuilder::new(started).success(PatchContextData)
        ENV->>ENV: Attach IndexFreshness, token_budget, audit metadata, & capsule URI
        ENV->>ENV: redact_secrets(payload_text)
        ENV-->>HND: Formatted CallToolResult Envelope

        opt Store Response in Cache
            HND->>CACHE: store(cache_key, envelope_value, ETag)
        end
        HND-->>RMCP: Transmit JSON-RPC response payload
        RMCP-->>LLM: Return tool execution response with suggested_next_tools
    end
```

### 6.3.3 Detailed Step-by-Step Execution Sequence

1. **JSON-RPC Request Reception & Security Check**:
   - An LLM Client sends a JSON-RPC request over stdio or HTTP/SSE.
   - The entry point method [`call_tool`](../../crates/cortex-mcp/src/handler.rs) on `CortexHandler` (implementing `rmcp::ServerHandler`) dispatches tool calls to `#[tool_router]` macro-decorated handlers ([`handlers/capsule.rs`](../../crates/cortex-mcp/src/handlers/capsule.rs), [`vector_service.rs`](../../crates/cortex-mcp/src/vector_service.rs), [`handlers/impact.rs`](../../crates/cortex-mcp/src/handlers/impact.rs)), parsing tool name and arguments against schemas ([`ContextCapsuleReq`](../../crates/cortex-mcp/src/requests.rs), [`PatchContextReq`](../../crates/cortex-mcp/src/requests.rs)).
   - Host guard verification (`host_guard.rs`) and feature flag evaluation (`ensure_enabled`) validate host permissions.

2. **Scope Normalization & Dynamic Budget Scaling**:
   - Repository paths are normalized using [`resolve_repo_scope`](../../crates/cortex-mcp/src/handler.rs).
   - Requested token budgets are scaled and clamped via [`mcp_scaled_budget`](../../crates/cortex-mcp/src/handler.rs) between 256 tokens and 12,000 tokens.

3. **L1 In-Memory Cache Lookup**:
   - The handler constructs a cache key via [`L1Cache::make_key`](../../crates/cortex-mcp/src/cache.rs).
   - On a cache hit with a matching `If-None-Match` header ETag, [`finish_not_modified_response`](../../crates/cortex-mcp/src/savings.rs) returns an HTTP 304 / empty payload to save token bandwidth.

4. **Engine Processing & Tool Routing**:
   - Domain handlers (e.g. [`handlers::capsule::get_patch_context`](../../crates/cortex-mcp/src/handlers/capsule.rs)) invoke engine lookups in [`cortex-analyzer`](../../crates/cortex-analyzer/src/analyzer.rs) and [`cortex-graph`](../../crates/cortex-graph/src/client.rs).
   - [`tool_router::next_tools`](../../crates/cortex-mcp/src/intelligence/tool_router.rs) calculates follow-up intelligence tools dynamically (e.g. `get_api_contract`, `get_delta_context`).

5. **Envelope Assembly & Delivery**:
   - Payload is wrapped using [`EnvelopeBuilder`](../../crates/cortex-mcp/src/contracts.rs).
   - Freshness indicators, token budget usage, and session capsule URIs (`codecortex://session/capsule/<uuid>`) are attached.
   - Source code strings pass through [`redact_secrets`](../../crates/cortex-mcp/src/handler.rs) before transmitting `CallToolResult` over the MCP transport.

---

## 6.4 Section 6.4: Agent-to-Agent (A2A) Multi-Agent Proposal Protocol

### 6.4.1 Overview & Architecture
Multi-agent collaboration is driven by [`cortex-a2a`](../../crates/cortex-a2a), enabling orchestrator agents to delegate engineering tasks to specialized worker sub-agents, broadcast status events, stream progress via Server-Sent Events (SSE), evaluate proposal consensus, and patch workspace files. Main components include [`A2aHub`](../../crates/cortex-a2a/src/hub.rs), [`A2aBus`](../../crates/cortex-a2a/src/bus.rs), [`WorkflowEngine`](../../crates/cortex-a2a/src/runtime/workflow.rs), and [`SledTaskStore`](../../crates/cortex-a2a/src/task_store/sled_store.rs).

### 6.4.2 Sequence Diagram

```mermaid
sequenceDiagram
    autonumber
    participant Orch as Orchestrator Agent
    participant HUB as A2aHub (cortex-a2a)
    participant STORE as SledTaskStore (a2a_tasks.db)
    participant BUS as A2aBus (mpsc Broadcast & Inboxes)
    participant WE as WorkflowEngine (JoinSet Parallel)
    participant Planner as PatchPlanner Worker
    participant Reviewer as PrReviewer Worker
    participant Validator as Validator Worker
    participant PUSH as PushDelivery (SSE Event Hub)

    Orch->>HUB: spawn_session(SpawnSessionRequest { task, workflow, roles, budget })
    HUB->>HUB: Generate task_id (UUIDv4) & context_id
    HUB->>STORE: save_task(A2aTaskRecord { state: TaskState::Submitted })
    HUB->>BUS: Initialize task broadcast bus & role inboxes
    HUB->>PUSH: publish(TaskStatusUpdateWire { state: "working" })
    HUB-->>Orch: Return SpawnSessionResponse { task_id, poll_url, subscribe_url }

    HUB->>WE: execute_parallel_workflow(task_id, roles)
    WE->>BUS: Publish TaskDelegation envelopes to role inboxes

    par JoinSet Parallel Worker Execution
        BUS->>Planner: Receive TaskDelegation (Role: PatchPlanner)
        Planner->>Planner: Compute patch proposal & diff changes
        Planner->>BUS: Publish CooperationArtifact (Patch Proposal)
    and
        BUS->>Reviewer: Receive TaskDelegation (Role: PrReviewer)
        Reviewer->>Reviewer: Evaluate impact graph, security, & AST cohesion
        Reviewer->>BUS: Publish CooperationArtifact (Review Score & Findings)
    and
        BUS->>Validator: Receive TaskDelegation (Role: Validator)
        Validator->>Validator: Execute test context checks & contract verification
        Validator->>BUS: Publish CooperationArtifact (Validation Vote: Approved)
    end

    loop SSE Telemetry Streaming
        BUS->>STORE: Record intermediate progress events in Sled DB
        BUS->>PUSH: Stream SSE event to subscribed clients (/api/v1/a2a/tasks/{id}/events)
    end

    WE->>WE: Consensus Evaluator: Aggregate role artifacts & voting thresholds
    WE->>STORE: update_state(task_id, TaskState::Completed)
    WE->>PUSH: publish(TaskStatusUpdateWire { state: "completed" })
    WE-->>HUB: Return consolidated ConsensusProposal
    
    HUB->>HUB: Apply approved Result Patching to workspace files
    HUB-->>Orch: Return final TaskWire with state: Completed & Artifact Payload
```

### 6.4.3 Detailed Step-by-Step Execution Sequence

1. **Session Spawning & Initialization**:
   - The Orchestrator calls [`A2aHub::spawn_session`](../../crates/cortex-a2a/src/hub.rs) with task goals, required worker roles (`PatchPlanner`, `PrReviewer`, `Validator`), path scope, and token budget.
   - `A2aHub` generates a `task_id` (UUIDv4), initializes an [`A2aTaskRecord`](../../crates/cortex-a2a/src/session.rs) in state [`TaskState::Submitted`](../../crates/cortex-a2a/src/session.rs), and persists it to [`SledTaskStore`](../../crates/cortex-a2a/src/task_store/sled_store.rs).

2. **Bus Binding & Parallel Dispatch**:
   - `A2aHub` instantiates [`A2aBus`](../../crates/cortex-a2a/src/bus.rs) with a 1024-capacity broadcast channel and per-role `mpsc` inboxes.
   - [`WorkflowEngine::send_parallel`](../../crates/cortex-a2a/src/runtime/workflow.rs) dispatches `TaskDelegation` envelopes to assigned worker roles using a `tokio::task::JoinSet`.
   - Concurrency across roles is governed by [`RoleGateway`](../../crates/cortex-a2a/src/runtime/gateway.rs) semaphores. Task status transitions to [`TaskState::Working`](../../crates/cortex-a2a/src/session.rs), emitting an SSE update via [`PushDelivery`](../../crates/cortex-a2a/src/push.rs).

3. **Parallel Worker Execution & Telemetry Streaming**:
   - Workers (`PatchPlanner`, `PrReviewer`, `Validator`) process tasks in parallel.
   - Intermediate progress, log streams, and metric updates are published over `A2aBus` using [`A2aEnvelope`](../../crates/cortex-a2a/src/envelope.rs).
   - `A2aHub` logs events into `SledTaskStore` and streams real-time SSE updates via [`TaskEventHub`](../../crates/cortex-a2a/src/task_events.rs).

4. **Consensus Evaluation & Result Patching**:
   - Workers return [`CooperationArtifact`](../../crates/cortex-a2a/src/cooperation.rs) payloads containing proposal diffs, review scores, and validation votes.
   - Consensus Evaluator aggregates artifacts, checks vote thresholds (e.g. approval by Validator and PrReviewer), updates task state to [`TaskState::Completed`](../../crates/cortex-a2a/src/session.rs), and applies approved patch proposals to workspace files.

---

## 6.5 Section 6.5: Patch Context Generation Lifecycle

### 6.5.1 Overview & Lifecycle Phases
The Patch Context Generation Lifecycle spans the complete edit workflow for AI agents: pulling pre-edit context, executing source code edits, extracting post-edit AST/graph deltas, and validating freshness. Orchestrated by [`get_patch_context`](../../crates/cortex-mcp/src/handlers/capsule.rs) and [`compute_patch_context`](../../crates/cortex-mcp/src/intelligence/patch.rs), this lifecycle guarantees that agents receive token-bounded context before modifying code and can verify incremental graph deltas afterward.

### 6.5.2 Sequence Diagram

```mermaid
sequenceDiagram
    autonumber
    participant Agent as Editing Agent (LLM)
    participant MCP as CortexHandler (cortex-mcp)
    participant SUB as get_patch_context (handlers::capsule)
    participant PCH as compute_patch_context (intelligence::patch)
    participant ANZ as Analyzer (cortex-analyzer)
    participant GDB as FalkorDB Graph
    participant SEC as Secret Redactor (cortex-mcp)
    participant FR as repo_envelope_freshness (cortex-mcp)

    Note over Agent, FR: Phase 1: Pre-Edit Context Pull
    Agent->>MCP: CallToolResult get_patch_context({task, budget_tokens: 8000, include_paths})
    MCP->>SUB: get_patch_context(handler, PatchContextReq)
    SUB->>SUB: resolve_repo_scope(include_paths)
    SUB->>PCH: compute_patch_context(analyzer, params)
    
    PCH->>ANZ: find_code(task, SearchKind::Pattern, None)
    ANZ->>GDB: Execute Cypher symbol query on FalkorDB
    GDB-->>ANZ: Return target CodeNode candidates
    ANZ-->>PCH: Return target symbol rows
    
    loop Snippet Excerpting & Secret Redaction
        PCH->>PCH: Filter path against scope (path_matches_scope)
        PCH->>SEC: redact_secrets(source_lines) -> Sanitized excerpt
        SEC-->>PCH: Return sanitized excerpt (<= 8 lines)
        PCH->>PCH: Extract first line as signature contract hint
        PCH->>PCH: Accumulate estimated_tokens (break if budget exceeded)
    end

    loop Dependent Unit Test Discovery
        PCH->>ANZ: find_tests_for(target_symbol_name)
        ANZ->>GDB: Query TEST_FOR / CALLS relationships
        GDB-->>ANZ: Return test function nodes
        ANZ-->>PCH: Return test names & paths
        PCH->>PCH: Append to likely_tests array
    end

    PCH->>FR: repo_envelope_freshness(include_paths)
    FR-->>PCH: Return index freshness label ("fresh")
    PCH-->>SUB: Return PatchContextData & IntelligencePack
    SUB-->>Agent: Return CallToolResult (Pre-Edit Context Capsule & session URI)

    Note over Agent, FR: Phase 2: Code Modification Execution
    Agent->>Agent: Apply source code changes to target files

    Note over Agent, FR: Phase 3: Post-Edit AST / Graph Delta Extraction & Freshness Validation
    Agent->>MCP: CallToolResult get_delta_context({pre_edit_hash, post_edit_hash})
    MCP->>ANZ: Parse post-edit CST & extract modified AST nodes/edges
    ANZ->>ANZ: Compute AST delta (Added / Removed / Modified CodeNodes)
    ANZ-->>Agent: Return AST & Graph Delta Context
    Agent->>FR: Check index_freshness_for_paths(modified_paths)
    FR-->>Agent: Return FreshnessState ("stale" -> triggers background re-index)
```

### 6.5.3 Detailed Step-by-Step Execution Sequence

1. **Pre-Edit Context Pull**:
   - The editing agent calls `get_patch_context` specifying task description, budget cap (`budget_tokens`), and scope paths (`include_paths`).
   - [`get_patch_context`](../../crates/cortex-mcp/src/handlers/capsule.rs) normalizes scope via [`resolve_repo_scope`](../../crates/cortex-mcp/src/handler.rs) and delegates to [`compute_patch_context`](../../crates/cortex-mcp/src/intelligence/patch.rs).
   - [`Analyzer::find_code`](../../crates/cortex-analyzer/src/analyzer.rs) queries FalkorDB for candidate symbol nodes.
   - Code snippets are truncated (<=8 lines), secrets are redacted via [`redact_secrets`](../../crates/cortex-mcp/src/handler.rs), and signature contract hints are extracted.
   - Dependent unit tests are discovered via [`Analyzer::find_tests_for`](../../crates/cortex-analyzer/src/analyzer.rs) and attached to `likely_tests`.
   - Payload is verified against `repo_envelope_freshness` and delivered to the agent as an [`IntelligencePack`](../../crates/cortex-mcp/src/intelligence/pack.rs).

2. **Code Modification**:
   - The agent applies code edits to local files based on the retrieved context capsule.

3. **Post-Edit Delta Extraction & Freshness Validation**:
   - The agent calls `get_delta_context` supplying pre-edit and post-edit file hashes.
   - `cortex-parser` re-parses modified files into CSTs, comparing symbol nodes to compute AST/graph deltas (added, removed, modified symbols).
   - Freshness validation (`index_freshness_for_paths`) detects path watermark changes, marking modified files `stale` to trigger incremental re-indexing by `cortex-watcher`.

---

## 6.6 Section 6.6: Cross-Scenario Function & Trait Trace Matrix

The following matrix maps primary architectural Rust types, functions, and traits across all five runtime scenarios:

| Crate Path | Struct / Trait / Function | 6.1: Indexing | 6.2: Search | 6.3: MCP Routing | 6.4: A2A Protocol | 6.5: Patch Context |
|------------|---------------------------|:-------------:|:-----------:|:----------------:|:-----------------:|:------------------:|
| `crates/cortex-indexer` | [`Indexer::index_path_with_config_and_plan`](../../crates/cortex-indexer/src/indexer.rs) | **Primary** | - | - | - | - |
| `crates/cortex-indexer` | [`EdgeSpill`](../../crates/cortex-indexer/src/edge_spill.rs) | **Primary** | - | - | - | - |
| `crates/cortex-pipeline` | [`ExtractStage`](../../crates/cortex-pipeline/src/pipeline.rs) / [`LoadStage`](../../crates/cortex-pipeline/src/pipeline.rs) | **Primary** | - | - | - | - |
| `crates/cortex-graph` | [`NodeWriter::write_nodes`](../../crates/cortex-graph/src/writer.rs) / [`write_nodes_concurrent`](../../crates/cortex-graph/src/writer.rs) | **Primary** | - | - | - | - |
| `crates/cortex-graph` | [`GraphClient::query_with_params`](../../crates/cortex-graph/src/client.rs) | Secondary | **Primary** | Secondary | Secondary | Secondary |
| `crates/cortex-graph` | [`create_branch_index`](../../crates/cortex-graph/src/schema.rs) | **Primary** | - | - | - | Secondary |
| `crates/cortex-vector` | [`LanceStore::search_with_filter`](../../crates/cortex-vector/src/lancedb_store.rs) | Secondary | **Primary** | Secondary | - | - |
| `crates/cortex-vector` | [`HybridSearch::search`](../../crates/cortex-vector/src/hybrid.rs) | - | **Primary** | Secondary | - | - |
| `crates/cortex-vector` | [`OpenAIEmbedder`](../../crates/cortex-vector/src/embedder.rs) / [`OllamaEmbedder`](../../crates/cortex-vector/src/embedder.rs) | Secondary | **Primary** | - | - | - |
| `crates/cortex-mcp` | [`VectorService::hybrid_search`](../../crates/cortex-mcp/src/vector_service.rs) | - | **Primary** | Secondary | - | - |
| `crates/cortex-analyzer` | [`Analyzer::find_code`](../../crates/cortex-analyzer/src/analyzer.rs) | - | Secondary | Secondary | Secondary | **Primary** |
| `crates/cortex-analyzer` | [`Analyzer::find_tests_for`](../../crates/cortex-analyzer/src/analyzer.rs) | - | - | Secondary | Secondary | **Primary** |
| `crates/cortex-mcp` | [`CortexHandler::call_tool`](../../crates/cortex-mcp/src/handler.rs) (`ServerHandler` trait) | - | - | **Primary** | Secondary | Secondary |
| `crates/cortex-mcp` | [`handlers::capsule::get_patch_context`](../../crates/cortex-mcp/src/handlers/capsule.rs) | - | - | Secondary | Secondary | **Primary** |
| `crates/cortex-mcp` | [`compute_patch_context`](../../crates/cortex-mcp/src/intelligence/patch.rs) | - | - | Secondary | Secondary | **Primary** |
| `crates/cortex-mcp` | [`tool_router`](../../crates/cortex-mcp/src/intelligence/tool_router.rs) module (`spawn_tools_for_workflow`, `next_tools`) | - | - | **Primary** | Secondary | Secondary |
| `crates/cortex-mcp` | [`L1Cache`](../../crates/cortex-mcp/src/cache.rs) | - | - | **Primary** | - | - |
| `crates/cortex-mcp` | [`EnvelopeBuilder`](../../crates/cortex-mcp/src/contracts.rs) | - | - | **Primary** | Secondary | Secondary |
| `crates/cortex-mcp` | [`redact_secrets`](../../crates/cortex-mcp/src/handler.rs) | - | Secondary | **Primary** | Secondary | **Primary** |
| `crates/cortex-a2a` | [`A2aHub::spawn_session`](../../crates/cortex-a2a/src/hub.rs) | - | - | - | **Primary** | Secondary |
| `crates/cortex-a2a` | [`SledTaskStore`](../../crates/cortex-a2a/src/task_store/sled_store.rs) | - | - | - | **Primary** | - |
| `crates/cortex-a2a` | [`A2aBus`](../../crates/cortex-a2a/src/bus.rs) | - | - | - | **Primary** | - |
| `crates/cortex-a2a` | [`WorkflowEngine::send_parallel`](../../crates/cortex-a2a/src/runtime/workflow.rs) | - | - | - | **Primary** | - |
| `crates/cortex-a2a` | [`PushDelivery`](../../crates/cortex-a2a/src/push.rs) | - | - | - | **Primary** | - |
