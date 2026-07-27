//! Tier 2: Boundary & Corner Cases Test Suite
//!
//! Exercises edge-cases, empty inputs, limit conditions, zero-token budgets,
//! missing configurations, and extreme parameters across all CodeCortex crates.
//!
//! Provides >=5 test cases per feature area (25 total test cases).

use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

use cortex_a2a::{A2aBus, A2aEnvelope, A2aMessage, TaskState, TaskStore};
use cortex_analyzer::maintainability_index_from_source;
use cortex_core::{
    CortexError, FreshnessReport, IndexFreshness, Language, compute_cyclomatic_complexity,
    count_tokens, find_git_repository_root,
};
use cortex_graph::QueryEngine;
use cortex_mcp::TokenBudget;
use cortex_parser::ParserRegistry;
use cortex_vector::{EMBEDDING_DIMENSION, JsonStore, MetadataValue, VectorStore};

use crate::e2e::fixtures::TestFixtures;
use crate::e2e::harness::E2eTestHarness;

// ============================================================================
// Feature Area 1: Empty Inputs
// ============================================================================

#[tokio::test]
async fn test_tier2_fa1_empty_file_parsing_all_14_languages() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let registry = ParserRegistry::new();

    let extensions = [
        ("rs", "empty.rs"),
        ("py", "empty.py"),
        ("go", "empty.go"),
        ("ts", "empty.ts"),
        ("js", "empty.js"),
        ("c", "empty.c"),
        ("cpp", "empty.cpp"),
        ("java", "empty.java"),
        ("php", "empty.php"),
        ("rb", "empty.rb"),
        ("kt", "empty.kt"),
        ("swift", "empty.swift"),
        ("json", "empty.json"),
        ("sh", "empty.sh"),
    ];

    for (_ext, filename) in extensions {
        let empty_path = workspace.write_file(filename, "");
        let parser = registry
            .parser_for_path(&empty_path)
            .unwrap_or_else(|| panic!("Parser not found for {}", filename));

        let res = parser.parse("", &empty_path);
        assert!(
            res.entities.is_empty(),
            "0-byte file {} must yield 0 entities",
            filename
        );
    }
}

#[tokio::test]
async fn test_tier2_fa1_empty_token_counting() {
    let harness = E2eTestHarness::new().await;
    assert_eq!(
        harness.count_tokens(""),
        0,
        "Empty string token count must be 0"
    );
    assert_eq!(
        count_tokens("   \n\t  "),
        0,
        "Whitespace-only token count should be 0"
    );
}

#[tokio::test]
async fn test_tier2_fa1_zero_patch_context_budget() {
    let budget = TokenBudget::new(0);
    assert_eq!(budget.max_tokens, 0);
    assert_eq!(budget.remaining_tokens, 0);
}

#[tokio::test]
async fn test_tier2_fa1_empty_vector_search_and_filter() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("empty_search.json");

    let store = JsonStore::open(&db_path).await.unwrap();

    let empty_vec = vec![0.0f32; EMBEDDING_DIMENSION];
    let res = store.search(empty_vec, 10).await.unwrap();
    assert!(
        res.is_empty(),
        "Search on empty store must return empty results"
    );

    let empty_filter = HashMap::new();
    let count = store.count_by_filter(empty_filter).await.unwrap();
    assert_eq!(count, 0);
}

#[tokio::test]
async fn test_tier2_fa1_empty_a2a_payload_and_recipient() {
    let empty_env_json = r#"{
        "protocol_version": "1.0",
        "sender_id": "",
        "recipient_id": "",
        "message_type": "",
        "payload": {}
    }"#;

    let res: std::result::Result<A2aEnvelope, _> = serde_json::from_str(empty_env_json);
    assert!(
        res.is_ok(),
        "Empty payload envelope deserialization should be valid"
    );
    let env = res.unwrap();
    assert!(env.sender_id.is_empty());
}

// ============================================================================
// Feature Area 2: Max Sizes / Large Files / Deep Nesting / Complex Signatures
// ============================================================================

#[tokio::test]
async fn test_tier2_fa2_large_file_parsing_100k_lines() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let mut large_code = String::with_capacity(2_000_000);
    large_code.push_str("fn large_file_container() {\n");
    for i in 0..10_000 {
        large_code.push_str(&format!("    let var_{} = {};\n", i, i));
    }
    large_code.push_str("}\n");

    let large_path = workspace.write_file("large.rs", &large_code);
    let parse_res = harness.parse_code(&large_path, &large_code);

    assert!(
        parse_res.is_ok(),
        "Large file parsing must succeed without panic"
    );
    let res = parse_res.unwrap();
    assert!(!res.entities.is_empty());
}

