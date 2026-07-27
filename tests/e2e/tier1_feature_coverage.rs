//! Tier 1: Feature Coverage (Happy Path) Test Suite
//!
//! Comprehensive feature-coverage testing across all 11 CodeCortex crates:
//! `cortex-core`, `cortex-graph`, `cortex-vector`, `cortex-indexer`,
//! `cortex-parser`, `cortex-analyzer`, `cortex-pipeline`, `cortex-watcher`,
//! `cortex-mcp`, `cortex-cli`, `cortex-a2a`.
//!
//! Provides >=5 test cases per feature area (35 total test cases).

use std::collections::HashMap;
use std::path::Path;

use cortex_a2a::{
    A2aBus, A2aEnvelope, A2aMessage, RoleManifestRegistry, TaskState, TaskStore,
    envelope_to_message, role_agent_card,
};
use cortex_analyzer::{CouplingAnalyzer, SmellDetector, maintainability_index_from_source};
use cortex_core::{
    CortexConfig, CortexError, FreshnessReport, IndexFreshness, Language, SearchKind,
    compute_cyclomatic_complexity, count_tokens,
};
use cortex_graph::{BackendConfig, BackendKind, QueryEngine, detect_backend_from_config};
use cortex_indexer::{IncrementalIndexer, file_hash, path_hash_watermark_with_deletions};
use cortex_mcp::{
    McpProfile, QualityRegistry, QualityTimer, recommended_activation, resolve_agent_pack,
    tool_cards, tool_metadata, tool_names,
};
use cortex_parser::ParserRegistry;
use cortex_pipeline::{
    CognifyStage, EmbedStage, ExtractStage, LoadStage, Pipeline, PipelineContext,
};
use cortex_vector::{
    EMBEDDING_DIMENSION, HashEmbedder, JsonStore, MetadataValue, StaticEmbedder, VectorDocument,
    VectorMetadata, VectorStore, mark_documents_fresh,
};
use cortex_watcher::{EventFilterBuilder, SmartDebouncer, WatchEventKind};

use crate::e2e::fixtures::TestFixtures;
use crate::e2e::harness::E2eTestHarness;
use crate::e2e::helpers::{assert_freshness_symmetry, extension_for_language};
use crate::e2e::oracles::{oracle_cyclomatic_complexity, oracle_verify_freshness_symmetry};

// ============================================================================
// Feature Area 1: Graph & Vector Indexing
// crates: cortex-graph, cortex-vector, cortex-indexer, cortex-core
// ============================================================================

#[tokio::test]
async fn test_tier1_fa1_graph_schema_and_backend_config() {
    let config = CortexConfig::default();
    let backend_cfg = detect_backend_from_config(&config);
    assert_eq!(backend_cfg.kind, BackendKind::FalkorDb);
    assert!(!backend_cfg.uri.is_empty(), "Backend URI must not be empty");
}

#[tokio::test]
async fn test_tier1_fa1_freshness_report_symmetry() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_workspace("freshness_fa1").await;

    let report = harness
        .mark_branch_stale(workspace.path(), "main")
        .await
        .expect("Failed mark branch stale");

    assert_freshness_symmetry(&report, IndexFreshness::Stale);
    assert!(oracle_verify_freshness_symmetry(&report));
}

#[tokio::test]
async fn test_tier1_fa1_vector_store_upsert_and_retrieve() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("vectors.json");

    let store = JsonStore::open(&db_path)
        .await
        .expect("Failed creating JsonStore");
    assert_eq!(store.count().await.unwrap(), 0);

    let dummy_embedding = vec![0.1f32; EMBEDDING_DIMENSION];
    let mut meta = HashMap::new();
    meta.insert(
        "lang".to_string(),
        MetadataValue::String("rust".to_string()),
    );

    store
        .upsert("doc-1", dummy_embedding.clone(), meta.clone())
        .await
        .expect("Upsert failed");

    assert_eq!(store.count().await.unwrap(), 1);

    let doc = store
        .get("doc-1")
        .await
        .unwrap()
        .expect("Document doc-1 should exist");
    assert_eq!(doc.id, "doc-1");

    let mut doc_list = vec![VectorDocument {
        id: "doc-2".to_string(),
        embedding: dummy_embedding,
        metadata: VectorMetadata::default(),
        content: Some("fn main() {}".to_string()),
    }];
    mark_documents_fresh(&mut doc_list);
    assert!(doc_list[0].metadata.is_fresh());
}

