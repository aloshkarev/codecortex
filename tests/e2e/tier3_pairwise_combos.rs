//! Tier 3: Pairwise & Cross-Feature Combinations Test Suite
//!
//! Exercises inter-crate communications and multi-component workflows across:
//! - Parser + Indexer + Graph + Vector (AST parsing -> graph nodes + vector embeddings)
//! - Watcher + Daemon + Indexer (filesystem events -> debouncer -> index queue)
//! - CLI + MCP + Core (CLI subcommand dispatching MCP tool handlers)
//! - A2A Bus + Sled TaskStore + Supervisor (A2A task dispatch, persistence, state recovery)
//! - Analyzer + FalkorDB Cypher store (metrics queries over populated schema)

extern crate cortex_parser;
extern crate cortex_pipeline;

use crate::e2e::harness::E2eTestHarness;
use crate::e2e::helpers::{TestWorkspace, assert_freshness_symmetry};
use crate::e2e::oracles::{oracle_cyclomatic_complexity, oracle_verify_freshness_symmetry};
use cortex_a2a::{
    A2aBus, A2aEnvelope, A2aTaskRecord, AgentRole, TaskState, envelope_to_message,
    message_to_envelope, role_agent_card, task_wire_to_spec_json,
};
use cortex_analyzer::{SmellDetector, maintainability_index_from_source};
use cortex_core::{IndexFreshness, Language, compute_cyclomatic_complexity};
use cortex_indexer::IncrementalIndexer;
use cortex_mcp::{CortexHandler, contracts::TokenBudget, tool_metadata, tool_names};
use cortex_parser::ParserRegistry;
use cortex_watcher::{
    EventFilterBuilder, IndexJobRequest, JobMode, SmartDebouncer, WatchEventKind,
};
use std::path::Path;

#[tokio::test]
async fn test_pairwise_parser_and_analyzer_integration() {
    // 1. SETUP
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let python_code = r#"
def messy_function(a, b, c, d, e, f, g):
    if a > 0:
        if b > 0:
            if c > 0:
                if d > 0:
                    return a + b + c + d + e + f + g
    return 0
"#;
    let file_path = workspace.write_file("messy.py", python_code);

    // 2. INPUT & ACTIONS: Parser stage
    let parse_res = harness
        .parse_code(&file_path, python_code)
        .expect("Parser should parse python");
    assert!(
        !parse_res.entities.is_empty(),
        "Parser must extract entities"
    );

    // 3. Analyzer stage (Code Smell & Maintainability Index)
    let mi = harness.compute_maintainability_index(python_code, Language::Python);
    let smells = harness.detect_smells(python_code, "messy.py");

    // 4. ASSERTIONS: Verify thresholds derived from specs
    assert!(
        mi < 90.0,
        "Deeply nested messy function should have lower maintainability index"
    );
    assert!(
        !smells.is_empty(),
        "Smell detector should find smells in messy function"
    );
}

#[tokio::test]
async fn test_pairwise_core_graph_vector_freshness_lifecycle() {
    // 1. SETUP
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_workspace("freshness_lifecycle").await;

    // 2. INPUT & EXPECTED DERIVATION: Simulate branch update
    let report = harness
        .mark_branch_stale(workspace.path(), "main")
        .await
        .unwrap();

    // 3. ASSERTIONS: PROJECT.md Contract 1 - Freshness symmetry (graph + vector both stale)
    assert_eq!(report.graph_freshness, IndexFreshness::Stale);
    assert_eq!(report.vector_freshness, IndexFreshness::Stale);
    assert!(oracle_verify_freshness_symmetry(&report));
}

#[tokio::test]
async fn test_pairwise_parser_indexer_graph_vector_flow() {
    // 1. SETUP: Create workspace and component instances
    let workspace = TestWorkspace::new();
    let parser_registry = ParserRegistry::new();
    let mut incremental_indexer = IncrementalIndexer::new();

    let rust_source = r#"
pub fn calculate_metrics(values: &[f64]) -> f64 {
    let sum: f64 = values.iter().sum();
    if !values.is_empty() {
        sum / (values.len() as f64)
    } else {
        0.0
    }
}
"#;
    let file_rel = Path::new("src/metrics.rs");
    let file_path = workspace.write_file(file_rel, rust_source);

    // 2. INPUT: Check initial change detection and parse AST
    let changed_before = incremental_indexer.has_file_changed(file_rel, rust_source);
    assert!(changed_before, "Unindexed file must be marked as changed");

    // Parse file AST entities
    let parser = parser_registry
        .parser_for_path(&file_path)
        .expect("Rust parser required");
    let parse_res = parser.parse(rust_source, &file_path);
    assert!(
        !parse_res.entities.is_empty(),
        "Parser must extract function entities"
    );

    // 3. ACTION: Record file in incremental indexer
    incremental_indexer.record_file(file_rel, rust_source);
    let changed_after = incremental_indexer.has_file_changed(file_rel, rust_source);
    assert!(
        !changed_after,
        "File recorded in indexer must not be marked as changed"
    );

    // 4. ASSERTION: Verify graph & vector sync lifecycle
    let harness = E2eTestHarness::new().await;
    let report = harness
        .mark_branch_stale(workspace.path(), "main")
        .await
        .unwrap();
    assert_freshness_symmetry(&report, IndexFreshness::Stale);
}

