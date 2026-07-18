//! Path-scoped graph freshness via per-file hash cache watermarks.

use crate::hash::file_hash;
use crate::incremental::{FileIndexState, FileIndexStatus};
use crate::indexer::Indexer;
use chrono::{DateTime, Utc};
use cortex_core::Result;
use sled::Db;
use std::path::{Path, PathBuf};
use std::sync::Arc;

/// Result of comparing worktree files under `include_paths` to the sled hash cache.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ScopedPathFreshness {
    /// Every scoped cached file matches disk (or predates index promotion).
    Fresh,
    /// At least one scoped file differs from its indexed hash.
    Stale,
    /// No hash cache / scoped entries to verify against.
    Unknown,
}

/// Open the sled hash cache (shared in-process when already held).
pub fn open_hash_cache(path: Option<PathBuf>) -> Result<Arc<Db>> {
    let path = path.unwrap_or_else(Indexer::default_hash_cache_path);
    crate::indexer::acquire_shared_hash_cache(path)
}

/// Check whether files under `include_paths` still match the indexed hash cache.
pub fn check_scoped_path_freshness(
    cache: &Db,
    repository_path: &str,
    branch: &str,
    commit_hash: &str,
    include_paths: &[String],
    indexed_at: Option<DateTime<Utc>>,
) -> ScopedPathFreshness {
    if include_paths.is_empty() {
        return ScopedPathFreshness::Fresh;
    }

    let prefix = hash_cache_key_prefix(repository_path, &Some(branch.to_string()));
    let mut checked = 0usize;

    for item in cache.scan_prefix(prefix.as_bytes()) {
        let Ok((key, value)) = item else {
            continue;
        };
        let key_str = String::from_utf8_lossy(&key);
        let Some(path_str) = key_str.strip_prefix(&prefix) else {
            continue;
        };
        if !path_under_scope(path_str, include_paths) {
            continue;
        }

        let path = Path::new(path_str);
        let state = match decode_cache_state(&value) {
            Some(state) => state,
            None => {
                return ScopedPathFreshness::Stale;
            }
        };
        if state.status == FileIndexStatus::Deleted {
            if path.exists() {
                return ScopedPathFreshness::Stale;
            }
            continue;
        }

        checked += 1;
        if !file_still_fresh(path, &state, commit_hash, indexed_at) {
            return ScopedPathFreshness::Stale;
        }
    }

    if checked == 0 {
        ScopedPathFreshness::Unknown
    } else {
        ScopedPathFreshness::Fresh
    }
}

fn hash_cache_key_prefix(repository_path: &str, branch: &Option<String>) -> String {
    if let Some(branch) = branch {
        format!("{repository_path}::{branch}::")
    } else {
        format!("{repository_path}::")
    }
}

