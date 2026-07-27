//! Tier 4: Real-World Workloads & Scenarios Test Suite
//!
//! Simulates full multi-language repository workloads, multi-stage analysis,
//! incremental re-indexing, ECL pipeline execution, MCP client token budgeting,
//! and complete end-to-end developer workflows.

extern crate cortex_parser;
extern crate cortex_pipeline;

use crate::e2e::fixtures::TestFixtures;
use crate::e2e::harness::E2eTestHarness;
use crate::e2e::helpers::{TestWorkspace, assert_freshness_symmetry};
use cortex_analyzer::{SmellDetector, maintainability_index_from_source};
use cortex_core::{IndexFreshness, Language};
use cortex_indexer::{
    BuildDetector, BuildSystem, GitAwareIncremental, IncrementalIndexer, build_skeleton,
    path_hash_watermark_with_deletions,
};
use cortex_mcp::{
    Classification, MemoryStore, Observation, Severity, TokenPolicy, compute_token_savings,
    generate_observation_id, tool_metadata, tool_names,
};
use cortex_parser::ParserRegistry;
use cortex_pipeline::{
    CognifyStage, EmbedStage, ExtractStage, LoadStage, Pipeline, PipelineContext,
};
use cortex_watcher::{EventFilterBuilder, WatchEventKind};
use std::path::Path;

#[tokio::test]
async fn test_real_world_polyglot_indexing_workflow() {
    // 1. SETUP: Create isolated workspace and parser registry
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let parser_registry = ParserRegistry::new();

    // 2. INPUT: Get multi-language test samples across supported languages
    let samples = TestFixtures::all_language_samples();
    assert!(
        samples.len() >= 10,
        "Fixture set must contain multi-language samples"
    );

    // 3. ACTION: Write, parse, generate skeleton, and compute Maintainability Index for each file
    for (lang_name, rel_filename, source_code) in samples {
        let file_path = workspace.write_file(rel_filename, source_code);

        // AST parsing
        if let Ok(parser) = parser_registry.parser_for_path(&file_path) {
            let parse_res = parser.parse(source_code, &file_path);
            assert!(
                !parse_res.source.is_empty(),
                "Source code must be preserved in parse result for {}",
                lang_name
            );
        }

        // Skeleton compression
        let skeleton = build_skeleton(source_code, rel_filename);
        assert!(
            !skeleton.is_empty(),
            "Skeleton builder must generate output for {}",
            rel_filename
        );

        // Maintainability Index computation
        let mi = maintainability_index_from_source(source_code);
        assert!(
            mi >= 0.0 && mi <= 100.0,
            "Maintainability index must be in valid range for {}",
            lang_name
        );
    }
}

#[tokio::test]
async fn test_real_world_cortexignore_filtering_workload() {
    // 1. SETUP: Create workspace with ignore rules and nested files
    let workspace = TestWorkspace::new();
    workspace.write_file(".cortexignore", "target/\n*.tmp\nlogs/\nnode_modules/\n");
    workspace.write_file("src/main.rs", "fn main() {}");
    workspace.write_file("target/debug/build.rs", "fn build() {}");
    workspace.write_file("logs/app.log", "some logs");
    workspace.write_file("cache/temp.tmp", "temp data");

    // 2. INPUT: Construct event filter simulating watcher filtering
    let filter = EventFilterBuilder::new()
        .include_ext("rs")
        .exclude_dir("target")
        .exclude_dir("logs")
        .exclude_dir("cache")
        .build();

    // 3. DERIVATION & ASSERTIONS
    assert!(
        filter.should_process(Path::new("src/main.rs"), WatchEventKind::Modified),
        "Source files must pass filter"
    );
    assert!(
        !filter.should_process(Path::new("target/debug/build.rs"), WatchEventKind::Modified),
        "Target directory files must be excluded"
    );
    assert!(
        !filter.should_process(Path::new("logs/app.log"), WatchEventKind::Created),
        "Log files must be excluded"
    );
}

