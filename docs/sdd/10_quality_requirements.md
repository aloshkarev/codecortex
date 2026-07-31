# Section 10: Quality Requirements

This document defines the formal quality requirements for the **CodeCortex** code intelligence platform. It synthesizes system performance budgets, accuracy standards, reliability guarantees, security parameters, maintainability targets, and usability expectations into a structured arc42 Quality Tree and ISO/IEC 25010 Quality Scenario Matrix.

Related SDD sections:
- [01 Introduction & Goals](01_introduction_and_goals.md) — Architectural vision and top-level quality goals.
- [02 Architecture Constraints](02_architecture_constraints.md) — Technical and runtime constraints.
- [03 Context & Scope](03_context_and_scope.md) — External system interfaces and operational boundaries.
- [04 Solution Strategy](04_solution_strategy.md) — Fundamental solution approaches and design principles.
- [05 Building Block View](05_building_block_view.md) — Crate decomposition and subsystem organization.
- [06 Runtime View](06_runtime_view.md) — Dynamic execution scenarios and sequence flows.
- [07 Deployment View](07_deployment_view.md) — Binary distribution and infrastructure requirements.
- [08 Crosscutting Concepts](08_crosscutting_concepts.md) — Domain model, freshness semantics, and security.
- [09 Architecture Decisions](09_architecture_decisions.md) — Architectural Decision Records (ADRs).
- [11 Risks & Technical Debt](11_risks_and_technical_debt.md) — Risk assessment and technical debt catalog.
- [12 Glossary](12_glossary.md) — Terminology, acronyms, and index definitions.
- [README / Sitemap](README.md) — SDD sitemap and navigation index.

---

## 1. Quality Tree

The CodeCortex Quality Tree categorizes high-priority quality attributes according to the ISO/IEC 25010 software quality model. Target metrics and evaluation scenarios radiate from top-level quality characteristics down to concrete, verifiable benchmark targets.

```mermaid
graph TD
    Q[CodeCortex Quality Tree] --> P[1. Performance Efficiency]
    Q --> A[2. Accuracy & Correctness]
    Q --> R[3. Reliability & Availability]
    Q --> S[4. Security & Privacy]
    Q --> M[5. Maintainability & Modularity]
    Q --> U[6. Usability & Operability]

    %% Performance Efficiency
    P --> P1["Latency: Capsule Build < 50ms (p95)"]
    P --> P2["Latency: Blast Radius Impact < 20ms (p95)"]
    P --> P3["Latency: TF-IDF Rerank < 30ms (p95)"]
    P --> P4["Latency: L1 Cache Hit < 100ns"]
    P --> P5["Throughput: Indexing >= 5,000 LOC/sec"]
    P --> P6["Memory: Daemon RSS < 250MB"]

    %% Accuracy & Correctness
    A --> A1["AST Parser Syntax Accuracy >= 99.9%"]
    A --> A2["Call Graph Edge Fidelity = 100%"]
    A --> A3["Dual-Index Vector-Graph RRF Alignment"]

    %% Reliability & Availability
    R --> R1["Strict Index Freshness Verification"]
    R --> R2["Persistent Task Store via Sled WAL"]
    R --> R3["FalkorDB Socket Auto-Reconnect"]

    %% Security & Privacy
    S --> S1["Local-First Zero External Exfiltration"]
    S --> S2["MCP Token Envelope Isolation"]
    S --> S3["Secret & Credential Scrubbing"]

    %% Maintainability & Modularity
    M --> M1["Crate Instability (I <= 0.8)"]
    M --> M2["Language Parser Extensibility (< 200 LOC)"]
    M --> M3["Maintainability Index Score >= 75"]

    %% Usability & Operability
    U --> U1["91 Self-Describing MCP Tools"]
    U --> U2["cortex doctor Diagnostics < 100ms"]
    U --> U3["Zero-Config Workspace Bootstrapping"]
```

---

## 2. ISO/IEC 25010 Quality Scenario Matrix

The scenario matrix specifies concrete quality scenarios across all six ISO/IEC 25010 characteristics relevant to CodeCortex. Each scenario details the stimulus, environment, expected response, quantitative metric, and automated verification mechanism.

