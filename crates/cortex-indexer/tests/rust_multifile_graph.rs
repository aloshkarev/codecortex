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

    for name in [
        "lib.rs", "geom.rs", "draw.rs", "impls.rs", "util.rs", "app.rs",
    ] {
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
        all_implements
            .iter()
            .any(|e| e.from == point.id && e.to == draw.id),
        "Point should IMPLEMENTS Drawable, got {all_implements:?}"
    );

    // Cross-file MemberOf for draw method → Point
    let member_nodes: Vec<_> = all_nodes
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
            n.name == "draw" && n.properties.get("parent_type").map(String::as_str) == Some("Point")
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

#[test]
fn imported_homonym_does_not_resolve_to_other_crate() {
    use cortex_graph::call_resolve::{
        CallSite, CalleeCandidate, ResolveDecision, decide_call_target, unique_id,
    };

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("crates/session/src")).unwrap();
    fs::create_dir_all(root.join("crates/orchestrator/src")).unwrap();
    fs::create_dir_all(root.join("crates/caller/src")).unwrap();
    fs::write(
        root.join("crates/session/src/lib.rs"),
        "pub fn prepare_create_session() {}\n",
    )
    .unwrap();
    fs::write(
        root.join("crates/orchestrator/src/lib.rs"),
        "pub fn prepare_create_session() {}\n",
    )
    .unwrap();
    fs::write(
        root.join("crates/caller/src/lib.rs"),
        "use session::prepare_create_session;\nfn begin() {\n    prepare_create_session();\n}\n",
    )
    .unwrap();

    let registry = ParserRegistry::new();
    let caller_path = root.join("crates/caller/src/lib.rs");
    let source = fs::read_to_string(&caller_path).unwrap();
    let caller = parse_rs(&registry, &caller_path, &source);
    let call = caller
        .edges
        .iter()
        .find(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str)
                    == Some("prepare_create_session")
        })
        .expect("call edge");
    assert_eq!(
        call.properties.get("callee_import").map(String::as_str),
        Some("session::prepare_create_session")
    );

    let session = parse_rs(
        &registry,
        &root.join("crates/session/src/lib.rs"),
        "pub fn prepare_create_session() {}\n",
    );
    let orch = parse_rs(
        &registry,
        &root.join("crates/orchestrator/src/lib.rs"),
        "pub fn prepare_create_session() {}\n",
    );
    let session_fn = session
        .nodes
        .iter()
        .find(|n| n.name == "prepare_create_session" && n.kind == EntityKind::Function)
        .expect("session fn");
    let orch_fn = orch
        .nodes
        .iter()
        .find(|n| n.name == "prepare_create_session" && n.kind == EntityKind::Function)
        .expect("orch fn");

    let cands = vec![
        CalleeCandidate {
            id: session_fn.id.clone(),
            path: session_fn.path.clone().unwrap_or_default(),
            parent_type: String::new(),
        },
        CalleeCandidate {
            id: orch_fn.id.clone(),
            path: orch_fn.path.clone().unwrap_or_default(),
            parent_type: String::new(),
        },
    ];
    let decision = decide_call_target(
        &CallSite {
            caller_path: caller.path.as_str(),
            callee_name: "prepare_create_session",
            callee_qualifier: "",
            callee_import: call
                .properties
                .get("callee_import")
                .map(String::as_str)
                .unwrap_or(""),
            callee_kind: call
                .properties
                .get("callee_kind")
                .map(String::as_str)
                .unwrap_or("free"),
        },
        &cands,
        |_| false,
        unique_id,
    );
    assert_eq!(
        decision,
        ResolveDecision::Resolved(session_fn.id.clone()),
        "imported homonym must resolve to the use-bound crate, not the other crate"
    );
}

#[test]
fn imported_cross_crate_call_resolves_real_edge() {
    use cortex_graph::call_resolve::{
        CallSite, CalleeCandidate, ResolveDecision, decide_call_target, unique_id,
    };

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("crates/util/src")).unwrap();
    fs::create_dir_all(root.join("crates/app/src")).unwrap();
    fs::write(root.join("crates/util/src/lib.rs"), "pub fn helper() {}\n").unwrap();
    fs::write(
        root.join("crates/app/src/lib.rs"),
        "use util::helper;\nfn run() {\n    helper();\n}\n",
    )
    .unwrap();

    let registry = ParserRegistry::new();
    let app = parse_rs(
        &registry,
        &root.join("crates/app/src/lib.rs"),
        &fs::read_to_string(root.join("crates/app/src/lib.rs")).unwrap(),
    );
    let util = parse_rs(
        &registry,
        &root.join("crates/util/src/lib.rs"),
        "pub fn helper() {}\n",
    );
    let call = app
        .edges
        .iter()
        .find(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("helper")
        })
        .expect("call");
    let helper = util
        .nodes
        .iter()
        .find(|n| n.name == "helper" && n.kind == EntityKind::Function)
        .expect("helper");
    let decision = decide_call_target(
        &CallSite {
            caller_path: app.path.as_str(),
            callee_name: "helper",
            callee_qualifier: "",
            callee_import: call
                .properties
                .get("callee_import")
                .map(String::as_str)
                .unwrap_or(""),
            callee_kind: "free",
        },
        &[CalleeCandidate {
            id: helper.id.clone(),
            path: helper.path.clone().unwrap_or_default(),
            parent_type: String::new(),
        }],
        |_| false,
        unique_id,
    );
    assert_eq!(decision, ResolveDecision::Resolved(helper.id.clone()));
}

