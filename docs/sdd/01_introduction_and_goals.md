# 1. Introduction and Goals

CodeCortex is a high-performance local **semantic layer** and code intelligence platform designed for software engineers and autonomous AI agents. It bridges the gap between raw source code repositories and Large Language Models (LLMs) by constructing a unified property graph and vector search index over codebases, delivering precise, token-bounded context, static code analysis, and multi-agent coordination capabilities.

---

## 1.1 Requirements Overview

CodeCortex addresses key challenges in modern AI-assisted software development: context bloat, stale indices, lack of architectural visibility, and high regression risk during automated code editing. The system satisfies six core functional requirements:

| Requirement ID | Requirement Name | Description | Owning Subsystem / Crates |
|---|---|---|---|
| **R1** | Multi-Language AST & Graph Indexing | Perform static code traversal and extract AST nodes (`FUNCTION`, `STRUCT`, `CLASS`, `MODULE`, `FIELD`, `MACRO`) and relationships (`CALLS`, `IMPORTS`, `INHERITS`, `OVERRIDES`, `MEMBER_OF`) across 14 languages using tree-sitter and libclang. | [cortex-indexer](../../crates/cortex-indexer), [cortex-parser](../../crates/cortex-parser), [cortex-clang](../../crates/cortex-clang) |
| **R2** | Dual-Engine Graph & Vector Persistence | Store code structural topology in FalkorDB (Redis RESP graph database over Cypher) and semantic embeddings (1536-dim) in LanceDB. Maintain strict index freshness watermarks per file hash and branch. | [cortex-graph](../../crates/cortex-graph), [cortex-vector](../../crates/cortex-vector), [cortex-core](../../crates/cortex-core) |
| **R3** | Model Context Protocol (MCP) Tool Catalog | Expose a suite of 91 bounded MCP tools over stdio, HTTP/SSE, and WebSocket transports. Enforce strict token envelopes (`Envelope<T>`), payload buffering for responses $\ge 1\text{ KiB}$, and cumulative token savings tracking. | [cortex-mcp](../../crates/cortex-mcp) |
| **R4** | Agent-to-Agent (A2A) Multi-Agent Collaboration | Provide a multi-agent orchestration hub (`A2aHub`) featuring an in-process pub-sub bus (`A2aBus`), persistent task store (`sled`), gRPC/HTTP/SSE endpoints, and iterative consensus review routines. | [cortex-a2a](../../crates/cortex-a2a) |
| **R5** | Architecture Quality & Code Smell Scorecard | Evaluate Martin coupling metrics ($C_a, C_e, I, A, D$), Maintainability Index (Halstead volume + LOC + cyclomatic complexity), cohesion, and 20+ code smells to guide refactoring and PR reviews. | [cortex-analyzer](../../crates/cortex-analyzer) |
| **R6** | Developer CLI & System Administration | Provide a unified binary (`cortex`) for system setup, environment diagnostics (`cortex doctor`), continuous filesystem watching, daemon control, and workspace bootstrapping. | [cortex-cli](../../crates/cortex-cli), [cortex-watcher](../../crates/cortex-watcher) |

---

## 1.2 Quality Goals (Quality Tree)

The top-level quality goals for CodeCortex are structured into a Quality Tree with quantitative evaluation scenarios:

```mermaid
graph TD
    Q[CodeCortex Quality Goals] --> Q1[1. Low-Latency Performance]
    Q --> Q2[2. Memory & Context Bounding]
    Q --> Q3[3. Freshness & Structural Integrity]
    Q --> Q4[4. Multi-Agent Protocol Reliability]
    Q --> Q5[5. Multi-Language Extensibility]

    Q1 --> Q1_1["Capsule Build < 50ms"]
    Q1 --> Q1_2["Impact Analysis < 20ms"]
    Q1 --> Q1_3["TF-IDF Rerank < 30ms"]

    Q2 --> Q2_1[Token Envelope Wrappers]
    Q2 --> Q2_2["Ring Buffer for payloads >= 1 KiB"]
    Q2 --> Q2_3[Zero Token Bloat]

    Q3 --> Q3_1[Explicit Freshness States]
    Q3 --> Q3_2[Watermarked Per-Path Hashes]
    Q3 --> Q3_3[Pre-Edit Safety Guards]

    Q4 --> Q4_1[Consensus Review Loops]
    Q4 --> Q4_2[Persistent Task State via Sled]

    Q5 --> Q5_1[14 Tree-Sitter Grammars]
    Q5 --> Q5_2[Libclang C/C++ Frontend]
```