| Scenario ID | Quality Characteristic | Sub-Characteristic | Stimulus / Source | Environment / Context | Expected System Response & Metric | Verification Mechanism & Test Suite |
|---|---|---|---|---|---|---|
| **QS-PERF-01** | Performance Efficiency | Time Behavior | Agent requests context capsule for a mid-sized module (~50 files). | Warm graph & vector index in local daemon. | Context capsule generated with token-bounded formatting in **$\le 50\text{ ms}$ (p95)**. | Criterion benchmark `scenario_capsule_build_100` in [`crates/cortex-benches/benches/performance_scenarios.rs`](../../crates/cortex-benches/benches/performance_scenarios.rs) (and [`capsule_benchmark.rs`](../../crates/cortex-benches/benches/capsule_benchmark.rs)). |
| **QS-PERF-02** | Performance Efficiency | Time Behavior | Refactoring tool requests call graph blast-radius impact analysis. | FalkorDB graph contains 50,000+ nodes and 200,000+ edges. | Multi-hop Cypher traversal returns affected symbols in **$\le 20\text{ ms}$ (p95)**. | Criterion benchmark `scenario_impact_graph_50` in [`crates/cortex-benches/benches/performance_scenarios.rs`](../../crates/cortex-benches/benches/performance_scenarios.rs) (and [`impact_benchmark.rs`](../../crates/cortex-benches/benches/impact_benchmark.rs)) validated against [`perf_budget.json`](../../crates/cortex-benches/perf_budget.json). |
| **QS-PERF-03** | Performance Efficiency | Time Behavior | Hybrid search query combines dense vector search with sparse TF-IDF reranking. | LanceDB vector table (1536-dim) + local TF-IDF cache. | Hybrid RRF score calculated and ranked in **$\le 30\text{ ms}$ (p95)**. | Benchmark `scenario_tfidf_score_200` in [`crates/cortex-benches/benches/performance_scenarios.rs`](../../crates/cortex-benches/benches/performance_scenarios.rs) (and [`tfidf_benchmark.rs`](../../crates/cortex-benches/benches/tfidf_benchmark.rs)). |
| **QS-PERF-04** | Performance Efficiency | Resource Utilization | Daemon running continuously watching workspace filesystem events. | Worktree containing 100,000 LOC across 500 source files. | Resident Set Size (RSS) memory footprint remains **$< 250\text{ MB}$**. | Operating system diagnostics and heap profiling via Valgrind/heaptrack in [`crates/cortex-watcher`](../../crates/cortex-watcher). |
| **QS-PERF-05** | Performance Efficiency | Throughput | Initial cold workspace indexing execution (`cortex index run`). | 14 supported languages, multi-threaded Tokio runtime (8 cores). | Source code parsed and ingested at **$\ge 5,000\text{ lines of code/sec}$**. | Integration benchmark in [`crates/cortex-indexer`](../../crates/cortex-indexer). |
| **QS-CORR-01** | Accuracy & Correctness | Functional Correctness | Tree-Sitter parsing of complex multi-language source constructs. | Source files spanning Rust, TypeScript, Python, C++, Go, Java. | Syntax node extraction achieves **$\ge 99.9\%$ accuracy** matching AST reference grammars. | Grammar test suite in [`crates/cortex-parser`](../../crates/cortex-parser). |
| **QS-CORR-02** | Accuracy & Correctness | Structural Integrity | Graph indexing extracts caller-callee and class inheritance edges. | C/C++ header files and templated source parsed via `cortex-clang`. | Call graph edge topology fidelity reaches **$100\%$ matching clang AST**. | Unit & integration tests in [`crates/cortex-clang`](../../crates/cortex-clang) and [`crates/cortex-graph`](../../crates/cortex-graph). |
| **QS-CORR-03** | Accuracy & Correctness | Reranking Alignment | Dense vector semantic search combined with sparse lexical search via Reciprocal Rank Fusion (RRF). | Query targeting specific domain interface methods. | Reciprocal Rank Fusion correctly prioritizes exact symbol matches ahead of generic semantic matches. | Hybrid retrieval evaluation suite in [`crates/cortex-vector`](../../crates/cortex-vector). |
| **QS-RELI-01** | Reliability & Availability | Maturity & Integrity | High-confidence code patch request issued while repository index is outdated. | Workspace files modified on disk without re-indexing (`stale` state). | Tool execution strictly **refuses high-confidence operation**, returning explicit `ScopedPathFreshness::Stale` error payload. | Watermark verification tests in [`crates/cortex-indexer`](../../crates/cortex-indexer) and [`crates/cortex-indexer`](../../crates/cortex-indexer/src/scoped_freshness.rs). |
| **QS-RELI-02** | Reliability & Availability | Fault Tolerance | Sudden process shutdown or power loss while multi-agent A2A task is active. | `A2aHub` processing task sequence with persistent Sled storage. | System recovers task queue and state without corruption upon restart via Sled Write-Ahead Logging (WAL). | Crash recovery test suite in [`crates/cortex-a2a`](../../crates/cortex-a2a/tests/error_boundary_stress_test.rs). |
| **QS-RELI-03** | Reliability & Availability | Recoverability | FalkorDB graph daemon restarted or socket connection temporarily severed. | Active graph query execution in `cortex-graph`. | Driver detects socket failure and successfully reconnects with exponential backoff within **$2\text{ seconds}$**. | Reconnection test harness in [`crates/cortex-graph`](../../crates/cortex-graph). |
| **QS-SECU-01** | Security & Privacy | Confidentiality | Local agent invoking MCP tools and analyzing internal code property graphs. | Fully disconnected local environment (air-gapped network). | **$0$ outbound network requests** issued; code metadata remains entirely local. | Network sandbox audit and socket monitoring. |
| **QS-SECU-02** | Security & Privacy | Data Integrity | MCP tool generates response containing code snippets and configuration strings. | Tool output serializing to `Envelope<T>` payload wrapper. | Sensitive environment variables, private API keys, and secret tokens are **scrubbed automatically** prior to serialization. | Secret scrubbing unit tests in [`crates/cortex-mcp`](../../crates/cortex-mcp/src/contracts.rs). |
| **QS-SECU-03** | Security & Privacy | Resource Isolation | Agent requests massive code snippet payload ($> 1\text{ MiB}$) over stdio transport. | MCP server handling concurrent tool invocation requests. | Server buffers response into ring memory (`BufferHandle`), preventing stdio transport saturation and deadlocks. | Payload buffer tests in [`crates/cortex-mcp`](../../crates/cortex-mcp/src/response_buffer.rs). |
| **QS-MAINT-01** | Maintainability | Modularity | Architectural coupling analysis executed across workspace crates (`cortex analyze architecture`). | Complete codebase crate dependency graph. | Instability metric $I = C_e / (C_a + C_e)$ for core shared crates (`cortex-core`, `cortex-parser`) stays **$\le 0.80$**. | Static architecture check in [`crates/cortex-analyzer`](../../crates/cortex-analyzer/src/coupling.rs). |
| **QS-MAINT-02** | Maintainability | Extensibility | Adding support for a new programming language syntax grammar (e.g., Elixir or Zig). | Tree-Sitter grammar integration into `cortex-parser`. | Requires writing **$< 200\text{ lines of code}$** without modifying core graph indexing logic. | Grammar extension interface in [`crates/cortex-parser`](../../crates/cortex-parser/src/lib.rs). |
| **QS-MAINT-03** | Maintainability | Analyzability | Continuous analysis of codebase maintainability metrics across all crates. | Source code maintainability evaluation. | System average Maintainability Index (MI) remains **$\ge 75.0$** (good maintainability range). | Maintainability index calculator in [`crates/cortex-analyzer`](../../crates/cortex-analyzer/src/metrics/maintainability.rs). |
| **QS-USAB-01** | Usability & Operability | Operability | Developer or autonomous agent executes system self-diagnostics (`cortex doctor`). | Operating system environment with Redis, LanceDB, and compiler tools. | Diagnostic report covering 10+ health checks completes in **$\le 100\text{ ms}$**. | Diagnostic command suite in [`crates/cortex-cli`](../../crates/cortex-cli). |
| **QS-USAB-02** | Usability & Operability | Learnability | AI agent connecting to CodeCortex MCP server for the first time. | MCP stdio initialization protocol. | Server exposes 91 self-describing tool schemas with structured JSON parameters and clear descriptions. | MCP protocol metadata tests in [`crates/cortex-mcp`](../../crates/cortex-mcp/src/lib.rs). |
| **QS-USAB-03** | Usability & Operability | Appropriateness | Bootstrapping a new repository without pre-existing configuration (`cortex workspace bootstrap`). | Fresh git repository clone. | Auto-detects tech stack, populates `.ai-sync.toml`, and configures recommended tools without manual intervention. | Bootstrap integration tests in [`crates/cortex-cli`](../../crates/cortex-cli). |

