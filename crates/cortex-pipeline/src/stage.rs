//! Pipeline stages for ECL processing.
//!
//! This module provides the core `Stage` trait and built-in implementations for
//! Extract, Cognify, Embed, and Load stages.

use crate::context::{CognifiedEntity, ExtractedEntity, PipelineContext};
use anyhow::Result;
use async_trait::async_trait;
use std::collections::HashMap;
use tracing::{info, instrument};

/// Result of a stage execution
#[derive(Debug, Clone)]
pub struct StageResult {
    /// Number of items processed
    pub processed_count: usize,
    /// Number of items skipped
    pub skipped_count: usize,
    /// Stage-specific metrics
    pub metrics: HashMap<String, f64>,
    /// Any warnings generated
    pub warnings: Vec<String>,
}

impl StageResult {
    /// Create a successful stage result
    pub fn success(processed: usize, skipped: usize) -> Self {
        Self {
            processed_count: processed,
            skipped_count: skipped,
            metrics: HashMap::new(),
            warnings: Vec::new(),
        }
    }

    /// Add a metric
    pub fn with_metric(mut self, key: &str, value: f64) -> Self {
        self.metrics.insert(key.to_string(), value);
        self
    }

    /// Add a warning
    pub fn with_warning(mut self, warning: String) -> Self {
        self.warnings.push(warning);
        self
    }
}

/// A processing stage in the ECL pipeline.
///
/// Stages are executed in order and can transform the context
/// between Extract → Cognify → Embed → Load.
#[async_trait]
pub trait Stage: Send + Sync {
    /// Returns the name of this stage
    fn name(&self) -> &str;

    /// Execute this stage
    async fn process(&self, context: &mut PipelineContext) -> Result<StageResult>;
}

/// Extract Stage: Collect file-level entities from pipeline input.
///
/// This stage:
/// - Detects file language from extension metadata
/// - Reads supported files under size limits
/// - Emits one module-level [`ExtractedEntity`] per file
///
/// **Not production parsing:** does not invoke `cortex-parser` or build an AST. Function/class
/// extraction and relationship discovery belong in a future stage or in `cortex-indexer`.
pub struct ExtractStage {
    /// Supported file extensions
    extensions: Vec<String>,
    /// Maximum file size to process (bytes)
    max_file_size: usize,
    /// Maximum files to extract from a directory walk (remaining files are skipped with warnings)
    max_files: usize,
}

impl ExtractStage {
    /// Default cap on files processed per directory input.
    pub const DEFAULT_MAX_FILES: usize = 50_000;

    /// Create a new Extract stage
    pub fn new() -> Self {
        Self {
            extensions: vec![
                "rs".to_string(),
                "py".to_string(),
                "go".to_string(),
                "ts".to_string(),
                "tsx".to_string(),
                "js".to_string(),
                "jsx".to_string(),
                "c".to_string(),
                "h".to_string(),
                "cpp".to_string(),
                "hpp".to_string(),
                "java".to_string(),
                "php".to_string(),
                "rb".to_string(),
                "kt".to_string(),
                "kts".to_string(),
                "swift".to_string(),
                "json".to_string(),
                "sh".to_string(),
                "bash".to_string(),
                "zsh".to_string(),
            ],
            max_file_size: 10 * 1024 * 1024, // 10MB
            max_files: Self::DEFAULT_MAX_FILES,
        }
    }

    /// Set supported extensions
    pub fn with_extensions(mut self, extensions: Vec<String>) -> Self {
        self.extensions = extensions;
        self
    }

    /// Set maximum file size
    pub fn with_max_file_size(mut self, size: usize) -> Self {
        self.max_file_size = size;
        self
    }

    /// Cap how many files a directory walk will load into memory (default [`Self::DEFAULT_MAX_FILES`]).
    pub fn with_max_files(mut self, max_files: usize) -> Self {
        self.max_files = max_files;
        self
    }
}

impl Default for ExtractStage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Stage for ExtractStage {
    fn name(&self) -> &str {
        "extract"
    }

    #[instrument(skip(self, context), fields(input = ?context.input))]
    async fn process(&self, context: &mut PipelineContext) -> Result<StageResult> {
        let mut result = StageResult::success(0, 0);
        info!("Starting extract stage");
        context.extracted.clear();

        // Process based on input type
        match &context.input {
            crate::context::PipelineInput::File(path) => {
                let (entities, skipped, warnings) = self.extract_file(path)?;
                result.processed_count = entities.len();
                result.skipped_count = skipped;
                result.warnings.extend(warnings);
                context.extracted.extend(entities);
            }
            crate::context::PipelineInput::Directory(path) => {
                let (entities, skipped, warnings) = self.extract_directory(path)?;
                result.processed_count = entities.len();
                result.skipped_count = skipped;
                result.warnings.extend(warnings);
                context.extracted.extend(entities);
            }
            crate::context::PipelineInput::Content {
                path,
                content,
                language,
            } => {
                let entity = self.extract_content(path, content, language.as_deref())?;
                context.extracted.push(entity);
                result.processed_count = 1;
            }
        }

        info!(
            processed = result.processed_count,
            skipped = result.skipped_count,
            "Extract stage complete"
        );
        Ok(result)
    }
}

