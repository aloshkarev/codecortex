//! Index job visibility for warming freshness and index_status payloads.

use crate::jobs::{JobInfo, JobState};
use cortex_watcher::IndexJob;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::path::Path;

pub const DAEMON_JOB_PENDING: &str = "pending";
pub const DAEMON_JOB_RUNNING: &str = "running";

/// Whether a daemon queue row represents queued or in-flight index work.
pub fn is_active_daemon_job_status(status: &str) -> bool {
    matches!(
        status.to_ascii_lowercase().as_str(),
        DAEMON_JOB_PENDING | DAEMON_JOB_RUNNING
    )
}

/// Whether any in-process MCP job is still running.
pub fn local_jobs_have_active_work(jobs: &[JobInfo]) -> bool {
    jobs.iter().any(|j| j.state == JobState::Running)
}

/// Filter daemon jobs to those for `repo_path` (canonical graph key).
pub fn daemon_jobs_for_repo(jobs: &[IndexJob], repo_path: &str) -> Vec<IndexJob> {
    let scope = cortex_core::canonical_display_path(Path::new(repo_path));
    jobs
        .iter()
        .filter(|j| {
            cortex_core::canonical_display_path(Path::new(&j.repository_path)) == scope
        })
        .cloned()
        .collect()
}

/// Active daemon jobs (pending or running) for a repository.
pub fn active_daemon_jobs_for_repo(jobs: &[IndexJob], repo_path: &str) -> Vec<IndexJob> {
    daemon_jobs_for_repo(jobs, repo_path)
        .into_iter()
        .filter(|j| is_active_daemon_job_status(&j.status))
        .collect()
}

/// Summary counts for index_status / explain_index_freshness.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct IndexJobSummary {
    pub local_running: usize,
    pub daemon_pending: usize,
    pub daemon_running: usize,
    pub total_active: usize,
}

impl IndexJobSummary {
    pub fn has_active_work(&self) -> bool {
        self.total_active > 0
    }
}

pub fn summarize_index_jobs(local_jobs: &[JobInfo], daemon_jobs: &[IndexJob]) -> IndexJobSummary {
    let local_running = local_jobs
        .iter()
        .filter(|j| j.state == JobState::Running)
        .count();
    let daemon_pending = daemon_jobs
        .iter()
        .filter(|j| j.status.eq_ignore_ascii_case(DAEMON_JOB_PENDING))
        .count();
    let daemon_running = daemon_jobs
        .iter()
        .filter(|j| j.status.eq_ignore_ascii_case(DAEMON_JOB_RUNNING))
        .count();
    IndexJobSummary {
        local_running,
        daemon_pending,
        daemon_running,
        total_active: local_running + daemon_pending + daemon_running,
    }
}

/// Elevate only `fresh` graph labels to `warming` when index work is queued or processing.
///
/// Warming must never mask `stale`, `partial`, or `unknown` — those labels stay as-is.
pub fn apply_warming_graph_label(base_label: &str, warming: bool) -> String {
    if warming && base_label == "fresh" {
        "warming".to_string()
    } else {
        base_label.to_string()
    }
}

/// Rough progress hint for index_status while work is active.
pub fn indexing_progress_pct(summary: &IndexJobSummary) -> u8 {
    if summary.total_active == 0 {
        100
    } else if summary.daemon_running > 0 || summary.local_running > 0 {
        50
    } else {
        25
    }
}

/// Build the jobs section for index_status / explain_index_freshness.
pub fn index_jobs_payload(
    local_jobs: &[JobInfo],
    daemon_jobs: &[IndexJob],
    include_lists: bool,
) -> Value {
    let summary = summarize_index_jobs(local_jobs, daemon_jobs);
    let mut payload = json!({
        "summary": summary,
        "running": local_jobs.iter().filter(|j| j.state == JobState::Running).count()
            + summary.daemon_running,
        "queued": summary.daemon_pending,
        "completed": local_jobs.iter().filter(|j| j.state == JobState::Completed).count(),
        "failed": local_jobs.iter().filter(|j| j.state == JobState::Failed).count(),
    });
    if include_lists {
        payload["local"] = json!(local_jobs);
        payload["daemon"] = json!(daemon_jobs);
    }
    payload
}