---

## 3. Detailed Quality Scenarios by ISO Characteristic

### 3.1 Performance Efficiency & Latency Budgets

CodeCortex is engineered as an interactive local semantic layer. Response latencies must fit within tight budgets to avoid blocking human developers or causing timeout cascades in autonomous AI agents.

#### Quantitative Performance Budget (`perf_budget.json`)

The official performance budgets are declared and enforced via [`crates/cortex-benches/perf_budget.json`](../../crates/cortex-benches/perf_budget.json):

```json
{
  "version": 1,
  "description": "p95 nanosecond budgets for performance_scenarios CI gate (generous for shared runners)",
  "budgets": {
    "scenario_capsule_build_100": 50_000_000,
    "scenario_impact_graph_50": 20_000_000,
    "scenario_tfidf_score_200": 30_000_000,
    "scenario_cache/l1_put_get_1000": 100_000_000,
    "scenario_cache/hierarchy_put_get_500": 200_000_000
  }
}
```

#### Benchmark Execution Flow

Performance specifications are verified using Criterion benchmarks in [`crates/cortex-benches/benches/performance_scenarios.rs`](../../crates/cortex-benches/benches/performance_scenarios.rs):

```rust
// Latency budget verification snippet
fn bench_scenario_impact_graph(c: &mut Criterion) {
    let direct: Vec<_> = (0..50)
        .map(|i| make_relation(&format!("func:{i}"), &format!("caller_{i}")))
        .collect();

    c.bench_function("scenario_impact_graph_50", |b| {
        b.iter(|| {
            let builder = ImpactGraphBuilder::new();
            let result = builder.build(
                black_box("target"),
                black_box(None),
                black_box(None),
                black_box(direct.clone()),
                black_box(vec![]),
                black_box(vec![]),
                black_box(vec![]),
            );
            black_box(result)
        });
    });
}
```

