//! Path-scoped index freshness from branch metadata and per-file hash watermarks.

use super::impact_trust::{
    HighConfidenceImpactGuard, apply_high_confidence_freshness_guard, parse_completeness_from_load,
    parse_completeness_scope_kind,
};
use super::index_jobs::apply_warming_graph_label;
use cortex_core::{IndexFreshness, ParseCompleteness};
use cortex_graph::{
    GraphClient, get_branch_indexes, load_file_parse_records_scoped, schema::BranchIndexRecord,
};
use cortex_indexer::{ScopedPathFreshness, check_scoped_path_freshness, open_hash_cache};
use std::path::PathBuf;

/// Published parse completeness: unknown when no branch record exists.
/// Freshness labels are unchanged; scoped completeness is applied by the high-confidence guard.
pub fn published_parse_completeness(record: Option<&BranchIndexRecord>) -> ParseCompleteness {
    record
        .map(|record| record.parse_completeness.clone())
        .unwrap_or_default()
}

/// Completeness of File nodes in the request scope. Load errors are unknown, never 1.0.
///
/// # Cost (TWAG `tt-trust-campaign`, measured)
///
/// Every guarded call loads **all File rows** for the repository (`path`, `lang`,
/// `parse_has_error`) and filters in process — including a crate query of 92 files.
/// On the live TWAG index that is **2004 rows / 198666 bytes** of useful payload.
/// FalkorDB internal time is ~1.1 ms; the orchestrator round-trip is **~55 ms**
/// (three samples: 55, 54, 60 ms).
///
/// The filter stays in Rust so [`cortex_core::AnalyzePathFilters`] remains the only
/// path matcher. A Cypher prefix clause would be a second source of truth unless
/// both paths are proven to return the same set. Revisit when tens of thousands of
/// File nodes, or a hot path that cannot absorb ~50 ms and ~0.1 KB/file, make this
/// load the dominant cost of the tool.
///
/// # TWAG mix (live read, 2004 File nodes)
///
/// 199 of 205 parse-error files sit under `concept/`; outside it: 3 C and 3 shell.
/// Product `crates/` at the repo root is fully parsed. Whole-repo ratio `1799/2004
/// ≈ 0.8977` vs soft threshold 0.85 leaves a margin of **0.048** — a handful of
/// newly unreadable C files would flip unscoped queries to `limited`.
pub async fn load_scoped_parse_completeness(
    client: &GraphClient,
    repository_path: &str,
    include_paths: &[String],
) -> ParseCompleteness {
    let branch = match get_branch_indexes(client, repository_path).await {
        Ok(records) => records.into_iter().next().map(|record| record.branch),
        Err(_) => return parse_completeness_from_load(None),
    };
    match load_file_parse_records_scoped(client, repository_path, branch.as_deref(), include_paths)
        .await
    {
        Ok(records) => parse_completeness_from_load(Some(records)),
        Err(_) => parse_completeness_from_load(None),
    }
}

/// Existing freshness guard with scoped parse completeness folded in.
pub async fn high_confidence_guard_for_scope(
    client: &GraphClient,
    repository_path: &str,
    include_paths: &[String],
    freshness_label: &str,
    tool_name: &str,
) -> HighConfidenceImpactGuard {
    let completeness = load_scoped_parse_completeness(client, repository_path, include_paths).await;
    apply_high_confidence_freshness_guard(freshness_label, tool_name, &completeness).with_scope(
        parse_completeness_scope_kind(repository_path, include_paths),
    )
}

/// Freshness label for scoped paths: `fresh`, `stale`, `partial`, or `unknown`.
pub async fn path_freshness(
    client: &GraphClient,
    repo_path: &str,
    include_paths: &[String],
) -> anyhow::Result<String> {
    path_freshness_with_cache(client, repo_path, include_paths, None).await
}

