//! Contract tests for index_status / explain_index_freshness modality split.

use cortex_mcp::intelligence::{
    FreshnessModality, flattened_repair_commands, freshness_meaning, modality_freshness_snapshot,
    overall_meaning, repair_commands_for_modalities,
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
fn repair_commands_split_graph_and_vector_modalities() {
    let repairs = repair_commands_for_modalities("/repo", "fresh", "unknown");
    assert!(repairs.graph.is_empty());
    assert!(repairs
        .vector
        .iter()
        .any(|c| c.contains("cortex vector-index")));

    let stale = repair_commands_for_modalities("/repo", "stale", "fresh");
    assert!(stale
        .graph
        .iter()
        .any(|c| c.contains("cortex index") && c.contains("--force")));
    assert!(stale.vector.is_empty());

    let flat = flattened_repair_commands(&repairs);
    assert_eq!(flat.len(), repairs.vector.len());
}