impl ExtractStage {
    fn extract_file(
        &self,
        path: &std::path::Path,
    ) -> Result<(Vec<ExtractedEntity>, usize, Vec<String>)> {
        let metadata = std::fs::metadata(path)?;
        if metadata.len() > self.max_file_size as u64 {
            return Ok((
                vec![],
                1,
                vec![format!(
                    "skipped {}: file size {} exceeds max {}",
                    path.display(),
                    metadata.len(),
                    self.max_file_size
                )],
            ));
        }

        let content = std::fs::read_to_string(path)?;
        let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("");

        if !self.extensions.iter().any(|e| e == ext) {
            return Ok((
                vec![],
                1,
                vec![format!(
                    "skipped {}: extension {:?} not in supported set",
                    path.display(),
                    ext
                )],
            ));
        }

        let entity = self.extract_content(&path.display().to_string(), &content, Some(ext))?;
        Ok((vec![entity], 0, Vec::new()))
    }

    fn extract_directory(
        &self,
        path: &std::path::Path,
    ) -> Result<(Vec<ExtractedEntity>, usize, Vec<String>)> {
        let mut entities = Vec::new();
        let mut skipped = 0;
        let mut warnings = Vec::new();
        let mut files_seen = 0usize;
        let mut capped = false;

        for entry in walkdir::WalkDir::new(path).into_iter() {
            match entry {
                Ok(entry) => {
                    if !entry.file_type().is_file() {
                        continue;
                    }
                    files_seen += 1;
                    if self.max_files == 0 || files_seen > self.max_files {
                        skipped += 1;
                        if !capped {
                            capped = true;
                            warnings.push(format!(
                                "directory walk hit max_files={} under {}; further files skipped",
                                self.max_files,
                                path.display()
                            ));
                        }
                        continue;
                    }
                    match self.extract_file(entry.path()) {
                        Ok((file_entities, file_skipped, file_warnings)) => {
                            skipped += file_skipped;
                            warnings.extend(file_warnings);
                            entities.extend(file_entities);
                        }
                        Err(err) => {
                            skipped += 1;
                            warnings.push(format!("skipped {}: {}", entry.path().display(), err));
                        }
                    }
                }
                Err(err) => {
                    skipped += 1;
                    warnings.push(format!(
                        "directory walk error under {}: {err}",
                        path.display()
                    ));
                }
            }
        }

        Ok((entities, skipped, warnings))
    }

    fn extract_content(
        &self,
        path: &str,
        content: &str,
        language: Option<&str>,
    ) -> Result<ExtractedEntity> {
        let id = format!("entity:{}", path);
        let entity_type = "module".to_string();
        let normalized_path = path.replace('\\', "/");
        let name = std::path::Path::new(&normalized_path)
            .file_name()
            .and_then(|value| value.to_str())
            .filter(|value| !value.is_empty())
            .unwrap_or("unknown")
            .to_string();

        let mut metadata = HashMap::new();
        if let Some(l) = language {
            metadata.insert("language".to_string(), serde_json::json!(l));
        }

        Ok(ExtractedEntity {
            id,
            entity_type,
            name,
            path: path.to_string(),
            line: Some(1),
            source: Some(content.to_string()),
            docstring: None,
            metadata,
        })
    }
}

/// Cognify Stage: Derive heuristic metrics from extracted entities.
///
/// This stage:
/// - Computes rough complexity and nesting metrics from source text
/// - Assigns an importance score from those metrics
///
/// **Partial implementation:** relationship extraction and LLM summarization are placeholders.
/// Enabling summarization emits a template string, not an LLM call.
pub struct CognifyStage {
    /// Enable LLM-based summarization
    enable_summarization: bool,
}

impl CognifyStage {
    /// Create a new Cognify stage
    pub fn new() -> Self {
        Self {
            enable_summarization: false,
        }
    }

    /// Enable LLM summarization
    pub fn with_summarization(mut self, enable: bool) -> Self {
        self.enable_summarization = enable;
        self
    }
}

impl Default for CognifyStage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Stage for CognifyStage {
    fn name(&self) -> &str {
        "cognify"
    }

    #[instrument(skip(self, context), fields(extracted_count = context.extracted.len()))]
    async fn process(&self, context: &mut PipelineContext) -> Result<StageResult> {
        let mut result = StageResult::success(0, 0);
        info!(count = context.extracted.len(), "Starting cognify stage");
        context.cognified.clear();

        for entity in &context.extracted {
            let cognified = self.cognify_entity(entity)?;
            context.cognified.push(cognified);
            result.processed_count += 1;
        }

        info!(processed = result.processed_count, "Cognify stage complete");
        Ok(result)
    }
}

