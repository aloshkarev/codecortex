//! Link C/C++ header prototypes to implementation definitions via `canonical_id`.
//!
//! When a Function/Method is `is_prototype=true` and another is a definition with the
//! same name (+ optional `parent_type`), both get `canonical_id` pointing at the
//! definition so call resolve can collapse dual nodes.
//!
//! **Rust safety:** free functions in `.rs` files that are *not* marked `is_prototype`
//! are never collapsed across modules (same bare name is common and distinct).

use cortex_core::{CodeNode, EntityKind};
use std::collections::HashMap;

/// Stamp `canonical_id` on prototype/definition pairs in a node batch.
/// Returns number of prototypes linked to a definition.
pub fn link_prototypes_to_definitions(nodes: &mut [CodeNode]) -> usize {
    // key: (name, parent_type) -> list of indices
    let mut by_key: HashMap<(String, String), Vec<usize>> = HashMap::new();
    for (i, n) in nodes.iter().enumerate() {
        if !matches!(n.kind, EntityKind::Function | EntityKind::Method) {
            continue;
        }
        let parent = n
            .properties
            .get("parent_type")
            .cloned()
            .unwrap_or_default();
        by_key
            .entry((n.name.clone(), parent))
            .or_default()
            .push(i);
    }

    let mut linked = 0usize;
    for indices in by_key.values() {
        if indices.len() < 2 {
            continue;
        }

        // Require a real dual: at least one explicit prototype or C/C++ header path,
        // and at least one definition / non-header impl. Never invent prototypes among
        // peer free functions in .rs files (multi-module same name is normal).
        let has_explicit_proto = indices.iter().any(|&i| {
            nodes[i].properties.get("is_prototype").map(String::as_str) == Some("true")
                || path_is_header(nodes[i].path.as_deref().unwrap_or(""))
        });
        if !has_explicit_proto {
            continue;
        }

        // Never invent cross-file canonical_id for internal-linkage (static) symbols.
        // Same-path static+proto is rare (static inline in header); only link same path.
        let any_static = indices.iter().any(|&i| {
            nodes[i].properties.get("is_static").map(String::as_str) == Some("true")
        });
        if any_static {
            let paths: std::collections::HashSet<_> = indices
                .iter()
                .filter_map(|&i| nodes[i].path.as_deref())
                .collect();
            if paths.len() > 1 {
                continue;
            }
        }

        // Collect definition candidates (explicit is_definition, or non-proto in .c/.cpp).
        // If multiple defs share the name, skip linking — never invent a wrong canonical_id.
        let def_candidates: Vec<usize> = indices
            .iter()
            .copied()
            .filter(|&i| {
                let n = &nodes[i];
                if n.properties.get("is_definition").map(String::as_str) == Some("true") {
                    return true;
                }
                n.properties.get("is_prototype").map(String::as_str) != Some("true")
                    && path_is_c_family_impl(n.path.as_deref().unwrap_or(""))
                    && !path_is_header(n.path.as_deref().unwrap_or(""))
            })
            .collect();
        // Prefer unique is_definition; else unique impl-file candidate
        let def_i = if def_candidates.len() == 1 {
            def_candidates[0]
        } else {
            let strict_defs: Vec<usize> = def_candidates
                .iter()
                .copied()
                .filter(|&i| {
                    nodes[i].properties.get("is_definition").map(String::as_str) == Some("true")
                })
                .collect();
            if strict_defs.len() == 1 {
                strict_defs[0]
            } else {
                // Multiple definitions → do not pick arbitrarily
                continue;
            }
        };
        let def_id = nodes[def_i].id.clone();
        nodes[def_i]
            .properties
            .insert("canonical_id".into(), def_id.clone());
        nodes[def_i]
            .properties
            .insert("is_definition".into(), "true".into());

        for &i in indices {
            if i == def_i {
                continue;
            }
            let is_proto = nodes[i].properties.get("is_prototype").map(String::as_str)
                == Some("true")
                || path_is_header(nodes[i].path.as_deref().unwrap_or(""));
            // Only attach to explicit prototypes / headers — do not mark peer .rs defs as proto
            if !is_proto {
                continue;
            }
            nodes[i]
                .properties
                .insert("canonical_id".into(), def_id.clone());
            if nodes[i].properties.get("is_prototype").is_none() {
                nodes[i]
                    .properties
                    .insert("is_prototype".into(), "true".into());
            }
            linked += 1;
        }
    }
    linked
}