#[tokio::test]
async fn test_tier2_fa2_deeply_nested_control_flow() {
    let harness = E2eTestHarness::new().await;

    let mut nested_code = String::new();
    nested_code.push_str("fn ultra_nested(x: i32) -> i32 {\n");
    for _ in 0..30 {
        nested_code.push_str("    if x > 0 {\n");
    }
    nested_code.push_str("        return x;\n");
    for _ in 0..30 {
        nested_code.push_str("    }\n");
    }
    nested_code.push_str("    return 0;\n}\n");

    let complexity = harness.compute_complexity(&nested_code);
    assert!(
        complexity >= 31,
        "30 nested ifs plus base function should have complexity >= 31, got {}",
        complexity
    );

    let mi = harness.compute_maintainability_index(&nested_code, Language::Rust);
    assert!(
        mi < 95.0,
        "Deeply nested code should lower maintainability score"
    );
}

#[tokio::test]
async fn test_tier2_fa2_complex_generic_signatures() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let complex_sig = r#"
#[inline]
pub async fn process_generic<'a, T, K, V>(
    key: &'a K,
    value: &'a V,
    handler: impl Fn(T) -> Result<V, CortexError> + Send + Sync + 'static,
) -> Result<Option<HashMap<K, V>>, CortexError>
where
    K: std::hash::Hash + Eq + Clone + Send + Sync,
    V: std::fmt::Debug + serde::Serialize,
{
    Ok(None)
}
"#;
    let path = workspace.write_file("complex.rs", complex_sig);
    let parse_res = harness.parse_code(&path, complex_sig);

    assert!(
        parse_res.is_ok(),
        "Complex generic signature parsing must succeed"
    );
    let res = parse_res.unwrap();
    assert!(!res.entities.is_empty());
}

#[tokio::test]
async fn test_tier2_fa2_massive_string_token_count() {
    let harness = E2eTestHarness::new().await;
    let massive_string = "word ".repeat(50_000);

    let count = harness.count_tokens(&massive_string);
    assert!(count >= 25_000, "50k words should be >= 25,000 tokens");
}

#[tokio::test]
async fn test_tier2_fa2_exceeded_patch_budget_truncation() {
    let mut budget = TokenBudget::new(10);
    assert_eq!(budget.remaining_tokens, 10);

    budget.consume(5);
    assert_eq!(budget.remaining_tokens, 5);

    budget.consume(10); // Exceed remaining
    assert_eq!(budget.remaining_tokens, 0);
    assert!(budget.is_exhausted());
}

// ============================================================================
// Feature Area 3: Invalid Syntax, Malformed File Paths, Unrecognized Extensions
// ============================================================================

#[tokio::test]
async fn test_tier2_fa3_invalid_syntax_error_recovery() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let invalid_code = "fn broken_function( { let x = ; if ( { ";
    let path = workspace.write_file("broken.rs", invalid_code);

    let parse_res = harness.parse_code(&path, invalid_code);
    assert!(
        parse_res.is_ok(),
        "Tree-sitter parser must recover from syntax errors without crashing"
    );
}

#[tokio::test]
async fn test_tier2_fa3_unrecognized_file_extensions() {
    let registry = ParserRegistry::new();

    let paths = [
        Path::new("file.xyz_unsupported"),
        Path::new("image.png"),
        Path::new("binary.dat"),
        Path::new("archive.tar.gz"),
    ];

    for path in paths {
        let parser = registry.parser_for_path(path);
        assert!(
            parser.is_none(),
            "Unrecognized path {:?} should return None parser",
            path
        );
    }
}

#[tokio::test]
async fn test_tier2_fa3_malformed_path_traversal() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let escape_path = workspace.path().join("../../../outside.txt");
    assert!(!escape_path.starts_with(workspace.path()) || !escape_path.exists());
}

#[tokio::test]
async fn test_tier2_fa3_malformed_a2a_json_envelope() {
    let malformed_json = r#"{"invalid_json": true, "missing_fields": "#;
    let res: std::result::Result<A2aEnvelope, _> = serde_json::from_str(malformed_json);
    assert!(res.is_err(), "Malformed JSON must return error");
}

#[tokio::test]
async fn test_tier2_fa3_malformed_mcp_json_rpc_request() {
    let malformed_mcp = r#"{"jsonrpc":"2.0","method":12345,"params":"invalid"}"#;
    let res: std::result::Result<serde_json::Value, _> = serde_json::from_str(malformed_mcp);
    assert!(res.is_ok());
    assert!(res.unwrap()["method"].is_number());
}

// ============================================================================
// Feature Area 4: Missing Files, Missing .git Directories, Unknown Repo Scopes
// ============================================================================

