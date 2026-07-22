//! Pure multi-file Rust graph quality (no FalkorDB).
//! Parse modules, mod_resolve, MemberOf, Implements dual-end rewrite.

use cortex_core::{EdgeKind, EntityKind, IndexedFile, Language};
use cortex_indexer::{implements_resolve, include_resolve, member_of_resolve, mod_resolve};
use cortex_parser::ParserRegistry;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn parse_rs(registry: &ParserRegistry, path: &Path, source: &str) -> IndexedFile {
    let parser = registry
        .parser_for_path_with_source(path, Some(source))
        .expect("rust parser");
    let parsed = parser.parse(source, path).expect("parse");
    IndexedFile {
        path: path.display().to_string(),
        language: Language::Rust,
        content_hash: String::new(),
        nodes: parsed.nodes,
        edges: parsed.edges,
            parse_has_error: false,
        }
}

#[test]
fn multifile_implements_memberof_and_mod_imports() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"mf\"\nversion = \"0.1.0\"\nedition = \"2021\"\n",
    )
    .unwrap();
    let src = root.join("src");
    fs::create_dir_all(&src).unwrap();
    fs::write(
        src.join("lib.rs"),
        "mod geom;\nmod draw;\nmod impls;\nmod util;\nmod app;\n",
    )
    .unwrap();
    fs::write(src.join("geom.rs"), "pub struct Point;\n").unwrap();
    fs::write(
        src.join("draw.rs"),
        "pub trait Drawable { fn draw(&self); }\n",
    )
    .unwrap();
    fs::write(
        src.join("impls.rs"),
        "impl crate::draw::Drawable for crate::geom::Point {\n    fn draw(&self) {}\n}\n",
    )
    .unwrap();
    fs::write(src.join("util.rs"), "pub fn helper() {}\n").unwrap();
    fs::write(
        src.join("app.rs"),
        "use crate::geom::Point;\nuse crate::util::helper;\nfn run() {\n    helper();\n    Point::draw(&Point);\n}\n",
    )
    .unwrap();

    let registry = ParserRegistry::new();
    let mut all_nodes = Vec::new();
    let mut all_implements = Vec::new();
    let mut all_edges = Vec::new();

    for name in ["lib.rs", "geom.rs", "draw.rs", "impls.rs", "util.rs", "app.rs"] {
        let path = src.join(name);
        let source = fs::read_to_string(&path).unwrap();
        let mut file = parse_rs(&registry, &path, &source);
        let _ = mod_resolve::resolve_rust_mods_on_file(&mut file, root);
        let _ = include_resolve::rewrite_file_endpoint_ids(&mut file, root);

        for n in &file.nodes {
            all_nodes.push(n.clone());
        }
        for e in file.edges.drain(..) {
            if e.kind == EdgeKind::Implements {
                all_implements.push(e);
            } else {
                all_edges.push(e);
            }
        }
        // Keep non-implements for import asserts on lib/app
        if name == "lib.rs" || name == "app.rs" {
            // re-parse imports only via side channel: push file after resolve
        }
        // Save import edges from resolved file (already drained) — re-run for lib
        let _ = name;
    }

    // Re-process lib for mod IMPORTS assert
    {
        let path = src.join("lib.rs");
        let source = fs::read_to_string(&path).unwrap();
        let mut lib = parse_rs(&registry, &path, &source);
        let _ = mod_resolve::resolve_rust_mods_on_file(&mut lib, root);
        let _ = include_resolve::rewrite_file_endpoint_ids(&mut lib, root);
        let geom_id = include_resolve::graph_file_id(root, &src.join("geom.rs"));
        assert!(
            lib.edges.iter().any(|e| {
                e.kind == EdgeKind::Imports
                    && e.to == geom_id
                    && e.properties.get("from_mod_decl").map(String::as_str) == Some("true")
            }),
            "lib.rs should IMPORTS geom.rs via mod"
        );
    }

    // Implements dual-end rewrite
    let n = implements_resolve::resolve_implements_calltargets(&all_nodes, &mut all_implements);
    assert!(
        n >= 1,
        "expected at least one IMPLEMENTS rewrite, edges={all_implements:?}"
    );
    let point = all_nodes
        .iter()
        .find(|n| n.name == "Point" && n.kind == EntityKind::Struct)
        .expect("Point");
    let draw = all_nodes
        .iter()
        .find(|n| n.name == "Drawable" && n.kind == EntityKind::Trait)
        .expect("Drawable");
    assert!(
        all_implements.iter().any(|e| e.from == point.id && e.to == draw.id),
        "Point should IMPLEMENTS Drawable, got {all_implements:?}"
    );

    // Cross-file MemberOf for draw method → Point
    let mut member_nodes: Vec<_> = all_nodes
        .iter()
        .filter(|n| {
            matches!(
                n.kind,
                EntityKind::Struct | EntityKind::Trait | EntityKind::Method
            )
        })
        .cloned()
        .collect();
    let mo = member_of_resolve::resolve_cross_file_member_of(&member_nodes);
    assert!(
        mo.iter().any(|e| {
            e.kind == EdgeKind::MemberOf
                && e.to == point.id
                && all_nodes.iter().any(|n| n.id == e.from && n.name == "draw")
        }) || member_nodes.iter().any(|n| {
            n.name == "draw"
                && n.properties.get("parent_type").map(String::as_str) == Some("Point")
        }),
        "draw method should MemberOf Point or stamp parent_type; mo={mo:?}"
    );

    // app use crate::util::helper should rewrite to file
    {
        let path = src.join("app.rs");
        let source = fs::read_to_string(&path).unwrap();
        let mut app = parse_rs(&registry, &path, &source);
        let _ = mod_resolve::resolve_rust_mods_on_file(&mut app, root);
        let util_id = include_resolve::graph_file_id(root, &src.join("util.rs"));
        assert!(
            app.edges
                .iter()
                .any(|e| e.kind == EdgeKind::Imports && e.to == util_id),
            "app should import util path, edges={:?}",
            app.edges
                .iter()
                .filter(|e| e.kind == EdgeKind::Imports)
                .collect::<Vec<_>>()
        );
        // UFCS Point::draw should carry qualifier
        assert!(
            app.edges.iter().any(|e| {
                e.kind == EdgeKind::Calls
                    && e.properties.get("callee_name").map(String::as_str) == Some("draw")
                    && e.properties.get("callee_qualifier").map(String::as_str) == Some("Point")
            }),
            "Point::draw should set callee_qualifier"
        );
    }

    // Two free helpers — no false prototype collapse (separate module already covered)
    let _ = all_edges;
    let _ = member_nodes;
}