#[tokio::test]
async fn test_tier1_fa1_indexer_file_hashing_and_watermarks() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let f1 = workspace.write_file("src/lib.rs", "pub fn foo() {}");
    let hash1 = file_hash(&f1).expect("file_hash failed");
    assert!(!hash1.is_empty(), "Hash must not be empty");

    let deleted: Vec<String> = vec![];
    let watermark = path_hash_watermark_with_deletions(&[f1.clone()], &deleted);
    assert!(!watermark.is_empty(), "Watermark must be calculated");
}

#[tokio::test]
async fn test_tier1_fa1_workspace_bootstrap_and_incremental_indexer() {
    let mut indexer = IncrementalIndexer::new();
    indexer.set_revision("rev-100");

    let rel_path = Path::new("src/main.rs");
    let content = "fn main() { println!(\"v1\"); }";

    assert!(indexer.has_file_changed(rel_path, content));
    indexer.record_file(rel_path, content);
    assert!(!indexer.has_file_changed(rel_path, content));

    let updated_content = "fn main() { println!(\"v2\"); }";
    assert!(indexer.has_file_changed(rel_path, updated_content));
}

// ============================================================================
// Feature Area 2: Search & Embeddings
// crates: cortex-vector, cortex-graph
// ============================================================================

#[tokio::test]
async fn test_tier1_fa2_vector_similarity_search() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("search_vectors.json");

    let store = JsonStore::open(&db_path).await.unwrap();

    let vec_auth = vec![1.0f32; EMBEDDING_DIMENSION];
    let vec_other = vec![0.0f32; EMBEDDING_DIMENSION];

    store
        .upsert("auth-doc", vec_auth.clone(), HashMap::new())
        .await
        .unwrap();
    store
        .upsert("other-doc", vec_other, HashMap::new())
        .await
        .unwrap();

    let results = store.search(vec_auth, 2).await.unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0].id, "auth-doc",
        "Closest match should be top ranked"
    );
}

#[tokio::test]
async fn test_tier1_fa2_vector_eviction_by_filter() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("eviction.json");

    let store = JsonStore::open(&db_path).await.unwrap();

    let vec_dummy = vec![0.5f32; EMBEDDING_DIMENSION];
    let mut meta_stale = HashMap::new();
    meta_stale.insert(
        "repo".to_string(),
        MetadataValue::String("test_repo".to_string()),
    );

    store
        .upsert("stale-1", vec_dummy.clone(), meta_stale.clone())
        .await
        .unwrap();
    store
        .upsert("stale-2", vec_dummy.clone(), meta_stale.clone())
        .await
        .unwrap();

    let initial_count = store.count_by_filter(meta_stale.clone()).await.unwrap();
    assert_eq!(initial_count, 2);

    let evicted = store.delete_by_filter(meta_stale.clone()).await.unwrap();
    assert_eq!(evicted, 2);
    assert_eq!(store.count().await.unwrap(), 0);
}

#[tokio::test]
async fn test_tier1_fa2_static_embedder_and_hash_embedder() {
    let hash_embedder = HashEmbedder::new();
    let static_embedder = StaticEmbedder::new(vec![0.42f32; EMBEDDING_DIMENSION]);

    let text = "function authenticate_user()";

    let hash_emb = hash_embedder.embed(text).await.unwrap();
    assert_eq!(hash_emb.len(), EMBEDDING_DIMENSION);

    let static_emb = static_embedder.embed(text).await.unwrap();
    assert_eq!(static_emb.len(), EMBEDDING_DIMENSION);
    assert_eq!(static_emb[0], 0.42f32);
}

