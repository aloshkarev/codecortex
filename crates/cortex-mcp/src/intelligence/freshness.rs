//! Path-scoped index freshness from branch metadata.

use cortex_core::IndexFreshness;
use cortex_graph::{GraphClient, get_branch_indexes, schema::BranchIndexRecord};

/// Freshness label for scoped paths: `fresh`, `stale`, `partial`, or `unknown`.
pub async fn path_freshness(
    client: &GraphClient,
    repo_path: &str,
    include_paths: &[String],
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

    // Scoped paths with fresh repo index: still fresh (path-level watermark not tracked yet).
    Ok("fresh".to_string())
}

/// Agent envelope freshness from a branch index record, applying graph/vector combine rules.
pub fn envelope_freshness_from_record(
    record: &BranchIndexRecord,
    repo_path: &str,
) -> (String, Vec<String>) {
    combine_graph_vector_freshness(
        record.graph_freshness,
        record.vector_freshness,
        repo_path,
    )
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

    if graph == IndexFreshness::Fresh
        && matches!(vector, IndexFreshness::Unknown)
    {
        warnings.push(format!(
            "Graph index is fresh but vector index is {vector_label}; run `cortex vector-index {repo_path}` for semantic search."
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
}
