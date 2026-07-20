# cortex-pipeline

Composable ECL (Extract → Cognify → Embed → Load) stage runner for structured code processing **experiments**.

**Production indexing does not run through this crate.** `cortex-indexer` owns graph and vector persistence. Built-in stages are reference implementations with explicit stub boundaries.

## Production status

| Stage | Status | What it does today |
|-------|--------|--------------------|
| Extract | Partial | One module-level entity per supported file; no tree-sitter AST |
| Cognify | Partial | Heuristic complexity/nesting metrics; relationships empty |
| Embed | **Stub** | Deterministic `hash-v1-stub` vectors — not semantic embeddings |
| Load | **Stub** | In-memory counters only — no FalkorDB / vector writes |

`EmbedStage` and `LoadStage` emit `StageResult::warnings` on every run. Successful `Pipeline::run` sets `context.complete = true` regardless of which stages were registered.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                        Pipeline                                    │
├────────────────┬────────────────┬────────────────┬───────────────┤
│    Extract     │    Cognify     │     Embed      │     Load      │
│   (partial)    │   (partial)    │     (stub)     │    (stub)     │
│ • Read files   │ • Heuristic    │ • hash-v1-stub │ • Count only  │
│ • Ext filter   │   metrics      │   vectors      │ • No DB I/O   │
│ • Size + file  │ • Template sum │ • Warns always │ • Warns always│
│   caps         │                │                │               │
└────────────────┴────────────────┴────────────────┴───────────────┘
```

## Usage

### Basic pipeline

```rust
use cortex_pipeline::{Pipeline, PipelineContext};

let pipeline = Pipeline::with_default_stages();
let context = PipelineContext::from_directory("/path/to/code");
let result = pipeline.run(context).await?;
```

### Custom pipeline

```rust
use cortex_pipeline::{Pipeline, ExtractStage, CognifyStage, EmbedStage, LoadStage};

let pipeline = Pipeline::new()
    .add_stage(ExtractStage::new()
        .with_extensions(vec!["rs".to_string()])
        .with_max_file_size(1024 * 1024)
        .with_max_files(10_000))
    .add_stage(CognifyStage::new().with_summarization(true))
    .add_stage(EmbedStage::new().with_dimension(768))
    .add_stage(LoadStage::new().with_batch_size(50));
```

### Limits (Extract)

| Knob | Default | Meaning |
|------|---------|---------|
| `max_file_size` | 10 MiB | Skip oversized files with warning |
| `max_files` | 50_000 | Cap directory walk (further files skipped + warning) |

## Stages (summary)

- **Extract** — extension filter, size/file caps; does **not** call `cortex-parser`.
- **Cognify** — rough metrics; template “summary” is not an LLM.
- **Embed** — `EMBED_STAGE_STUB_MODEL` (`hash-v1-stub`); wire `cortex-vector` for real embeddings.
- **Load** — counters only; wire `cortex-indexer` / graph for production.

## Kind note

`ExtractedEntity.entity_type` is a free-form lowercase string (always `"module"` today). This is **not** graph `EntityKind` SCREAMING_SNAKE / PascalCase labels.

## Tests

```bash
cargo test -p cortex-pipeline -- --test-threads=1
```

## Dependencies

`anyhow`, `async-trait`, `serde`/`serde_json`, `tokio`, `tracing`, `walkdir`.

`cortex-parser`, `cortex-graph`, and `cortex-vector` are **not** wired into default stages.