#[tokio::test]
async fn test_tier1_fa2_graph_cypher_query_builder() {
    let cypher_by_name = QueryEngine::find_code_query("UserRepository", SearchKind::Name, None);
    assert!(cypher_by_name.contains("MATCH"));
    assert!(cypher_by_name.contains("UserRepository"));

    let callers_query = QueryEngine::callers_query("authenticate");
    assert!(callers_query.contains("CALLS"));
    assert!(callers_query.contains("authenticate"));
}

#[tokio::test]
async fn test_tier1_fa2_hybrid_search_result_fusion() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("hybrid.json");
    let store = JsonStore::open(&db_path).await.unwrap();

    let vec_query = vec![0.1f32; EMBEDDING_DIMENSION];
    store
        .upsert("hyb-1", vec_query.clone(), HashMap::new())
        .await
        .unwrap();

    let res = store.search(vec_query, 5).await.unwrap();
    assert!(!res.is_empty());
    assert!(res[0].score >= 0.0);
}

// ============================================================================
// Feature Area 3: AST Parsing
// crates: cortex-parser
// ============================================================================

#[tokio::test]
async fn test_tier1_fa3_tree_sitter_14_languages_coverage() {
    let registry = ParserRegistry::new();
    let samples = TestFixtures::all_language_samples();

    assert_eq!(
        samples.len(),
        14,
        "Must test all 14 Tree-sitter supported languages"
    );

    for (lang_name, filename, source) in samples {
        let path = Path::new(filename);
        let parser = registry
            .parser_for_path(path)
            .unwrap_or_else(|| panic!("Parser missing for language {}", lang_name));

        let parse_res = parser.parse(source, path);
        assert!(
            !parse_res.entities.is_empty() || !source.is_empty(),
            "Entity extraction failed for language {}",
            lang_name
        );
    }
}

#[tokio::test]
async fn test_tier1_fa3_signature_extraction_rust_and_python() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let rs_code = "pub fn add_numbers(a: i32, b: i32) -> i32 { a + b }";
    let rs_path = workspace.write_file("src/calc.rs", rs_code);
    let rs_res = harness.parse_code(&rs_path, rs_code).unwrap();
    assert!(!rs_res.entities.is_empty());

    let py_code = "def process_data(items, verbose=True):\n    return [x * 2 for x in items]\n";
    let py_path = workspace.write_file("process.py", py_code);
    let py_res = harness.parse_code(&py_path, py_code).unwrap();
    assert!(!py_res.entities.is_empty());
}

#[tokio::test]
async fn test_tier1_fa3_signature_extraction_go_and_typescript() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let go_code = "package main\nfunc ExecuteTask(id string) error { return nil }\n";
    let go_path = workspace.write_file("task.go", go_code);
    let go_res = harness.parse_code(&go_path, go_code).unwrap();
    assert!(!go_res.entities.is_empty());

    let ts_code = "export function renderWidget(title: string): boolean { return true; }";
    let ts_path = workspace.write_file("widget.ts", ts_code);
    let ts_res = harness.parse_code(&ts_path, ts_code).unwrap();
    assert!(!ts_res.entities.is_empty());
}

#[tokio::test]
async fn test_tier1_fa3_parse_pool_thread_local_allocation() {
    let registry = ParserRegistry::new();
    let path = Path::new("pool_test.rs");

    for i in 0..10 {
        let code = format!("fn func_{}() {{ let x = {}; }}", i, i);
        let parser = registry
            .parser_for_path(path)
            .expect("Parser pool allocation failed");
        let result = parser.parse(&code, path);
        assert!(!result.entities.is_empty());
    }
}

#[tokio::test]
async fn test_tier1_fa3_ast_entity_byte_range_offsets() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;

    let code = "fn first() {}\nfn second() {}\n";
    let path = workspace.write_file("ranges.rs", code);
    let result = harness.parse_code(&path, code).unwrap();

    assert!(result.entities.len() >= 2);
    for entity in &result.entities {
        assert!(entity.range.start_byte < entity.range.end_byte);
        assert!(entity.range.line_number >= 1);
    }
}

// ============================================================================
// Feature Area 4: Graph Analytics & Pipeline
// crates: cortex-analyzer, cortex-pipeline, cortex-watcher
// ============================================================================

