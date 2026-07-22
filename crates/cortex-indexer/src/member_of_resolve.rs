//! Cross-file C++ MemberOf: Methods with `parent_type` property link to Class/Struct nodes.

use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind};
use std::collections::{HashMap, HashSet};

/// Parent type names referenced by methods in `nodes` that are not already present as
/// Class/Struct in the same batch (candidates for graph hydrate on incremental index).
pub fn missing_parent_type_names(nodes: &[CodeNode]) -> Vec<String> {
    let present: HashSet<&str> = nodes
        .iter()
        .filter(|n| {
            matches!(
                n.kind,
                EntityKind::Class
                    | EntityKind::Struct
                    | EntityKind::Trait
                    | EntityKind::Enum
                    | EntityKind::TypeAlias
            )
        })
        .map(|n| n.name.as_str())
        .collect();
    let mut missing: HashSet<String> = HashSet::new();
    for n in nodes {
        if !matches!(n.kind, EntityKind::Method | EntityKind::Function) {
            continue;
        }
        if let Some(p) = n.properties.get("parent_type") {
            if !p.is_empty() && !present.contains(p.as_str()) {
                missing.insert(p.clone());
            }
        }
    }
    let mut v: Vec<String> = missing.into_iter().collect();
    v.sort();
    v
}

/// Build MemberOf edges for methods that declare `parent_type` but lack a same-file parent.
///
/// `nodes` is the full batch/repo node set available at resolve time (optionally hydrated
/// with Class/Struct from the graph for incremental reindexes).
/// Returns new edges to spill (caller must push to edge spill).
pub fn resolve_cross_file_member_of(nodes: &[CodeNode]) -> Vec<CodeEdge> {
    let mut type_by_name: HashMap<String, Vec<&CodeNode>> = HashMap::new();
    for n in nodes {
        if matches!(
            n.kind,
            EntityKind::Class
                | EntityKind::Struct
                | EntityKind::Trait
                | EntityKind::Enum
                | EntityKind::TypeAlias
        ) {
            type_by_name.entry(n.name.clone()).or_default().push(n);
        }
    }

    let mut out = Vec::new();
    for n in nodes {
        if !matches!(n.kind, EntityKind::Method | EntityKind::Function) {
            continue;
        }
        let Some(parent_type) = n.properties.get("parent_type") else {
            continue;
        };
        let Some(candidates) = type_by_name.get(parent_type) else {
            continue;
        };
        let parent = if candidates.len() == 1 {
            Some(candidates[0])
        } else {
            // Prefer same path prefix as method; if still ambiguous, skip (no wrong MemberOf)
            let method_path = n.path.as_deref().unwrap_or("");
            let method_dir = std::path::Path::new(method_path)
                .parent()
                .map(|p| p.to_string_lossy().to_string())
                .unwrap_or_default();
            let filtered: Vec<_> = candidates
                .iter()
                .filter(|c| {
                    let Some(cp) = c.path.as_deref() else {
                        return false;
                    };
                    if cp.starts_with(&method_dir) {
                        return true;
                    }
                    let class_dir = std::path::Path::new(cp)
                        .parent()
                        .map(|p| p.to_string_lossy().to_string())
                        .unwrap_or_default();
                    !class_dir.is_empty() && method_path.starts_with(&class_dir)
                })
                .copied()
                .collect();
            if filtered.len() == 1 {
                Some(filtered[0])
            } else {
                None
            }
        };
        let Some(parent) = parent else {
            continue;
        };
        out.push(CodeEdge {
            from: n.id.clone(),
            to: parent.id.clone(),
            kind: EdgeKind::MemberOf,
            properties: HashMap::from([("cross_tu".into(), "true".into())]),
        });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::Language;

    fn node(kind: EntityKind, name: &str, path: &str, props: HashMap<String, String>) -> CodeNode {
        CodeNode {
            id: format!("{kind:?}:{path}:{name}"),
            kind,
            name: name.into(),
            path: Some(path.into()),
            line_number: Some(1),
            lang: Some(Language::Cpp),
            source: None,
            docstring: None,
            properties: props,
        }
    }

    #[test]
    fn links_method_to_class_in_other_file() {
        let class = node(
            EntityKind::Class,
            "Widget",
            "include/widget.h",
            HashMap::new(),
        );
        let method = node(
            EntityKind::Method,
            "run",
            "src/widget.cpp",
            HashMap::from([("parent_type".into(), "Widget".into())]),
        );
        let edges = resolve_cross_file_member_of(&[class.clone(), method.clone()]);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].from, method.id);
        assert_eq!(edges[0].to, class.id);
        assert_eq!(edges[0].kind, EdgeKind::MemberOf);
    }

    #[test]
    fn missing_parent_type_names_detects_hydrate_need() {
        let method = node(
            EntityKind::Method,
            "run",
            "src/widget.cpp",
            HashMap::from([("parent_type".into(), "Widget".into())]),
        );
        let missing = missing_parent_type_names(&[method]);
        assert_eq!(missing, vec!["Widget".to_string()]);
        let class = node(EntityKind::Class, "Widget", "include/widget.h", HashMap::new());
        let method2 = node(
            EntityKind::Method,
            "run",
            "src/widget.cpp",
            HashMap::from([("parent_type".into(), "Widget".into())]),
        );
        assert!(missing_parent_type_names(&[class, method2]).is_empty());
    }

    #[test]
    fn links_method_to_trait_in_other_file() {
        let tr = node(EntityKind::Trait, "Draw", "src/traits.rs", HashMap::new());
        let method = node(
            EntityKind::Method,
            "draw",
            "src/impls.rs",
            HashMap::from([("parent_type".into(), "Draw".into())]),
        );
        let edges = resolve_cross_file_member_of(&[tr.clone(), method.clone()]);
        assert_eq!(edges.len(), 1);
        assert_eq!(edges[0].to, tr.id);
    }
}
