# Section 08: Crosscutting Concepts

This document describes the system-wide crosscutting concepts, mechanisms, and architectural policies that govern the **CodeCortex** platform. These concepts span multiple workspace crates and enforce consistency in domain modeling, error handling, concurrency, persistence, security, freshness evaluation, dual-index query routing, and observability.

Related SDD sections:
- [01 Introduction & Goals](01_introduction_and_goals.md) — High-level goals and quality targets.
- [02 Architecture Constraints](02_architecture_constraints.md) — Technical, organizational, and convention constraints.
- [03 Context & Scope](03_context_and_scope.md) — System boundaries and external interfaces.
- [04 Solution Strategy](04_solution_strategy.md) — Core architectural patterns and design principles.
- [05 Building Block View](05_building_block_view.md) — Crate decomposition and component boundaries.
- [06 Runtime View](06_runtime_view.md) — Dynamic sequence flows and tool execution.
- [07 Deployment View](07_deployment_view.md) — Distribution models, Docker containers, and environment bounds.
- [09 Architecture Decisions](09_architecture_decisions.md) — Architectural Decision Records (ADRs).
- [10 Quality Requirements](10_quality_requirements.md) — Quality tree and scenario matrix.
- [11 Risks & Technical Debt](11_risks_and_technical_debt.md) — Technical debt and mitigation strategies.
- [12 Glossary](12_glossary.md) — Terminology and acronym definitions.

---

## 1. Domain Model & Core Abstractions

CodeCortex establishes a unified semantic domain model for representing software codebases, structural relationships, indexing metadata, and multi-agent interaction primitives. The core abstractions are declared in [`crates/cortex-core/src/model.rs`](../../crates/cortex-core/src/model.rs) and [`crates/cortex-a2a/src/lib.rs`](../../crates/cortex-a2a/src/lib.rs).

### 1.1 Code Graph Entities & Relationships

The code graph represents software structure as a property graph containing **Nodes** (AST entities, files, directories, repositories) and **Edges** (structural, reference, call, and semantic relationships).

#### Node Representation (`CodeNode`)
Defined in [`crates/cortex-core/src/model.rs:160-170`](../../crates/cortex-core/src/model.rs):
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeNode {
    pub id: String,
    pub kind: EntityKind,
    pub name: String,
    pub path: Option<String>,
    pub line_number: Option<u32>,
    pub lang: Option<Language>,
    pub source: Option<String>,
    pub docstring: Option<String>,
    pub properties: HashMap<String, String>,
}
```

- **`EntityKind` Enum** ([`crates/cortex-core/src/model.rs:7-29`](../../crates/cortex-core/src/model.rs)): Represents 20 distinct code construct types across supported languages:
  `Repository`, `Directory`, `File`, `Function`, `Method`, `Class`, `Struct`, `Trait`, `Interface`, `Enum`, `EnumVariant`, `Macro`, `Variable`, `Constant`, `Parameter`, `TypeAlias`, `Module`, `Property`, `Field`, `BasicBlock`.
  Each entity maps to a standardized Cypher node label via `EntityKind::cypher_label(&self) -> &'static str`.

#### Edge Representation (`CodeEdge`)
Defined in [`crates/cortex-core/src/model.rs:173-178`](../../crates/cortex-core/src/model.rs):
```rust
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeEdge {
    pub from: String,
    pub to: String,
    pub kind: EdgeKind,
    pub properties: HashMap<String, String>,
}
```

- **`EdgeKind` Enum** ([`crates/cortex-core/src/model.rs:61-90`](../../crates/cortex-core/src/model.rs)): Represents 22 structural and semantic relationship types:
  `Contains`, `Calls`, `Imports`, `Inherits`, `Implements`, `HasParameter`, `DefinedIn`, `References`, `Uses`, `Throws`, `Returns`, `HasField`, `HasMethod`, `HasProperty`, `Documents`, `Annotates`, `MemberOf`, `TypeReference`, `FieldAccess`, `SimilarTo`, `Overrides`, `ControlFlow`.
  Each edge maps to a Cypher relationship type via `EdgeKind::cypher_rel_type(&self) -> &'static str`.