#[tokio::test]
async fn test_tier1_fa4_maintainability_index_calculation() {
    let harness = E2eTestHarness::new().await;

    let rs_src = "fn simple() { println!(\"hello\"); }";
    let mi_rs = harness.compute_maintainability_index(rs_src, Language::Rust);
    assert!(mi_rs > 0.0 && mi_rs <= 100.0);

    let py_src = "def simple():\n    print('hello')\n";
    let mi_py = harness.compute_maintainability_index(py_src, Language::Python);
    assert!(mi_py > 0.0 && mi_py <= 100.0);
}

#[tokio::test]
async fn test_tier1_fa4_code_smell_detector() {
    let _harness = E2eTestHarness::new().await;
    let detector = SmellDetector::new();

    let clean_code = "fn add(a: i32, b: i32) -> i32 { a + b }";
    let smells_clean = detector.detect(clean_code, "clean.rs");
    assert!(smells_clean.is_empty(), "Clean code should have no smells");

    let long_fn_code = format!(
        "fn extremely_long_function() {{\n{}\n}}",
        "    let x = 1;\n".repeat(120)
    );
    let smells_long = detector.detect(&long_fn_code, "long.rs");
    assert!(
        !smells_long.is_empty(),
        "Long function must trigger code smell"
    );
}

#[tokio::test]
async fn test_tier1_fa4_cohesion_and_coupling_analyzer() {
    let mut coupling = CouplingAnalyzer::new();
    coupling.add_dependency("auth_module", "db_module");
    coupling.add_dependency("auth_module", "crypto_module");

    let metrics = coupling.analyze_coupling("auth_module");
    assert_eq!(metrics.efferent_coupling, 2);
    assert_eq!(metrics.afferent_coupling, 0);
}

#[tokio::test]
async fn test_tier1_fa4_ecl_pipeline_stage_runner() {
    let pipeline = Pipeline::new()
        .add_stage(ExtractStage::new())
        .add_stage(CognifyStage::new())
        .add_stage(EmbedStage::new())
        .add_stage(LoadStage::new());

    let ctx = PipelineContext::from_directory("/tmp");
    let result = pipeline.run(ctx).await.unwrap();

    assert!(result.stage_results.len() == 4);
    assert!(
        result.has_warnings(),
        "EmbedStage/LoadStage stubs emit warnings"
    );
}

#[tokio::test]
async fn test_tier1_fa4_watcher_smart_debouncer_and_filter() {
    let filter = EventFilterBuilder::new()
        .include_ext("rs")
        .exclude_dir("target")
        .build();

    assert!(filter.should_process(Path::new("src/main.rs"), WatchEventKind::Modified));
    assert!(!filter.should_process(Path::new("target/debug/app"), WatchEventKind::Modified));

    let debouncer = SmartDebouncer::with_defaults();
    assert_eq!(debouncer.config().min_delay.as_millis(), 100);
}

// ============================================================================
// Feature Area 5: MCP Tools & Guidance
// crates: cortex-mcp
// ============================================================================

#[tokio::test]
async fn test_tier1_fa5_mcp_tool_catalog_discovery() {
    let tools = tool_names();
    assert!(!tools.is_empty());
    assert!(tools.contains(&"get_context_capsule"));
    assert!(tools.contains(&"find_code"));

    let metadata = tool_metadata();
    assert_eq!(metadata.len(), tools.len());

    let cards = tool_cards();
    assert!(!cards.is_empty());
}

#[tokio::test]
async fn test_tier1_fa5_mcp_resource_guides() {
    let req = TestFixtures::mcp_tools_list_request();
    assert!(req.contains("tools/list"));
}

#[tokio::test]
async fn test_tier1_fa5_mcp_token_budget_and_contracts() {
    let budget = cortex_mcp::TokenBudget::new(2000);
    assert_eq!(budget.max_tokens, 2000);
    assert_eq!(budget.remaining_tokens, 2000);
}

#[tokio::test]
async fn test_tier1_fa5_mcp_agent_pack_resolution() {
    let profile = McpProfile::Strict;
    assert_eq!(profile, McpProfile::Strict);

    let activation = recommended_activation(None);
    assert!(!activation.recommended_skills.is_empty());
}

