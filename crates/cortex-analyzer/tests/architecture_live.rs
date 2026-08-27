//! Live architecture metrics against the **already-indexed codecortex project** in FalkorDB.
//!
//! This is not a unit mock and not a CLI smoke print: it loads `ProjectAnalysisContext`
//! from the real graph and asserts quantitative properties of Martin metrics / MI / cycles.
//!
//! Prerequisites:
//! - FalkorDB reachable (`CORTEX_TEST_GRAPH_URI`, default `falkor://127.0.0.1:6379`)
//! - codecortex monorepo indexed under its absolute `repository_path` on branch `main`
//!
//! Run:
//! ```bash
//! CORTEX_LIVE_ARCHITECTURE=1 cargo test -p cortex-analyzer --test architecture_live -- --nocapture --test-threads=1
//! ```

use cortex_analyzer::{ArchitectureAnalyzer, ProjectAnalysisContext};
use cortex_core::CortexConfig;
use cortex_graph::GraphClient;
use std::path::{Path, PathBuf};
use std::time::Duration;

fn live_enabled() -> bool {
    matches!(
        std::env::var("CORTEX_LIVE_ARCHITECTURE").ok().as_deref(),
        Some("1") | Some("true") | Some("yes")
    ) || std::env::var("CORTEX_TEST_GRAPH").ok().as_deref() == Some("1")
}

fn live_uri() -> String {
    std::env::var("CORTEX_TEST_GRAPH_URI").unwrap_or_else(|_| "falkor://127.0.0.1:6379".into())
}

fn codecortex_repo_root() -> PathBuf {
    // crates/cortex-analyzer/tests -> repo root
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("canonicalize codecortex repo root")
}

fn graph_repository_path(root: &Path) -> String {
    cortex_core::graph_repository_path_for_index(root, None)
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
        eprintln!(
            "skip architecture_live: set CORTEX_LIVE_ARCHITECTURE=1 (or CORTEX_TEST_GRAPH=1) to run"
        );
        return None;
    }
    match GraphClient::connect(&live_config()).await {
        Ok(c) => Some(c),
        Err(e) => {
            panic!(
                "CORTEX_LIVE_ARCHITECTURE=1 but cannot connect to {}: {e}",
                live_uri()
            );
        }
    }
}

async fn require_indexed_repo(client: &GraphClient, repo: &str, branch: &str) {
    let cypher = "MATCH (f:Function)
         WHERE f.repository_path = $repo AND f.branch = $branch
         RETURN count(f) AS c";
    let rows = client
        .query_with_params(
            cypher,
            vec![("repo", repo.to_string()), ("branch", branch.to_string())],
        )
        .await
        .expect("count Function nodes for repo");
    let count = rows
        .first()
        .and_then(|r| r.get("c"))
        .and_then(|v| v.as_u64().or_else(|| v.as_i64().map(|n| n as u64)))
        .unwrap_or(0);
    assert!(
        count >= 100,
        "expected codecortex to be indexed (≥100 Function nodes on branch={branch}); got {count}. \
         Run: cortex index --project {repo}"
    );
    eprintln!("live index: repo={repo} branch={branch} functions={count}");
}

async fn build_context(client: GraphClient, repo: &str, branch: &str) -> ProjectAnalysisContext {
    ProjectAnalysisContext::build(client, repo.to_string(), Some(branch.to_string()))
        .await
        .expect("ProjectAnalysisContext::build from live graph")
}

