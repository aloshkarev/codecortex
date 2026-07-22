//! Resolve Rust `mod foo` / simple path layouts to `file:…` targets for IMPORTS-like edges.
//!
//! Also used to attach `mod_file` properties when a Module entity maps to a source file.

use cortex_core::{CodeEdge, EdgeKind, EntityKind, IndexedFile};
use std::collections::HashMap;
use std::path::{Path, PathBuf};

/// Resolve a Rust submodule name relative to the declaring file.
/// Tries `dir/name.rs` and `dir/name/mod.rs`.
pub fn resolve_rust_mod_file(current_file: &Path, mod_name: &str) -> Option<PathBuf> {
    if mod_name.is_empty() || mod_name.contains('/') || mod_name.contains('\\') {
        return None;
    }
    if !mod_name
        .chars()
        .all(|c| c.is_ascii_alphanumeric() || c == '_')
    {
        return None;
    }
    let parent = current_file.parent()?;
    // If current is `…/foo/mod.rs`, children live under `…/foo/`
    let base = if current_file
        .file_name()
        .and_then(|s| s.to_str())
        == Some("mod.rs")
    {
        parent.to_path_buf()
    } else if current_file
        .file_stem()
        .and_then(|s| s.to_str())
        == Some("lib")
        || current_file.file_stem().and_then(|s| s.to_str()) == Some("main")
    {
        parent.to_path_buf()
    } else {
        // `foo.rs` declaring `mod bar` → `foo/bar.rs` (Rust 2018 inline path) or sibling
        let stem = current_file.file_stem()?.to_str()?;
        let nested = parent.join(stem);
        if nested.is_dir() {
            nested
        } else {
            parent.to_path_buf()
        }
    };

    let candidates = [
        base.join(format!("{mod_name}.rs")),
        base.join(mod_name).join("mod.rs"),
    ];
    for c in candidates {
        if c.is_file() {
            return Some(c);
        }
    }
    None
}

/// Find crate root (directory containing Cargo.toml) walking up from `start`.
pub fn find_crate_root(start: &Path) -> Option<PathBuf> {
    let mut cur = if start.is_file() {
        start.parent()?.to_path_buf()
    } else {
        start.to_path_buf()
    };
    loop {
        if cur.join("Cargo.toml").is_file() {
            return Some(cur);
        }
        if !cur.pop() {
            break;
        }
    }
    None
}

/// Resolve a `use` / import path like `crate::foo::bar`, `super::baz`, or `foo::bar`
/// to an on-disk `.rs` file when unique and under the project.
pub fn resolve_rust_use_path(
    current_file: &Path,
    module_path: &str,
    project_root: &Path,
) -> Option<PathBuf> {
    let raw = module_path
        .trim()
        .trim_start_matches("pub ")
        .trim_start_matches("crate::")
        .trim_start_matches("self::");
    if raw.is_empty() || raw.starts_with("std::") || raw.starts_with("core::") || raw.starts_with("alloc::") {
        return None;
    }

    let mut segments: Vec<&str> = raw.split("::").filter(|s| !s.is_empty()).collect();
    if segments.is_empty() {
        return None;
    }
    // Drop trailing item (function/type) heuristic: if last segment is snake_case item, keep as module path
    // We try full path as modules first, then drop last segment.

    let crate_root = find_crate_root(current_file).unwrap_or_else(|| project_root.to_path_buf());
    let src_root = if crate_root.join("src").is_dir() {
        crate_root.join("src")
    } else {
        crate_root.clone()
    };

    // super:: — walk up from current module dir
    let base = if module_path.contains("super::") || raw.starts_with("super::") {
        let mut segs: Vec<&str> = module_path
            .trim()
            .trim_start_matches("pub ")
            .split("::")
            .filter(|s| !s.is_empty() && *s != "self")
            .collect();
        let mut dir = current_file.parent()?.to_path_buf();
        while segs.first() == Some(&"super") {
            segs.remove(0);
            dir = dir.parent()?.to_path_buf();
        }
        segments = segs;
        dir
    } else if module_path.contains("crate::") {
        src_root.clone()
    } else {
        // relative from current file's module dir
        current_file.parent()?.to_path_buf()
    };

    // Try progressive module paths: a/b/c.rs, a/b/c/mod.rs, then drop last segment
    let try_paths = |base: &Path, segs: &[&str]| -> Option<PathBuf> {
        if segs.is_empty() {
            return None;
        }
        let mut dir = base.to_path_buf();
        for (i, seg) in segs.iter().enumerate() {
            if !seg.chars().all(|c| c.is_ascii_alphanumeric() || c == '_') {
                return None;
            }
            if i + 1 == segs.len() {
                let file_rs = dir.join(format!("{seg}.rs"));
                if file_rs.is_file() {
                    return Some(file_rs);
                }
                let mod_rs = dir.join(seg).join("mod.rs");
                if mod_rs.is_file() {
                    return Some(mod_rs);
                }
            } else {
                dir = dir.join(seg);
            }
        }
        None
    };

    if let Some(p) = try_paths(&base, &segments) {
        return Some(p);
    }
    // Drop last segment (likely a type/fn name): crate::module::Type → module file
    if segments.len() > 1 {
        let mods = &segments[..segments.len() - 1];
        if let Some(p) = try_paths(&base, mods) {
            return Some(p);
        }
    }
    // Also try from src_root for unqualified multi-segment paths
    if base != src_root {
        if let Some(p) = try_paths(&src_root, &segments) {
            return Some(p);
        }
        if segments.len() > 1 {
            if let Some(p) = try_paths(&src_root, &segments[..segments.len() - 1]) {
                return Some(p);
            }
        }
    }
    None
}