fn path_is_header(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    p.ends_with(".h")
        || p.ends_with(".hpp")
        || p.ends_with(".hh")
        || p.ends_with(".hxx")
        || p.ends_with(".inl")
}

/// C/C++ implementation units only (not `.rs` — same-named free fns are not duals).
fn path_is_c_family_impl(path: &str) -> bool {
    let p = path.to_ascii_lowercase();
    p.ends_with(".c")
        || p.ends_with(".cc")
        || p.ends_with(".cpp")
        || p.ends_with(".cxx")
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::Language;
    use std::collections::HashMap;

    fn fn_node(
        name: &str,
        path: &str,
        id: &str,
        props: HashMap<String, String>,
        lang: Language,
    ) -> CodeNode {
        CodeNode {
            id: id.into(),
            kind: EntityKind::Function,
            name: name.into(),
            path: Some(path.into()),
            line_number: Some(1),
            lang: Some(lang),
            source: None,
            docstring: None,
            properties: props,
        }
    }

    #[test]
    fn links_header_proto_to_c_definition() {
        let mut nodes = vec![
            fn_node(
                "foo",
                "api.h",
                "Function:api.h:foo:1",
                HashMap::from([("is_prototype".into(), "true".into())]),
                Language::C,
            ),
            fn_node(
                "foo",
                "api.c",
                "Function:api.c:foo:3",
                HashMap::from([("is_definition".into(), "true".into())]),
                Language::C,
            ),
        ];
        let n = link_prototypes_to_definitions(&mut nodes);
        assert_eq!(n, 1);
        assert_eq!(
            nodes[0].properties.get("canonical_id").map(String::as_str),
            Some("Function:api.c:foo:3")
        );
        assert_eq!(
            nodes[1].properties.get("canonical_id").map(String::as_str),
            Some("Function:api.c:foo:3")
        );
    }

    #[test]
    fn skips_link_when_multiple_c_definitions() {
        let mut nodes = vec![
            fn_node(
                "foo",
                "api.h",
                "Function:api.h:foo:1",
                HashMap::from([("is_prototype".into(), "true".into())]),
                Language::C,
            ),
            fn_node(
                "foo",
                "a.c",
                "Function:a.c:foo:1",
                HashMap::from([("is_definition".into(), "true".into())]),
                Language::C,
            ),
            fn_node(
                "foo",
                "b.c",
                "Function:b.c:foo:1",
                HashMap::from([("is_definition".into(), "true".into())]),
                Language::C,
            ),
        ];
        let n = link_prototypes_to_definitions(&mut nodes);
        assert_eq!(n, 0, "must not invent canonical_id for multi-def");
        assert!(nodes[0].properties.get("canonical_id").is_none());
    }

    #[test]
    fn does_not_collapse_same_named_rust_free_functions() {
        let mut nodes = vec![
            fn_node(
                "helper",
                "src/a.rs",
                "Function:src/a.rs:helper:1",
                HashMap::from([("is_definition".into(), "true".into())]),
                Language::Rust,
            ),
            fn_node(
                "helper",
                "src/b.rs",
                "Function:src/b.rs:helper:1",
                HashMap::from([("is_definition".into(), "true".into())]),
                Language::Rust,
            ),
        ];
        let n = link_prototypes_to_definitions(&mut nodes);
        assert_eq!(n, 0);
        assert!(nodes[0].properties.get("canonical_id").is_none());
        assert!(nodes[1].properties.get("canonical_id").is_none());
        assert_ne!(
            nodes[0].properties.get("is_prototype").map(String::as_str),
            Some("true")
        );
    }

    #[test]
    fn does_not_link_cross_file_static_helpers() {
        let mut nodes = vec![
            fn_node(
                "helper",
                "api.c",
                "Function:api.c:helper:1",
                HashMap::from([
                    ("is_definition".into(), "true".into()),
                    ("is_static".into(), "true".into()),
                ]),
                Language::C,
            ),
            fn_node(
                "helper",
                "other.c",
                "Function:other.c:helper:1",
                HashMap::from([
                    ("is_definition".into(), "true".into()),
                    ("is_static".into(), "true".into()),
                ]),
                Language::C,
            ),
        ];
        let n = link_prototypes_to_definitions(&mut nodes);
        assert_eq!(n, 0);
        assert!(nodes[0].properties.get("canonical_id").is_none());
        assert!(nodes[1].properties.get("canonical_id").is_none());
    }
}
