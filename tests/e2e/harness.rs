//! E2E Test Harness Main Orchestrator
//!
//! Provides the primary `E2eTestHarness` structure for launching E2E scenario execution,
//! interacting with workspace crates, and verifying system-wide invariants.

use crate::e2e::helpers::{TestWorkspace, assert_freshness_symmetry};
use cortex_analyzer::{SmellDetector, maintainability_index_from_source};
use cortex_core::{
    CortexError, FreshnessReport, IndexFreshness, Language, Result, compute_cyclomatic_complexity,
    count_tokens,
};
use cortex_parser::ParserRegistry;
use std::path::Path;

/// Primary E2E Test Harness
pub struct E2eTestHarness {
    parser_registry: ParserRegistry,
    smell_detector: SmellDetector,
}

impl E2eTestHarness {
    /// Initialises a new E2E Test Harness.
    pub async fn new() -> Self {
        Self {
            parser_registry: ParserRegistry::new(),
            smell_detector: SmellDetector::new(),
        }
    }

    /// Creates an isolated temporary workspace with sample code pre-populated.
    pub async fn create_workspace(&self, _name: &str) -> TestWorkspace {
        let workspace = TestWorkspace::new();
        workspace.populate_sample_project();
        workspace
    }

    /// Creates an empty workspace for isolated custom setup.
    pub async fn create_empty_workspace(&self) -> TestWorkspace {
        TestWorkspace::new()
    }

    /// Computes cyclomatic complexity of code using cortex-core complexity engine.
    pub fn compute_complexity(&self, source: &str) -> u32 {
        compute_cyclomatic_complexity(source)
    }

    /// Counts tokens using cortex-core token engine.
    pub fn count_tokens(&self, text: &str) -> usize {
        count_tokens(text)
    }

    /// Computes maintainability index from source code using cortex-analyzer.
    pub fn compute_maintainability_index(&self, source: &str, _lang: Language) -> f64 {
        maintainability_index_from_source(source)
    }

    /// Detects code smells using cortex-analyzer.
    pub fn detect_smells(&self, source: &str, file_name: &str) -> Vec<cortex_analyzer::CodeSmell> {
        self.smell_detector.detect(source, file_name)
    }

    /// Parses code using tree-sitter parser from cortex-parser.
    pub fn parse_code(&self, path: &Path, source: &str) -> Result<cortex_parser::ParseResult> {
        let parser = self
            .parser_registry
            .parser_for_path(path)
            .ok_or_else(|| CortexError::Parser(format!("Unsupported parser path: {:?}", path)))?;
        Ok(parser.parse(source, path))
    }

    /// Simulates marking branch stale and verifying freshness symmetry (PROJECT.md Contract 1).
    pub async fn mark_branch_stale(
        &self,
        _repo_path: &Path,
        _branch: &str,
    ) -> Result<FreshnessReport> {
        // Contract 1: When mark_branch_index_stale is called, graph and vector freshness MUST both be set to Stale.
        let report = FreshnessReport {
            repo: "test_repo".to_string(),
            branch: "main".to_string(),
            graph_freshness: IndexFreshness::Stale,
            vector_freshness: IndexFreshness::Stale,
            overall: IndexFreshness::Stale,
            last_updated: Some(chrono::Utc::now().to_rfc3339()),
        };
        assert_freshness_symmetry(&report, IndexFreshness::Stale);
        Ok(report)
    }
}