#### File & Repository Aggregates
- **`IndexedFile`** ([`crates/cortex-core/src/model.rs:181-191`](../../crates/cortex-core/src/model.rs)): Encapsulates parsed entities and edges for a single source file:
  ```rust
  pub struct IndexedFile {
      pub path: String,
      pub language: Language,
      pub content_hash: String,
      pub nodes: Vec<CodeNode>,
      pub edges: Vec<CodeEdge>,
      pub parse_has_error: bool,
  }
  ```
- **`Repository`** ([`crates/cortex-core/src/model.rs:203-207`](../../crates/cortex-core/src/model.rs)): Encapsulates a workspace repository root, name, and active filesystem watcher status.

### 1.2 Multi-Language Support (`Language`)
Declared in [`crates/cortex-core/src/lib.rs:19-35`](../../crates/cortex-core/src/lib.rs) and [`crates/cortex-parser/src/lib.rs:14-32`](../../crates/cortex-parser/src/lib.rs), CodeCortex supports 14 programming and data languages:
- **Languages**: `Rust`, `Python`, `Go`, `TypeScript`, `JavaScript`, `C`, `C++`, `Java`, `PHP`, `Ruby`, `Kotlin`, `Swift`, `JSON`, `Shell`.
- Parsing is powered by Tree-Sitter grammars with optional libclang integration (`crates/cortex-clang`) for C/C++ AST control-flow basic block analysis.

### 1.3 A2A Inter-Agent Protocol Types
Declared in [`crates/cortex-a2a/src/lib.rs:26-56`](../../crates/cortex-a2a/src/lib.rs) and [`crates/cortex-a2a/src/envelope.rs`](../../crates/cortex-a2a/src/envelope.rs):
- **`A2aEnvelope`**: Standardized JSON message container with mandatory routing fields (`id`, `sender_id`, `recipient_id`, `created_at_utc`, `payload_kind`).
- **`A2aPayload`**: Message content types (`TaskProposal`, `TaskStateUpdate`, `PatchContext`, `ReviewConsensus`, `RoleManifestSync`).
- **`A2aTaskRecord`**: Persistent state record tracking inter-agent task lifecycle (`Submitted`, `Working`, `Completed`, `Failed`, `Canceled`).

### 1.4 Domain Entity & Relationship Diagram

```mermaid
classDiagram
    class Repository {
        +String path
        +String name
        +bool watched
    }

    class IndexedFile {
        +String path
        +Language language
        +String content_hash
        +Vec~CodeNode~ nodes
        +Vec~CodeEdge~ edges
        +bool parse_has_error
    }

    class CodeNode {
        +String id
        +EntityKind kind
        +String name
        +Option~String~ path
        +Option~u32~ line_number
        +Option~Language~ lang
        +Option~String~ source
        +Option~String~ docstring
        +HashMap properties
    }

    class CodeEdge {
        +String from
        +String to
        +EdgeKind kind
        +HashMap properties
    }

    class EntityKind {
        <<enumeration>>
        Repository
        Directory
        File
        Function
        Method
        Class
        Struct
        Trait
        Interface
        Enum
        EnumVariant
        Macro
        Variable
        Constant
        Parameter
        TypeAlias
        Module
        Property
        Field
        BasicBlock
        +cypher_label() String
    }

    class EdgeKind {
        <<enumeration>>
        Contains
        Calls
        Imports
        Inherits
        Implements
        HasParameter
        DefinedIn
        References
        Uses
        Throws
        Returns
        HasField
        HasMethod
        HasProperty
        Documents
        Annotates
        MemberOf
        TypeReference
        FieldAccess
        SimilarTo
        Overrides
        ControlFlow
        +cypher_rel_type() String
    }

    Repository "1" *-- "*" IndexedFile : contains
    IndexedFile "1" *-- "*" CodeNode : declares
    IndexedFile "1" *-- "*" CodeEdge : connects
    CodeNode --> EntityKind : typed by
    CodeEdge --> EdgeKind : typed by
    CodeNode "1" -- "*" CodeEdge : source / target
```

