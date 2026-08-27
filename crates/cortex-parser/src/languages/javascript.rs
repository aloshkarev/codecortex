use super::common::{
    CallCaptures, DefCaptures, ImportCaptures, InheritCaptures, ParamCaptures, VariableCaptures,
    augment_placeholder_edges, entity_id, extract_all, file_id, push_unique_edge,
    stamp_parent_type,
};
use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, EdgeKind, EntityKind, Language};
use std::collections::HashMap;
use std::path::Path;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

const DEF_QUERY: &str = r#"
(function_declaration
  name: (identifier) @name) @entity

(method_definition
  name: (property_identifier) @name) @method_entity

(class_declaration
  name: (identifier) @name) @class_entity

(lexical_declaration
  (variable_declarator
    name: (identifier) @name
    value: (arrow_function))) @entity

(variable_declaration
  (variable_declarator
    name: (identifier) @name
    value: (function_expression))) @entity
"#;

const CALL_QUERY: &str = r#"
(call_expression
  function: (identifier) @call)

(call_expression
  function: (member_expression
    property: (property_identifier) @call))
"#;

const IMPORT_QUERY: &str = r#"
(import_statement
  source: (string) @module)
"#;

const INHERIT_QUERY: &str = r#"
(class_declaration
  name: (identifier) @child
  (class_heritage
    (identifier) @parent)
)
"#;

const PARAM_QUERY: &str = r#"
(formal_parameters
  (identifier) @param)
"#;

const VARIABLE_QUERY: &str = r#"
(variable_declarator
  name: (identifier) @var)
"#;

const MEMBER_OF_QUERY: &str = r#"
(class_declaration
  name: (identifier) @class
  body: (class_body
    (method_definition
      name: (property_identifier) @method) @method_entity))
"#;

const TYPE_REF_QUERY: &str = r#"
(type_annotation
  (type_identifier) @type_ref)
"#;

const FIELD_ACCESS_QUERY: &str = r#"
(member_expression
  property: (property_identifier) @field)
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_javascript::LANGUAGE.into();

    let def_q = Query::new(&lang, DEF_QUERY).expect("js def query");
    let call_q = Query::new(&lang, CALL_QUERY).expect("js call query");
    let import_q = Query::new(&lang, IMPORT_QUERY).expect("js import query");
    let inherit_q = Query::new(&lang, INHERIT_QUERY).expect("js inherit query");
    let param_q = Query::new(&lang, PARAM_QUERY).expect("js param query");
    let var_q = Query::new(&lang, VARIABLE_QUERY).expect("js var query");

    let def_sets = vec![
        DefCaptures {
            entity: def_q
                .capture_index_for_name("method_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Method,
        },
        DefCaptures {
            entity: def_q.capture_index_for_name("entity").unwrap_or(0),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Function,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("class_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Class,
        },
    ];

    let mut result = extract_all(
        source,
        path,
        Language::JavaScript,
        tree,
        &def_q,
        &def_sets,
        &call_q,
        &CallCaptures {
            call: call_q.capture_index_for_name("call").unwrap_or(0),
        },
        &import_q,
        &ImportCaptures {
            module: import_q.capture_index_for_name("module").unwrap_or(0),
            method_filter: None,
        },
        Some(&inherit_q),
        Some(&InheritCaptures {
            child: inherit_q.capture_index_for_name("child").unwrap_or(0),
            parent: inherit_q.capture_index_for_name("parent").unwrap_or(1),
            edge_kind: EdgeKind::Inherits,
        }),
        Some(&param_q),
        Some(&ParamCaptures {
            param: param_q.capture_index_for_name("param").unwrap_or(0),
        }),
        Some(&var_q),
        Some(&VariableCaptures {
            var: var_q.capture_index_for_name("var").unwrap_or(0),
        }),
    );
    augment_navigation_edges(source, path, tree, &mut result);
    result
}

fn augment_navigation_edges(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_javascript::LANGUAGE.into();
    let src = source.as_bytes();
    let root = tree.root_node();
    let fid = file_id(path);

    if let Ok(member_q) = Query::new(&lang, MEMBER_OF_QUERY) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&member_q, root, src);
        while let Some(m) = matches.next() {
            let mut class_name = None::<String>;
            let mut method_name = None::<String>;
            let mut method_line = None::<u32>;
            for cap in m.captures.iter() {
                let cap_name = &member_q.capture_names()[cap.index as usize];
                if *cap_name == "class" {
                    class_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                } else if *cap_name == "method" {
                    method_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                } else if *cap_name == "method_entity" {
                    method_line = Some(cap.node.start_position().row as u32 + 1);
                }
            }
            let (Some(class_name), Some(method_name), Some(method_line)) =
                (class_name, method_name, method_line)
            else {
                continue;
            };
            let Some(parent) = result
                .nodes
                .iter()
                .find(|n| n.kind == EntityKind::Class && n.name == class_name)
                .map(|n| n.id.clone())
            else {
                continue;
            };
            stamp_parent_type(&mut result.nodes, &method_name, method_line, &class_name);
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

#[cfg(test)]
mod tests {
    use super::*;
    use tree_sitter::Parser;

    fn parse_javascript(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_javascript::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap()
    }

    #[test]
    fn test_parse_navigation_edges() {
        let source = r#"
            class User {
                greet() { return this.name; }
            }
        "#;
        let tree = parse_javascript(source);
        let path = Path::new("user.js");
        let result = extract(source, path, &tree);
        let greet = result
            .nodes
            .iter()
            .find(|n| n.name == "greet" && n.kind == EntityKind::Method)
            .expect("greet method");
        assert_eq!(
            greet.properties.get("parent_type").map(String::as_str),
            Some("User")
        );
        let user = result
            .nodes
            .iter()
            .find(|n| n.name == "User" && n.kind == EntityKind::Class)
            .expect("User class");
        assert!(
            result
                .edges
                .iter()
                .any(|e| { e.kind == EdgeKind::MemberOf && e.from == greet.id && e.to == user.id }),
            "class method should MemberOf enclosing class; edges={:?}",
            result.edges
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::FieldAccess),
            "this.name should emit FIELD_ACCESS; edges={:?}",
            result.edges
        );
    }

    #[test]
    fn test_jsx_class_method_member_of() {
        let source = r#"
            class App {
                render() { return this.props; }
            }
        "#;
        let tree = parse_javascript(source);
        let path = Path::new("app.jsx");
        let result = extract(source, path, &tree);
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf));
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::FieldAccess));
    }
}
