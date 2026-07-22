//! Pure multi-file C graph quality (no FalkorDB).
//! Include resolve, prototype_link, static isolation, same-file CALL→def.

use cortex_core::{EntityKind, IndexedFile, Language};
use cortex_indexer::{include_resolve, prototype_link};
use cortex_parser::ParserRegistry;
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::TempDir;

fn parse_c(registry: &ParserRegistry, path: &Path, source: &str) -> IndexedFile {
    let parser = registry
        .parser_for_path_with_source(path, Some(source))
        .expect("c parser");
    let parsed = parser.parse(source, path).expect("parse");
    IndexedFile {
        path: path.display().to_string(),
        language: Language::C,
        content_hash: String::new(),
        nodes: parsed.nodes,
        edges: parsed.edges,
            parse_has_error: false,
        }
}

#[test]
fn multifile_include_prototype_static() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let inc = root.join("include");
    let src = root.join("src");
    fs::create_dir_all(&inc).unwrap();
    fs::create_dir_all(&src).unwrap();

    fs::write(
        inc.join("types.h"),
        "typedef struct { int n; char buf[8]; } Box;\n",
    )
    .unwrap();
    fs::write(
        inc.join("api.h"),
        "#include \"types.h\"\nint api_add(int a, int b);\n",
    )
    .unwrap();
    fs::write(
        src.join("api.c"),
        "#include \"api.h\"\nstatic void helper(void) {}\nint api_add(int a, int b) { helper(); return a + b; }\n",
    )
    .unwrap();
    fs::write(
        src.join("main.c"),
        "#include \"api.h\"\nint main(void) { return api_add(1, 2); }\n",
    )
    .unwrap();
    fs::write(
        src.join("other.c"),
        "static void helper(void) {}\nvoid other(void) { helper(); }\n",
    )
    .unwrap();

    let registry = ParserRegistry::new();
    let mut all_nodes = Vec::new();
    let mut all_files = Vec::new();
    let paths = [
        src.join("api.c"),
        src.join("main.c"),
        src.join("other.c"),
        inc.join("api.h"),
        inc.join("types.h"),
    ];
    let index = include_resolve::IncludeIndex::from_paths(
        paths.iter().cloned().collect::<Vec<_>>(),
        root,
    );
    let extra = [inc.clone()];

    let mut main_file = parse_c(
        &registry,
        &src.join("main.c"),
        &fs::read_to_string(src.join("main.c")).unwrap(),
    );
    let n_imp = include_resolve::resolve_imports_on_file(&mut main_file, &index, &extra);
    assert!(n_imp >= 1, "main.c should resolve include api.h");
    let _ = include_resolve::rewrite_file_endpoint_ids(&mut main_file, root);
    let api_h_id = include_resolve::graph_file_id(root, &inc.join("api.h"));
    assert!(
        main_file
            .edges
            .iter()
            .any(|e| e.kind == cortex_core::EdgeKind::Imports && e.to == api_h_id),
        "IMPORTS should target file:api.h, got {:?}",
        main_file.edges
    );

    for p in &paths {
        let source = fs::read_to_string(p).unwrap();
        let mut f = parse_c(&registry, p, &source);
        let _ = include_resolve::resolve_imports_on_file(&mut f, &index, &extra);
        all_nodes.extend(f.nodes.clone());
        all_files.push(f);
    }

    // Prototype link: unique api_add def
    let linked = prototype_link::link_prototypes_to_definitions(&mut all_nodes);
    assert!(linked >= 1, "api_add proto should link to def");
    let proto = all_nodes
        .iter()
        .find(|n| {
            n.name == "api_add"
                && n.properties.get("is_prototype").map(String::as_str) == Some("true")
        })
        .expect("prototype");
    let def = all_nodes
        .iter()
        .find(|n| {
            n.name == "api_add"
                && n.properties.get("is_definition").map(String::as_str) == Some("true")
        })
        .expect("definition");
    assert_eq!(
        proto.properties.get("canonical_id"),
        Some(&def.id),
        "canonical_id should be definition"
    );

    // Static helpers: must be stamped is_static and never share canonical_id
    let helpers: Vec<_> = all_nodes
        .iter()
        .filter(|n| n.name == "helper" && n.kind == EntityKind::Function)
        .collect();
    assert!(helpers.len() >= 2, "two static helpers expected");
    for h in &helpers {
        assert_eq!(
            h.properties.get("is_static").map(String::as_str),
            Some("true"),
            "static helper must be stamped is_static, got {:?}",
            h.properties
        );
        assert!(
            h.properties.get("canonical_id").is_none(),
            "static helpers must not get cross-file canonical_id"
        );
    }

    // Same-file CALLS: api_add body → helper (local static def id)
    let api_file = all_files
        .iter()
        .find(|f| f.path.contains("api.c"))
        .expect("api.c file");
    let helper_def = api_file
        .nodes
        .iter()
        .find(|n| {
            n.name == "helper"
                && n.kind == EntityKind::Function
                && n.properties.get("is_static").map(String::as_str) == Some("true")
        })
        .expect("api.c static helper");
    let helper_call = api_file.edges.iter().find(|e| {
        e.kind == cortex_core::EdgeKind::Calls
            && e.properties.get("callee_name").map(String::as_str) == Some("helper")
    });
    assert!(
        helper_call.is_some(),
        "api_add should CALL helper, edges: {:?}",
        api_file
            .edges
            .iter()
            .filter(|e| e.kind == cortex_core::EdgeKind::Calls)
            .collect::<Vec<_>>()
    );
    assert_eq!(
        helper_call.unwrap().to,
        helper_def.id,
        "same-file static CALL must land on local def"
    );

    // other.c helper CALL lands on its own static, not api.c
    let other_file = all_files
        .iter()
        .find(|f| f.path.contains("other.c"))
        .expect("other.c");
    let other_helper = other_file
        .nodes
        .iter()
        .find(|n| n.name == "helper" && n.kind == EntityKind::Function)
        .expect("other helper");
    let other_call = other_file
        .edges
        .iter()
        .find(|e| {
            e.kind == cortex_core::EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("helper")
        })
        .expect("other CALLS helper");
    assert_eq!(other_call.to, other_helper.id);
    assert_ne!(other_helper.id, helper_def.id);

    // types.h anonymous typedef Box has fields
    let types_file = all_files
        .iter()
        .find(|f| f.path.contains("types.h"))
        .expect("types.h");
    assert!(
        types_file
            .nodes
            .iter()
            .any(|n| n.name == "Box"
                && matches!(
                    n.kind,
                    EntityKind::TypeAlias | EntityKind::Struct
                ))
    );
    assert!(
        types_file
            .edges
            .iter()
            .any(|e| e.kind == cortex_core::EdgeKind::HasField),
        "Box should HAS_FIELD members"
    );

    let _ = PathBuf::from(".");
}
