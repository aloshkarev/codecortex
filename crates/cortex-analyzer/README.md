# cortex-analyzer

`cortex-analyzer` provides graph-backed analysis and static quality checks.

## Includes

- Relationship queries (`callers`, `callees`, `chain`, `deps`, `hierarchy`, `overrides`)
- Quality queries (`dead_code`, `complexity`)
- **Architecture metrics** (`ArchitectureAnalyzer` / `ArchitectureQualityReport`): Martin Ca/Ce/I/A/D, LCOM, Maintainability Index (Halstead + cyclomatic + LOC), circular dependencies, hotspots
- Smell detection and refactoring suggestions
- Path filter support used by CLI and MCP

## Surfaces

| Surface | Command / tool |
| --- | --- |
| CLI | `cortex analyze architecture` (default `--top-n 0 --budget-tokens 0` = whole project) |
| MCP | `analyze_architecture` (graph tier; freshness-gated — not a definitive health grade when stale/partial/unknown; pass `top_n: 0` + `budget_tokens: 0` for whole project) |
| Library | `ArchitectureAnalyzer::from_context(...).analyze(paths, top_n, budget_tokens)` — unlimited only when **both** `top_n` and `budget_tokens` are `0` |

Report includes:

- Martin package metrics per module: Ca, Ce, I, A, D
- **Zone classification**: `main_sequence`, `zone_of_pain` (stable+concrete), `zone_of_uselessness` (unstable+abstract)
- **Summary scorecard**: means, zone counts, cycle/unstable counts
- Cohesion via real field-access LCOM when available, else **call-graph overlap**
- LOC-weighted Maintainability Index (Halstead + cyclomatic + LOC)
- Hotspots prioritized when token budget truncates module rows

`project_metrics` MCP remains daemon/index orchestration metrics — not architecture scores.

## Architecture data sources (FalkorDB)

`ProjectAnalysisContext` loads a `ProjectSymbolIndex` from the graph:

| Metric input | Graph source | Notes |
| --- | --- | --- |
| Functions / definitions | `(Function)` nodes | Paths normalized to repo-relative |
| Types (abstractness A) | `(CodeNode)` with kind Class/Struct/Trait/Interface/Enum | Dual-case kinds (`Struct` + `STRUCT`); graph write uses PascalCase via `format!("{:?}", kind)` |
| Call graph | `(Function)-[:CALLS]->(Function)` | Names for callers/callees |
| **Module deps (primary)** | Distinct caller/callee **paths** on `CALLS` | Cross-module only; `Module-[:IMPORTS]->Module` is secondary (often empty) |
| File imports | `(File)-[:IMPORTS]->…` | Per-file import list |
| Field access (LCOM) | `(CodeNode)-[:FIELD_ACCESS]->(CodeNode)` | Wired into `CouplingAnalyzer` for cohesion |
| Maintainability Index | Local source reads | Absolute paths joined with `repository_path` when needed |

Module keys are the parent directory of the repo-relative file path. Empty/sparse indexes emit warnings with `repo`, `branch`, and counts (`functions`, `types`, `module_deps`).

## Recent updates
  - architecture quality scorecard with real abstractness (traits/interfaces), Halstead volume, Maintainability Index
  - added `ProjectAnalysisContext` and project symbol index for context-aware analysis
  - added context-aware smell paths (`*_with_context`) to reduce per-file false positives
  - added project-wide duplication path support
  - added cross-project analysis surface (`CrossProjectAnalyzer`) for similarity/shared dependency/API comparison flows
  - added `NavigationEngine` with `go_to_definition`, `find_usages`, `quick_info`, `branch_structural_diff`
  - added graph-enriched review path via `ReviewAnalyzer::analyze_with_graph`

## Analyze path filters

`AnalyzePathFilters` supports:

- include paths/files/globs
- exclude paths/files/globs
- validation of glob syntax
- include OR + exclude OR, excludes win

## Smell detector notes

Smell/refactoring analysis is language-aware and handles extension-specific boundaries, including Ruby `def ... end` patterns.

## Example

```rust
use cortex_analyzer::{AnalyzePathFilters, Analyzer};

let filters = AnalyzePathFilters {
    include_paths: vec!["src/auth".into()],
    include_files: vec![],
    include_globs: vec!["**/*.rs".into()],
    exclude_paths: vec!["src/auth/generated".into()],
    exclude_files: vec![],
    exclude_globs: vec![],
};
filters.validate()?;
let _rows = analyzer.callers_with_filters("authenticate", Some(&filters)).await?;
```

## Agent contract

See [`AGENTS.md`](./AGENTS.md) for repository scope, kind casing, architecture budgets, and handoff rules.

## Test

```bash
cargo test -p cortex-analyzer --lib -- --test-threads=1
```

### Live architecture (real FalkorDB + this monorepo index)

Requires FalkorDB with codecortex already indexed (`~` thousands of Function nodes on `main`):

```bash
CORTEX_LIVE_ARCHITECTURE=1 cargo test -p cortex-analyzer --test architecture_live \
  -- --nocapture --test-threads=1
```

Asserts non-zero Martin metrics / MI / path filter / CLI JSON against the live project graph (not mocks).
