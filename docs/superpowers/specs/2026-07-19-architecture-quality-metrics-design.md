# Architecture Quality Metrics — Design

**Date:** 2026-07-19  
**Crate:** `cortex-analyzer` (+ CLI/MCP surfaces)  
**Status:** Approved for implementation (plan: Crate Audit + Architecture Metrics)

## Goal

Ship a graph-backed, freshness-gated architecture and quantitative quality scorecard that agents can call via CLI and MCP — not an unexposed library.

## Non-goals

- Full SQALE remediation-cost model
- Newman modularity / betweenness centrality
- Full CK suite as separate tools (RFC, DIT)
- Perfect abstractness for every Tree-sitter grammar (ship Rust, TypeScript/JavaScript, Python, Go first; others warn)

## Metric definitions

| Metric | Formula | Inputs |
| --- | --- | --- |
| Ca | count of modules that depend on M | import/call graph |
| Ce | count of modules M depends on | import/call graph |
| Instability I | `Ce / (Ca + Ce)` (0 if total=0) | Ca, Ce |
| Abstractness A | `abstract_types / types` in module (0 if no types) | traits, interfaces, abstract classes, protocols |
| Distance D | `\|A + I − 1\|` | A, I |
| LCOM / cohesion | existing `CouplingAnalyzer::analyze_cohesion` | method–field access |
| Halstead Volume V | `N * log2(n)` with n≥2 guard | operators/operands tokenizer |
| Maintainability Index | `MAX(0, (171 − 5.2 ln V − 0.23 CC − 16.2 ln LOC) * 100 / 171)` | V, cyclomatic CC, LOC |
| Circular deps | existing finder | dep graph |
| System coupling score | existing aggregate | all modules |

## API shapes

### Library

```rust
pub struct ArchitectureAnalyzer { /* from ProjectAnalysisContext + CouplingAnalyzer */ }

pub struct ArchitectureQualityReport {
    pub modules: Vec<ModuleArchitectureMetrics>,
    pub hotspots: ArchitectureHotspots,
    pub system_coupling_score: f64,
    pub duplication_pct: Option<f64>,
    pub circular_dependencies: Vec<Vec<String>>,
    pub unstable_modules: Vec<String>,
    pub warnings: Vec<String>,
}

pub struct ModuleArchitectureMetrics {
    pub module: String,
    pub ca: usize,
    pub ce: usize,
    pub instability: f64,
    pub abstractness: f64,
    pub distance: f64,
    pub cohesion_score: Option<f64>,
    pub lcom: Option<isize>,
    pub maintainability_index: Option<f64>,
    pub avg_cyclomatic: Option<f64>,
    pub avg_cognitive: Option<f64>,
}
```

### CLI

`cortex analyze architecture [PATH] [--json]` with standard analyze path filters.

### MCP

Tool name: `analyze_architecture`  
Args: `include_paths`, `budget_tokens`, `min_instability` (optional), `top_n` (optional)  
Envelope: `freshness`, refuse high-confidence health narrative when not trustworthy (same pattern as impact tools). Do **not** overload `project_metrics`.

## Abstractness rules (first languages)

| Kind counted abstract | Languages |
| --- | --- |
| `trait` | Rust |
| `interface`, `abstract class` | TypeScript/Java/… |
| `Protocol` / ABC heuristics | Python |
| `interface` | Go |

Types = classes + structs + enums + traits/interfaces in module path.

## Thresholds (defaults)

- Unstable module: `I >= 0.7`
- Hotspot distance: top by D descending
- Rigid risk: high Ca (`>= 5`) and high I (`>= 0.5`) — listed in hotspots
- MI hotspot: lowest MI functions/modules, `top_n` default 20

## Freshness

Architecture tools require graph tier. When freshness is `stale` / `partial` / `warming` / `unknown`, include warning and do not claim a definitive “health grade.”