---

### 3.2 Accuracy & Correctness

Accuracy guarantees focus on AST parsing precision, relational graph topology, and hybrid vector-lexical alignment.

1. **AST Parsing Fidelity**:
   - Parsers in [`crates/cortex-parser`](../../crates/cortex-parser) and [`crates/cortex-clang`](../../crates/cortex-clang) must extract syntax entities (`FUNCTION`, `STRUCT`, `CLASS`, `MODULE`, `FIELD`, `MACRO`) without dropping valid syntax constructs.
   - Ambiguous constructs (e.g., C++ template instantiations or Rust macro expansions) are resolved down to underlying symbols or recorded as macro nodes.

2. **Graph Relational Edge Fidelity**:
   - Edges (`CALLS`, `IMPORTS`, `INHERITS`, `OVERRIDES`, `MEMBER_OF`) must reflect exact call graphs.
   - High-confidence impact analysis tools rely on absolute structural correctness to prevent false-negative refactoring suggestions.

3. **Hybrid Search Reranking Alignment**:
   - Dense vector semantic search (LanceDB, 1536-dim) captures conceptual intent, while sparse BM25 / TF-IDF captures exact identifier matches.
   - Reciprocal Rank Fusion (RRF) combines rankings using $RRF\_Score(d) = \sum_{m \in M} \frac{1}{k + r_m(d)}$ with $k = 60$, ensuring exact symbol references rank higher than fuzzy matches.

---

### 3.3 Reliability & Availability

Reliability mechanisms focus on index freshness enforcement, persistent state recovery, and database connection resilience.

```mermaid
sequenceDiagram
    autonumber
    participant Agent as Autonomous Agent / User
    participant Indexer as cortex-indexer
    participant Sled as Sled KV Store
    participant Graph as FalkorDB Graph

    Agent->>Indexer: Request High-Confidence Patch Context
    Indexer->>Sled: Read ScopedPathFreshness Watermarks
    alt Watermark Matches Disk File Hashes
        Sled-->>Indexer: Fresh (Graph & Vector synced)
        Indexer->>Graph: Execute Cypher Impact Query
        Graph-->>Indexer: Graph Topology Result
        Indexer-->>Agent: Envelope<PatchContext> (Freshness: fresh)
    else Watermark Mismatch or Outdated
        Sled-->>Indexer: Stale / Partial State Detected
        Indexer-->>Agent: Error (FreshnessState::Stale) — Refuse Operation
    end
```

- **Strict Freshness Refusal**: High-risk modification tools refuse execution when `index_status` returns `stale` or `partial`, preventing code edits based on outdated call graphs.
- **Sled Write-Ahead Logging (WAL)**: Inter-agent state in [`crates/cortex-a2a`](../../crates/cortex-a2a) and index watermarks in [`crates/cortex-indexer`](../../crates/cortex-indexer) use Sled's lock-free B-tree engine with automatic WAL flushing to prevent state loss on crash.
- **Connection Backoff**: Redis RESP drivers in [`crates/cortex-graph`](../../crates/cortex-graph) automatically reconnect upon socket drop with exponential jitter backoff ($10\text{ms} \to 2000\text{ms}$).

---

### 3.4 Security & Privacy

CodeCortex operates under strict **local-first privacy and security principles**:

1. **Air-Gapped Local Operation**:
   - Code indexing, graph persistence, vector search, static analysis, and MCP tool execution occur entirely on the user's local machine.
   - Zero telemetric or source code data is transmitted to remote servers.