/// Like [`path_freshness`] but allows an explicit sled hash-cache path.
pub async fn path_freshness_with_cache(
    client: &GraphClient,
    repo_path: &str,
    include_paths: &[String],
    hash_cache_path: Option<PathBuf>,
) -> anyhow::Result<String> {
    let records = get_branch_indexes(client, repo_path).await?;
    let Some(record) = records.first() else {
        return Ok(IndexFreshness::Unknown.as_str().to_string());
    };

    if include_paths.is_empty() {
        return Ok(record.graph_freshness.as_str().to_string());
    }

    // When scoped, degrade to stale/partial if repo-wide freshness is not fresh.
    let base = record.graph_freshness.as_str().to_string();
    if base != "fresh" {
        return Ok(base);
    }

    scoped_graph_freshness_label(record, include_paths, hash_cache_path)
}

fn scoped_graph_freshness_label(
    record: &BranchIndexRecord,
    include_paths: &[String],
    hash_cache_path: Option<PathBuf>,
) -> anyhow::Result<String> {
    let cache = match open_hash_cache(hash_cache_path) {
        Ok(cache) => cache,
        Err(_) => return Ok(IndexFreshness::Unknown.as_str().to_string()),
    };

    let scoped = check_scoped_path_freshness(
        cache.as_ref(),
        &record.repository_path,
        &record.branch,
        &record.commit_hash,
        include_paths,
        Some(record.indexed_at),
    );

    Ok(scoped_label_from_check(scoped, record.file_hash_watermark.is_some()).to_string())
}

fn scoped_label_from_check(scoped: ScopedPathFreshness, has_watermark: bool) -> &'static str {
    match scoped {
        ScopedPathFreshness::Fresh => IndexFreshness::Fresh.as_str(),
        ScopedPathFreshness::Stale => IndexFreshness::Stale.as_str(),
        ScopedPathFreshness::Unknown if has_watermark => IndexFreshness::Unknown.as_str(),
        ScopedPathFreshness::Unknown => IndexFreshness::Fresh.as_str(),
    }
}

/// Agent envelope freshness from a branch index record, applying graph/vector combine rules.
pub fn envelope_freshness_from_record(
    record: &BranchIndexRecord,
    repo_path: &str,
) -> (String, Vec<String>) {
    combine_graph_vector_freshness(record.graph_freshness, record.vector_freshness, repo_path)
}

/// Repo-wide agent envelope freshness label and warnings from branch metadata.
pub async fn repo_envelope_freshness(
    client: &GraphClient,
    repo_path: &str,
    include_paths: &[String],
) -> anyhow::Result<(String, Vec<String>)> {
    let records = get_branch_indexes(client, repo_path).await?;
    let Some(record) = records.first() else {
        return Ok((IndexFreshness::Unknown.as_str().to_string(), Vec::new()));
    };

    let graph_label = path_freshness(client, repo_path, include_paths).await?;
    let graph = IndexFreshness::from_str_label(&graph_label);
    Ok(combine_graph_vector_freshness(
        graph,
        record.vector_freshness,
        repo_path,
    ))
}

fn combine_graph_vector_freshness(
    graph: IndexFreshness,
    vector: IndexFreshness,
    repo_path: &str,
) -> (String, Vec<String>) {
    let mut warnings = Vec::new();
    let graph_label = graph.as_str();
    let vector_label = vector.as_str();

    // DEVPLAN: partial = one modality fresh, the other missing/stale (or reverse).
    if graph == IndexFreshness::Fresh
        && matches!(
            vector,
            IndexFreshness::Unknown | IndexFreshness::Stale | IndexFreshness::Partial
        )
    {
        warnings.push(format!(
            "Graph index is fresh but vector index is {vector_label}; run `cortex vector-index {repo_path}` for semantic search."
        ));
        return ("partial".to_string(), warnings);
    }
    if vector == IndexFreshness::Fresh
        && matches!(
            graph,
            IndexFreshness::Unknown | IndexFreshness::Stale | IndexFreshness::Partial
        )
    {
        warnings.push(format!(
            "Vector index is fresh but graph index is {graph_label}; run `cortex index {repo_path}` to repair structural tools."
        ));
        return ("partial".to_string(), warnings);
    }

    (graph_label.to_string(), warnings)
}

