//! Live cross-project analyze checks against FalkorDB.
//!
//! Run:
//! ```bash
//! CORTEX_LIVE_CROSS_PROJECT=1 cargo test -p cortex-analyzer --test cross_project_live -- --nocapture --test-threads=1
//! ```

use cortex_analyzer::CrossProjectAnalyzer;
use cortex_core::CortexConfig;
use cortex_graph::GraphClient;
use std::path::PathBuf;

fn live_enabled() -> bool {
    matches!(
        std::env::var("CORTEX_LIVE_CROSS_PROJECT").ok().as_deref(),
        Some("1") | Some("true") | Some("yes")
    ) || std::env::var("CORTEX_TEST_GRAPH").ok().as_deref() == Some("1")
}

fn live_uri() -> String {
    std::env::var("CORTEX_TEST_GRAPH_URI").unwrap_or_else(|_| "falkor://127.0.0.1:6379".into())
}

fn codecortex_repo() -> String {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize codecortex root")
        .to_string_lossy()
        .into_owned()
}

fn live_config() -> CortexConfig {
    CortexConfig {
        falkordb_uri: live_uri(),
        falkordb_password: std::env::var("CORTEX_TEST_GRAPH_PASSWORD").unwrap_or_default(),
        ..Default::default()
    }
}

async fn connect_or_skip() -> Option<GraphClient> {
    if !live_enabled() {
        eprintln!("skip cross_project_live: set CORTEX_LIVE_CROSS_PROJECT=1");
        return None;
    }
    Some(
        GraphClient::connect(&live_config())
            .await
            .unwrap_or_else(|e| panic!("cannot connect to {}: {e}", live_uri())),
    )
}

#[tokio::test]
async fn compare_api_lists_public_functions_for_indexed_repo() {
    let Some(graph) = connect_or_skip().await else {
        return;
    };
    let repo = codecortex_repo();
    let missing = "/tmp/codecortex-not-indexed-repo";
    let cross = CrossProjectAnalyzer::new(graph);
    let cmp = cross
        .compare_api_surface(&repo, missing)
        .await
        .expect("compare_api_surface");

    assert!(
        !cmp.unique_to_a.is_empty(),
        "indexed repo must yield unique_to_a functions (visibility empty-string bug regressed); got empty unique_to_a. empty_reason={:?}",
        cmp.empty_reason
    );
    assert!(
        cmp.unique_to_b.is_empty(),
        "missing repo should have empty unique_to_b"
    );
    assert!(
        cmp.empty_reason
            .as_deref()
            .is_some_and(|r| r.contains("Repository B")),
        "expected empty_reason for missing repo B, got {:?}",
        cmp.empty_reason
    );
    eprintln!(
        "compare-api: unique_to_a={} shared={} score={:.4} reason={:?}",
        cmp.unique_to_a.len(),
        cmp.shared_functions.len(),
        cmp.similarity_score,
        cmp.empty_reason
    );
}

#[tokio::test]
async fn similar_and_shared_deps_are_honestly_empty_with_one_repo() {
    let Some(graph) = connect_or_skip().await else {
        return;
    };
    let raw = cortex_graph::CrossProjectQueryBuilder::all()
        .find_similar_across_repos(&graph, 1)
        .await
        .expect("raw find_similar_across_repos");
    eprintln!(
        "raw similar min_repos=1 rows={} sample={:?}",
        raw.len(),
        raw.first()
    );

    let cross = CrossProjectAnalyzer::new(graph);
    let similar = cross
        .find_similar_symbols(Some("parse"), 2)
        .await
        .expect("find_similar_symbols");
    assert!(
        similar.is_empty(),
        "with a single real repository_path in the graph, min_repos=2 must return empty"
    );

    let similar_one = cross
        .find_similar_symbols(Some("parse"), 1)
        .await
        .expect("find_similar_symbols min_repos=1");
    eprintln!(
        "similar min_repos=1 parse matches={} sample={:?}",
        similar_one.len(),
        similar_one.first().map(|m| &m.function_name)
    );
    assert!(
        !similar_one.is_empty(),
        "min_repos=1 should return function names containing 'parse' from the indexed repo; raw_rows={}",
        raw.len()
    );

    let deps = cross
        .find_shared_dependencies(None)
        .await
        .expect("find_shared_dependencies");
    assert!(
        deps.is_empty(),
        "shared-deps empty when only one repo and/or no IMPORTS edges"
    );
}