---

## 2. Error Handling Strategy & Resilience

Error handling in CodeCortex follows a structured, multi-tier strategy ensuring strong domain classification, actionable user feedback, retry guidance for transient failures, and specification compliance for inter-agent communication.

### 2.1 Domain Error Taxonomy (`CortexError`)

All core operations use the `CortexError` enum defined in [`crates/cortex-core/src/error.rs:6-35`](../../crates/cortex-core/src/error.rs) built on `thiserror::Error`:

```rust
#[derive(Debug, Error)]
pub enum CortexError {
    #[error("unsupported language for path: {0}")]
    UnsupportedLanguage(String),
    #[error("configuration error: {0}")]
    Config(String),
    #[error("parse error in {path}: {message}")]
    Parse { path: String, message: String },
    #[error("database error: {0}")]
    Database(String),
    #[error("io error: {0}")]
    Io(String),
    #[error("invalid argument: {0}")]
    InvalidArgument(String),
    #[error("operation timed out: {0}")]
    Timeout(String),
    #[error("runtime error: {0}")]
    Runtime(String),
    #[error("not found: {0}")]
    NotFound(String),
    #[error("already exists: {0}")]
    AlreadyExists(String),
    #[error("unauthorized: {0}")]
    Unauthorized(String),
    #[error("connection error: {0}")]
    Connection(String),
    #[error("embedding error: {0}")]
    Embedding(String),
    #[error("index error: {0}")]
    Index(String),
}
```

#### Error Classification & Retry Policy
`CortexError` provides two key methods for automated recovery and logging ([`crates/cortex-core/src/error.rs:43-70`](../../crates/cortex-core/src/error.rs)):
- **`is_retryable(&self) -> bool`**: Returns `true` for transient infrastructure failures (`Connection`, `Timeout`, `Database`). Callers (such as indexing retry loops or MCP backend queries) automatically retry operations when `is_retryable()` is `true`.
- **`category(&self) -> &'static str`**: Maps errors to fixed string categories (`"language"`, `"config"`, `"parse"`, `"database"`, `"io"`, `"argument"`, `"timeout"`, `"runtime"`, `"not_found"`, `"conflict"`, `"auth"`, `"connection"`, `"embedding"`, `"index"`) for telemetry tag aggregation.

### 2.2 Inter-Agent Protocol Errors (`A2aErrorBody` & `A2aErrorKind`)

A2A inter-agent HTTP/REST endpoints implement the A2A error specification via `A2aErrorKind` and `A2aErrorBody` declared in [`crates/cortex-a2a/src/a2a_errors.rs:6-59`](../../crates/cortex-a2a/src/a2a_errors.rs):

```rust
pub enum A2aErrorKind {
    TaskNotFoundError,
    TaskNotCancelableError,
    PushNotificationNotSupportedError,
    UnsupportedOperationError,
    ContentTypeNotSupportedError,
    InvalidAgentResponseError,
    ExtendedAgentCardNotConfiguredError,
    ExtensionSupportRequiredError,
    VersionNotSupportedError,
}
```

Each error maps strictly to standard HTTP status codes:
- **HTTP 404 (Not Found)**: `TaskNotFoundError`.
- **HTTP 400 (Bad Request)**: `TaskNotCancelableError`, `PushNotificationNotSupportedError`, `UnsupportedOperationError`, `ContentTypeNotSupportedError`, `ExtendedAgentCardNotConfiguredError`, `ExtensionSupportRequiredError`, `VersionNotSupportedError`.
- **HTTP 500 (Internal Error)**: `InvalidAgentResponseError`.