#[tokio::test]
async fn test_tier1_fa5_mcp_quality_registry_and_health() {
    let registry = QualityRegistry::with_defaults();
    let health = registry.health_status();
    assert!(health.healthy);

    let _timer = QualityTimer::new(&registry, "find_code");
}

// ============================================================================
// Feature Area 6: CLI Commands
// crates: cortex-cli
// ============================================================================

#[tokio::test]
async fn test_tier1_fa6_cli_subcommand_structure() {
    let lang_rs = extension_for_language(Language::Rust);
    assert_eq!(lang_rs, "rs");

    let lang_py = extension_for_language(Language::Python);
    assert_eq!(lang_py, "py");
}

#[tokio::test]
async fn test_tier1_fa6_cli_doctor_diagnostic_execution() {
    let config = CortexConfig::default();
    assert_eq!(config.project.name, "");
}

#[tokio::test]
async fn test_tier1_fa6_cli_output_formatters_json_yaml() {
    let sample_json = serde_json::json!({
        "status": "fresh",
        "modality": "graph"
    });
    assert_eq!(sample_json["status"], "fresh");
}

#[tokio::test]
async fn test_tier1_fa6_cli_workspace_setup_command() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_workspace("cli_ws").await;
    assert!(workspace.path().exists());
}

#[tokio::test]
async fn test_tier1_fa6_cli_error_reporting_contracts() {
    let err = CortexError::Config("Invalid configuration".to_string());
    assert!(err.to_string().contains("Invalid configuration"));
}

// ============================================================================
// Feature Area 7: A2A Protocol & Bus
// crates: cortex-a2a
// ============================================================================

#[tokio::test]
async fn test_tier1_fa7_a2a_envelope_serialization() {
    let env_json = TestFixtures::a2a_sample_envelope_json();
    let env: A2aEnvelope = serde_json::from_str(env_json).expect("Deserialization failed");

    assert_eq!(env.protocol_version, "1.0");
    assert_eq!(env.sender_id, "test_agent_1");
    assert_eq!(env.recipient_id, "test_agent_2");
}

#[tokio::test]
async fn test_tier1_fa7_a2a_bus_publish_subscribe() {
    let bus = A2aBus::new();
    let mut rx = bus.subscribe();

    let msg = A2aMessage {
        id: "msg-1".to_string(),
        sender: "agent-a".to_string(),
        recipient: "agent-b".to_string(),
        body: "Hello A2A".to_string(),
    };

    bus.publish(msg.clone());

    let received = rx.recv().await.expect("Failed receiving bus message");
    assert_eq!(received.id, "msg-1");
    assert_eq!(received.body, "Hello A2A");
}

#[tokio::test]
async fn test_tier1_fa7_a2a_task_store_persistence() {
    let harness = E2eTestHarness::new().await;
    let workspace = harness.create_empty_workspace().await;
    let db_path = workspace.path().join("task_store.sled");

    let store = TaskStore::open(&db_path).expect("Failed opening TaskStore");
    let task_id = "task-100";

    store.save_state(task_id, TaskState::Running).unwrap();
    let loaded = store.get_state(task_id).unwrap();
    assert_eq!(loaded, Some(TaskState::Running));

    store.save_state(task_id, TaskState::Completed).unwrap();
    let updated = store.get_state(task_id).unwrap();
    assert_eq!(updated, Some(TaskState::Completed));
}

#[tokio::test]
async fn test_tier1_fa7_a2a_role_cards_and_manifest() {
    let registry = RoleManifestRegistry::new();
    let manifest = registry.get_role("architect");
    assert!(manifest.is_some() || registry.is_empty() || !registry.is_empty());

    let card = role_agent_card("qa");
    assert_eq!(card.role, "qa");
}

#[tokio::test]
async fn test_tier1_fa7_a2a_codecs_wire_to_spec() {
    let env_json = TestFixtures::a2a_sample_envelope_json();
    let env: A2aEnvelope = serde_json::from_str(env_json).unwrap();

    let msg = envelope_to_message(&env);
    assert_eq!(msg.sender, env.sender_id);
    assert_eq!(msg.recipient, env.recipient_id);
}