/// For Module nodes declared in this file, if a matching `mod_name.rs` exists, set
/// `mod_file` property and emit File Contains edge from module to file (optional).
/// Also rewrites IMPORTS `module:name` to `file:…` when unique on-disk module file exists.
pub fn resolve_rust_mods_on_file(file: &mut IndexedFile, project_root: &Path) -> usize {
    let current = PathBuf::from(&file.path);
    if !file.path.ends_with(".rs") {
        return 0;
    }
    let mut resolved = 0usize;
    let file_from = crate::include_resolve::graph_file_id(project_root, &current);

    // Stamp Module entities; emit File->File IMPORTS for `mod foo;` (call neighborhood)
    let mut mod_import_edges: Vec<CodeEdge> = Vec::new();
    for node in &mut file.nodes {
        if node.kind != EntityKind::Module {
            continue;
        }
        if let Some(path) = resolve_rust_mod_file(&current, &node.name) {
            let display = if let Ok(rel) = path.strip_prefix(project_root) {
                rel.display().to_string()
            } else {
                path.display().to_string()
            };
            node.properties
                .insert("mod_file".into(), display.clone());
            let child_id = crate::include_resolve::graph_file_id(project_root, &path);
            mod_import_edges.push(CodeEdge {
                from: file_from.clone(),
                to: child_id,
                kind: EdgeKind::Imports,
                properties: HashMap::from([
                    ("module".into(), node.name.clone()),
                    ("resolved_mod".into(), path.display().to_string()),
                    ("from_mod_decl".into(), "true".into()),
                ]),
            });
            resolved += 1;
        }
    }
    for e in mod_import_edges {
        if !file
            .edges
            .iter()
            .any(|x| x.kind == EdgeKind::Imports && x.from == e.from && x.to == e.to)
        {
            file.edges.push(e);
            resolved += 1;
        }
    }

    // Rewrite IMPORTS module:foo / crate::foo::bar -> file when on-disk module file exists
    for edge in &mut file.edges {
        if edge.kind != EdgeKind::Imports {
            continue;
        }
        if edge.to.starts_with("file:") {
            continue;
        }
        let name = edge
            .properties
            .get("module")
            .cloned()
            .or_else(|| edge.to.strip_prefix("module:").map(|s| s.to_string()));
        let Some(name) = name else { continue };
        let path = resolve_rust_use_path(&current, &name, project_root).or_else(|| {
            let leaf = name
                .rsplit("::")
                .next()
                .unwrap_or(&name)
                .trim()
                .to_string();
            resolve_rust_mod_file(&current, &leaf)
        });
        if let Some(path) = path {
            let file_id = crate::include_resolve::graph_file_id(project_root, &path);
            edge.to = file_id;
            edge.properties
                .insert("resolved_mod".into(), path.display().to_string());
            resolved += 1;
        }
    }

    resolved
}

