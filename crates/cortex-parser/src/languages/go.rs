use super::common::{
    CallCaptures, DefCaptures, ImportCaptures, ParamCaptures, augment_placeholder_edges, entity_id,
    extract_all, file_id, push_unique_edge,
};
use super::query_cache::once_query;
use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, EdgeKind, EntityKind, Language};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

const DEF_QUERY: &str = r#"
(function_declaration
  name: (identifier) @name) @entity

(method_declaration
  name: (field_identifier) @name) @method_entity

(type_declaration
  (type_spec
    name: (type_identifier) @name
    type: (struct_type))) @struct_entity

(type_declaration
  (type_spec
    name: (type_identifier) @name
    type: (interface_type))) @interface_entity

(const_spec
  name: (identifier) @name) @const_entity

(var_spec
  name: (identifier) @name) @var_entity

(type_declaration
  (type_spec
    name: (type_identifier) @name
    type: (type_identifier))) @typealias_entity

(package_clause
  (package_identifier) @name) @package_entity
"#;

const CALL_QUERY: &str = r#"
(call_expression
  function: (identifier) @call)

(call_expression
  function: (selector_expression
    field: (field_identifier) @call))
"#;

const IMPORT_QUERY: &str = r#"
(import_spec
  path: (interpreted_string_literal) @module)

(import_spec
  path: (raw_string_literal) @module)
"#;

const PARAM_QUERY: &str = r#"
; named params (including multi-name: a, b int — each identifier captured)
(parameter_declaration
  name: (identifier) @param)
"#;

const MEMBER_OF_QUERY: &str = r#"
(method_declaration
  receiver: (parameter_list
    (parameter_declaration
      type: (_) @receiver_type))
  name: (field_identifier) @method) @method_entity
"#;

const TYPE_REF_QUERY: &str = r#"
(type_identifier) @type_ref
"#;

const FIELD_ACCESS_QUERY: &str = r#"
(selector_expression
  field: (field_identifier) @field)
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_go::LANGUAGE.into();
    static DEF: OnceLock<Query> = OnceLock::new();
    static CALL: OnceLock<Query> = OnceLock::new();
    static IMPORT: OnceLock<Query> = OnceLock::new();
    static PARAM: OnceLock<Query> = OnceLock::new();
    let def_q = once_query(&DEF, &lang, DEF_QUERY, "go def");
    let call_q = once_query(&CALL, &lang, CALL_QUERY, "go call");
    let import_q = once_query(&IMPORT, &lang, IMPORT_QUERY, "go import");
    let param_q = once_query(&PARAM, &lang, PARAM_QUERY, "go param");

    let def_sets = vec![
        DefCaptures {
            entity: def_q.capture_index_for_name("entity").unwrap_or(0),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Function,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("method_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Method,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("struct_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Struct,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("interface_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Interface,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("const_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Constant,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("var_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Variable,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("typealias_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::TypeAlias,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("package_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Module,
        },
    ];

    let mut result = extract_all(
        source,
        path,
        Language::Go,
        tree,
        def_q,
        &def_sets,
        call_q,
        &CallCaptures {
            call: call_q.capture_index_for_name("call").unwrap_or(0),
        },
        import_q,
        &ImportCaptures {
            module: import_q.capture_index_for_name("module").unwrap_or(0),
            method_filter: None,
        },
        None,
        None,
        Some(param_q),
        Some(&ParamCaptures {
            param: param_q.capture_index_for_name("param").unwrap_or(0),
        }),
        None,
        None,
    );
    augment_navigation_edges(source, path, tree, &mut result);
    result
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use tree_sitter::Parser;

    fn parse_go(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_go::LANGUAGE.into())
            .expect("go language");
        parser.parse(source, None).expect("go parse")
    }

    #[test]
    fn test_parse_navigation_edges() {
        let source = r#"
package models

type User struct {
    ID int
}

func (u User) GetID() int {
    return u.ID
}

const Max = 10
var Counter int
type Alias = User
"#;
        let tree = parse_go(source);
        let path = Path::new("user.go");
        let result = extract(source, path, &tree);
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf));
        assert!(
            result
                .edges
                .iter()
                .any(|e| e.kind == EdgeKind::TypeReference)
        );
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::FieldAccess));
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "GetID" && n.kind == EntityKind::Method)
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "models" && n.kind == EntityKind::Module)
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Max" && n.kind == EntityKind::Constant)
        );
    }

    #[test]
    fn multi_name_params_extracted() {
        let source = r#"
package p
func sum(a, b int) int { return a + b }
"#;
        let tree = parse_go(source);
        let result = extract(source, Path::new("sum.go"), &tree);
        let params: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.kind == EntityKind::Parameter)
            .map(|n| n.name.as_str())
            .collect();
        assert!(params.contains(&"a"), "missing a: {params:?}");
        assert!(params.contains(&"b"), "missing b: {params:?}");
    }
}

fn augment_navigation_edges(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_go::LANGUAGE.into();
    let src = source.as_bytes();
    let root = tree.root_node();
    let fid = file_id(path);

    if let Ok(member_q) = Query::new(&lang, MEMBER_OF_QUERY) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&member_q, root, src);
        while let Some(m) = matches.next() {
            let mut receiver_name = None::<String>;
            let mut method_name = None::<String>;
            let mut method_line = None::<u32>;
            for cap in m.captures.iter() {
                let cap_name = &member_q.capture_names()[cap.index as usize];
                if *cap_name == "receiver_type" {
                    let txt = super::common::node_text(cap.node, src)
                        .trim()
                        .trim_start_matches('*');
                    receiver_name = Some(txt.to_string());
                } else if *cap_name == "method" {
                    method_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                } else if *cap_name == "method_entity" {
                    method_line = Some(cap.node.start_position().row as u32 + 1);
                }
            }
            let (Some(receiver_name), Some(method_name), Some(method_line)) =
                (receiver_name, method_name, method_line)
            else {
                continue;
            };
            let Some(parent) = result
                .nodes
                .iter()
                .find(|n| {
                    matches!(n.kind, EntityKind::Struct | EntityKind::Interface)
                        && n.name == receiver_name
                })
                .map(|n| n.id.clone())
            else {
                continue;
            };
            let from = entity_id(&EntityKind::Method, path, &method_name, method_line);
            push_unique_edge(
                &mut result.edges,
                CodeEdge {
                    from,
                    to: parent,
                    kind: EdgeKind::MemberOf,
                    properties: HashMap::new(),
                },
            );
        }
    }

    augment_placeholder_edges(
        source,
        &fid,
        tree,
        &lang,
        TYPE_REF_QUERY,
        FIELD_ACCESS_QUERY,
        &result.nodes,
        &mut result.edges,
    );
}
