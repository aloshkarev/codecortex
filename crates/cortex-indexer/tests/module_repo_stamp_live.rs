//! Module placeholders must carry `repository_path` like CallTargets.
//!
//! ```bash
//! CORTEX_LIVE_ANALYZE=1 cargo test -p cortex-indexer --test module_repo_stamp_live -- --test-threads=1
//! ```
//!
//! Missing FalkorDB is skip, not pass. Does **not** wipe the shared graph — uses a
//! unique temp repository_path and `delete_repository` on that key only.

use cortex_analyzer::Analyzer;
use cortex_core::CortexConfig;
use cortex_graph::GraphClient;
use cortex_indexer::Indexer;
use std::fs;
use tempfile::TempDir;

fn live_enabled() -> bool {
    matches!(
        std::env::var("CORTEX_LIVE_ANALYZE")
            .or_else(|_| std::env::var("CORTEX_LIVE_ARCHITECTURE"))
            .ok()
            .as_deref(),
        Some("1") | Some("true") | Some("yes")
    )
}

#[tokio::test]
async fn module_placeholders_stamp_repository_path_on_imports() {
    if !live_enabled() {
        eprintln!("skip: set CORTEX_LIVE_ANALYZE=1 (or CORTEX_LIVE_ARCHITECTURE=1)");
        return;
    }

    let dir = TempDir::new().expect("tempdir");
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"modstamp\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let src = root.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("lib.rs"),
        "use leftover_mod::NeverUsed;\nuse std::collections::HashMap;\npub fn touch() {}\n",
    )
    .unwrap();

    let cache_dir = root.join(".cortex-test-cache");
    fs::create_dir_all(&cache_dir).unwrap();
    let cfg = CortexConfig {
        falkordb_uri: std::env::var("CORTEX_TEST_GRAPH_URI")
            .unwrap_or_else(|_| "falkor://127.0.0.1:6379".to_string()),
        falkordb_password: std::env::var("CORTEX_TEST_GRAPH_PASSWORD").unwrap_or_default(),
        max_batch_size: 100,
        hash_cache_path: Some(cache_dir.join("hashes.db")),
        watched_paths: vec![],
        ..Default::default()
    };

    let client = match GraphClient::connect(&cfg).await {
        Ok(c) => c,
        Err(e) => {
            eprintln!("skip: FalkorDB unreachable: {e}");
            return;
        }
    };

    let repo = cortex_core::index_scope::normalize_root(root)
        .display()
        .to_string();
    let _ = client.delete_repository(&repo).await;

    let indexer = Indexer::from_cortex_config(client.clone(), &cfg).expect("indexer");
    indexer
        .index_path_with_options(root, true)
        .await
        .expect("index fixture");

    let rows = client
        .query_with_params(
            "MATCH (m:Module {repository_path: $repo})
             RETURN m.name AS name, m.id AS id
             LIMIT 50",
            vec![("repo", repo.clone())],
        )
        .await
        .expect("MATCH Module by repository_path");
    assert!(
        !rows.is_empty(),
        "expected Module placeholders with repository_path={repo}, got {rows:?}"
    );
    let names: Vec<String> = rows
        .iter()
        .filter_map(|r| r.get("name").and_then(|v| v.as_str()).map(str::to_string))
        .collect();
    assert!(
        names
            .iter()
            .any(|n| n.contains("leftover_mod") || n.contains("std::collections")),
        "import targets missing from scoped Module match: {names:?}"
    );

    let analyzer = Analyzer::new(client.clone()).with_repository_scope(repo.clone(), None);
    let importers = analyzer
        .find_importers("leftover_mod")
        .await
        .expect("find_importers");
    assert!(
        !importers.is_empty(),
        "scoped find_importers must see File-IMPORTS leftover_mod, got {importers:?}"
    );
    let unused = analyzer.unused_imports().await.expect("unused_imports");
    assert!(
        unused.iter().any(|row| {
            row.get("import")
                .and_then(|v| v.as_str())
                .is_some_and(|s| s.contains("leftover_mod"))
        }),
        "scoped unused_imports must see File-IMPORTS leftover_mod, got {unused:?}"
    );

    let _ = client.delete_repository(&repo).await;
}
