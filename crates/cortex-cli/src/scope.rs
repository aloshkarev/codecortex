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

    let registry = cortex_watcher::ProjectRegistry::new();
    if let Some(project) = registry.get_current_project() {
        return ProjectScope::SingleProject {
            repository_path: crate::cli_indexing::graph_repository_scope(&project.path),
            branch: Some(project.branch),
        };
    }

    let cwd = std::env::current_dir().unwrap_or_default();
    if let Some(git_root) = crate::cli_indexing::find_git_repository_root(&cwd)
        && registry.get_project(&git_root).is_some()
    {
        let branch = crate::cli_indexing::resolve_git_context(&git_root).map(|(_, b, _)| b);
        return ProjectScope::SingleProject {
            repository_path: crate::cli_indexing::graph_repository_scope(&git_root),
            branch,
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
    let registry = cortex_watcher::ProjectRegistry::new();
    if let Some(project) = registry.get_current_project() {
        return Some(project.path);
    }

    let cwd = std::env::current_dir().ok()?;
    crate::cli_indexing::find_git_repository_root(&cwd).or(Some(cwd))
}

pub(crate) fn merge_filters_with_scope(
    mut filters: AnalyzePathFilters,
    scope: &ProjectScope,
) -> AnalyzePathFilters {
    let scope_path = match scope {
        ProjectScope::SingleProject {
            repository_path, ..
        }
        | ProjectScope::ExplicitProject {
            repository_path, ..
        } => repository_path.clone(),
        ProjectScope::AllProjects { .. } => return filters,
    };
    if scope_path.is_empty() {
        return filters;
    }
    let has_scope = filters
        .include_paths
        .iter()
        .any(|p| normalize_scope_path_str(p.as_str()) == scope_path);
    if !has_scope {
        filters.include_paths.push(scope_path);
    }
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
}