impl CognifyStage {
    fn cognify_entity(&self, entity: &ExtractedEntity) -> Result<CognifiedEntity> {
        // Calculate basic metrics
        let metrics = crate::context::EntityMetrics {
            cyclomatic_complexity: self.calculate_complexity(entity),
            lines_of_code: entity
                .source
                .as_ref()
                .map(|s| s.lines().count())
                .unwrap_or(0) as u32,
            parameter_count: 0, // Would extract from source
            nesting_depth: self.calculate_nesting(entity),
        };

        // Calculate importance based on metrics
        let importance = self.calculate_importance(&metrics);

        Ok(CognifiedEntity {
            extracted: entity.clone(),
            relationships: vec![], // Would extract from source
            metrics,
            importance,
            summary: if self.enable_summarization {
                Some(format!("Summary of {}", entity.name))
            } else {
                None
            },
        })
    }

    fn calculate_complexity(&self, entity: &ExtractedEntity) -> u32 {
        entity
            .source
            .as_ref()
            .map(|s| {
                s.matches("if").count()
                    + s.matches("for").count()
                    + s.matches("while").count()
                    + s.matches("match").count()
                    + 1
            })
            .unwrap_or(1) as u32
    }

    fn calculate_nesting(&self, entity: &ExtractedEntity) -> u32 {
        // Simplified nesting calculation
        entity
            .source
            .as_ref()
            .map(|s| {
                let mut max_depth: u32 = 0;
                let mut current_depth: u32 = 0;
                for c in s.chars() {
                    if c == '{' {
                        current_depth += 1;
                        max_depth = max_depth.max(current_depth);
                    } else if c == '}' {
                        current_depth = current_depth.saturating_sub(1);
                    }
                }
                max_depth
            })
            .unwrap_or(0)
    }

    fn calculate_importance(&self, metrics: &crate::context::EntityMetrics) -> f64 {
        // Higher complexity and deeper nesting -> higher importance
        let complexity_factor = metrics.cyclomatic_complexity.min(20) as f64 / 20.0;
        let nesting_factor = metrics.nesting_depth.min(10) as f64 / 10.0;
        let lines_factor = (metrics.lines_of_code as f64 / 100.0).min(1.0);

        (complexity_factor * 0.4 + nesting_factor * 0.3 + lines_factor * 0.3).min(1.0)
    }
}

/// Deterministic hash-based embedding model identifier used by the stub embed stage.
pub const EMBED_STAGE_STUB_MODEL: &str = "hash-v1-stub";

/// Embed Stage: Produce deterministic placeholder vectors (non-production).
///
/// **Stub only:** generates normalized hash-based vectors for tests and pipeline wiring.
/// Does not call `cortex-vector` or any external embedding provider. Every run emits a
/// [`StageResult`] warning — check [`StageResult::warnings`] before treating embeddings as
/// semantic.
pub struct EmbedStage {
    /// Embedding dimension
    dimension: usize,
}

impl EmbedStage {
    /// Create a new Embed stage
    pub fn new() -> Self {
        Self { dimension: 1536 }
    }

    /// Set embedding dimension
    pub fn with_dimension(mut self, dim: usize) -> Self {
        self.dimension = dim;
        self
    }
}

impl Default for EmbedStage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Stage for EmbedStage {
    fn name(&self) -> &str {
        "embed"
    }

    #[instrument(skip(self, context), fields(cognified_count = context.cognified.len()))]
    async fn process(&self, context: &mut PipelineContext) -> Result<StageResult> {
        let mut result = StageResult::success(0, 0).with_warning(
            "EmbedStage is a non-production stub (hash-v1-stub); wire cortex-vector or a custom Stage for real embeddings".to_string(),
        );
        info!(count = context.cognified.len(), "Starting embed stage");
        context.embedded.clear();

        for entity in &context.cognified {
            let embedding = self.generate_embedding(entity)?;
            context.embedded.push(crate::context::EmbeddedEntity {
                cognified: entity.clone(),
                embedding,
                embedding_model: EMBED_STAGE_STUB_MODEL.to_string(),
            });
            result.processed_count += 1;
        }

        info!(processed = result.processed_count, "Embed stage complete");
        Ok(result)
    }
}

impl EmbedStage {
    fn generate_embedding(&self, entity: &CognifiedEntity) -> Result<Vec<f32>> {
        if self.dimension == 0 {
            anyhow::bail!("embedding dimension must be greater than zero");
        }
        // Non-production stub: deterministic hash spread across the vector dimension.
        let text = format!(
            "{} {} {}",
            entity.extracted.name,
            entity.extracted.entity_type,
            entity.summary.as_deref().unwrap_or("")
        );

        let mut embedding = vec![0.0f32; self.dimension];
        for (i, c) in text.chars().enumerate() {
            embedding[i % self.dimension] = (c as u32) as f32 / 255.0;
        }

        Ok(embedding)
    }
}

