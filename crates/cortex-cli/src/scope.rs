//! Project scope resolution and filter merging logic.
//! Extracted from main.rs per strict code review to reduce god-file size and centralize scoping.

use std::path::PathBuf;

use cortex_analyzer::AnalyzePathFilters;

#[derive(Debug, Clone)]
pub(crate) enum ProjectScope {
    SingleProject {
        repository_path: String,
        branch: Option<String>,
    },
    AllProjects {
        repository_filter: Option<Vec<String>>,
    },
    ExplicitProject {
        repository_path: String,
        branch: Option<String>,
    },
}

pub(crate) fn resolve_project_scope(cli: &crate::Cli) -> ProjectScope {
    if cli.all_projects {
        return ProjectScope::AllProjects {
            repository_filter: None,
        };
    }

    if let Some(project_path) = &cli.project {
        let repository_path = crate::cli_indexing::graph_repository_scope(project_path);
        let branch = crate::cli_indexing::resolve_git_context(project_path).map(|(_, b, _)| b);
        return ProjectScope::ExplicitProject {
            repository_path,
            branch,
        };
    }

    // Prefer the git root of the process cwd over sticky registry "current".
    // Sticky current is multi-project convenience when you are *outside* a repo;
    // standing inside codecortex must not analyze twag (or any other sticky project).
    let cwd = std::env::current_dir().unwrap_or_default();
    if let Some(git_root) = crate::cli_indexing::find_git_repository_root(&cwd) {
        let branch = crate::cli_indexing::resolve_git_context(&git_root).map(|(_, b, _)| b);
        return ProjectScope::SingleProject {
            repository_path: crate::cli_indexing::graph_repository_scope(&git_root),
            branch,
        };
    }

    let registry = cortex_watcher::ProjectRegistry::new();
    if let Some(project) = registry.get_current_project() {
        return ProjectScope::SingleProject {
            repository_path: crate::cli_indexing::graph_repository_scope(&project.path),
            branch: Some(project.branch),
        };
    }

    ProjectScope::AllProjects {
        repository_filter: None,
    }
}

pub(crate) fn navigation_scope(scope: &ProjectScope) -> anyhow::Result<(String, Option<String>)> {
    match scope {
        ProjectScope::SingleProject {
            repository_path,
            branch,
        }
        | ProjectScope::ExplicitProject {
            repository_path,
            branch,
        } => Ok((repository_path.clone(), branch.clone())),
        ProjectScope::AllProjects { .. } => anyhow::bail!(
            "navigation commands require a single project scope; use --project <path>"
        ),
    }
}

pub(crate) fn default_project_scope_root() -> Option<PathBuf> {
    let cwd = std::env::current_dir().ok()?;
    // Same precedence as resolve_project_scope: cwd/git root first.
    if let Some(git_root) = crate::cli_indexing::find_git_repository_root(&cwd) {
        return Some(git_root);
    }
    let registry = cortex_watcher::ProjectRegistry::new();
    if let Some(project) = registry.get_current_project() {
        return Some(project.path);
    }
    Some(cwd)
}

/// Combine user analyze path filters with project scope.
///
/// Graph queries already apply `repository_path` via `Analyzer::with_repository_scope`.
/// Injecting the project root into `include_paths` is therefore **not** needed for
/// isolation and actively breaks tools whose rows lack extractable path fields
/// (legacy `RETURN p` paths, sparse nodes): `matches_any_path` drops any row with
/// zero path keys when includes are non-empty.
///
/// User-supplied `--include-path` / globs are preserved unchanged.
pub(crate) fn merge_filters_with_scope(
    filters: AnalyzePathFilters,
    _scope: &ProjectScope,
) -> AnalyzePathFilters {
    filters
}

pub(crate) fn normalize_scope_path_str(value: &str) -> String {
    value
        .replace('\\', "/")
        .trim()
        .trim_end_matches('/')
        .to_string()
}

pub(crate) fn default_project_scope_root_str() -> Option<String> {
    default_project_scope_root().map(|p| crate::cli_indexing::graph_repository_scope(&p))
}

/// Graph `repository_path` key for the default CLI project scope (cwd / current project).
pub(crate) fn resolved_graph_scope_for_default_project() -> Option<String> {
    default_project_scope_root_str()
}

pub(crate) fn effective_search_repo_scope(
    repo: Option<&str>,
    scope: &ProjectScope,
) -> Option<String> {
    repo.map(std::borrow::ToOwned::to_owned)
        .or_else(|| match scope {
            ProjectScope::SingleProject {
                repository_path, ..
            }
            | ProjectScope::ExplicitProject {
                repository_path, ..
            } => Some(repository_path.clone()),
            ProjectScope::AllProjects { .. } => None,
        })
}

pub(crate) fn filter_repository_stats_to_scope(
    rows: Vec<serde_json::Value>,
) -> Vec<serde_json::Value> {
    let Some(scope) = default_project_scope_root_str() else {
        return rows;
    };
    rows.into_iter()
        .filter(|row| {
            row.get("repository")
                .and_then(|v| v.as_str())
                .map(|repo| {
                    normalize_scope_path_str(repo) == scope
                        || crate::cli_indexing::graph_repository_scope(std::path::Path::new(repo))
                            == scope
                })
                .unwrap_or(false)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn default_project_scope_root_str_uses_graph_scope() {
        if let Some(root) = default_project_scope_root() {
            assert_eq!(
                default_project_scope_root_str(),
                Some(crate::cli_indexing::graph_repository_scope(&root))
            );
        }
    }

    #[test]
    fn filter_repository_stats_to_scope_keeps_matching_repo_only() {
        if let Some(scope) = default_project_scope_root_str() {
            let rows = vec![
                serde_json::json!({ "repository": scope.clone(), "node_count": 10 }),
                serde_json::json!({
                    "repository": "/tmp/definitely-not-this-repo-xyz",
                    "node_count": 5
                }),
            ];
            let filtered = filter_repository_stats_to_scope(rows);
            assert_eq!(filtered.len(), 1);
            assert_eq!(
                filtered[0].get("repository").and_then(|v| v.as_str()),
                Some(scope.as_str())
            );
        }
    }

    #[test]
    fn default_project_scope_root_prefers_cwd_git_root() {
        // When tests run inside this repo, root must be this checkout — not sticky
        // current from ~/.cortex/project_registry.json (often another machine project).
        let cwd = std::env::current_dir().expect("cwd");
        if let Some(git_root) = crate::cli_indexing::find_git_repository_root(&cwd) {
            let root = default_project_scope_root().expect("scope root");
            assert_eq!(
                crate::cli_indexing::graph_repository_scope(&root),
                crate::cli_indexing::graph_repository_scope(&git_root),
                "cwd git root must win over sticky registry current project"
            );
        }
    }
}