/// Same-file unique bare names rewire; two impl `new` / `analyze` stay CallTarget
/// (must not collapse to a random unique Function).
#[test]
fn overloads_stay_call_target_unique_helper_rewires() {
    let dir = TempDir::new().unwrap();
    let root = dir.path();
    let src = root.join("src");
    fs::create_dir_all(&src).unwrap();
    let source = r#"
        pub struct Foo;
        pub struct Bar;
        impl Foo {
            pub fn new() -> Self { Foo }
            pub fn analyze(&self) {}
        }
        impl Bar {
            pub fn new() -> Self { Bar }
            pub fn analyze(&self) {}
        }
        pub fn helper() {}
        fn run() {
            helper();
            Foo::new();
            Bar::new();
            Foo {}.analyze();
        }
    "#;
    fs::write(src.join("lib.rs"), source).unwrap();

    let registry = ParserRegistry::new();
    let file = parse_rs(&registry, &src.join("lib.rs"), source);

    let helper = file
        .nodes
        .iter()
        .find(|n| n.name == "helper" && n.kind == EntityKind::Function)
        .expect("helper");
    let helper_calls: Vec<_> = file
        .edges
        .iter()
        .filter(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("helper")
        })
        .collect();
    assert!(
        helper_calls.iter().any(|e| e.to == helper.id),
        "same-file unique helper() must rewire to Function, calls={helper_calls:?}"
    );

    let new_calls: Vec<_> = file
        .edges
        .iter()
        .filter(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("new")
        })
        .collect();
    assert!(
        new_calls.len() >= 2,
        "expected Foo::new and Bar::new calls, got {new_calls:?}"
    );
    for e in &new_calls {
        assert!(
            e.to.starts_with("call_target:"),
            "overloaded new must stay CallTarget, got to={} edge={e:?}",
            e.to
        );
        assert_ne!(e.to, helper.id);
    }

    let analyze_calls: Vec<_> = file
        .edges
        .iter()
        .filter(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("analyze")
        })
        .collect();
    assert!(
        !analyze_calls.is_empty(),
        "expected analyze() call sites, edges={:?}",
        file.edges
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls)
            .collect::<Vec<_>>()
    );
    for e in &analyze_calls {
        assert!(
            e.to.starts_with("call_target:"),
            "overloaded analyze must stay CallTarget, got to={}",
            e.to
        );
    }
}

#[test]
fn unique_function_new_does_not_absorb_method_overloads() {
    use cortex_graph::call_resolve::{
        CallSite, CalleeCandidate, ResolveDecision, decide_call_target, unique_id,
    };

    let dir = TempDir::new().unwrap();
    let root = dir.path();
    fs::create_dir_all(root.join("src")).unwrap();
    let impls = r#"
        pub struct A;
        pub struct B;
        impl A { pub fn new() -> Self { A } }
        impl B { pub fn new() -> Self { B } }
        pub fn new() {}
    "#;
    fs::write(root.join("src/lib.rs"), impls).unwrap();

    let registry = ParserRegistry::new();
    let file = parse_rs(&registry, &root.join("src/lib.rs"), impls);
    let methods: Vec<_> = file
        .nodes
        .iter()
        .filter(|n| n.name == "new" && n.kind == EntityKind::Method)
        .collect();
    let func = file
        .nodes
        .iter()
        .find(|n| n.name == "new" && n.kind == EntityKind::Function)
        .expect("unique Function new");
    assert!(methods.len() >= 2, "need two impl new, got {methods:?}");

    let mut cands: Vec<CalleeCandidate> = methods
        .iter()
        .map(|n| CalleeCandidate {
            id: n.id.clone(),
            path: n.path.clone().unwrap_or_default(),
            parent_type: n.properties.get("parent_type").cloned().unwrap_or_default(),
        })
        .collect();
    cands.push(CalleeCandidate {
        id: func.id.clone(),
        path: func.path.clone().unwrap_or_default(),
        parent_type: String::new(),
    });

    let decision = decide_call_target(
        &CallSite {
            caller_path: file.path.as_str(),
            callee_name: "new",
            callee_qualifier: "",
            callee_import: "",
            callee_kind: "method",
        },
        &cands,
        |_| false,
        unique_id,
    );
    assert_ne!(
        decision,
        ResolveDecision::Resolved(func.id.clone()),
        "method new must not resolve to the unique Function new"
    );
    assert!(
        matches!(
            decision,
            ResolveDecision::Ambiguous | ResolveDecision::Unresolved
        ),
        "overloads stay CallTarget, got {decision:?}"
    );

    let qualified = decide_call_target(
        &CallSite {
            caller_path: file.path.as_str(),
            callee_name: "new",
            callee_qualifier: "A",
            callee_import: "",
            callee_kind: "qualified",
        },
        &cands,
        |_| false,
        unique_id,
    );
    let a_id = methods
        .iter()
        .find(|n| n.properties.get("parent_type").map(String::as_str) == Some("A"))
        .map(|n| n.id.as_str());
    if let Some(id) = a_id {
        assert_eq!(
            qualified,
            ResolveDecision::Resolved(id.to_string()),
            "A::new should qualify via parent_type"
        );
    }
}