#[tokio::test]
async fn test_real_world_incremental_reindexing_and_branch_switch() {
    // 1. SETUP: Initialize Git-aware incremental tracker and workspace
    let workspace = TestWorkspace::new();
    let mut git_tracker = GitAwareIncremental::new(workspace.path());

    // Pass 1: Branch main (revision 1)
    git_tracker.inner_mut().set_revision("rev-main-001");
    let file1_rel = Path::new("src/main.rs");
    let file2_rel = Path::new("src/lib.rs");
    let file1_code_v1 = "fn main() { println!(\"v1\"); }";
    let file2_code_v1 = "pub fn lib_fn() -> i32 { 42 }";

    workspace.write_file(file1_rel, file1_code_v1);
    workspace.write_file(file2_rel, file2_code_v1);

    git_tracker
        .inner_mut()
        .record_file(file1_rel, file1_code_v1);
    git_tracker
        .inner_mut()
        .record_file(file2_rel, file2_code_v1);

    // Initial files marked clean
    assert!(
        !git_tracker
            .inner()
            .has_file_changed(file1_rel, file1_code_v1)
    );
    assert!(
        !git_tracker
            .inner()
            .has_file_changed(file2_rel, file2_code_v1)
    );

    // Pass 2: Branch switch feat/upgrade
    git_tracker.inner_mut().set_revision("rev-feat-002");
    let file1_code_v2 = "fn main() { println!(\"v2 - updated\"); }";
    let file3_rel = Path::new("src/feature.rs");
    let file3_code_v1 = "pub fn new_feature() {}";

    workspace.write_file(file1_rel, file1_code_v2);
    workspace.write_file(file3_rel, file3_code_v1);

    // Verify change detection on branch
    assert!(
        git_tracker
            .inner()
            .has_file_changed(file1_rel, file1_code_v2),
        "Modified file must be detected"
    );
    assert!(
        git_tracker
            .inner()
            .has_file_changed(file3_rel, file3_code_v1),
        "New file must be detected"
    );
    assert!(
        !git_tracker
            .inner()
            .has_file_changed(file2_rel, file2_code_v1),
        "Unchanged file must remain clean"
    );

    // Compute watermark hash with deletions tracking
    let watermark = path_hash_watermark_with_deletions(
        &[(file1_rel.to_str().unwrap(), file1_code_v2)],
        Vec::<&str>::new(),
    );
    assert!(!watermark.is_empty(), "Watermark hash must be non-empty");

    // 4. ASSERTION: Symmetry verification
    let harness = E2eTestHarness::new().await;
    let report = harness
        .mark_branch_stale(workspace.path(), "feat/upgrade")
        .await
        .unwrap();
    assert_freshness_symmetry(&report, IndexFreshness::Stale);
}

#[tokio::test]
async fn test_real_world_ecl_pipeline_stage_runner_contract() {
    // 1. SETUP: Create pipeline with 4 ECL stages
    let workspace = TestWorkspace::new();
    workspace.populate_sample_project();

    let pipeline = Pipeline::new()
        .add_stage(ExtractStage::new())
        .add_stage(CognifyStage::new())
        .add_stage(EmbedStage::new())
        .add_stage(LoadStage::new());

    // 2. INPUT & ACTION: Execute ECL pipeline stage runner
    let context = PipelineContext::from_directory(workspace.path());
    let result = pipeline
        .run(context)
        .await
        .expect("ECL pipeline execution should succeed");

    // 3. DERIVATION & STUB CONTRACT ASSERTIONS:
    assert!(
        !result.extracted.is_empty(),
        "Pipeline must extract entities"
    );
    assert!(
        !result.cognified.is_empty(),
        "Pipeline must cognify entities"
    );
    assert!(!result.embedded.is_empty(), "Pipeline must embed entities");
    assert_eq!(
        result.embedded[0].embedding_model,
        cortex_pipeline::EMBED_STAGE_STUB_MODEL
    );
    assert!(
        result.loaded.graph_entities > 0,
        "LoadStage tallies loaded entities"
    );
}