### Quality Goal Specifications

| Quality Goal | Category | Scenario & Metric | Verification Mechanism |
|---|---|---|---|
| **QG-1: Latency & Throughput** | Performance | Context capsule construction under 50ms (p95); call graph impact analysis under 20ms (p95); L1 cache lookup under 100ns. | Criterion benchmarks in [cortex-benches](../../crates/cortex-benches) checked against [perf_budget.json](../../crates/cortex-benches/perf_budget.json). |
| **QG-2: Context & Token Efficiency** | Efficiency | MCP tool responses must fit within requested token budgets (e.g. 8000 tokens). Payloads $\ge 1\text{ KiB}$ must be buffered to ring memory returning handle IDs. | `Envelope<T>` envelope validation, `SavingsLedger` metrics in [cortex-mcp](../../crates/cortex-mcp). |
| **QG-3: Index Freshness & Integrity** | Reliability | Graph and vector search results must explicitly report freshness state (`fresh`, `warming`, `stale`, `partial`, `unknown`). High-confidence tools reject stale index states. | `ScopedPathFreshness` watermark checks in [cortex-indexer](../../crates/cortex-indexer) and [cortex-core](../../crates/cortex-core). |
| **QG-4: Multi-Agent Protocol Safety** | Robustness | A2A role interactions must not enter deadlocks. Tasks must persist across restarts using embedded `sled` storage. | Integration tests in [cortex-a2a](../../crates/cortex-a2a) testing `A2aHub` task persistence. |
| **QG-5: Compiler-Grade Extensibility** | Portability | Support AST parsing across 14 languages with unified `CodeNode` and `CodeEdge` representations. C/C++ parsing provides compiler-grade overrides and CFG via libclang. | [cortex-parser](../../crates/cortex-parser) and [cortex-clang](../../crates/cortex-clang) test suites. |

---

## 1.3 Stakeholders Matrix

The primary stakeholders of CodeCortex and their specific expectations are detailed below:

| Stakeholder Role | Description | Primary Expectations & Use Cases | Interfaces Used |
|---|---|---|---|
| **Autonomous AI Agents** | AI coding assistants (Cursor, Claude, Zed, Hermes, Codex, Gemini, Grok) operating on local source repositories. | Fast, token-bounded MCP tools; pre-edit patch context (`get_patch_context`); exact symbol resolution without loading raw files into context. | MCP Server (stdio, HTTP/SSE, WS), A2A Protocol |
| **Software Engineers & Developers** | Engineers developing, navigating, and refactoring source code in local projects. | Quick code search (`cortex find`), call graph inspection (`cortex analyze callers`), definition jump, and instant architecture diagnosis. | Developer CLI (`cortex`), Editor Extensions |
| **Staff Engineers & Architects** | Technical leads monitoring codebase health, technical debt, and modular separation. | Quality scorecards (`ArchitectureQualityReport`), Maintainability Index, coupling matrices ($C_a, C_e, I, A, D$), circular dependency alerts. | CLI (`cortex analyze architecture`), MCP tools |
| **Multi-Agent Systems & Orchestrators** | Swarms of specialized agents (Indexer, Analyzer, PatchPlanner, Validator) collaborating on complex refactoring tasks. | Structured task delegation, consensus review loops (`consensus_review`), persistent task state, gRPC/HTTP messaging. | A2A Protocol (gRPC, HTTP/REST, SSE, `A2aBus`) |
| **DevOps & System Administrators** | Operators deploying and managing CodeCortex in developer environments or CI/CD pipelines. | Easy installation (`install.sh`, Nix flake), robust environment diagnostics (`cortex doctor`), containerized graph database (FalkorDB Docker Compose). | CLI (`cortex doctor`, `cortex daemon`), Docker Compose |