/// Load Stage: Tally embedded entities without persisting (non-production).
///
/// **Stub only:** increments in-memory [`LoadResult`] counters. Does not write to FalkorDB,
/// `cortex-graph`, or `cortex-vector`. Production indexing is handled by `cortex-indexer`.
/// Every run emits a [`StageResult`] warning.
pub struct LoadStage {
    /// Batch size for loading
    batch_size: usize,
}

impl LoadStage {
    /// Create a new Load stage
    pub fn new() -> Self {
        Self { batch_size: 100 }
    }

    /// Set batch size
    pub fn with_batch_size(mut self, size: usize) -> Self {
        self.batch_size = size;
        self
    }
}

impl Default for LoadStage {
    fn default() -> Self {
        Self::new()
    }
}

#[async_trait]
impl Stage for LoadStage {
    fn name(&self) -> &str {
        "load"
    }

    #[instrument(skip(self, context), fields(embedded_count = context.embedded.len()))]
    async fn process(&self, context: &mut PipelineContext) -> Result<StageResult> {
        let mut result = StageResult::success(0, 0).with_warning(
            "LoadStage is a non-production stub; it does not persist to graph or vector stores — use cortex-indexer for production loads".to_string(),
        );
        info!(count = context.embedded.len(), "Starting load stage");
        context.complete = false;
        context.loaded = crate::context::LoadResult::default();

        if self.batch_size == 0 {
            anyhow::bail!("load batch size must be greater than zero");
        }

        // Process in batches
        for chunk in context.embedded.chunks(self.batch_size) {
            let loaded = self.load_batch(chunk)?;
            result.processed_count += loaded;
            context.loaded.graph_entities += loaded;
            context.loaded.vector_entities += loaded;
            context.loaded.relationships += chunk
                .iter()
                .map(|entity| entity.cognified.relationships.len())
                .sum::<usize>();
        }

        // Mark pipeline as complete
        context.complete = true;

        info!(processed = result.processed_count, "Load stage complete");
        Ok(result)
    }
}

impl LoadStage {
    fn load_batch(&self, batch: &[crate::context::EmbeddedEntity]) -> Result<usize> {
        if self.batch_size == 0 {
            anyhow::bail!("load batch size must be greater than zero");
        }
        // Non-production stub: count entities as if they were persisted.
        Ok(batch.len())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stage_result_success() {
        let result = StageResult::success(10, 2);
        assert_eq!(result.processed_count, 10);
        assert_eq!(result.skipped_count, 2);
        assert!(result.warnings.is_empty());
    }

    #[test]
    fn stage_result_with_metrics() {
        let result = StageResult::success(5, 0).with_metric("latency_ms", 42.0);
        assert_eq!(result.metrics.get("latency_ms"), Some(&42.0));
    }

    #[test]
    fn stage_result_with_warnings() {
        let result = StageResult::success(5, 1)
            .with_warning("Skipped large file".to_string())
            .with_warning("Invalid encoding".to_string());
        assert_eq!(result.warnings.len(), 2);
        assert!(result.warnings[0].contains("Skipped"));
    }

    #[test]
    fn extract_stage_creation() {
        let stage = ExtractStage::new()
            .with_extensions(vec!["rs".to_string()])
            .with_max_file_size(1024);
        assert_eq!(stage.name(), "extract");
        assert_eq!(stage.extensions, vec!["rs"]);
        assert_eq!(stage.max_file_size, 1024);
    }

    #[test]
    fn extract_stage_default_extensions() {
        let stage = ExtractStage::new();
        assert!(stage.extensions.contains(&"rs".to_string()));
        assert!(stage.extensions.contains(&"py".to_string()));
        assert!(stage.extensions.contains(&"go".to_string()));
        assert!(stage.extensions.contains(&"ts".to_string()));
        assert!(stage.extensions.contains(&"js".to_string()));
        assert!(stage.extensions.contains(&"kt".to_string()));
        assert!(stage.extensions.contains(&"swift".to_string()));
        assert!(stage.extensions.contains(&"json".to_string()));
        assert!(stage.extensions.contains(&"sh".to_string()));
    }

    #[test]
    fn cognify_stage_creation() {
        let stage = CognifyStage::new().with_summarization(true);
        assert_eq!(stage.name(), "cognify");
        assert!(stage.enable_summarization);
    }

    #[test]
    fn cognify_stage_default_no_summarization() {
        let stage = CognifyStage::new();
        assert!(!stage.enable_summarization);
    }

    #[test]
    fn embed_stage_creation() {
        let stage = EmbedStage::new().with_dimension(768);
        assert_eq!(stage.name(), "embed");
        assert_eq!(stage.dimension, 768);
    }

    #[test]
    fn embed_stage_default_dimension() {
        let stage = EmbedStage::new();
        assert_eq!(stage.dimension, 1536);
    }

    #[test]
    fn load_stage_creation() {
        let stage = LoadStage::new().with_batch_size(50);
        assert_eq!(stage.name(), "load");
        assert_eq!(stage.batch_size, 50);
    }

    #[test]
    fn load_stage_default_batch_size() {
        let stage = LoadStage::new();
        assert_eq!(stage.batch_size, 100);
    }

    #[tokio::test]
    async fn extract_stage_process() {
        let stage = ExtractStage::new();
        let mut context = PipelineContext::from_content(
            "test.rs".to_string(),
            "fn main() {}".to_string(),
            Some("rs".to_string()),
        );
        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 1);
    }