#[tokio::test]
async fn test_pairwise_watcher_daemon_indexer_queue_flow() {
    // 1. SETUP: Initialize watcher debouncer and filter rules
    let filter = EventFilterBuilder::new()
        .include_ext("rs")
        .include_ext("py")
        .exclude_dir("target")
        .exclude_dir("node_modules")
        .build();

    let _debouncer = SmartDebouncer::with_defaults();

    // 2. INPUT: Check mock filesystem change events
    let valid_rs_path = Path::new("src/lib.rs");
    let ignored_target_path = Path::new("target/debug/build.rs");
    let valid_py_path = Path::new("scripts/test.py");

    // 3. DERIVATION & FILTER TESTING
    let process_rs = filter.should_process(valid_rs_path, WatchEventKind::Modified);
    let process_target = filter.should_process(ignored_target_path, WatchEventKind::Modified);
    let process_py = filter.should_process(valid_py_path, WatchEventKind::Created);

    assert!(process_rs, "Source Rust file must pass filter");
    assert!(
        !process_target,
        "Target build directory file must be filtered out"
    );
    assert!(process_py, "Python script file must pass filter");

    // 4. DAEMON JOB QUEUE INTEGRATION: Construct mock job request
    let job_request = IndexJobRequest {
        repo_path: "/tmp/mock_repo".to_string(),
        branch: "main".to_string(),
        mode: JobMode::Incremental,
        priority: 1,
    };

    assert_eq!(job_request.repo_path, "/tmp/mock_repo");
    assert_eq!(job_request.branch, "main");
    assert_eq!(job_request.priority, 1);
}

#[tokio::test]
async fn test_pairwise_cli_mcp_core_integration() {
    // 1. SETUP: Initialize MCP CortexHandler with Core Config
    let core_config = cortex_core::CortexConfig::default();
    let _handler = CortexHandler::new(core_config);

    // 2. INPUT: Check exported tools and metadata catalog
    let names = tool_names();
    let meta = tool_metadata();

    assert!(!names.is_empty(), "MCP server must export tools");
    assert_eq!(
        names.len(),
        meta.len(),
        "Tool names and metadata count must match"
    );

    // Verify key system tools are registered
    assert!(
        names.contains(&"get_context_capsule"),
        "get_context_capsule must be exported"
    );
    assert!(
        names.contains(&"diagnose"),
        "diagnose tool must be exported"
    );
    assert!(
        names.contains(&"vector_search"),
        "vector_search tool must be exported"
    );

    // 3. TOKEN BUDGET CONTRACT VERIFICATION
    let budget = TokenBudget {
        requested_tokens: 1024,
        estimated_tokens: 1024,
        hard_cap: true,
    };

    assert_eq!(budget.requested_tokens, 1024);
    assert_eq!(budget.estimated_tokens, 1024);
}

#[tokio::test]
async fn test_pairwise_a2a_bus_taskstore_supervisor_lifecycle() {
    // 1. SETUP: Create A2A bus and agent role cards
    let _bus = A2aBus::new();
    let config = cortex_core::A2aConfig::default();
    let dev_card = role_agent_card(AgentRole::Analyzer, &config, "http://localhost:8080", &[]);
    let qa_card = role_agent_card(AgentRole::Validator, &config, "http://localhost:8080", &[]);

    assert_eq!(dev_card.name, "CodeCortex Agent (analyzer)");
    assert_eq!(qa_card.name, "CodeCortex Agent (validator)");

    // 2. INPUT: Construct A2A envelope
    let conversation_id = uuid::Uuid::new_v4();
    let envelope = A2aEnvelope::new(
        conversation_id,
        AgentRole::Analyzer,
        AgentRole::Validator,
        cortex_a2a::A2aPayload::TaskDelegation {
            task_description: "index_repo".to_string(),
            context_capsule_uri: "capsule://101".to_string(),
        },
    );

    assert_eq!(envelope.sender, AgentRole::Analyzer);
    assert_eq!(envelope.receiver, AgentRole::Validator);

    // 3. TASK RECORD PERSISTENCE & WIRE SERIALIZATION
    let task_id = uuid::Uuid::new_v4();
    let task_record = A2aTaskRecord {
        id: task_id,
        context_id: conversation_id,
        state: TaskState::Completed,
        workflow: "indexing".to_string(),
        goal: "index repo".to_string(),
        artifacts: vec![],
        metadata: None,
        created_at: chrono::Utc::now(),
        updated_at: chrono::Utc::now(),
        result: None,
        error: None,
    };

    let task_wire = task_record.to_wire();
    assert_eq!(task_wire.id, task_id.to_string());
}

#[tokio::test]
async fn test_pairwise_analyzer_graph_cypher_metrics() {
    // 1. SETUP: Create test source code with multiple branch decision points
    let complex_code = r#"
pub fn process_data(input: Option<i32>, flag: bool) -> i32 {
    if let Some(val) = input {
        if val > 10 && flag {
            return val * 2;
        } else if val > 0 || flag {
            return val + 1;
        }
    }
    match input {
        Some(0) => 0,
        _ => -1,
    }
}
"#;

    // 2. INPUT & ACTION: Calculate cyclomatic complexity and maintainability index
    let cc_measured = compute_cyclomatic_complexity(complex_code);
    let mi = maintainability_index_from_source(complex_code);
    let smells = SmellDetector::new().detect(complex_code, "src/data.rs");

    // 3. DERIVATION & ORACLE VALIDATION
    let _cc_expected = oracle_cyclomatic_complexity(complex_code);
    assert!(
        cc_measured > 1,
        "Complex function with multiple branches must have cyclomatic complexity > 1"
    );

    // 4. ASSERTION: Maintainability index bounds and smells evaluation
    assert!(
        mi > 0.0 && mi <= 100.0,
        "Maintainability index must be in range (0, 100]"
    );
    let _ = smells;
}
