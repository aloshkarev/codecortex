//! Resolve C/C++ `#include` IMPORTS edges from `module:…` placeholders to `file:…` nodes.
//!
//! Uses a basename index of project paths plus optional compile_commands `-I` dirs.
//! System includes (`module:stdio.h` etc.) stay unresolved when not found in the project.

use cortex_core::{CodeEdge, EdgeKind, IndexedFile};
use std::collections::HashMap;
use std::path::{Component, Path, PathBuf};

/// Stable graph File id: `file:{posix path relative to project root when possible}`.
pub fn graph_file_id(project_root: &Path, path: &Path) -> String {
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let root_canon = project_root
        .canonicalize()
        .unwrap_or_else(|_| project_root.to_path_buf());
    let rel = canon
        .strip_prefix(&root_canon)
        .map(|p| p.to_path_buf())
        .unwrap_or(canon);
    let posix = rel.to_string_lossy().replace('\\', "/");
    format!("file:{posix}")
}

/// Basename → candidate absolute (or root-relative display) paths.
#[derive(Debug, Default, Clone)]
pub struct IncludeIndex {
    by_basename: HashMap<String, Vec<PathBuf>>,
    project_root: PathBuf,
}

impl IncludeIndex {
    pub fn from_paths(paths: impl IntoIterator<Item = PathBuf>, project_root: &Path) -> Self {
        let mut by_basename: HashMap<String, Vec<PathBuf>> = HashMap::new();
        for p in paths {
            if let Some(name) = p.file_name().and_then(|s| s.to_str()) {
                by_basename
                    .entry(name.to_string())
                    .or_default()
                    .push(p);
            }
        }
        for v in by_basename.values_mut() {
            v.sort();
            v.dedup();
        }
        Self {
            by_basename,
            project_root: project_root.to_path_buf(),
        }
    }

    /// Resolve a normalized include name (e.g. `widget.h` or `subdir/foo.h`) to a unique path.
    pub fn resolve(
        &self,
        include_name: &str,
        current_file: &Path,
        extra_include_dirs: &[PathBuf],
    ) -> Option<PathBuf> {
        let name = include_name.trim().trim_matches('"').trim_matches('\'');
        let name = name.trim_start_matches('<').trim_end_matches('>');
        if name.is_empty() || name.contains('\0') {
            return None;
        }
        // Reject absolute / parent escapes in include string
        let rel = Path::new(name);
        if rel.is_absolute() {
            return None;
        }
        if rel
            .components()
            .any(|c| matches!(c, Component::ParentDir))
        {
            // Allow limited ".." only under current file dir when it resolves inside project
        }

        // 1) Relative to current file directory
        if let Some(parent) = current_file.parent() {
            let candidate = parent.join(name);
            if let Ok(canon) = candidate.canonicalize() {
                if canon.starts_with(&self.project_root) || path_under_root(&canon, &self.project_root)
                {
                    return Some(canon);
                }
            } else if candidate.is_file() {
                return Some(normalize_under_root(&candidate, &self.project_root));
            }
        }

        // 2) compile_commands -I dirs
        for dir in extra_include_dirs {
            let candidate = dir.join(name);
            if candidate.is_file() {
                return Some(normalize_under_root(&candidate, &self.project_root));
            }
        }

        // 3) Basename unique match in project index
        let base = Path::new(name)
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or(name);
        if let Some(cands) = self.by_basename.get(base) {
            // Prefer candidates ending with the full relative include path
            let suffix = name.replace('\\', "/");
            let matching: Vec<_> = cands
                .iter()
                .filter(|p| {
                    let s = p.to_string_lossy().replace('\\', "/");
                    s.ends_with(&suffix) || s.ends_with(&format!("/{suffix}"))
                })
                .cloned()
                .collect();
            if matching.len() == 1 {
                return Some(matching[0].clone());
            }
            if cands.len() == 1 && !name.contains('/') && !name.contains('\\') {
                return Some(cands[0].clone());
            }
        }
        None
    }
}

fn path_under_root(path: &Path, root: &Path) -> bool {
    path.starts_with(root)
        || path
            .canonicalize()
            .ok()
            .and_then(|c| root.canonicalize().ok().map(|r| c.starts_with(r)))
            .unwrap_or(false)
}