/// Helper for tests: build a Contains edge from file to module file (not always used).
#[allow(dead_code)]
pub fn module_to_file_edge(module_id: &str, file_path: &Path) -> CodeEdge {
    CodeEdge {
        from: module_id.to_string(),
        to: format!("file:{}", file_path.display()),
        kind: EdgeKind::Contains,
        properties: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn resolves_sibling_mod_rs() {
        let dir = TempDir::new().unwrap();
        let lib = dir.path().join("lib.rs");
        let foo = dir.path().join("foo.rs");
        fs::write(&lib, "mod foo;\n").unwrap();
        fs::write(&foo, "pub fn x() {}\n").unwrap();
        let got = resolve_rust_mod_file(&lib, "foo").expect("foo.rs");
        assert_eq!(got, foo);
    }

    #[test]
    fn resolves_mod_directory() {
        let dir = TempDir::new().unwrap();
        let lib = dir.path().join("lib.rs");
        let foo_dir = dir.path().join("foo");
        fs::create_dir_all(&foo_dir).unwrap();
        let foo_mod = foo_dir.join("mod.rs");
        fs::write(&lib, "mod foo;\n").unwrap();
        fs::write(&foo_mod, "").unwrap();
        let got = resolve_rust_mod_file(&lib, "foo").expect("foo/mod.rs");
        assert_eq!(got, foo_mod);
    }

    #[test]
    fn resolves_crate_path_use() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::write(root.join("Cargo.toml"), "[package]\nname=\"t\"\nversion=\"0.1.0\"\n").unwrap();
        fs::create_dir_all(root.join("src")).unwrap();
        let lib = root.join("src/lib.rs");
        let foo = root.join("src/foo.rs");
        fs::write(&lib, "mod foo;\nuse crate::foo::Bar;\n").unwrap();
        fs::write(&foo, "pub struct Bar;\n").unwrap();
        let got = resolve_rust_use_path(&lib, "crate::foo::Bar", root).expect("crate::foo");
        assert_eq!(got, foo);
        let got2 = resolve_rust_use_path(&lib, "crate::foo", root).expect("crate::foo module");
        assert_eq!(got2, foo);
    }

    #[test]
    fn resolves_super_path_use() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::write(root.join("Cargo.toml"), "[package]\nname=\"t\"\nversion=\"0.1.0\"\n").unwrap();
        fs::create_dir_all(root.join("src/sub")).unwrap();
        let lib = root.join("src/lib.rs");
        let sibling = root.join("src/util.rs");
        let nested = root.join("src/sub/mod.rs");
        fs::write(&lib, "mod util;\nmod sub;\n").unwrap();
        fs::write(&sibling, "pub fn helper() {}\n").unwrap();
        fs::write(&nested, "use super::util;\n").unwrap();
        let got = resolve_rust_use_path(&nested, "super::util", root).expect("super::util");
        assert_eq!(got, sibling);
    }

    #[test]
    fn resolves_nested_mod_path() {
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        fs::write(root.join("Cargo.toml"), "[package]\nname=\"t\"\nversion=\"0.1.0\"\n").unwrap();
        fs::create_dir_all(root.join("src/a")).unwrap();
        let lib = root.join("src/lib.rs");
        let a_mod = root.join("src/a/mod.rs");
        let b = root.join("src/a/b.rs");
        fs::write(&lib, "mod a;\n").unwrap();
        fs::write(&a_mod, "mod b;\n").unwrap();
        fs::write(&b, "pub struct T;\n").unwrap();
        let got = resolve_rust_use_path(&lib, "crate::a::b::T", root).expect("crate::a::b");
        assert_eq!(got, b);
    }

    #[test]
    fn mod_decl_emits_file_imports_edge() {
        use cortex_core::{IndexedFile, Language};
        let dir = TempDir::new().unwrap();
        let root = dir.path();
        let lib = root.join("lib.rs");
        let foo = root.join("foo.rs");
        fs::write(&lib, "mod foo;\n").unwrap();
        fs::write(&foo, "pub fn x() {}\n").unwrap();
        let mut file = IndexedFile {
            path: lib.display().to_string(),
            language: Language::Rust,
            content_hash: String::new(),
            nodes: vec![cortex_core::CodeNode {
                id: "Module:lib.rs:foo:1".into(),
                kind: EntityKind::Module,
                name: "foo".into(),
                path: Some(lib.display().to_string()),
                line_number: Some(1),
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            }],
            edges: vec![],
            parse_has_error: false,
        };
        let n = resolve_rust_mods_on_file(&mut file, root);
        assert!(n >= 1);
        let child_id = crate::include_resolve::graph_file_id(root, &foo);
        assert!(
            file.edges.iter().any(|e| {
                e.kind == EdgeKind::Imports
                    && e.to == child_id
                    && e.properties.get("from_mod_decl").map(String::as_str) == Some("true")
            }),
            "expected File IMPORTS to foo.rs, edges={:?}",
            file.edges
        );
    }
}
