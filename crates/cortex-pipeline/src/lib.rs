//! # Cortex Pipeline
//!
//! ECL (Extract → Cognify → Embed → Load) pipeline skeleton for structured code processing.
//!
//! This crate provides a composable stage runner inspired by [cognee](https://github.com/topoteretes/cognee).
//! **Production indexing does not run through this crate today** — `cortex-indexer` owns graph/vector
//! persistence. Built-in stages are reference implementations with explicit stub boundaries.
//!
//! ## Production status
//!
//! | Stage | Status | Notes |
//! |-------|--------|-------|
//! | Extract | Partial | File-level entities; no tree-sitter AST extraction yet |
//! | Cognify | Partial | Heuristic metrics; relationships and LLM summaries are stubs |
//! | Embed | **Stub** | Deterministic `hash-v1-stub` vectors — not semantic embeddings |
//! | Load | **Stub** | Counts entities only — does not write to graph or vector stores |
//!
//! [`EmbedStage`] and [`LoadStage`] emit [`StageResult::warnings`] on every run so callers can
//! detect non-persistent behavior. Wire `cortex-vector` / `cortex-graph` (or custom [`Stage`]
//! implementations) for production persistence.
//!
//! ## Usage
//!
//! ```rust,ignore
//! use cortex_pipeline::{Pipeline, PipelineContext, ExtractStage, CognifyStage, EmbedStage, LoadStage};
//!
//! let pipeline = Pipeline::new()
//!     .add_stage(ExtractStage::new())
//!     .add_stage(CognifyStage::new())
//!     .add_stage(EmbedStage::new())
//!     .add_stage(LoadStage::new());
//!
//! let context = PipelineContext::from_directory("/path/to/code");
//! let result = pipeline.run(context).await?;
//! ```

pub mod context;
pub mod pipeline;
pub mod stage;

pub use context::PipelineContext;
pub use pipeline::Pipeline;
pub use stage::{
    CognifyStage, EmbedStage, ExtractStage, LoadStage, Stage, StageResult,
    EMBED_STAGE_STUB_MODEL,
};