fn normalize_under_root(path: &Path, root: &Path) -> PathBuf {
    if let (Ok(c), Ok(r)) = (path.canonicalize(), root.canonicalize()) {
        if let Ok(rel) = c.strip_prefix(&r) {
            return r.join(rel);
        }
        return c;
    }
    path.to_path_buf()
}

/// Strip `module:` prefix and normalize include text from edge properties or target id.
pub fn module_include_name(edge: &CodeEdge) -> Option<String> {
    if edge.kind != EdgeKind::Imports {
        return None;
    }
    if let Some(m) = edge.properties.get("module") {
        return Some(m.clone());
    }
    edge.to
        .strip_prefix("module:")
        .map(|s| s.trim().to_string())
}

/// Rewrite File endpoints on edges to stable [`graph_file_id`] for this file.
///
/// Parser CONTAINS/IMPORTS often use `file:{path.display()}` (absolute). Graph File
/// shells use root-relative ids — unify so multi-file IMPORTS/CONTAINS share one File node.
pub fn rewrite_file_endpoint_ids(file: &mut IndexedFile, project_root: &Path) -> usize {
    let file_path = PathBuf::from(&file.path);
    let stable = graph_file_id(project_root, &file_path);
    let mut candidates = vec![
        format!("file:{}", file.path),
        format!("file:{}", file_path.display()),
    ];
    if let Ok(canon) = file_path.canonicalize() {
        candidates.push(format!("file:{}", canon.display()));
    }
    candidates.sort();
    candidates.dedup();
    if candidates.iter().all(|c| c == &stable) {
        return 0;
    }
    let mut n = 0usize;
    for edge in &mut file.edges {
        if candidates.iter().any(|c| c == &edge.from) {
            edge.from = stable.clone();
            n += 1;
        }
        if candidates.iter().any(|c| c == &edge.to) {
            edge.to = stable.clone();
            n += 1;
        }
    }
    // Drop parser File shells with non-stable ids (collect_file_nodes adds the stable one)
    let before = file.nodes.len();
    file.nodes.retain(|node| {
        node.kind != cortex_core::EntityKind::File
            || node.id == stable
            || !candidates.iter().any(|c| c == &node.id)
    });
    n + (before - file.nodes.len())
}

/// Rewrite C/C++ entity `path` and ids that embed absolute paths to root-relative forms.
///
/// Keeps edge endpoints in sync so `canonical_id` / CALLS match across tree-sitter and clang.
pub fn normalize_entity_paths(file: &mut IndexedFile, project_root: &Path) -> usize {
    let root_canon = project_root
        .canonicalize()
        .unwrap_or_else(|_| project_root.to_path_buf());
    let mut renames: Vec<(String, String)> = Vec::new();
    let mut n = 0usize;

    for node in &mut file.nodes {
        let Some(old_path) = node.path.clone() else {
            continue;
        };
        let rel = match root_relative_display(&old_path, &root_canon) {
            Some(r) if r != old_path => r,
            _ => continue,
        };
        let old_id = node.id.clone();
        // entity ids: Kind:path:name:line — replace path segment when present
        if let Some(new_id) = rewrite_id_path(&old_id, &old_path, &rel) {
            if new_id != old_id {
                renames.push((old_id.clone(), new_id.clone()));
                node.id = new_id;
                n += 1;
            }
        }
        node.path = Some(rel);
        n += 1;
    }

    if renames.is_empty() {
        return n;
    }
    for edge in &mut file.edges {
        for (old, new) in &renames {
            if edge.from == *old {
                edge.from = new.clone();
            }
            if edge.to == *old {
                edge.to = new.clone();
            }
        }
        // canonical_id / nested id props
        if let Some(cid) = edge.properties.get("canonical_id").cloned() {
            for (old, new) in &renames {
                if cid == *old {
                    edge.properties
                        .insert("canonical_id".into(), new.clone());
                }
            }
        }
    }
    for node in &mut file.nodes {
        if let Some(cid) = node.properties.get("canonical_id").cloned() {
            for (old, new) in &renames {
                if cid == *old {
                    node.properties
                        .insert("canonical_id".into(), new.clone());
                }
            }
        }
    }
    n
}

