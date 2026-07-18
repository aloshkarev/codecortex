//! Canonical repository scope for MCP graph / BranchIndex lookups.

use std::path::PathBuf;

/// Resolve optional MCP `repo_path` to the canonical graph `repository_path` key.
///
/// `None`, empty, `"."`, and relative cwd strings are canonicalized to the same
/// absolute key that indexing writes via [`cortex_core::graph_repository_path_for_index`].
pub(crate) fn resolve_repo_scope(repo_path: Option<&str>) -> String {
    let path: PathBuf = match repo_path.map(str::trim).filter(|s| !s.is_empty()) {
        Some(p) => PathBuf::from(p),
        None => std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
    };
    cortex_core::graph_repository_path_for_index(&path, None)
}

/// Default repository scope: canonical graph key for the current working directory.
pub(crate) fn default_repo_path() -> String {
    resolve_repo_scope(None)
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::graph_repository_path_for_index;
    use std::env;
    use std::path::Path;

    fn expected_canonical(path: &Path) -> String {
        graph_repository_path_for_index(path, None)
    }

    #[test]
    fn default_repo_path_is_absolute_canonical() {
        let got = default_repo_path();
        let cwd = env::current_dir().expect("cwd");
        let want = expected_canonical(&cwd);
        assert_eq!(got, want);
        assert!(
            Path::new(&got).is_absolute(),
            "expected absolute path, got {got}"
        );
    }

    #[test]
    fn resolve_none_matches_default() {
        assert_eq!(resolve_repo_scope(None), default_repo_path());
    }

    #[test]
    fn resolve_dot_matches_default() {
        assert_eq!(resolve_repo_scope(Some(".")), default_repo_path());
    }

    #[test]
    fn resolve_empty_matches_default() {
        assert_eq!(resolve_repo_scope(Some("")), default_repo_path());
        assert_eq!(resolve_repo_scope(Some("   ")), default_repo_path());
    }

    #[test]
    fn resolve_absolute_matches_graph_key() {
        let cwd = env::current_dir().expect("cwd");
        let got = resolve_repo_scope(Some(&cwd.to_string_lossy()));
        let want = expected_canonical(&cwd);
        assert_eq!(got, want);
    }

    #[test]
    fn resolve_relative_matches_absolute_key() {
        let cwd = env::current_dir().expect("cwd");
        let parent = cwd.parent().expect("parent");
        let from_relative = resolve_repo_scope(Some(".."));
        let from_absolute = resolve_repo_scope(Some(&parent.to_string_lossy()));
        assert_eq!(from_relative, from_absolute);
    }
}
