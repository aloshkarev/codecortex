//! Stable entity/file ids matching cortex-parser conventions.

use cortex_core::EntityKind;
use std::path::Path;

pub fn file_id(path: &Path) -> String {
    format!("file:{}", path.display())
}

pub fn entity_id(kind: &EntityKind, path: &Path, name: &str, line: u32) -> String {
    format!(
        "{}:{}:{}:{}",
        kind.cypher_label(),
        path.display(),
        name,
        line
    )
}