/// Load daemon queue jobs (empty vec when daemon DB is unavailable).
pub fn list_daemon_index_jobs(limit: usize) -> Vec<IndexJob> {
    let paths = cortex_watcher::DaemonPaths::default_paths();
    cortex_watcher::list_index_jobs(&paths, limit).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_watcher::JobMode;

    fn sample_daemon_job(id: &str, repo: &str, status: &str) -> IndexJob {
        IndexJob {
            id: id.to_string(),
            dedupe_key: format!("{repo}::main::abc::full"),
            repository_path: repo.to_string(),
            branch: "main".to_string(),
            commit_hash: "abc".to_string(),
            mode: JobMode::IncrementalDiff,
            status: status.to_string(),
            created_at: "2026-01-01T00:00:00Z".to_string(),
        }
    }

    #[test]
    fn active_daemon_statuses_include_pending_and_running() {
        assert!(is_active_daemon_job_status("pending"));
        assert!(is_active_daemon_job_status("running"));
        assert!(!is_active_daemon_job_status("completed"));
        assert!(!is_active_daemon_job_status("failed"));
    }

    #[test]
    fn daemon_jobs_filter_by_repo_canonical_path() {
        let repo = std::env::temp_dir().join("cortex_index_jobs_filter");
        let _ = std::fs::create_dir_all(&repo);
        let scope = cortex_core::graph_repository_path_for_index(&repo, None);
        let other = "/other/repo".to_string();
        let jobs = vec![
            sample_daemon_job("a", &scope, "pending"),
            sample_daemon_job("b", &other, "running"),
            sample_daemon_job("c", &scope, "completed"),
        ];
        let active = active_daemon_jobs_for_repo(&jobs, &scope);
        assert_eq!(active.len(), 1);
        assert_eq!(active[0].id, "a");
    }

    #[test]
    fn warming_only_elevates_fresh_graph_label() {
        assert_eq!(apply_warming_graph_label("fresh", true), "warming");
        assert_eq!(apply_warming_graph_label("fresh", false), "fresh");
        assert_eq!(apply_warming_graph_label("stale", true), "stale");
        assert_eq!(apply_warming_graph_label("partial", true), "partial");
        assert_eq!(apply_warming_graph_label("unknown", true), "unknown");
    }

    #[test]
    fn summary_counts_local_and_daemon_active_work() {
        let local = vec![JobInfo {
            id: "x".to_string(),
            state: JobState::Running,
            message: "indexing".to_string(),
        }];
        let daemon = vec![
            sample_daemon_job("p", "/repo", "pending"),
            sample_daemon_job("r", "/repo", "running"),
            sample_daemon_job("d", "/repo", "completed"),
        ];
        let summary = summarize_index_jobs(&local, &daemon);
        assert_eq!(summary.local_running, 1);
        assert_eq!(summary.daemon_pending, 1);
        assert_eq!(summary.daemon_running, 1);
        assert_eq!(summary.total_active, 3);
        assert!(summary.has_active_work());
    }

    #[test]
    fn progress_pct_reflects_queue_vs_running() {
        let queued = summarize_index_jobs(
            &[],
            &[sample_daemon_job("p", "/repo", "pending")],
        );
        assert_eq!(indexing_progress_pct(&queued), 25);

        let running = summarize_index_jobs(
            &[],
            &[sample_daemon_job("r", "/repo", "running")],
        );
        assert_eq!(indexing_progress_pct(&running), 50);

        let idle = summarize_index_jobs(&[], &[]);
        assert_eq!(indexing_progress_pct(&idle), 100);
    }

    #[test]
    fn index_jobs_payload_includes_lists_when_requested() {
        let payload = index_jobs_payload(
            &[JobInfo {
                id: "local".to_string(),
                state: JobState::Running,
                message: "watch".to_string(),
            }],
            &[sample_daemon_job("d", "/repo", "pending")],
            true,
        );
        assert_eq!(payload["summary"]["total_active"], 2);
        assert!(payload["local"].is_array());
        assert!(payload["daemon"].is_array());
        assert_eq!(payload["queued"], 1);
    }
}