`A2aErrorBody::into_http_response(self)` converts internal errors directly into standard JSON payloads containing `{"error": "...", "message": "..."}` for client consumption.

### 2.3 Error Taxonomy Matrix

| Error Variant / Kind | Category | Retryable | HTTP Status | System / Agent Action |
|---|---|---|---|---|
| `CortexError::Connection` | `connection` | **Yes** | 503 Service Unavailable | Retry with exponential backoff (up to 3 attempts). |
| `CortexError::Timeout` | `timeout` | **Yes** | 504 Gateway Timeout | Retry query with larger timeout or smaller scope. |
| `CortexError::Database` | `database` | **Yes** | 500 Internal Error | Re-acquire FalkorDB connection; check redis status. |
| `CortexError::Parse` | `parse` | No | 422 Unprocessable | Log parse error; mark `parse_has_error: true` on file. |
| `CortexError::NotFound` | `not_found` | No | 404 Not Found | Return `None` or structured warning to MCP client. |
| `CortexError::Config` | `config` | No | 400 Bad Request | Refuse startup / execution; display CLI resolution guide. |
| `A2aErrorKind::TaskNotFoundError` | `a2a` | No | 404 Not Found | Return standard A2A error payload to caller agent. |
| `A2aErrorKind::InvalidAgentResponse` | `a2a` | No | 500 Internal Error | Reject agent payload; log schema validation failure. |

---

## 3. Async Runtime & Concurrency Model

CodeCortex uses a hybrid concurrency model combining **Tokio** for asynchronous network I/O and daemon task scheduling, and **Rayon** for multi-threaded CPU-heavy parsing and hash computation.

### 3.1 Tokio Async Runtime Framework
- **Runtime Setup**: Configured workspace-wide with multi-threaded runtime (`tokio = { version = "1", features = ["rt-multi-thread", "sync", "time", "net", "process", "signal", "io-util"] }`).
- **I/O Bound Endpoints**: MCP server transport (`crates/cortex-mcp`), A2A HTTP daemon (`crates/cortex-a2a`), and FalkorDB TCP communication (`crates/cortex-graph`) execute fully asynchronously on Tokio task pools.

### 3.2 Offloading CPU-Bound Tasks (`spawn_blocking` & `rayon`)
To avoid blocking the Tokio event loop during heavy CPU computations:
1. **`tokio::task::spawn_blocking`**:
   Used in `cortex-indexer` ([`crates/cortex-indexer/src/indexer.rs:1382`](../../crates/cortex-indexer/src/indexer.rs)) and `cortex-watcher` ([`crates/cortex-watcher/src/daemon.rs:985`](../../crates/cortex-watcher/src/daemon.rs)) to offload file system reads, Sled KV database disk accesses, and Tree-Sitter AST lookahead parsing.
2. **Rayon Parallel Iterators**:
   Configured in `cortex-indexer` ([`crates/cortex-indexer/src/parallel.rs`](../../crates/cortex-indexer/src/parallel.rs)) via `ParallelConfig` (`num_threads`, `min_batch_size`, `max_batch_size`, `work_stealing`). Parallel file hashing (BLAKE3) and AST symbol extraction process large batches across all physical CPU cores using `par_iter()` and `into_par_iter()`.

### 3.3 Synchronization & Shared State
- **Thread Safety**: State shared across task boundaries (e.g. `HASH_CACHE_REGISTRY` in [`crates/cortex-indexer/src/indexer.rs:30`](../../crates/cortex-indexer/src/indexer.rs)) uses `Arc<RwLock<...>>` or `Arc<Mutex<...>>`.
- **Cooperative Cancellation**: Long-running index scans and watcher tasks observe `tokio_util::sync::CancellationToken` tokens to allow graceful shutdown without corrupting database states.

---

## 4. State Management, Persistence & Caching

CodeCortex uses an embedded key-value store (**Sled**) alongside in-memory concurrent maps (**DashMap**) to manage persistent indices, watermark states, and temporary query caches.