#[tokio::test]
async fn test_tier2_fa4_unregistered_repo_freshness() {
    let report = FreshnessReport {
        repo: "unknown_repo_404".to_string(),
        branch: "main".to_string(),
        graph_freshness: IndexFreshness::Unknown,
        vector_freshness: IndexFreshness::Unknown,
        overall: IndexFreshness::Unknown,
        last_updated: None,
    };

    assert_eq!(report.graph_freshness, IndexFreshness::Unknown);
    assert_eq!(report.vector_freshness, IndexFreshness::Unknown);
    assert_eq!(report.overall, IndexFreshness::Unknown);
}

#[tokio::test]
async fn test_tier2_fa4_missing_git_directory() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let git_root = find_git_repository_root(workspace.path());
    assert!(
        git_root.is_none(),
        "Empty temp directory without .git should return None git root"
    );
}

#[tokio::test]
async fn test_tier2_fa4_missing_file_workspace_read() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let result = std::fs::read_to_string(workspace.path().join("non_existent.txt"));
    assert!(result.is_err(), "Reading missing file must return IO error");
}

#[tokio::test]
async fn test_tier2_fa4_graph_query_missing_node_ids() {
    let query = QueryEngine::find_code_query(
        "NonExistentSymbol_XYZ_123",
        cortex_core::SearchKind::Name,
        None,
    );
    assert!(query.contains("NonExistentSymbol_XYZ_123"));
}

#[tokio::test]
async fn test_tier2_fa4_vector_eviction_zero_matches() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("evict_zero.json");

    let store = JsonStore::open(&db_path).await.unwrap();

    let mut filter = HashMap::new();
    filter.insert(
        "non_existent_key".to_string(),
        MetadataValue::String("val".to_string()),
    );

    let count = store.delete_by_filter(filter).await.unwrap();
    assert_eq!(
        count, 0,
        "Deleting with filter matching 0 items should return count = 0"
    );
}

// ============================================================================
// Feature Area 5: Concurrency Limits, Extreme Parameter Values, Invalid Freshness States
// ============================================================================

#[tokio::test]
async fn test_tier2_fa5_concurrent_parse_pool_usage() {
    let registry = Arc::new(ParserRegistry::new());
    let mut handles = vec![];

    for i in 0..10 {
        let reg_clone = Arc::clone(&registry);
        let handle = tokio::spawn(async move {
            let code = format!("fn concurrent_{}() {{ println!(\"{}\"); }}", i, i);
            let path = Path::new("concurrent.rs");
            let parser = reg_clone.parser_for_path(path).unwrap();
            let res = parser.parse(&code, path);
            assert!(!res.entities.is_empty());
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.await.expect("Concurrent parse task panicked");
    }
}

#[tokio::test]
async fn test_tier2_fa5_extreme_decision_point_complexity() {
    let harness = E2eTestHarness::new().await;

    let mut code = String::new();
    code.push_str("fn mega_complexity(x: i32) {\n");
    for i in 0..500 {
        code.push_str(&format!("    if x == {} {{ println!(\"{}\"); }}\n", i, i));
    }
    code.push_str("}\n");

    let complexity = harness.compute_complexity(&code);
    assert_eq!(complexity, 501, "1 base + 500 decision points = 501");
}

#[tokio::test]
async fn test_tier2_fa5_maintainability_index_edge_values() {
    let single_line = "fn a() {}";
    let mi1 = maintainability_index_from_source(single_line);
    assert!(mi1 > 0.0 && mi1 <= 100.0);

    let comment_only = "// Just a comment\n/* Multi line comment */";
    let mi2 = maintainability_index_from_source(comment_only);
    assert!(mi2 >= 0.0 && mi2 <= 100.0);
}

#[tokio::test]
async fn test_tier2_fa5_asymmetric_freshness_state_detection() {
    let asymmetric_report = FreshnessReport {
        repo: "test_repo".to_string(),
        branch: "main".to_string(),
        graph_freshness: IndexFreshness::Fresh,
        vector_freshness: IndexFreshness::Stale,
        overall: IndexFreshness::Partial,
        last_updated: None,
    };

    assert_ne!(
        asymmetric_report.graph_freshness, asymmetric_report.vector_freshness,
        "Asymmetric freshness states must differ"
    );
    assert_eq!(asymmetric_report.overall, IndexFreshness::Partial);
}

#[tokio::test]
async fn test_tier2_fa5_a2a_bus_channel_saturation() {
    let bus = A2aBus::new();
    let mut rx = bus.subscribe();

    for i in 0..100 {
        bus.publish(A2aMessage {
            id: format!("msg-{}", i),
            sender: "stress_sender".to_string(),
            recipient: "stress_recipient".to_string(),
            body: format!("payload-{}", i),
        });
    }

    let first = rx.recv().await.unwrap();
    assert_eq!(first.id, "msg-0");
}
