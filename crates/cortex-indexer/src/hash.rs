use sha2::{Digest, Sha256};

pub fn content_sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

pub fn file_hash(content: &str) -> String {
    content_sha256_hex(content.as_bytes())
}

/// Sentinel hash for tombstoned paths included in branch watermarks.
pub const TOMBSTONE_WATERMARK_HASH: &str = "deleted";

/// Branch file-hash watermark from indexed pairs plus deleted paths (cache invalidation).
pub fn path_hash_watermark_with_deletions<'a>(
    indexed: impl IntoIterator<Item = (&'a str, &'a str)>,
    deleted_paths: impl IntoIterator<Item = &'a str>,
) -> String {
    let mut pairs: Vec<(&str, &str)> = indexed.into_iter().collect();
    for path in deleted_paths {
        pairs.push((path, TOMBSTONE_WATERMARK_HASH));
    }
    path_hash_watermark(pairs)
}

pub fn path_hash_watermark<'a>(pairs: impl IntoIterator<Item = (&'a str, &'a str)>) -> String {
    let mut pairs: Vec<_> = pairs.into_iter().collect();
    pairs.sort_unstable_by(|a, b| a.0.cmp(b.0));
    let mut hasher = Sha256::new();
    for (path, hash) in pairs {
        hasher.update(path.as_bytes());
        hasher.update(b"\0");
        hasher.update(hash.as_bytes());
        hasher.update(b"\0");
    }
    format!("{:x}", hasher.finalize())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn watermark_changes_when_paths_deleted() {
        let indexed = [("/repo/src/keep.rs", "hash-keep")];
        let without = path_hash_watermark_with_deletions(indexed.iter().copied(), std::iter::empty());
        let with_delete = path_hash_watermark_with_deletions(
            indexed.iter().copied(),
            ["/repo/src/removed.rs"],
        );
        assert_ne!(without, with_delete);
    }

    #[test]
    fn tombstone_marker_is_stable() {
        assert_eq!(TOMBSTONE_WATERMARK_HASH, "deleted");
    }
}