trait IndexFreshnessLabel {
    fn from_str_label(label: &str) -> IndexFreshness;
}

impl IndexFreshnessLabel for IndexFreshness {
    fn from_str_label(label: &str) -> IndexFreshness {
        match label.to_ascii_lowercase().as_str() {
            "fresh" => IndexFreshness::Fresh,
            "warming" => IndexFreshness::Warming,
            "stale" => IndexFreshness::Stale,
            "partial" => IndexFreshness::Partial,
            _ => IndexFreshness::Unknown,
        }
    }
}

/// Treat resolved vector-store labels (`none`) like unknown for envelope combine rules.
pub fn combine_graph_vector_labels(
    graph_label: &str,
    vector_label: &str,
    repo_path: &str,
) -> (String, Vec<String>) {
    let graph = IndexFreshness::from_str_label(graph_label);
    let vector = if vector_label == "none" {
        IndexFreshness::Unknown
    } else {
        IndexFreshness::from_str_label(vector_label)
    };
    combine_graph_vector_freshness(graph, vector, repo_path)
}

/// Which index modality a freshness meaning describes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FreshnessModality {
    Graph,
    Vector,
    Overall,
}

/// Graph / vector / overall labels with combine warnings.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModalityFreshnessSnapshot {
    pub graph: String,
    pub vector: String,
    pub overall: String,
    pub warnings: Vec<String>,
}

/// Repair commands split by modality.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct ModalityRepairCommands {
    pub graph: Vec<String>,
    pub vector: Vec<String>,
}

/// Build graph/vector/overall labels using the envelope combine rule.
pub fn modality_freshness_snapshot(
    graph_label: &str,
    vector_label: &str,
    repo_path: &str,
) -> ModalityFreshnessSnapshot {
    let (overall, warnings) = combine_graph_vector_labels(graph_label, vector_label, repo_path);
    ModalityFreshnessSnapshot {
        graph: graph_label.to_string(),
        vector: vector_label.to_string(),
        overall,
        warnings,
    }
}

/// Warning appended when jobs are active but overall freshness is worse than `warming`.
pub const INDEX_JOBS_WARMING_WARNING: &str =
    "Index jobs are queued or processing; freshness may change when jobs complete.";

/// Build modality snapshot with job-aware warming that never masks `stale` or `partial`.
///
/// Graph modality may show `warming` when the base graph is `fresh` and jobs are active.
/// Overall uses the combine rule on base labels, then elevates only `fresh` → `warming`.
pub fn modality_freshness_snapshot_with_jobs(
    base_graph_label: &str,
    vector_label: &str,
    repo_path: &str,
    jobs_active: bool,
) -> ModalityFreshnessSnapshot {
    let mut snapshot = modality_freshness_snapshot(base_graph_label, vector_label, repo_path);
    snapshot.graph = apply_warming_graph_label(base_graph_label, jobs_active);
    if jobs_active {
        if snapshot.overall == "fresh" {
            snapshot.overall = "warming".to_string();
        } else {
            snapshot
                .warnings
                .push(INDEX_JOBS_WARMING_WARNING.to_string());
        }
    }
    snapshot
}