#[tokio::test]
async fn live_codecortex_architecture_metrics_are_non_zero() {
    let Some(client) = connect_or_skip().await else {
        return;
    };

    let root = codecortex_repo_root();
    let repo = graph_repository_path(&root);
    let branch = "main";
    require_indexed_repo(&client, &repo, branch).await;

    // Full project: top_n=0, budget_tokens=0 → no module-row cap.
    let report = tokio::time::timeout(Duration::from_secs(180), async {
        let ctx = build_context(client, &repo, branch).await;
        ArchitectureAnalyzer::from_context(ctx).analyze(&[], 0, 0)
    })
    .await
    .expect("architecture analyze timed out (>180s) — likely hung cycle/query path");

    eprintln!(
        "full-project summary: modules={} mean_D={:.3} mean_I={:.3} mean_A={:.3} mean_MI={:?} cycles={} pain={} main={} warnings={:?}",
        report.summary.module_count,
        report.summary.mean_distance,
        report.summary.mean_instability,
        report.summary.mean_abstractness,
        report.summary.mean_maintainability_index,
        report.summary.cycle_count,
        report.summary.zone_of_pain_count,
        report.summary.main_sequence_count,
        report.warnings.iter().take(4).collect::<Vec<_>>(),
    );

    assert!(
        report.summary.module_count >= 50,
        "full-project budget should retain most monorepo modules, got {}",
        report.summary.module_count
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.contains("Full-project budget") || w.contains("all")),
        "expected full-project budget warning, got {:?}",
        report.warnings
    );
    assert!(
        !report
            .warnings
            .iter()
            .any(|w| w.contains("Module rows capped")),
        "full project must not cap module rows: {:?}",
        report.warnings
    );

    let coupled = report.modules.iter().filter(|m| m.ca + m.ce > 0).count();
    assert!(
        coupled >= 3,
        "expected ≥3 modules with Ca+Ce>0 from call-derived deps; coupled={coupled}, sample={:?}",
        report
            .modules
            .iter()
            .take(8)
            .map(|m| (&m.module, m.ca, m.ce))
            .collect::<Vec<_>>()
    );

    let with_types = report.modules.iter().filter(|m| m.type_count > 0).count();
    assert!(
        with_types >= 1,
        "expected type definitions loaded (PascalCase kind fix); type modules=0"
    );

    let with_mi = report
        .modules
        .iter()
        .filter(|m| m.maintainability_index.is_some())
        .count();
    assert!(
        with_mi >= 1,
        "expected at least one readable MI sample under repo root {}",
        root.display()
    );

    // Distance is |A+I-1|; must be finite and in [0, 1] for each module.
    for m in &report.modules {
        assert!(
            m.distance.is_finite() && (0.0..=1.0 + f64::EPSILON).contains(&m.distance),
            "invalid distance for {}: {}",
            m.module,
            m.distance
        );
        assert!(
            m.instability.is_finite() && (0.0..=1.0 + f64::EPSILON).contains(&m.instability),
            "invalid instability for {}: {}",
            m.module,
            m.instability
        );
        assert!(
            m.abstractness.is_finite() && (0.0..=1.0 + f64::EPSILON).contains(&m.abstractness),
            "invalid abstractness for {}: {}",
            m.module,
            m.abstractness
        );
    }

    assert!(
        report.system_coupling_score.is_finite(),
        "system_coupling_score not finite"
    );

    // Empty-index diagnostics must not appear when the graph is populated.
    let empty_diag = report
        .warnings
        .iter()
        .any(|w| w.contains("functions=0") || w.contains("No modules discovered"));
    assert!(
        !empty_diag,
        "unexpected empty-index diagnostic on populated graph: {:?}",
        report.warnings
    );
}

#[tokio::test]
async fn live_codecortex_analyzer_crate_path_filter() {
    let Some(client) = connect_or_skip().await else {
        return;
    };

    let root = codecortex_repo_root();
    let repo = graph_repository_path(&root);
    let branch = "main";
    require_indexed_repo(&client, &repo, branch).await;

    let include = vec!["crates/cortex-analyzer".to_string()];
    let report = tokio::time::timeout(Duration::from_secs(120), async {
        let ctx = build_context(client, &repo, branch).await;
        ArchitectureAnalyzer::from_context(ctx).analyze(&include, 30, 8_000)
    })
    .await
    .expect("path-scoped architecture timed out");

    eprintln!(
        "path-scoped summary: modules={} mean_D={:.3} mean_I={:.3} mean_A={:.3} MI={:?}",
        report.summary.module_count,
        report.summary.mean_distance,
        report.summary.mean_instability,
        report.summary.mean_abstractness,
        report.summary.mean_maintainability_index
    );
    for m in report.modules.iter().take(12) {
        eprintln!(
            "  {} ca={} ce={} I={:.2} A={:.2} D={:.2} types={} MI={:?}",
            m.module,
            m.ca,
            m.ce,
            m.instability,
            m.abstractness,
            m.distance,
            m.type_count,
            m.maintainability_index
        );
    }

    assert!(
        report.summary.module_count >= 2,
        "crates/cortex-analyzer should yield ≥2 path modules, got {}",
        report.summary.module_count
    );

    for m in &report.modules {
        assert!(
            m.module.contains("cortex-analyzer"),
            "path filter leaked module outside crate: {}",
            m.module
        );
    }

    // Cross-module call graph inside the analyzer crate is dense in the live index.
    let coupled = report.modules.iter().any(|m| m.ca + m.ce > 0);
    assert!(
        coupled,
        "expected call-derived Ca/Ce inside crates/cortex-analyzer; modules={:?}",
        report
            .modules
            .iter()
            .map(|m| (m.module.as_str(), m.ca, m.ce))
            .collect::<Vec<_>>()
    );

    // Structs/traits are indexed under this crate (architecture / coupling modules).
    let type_total: usize = report.modules.iter().map(|m| m.type_count).sum();
    assert!(
        type_total >= 5,
        "expected multiple type defs under cortex-analyzer, type_total={type_total}"
    );

    // At least one zone classification should be present (not all zero modules).
    let zones = report.summary.zone_of_pain_count
        + report.summary.zone_of_uselessness_count
        + report.summary.main_sequence_count;
    assert_eq!(
        zones, report.summary.module_count,
        "zone counts must partition modules"
    );

    // Source files under the workspace are readable → MI should populate for crate modules.
    assert!(
        report
            .modules
            .iter()
            .any(|m| m.maintainability_index.is_some()),
        "MI null for all modules; check path normalize + source readability"
    );
}

