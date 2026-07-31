# 2. Architecture Constraints

CodeCortex operates under a strict set of technical, organizational, protocol, and convention constraints. These constraints ensure memory safety, high throughput, zero token bloat, and seamless integration with developer toolchains.

---

## 2.1 Technical Constraints

| Constraint ID | Domain | Constraint Details | Technical Rationale & Implementation |
|---|---|---|---|
| **TC-1** | Programming Language | Rust 2024 Edition (`workspace.package.edition = "2024"`). | Enforces strict ownership, lifetime safety, and modern language features. Zero `unsafe` allowed except where process-wide synchronization requires static mutexes (`CLANG_MUTEX` in [cortex-clang](../../crates/cortex-clang)). |
| **TC-2** | Async Runtime | Tokio Async Runtime (`tokio` v1.0 with `rt-multi-thread`, `sync`, `net`). | Standardized asynchronous execution engine. In-process channel communication relies on `tokio::sync::broadcast` (capacity 1024) and `tokio::sync::mpsc`. |
| **TC-3** | Graph Database Engine | FalkorDB Graph Store (Default URI `falkor://127.0.0.1:6379`, docker-compose host mapping `6380:6379`). | High-performance Redis RESP-compliant graph database using Cypher queries. Default client configuration URI is `falkor://127.0.0.1:6379` (`crates/cortex-core/src/config.rs`); docker-compose maps host port `6380:6379` to prevent local Redis conflicts. Graph writes execute via UNWIND batching up to 4096 items and connection pooling (`falkordb_write_pool_size`). |
| **TC-4** | Vector Database Engine | Embedded LanceDB (`lancedb` 0.26, `arrow-array` 57.3). | Embedded columnar vector store storing 1536-dimensional float vectors with cosine distance and hybrid Reciprocal Rank Fusion (RRF) reranking. |
| **TC-5** | Key-Value & Task Persistence | Sled Embedded KV Store (`sled` 0.34). | High-performance thread-safe embedded database used for incremental file hash tracking (`hashes.db`) and A2A task state persistence (`~/.cortex/a2a/tasks`). |
| **TC-6** | AST Parsing Infrastructure | Tree-sitter (0.26.9) + optional `libclang` (v2 feature `clang-cpp`). | Dual-engine approach: Tree-sitter handles 14 polyglot languages in parallel via Rayon; [cortex-clang](../../crates/cortex-clang) handles compiler-grade C/C++ AST/CFG parsing when system `libclang` is available. |

---

## 2.2 Organizational & Convention Constraints

| Constraint ID | Domain | Constraint Details | Compliance Mechanism |
|---|---|---|---|
| **OC-1** | License | Apache License 2.0 (`Apache-2.0`). | All crates and distributed binaries are governed by Apache-2.0. |
| **OC-2** | Workspace Organization | Multi-Crate Cargo Workspace (9 workspace members, 4 path dependencies). | Root `Cargo.toml` `members` array explicitly lists 9 workspace member crates ([cortex-core](../../crates/cortex-core), [cortex-indexer](../../crates/cortex-indexer), [cortex-analyzer](../../crates/cortex-analyzer), [cortex-mcp](../../crates/cortex-mcp), [cortex-cli](../../crates/cortex-cli), [cortex-benches](../../crates/cortex-benches), [cortex-pipeline](../../crates/cortex-pipeline), [cortex-a2a](../../crates/cortex-a2a), [cortex-clang](../../crates/cortex-clang)), while 4 shared crates ([cortex-parser](../../crates/cortex-parser), [cortex-graph](../../crates/cortex-graph), [cortex-vector](../../crates/cortex-vector), [cortex-watcher](../../crates/cortex-watcher)) are path dependencies maintained under `crates/`. Circular dependencies strictly prohibited. Code metadata belongs strictly in `.agents/`. |
| **OC-3** | Governance & AI Agent Rules | Adherence to `AGENTS.md` and repository context discipline rules. | Pre-edit safety hooks require agents to call `get_patch_context` before non-trivial source modifications. |
| **OC-4** | CI Performance Gates | Criterion benchmark suite ([cortex-benches](../../crates/cortex-benches)) gated in CI. | [perf_budget.json](../../crates/cortex-benches/perf_budget.json) defines p95 nanosecond SLA thresholds. Enforced via `make perf-regression` and [check_perf_regression.py](../../scripts/measurement/check_perf_regression.py) (`--strict`). |

---

## 2.3 Protocol & Interface Specifications

CodeCortex mandates adherence to three external protocol specifications:

### 1. Model Context Protocol (MCP) Specification
- **Protocol Version**: Model Context Protocol v1.0 (via `rmcp` 1.1.0).
- **Supported Transports**: `stdio` (JSON-RPC over stdin/stdout), `http-sse` (Axum HTTP + Server-Sent Events on `/mcp`), `websocket` (Axum WS), `multi` (HTTP/SSE + WS on single port).
- **Envelope Standard**: All tool responses are wrapped in standard `Envelope<T>` containing `freshness`, `token_budget`, `token_savings`, and `response_scope`. Payload buffering triggers automatically for responses $\ge 1\text{ KiB}$, returning a `response_id` handle.

### 2. Agent-to-Agent (A2A) Specification
- **Protocol Version**: A2A Specification v1.0.
- **Transports & Serialization**: Protobuf over gRPC (`cortex.a2a.v1.A2aService`), REST HTTP endpoints (`/a2a/v1/tasks`), and SSE streaming (`/a2a/v1/tasks/{id}/subscribe`).
- **Wire Payload Format**: JSON/Protobuf envelopes carrying `A2aEnvelope` with `message_id`, `conversation_id`, `task_id`, `sender` role, `receiver` role, and tagged payload (`TaskDelegation`, `StrategyProposal`, `CodeInsight`, `GraphMutationSignal`, `Accept`, `Reject`, `FinalResult`).

### 3. Editor Auto-Configuration Specifications
CodeCortex automatically generates target editor configurations for 6 major AI development environments (via [cortex-mcp](../../crates/cortex-mcp)):

```mermaid
graph LR
    CC[cortex mcp config] --> Cursor[Cursor: .cursor/mcp.json]
    CC --> Zed["Zed: .rules / .zed/settings.json"]
    CC --> Hermes["Hermes: ~/.hermes/config.yaml"]
    CC --> Codex[Codex: .config/codex/mcp.json]
    CC --> Gemini[Gemini: GEMINI.md]
    CC --> Grok[Grok: .grok/]
```