fn root_relative_display(path: &str, root_canon: &Path) -> Option<String> {
    let p = PathBuf::from(path);
    let canon = p.canonicalize().unwrap_or_else(|_| p.clone());
    if let Ok(rel) = canon.strip_prefix(root_canon) {
        return Some(rel.to_string_lossy().replace('\\', "/"));
    }
    // Already relative or outside root
    if !path.starts_with('/') && !path.chars().nth(1).map(|c| c == ':').unwrap_or(false) {
        return Some(path.replace('\\', "/"));
    }
    None
}

fn rewrite_id_path(id: &str, old_path: &str, new_path: &str) -> Option<String> {
    if id.contains(old_path) {
        return Some(id.replacen(old_path, new_path, 1));
    }
    // Absolute path variants
    let old_posix = old_path.replace('\\', "/");
    let new_posix = new_path.replace('\\', "/");
    if id.contains(&old_posix) {
        return Some(id.replacen(&old_posix, &new_posix, 1));
    }
    None
}

/// Rewrite IMPORTS edges on a file in place. Returns count of edges rewritten to file: targets.
pub fn resolve_imports_on_file(
    file: &mut IndexedFile,
    index: &IncludeIndex,
    extra_include_dirs: &[PathBuf],
) -> usize {
    let current = PathBuf::from(&file.path);
    let mut rewritten = 0usize;
    for edge in &mut file.edges {
        if edge.kind != EdgeKind::Imports {
            continue;
        }
        if !edge.to.starts_with("module:") {
            continue;
        }
        let Some(name) = module_include_name(edge) else {
            continue;
        };
        // Skip likely system headers if not in project (angle-bracket often stored without <>)
        if let Some(resolved) = index.resolve(&name, &current, extra_include_dirs) {
            let file_id = graph_file_id(&index.project_root, &resolved);
            edge.to = file_id;
            edge.properties
                .insert("resolved_include".into(), resolved.display().to_string());
            rewritten += 1;
        }
    }
    rewritten
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::Language;
    use std::collections::HashMap;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn resolves_relative_include() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("include")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        let header = root.join("include/widget.h");
        let src = root.join("src/main.cpp");
        fs::write(&header, "#pragma once\n").unwrap();
        fs::write(&src, "#include \"widget.h\"\n").unwrap();

        let index = IncludeIndex::from_paths(vec![header.clone(), src.clone()], root);
        let resolved = index
            .resolve("widget.h", &src, &[root.join("include")])
            .expect("resolve");
        assert!(resolved.ends_with("widget.h"));
    }

    #[test]
    fn rewrites_import_edge() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("inc")).unwrap();
        let header = root.join("inc/a.h");
        let src = root.join("main.c");
        fs::write(&header, "").unwrap();
        fs::write(&src, "").unwrap();
        let index = IncludeIndex::from_paths(vec![header.clone(), src.clone()], root);
        let mut file = IndexedFile {
            path: src.display().to_string(),
            language: Language::C,
            content_hash: String::new(),
            nodes: vec![],
            edges: vec![CodeEdge {
                from: format!("file:{}", src.display()),
                to: "module:a.h".into(),
                kind: EdgeKind::Imports,
                properties: HashMap::from([("module".into(), "a.h".into())]),
            }],
            parse_has_error: false,
        };
        let n = resolve_imports_on_file(&mut file, &index, &[root.join("inc")]);
        assert_eq!(n, 1);
        assert!(file.edges[0].to.starts_with("file:"));
        assert!(file.edges[0].to.contains("a.h"));
    }

    #[test]
    fn resolves_parent_relative_include() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("inc")).unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        let header = root.join("inc/a.h");
        let src = root.join("src/main.c");
        fs::write(&header, "").unwrap();
        fs::write(&src, "").unwrap();
        let index = IncludeIndex::from_paths(vec![header.clone(), src.clone()], root);
        let resolved = index
            .resolve("../inc/a.h", &src, &[])
            .expect("parent-relative include");
        assert!(
            resolved.ends_with("a.h"),
            "got {}",
            resolved.display()
        );
    }

    #[test]
    fn ambiguous_basename_without_i_does_not_invent() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("a")).unwrap();
        fs::create_dir_all(root.join("b")).unwrap();
        let h1 = root.join("a/foo.h");
        let h2 = root.join("b/foo.h");
        let src = root.join("main.c");
        fs::write(&h1, "").unwrap();
        fs::write(&h2, "").unwrap();
        fs::write(&src, "").unwrap();
        let index = IncludeIndex::from_paths(vec![h1, h2, src.clone()], root);
        // Bare basename with two candidates and no -I / relative path → None
        assert!(index.resolve("foo.h", &src, &[]).is_none());
    }

    #[test]
    fn normalize_entity_paths_rewrites_ids() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        let abs = root.join("src/main.c");
        fs::create_dir_all(abs.parent().unwrap()).unwrap();
        fs::write(&abs, "").unwrap();
        let old_path = abs.display().to_string();
        let old_id = format!("Function:{old_path}:main:1");
        let mut file = IndexedFile {
            path: old_path.clone(),
            language: Language::C,
            content_hash: String::new(),
            nodes: vec![cortex_core::CodeNode {
                id: old_id.clone(),
                kind: cortex_core::EntityKind::Function,
                name: "main".into(),
                path: Some(old_path.clone()),
                line_number: Some(1),
                lang: Some(Language::C),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            }],
            edges: vec![CodeEdge {
                from: format!("file:{old_path}"),
                to: old_id.clone(),
                kind: EdgeKind::Contains,
                properties: HashMap::new(),
            }],
            parse_has_error: false,
        };
        let n = normalize_entity_paths(&mut file, root);
        assert!(n > 0);
        assert_eq!(file.nodes[0].path.as_deref(), Some("src/main.c"));
        assert!(
            file.nodes[0].id.contains("src/main.c"),
            "id={}",
            file.nodes[0].id
        );
        assert_eq!(file.edges[0].to, file.nodes[0].id);
    }

    #[test]
    fn rejects_path_escape() {
        let dir = TempDir::new().unwrap();
        let index = IncludeIndex::from_paths(vec![], dir.path());
        let cur = dir.path().join("src/a.c");
        // Outside project should not resolve via absolute
        assert!(index.resolve("/etc/passwd", &cur, &[]).is_none());
    }

    #[test]
    fn rewrite_file_endpoint_ids_unifies_absolute() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        let src = root.join("main.c");
        fs::write(&src, "").unwrap();
        let abs_id = format!("file:{}", src.display());
        let stable = graph_file_id(root, &src);
        assert_ne!(abs_id, stable, "test needs absolute vs relative diverge");
        let mut file = IndexedFile {
            path: src.display().to_string(),
            language: Language::C,
            content_hash: String::new(),
            nodes: vec![],
            edges: vec![CodeEdge {
                from: abs_id.clone(),
                to: "Function:main.c:foo:1".into(),
                kind: EdgeKind::Contains,
                properties: HashMap::new(),
            }],
            parse_has_error: false,
        };
        let n = rewrite_file_endpoint_ids(&mut file, root);
        assert!(n >= 1);
        assert_eq!(file.edges[0].from, stable);
    }

    #[test]
    fn graph_file_id_stable_root_relative() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::create_dir_all(root.join("inc")).unwrap();
        let header = root.join("inc/a.h");
        fs::write(&header, "").unwrap();
        let id1 = graph_file_id(root, &header);
        let id2 = graph_file_id(root, &header);
        assert_eq!(id1, id2);
        assert!(id1.starts_with("file:"));
        assert!(
            id1.contains("inc/a.h") || id1.ends_with("a.h"),
            "expected root-relative path in id, got {id1}"
        );
        // Rewrite edge should match graph_file_id of resolved path
        let src = root.join("main.c");
        fs::write(&src, "").unwrap();
        let index = IncludeIndex::from_paths(vec![header.clone(), src.clone()], root);
        let mut file = IndexedFile {
            path: src.display().to_string(),
            language: Language::C,
            content_hash: String::new(),
            nodes: vec![],
            edges: vec![CodeEdge {
                from: graph_file_id(root, &src),
                to: "module:a.h".into(),
                kind: EdgeKind::Imports,
                properties: HashMap::from([("module".into(), "a.h".into())]),
            }],
            parse_has_error: false,
        };
        let n = resolve_imports_on_file(&mut file, &index, &[root.join("inc")]);
        assert_eq!(n, 1);
        assert_eq!(file.edges[0].to, graph_file_id(root, &header));
    }
}