/// Human-readable meaning for a freshness label (DEVPLAN-aligned).
pub fn freshness_meaning(label: &str, modality: FreshnessModality) -> &'static str {
    match label {
        "fresh" => match modality {
            FreshnessModality::Graph => "Graph index includes current file hash / branch state.",
            FreshnessModality::Vector => {
                "Vector index includes current file chunks for semantic search."
            }
            FreshnessModality::Overall => {
                "Graph and vector indexes include current repository state."
            }
        },
        "warming" => "Changes are queued or processing.",
        "stale" => match modality {
            FreshnessModality::Graph => "Graph index is older than the worktree or branch.",
            FreshnessModality::Vector => "Vector index is older than the worktree or branch.",
            FreshnessModality::Overall => {
                "One or more indexes are older than the worktree or branch."
            }
        },
        "partial" => match modality {
            FreshnessModality::Overall => {
                "One modality is fresh while the other is missing or stale; use the fresh modality and disclose the limitation."
            }
            FreshnessModality::Graph | FreshnessModality::Vector => {
                "Index update was incomplete before promotion."
            }
        },
        "none" if modality == FreshnessModality::Vector => {
            "No vector documents exist for this repository."
        }
        "unknown" | "none" => match modality {
            FreshnessModality::Graph => "Repository not registered or graph backend unavailable.",
            FreshnessModality::Vector => {
                "Vector index not registered or vector backend unavailable."
            }
            FreshnessModality::Overall => "Repository not registered or backend unavailable.",
        },
        _ => "Repository not registered or backend unavailable.",
    }
}

/// Overall meaning that never implies graph is unverified when graph is fresh.
pub fn overall_meaning(snapshot: &ModalityFreshnessSnapshot) -> String {
    if snapshot.overall == "partial" && snapshot.graph == "fresh" {
        return format!(
            "Graph index is fresh but vector index is {}; use structural tools and run vector-index for semantic search.",
            snapshot.vector
        );
    }
    if snapshot.overall == "partial" && snapshot.vector == "fresh" {
        return format!(
            "Vector index is fresh but graph index is {}; repair the graph index before trusting structural tools.",
            snapshot.graph
        );
    }
    freshness_meaning(&snapshot.overall, FreshnessModality::Overall).to_string()
}

fn shell_quote_path(value: &str) -> String {
    if value
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || matches!(c, '/' | '.' | '_' | '-' | ':'))
    {
        value.to_string()
    } else {
        format!("'{}'", value.replace('\'', "'\\''"))
    }
}

/// Targeted repair commands: graph reindex vs vector-index.
pub fn repair_commands_for_modalities(
    repo_path: &str,
    graph_label: &str,
    vector_label: &str,
) -> ModalityRepairCommands {
    let quoted = shell_quote_path(repo_path);
    let mut graph = Vec::new();
    let mut vector = Vec::new();

    if matches!(graph_label, "stale" | "partial" | "unknown") {
        graph.push(format!("cortex index {quoted} --force"));
        graph.push(format!("cortex index {quoted} --mode incremental-diff"));
    }
    if matches!(vector_label, "none" | "unknown" | "stale" | "partial") {
        vector.push(format!("cortex vector-index {quoted}"));
    }
    if graph_label == "fresh" && vector_label == "fresh" {
        graph.push(format!("cortex watch {quoted}"));
    }

    ModalityRepairCommands { graph, vector }
}

