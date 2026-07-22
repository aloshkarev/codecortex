//! Resolve IMPLEMENTS edges that still point at CallTarget placeholders.
//!
//! Remote Rust `impl Trait for Type` often emits
//! `call_target:Type -[:IMPLEMENTS]-> call_target:Trait` with properties
//! `implemented_type` / `implements_trait`. This module rewrites both ends onto
//! unique real type nodes when names are unambiguous.

use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind};
use std::collections::HashMap;

/// Rewrite IMPLEMENTS edges whose endpoints are `call_target:…` ids onto unique
/// Struct/Enum/Trait nodes from `nodes`. Returns number of edges rewritten.
pub fn resolve_implements_calltargets(nodes: &[CodeNode], edges: &mut [CodeEdge]) -> usize {
    let mut by_name: HashMap<String, Vec<&CodeNode>> = HashMap::new();
    for n in nodes {
        if matches!(
            n.kind,
            EntityKind::Class
                | EntityKind::Struct
                | EntityKind::Trait
                | EntityKind::Enum
                | EntityKind::TypeAlias
                | EntityKind::Interface
        ) {
            by_name.entry(n.name.clone()).or_default().push(n);
        }
    }

    let unique_id = |name: &str, prefer: &[EntityKind]| -> Option<String> {
        let cands = by_name.get(name)?;
        let preferred: Vec<_> = cands
            .iter()
            .copied()
            .filter(|n| prefer.iter().any(|k| n.kind == *k))
            .collect();
        if preferred.len() == 1 {
            return Some(preferred[0].id.clone());
        }
        if cands.len() == 1 {
            return Some(cands[0].id.clone());
        }
        None // ambiguous — never invent
    };

    let mut rewritten = 0usize;
    for edge in edges.iter_mut() {
        if edge.kind != EdgeKind::Implements {
            continue;
        }
        let from_ct = is_call_target_id(&edge.from);
        let to_ct = is_call_target_id(&edge.to);
        if !from_ct && !to_ct {
            continue;
        }

        let from_name = edge
            .properties
            .get("implemented_type")
            .cloned()
            .or_else(|| name_from_call_target(&edge.from))
            .unwrap_or_default();
        let to_name = edge
            .properties
            .get("implements_trait")
            .or_else(|| edge.properties.get("symbol_name"))
            .cloned()
            .or_else(|| name_from_call_target(&edge.to))
            .unwrap_or_default();
        if from_name.is_empty() || to_name.is_empty() {
            continue;
        }

        let new_from = if from_ct {
            unique_id(
                &from_name,
                &[
                    EntityKind::Struct,
                    EntityKind::Enum,
                    EntityKind::Class,
                    EntityKind::TypeAlias,
                ],
            )
        } else {
            Some(edge.from.clone())
        };
        let new_to = if to_ct {
            unique_id(&to_name, &[EntityKind::Trait, EntityKind::Interface])
        } else {
            Some(edge.to.clone())
        };

        let (Some(nf), Some(nt)) = (new_from, new_to) else {
            continue;
        };
        if nf == edge.from && nt == edge.to {
            continue;
        }
        edge.from = nf;
        edge.to = nt;
        rewritten += 1;
    }
    rewritten
}

fn is_call_target_id(id: &str) -> bool {
    id.starts_with("call_target:")
}

fn name_from_call_target(id: &str) -> Option<String> {
    id.strip_prefix("call_target:")
        .map(|s| s.rsplit("::").next().unwrap_or(s).to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::Language;
    use std::collections::HashMap;

    fn node(kind: EntityKind, name: &str, path: &str) -> CodeNode {
        CodeNode {
            id: format!("{}:{}:{}:1", kind.cypher_label(), path, name),
            kind,
            name: name.into(),
            path: Some(path.into()),
            line_number: Some(1),
            lang: Some(Language::Rust),
            source: None,
            docstring: None,
            properties: HashMap::new(),
        }
    }

    #[test]
    fn rewrites_dual_calltarget_implements() {
        let point = node(EntityKind::Struct, "Point", "geom.rs");
        let draw = node(EntityKind::Trait, "Drawable", "draw.rs");
        let mut edges = vec![CodeEdge {
            from: "call_target:Point".into(),
            to: "call_target:Drawable".into(),
            kind: EdgeKind::Implements,
            properties: HashMap::from([
                ("implemented_type".into(), "Point".into()),
                ("implements_trait".into(), "Drawable".into()),
            ]),
        }];
        let n = resolve_implements_calltargets(&[point.clone(), draw.clone()], &mut edges);
        assert_eq!(n, 1);
        assert_eq!(edges[0].from, point.id);
        assert_eq!(edges[0].to, draw.id);
    }

    #[test]
    fn does_not_rewrite_ambiguous_types() {
        let p1 = node(EntityKind::Struct, "Point", "a.rs");
        let p2 = node(EntityKind::Struct, "Point", "b.rs");
        let draw = node(EntityKind::Trait, "Drawable", "draw.rs");
        let mut edges = vec![CodeEdge {
            from: "call_target:Point".into(),
            to: "call_target:Drawable".into(),
            kind: EdgeKind::Implements,
            properties: HashMap::from([
                ("implemented_type".into(), "Point".into()),
                ("implements_trait".into(), "Drawable".into()),
            ]),
        }];
        let n = resolve_implements_calltargets(&[p1, p2, draw], &mut edges);
        assert_eq!(n, 0);
        assert!(edges[0].from.starts_with("call_target:"));
    }
}