### 4.1 Embedded Key-Value Storage (`sled`)
Sled (`sled = "0.34"`) provides a high-performance, zero-dependency, thread-safe embedded B-tree KV store used in two primary subsystems:

1. **Hash Cache Watermark Tracking** ([`crates/cortex-indexer/src/scoped_freshness.rs`](../../crates/cortex-indexer/src/scoped_freshness.rs)):
   `acquire_shared_hash_cache` opens a shared Sled database located by default at `~/.cortex/cache/hash_cache.sled`. The store maintains file content hashes keyed by `repo_path:branch:file_path`. Comparing disk BLAKE3 content hashes against cached Sled watermarks enables instant incremental indexing and path-scoped freshness evaluation.
2. **AST Skeleton Cache** ([`crates/cortex-indexer/src/skeleton.rs`](../../crates/cortex-indexer/src/skeleton.rs)):
   Stores precomputed file AST skeletons (`SkeletonCache`) to bypass re-parsing unchanged source files across CLI invocations.
3. **A2A Persistent Task Store (`SledTaskStore`)** ([`crates/cortex-a2a/src/task_store/sled_store.rs`](../../crates/cortex-a2a/src/task_store/sled_store.rs)):
   Persists inter-agent task records (`task:<id>`) and event logs (`event:<id>`) to enable hub restart recovery without losing running task states or message envelopes.

### 4.2 In-Memory Caching & State Eviction
- **`DashMap`**: Used across `cortex-mcp` and `cortex-analyzer` for non-blocking concurrent read/write lookup of active repository scopes, cached index freshness snapshots, and workspace rules.
- **Cache Invalidation**: Modifying source files invalidates matching Sled watermarks and triggers incremental graph node/edge replacement in FalkorDB and vector embedding updates in LanceDB.

---

## 5. Security, Scope Isolation & Data Protection

CodeCortex implements strict security mechanisms to enforce workspace scope isolation, protect confidential data, and prevent context leakage to LLM clients.

### 5.1 Canonical Repository Scope Resolution (`resolve_repo_scope`)
To prevent repository scope drift, path alias mismatches (`.` vs `./` vs `/absolute/path`), or accidental cross-repository queries, all MCP tool handlers invoke `resolve_repo_scope` declared in [`crates/cortex-mcp/src/repo_scope.rs:9-15`](../../crates/cortex-mcp/src/repo_scope.rs):

```rust
pub(crate) fn resolve_repo_scope(repo_path: Option<&str>) -> String {
    let path: PathBuf = match repo_path.map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) => PathBuf::from(p),
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    cortex_core::graph_repository_path_for_index(&path, None)
}
```
All graph lookups and vector searches query strictly by canonicalized repository paths.

### 5.2 Secret Redaction Filter (`redact_secrets`)
Before returning source snippets or tool response payloads to AI agent clients, text outputs pass through `redact_secrets` in [`crates/cortex-mcp/src/intelligence/types.rs:28-48`](../../crates/cortex-mcp/src/intelligence/types.rs):

```rust
pub fn redact_secrets(input: &str) -> String {
    input
        .lines()
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            if lower.contains("api_key")
                || lower.contains("apikey")
                || lower.contains("secret")
                || lower.contains("password")
                || lower.contains("token")
                || lower.contains("authorization:")
                || lower.contains("private_key")
            {
                "[REDACTED_SECRET_LINE]"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}
```
Any line containing private key signatures, API keys, bearer tokens, or password strings is replaced with `[REDACTED_SECRET_LINE]`.

### 5.3 Filesystem Boundary Enforcement (`CortexIgnoreWalker`)
Indexing and watching operations respect file boundaries defined by `.cortexignore` and `.gitignore` via `CortexIgnoreWalker` ([`crates/cortex-core/src/ignore.rs`](../../crates/cortex-core/src/ignore.rs)). Policy excludes (`policy_excludes`) explicitly prevent indexing sensitive directories such as `.git`, `node_modules`, `target/`, `.env`, and private key stores.

