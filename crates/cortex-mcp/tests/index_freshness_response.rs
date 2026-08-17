//! Contract tests for index_status / explain_index_freshness modality split.

use cortex_mcp::intelligence::{
    FreshnessModality, flattened_repair_commands, freshness_meaning, modality_freshness_snapshot,
    modality_freshness_snapshot_with_jobs, overall_meaning, published_parse_completeness,
    repair_commands_for_modalities,
};

#[test]
fn graph_fresh_vector_unknown_reports_partial_overall() {
    let snapshot = modality_freshness_snapshot("fresh", "unknown", "/repo");
    assert_eq!(snapshot.graph, "fresh");
    assert_eq!(snapshot.vector, "unknown");
    assert_eq!(snapshot.overall, "partial");
}

#[test]
fn unknown_overall_meaning_matches_devplan() {
    let meaning = freshness_meaning("unknown", FreshnessModality::Overall);
    assert!(meaning.contains("not registered or backend unavailable"));
    assert!(!meaning.to_ascii_lowercase().contains("could not prove"));
}

#[test]
fn fresh_graph_unknown_vector_overall_meaning_does_not_question_graph() {
    let snapshot = modality_freshness_snapshot("fresh", "unknown", "/repo");
    let meaning = overall_meaning(&snapshot);
    assert!(meaning.contains("Graph index is fresh"));
    assert!(!meaning.to_ascii_lowercase().contains("could not prove"));
}

#[test]
fn warming_overall_when_graph_jobs_active() {
    let snapshot = modality_freshness_snapshot_with_jobs("fresh", "fresh", "/repo", true);
    assert_eq!(snapshot.graph, "warming");
    assert_eq!(snapshot.overall, "warming");
}

#[test]
fn stale_graph_stays_stale_when_jobs_active() {
    let snapshot = modality_freshness_snapshot_with_jobs("stale", "fresh", "/repo", true);
    assert_eq!(snapshot.graph, "stale");
    assert_eq!(snapshot.overall, "partial");
    assert!(
        snapshot
            .warnings
            .iter()
            .any(|w| w.contains("queued or processing"))
    );
}

#[test]
fn partial_overall_preserved_when_vector_missing_and_jobs_active() {
    let snapshot = modality_freshness_snapshot_with_jobs("fresh", "unknown", "/repo", true);
    assert_eq!(snapshot.graph, "warming");
    assert_eq!(snapshot.overall, "partial");
    assert!(
        snapshot
            .warnings
            .iter()
            .any(|w| w.contains("cortex vector-index"))
    );
}

#[test]
fn daemon_pending_jobs_trigger_warming_graph_label() {
    use cortex_mcp::intelligence::{
        active_daemon_jobs_for_repo, apply_warming_graph_label, summarize_index_jobs,
    };
    use cortex_watcher::{IndexJob, JobMode};

    let repo = "/tmp/cortex_warming_repo";
    let jobs = vec![IndexJob {
        id: "job-1".to_string(),
        dedupe_key: format!("{repo}::main::abc::incremental"),
        repository_path: repo.to_string(),
        branch: "main".to_string(),
        commit_hash: "abc".to_string(),
        mode: JobMode::IncrementalDiff,
        status: "pending".to_string(),
        created_at: "2026-01-01T00:00:00Z".to_string(),
    }];
    let active = active_daemon_jobs_for_repo(&jobs, repo);
    let summary = summarize_index_jobs(&[], &active);
    let graph = apply_warming_graph_label("fresh", summary.has_active_work());
    assert_eq!(graph, "warming");
    assert_eq!(summary.daemon_pending, 1);
}

#[test]
fn repair_commands_split_graph_and_vector_modalities() {
    let repairs = repair_commands_for_modalities("/repo", "fresh", "unknown");
    assert!(repairs.graph.is_empty());
    assert!(
        repairs
            .vector
            .iter()
            .any(|c| c.contains("cortex vector-index"))
    );

    let stale = repair_commands_for_modalities("/repo", "stale", "fresh");
    assert!(
        stale
            .graph
            .iter()
            .any(|c| c.contains("cortex index") && c.contains("--force"))
    );
    assert!(stale.vector.is_empty());

    let flat = flattened_repair_commands(&repairs);
    assert_eq!(flat.len(), repairs.vector.len());
}

#[test]
fn index_status_helpers_publish_unknown_completeness_without_a_record() {
    let completeness = published_parse_completeness(None);
    assert!(completeness.is_unknown());
    let json = serde_json::to_value(&completeness).unwrap();
    assert_eq!(json["status"], "unknown");
    assert!(json.get("ratio").is_none());
}
