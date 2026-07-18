# cortex-pipeline

Composable ECL (Extract → Cognify → Embed → Load) stage runner for structured code processing experiments.

**Production indexing does not run through this crate.** `cortex-indexer` owns graph and vector persistence today. Built-in stages are reference implementations with explicit stub boundaries.

## Production status

| Stage | Status | What it does today |
|-------|--------|--------------------|
| Extract | Partial | One module-level entity per supported file; no tree-sitter AST |
| Cognify | Partial | Heuristic complexity/nesting metrics; relationships empty |
| Embed | **Stub** | Deterministic `hash-v1-stub` vectors — not semantic embeddings |
| Load | **Stub** | In-memory counters only — no FalkorDB / vector writes |

[`EmbedStage`](src/stage.rs) and [`LoadStage`](src/stage.rs) emit `StageResult::warnings` on every run so callers can detect non-persistent behavior.

## Architecture

```text
┌──────────────────────────────────────────────────────────────────┐
│                        Pipeline                                    │
├────────────────┬────────────────┬────────────────┬───────────────┤
│    Extract     │    Cognify     │     Embed      │     Load      │
│   (partial)    │   (partial)    │     (stub)     │    (stub)     │
│ • Read files   │ • Heuristic    │ • hash-v1-stub │ • Count only  │
│ • Ext filter   │   metrics      │   vectors      │ • No DB I/O   │
│ • Size limits  │ • Template sum │ • Warns always │ • Warns always│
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

Inspect `pipeline.state().await` after a run for stage warnings (stub stages always warn).

### Custom pipeline

```rust
use cortex_pipeline::{Pipeline, ExtractStage, CognifyStage, EmbedStage, LoadStage};

let pipeline = Pipeline::new()
    .add_stage(ExtractStage::new()
        .with_extensions(vec!["rs".to_string()])
        .with_max_file_size(1024 * 1024))
    .add_stage(CognifyStage::new()
        .with_summarization(true))
    .add_stage(EmbedStage::new()
        .with_dimension(768))
    .add_stage(LoadStage::new()
        .with_batch_size(50));
```

### Input types

```rust
// From a single file
let ctx = PipelineContext::from_file("src/main.rs");

// From a directory
let ctx = PipelineContext::from_directory("src/");

// From raw content
let ctx = PipelineContext::from_content(
    "test.rs".to_string(),
    "fn main() {}".to_string(),
    Some("rs".to_string()),
);
```

## Stages

### ExtractStage

- Detects language from file extension metadata
- Enforces configurable max file size
- Skipped files increment `skipped_count` and produce warnings (oversized, unsupported extension, walk errors)

Does **not** call `cortex-parser` or emit function/class entities yet.

### CognifyStage

- Rough cyclomatic complexity and brace nesting from source text
- Optional template summarization (`"Summary of {name}"`) — not an LLM call

### EmbedStage (stub)

- `EMBED_STAGE_STUB_MODEL` (`hash-v1-stub`): deterministic hash spread across `dimension`
- Emits a non-production warning every run
- Wire `cortex-vector` or a custom `Stage` for real embeddings

### LoadStage (stub)

- Batches embedded entities and updates in-memory `LoadResult` counters
- Emits a non-production warning every run
- Wire `cortex-graph` / `cortex-indexer` for production persistence

## Context types

| Type | Description |
|------|-------------|
| `ExtractedEntity` | File-level entity with optional source |
| `CognifiedEntity` | Entity with heuristic metrics |
| `EmbeddedEntity` | Entity with stub vector |
| `LoadResult` | In-memory tally (not durable storage) |

## Custom stages

```rust
use cortex_pipeline::{Stage, PipelineContext, StageResult};
use async_trait::async_trait;

pub struct MyCustomStage;

#[async_trait]
impl Stage for MyCustomStage {
    fn name(&self) -> &str {
        "custom"
    }

    async fn process(&self, context: &mut PipelineContext) -> anyhow::Result<StageResult> {
        let _ = context;
        Ok(StageResult::success(1, 0))
    }
}
```

## Supported languages (extension filter)

| Language | Extensions |
|----------|------------|
| Rust | `.rs` |
| Python | `.py` |
| Go | `.go` |
| TypeScript | `.ts`, `.tsx` |
| JavaScript | `.js`, `.jsx` |
| C | `.c`, `.h` |
| C++ | `.cpp`, `.hpp` |
| Java | `.java` |
| PHP | `.php` |
| Ruby | `.rb` |
| Kotlin | `.kt`, `.kts` |
| Swift | `.swift` |
| JSON | `.json` |
| Shell | `.sh`, `.bash`, `.zsh` |

## Tests

```bash
cargo test --package cortex-pipeline
```

## Dependencies

- `anyhow` — error handling
- `async-trait` — async `Stage` trait
- `serde` / `serde_json` — context serialization
- `tokio` — async runtime
- `tracing` — instrumentation
- `walkdir` — directory traversal

`cortex-parser`, `cortex-graph`, and `cortex-vector` are **not** wired into the default stages yet. Integrate them via custom stages or future work in this crate.