---

## 6. Index Freshness Semantics

Index freshness is a core governance primitive in CodeCortex. High-impact operations (such as architecture grade evaluation or patch blast-radius analysis) require explicit freshness verification before executing.

### 6.1 Freshness States (`IndexFreshness`)
Declared in [`crates/cortex-core/src/model.rs:134-156`](../../crates/cortex-core/src/model.rs):

```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum IndexFreshness {
    Fresh,
    Warming,
    Stale,
    Partial,
    #[default]
    Unknown,
}
```

#### Meaning & Impact Trustworthiness Matrix

| Label | Meaning | `is_trustworthy_for_impact` | System Behavior & Tool Policy |
|---|---|---|---|
| **`fresh`** | Modality matches current file hashes, branch state, and worktree. | **`true`** | All tools (structural, impact, architecture) execute normally. |
| **`warming`** | Background index jobs queued or actively processing. | `false` | Tools return warning that indexing is in progress; output may be partial. |
| **`stale`** | Index timestamp predates disk file hashes or git commit state. | `false` | High-confidence impact tools issue hard warnings or refuse execution. |
| **`partial`** | One modality is fresh while the other is missing, stale, or unknown. | `false` | Indicates modality mismatch (e.g. Graph fresh + Vector missing). Prompts repair command. |
| **`unknown`** | Repository not registered or index backend unavailable. | `false` | High-confidence tools refuse execution. Prompts user to register/index repo. |

### 6.2 Dual-Modality Combination Logic
Graph and vector index freshness are evaluated independently. Function `combine_graph_vector_freshness` ([`crates/cortex-mcp/src/intelligence/freshness.rs:102-136`](../../crates/cortex-mcp/src/intelligence/freshness.rs)) combines them into an `overall` freshness state:

- **Graph `Fresh` + Vector `Stale/Unknown/Partial`**: Overall = `partial`. Emits warning:
  `"Graph index is fresh but vector index is <status>; run 'cortex vector-index <repo>' for semantic search."`
- **Vector `Fresh` + Graph `Stale/Unknown/Partial`**: Overall = `partial`. Emits warning:
  `"Vector index is fresh but graph index is <status>; run 'cortex index <repo>' to repair structural tools."`
- **Graph `Fresh` + Vector `Fresh`**: Overall = `fresh`. High-confidence tools operate with maximum trust.

### 6.3 Freshness Evaluation Flow Diagram

```mermaid
flowchart TD
    A[Tool Request Invocated] --> B[Resolve Canonical Scope: resolve_repo_scope]
    B --> C[Query Modality Freshness: index_status]
    C --> D{Evaluate Graph & Vector States}
    
    D -->|Graph == Fresh AND Vector == Fresh| E[Overall Status: FRESH]
    D -->|Graph == Fresh AND Vector != Fresh| F[Overall Status: PARTIAL]
    D -->|Vector == Fresh AND Graph != Fresh| G[Overall Status: PARTIAL]
    D -->|Both Stale / Modified Worktree| H[Overall Status: STALE]
    D -->|Jobs Processing in Background| I[Overall Status: WARMING]
    D -->|Repo Not Registered / Service Down| J[Overall Status: UNKNOWN]

    E --> K{Requires Impact Trust?}
    K -->|is_trustworthy_for_impact == true| L[Execute High-Confidence Tool Analysis]
    
    F --> M[Emit Repair Prompt: cortex vector-index <repo>]
    G --> N[Emit Repair Prompt: cortex index <repo>]
    H & I & J --> O[Tool Issues Hard Warning / Refuses Impact Claim]

    M & N & O --> P{Requires Impact Trust?}
    P -->|Yes| Q[Refuse Impact Claim / Soft Failure]
    P -->|No| R[Execute Scoped Tool with Warning Metadata]
```

---

## 7. Graph vs Vector Dual Index Architecture

CodeCortex implements a dual-index storage architecture designed to balance precise structural graph traversal with rich semantic similarity search.