    #[tokio::test]
    async fn extract_stage_replaces_previous_entities() {
        let stage = ExtractStage::new();
        let mut context = PipelineContext::from_content(
            "test.rs".to_string(),
            "fn main() {}".to_string(),
            Some("rs".to_string()),
        );
        context.extracted.push(ExtractedEntity {
            id: "stale".to_string(),
            entity_type: "module".to_string(),
            name: "stale.rs".to_string(),
            path: "stale.rs".to_string(),
            line: Some(1),
            source: None,
            docstring: None,
            metadata: HashMap::new(),
        });

        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 1);
        assert_eq!(context.extracted.len(), 1);
        assert_eq!(context.extracted[0].name, "test.rs");
    }

    #[tokio::test]
    async fn extract_stage_language_detection() {
        let stage = ExtractStage::new();

        // Test Rust
        let mut ctx1 = PipelineContext::from_content(
            "test.rs".into(),
            "fn main() {}".into(),
            Some("rs".into()),
        );
        stage.process(&mut ctx1).await.unwrap();
        assert_eq!(
            ctx1.extracted[0].metadata.get("language").unwrap(),
            &serde_json::json!("rs")
        );

        // Test Python
        let mut ctx2 = PipelineContext::from_content(
            "test.py".into(),
            "def main(): pass".into(),
            Some("py".into()),
        );
        stage.process(&mut ctx2).await.unwrap();
        assert_eq!(
            ctx2.extracted[0].metadata.get("language").unwrap(),
            &serde_json::json!("py")
        );
    }

    #[tokio::test]
    async fn cognify_stage_process() {
        let stage = CognifyStage::new();
        let mut context = PipelineContext::default();
        context.extracted.push(ExtractedEntity {
            id: "test".to_string(),
            entity_type: "function".to_string(),
            name: "main".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some("fn main() {}".to_string()),
            docstring: None,
            metadata: HashMap::new(),
        });
        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 1);
        assert!(!context.cognified.is_empty());
    }

    #[tokio::test]
    async fn cognify_stage_replaces_previous_entities() {
        let stage = CognifyStage::new();
        let mut context = PipelineContext::default();
        context.extracted.push(ExtractedEntity {
            id: "test".to_string(),
            entity_type: "function".to_string(),
            name: "main".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some("fn main() {}".to_string()),
            docstring: None,
            metadata: HashMap::new(),
        });
        context.cognified.push(CognifiedEntity {
            extracted: ExtractedEntity {
                id: "stale".to_string(),
                entity_type: "function".to_string(),
                name: "stale".to_string(),
                path: "old.rs".to_string(),
                line: Some(1),
                source: None,
                docstring: None,
                metadata: HashMap::new(),
            },
            relationships: vec![],
            metrics: crate::context::EntityMetrics {
                cyclomatic_complexity: 1,
                lines_of_code: 1,
                parameter_count: 0,
                nesting_depth: 0,
            },
            importance: 0.1,
            summary: None,
        });

        stage.process(&mut context).await.unwrap();
        assert_eq!(context.cognified.len(), 1);
        assert_eq!(context.cognified[0].extracted.id, "test");
    }

    #[tokio::test]
    async fn cognify_stage_complexity_calculation() {
        let stage = CognifyStage::new();
        let mut context = PipelineContext::default();

        // Simple function
        context.extracted.push(ExtractedEntity {
            id: "simple".to_string(),
            entity_type: "function".to_string(),
            name: "simple".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some("fn simple() {}".to_string()),
            docstring: None,
            metadata: HashMap::new(),
        });

        // Complex function with control flow
        context.extracted.push(ExtractedEntity {
            id: "complex".to_string(),
            entity_type: "function".to_string(),
            name: "complex".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some(
                "fn complex() { if x { for i in 0..10 { match y { _ => {} } } } }".to_string(),
            ),
            docstring: None,
            metadata: HashMap::new(),
        });

        stage.process(&mut context).await.unwrap();

        let simple = context
            .cognified
            .iter()
            .find(|e| e.extracted.id == "simple")
            .unwrap();
        let complex = context
            .cognified
            .iter()
            .find(|e| e.extracted.id == "complex")
            .unwrap();

        assert!(complex.metrics.cyclomatic_complexity > simple.metrics.cyclomatic_complexity);
    }

    #[tokio::test]
    async fn cognify_stage_nesting_calculation() {
        let stage = CognifyStage::new();
        let mut context = PipelineContext::default();

        // Deep nesting
        context.extracted.push(ExtractedEntity {
            id: "nested".to_string(),
            entity_type: "function".to_string(),
            name: "nested".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some("fn nested() { { { { {} } } } }".to_string()),
            docstring: None,
            metadata: HashMap::new(),
        });

        stage.process(&mut context).await.unwrap();

        let nested = &context.cognified[0];
        assert!(nested.metrics.nesting_depth >= 4);
    }

    #[tokio::test]
    async fn cognify_stage_importance_calculation() {
        let stage = CognifyStage::new();
        let mut context = PipelineContext::default();

        // Large, complex function
        context.extracted.push(ExtractedEntity {
            id: "important".to_string(),
            entity_type: "function".to_string(),
            name: "important".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some(
                "fn important() {\n    if a { if b { if c { for i in 0..100 { if d {} } } } }\n}"
                    .to_string(),
            ),
            docstring: None,
            metadata: HashMap::new(),
        });

        stage.process(&mut context).await.unwrap();

        let important = &context.cognified[0];
        assert!(important.importance > 0.0);
        assert!(important.importance <= 1.0);
    }

    #[tokio::test]
    async fn cognify_stage_with_summarization() {
        let stage = CognifyStage::new().with_summarization(true);
        let mut context = PipelineContext::default();
        context.extracted.push(ExtractedEntity {
            id: "test".to_string(),
            entity_type: "function".to_string(),
            name: "test_func".to_string(),
            path: "test.rs".to_string(),
            line: Some(1),
            source: Some("fn test_func() {}".to_string()),
            docstring: None,
            metadata: HashMap::new(),
        });

        stage.process(&mut context).await.unwrap();

        assert!(context.cognified[0].summary.is_some());
        assert!(
            context.cognified[0]
                .summary
                .as_ref()
                .unwrap()
                .contains("test_func")
        );
    }

    #[tokio::test]
    async fn embed_stage_process() {
        let stage = EmbedStage::new().with_dimension(128);
        let mut context = PipelineContext::default();
        context.cognified.push(CognifiedEntity {
            extracted: ExtractedEntity {
                id: "test".to_string(),
                entity_type: "function".to_string(),
                name: "main".to_string(),
                path: "test.rs".to_string(),
                line: Some(1),
                source: None,
                docstring: None,
                metadata: HashMap::new(),
            },
            relationships: vec![],
            metrics: crate::context::EntityMetrics {
                cyclomatic_complexity: 1,
                lines_of_code: 5,
                parameter_count: 0,
                nesting_depth: 1,
            },
            importance: 0.5,
            summary: None,
        });
        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 1);
        assert_eq!(context.embedded[0].embedding.len(), 128);
    }

    #[tokio::test]
    async fn embed_stage_replaces_previous_embeddings() {
        let stage = EmbedStage::new().with_dimension(16);
        let mut context = PipelineContext::default();
        context.cognified.push(CognifiedEntity {
            extracted: ExtractedEntity {
                id: "test".to_string(),
                entity_type: "function".to_string(),
                name: "main".to_string(),
                path: "test.rs".to_string(),
                line: Some(1),
                source: None,
                docstring: None,
                metadata: HashMap::new(),
            },
            relationships: vec![],
            metrics: crate::context::EntityMetrics {
                cyclomatic_complexity: 1,
                lines_of_code: 5,
                parameter_count: 0,
                nesting_depth: 1,
            },
            importance: 0.5,
            summary: None,
        });
        context.embedded.push(crate::context::EmbeddedEntity {
            cognified: context.cognified[0].clone(),
            embedding: vec![99.0; 4],
            embedding_model: "stale".to_string(),
        });

        stage.process(&mut context).await.unwrap();
        assert_eq!(context.embedded.len(), 1);
        assert_eq!(context.embedded[0].embedding.len(), 16);
        assert_eq!(context.embedded[0].embedding_model, EMBED_STAGE_STUB_MODEL);
    }

    #[tokio::test]
    async fn embed_stage_embedding_values() {
        let stage = EmbedStage::new().with_dimension(64);
        let mut context = PipelineContext::default();
        context.cognified.push(CognifiedEntity {
            extracted: ExtractedEntity {
                id: "test".to_string(),
                entity_type: "function".to_string(),
                name: "main".to_string(),
                path: "test.rs".to_string(),
                line: Some(1),
                source: None,
                docstring: None,
                metadata: HashMap::new(),
            },
            relationships: vec![],
            metrics: crate::context::EntityMetrics {
                cyclomatic_complexity: 1,
                lines_of_code: 5,
                parameter_count: 0,
                nesting_depth: 1,
            },
            importance: 0.5,
            summary: None,
        });
        stage.process(&mut context).await.unwrap();

        let embedding = &context.embedded[0].embedding;
        // Values should be normalized (0.0 to 1.0)
        for &val in embedding {
            assert!(
                (0.0..=1.0).contains(&val),
                "Embedding value {} out of range",
                val
            );
        }
    }

    #[tokio::test]
    async fn embed_stage_zero_dimension_returns_error() {
        let stage = EmbedStage::new().with_dimension(0);
        let mut context = PipelineContext::default();
        context.cognified.push(CognifiedEntity {
            extracted: ExtractedEntity {
                id: "test".to_string(),
                entity_type: "function".to_string(),
                name: "main".to_string(),
                path: "test.rs".to_string(),
                line: Some(1),
                source: None,
                docstring: None,
                metadata: HashMap::new(),
            },
            relationships: vec![],
            metrics: crate::context::EntityMetrics {
                cyclomatic_complexity: 1,
                lines_of_code: 5,
                parameter_count: 0,
                nesting_depth: 1,
            },
            importance: 0.5,
            summary: None,
        });

        let err = stage
            .process(&mut context)
            .await
            .expect_err("zero dimension should fail");
        assert!(
            err.to_string()
                .contains("embedding dimension must be greater than zero")
        );
    }

    #[tokio::test]
    async fn load_stage_process() {
        let stage = LoadStage::new().with_batch_size(10);
        let mut context = PipelineContext::default();

        // Add some embedded entities
        for i in 0..5 {
            context.embedded.push(crate::context::EmbeddedEntity {
                cognified: CognifiedEntity {
                    extracted: ExtractedEntity {
                        id: format!("test-{}", i),
                        entity_type: "function".to_string(),
                        name: format!("func_{}", i),
                        path: "test.rs".to_string(),
                        line: Some(i),
                        source: None,
                        docstring: None,
                        metadata: HashMap::new(),
                    },
                    relationships: vec![],
                    metrics: crate::context::EntityMetrics {
                        cyclomatic_complexity: 1,
                        lines_of_code: 5,
                        parameter_count: 0,
                        nesting_depth: 1,
                    },
                    importance: 0.5,
                    summary: None,
                },
                embedding: vec![0.0; 64],
                embedding_model: "test".to_string(),
            });
        }

        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 5);
        assert!(context.complete);
        assert_eq!(context.loaded.graph_entities, 5);
        assert_eq!(context.loaded.vector_entities, 5);
    }

    #[tokio::test]
    async fn load_stage_batch_processing() {
        let stage = LoadStage::new().with_batch_size(2);
        let mut context = PipelineContext::default();

        // Add more entities than batch size
        for i in 0..10 {
            context.embedded.push(crate::context::EmbeddedEntity {
                cognified: CognifiedEntity {
                    extracted: ExtractedEntity {
                        id: format!("test-{}", i),
                        entity_type: "function".to_string(),
                        name: format!("func_{}", i),
                        path: "test.rs".to_string(),
                        line: Some(i),
                        source: None,
                        docstring: None,
                        metadata: HashMap::new(),
                    },
                    relationships: vec![],
                    metrics: crate::context::EntityMetrics {
                        cyclomatic_complexity: 1,
                        lines_of_code: 5,
                        parameter_count: 0,
                        nesting_depth: 1,
                    },
                    importance: 0.5,
                    summary: None,
                },
                embedding: vec![0.0; 64],
                embedding_model: "test".to_string(),
            });
        }

        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 10);
        assert_eq!(context.loaded.graph_entities, 10);
        assert_eq!(context.loaded.vector_entities, 10);
    }

    #[tokio::test]
    async fn load_stage_empty_input() {
        let stage = LoadStage::new();
        let mut context = PipelineContext::default();
        // No embedded entities

        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 0);
        assert!(context.complete);
        assert_eq!(context.loaded.graph_entities, 0);
        assert_eq!(context.loaded.vector_entities, 0);
    }

    #[tokio::test]
    async fn load_stage_resets_previous_load_result() {
        let stage = LoadStage::new();
        let mut context = PipelineContext::default();
        context.loaded.graph_entities = 10;
        context.loaded.vector_entities = 10;
        context.loaded.relationships = 10;
        context.complete = true;

        let result = stage.process(&mut context).await.unwrap();
        assert_eq!(result.processed_count, 0);
        assert_eq!(context.loaded.graph_entities, 0);
        assert_eq!(context.loaded.vector_entities, 0);
        assert_eq!(context.loaded.relationships, 0);
        assert!(context.complete);
    }

    #[tokio::test]
    async fn load_stage_zero_batch_size_returns_error() {
        let stage = LoadStage::new().with_batch_size(0);
        let mut context = PipelineContext::default();
        context.embedded.push(crate::context::EmbeddedEntity {
            cognified: CognifiedEntity {
                extracted: ExtractedEntity {
                    id: "test-0".to_string(),
                    entity_type: "function".to_string(),
                    name: "func_0".to_string(),
                    path: "test.rs".to_string(),
                    line: Some(0),
                    source: None,
                    docstring: None,
                    metadata: HashMap::new(),
                },
                relationships: vec![],
                metrics: crate::context::EntityMetrics {
                    cyclomatic_complexity: 1,
                    lines_of_code: 5,
                    parameter_count: 0,
                    nesting_depth: 1,
                },
                importance: 0.5,
                summary: None,
            },
            embedding: vec![0.0; 64],
            embedding_model: "test".to_string(),
        });

        let err = stage
            .process(&mut context)
            .await
            .expect_err("zero batch size should fail");
        assert!(
            err.to_string()
                .contains("load batch size must be greater than zero")
        );
    }

    #[tokio::test]
    async fn embed_stage_emits_stub_warning() {
        let stage = EmbedStage::new().with_dimension(8);
        let mut context = PipelineContext::default();
        context.cognified.push(CognifiedEntity {
            extracted: ExtractedEntity {
                id: "test".to_string(),
                entity_type: "function".to_string(),
                name: "main".to_string(),
                path: "test.rs".to_string(),
                line: Some(1),
                source: None,
                docstring: None,
                metadata: HashMap::new(),
            },
            relationships: vec![],
            metrics: crate::context::EntityMetrics {
                cyclomatic_complexity: 1,
                lines_of_code: 5,
                parameter_count: 0,
                nesting_depth: 1,
            },
            importance: 0.5,
            summary: None,
        });

        let result = stage.process(&mut context).await.unwrap();
        assert!(
            result
                .warnings
                .iter()
                .any(|warning| warning.contains("non-production stub"))
        );
    }

    #[tokio::test]
    async fn load_stage_emits_stub_warning() {
        let stage = LoadStage::new();
        let mut context = PipelineContext::default();

        let result = stage.process(&mut context).await.unwrap();
        assert!(
            result
                .warnings
                .iter()
                .any(|warning| warning.contains("non-production stub"))
        );
    }

    #[test]
    fn extract_file_skips_oversized_with_warning() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("big.rs");
        std::fs::write(&path, "fn main() {}".repeat(1024)).expect("write file");

        let stage = ExtractStage::new().with_max_file_size(32);
        let (entities, skipped, warnings) = stage
            .extract_file(&path)
            .expect("extract_file should not error on oversized input");

        assert!(entities.is_empty());
        assert_eq!(skipped, 1);
        assert!(
            warnings
                .iter()
                .any(|warning| warning.contains("exceeds max"))
        );
    }

    #[test]
    fn extract_file_skips_unsupported_extension_with_warning() {
        let dir = tempfile::tempdir().expect("tempdir");
        let path = dir.path().join("notes.txt");
        std::fs::write(&path, "hello").expect("write file");

        let stage = ExtractStage::new();
        let (entities, skipped, warnings) = stage
            .extract_file(&path)
            .expect("extract_file should not error on unsupported extension");

        assert!(entities.is_empty());
        assert_eq!(skipped, 1);
        assert!(warnings.iter().any(|warning| warning.contains("extension")));
    }

    #[test]
    fn extract_directory_respects_max_files_cap() {
        let dir = tempfile::tempdir().expect("tempdir");
        for i in 0..5 {
            std::fs::write(dir.path().join(format!("f{i}.rs")), "fn main() {}")
                .expect("write file");
        }

        let stage = ExtractStage::new().with_max_files(2);
        let (entities, skipped, warnings) = stage
            .extract_directory(dir.path())
            .expect("directory extract");

        assert_eq!(entities.len(), 2);
        assert!(skipped >= 3);
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("max_files")),
            "expected max_files warning, got {warnings:?}"
        );
    }

    #[test]
    fn extract_content_uses_cross_platform_file_name() {
        let stage = ExtractStage::new();

        let windows = stage
            .extract_content(r"C:\repo\src\main.rs", "fn main() {}", Some("rs"))
            .expect("windows path should parse");
        let unix = stage
            .extract_content("/repo/src/lib.rs", "fn main() {}", Some("rs"))
            .expect("unix path should parse");

        assert_eq!(windows.name, "main.rs");
        assert_eq!(unix.name, "lib.rs");
    }
}
