# 3. Context and Scope

CodeCortex sits between local software repositories, external storage engines, developer tools, and autonomous AI agents. This section defines the business context, technical context, domain boundaries, and external interface contracts of the system.

---

## 3.1 Business Context

Modern software development relies increasingly on AI agents for code completion, code generation, refactoring, and code review. However, traditional AI integration approaches suffer from critical operational limitations:
- **Context Window Bloat**: Sending entire raw files to LLMs wastes tokens and causes high latency.
- **Stale Context & Regressions**: Editing code without understanding upstream callers or API signatures leads to broken builds.
- **Lack of Multi-Agent Coordination**: Autonomous agents lack a standardized local protocol to negotiate tasks, evaluate patch risks, and establish consensus.

CodeCortex acts as a **local semantic layer** providing deep AST structure, rapid vector search, bounded token responses, and agent-to-agent collaboration.

### Domain Boundary Matrix

| Entity | Role / Interaction | Input Data to CodeCortex | Output Data from CodeCortex |
|---|---|---|---|
| **Local Git Repository** | Source code under analysis. | Source code files, git history, commit diffs, `.gitignore`, `.cortexignore`. | None (Read-only source access). |
| **Developer / CLI User** | Human operator issuing commands. | CLI commands (`cortex index`, `cortex analyze`, `cortex doctor`). | Terminal reports, ASCII tables, JSON/YAML formatted metrics. |
| **AI Host Assistant** (Cursor, Claude, etc.) | Primary LLM agent driving code changes. | MCP tool requests (JSON-RPC), parameters, token budget requests. | Structured `Envelope<T>` responses, bounded context capsules, patch context. |
| **Peer / Subagent** | Specialized AI sub-agent. | A2A messages, task delegations, consensus review votes. | Task status updates, final review artifacts, context capsules. |
| **FalkorDB Engine** | External graph database. | Redis RESP commands (`GRAPH.QUERY` Cypher strings). | Graph query result sets, node/edge property tables. |
| **LanceDB Vector Store** | Embedded vector database. | Arrow RecordBatches, 1536-dim vector arrays. | Nearest-neighbor vector search results, cosine similarity scores. |

---

## 3.2 Technical Context (C4 Context Diagram)

The following C4 Context Mermaid diagram illustrates the system boundary of CodeCortex and its external connections:

```mermaid
C4Context
    title C4 Context Diagram — CodeCortex Semantic Layer

    Person(developer, "Software Engineer", "Uses CLI and IDE extensions for search, analysis, and refactoring")
    System_Ext(ai_host, "AI Host Assistant", "Cursor / Claude / Zed / Codex using MCP tools")
    System_Ext(peer_agent, "Peer Subagent", "External agent connecting via A2A gRPC / HTTP")

    System(codecortex, "CodeCortex Platform", "Local semantic layer: indexing engine, analyzer, MCP server, A2A hub")

    SystemDb_Ext(falkordb, "FalkorDB Graph Store", "Redis RESP over TCP :6379 (Host :6380 in docker-compose)")
    SystemDb_Ext(lancedb, "LanceDB Vector Store", "Embedded Arrow columnar vector store (1536-dim)")
    System_Ext(libclang, "System Libclang", "C/C++ compiler-grade AST & CFG parser")
    System_Ext(embedder_api, "Embedding Provider", "OpenAI / Ollama vector embedding API")

    Rel(developer, codecortex, "Executes commands & diagnostics", "CLI / stdio")
    Rel(ai_host, codecortex, "Queries context & patch safety", "MCP JSON-RPC (stdio / HTTP / WS)")
    Rel(peer_agent, codecortex, "Delegates tasks & reviews code", "A2A Protocol (gRPC / HTTP / SSE)")

    Rel(codecortex, falkordb, "UNWIND node/edge graph persistence", "Redis RESP (Default :6379 / Docker Host :6380)")
    Rel(codecortex, lancedb, "Reads & writes code embeddings", "Embedded Rust API")
    Rel(codecortex, libclang, "Parses C/C++ AST & control flow", "C FFI")
    Rel(codecortex, embedder_api, "Generates 1536-dim vector embeddings", "HTTPS REST")
```

---

## 3.3 External Interface Specification Matrix

CodeCortex defines five primary external interface boundaries:

| Interface Name | Protocol / Transport | Data Format | Endpoint / Address | Description |
|---|---|---|---|---|
| **MCP Tool Interface** | JSON-RPC 2.0 over Stdio, HTTP/SSE, WebSocket | JSON (wrapped in `Envelope<T>`) | `stdio`, `http://127.0.0.1:3000/mcp`, `ws://127.0.0.1:3000/ws` | Exposes 96 tools (`get_patch_context`, `get_impact_graph`, `find_code`, `analyze_architecture`, `find_span_emitters`, `check_architecture_drift`, `build_fix_task`, etc.) via [cortex-mcp](../../crates/cortex-mcp). |
| **Developer CLI** | Operating System Process (Terminal) | Plain text, ANSI tables, JSON, YAML | `cortex [SUBCOMMAND]` (`~/.local/bin/cortex`) | Entry point via [cortex-cli](../../crates/cortex-cli) for indexing (`cortex index`), diagnostics (`cortex doctor`), daemon control. |
| **FalkorDB Cypher Engine** | Redis RESP Protocol over TCP | RESP arrays / Cypher string query responses | `falkor://127.0.0.1:6379` (docker-compose host mapping `6380:6379`) | Stores AST nodes (`CodeNode`) and relationship edges (`CodeEdge`) via [cortex-graph](../../crates/cortex-graph). |
| **LanceDB Embedded Vector API** | Embedded Rust API (In-Process) | Apache Arrow RecordBatches | File path: `~/.cortex/vector/` | Stores code snippet embeddings (1536-dim float arrays) via [cortex-vector](../../crates/cortex-vector) for semantic hybrid search. |
| **Agent-to-Agent (A2A) Interface** | gRPC, HTTP REST, SSE | Protobuf (`cortex.a2a.v1`), JSON | HTTP/SSE `:3000` (`/a2a/v1/tasks`), gRPC `:50051` | Inter-agent messaging via [cortex-a2a](../../crates/cortex-a2a), task delegation, consensus review loops, and blackboard updates. |