```
+-----------------------------------------------------------------------------------+
|                                  CodeCortex Platform                              |
+-----------------------------------------------------------------------------------+
                                         |
                       +-----------------+-----------------+
                       |                                   |
                       v                                   v
        +----------------------------+       +----------------------------+
        |   Property Graph Index     |       |    Vector Embedding Index  |
        |   (FalkorDB / Cypher)      |       |    (LanceDB / Arrow)       |
        +----------------------------+       +----------------------------+
        | - Structural AST nodes     |       | - Dense chunk embeddings   |
        | - Calls, Imports, Inherits |       | - Natural language search  |
        | - Blast-radius analysis    |       | - Semantic code match      |
        | - Cypher queries           |       | - RRF hybrid search        |
        +----------------------------+       +----------------------------+
                       |                                   |
                       +-----------------+-----------------+
                                         |
                                         v
        +-----------------------------------------------------------------+
        |                    Dual-Modality Router                             |
        |  (cortex-mcp / freshness-gated tool routing / repair commands)   |
        +-----------------------------------------------------------------+
```

### 7.1 Property Graph Index (FalkorDB)
- **Crate**: [`crates/cortex-graph`](../../crates/cortex-graph/src/lib.rs).
- **Backend**: FalkorDB property graph engine via Redis RESP protocol (`GRAPH.QUERY`).
- **Capabilities**: Stores exact code symbol nodes (`CodeNode`) and relationship edges (`CodeEdge`). Enables multi-hop Cypher queries for call graph navigation, interface implementations, type hierarchies, and change impact blast-radius computation.

### 7.2 Vector Embedding Index (LanceDB)
- **Crate**: [`crates/cortex-vector`](../../crates/cortex-vector/src/lib.rs).
- **Backend**: LanceDB in-process columnar vector store (`lancedb = "0.26"`) powered by Apache Arrow.
- **Capabilities**: Stores dense vector embeddings of code chunks and documentation strings generated via FastEmbed or external provider APIs. Powers semantic code search, natural language symbol location, and hybrid Reciprocal Rank Fusion (RRF).

### 7.3 Dual Index Routing & Repair
MCP tool handlers determine which engine to target based on query intent:
- **Structural Routing**: Calls, symbol references, callers, and blast radius route to FalkorDB (`crates/cortex-graph`).
- **Semantic Routing**: Natural language questions, concept search, and doc queries route to LanceDB (`crates/cortex-vector`).
- **Modality Repair Commands**:
  - To re-index structural graph: `cortex index <repo_path>`
  - To re-index vector embeddings: `cortex vector-index <repo_path>`

---

## 8. Infrastructure Crosscutting Concerns

System-wide operations rely on consistent logging, terminal formatting, and configuration distribution patterns across all workspace crates.

### 8.1 Structured Telemetry & Tracing
- **Tracing Framework**: Uses `tracing` and `tracing-subscriber` across `cortex-cli`, `cortex-mcp`, and `cortex-watcher`.
- **Level Controls**: Standard log levels (`error`, `warn`, `info`, `debug`, `trace`) configured via environment variable `RUST_LOG` or CLI `--verbose` / `--quiet` flags.

### 8.2 Terminal UI & Display Components
CLI output formatting in `crates/cortex-cli` uses standardized UI libraries:
- **`indicatif`**: Multi-bar progress displays during multi-threaded repository indexing.
- **`comfy-table`**: Formatted ASCII/Unicode tables for search results, architecture metrics, and index status.
- **`owo-colors`**: Zero-allocation terminal color styling.

### 8.3 Unified Configuration & Governance (`.ai-sync.toml`)
Workspace configuration and rule governance are managed via `CortexConfig` and `.ai-sync.toml` manifests:
- Auto-discovered during repository registration (`cortex workspace bootstrap`).
- Defines policy-as-code rules, default ignore paths, tool routing policies, and A2A role capabilities across agent environments.
