# CodeCortex SDD Architecture Index & Sitemap

Welcome to the **CodeCortex** Spec-Driven Development (SDD) sitemap and navigation index. This specification provides a comprehensive arc42 architectural breakdown of the CodeCortex platform across 12 structured documents.

For the main project README and executive summary, see **[README.md](README.md)**.

---

## Complete arc42 SDD Navigation Sitemap

| Section Number | Section Document | Title & Focus | Key Topics & Subsystems |
|---|---|---|---|
| **01** | [01_introduction_and_goals.md](01_introduction_and_goals.md) | Introduction and Goals | Requirements overview (R1-R6), quality goals (QG-1 to QG-5), stakeholder matrix. |
| **02** | [02_architecture_constraints.md](02_architecture_constraints.md) | Architecture Constraints | Technical, organizational, and convention constraints governing Rust workspace crates. |
| **03** | [03_context_and_scope.md](03_context_and_scope.md) | Context and Scope | Business context, technical interfaces (MCP stdio/SSE/WS, CLI, FalkorDB RESP, LanceDB Arrow). |
| **04** | [04_solution_strategy.md](04_solution_strategy.md) | Solution Strategy | Core architectural patterns, dual-engine persistence, freshness watermarking, token bounding. |
| **05** | [05_building_block_view.md](05_building_block_view.md) | Building Block View | Level 1-3 crate decomposition covering all 13 workspace crates and core modules. |
| **06** | [06_runtime_view.md](06_runtime_view.md) | Runtime View | Dynamic interaction sequence flows (Workspace Indexing, Hybrid Search, MCP Routing, A2A). |
| **07** | [07_deployment_view.md](07_deployment_view.md) | Deployment View | Distribution binaries, Docker container sidecars, Nix flake, system memory limits. |
| **08** | [08_crosscutting_concepts.md](08_crosscutting_concepts.md) | Crosscutting Concepts | Domain model (`CodeNode`/`CodeEdge`), error handling (`CortexError`), freshness, security. |
| **09** | [09_architecture_decisions.md](09_architecture_decisions.md) | Architectural Decisions | Architectural Decision Records (ADR-001 through ADR-009). |
| **10** | [10_quality_requirements.md](10_quality_requirements.md) | Quality Requirements | Quality Tree (Mermaid) and ISO/IEC 25010 Quality Scenario Matrix across latency & reliability. |
| **11** | [11_risks_and_technical_debt.md](11_risks_and_technical_debt.md) | Risks & Technical Debt | Risk Matrix, itemized Technical Debt Catalog (TD-01 to TD-08), and Remediation Roadmap. |
| **12** | [12_glossary.md](12_glossary.md) | Glossary | Comprehensive domain terms, acronyms, index states, and metric definitions. |

---

## System Overview & Crate Architecture

The CodeCortex workspace consists of 13 primary crates organized into four architectural tiers:

```mermaid
graph TD
    subgraph Tier 1: User & Agent Interfaces
        CLI[crates/cortex-cli]
        MCP[crates/cortex-mcp]
        A2A[crates/cortex-a2a]
    end

    subgraph Tier 2: Core Domain & Analysis
        Core[crates/cortex-core]
        Analyzer[crates/cortex-analyzer]
        Watcher[crates/cortex-watcher]
        Benches[crates/cortex-benches]
    end

    subgraph Tier 3: Indexing & Pipeline Orchestration
        Indexer[crates/cortex-indexer]
        Pipeline[crates/cortex-pipeline]
    end

    subgraph Tier 4: Parser Frontends & Storage Backends
        Parser[crates/cortex-parser]
        Clang[crates/cortex-clang]
        Graph[crates/cortex-graph]
        Vector[crates/cortex-vector]
    end

    CLI --> Core
    MCP --> Core
    A2A --> Core
    Analyzer --> Core
    Watcher --> Indexer
    Indexer --> Core
    Indexer --> Parser
    Indexer --> Clang
    Indexer --> Graph
    Indexer --> Vector
    Pipeline --> Indexer
```

---

## Quick Reference Links

- **Main Architecture Overview**: [README.md](README.md)
- **Quality Tree & Performance Budgets**: [10_quality_requirements.md](10_quality_requirements.md)
- **Technical Debt & Remediation**: [11_risks_and_technical_debt.md](11_risks_and_technical_debt.md)
- **Domain Dictionary & Acronyms**: [12_glossary.md](12_glossary.md)
- **Crate Building Blocks**: [05_building_block_view.md](05_building_block_view.md)
- **Architectural Decision Records**: [09_architecture_decisions.md](09_architecture_decisions.md)