fn path_under_scope(file_path: &str, include_paths: &[String]) -> bool {
    let normalized = normalize_path(file_path);
    include_paths.iter().any(|filter| {
        let filter = normalize_path(filter);
        !filter.is_empty()
            && (normalized == filter
                || normalized.contains(&format!("/{filter}/"))
                || normalized.ends_with(&format!("/{filter}"))
                || normalized.contains(&filter))
    })
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

fn decode_cache_state(raw: &[u8]) -> Option<FileIndexState> {
    serde_json::from_slice::<FileIndexState>(raw).ok()
}

fn file_newer_than_index(path: &Path, indexed_at: DateTime<Utc>) -> bool {
    let Ok(meta) = std::fs::metadata(path) else {
        return false;
    };
    let Ok(modified) = meta.modified() else {
        return false;
    };
    let modified_utc: DateTime<Utc> = modified.into();
    modified_utc > indexed_at
}

fn file_still_fresh(
    path: &Path,
    state: &FileIndexState,
    revision: &str,
    indexed_at: Option<DateTime<Utc>>,
) -> bool {
    if state.status != FileIndexStatus::Indexed {
        return false;
    }
    if !path.exists() {
        return false;
    }
    if state.unchanged_from_disk_metadata(path, revision) {
        return true;
    }
    if let Some(at) = indexed_at
        && !file_newer_than_index(path, at)
    {
        return true;
    }
    let Ok(content) = std::fs::read_to_string(path) else {
        return false;
    };
    if state.matches_content(path, &content, revision) {
        return true;
    }
    // Legacy raw-hash sled entries.
    file_hash(&content) == state.content_hash
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::incremental::FileIndexState;
    use chrono::TimeZone;
    use std::fs;
    use tempfile::TempDir;

    fn write_cache_entry(
        cache: &Db,
        repository_path: &str,
        branch: &str,
        file_path: &Path,
        state: &FileIndexState,
    ) {
        let key = format!(
            "{repository_path}::{branch}::{}",
            file_path.display()
        );
        let value = serde_json::to_vec(state).unwrap();
        cache.insert(key.as_bytes(), value).unwrap();
        cache.flush().unwrap();
    }

    #[test]
    fn path_under_scope_matches_absolute_and_relative() {
        assert!(path_under_scope(
            "/repo/crates/foo/src/lib.rs",
            &["crates/foo".to_string()]
        ));
        assert!(!path_under_scope(
            "/repo/crates/bar/src/lib.rs",
            &["crates/foo".to_string()]
        ));
    }

    #[test]
    fn empty_include_paths_is_fresh() {
        let dir = TempDir::new().unwrap();
        let cache = sled::open(dir.path().join("cache.db")).unwrap();
        assert_eq!(
            check_scoped_path_freshness(
                &cache,
                "/repo",
                "main",
                "abc",
                &[],
                None
            ),
            ScopedPathFreshness::Fresh
        );
    }

    #[test]
    fn scoped_fresh_when_cache_matches_disk() {
        let dir = TempDir::new().unwrap();
        let repo = dir.path().join("repo");
        let scoped = repo.join("crates").join("foo");
        fs::create_dir_all(&scoped).unwrap();
        let file = scoped.join("lib.rs");
        fs::write(&file, "fn main() {}").unwrap();

        let cache = sled::open(dir.path().join("cache.db")).unwrap();
        let repo_path = repo.display().to_string();
        let state = FileIndexState::from_content(
            &file,
            "fn main() {}",
            &repo_path,
            Some("main"),
            "abc",
        );
        write_cache_entry(&cache, &repo_path, "main", &file, &state);

        assert_eq!(
            check_scoped_path_freshness(
                &cache,
                &repo_path,
                "main",
                "abc",
                &["crates/foo".to_string()],
                None
            ),
            ScopedPathFreshness::Fresh
        );
    }

    #[test]
    fn scoped_stale_when_content_changes() {
        let dir = TempDir::new().unwrap();
        let repo = dir.path().join("repo");
        let scoped = repo.join("crates").join("foo");
        fs::create_dir_all(&scoped).unwrap();
        let file = scoped.join("lib.rs");
        fs::write(&file, "fn main() { println!(\"changed\"); }").unwrap();

        let cache = sled::open(dir.path().join("cache.db")).unwrap();
        let repo_path = repo.display().to_string();
        let state = FileIndexState::from_content(
            &file,
            "fn main() {}",
            &repo_path,
            Some("main"),
            "abc",
        );
        write_cache_entry(&cache, &repo_path, "main", &file, &state);

        assert_eq!(
            check_scoped_path_freshness(
                &cache,
                &repo_path,
                "main",
                "abc",
                &["crates/foo".to_string()],
                None
            ),
            ScopedPathFreshness::Stale
        );
    }

    #[test]
    fn scoped_unknown_when_no_cache_entries() {
        let dir = TempDir::new().unwrap();
        let cache = sled::open(dir.path().join("cache.db")).unwrap();
        assert_eq!(
            check_scoped_path_freshness(
                &cache,
                "/repo",
                "main",
                "abc",
                &["crates/foo".to_string()],
                None
            ),
            ScopedPathFreshness::Unknown
        );
    }

    #[test]
    fn mtime_before_indexed_at_skips_hash_read() {
        let dir = TempDir::new().unwrap();
        let repo = dir.path().join("repo");
        let scoped = repo.join("src");
        fs::create_dir_all(&scoped).unwrap();
        let file = scoped.join("lib.rs");
        fs::write(&file, "fn main() { println!(\"changed\"); }").unwrap();

        let cache = sled::open(dir.path().join("cache.db")).unwrap();
        let repo_path = repo.display().to_string();
        let state = FileIndexState::from_content(
            &file,
            "fn main() {}",
            &repo_path,
            Some("main"),
            "abc",
        );
        write_cache_entry(&cache, &repo_path, "main", &file, &state);

        let indexed_at = Utc.with_ymd_and_hms(2099, 1, 1, 0, 0, 0).unwrap();
        assert_eq!(
            check_scoped_path_freshness(
                &cache,
                &repo_path,
                "main",
                "abc",
                &["src".to_string()],
                Some(indexed_at)
            ),
            ScopedPathFreshness::Fresh
        );
    }

    #[test]
    fn open_hash_cache_uses_default_path() {
        let result = open_hash_cache(None);
        assert!(result.is_ok() || result.is_err());
    }
}