/// Flat repair command list (graph commands first, then vector).
pub fn flattened_repair_commands(commands: &ModalityRepairCommands) -> Vec<String> {
    let mut all = commands.graph.clone();
    all.extend(commands.vector.iter().cloned());
    all
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_graph::schema::BranchIndexRecord;

    fn sample_record(graph: IndexFreshness, vector: IndexFreshness) -> BranchIndexRecord {
        let mut record = BranchIndexRecord::new("/repo", "main", "abc", 1, 1, 1);
        record.graph_freshness = graph;
        record.vector_freshness = vector;
        record
    }

    #[test]
    fn fresh_graph_with_unknown_vector_is_partial_with_repair_warning() {
        let record = sample_record(IndexFreshness::Fresh, IndexFreshness::Unknown);
        let (label, warnings) = envelope_freshness_from_record(&record, "/repo");
        assert_eq!(label, "partial");
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("cortex vector-index /repo")),
            "expected vector repair warning, got {warnings:?}"
        );
    }

    #[test]
    fn fresh_graph_with_fresh_vector_stays_fresh() {
        let record = sample_record(IndexFreshness::Fresh, IndexFreshness::Fresh);
        let (label, warnings) = envelope_freshness_from_record(&record, "/repo");
        assert_eq!(label, "fresh");
        assert!(warnings.is_empty());
    }

    #[test]
    fn stale_graph_is_not_upgraded_to_partial() {
        let record = sample_record(IndexFreshness::Stale, IndexFreshness::Unknown);
        let (label, warnings) = envelope_freshness_from_record(&record, "/repo");
        assert_eq!(label, "stale");
        assert!(warnings.is_empty());
    }

    #[test]
    fn combine_labels_treats_vector_none_as_partial_when_graph_fresh() {
        let (label, warnings) = combine_graph_vector_labels("fresh", "none", "/repo");
        assert_eq!(label, "partial");
        assert!(warnings.iter().any(|w| w.contains("cortex vector-index")));
    }

    #[test]
    fn fresh_graph_with_stale_vector_is_partial() {
        let (label, warnings) = combine_graph_vector_labels("fresh", "stale", "/repo");
        assert_eq!(label, "partial");
        assert!(warnings.iter().any(|w| w.contains("cortex vector-index")));
    }

    #[test]
    fn fresh_vector_with_stale_graph_is_partial() {
        let (label, warnings) = combine_graph_vector_labels("stale", "fresh", "/repo");
        assert_eq!(label, "partial");
        assert!(warnings.iter().any(|w| w.contains("cortex index")));
    }

    #[test]
    fn pack_freshness_path_matches_envelope_rule_for_graph_only_index() {
        // Pack builders call repo_envelope_freshness which applies path_freshness then combine.
        // When graph is fresh (repo-wide or scoped) but vector is unknown, packs must report partial.
        let (label, warnings) = combine_graph_vector_labels("fresh", "unknown", "/repo");
        assert_eq!(label, "partial");
        assert!(
            warnings
                .iter()
                .any(|w| w.contains("cortex vector-index /repo")),
            "pack meta should include vector repair warning, got {warnings:?}"
        );
    }

    #[test]
    fn pack_freshness_scoped_stale_graph_not_upgraded_to_partial() {
        // path_freshness returns stale when graph not fresh; combine must not add vector warning.
        let (label, warnings) = combine_graph_vector_labels("stale", "unknown", "/repo");
        assert_eq!(label, "stale");
        assert!(warnings.is_empty());
    }

    #[test]
    fn snapshot_splits_graph_vector_overall_for_fresh_graph_unknown_vector() {
        let snapshot = modality_freshness_snapshot("fresh", "unknown", "/repo");
        assert_eq!(snapshot.graph, "fresh");
        assert_eq!(snapshot.vector, "unknown");
        assert_eq!(snapshot.overall, "partial");
        assert!(!snapshot.warnings.is_empty());
    }

    #[test]
    fn unknown_meaning_matches_devplan_not_unverified_graph() {
        let meaning = freshness_meaning("unknown", FreshnessModality::Overall);
        assert!(meaning.contains("not registered or backend unavailable"));
        assert!(!meaning.to_ascii_lowercase().contains("could not prove"));

        let snapshot = modality_freshness_snapshot("fresh", "unknown", "/repo");
        let overall = overall_meaning(&snapshot);
        assert!(overall.contains("Graph index is fresh"));
        assert!(!overall.to_ascii_lowercase().contains("could not prove"));
    }

    #[test]
    fn graph_unknown_meaning_does_not_imply_vector_unverified() {
        let meaning = freshness_meaning("unknown", FreshnessModality::Graph);
        assert!(meaning.contains("not registered or graph backend unavailable"));
    }

    #[test]
    fn repair_commands_target_graph_vs_vector() {
        let stale_graph = repair_commands_for_modalities("/repo", "stale", "fresh");
        assert!(stale_graph.graph.iter().any(|c| c.contains("cortex index")));
        assert!(stale_graph.vector.is_empty());

        let missing_vector = repair_commands_for_modalities("/repo", "fresh", "unknown");
        assert!(missing_vector.graph.is_empty());
        assert!(
            missing_vector
                .vector
                .iter()
                .any(|c| c.contains("cortex vector-index"))
        );
    }

    #[test]
    fn flattened_repair_commands_merge_modalities() {
        let cmds = repair_commands_for_modalities("/repo", "stale", "unknown");
        let flat = flattened_repair_commands(&cmds);
        assert!(flat.iter().any(|c| c.contains("cortex index")));
        assert!(flat.iter().any(|c| c.contains("cortex vector-index")));
    }

    #[test]
    fn scoped_label_maps_stale_and_fresh() {
        use cortex_indexer::ScopedPathFreshness;

        assert_eq!(
            scoped_label_from_check(ScopedPathFreshness::Fresh, true),
            "fresh"
        );
        assert_eq!(
            scoped_label_from_check(ScopedPathFreshness::Stale, true),
            "stale"
        );
        assert_eq!(
            scoped_label_from_check(ScopedPathFreshness::Unknown, true),
            "unknown"
        );
        assert_eq!(
            scoped_label_from_check(ScopedPathFreshness::Unknown, false),
            "fresh"
        );
    }

    #[test]
    fn warming_graph_label_propagates_to_overall() {
        let snapshot = modality_freshness_snapshot("warming", "fresh", "/repo");
        assert_eq!(snapshot.graph, "warming");
        assert_eq!(snapshot.overall, "warming");
        assert!(snapshot.warnings.is_empty());
    }

    #[test]
    fn jobs_elevate_fresh_graph_and_overall_to_warming() {
        let snapshot = modality_freshness_snapshot_with_jobs("fresh", "fresh", "/repo", true);
        assert_eq!(snapshot.graph, "warming");
        assert_eq!(snapshot.overall, "warming");
        assert!(snapshot.warnings.is_empty());
    }

    #[test]
    fn jobs_do_not_mask_stale_graph_or_overall() {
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
    fn jobs_do_not_mask_partial_overall_when_vector_missing() {
        let snapshot = modality_freshness_snapshot_with_jobs("fresh", "unknown", "/repo", true);
        assert_eq!(snapshot.graph, "warming");
        assert_eq!(snapshot.overall, "partial");
        assert!(
            snapshot
                .warnings
                .iter()
                .any(|w| w.contains("cortex vector-index"))
        );
        assert!(
            snapshot
                .warnings
                .iter()
                .any(|w| w.contains("queued or processing"))
        );
    }

    #[test]
    fn warming_meaning_describes_queued_or_processing() {
        let meaning = freshness_meaning("warming", FreshnessModality::Overall);
        assert!(meaning.contains("queued or processing"));
    }

    #[test]
    fn empty_include_paths_uses_repo_wide_graph_freshness() {
        let record = sample_record(IndexFreshness::Stale, IndexFreshness::Fresh);
        assert_eq!(record.graph_freshness.as_str(), "stale");
    }

    #[test]
    fn missing_branch_record_publishes_unknown_completeness() {
        assert!(published_parse_completeness(None).is_unknown());
    }

    #[test]
    fn completeness_does_not_change_freshness_labels() {
        let record = sample_record(IndexFreshness::Fresh, IndexFreshness::Unknown);
        assert_eq!(record.graph_freshness, IndexFreshness::Fresh);
        assert!(published_parse_completeness(Some(&record)).is_unknown());
        let (label, _) = envelope_freshness_from_record(&record, "/repo");
        assert_eq!(label, "partial");
    }
}
