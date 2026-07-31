# CodeCortex Spec-Driven Development (SDD) Specification

Welcome to the official **Spec-Driven Development (SDD)** architecture specification for **CodeCortex**, an open-source, local-first **semantic layer** and code intelligence platform designed for software engineers and autonomous AI agents.

This documentation suite follows the international **arc42** architectural documentation standard, providing a modular, rigorous, and fully cross-referenced blueprint of the system's architecture, crate decomposition, dynamic runtime flows, crosscutting policies, and quality requirements.

---

## 1. Executive Architecture Overview

CodeCortex bridges the gap between complex software codebases and Large Language Models (LLMs) by constructing a unified, real-time code knowledge graph and high-dimensional vector search index. It delivers token-bounded context capsules, structural call graph analysis, and multi-agent coordination without relying on remote cloud services or compromising code privacy.

```mermaid
graph TB
    subgraph Client Runtimes & Interfaces
        Agent[Autonomous AI Agents]
        Dev[Software Engineers / CLI]
    end

    subgraph Interface & Transport Layer
        MCP["cortex-mcp (91 Tools, Envelope Enforcers, Stdio/SSE/WS)"]
        CLI["cortex-cli (cortex binary, Doctor, Admin, Bootstrap)"]
        A2A["cortex-a2a (A2aHub, A2aBus, Sled Task Store, gRPC/HTTP)"]
    end

    subgraph Core Analysis & Indexing Engine
        Core["cortex-core (Domain Model, ScopedPathFreshness, Error Types)"]
        Indexer["cortex-indexer (Graph & Vector Ingestion, Watermarking)"]
        Analyzer["cortex-analyzer (Coupling Metrics, Maintainability, Code Smells, Rule-Sync)"]
        Watcher["cortex-watcher (FsWatcher, Debounce, Event Bus)"]
    end

    subgraph Parser Frontend Layer
        TS["cortex-parser (Tree-Sitter: 14 Grammars)"]
        Clang["cortex-clang (libclang C/C++ Parser Frontend)"]
    end

    subgraph Dual-Engine Persistence Storage
        FalkorDB[("FalkorDB Property Graph (Redis RESP / Cypher)")]
        LanceDB[("LanceDB Vector DB (1536-dim HNSW Embeddings)")]
        SledKV[("Sled Embedded KV Store (Watermarks & Task WAL)")]
    end

    Agent -->|MCP Protocol / JSON-RPC| MCP
    Dev -->|Terminal Commands| CLI
    Agent <-->|A2A Pub-Sub Bus| A2A

    MCP --> Core
    CLI --> Core
    A2A --> SledKV

    Core --> Indexer
    Core --> Analyzer
    Watcher --> Indexer

    Indexer --> TS
    Indexer --> Clang

    Indexer -->|GRAPH.QUERY| FalkorDB
    Indexer -->|Arrow Vector Tables| LanceDB
    Indexer -->|File Hash Watermarks| SledKV
```

### Core Architecture Pillars

1. **Multi-Language AST Extraction**: Static source code traversal using 14 Tree-Sitter grammars ([`crates/cortex-parser`](../../crates/cortex-parser)) and libclang ([`crates/cortex-clang`](../../crates/cortex-clang)) to extract code constructs (`EntityKind`) and relational edges (`EdgeKind`).
2. **Dual-Engine Graph & Vector Persistence**: Structural topology stored in **FalkorDB** (Redis RESP graph database over Cypher) and semantic embeddings stored in **LanceDB** (1536-dim HNSW vector index).
3. **Index Freshness Watermarking**: Two-phase freshness verification (`ScopedPathFreshness`) tracking per-path file hash watermarks in **Sled** key-value storage across `fresh`, `warming`, `stale`, `partial`, and `unknown` states.
4. **Bounded Model Context Protocol (MCP)**: Exposes 91 bounded tools ([`crates/cortex-mcp`](../../crates/cortex-mcp)) wrapping responses in strict token envelopes (`Envelope<T>`) and ring memory buffers for payloads $\ge 1\text{ KiB}$.
5. **Multi-Agent Collaboration (A2A Protocol)**: An inter-agent communication hub ([`crates/cortex-a2a`](../../crates/cortex-a2a)) featuring pub-sub task distribution (`A2aBus`), persistent task queues in Sled, and iterative consensus review routines.
6. **Policy-as-Code Governance (Rule-Sync)**: Automated coupling metrics (Martin metrics $C_a, C_e, I, A, D$), Maintainability Index (MI), code smell detection, and agent prompt rule synchronization ([`crates/cortex-analyzer`](../../crates/cortex-analyzer)).

---

## 2. Complete SDD Sitemap & Navigation Index

The CodeCortex SDD specification is organized into 12 arc42 sections. Use the sitemap below to navigate directly to specific architectural topics:

| Section | SDD Document | Scope & Focus | Key Subsystems & Topics Covered |
|---|---|---|---|
| **01** | [01_introduction_and_goals.md](01_introduction_and_goals.md) | Introduction & High-Level Goals | Requirements overview (R1-R6), quality goals (QG-1 to QG-5), target stakeholders. |
| **02** | [02_architecture_constraints.md](02_architecture_constraints.md) | Architectural Constraints | Technical constraints (Rust 2021, Local-First, Async Tokio), organizational guidelines, conventions. |
| **03** | [03_context_and_scope.md](03_context_and_scope.md) | Business & Technical Context | System boundaries, external interfaces (MCP stdio/SSE, CLI, FalkorDB RESP, LanceDB Arrow). |
| **04** | [04_solution_strategy.md](04_solution_strategy.md) | Core Solution Strategy | Dual-engine persistence design, AST parsing strategy, freshness watermarking, token envelope wrappers. |
| **05** | [05_building_block_view.md](05_building_block_view.md) | Structural Building Blocks | Levels 1-3 decomposition diagrams covering all 13 workspace crates and module boundaries. |
| **06** | [06_runtime_view.md](06_runtime_view.md) | Dynamic Runtime Flows | Sequence flows for Workspace Indexing, Hybrid RRF Search, MCP Tool Routing, and A2A Consensus Review. |
| **07** | [07_deployment_view.md](07_deployment_view.md) | Infrastructure & Deployment | Binary distribution, Docker sidecars, Nix flake environment, resource limits, CI deployment pipelines. |
| **08** | [08_crosscutting_concepts.md](08_crosscutting_concepts.md) | System Crosscutting Concepts | Domain model (`CodeNode`/`CodeEdge`), error handling (`CortexError`), async runtime, security, freshness. |
| **09** | [09_architecture_decisions.md](09_architecture_decisions.md) | Architectural Decision Records | ADR-001 through ADR-009 (FalkorDB, LanceDB, Sled, rmcp, Axum, Tokio, Tree-Sitter/libclang, Rule-Sync, A2A). |
| **10** | [10_quality_requirements.md](10_quality_requirements.md) | Quality Requirements | Quality Tree (Mermaid) and ISO/IEC 25010 Quality Scenario Matrix across latency, reliability, security, and maintainability. |
| **11** | [11_risks_and_technical_debt.md](11_risks_and_technical_debt.md) | Risks & Technical Debt | Risk Inventory & Assessment Matrix, itemized Technical Debt Catalog (TD-01 to TD-08), and Remediation Roadmap. |
| **12** | [12_glossary.md](12_glossary.md) | Domain Terms & Glossary | Alphabetical dictionary defining domain constructs, index states, acronyms, and mathematical metric formulas. |

---

## 3. Quick Start Guide for SDD Consumers

Depending on your role, follow these recommended reading paths to maximize your understanding of the CodeCortex architecture:

### 🤖 Reading Path for Autonomous AI Agents

1. Start with **[Section 03: Context & Scope](03_context_and_scope.md)** to understand system boundaries and input/output contracts.
2. Read **[Section 08: Crosscutting Concepts](08_crosscutting_concepts.md)** to master freshness semantics (`ScopedPathFreshness`), `Envelope<T>` token limits, and `get_patch_context` guardrails.
3. Review **[Section 06: Runtime View](06_runtime_view.md)** for sequence interactions when invoking MCP tools and A2A collaboration protocols.
4. Refer to **[Section 12: Glossary](12_glossary.md)** for quick lookups of domain terms, entity kinds, and protocol definitions.

### 🛠️ Reading Path for Software Engineers & Systems Architects

1. Start with **[Section 01: Introduction & Goals](01_introduction_and_goals.md)** and **[Section 04: Solution Strategy](04_solution_strategy.md)** for high-level design principles.
2. Study **[Section 05: Building Block View](05_building_block_view.md)** to inspect crate dependencies and source module boundaries across all 13 crates.
3. Examine **[Section 09: Architectural Decisions](09_architecture_decisions.md)** to understand the rationale behind ADR technology choices (FalkorDB, LanceDB, Sled, Tokio).
4. Inspect **[Section 11: Risks & Technical Debt](11_risks_and_technical_debt.md)** to identify refactoring priorities and architectural risks.

### 🧪 Reading Path for QA & Performance Engineers

1. Start with **[Section 10: Quality Requirements](10_quality_requirements.md)** for performance budgets (`perf_budget.json`) and ISO/IEC 25010 scenario criteria.
2. Review **[Section 07: Deployment View](07_deployment_view.md)** for Docker sidecar setup, memory constraints, and Nix flake configuration.
3. Inspect benchmark suites in [`crates/cortex-benches/benches/performance_scenarios.rs`](../../crates/cortex-benches/benches/performance_scenarios.rs).

---

## 4. Key System Administration & Diagnostic Commands

Developers and agent runtimes can interact with the CodeCortex system using the `cortex` CLI binary:

```bash
# Run system environment self-diagnostics
cortex doctor

# Bootstrap workspace configuration and initialize index
cortex workspace bootstrap

# Execute repository static indexing run
cortex index run

# Inspect current index freshness across graph and vector modalities
cortex index status

# Perform architectural coupling and maintainability analysis
cortex analyze architecture

# Launch Model Context Protocol (MCP) server over stdio
cortex mcp serve --transport stdio
```

---

## 5. Document Maintenance & Integrity Policy

All documentation files under `docs/sdd/` are managed artifacts governed by strict policy checks:
- Visual diagrams must maintain valid Mermaid syntax.
- All file paths referencing codebase files (`crates/...`) must correspond to actual source files in the repository.
- Cross-references between arc42 sections must maintain valid relative markdown links.
- Architecture rules declared in `AGENTS.md` and `.ai-sync.toml` must remain synchronized with SDD descriptions.