#[tokio::test]
async fn test_real_world_mcp_client_session_token_budgeting() {
    // 1. SETUP: Create MemoryStore for persistent observations
    let workspace = TestWorkspace::new();
    let db_path = workspace.path().join("memory.db");
    let memory_store = MemoryStore::open_at(&db_path).expect("MemoryStore creation must succeed");

    // 2. INPUT: Discover tool metadata and verify token policies
    let names = tool_names();
    let meta = tool_metadata();
    assert_eq!(
        names.len(),
        84,
        "MCP server must export exactly 84 production tools"
    );

    let context_tool_meta = meta.iter().find(|m| m.name == "get_context_capsule");
    assert!(
        context_tool_meta.is_some(),
        "get_context_capsule metadata must exist"
    );
    if let Some(m) = context_tool_meta {
        assert_eq!(
            m.token_policy,
            TokenPolicy::SourceSnippets,
            "get_context_capsule must be SourceSnippets"
        );
    }

    // 3. ACTION: Memory observation storage and retrieval
    let obs_id = generate_observation_id();
    let observation = Observation {
        observation_id: obs_id.clone(),
        repo_id: "repo_test".to_string(),
        session_id: "session_test".to_string(),
        created_at: 1000,
        last_accessed: 1000,
        access_count: 1,
        created_by: "test_suite".to_string(),
        text: "High cyclomatic complexity found in core parser module.".to_string(),
        symbol_refs: vec![],
        confidence: 0.9,
        importance: 0.8,
        stale: false,
        classification: Classification::Pattern,
        severity: Severity::Warning,
        tags: vec!["refactor".to_string(), "complexity".to_string()],
        source_revision: "rev-1".to_string(),
        linked_to: vec![],
        source_file: None,
    };

    memory_store
        .save(&observation)
        .expect("Save observation must succeed");
    let retrieved = memory_store
        .get(&obs_id)
        .expect("Query observation must succeed");
    assert!(
        retrieved.is_some(),
        "Stored observation must be retrievable"
    );
    assert_eq!(
        retrieved.unwrap().text,
        "High cyclomatic complexity found in core parser module."
    );

    // 4. TOKEN SAVINGS CALCULATION
    let savings = compute_token_savings(
        "returned response payload",
        5000,
        "sample baseline context string",
    );
    assert!(
        savings.baseline_tokens >= savings.returned_tokens,
        "Baseline tokens should be >= returned tokens"
    );
}

#[tokio::test]
async fn test_real_world_cli_e2e_workflow_execution() {
    // 1. SETUP: Create test workspace with Cargo project layout
    let workspace = TestWorkspace::new();
    workspace.write_file(
        "Cargo.toml",
        r#"[package]
name = "sample-app"
version = "0.1.0"
edition = "2021"
"#,
    );
    workspace.write_file("src/lib.rs", "pub fn hello() -> &'static str { \"world\" }");

    // 2. STAGE 1: Build Detection (`cortex doctor` / `cortex index`)
    let detector = BuildDetector::new(workspace.path());
    let project_config = detector.detect();
    assert!(
        project_config.build_systems.contains(&BuildSystem::Cargo),
        "Build detector must detect Cargo"
    );

    // 3. STAGE 2: Incremental Indexing (`cortex index`)
    let mut indexer = IncrementalIndexer::new();
    let lib_rel = Path::new("src/lib.rs");
    let lib_code = workspace.read_file(lib_rel);

    let changed = indexer.has_file_changed(lib_rel, &lib_code);
    assert!(changed, "New lib.rs file must be indexed");
    indexer.record_file(lib_rel, &lib_code);

    // 4. STAGE 3: Code Analysis (`cortex analyze`)
    let mi = maintainability_index_from_source(&lib_code);
    assert!(
        mi > 50.0,
        "Healthy lib.rs must have maintainability index > 50"
    );

    let smell_detector = SmellDetector::new();
    let smells = smell_detector.detect(&lib_code, "src/lib.rs");
    assert!(smells.is_empty(), "Clean lib.rs must have no smells");

    // 5. STAGE 4: Workspace Diagnostics (`cortex doctor`)
    assert!(workspace.path().join("Cargo.toml").exists());
    assert!(workspace.path().join("src/lib.rs").exists());
}
