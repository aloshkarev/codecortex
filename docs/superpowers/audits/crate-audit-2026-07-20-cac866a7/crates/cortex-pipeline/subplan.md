# Subplan — cortex-pipeline (Wave 1)

**Crate:** `crates/cortex-pipeline`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only  
**Note:** production indexing does **not** use this crate (stubs documented).

## Mission

Audit ECL stage runner skeleton. Confirm stub boundaries, fix completeness/unbounded walk issues, keep README honest.

## Checklist

- [x] Baseline: `cargo test -p cortex-pipeline -- --test-threads=1`
- [x] Read `lib.rs`, `pipeline.rs`, `stage.rs`, `context.rs`
- [x] findings / fixes / review
- [x] Fix Critical + Important
- [x] README + AGENTS.md
- [x] memory.md

## Public API map

| Export | Role |
| --- | --- |
| `Pipeline` | Stage runner + shared state |
| `PipelineContext` | Input + stage buffers |
| `ExtractStage` / `CognifyStage` / `EmbedStage` / `LoadStage` | Built-in stages |
| `Stage` trait / `StageResult` | Extension point |
| `EMBED_STAGE_STUB_MODEL` | `hash-v1-stub` |

## Test baseline

- 45 unit → 46 post-fix (+ max_files)