#[tokio::test]
async fn live_codecortex_cli_architecture_json() {
    // End-to-end: release/debug cortex-cli against the same live graph + project.
    if !live_enabled() {
        eprintln!("skip cli e2e: CORTEX_LIVE_ARCHITECTURE not set");
        return;
    }

    let root = codecortex_repo_root();
    let bin = root.join("target/release/cortex-cli");
    let bin = if bin.exists() {
        bin
    } else {
        let debug = root.join("target/debug/cortex-cli");
        if debug.exists() {
            debug
        } else {
            panic!(
                "no cortex-cli binary at target/{{release,debug}}/cortex-cli; \
                 build with: cargo build -p cortex-cli --release"
            );
        }
    };

    let output = std::process::Command::new(&bin)
        .current_dir(&root)
        .args([
            "analyze",
            "architecture",
            "crates/cortex-analyzer",
            "--project",
            root.to_str().expect("utf8 path"),
            "--format",
            "json",
            "--top-n",
            "15",
        ])
        .output()
        .expect("spawn cortex-cli");

    let stderr = String::from_utf8_lossy(&output.stderr);
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success(),
        "cortex-cli architecture failed status={:?}\nstderr={stderr}\nstdout_head={}",
        output.status,
        &stdout.chars().take(500).collect::<String>()
    );

    let v: serde_json::Value =
        serde_json::from_str(&stdout).expect("architecture CLI stdout must be JSON");

    let module_count = v
        .pointer("/summary/module_count")
        .and_then(|x| x.as_u64())
        .unwrap_or(0);
    assert!(
        module_count >= 2,
        "CLI summary.module_count={module_count}, json={v}"
    );

    let modules = v
        .get("modules")
        .and_then(|m| m.as_array())
        .cloned()
        .unwrap_or_default();
    assert!(!modules.is_empty(), "CLI modules[] empty");

    let any_coupled = modules.iter().any(|m| {
        let ca = m.get("ca").and_then(|x| x.as_u64()).unwrap_or(0);
        let ce = m.get("ce").and_then(|x| x.as_u64()).unwrap_or(0);
        ca + ce > 0
    });
    assert!(any_coupled, "CLI modules have no Ca/Ce>0: {modules:?}");

    let mean_d = v
        .pointer("/summary/mean_distance")
        .and_then(|x| x.as_f64())
        .unwrap_or(f64::NAN);
    assert!(
        mean_d.is_finite() && mean_d >= 0.0,
        "CLI mean_distance invalid: {mean_d}"
    );

    eprintln!(
        "CLI e2e OK: module_count={module_count} mean_distance={mean_d:.3} modules={}",
        modules.len()
    );
}

#[tokio::test]
async fn live_codecortex_call_path_edges_from_graph() {
    let Some(client) = connect_or_skip().await else {
        return;
    };
    let root = codecortex_repo_root();
    let repo = graph_repository_path(&root);
    let branch = "main";
    require_indexed_repo(&client, &repo, branch).await;

    let cypher = "MATCH (caller:CodeNode)-[:CALLS]->(callee:CodeNode)
         WHERE caller.repository_path = $repo
           AND callee.repository_path = $repo
           AND caller.branch = $branch
           AND callee.branch = $branch
           AND (caller:Function OR caller:Method)
           AND (callee:Function OR callee:Method)
         RETURN caller.name AS caller_name, callee.name AS callee_name,
                caller.path AS from_path, callee.path AS to_path";
    let rows = client
        .query_with_params(
            cypher,
            vec![("repo", repo.clone()), ("branch", branch.to_string())],
        )
        .await
        .expect("query_calls");
    eprintln!(
        "raw CALLS rows={} sample_keys={:?} sample={:?}",
        rows.len(),
        rows.first()
            .and_then(|r| r.as_object().map(|o| o.keys().cloned().collect::<Vec<_>>())),
        rows.first()
    );

    let ctx = build_context(client, &repo, branch).await;
    let sym = ctx.symbols();
    eprintln!(
        "index functions={} types={} callers={} call_path_edges={} module_deps={}",
        sym.all_functions.len(),
        sym.type_definitions.len(),
        sym.callers.len(),
        sym.call_path_edges.len(),
        sym.module_dependencies.len()
    );
    assert!(
        rows.len() >= 10,
        "GraphClient CALLS query returned {} rows (expected cross-module CALLS)",
        rows.len()
    );
    assert!(
        !sym.call_path_edges.is_empty() || !sym.module_dependencies.is_empty(),
        "ProjectSymbolIndex dropped CALLS path edges: raw_rows={} call_path_edges={} module_deps={}",
        rows.len(),
        sym.call_path_edges.len(),
        sym.module_dependencies.len()
    );
}
