//! Index scope: how filesystem scan paths map to graph `repository_path` keys (FalkorDB).

use std::path::{Path, PathBuf};

/// Walk upward from `path` to find a directory containing `.git`.
pub fn find_git_repository_root(path: &Path) -> Option<PathBuf> {
    let start = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut current = Some(start.as_path());
    while let Some(dir) = current {
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}

/// Canonical graph `repository_path` for an index operation.
///
/// When no explicit override is given, uses the **scan path** (project folder), not the git
/// repository root. Branch/commit still come from [`crate::GitOperations`] on the git root.
pub fn graph_repository_path_for_index(scan_path: &Path, override_path: Option<&str>) -> String {
    if let Some(p) = override_path {
        return p.to_string();
    }
    canonical_display_path(scan_path)
}

/// Lossy canonical `PathBuf` (falls back to the input on error).
/// Single source of truth for lossy canonicalization used for keys, walks, and display.
///
/// When `path` does not exist, canonicalizes the longest existing ancestor and re-appends
/// the missing suffix so comparisons stay consistent with [`normalize_root`] (e.g. `/var` vs
/// `/private/var` on macOS).
pub(crate) fn canonicalize_lossy(path: &Path) -> PathBuf {
    if let Ok(canon) = path.canonicalize() {
        return canon;
    }

    let mut suffix = PathBuf::new();
    let mut current = path;
    while !current.exists() {
        if let Some(name) = current.file_name() {
            suffix = PathBuf::from(name).join(suffix);
        }
        current = match current.parent() {
            Some(parent) => parent,
            None => return path.to_path_buf(),
        };
    }

    current
        .canonicalize()
        .map(|canon| {
            if suffix.as_os_str().is_empty() {
                canon
            } else {
                canon.join(suffix)
            }
        })
        .unwrap_or_else(|_| path.to_path_buf())
}

/// Lossy canonical path string for stable FalkorDB `repository_path` / branch-index keys.
pub fn canonical_display_path(path: &Path) -> String {
    canonicalize_lossy(path).display().to_string()
}

/// Normalize a root (file -> parent; else the path) with lossy canonicalization.
/// Exact original semantics preserved for nonexistent paths (fallback to raw input on error).
pub fn normalize_root(path: &Path) -> PathBuf {
    if path.is_file() {
        path.parent()
            .map(|p| p.canonicalize().unwrap_or_else(|_| p.to_path_buf()))
            .unwrap_or_else(|| path.to_path_buf())
    } else {
        path.canonicalize().unwrap_or_else(|_| path.to_path_buf())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn override_wins() {
        let p = Path::new("/tmp/proj");
        assert_eq!(
            graph_repository_path_for_index(p, Some("/explicit")),
            "/explicit"
        );
    }

    #[test]
    fn default_uses_scan_path_display() {
        let dir = std::env::temp_dir().join("cortex_index_scope_test");
        let _ = std::fs::create_dir_all(&dir);
        let got = graph_repository_path_for_index(&dir, None);
        assert!(got.contains("cortex_index_scope_test"));
    }

    #[test]
    fn canonicalize_lossy_resolves_nonexistent_path_under_existing_dir() {
        let dir = std::env::temp_dir().join("cortex_canon_lossy_test");
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("src")).unwrap();
        let missing = dir.join("src").join("deleted.rs");
        let canon = canonicalize_lossy(&missing);
        let canon_src = canonicalize_lossy(&dir.join("src"));
        assert!(canon.starts_with(&canon_src));
        assert_eq!(canon.file_name().unwrap(), "deleted.rs");
    }
}