2. **Secret Scrubbing**:
   - Before serializing response payloads in [`crates/cortex-mcp/src/contracts.rs`](../../crates/cortex-mcp/src/contracts.rs), strings are scanned against standard credential patterns (API keys, AWS tokens, private keys, authorization headers) and replaced with `[REDACTED_SECRET]`.

3. **Transport Envelope Isolation**:
   - Tool outputs are bounded by explicit token limits (`Envelope<T>`). Payloads $\ge 1\text{ KiB}$ are buffered into ring memory, returning a lightweight `BufferHandle` (`codecortex://buffer/<id>`) to prevent memory exhaustion over stdio pipes.

---

### 3.5 Maintainability & Modularity

Maintainability guidelines keep the codebase modular, extensible, and clean as new language parsers or analysis rules are introduced.

- **Martin Coupling Metrics**:
  - Afferent Coupling ($C_a$): Number of external crates depending on a given crate.
  - Efferent Coupling ($C_e$): Number of external crates a given crate depends on.
  - Instability ($I = \frac{C_e}{C_a + C_e}$): Shared foundation crates (`cortex-core`, `cortex-parser`) must maintain $I \le 0.80$, resisting cascading breakage.
- **Maintainability Index (MI)**:
  - Calculated in [`crates/cortex-analyzer/src/metrics/maintainability.rs`](../../crates/cortex-analyzer/src/metrics/maintainability.rs) using the standard formula:
    $$MI = 171 - 5.2 \ln(V) - 0.23 \cdot G - 16.2 \ln(LOC)$$
    where $V$ is Halstead Volume, $G$ is Cyclomatic Complexity, and $LOC$ is Lines of Code. Workspace targets require $MI \ge 75.0$.
- **Language Extensibility**:
  - Adding a new grammar in [`crates/cortex-parser`](../../crates/cortex-parser) requires only registering the Tree-Sitter grammar bindings and mapping AST node types to `EntityKind` values, strictly requiring under 200 LOC.

---

### 3.6 Usability & Agent Ergonomics

Usability caters to both human software engineers and autonomous AI agents.

- **Self-Diagnostics (`cortex doctor`)**:
  - Diagnostic preflight check inspecting FalkorDB Redis connectivity, LanceDB storage health, libclang dynamic library availability, watermarks, and environment configuration.
- **MCP Tool Discoverability**:
  - All 91 tools in [`crates/cortex-mcp`](../../crates/cortex-mcp) provide full JSON schema specifications, docstrings, usage examples, and token overhead estimations.
- **Zero-Config Workspace Setup**:
  - `cortex workspace bootstrap` automatically scans the repository layout, infers primary programming languages, builds `.ai-sync.toml`, and initializes local graph database tables.

---

## 4. Verification Method & Test Harness Summary

Verification of all quality requirements is fully automated through dedicated test suites and benchmark runners across the workspace:

| Quality Domain | Primary Verification Tool / Command | Source File / Test Harness Location | Target Threshold / Pass Criteria |
|---|---|---|---|
| Latency & Throughput | `cargo bench -p cortex-benches` | [`crates/cortex-benches/benches/performance_scenarios.rs`](../../crates/cortex-benches/benches/performance_scenarios.rs) | All metrics within `perf_budget.json` limits. |
| AST & Graph Accuracy | `cargo test -p cortex-parser -p cortex-clang` | [`crates/cortex-parser/tests/`](../../crates/cortex-parser), [`crates/cortex-clang/tests/`](../../crates/cortex-clang) | 100% test pass rate across all 14 language fixtures. |
| Freshness Integrity | `cargo test -p cortex-indexer --test freshness` | [`crates/cortex-indexer/tests/`](../../crates/cortex-indexer) | Correct refusal on stale file hash watermarks. |
| Sled Crash Recovery | `cargo test -p cortex-a2a --test error_boundary` | [`crates/cortex-a2a/tests/error_boundary_stress_test.rs`](../../crates/cortex-a2a/tests/error_boundary_stress_test.rs) | Zero corrupted records after simulated process kill. |
| Architecture Metrics | `cargo run -p cortex-cli -- analyze architecture` | [`crates/cortex-analyzer/src/coupling.rs`](../../crates/cortex-analyzer/src/coupling.rs) | Crate instability $I \le 0.80$, average $MI \ge 75.0$. |
| Diagnostics Speed | `cargo run -p cortex-cli -- doctor` | [`crates/cortex-cli/src/main.rs`](../../crates/cortex-cli/src/main.rs) | Execution time $\le 100\text{ ms}$. |

