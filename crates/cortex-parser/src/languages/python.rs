use super::common::{
    CallCaptures, DefCaptures, ImportCaptures, InheritCaptures, ParamCaptures, VariableCaptures,
    augment_placeholder_edges, dedup_method_over_function, entity_id, extract_all, file_id,
    push_unique_edge,
};
use super::query_cache::once_query;
use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, EdgeKind, EntityKind, Language};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

const DEF_QUERY: &str = r#"
(function_definition
  name: (identifier) @name) @entity

(class_definition
  body: (block
    (function_definition
      name: (identifier) @name) @method_entity))

(class_definition
  name: (identifier) @name) @class_entity

(class_definition
  body: (block
    (decorated_definition
      (function_definition
        name: (identifier) @name)) @method_entity))

(class_definition
  body: (block
    (class_definition
      name: (identifier) @name) @class_entity))
"#;

const CALL_QUERY: &str = r#"
(call
  function: (identifier) @call)

(call
  function: (attribute
    attribute: (identifier) @call))
"#;

const IMPORT_QUERY: &str = r#"
(import_statement
  name: (dotted_name) @module)

(import_statement
  name: (aliased_import
    name: (dotted_name) @module))

(import_from_statement
  module_name: (dotted_name) @module)

(import_from_statement
  module_name: (relative_import) @module)

; from x import y as z — still capture module path; alias stored via raw text
(import_from_statement
  name: (dotted_name) @module)

(import_from_statement
  name: (aliased_import
    name: (dotted_name) @module))
"#;

const INHERIT_QUERY: &str = r#"
(class_definition
  name: (identifier) @child
  superclasses: (argument_list
    (identifier) @parent))

(class_definition
  name: (identifier) @child
  superclasses: (argument_list
    (attribute
      attribute: (identifier) @parent)))

(class_definition
  name: (identifier) @child
  superclasses: (argument_list
    (subscript
      value: (identifier) @parent)))
"#;

const PARAM_QUERY: &str = r#"
; bare: def f(x)
(parameters (identifier) @param)

; typed: def f(x: int)
(parameters
  (typed_parameter
    (identifier) @param))

; default: def f(x=1)
(parameters
  (default_parameter
    name: (identifier) @param))

; typed default: def f(x: int = 1)
(parameters
  (typed_default_parameter
    name: (identifier) @param))

; *args
(parameters
  (list_splat_pattern
    (identifier) @param))

; **kwargs
(parameters
  (dictionary_splat_pattern
    (identifier) @param))
"#;

const VARIABLE_QUERY: &str = r#"
(assignment
  left: (identifier) @var)
"#;

const MEMBER_OF_QUERY: &str = r#"
(class_definition
  name: (identifier) @class
  body: (block
    (function_definition
      name: (identifier) @method) @method_entity))
"#;

const TYPE_REF_QUERY: &str = r#"
(type
  (identifier) @type_ref)
"#;

const FIELD_ACCESS_QUERY: &str = r#"
(attribute
  attribute: (identifier) @field)
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_python::LANGUAGE.into();
    static DEF: OnceLock<Query> = OnceLock::new();
    static CALL: OnceLock<Query> = OnceLock::new();
    static IMPORT: OnceLock<Query> = OnceLock::new();
    static INHERIT: OnceLock<Query> = OnceLock::new();
    static PARAM: OnceLock<Query> = OnceLock::new();
    static VAR: OnceLock<Query> = OnceLock::new();
    let def_q = once_query(&DEF, &lang, DEF_QUERY, "python def");
    let call_q = once_query(&CALL, &lang, CALL_QUERY, "python call");
    let import_q = once_query(&IMPORT, &lang, IMPORT_QUERY, "python import");
    let inherit_q = once_query(&INHERIT, &lang, INHERIT_QUERY, "python inherit");
    let param_q = once_query(&PARAM, &lang, PARAM_QUERY, "python param");
    let var_q = once_query(&VAR, &lang, VARIABLE_QUERY, "python var");

    let def_sets = vec![
        // Prefer Method captures over free Function for class body methods.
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
        Language::Python,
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
        Some(inherit_q),
        Some(&InheritCaptures {
            child: inherit_q.capture_index_for_name("child").unwrap_or(0),
            parent: inherit_q.capture_index_for_name("parent").unwrap_or(1),
            edge_kind: EdgeKind::Inherits,
        }),
        Some(param_q),
        Some(&ParamCaptures {
            param: param_q.capture_index_for_name("param").unwrap_or(0),
        }),
        Some(var_q),
        Some(&VariableCaptures {
            var: var_q.capture_index_for_name("var").unwrap_or(0),
        }),
    );
    dedup_method_over_function(&mut result.nodes, &mut result.edges);
    // Mark async methods/functions
    for n in &mut result.nodes {
        if matches!(n.kind, EntityKind::Function | EntityKind::Method)
            && let Some(src) = &n.source
            && src.trim_start().starts_with("async ")
        {
            n.properties.insert("async".into(), "true".into());
        }
    }
    augment_navigation_edges(source, path, tree, &mut result);
    result
}

#[cfg(test)]
#[allow(clippy::items_after_test_module)]
mod tests {
    use super::*;
    use tree_sitter::Parser;

    fn parse_python(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_python::LANGUAGE.into())
            .expect("python language");
        parser.parse(source, None).expect("python parse")
    }

    #[test]
    fn extracts_typed_and_default_params() {
        let source = r#"
def process(self, x: int, y: str = "ok", *args, **kwargs):
    return x
"#;
        let tree = parse_python(source);
        let result = extract(source, Path::new("typed.py"), &tree);
        let params: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.kind == EntityKind::Parameter)
            .map(|n| n.name.as_str())
            .collect();
        assert!(params.contains(&"x"), "typed param x: {params:?}");
        assert!(params.contains(&"y"), "default param y: {params:?}");
        assert!(params.contains(&"args"), "splat args: {params:?}");
        assert!(params.contains(&"kwargs"), "kwsplat: {params:?}");
    }

    #[test]
    fn ambiguous_same_name_methods_do_not_last_wins_calls() {
        let source = r#"
class A:
    def new(self):
        pass
class B:
    def new(self):
        pass
def run():
    new()
"#;
        let tree = parse_python(source);
        let result = extract(source, Path::new("ambig.py"), &tree);
        // two methods named new → call must stay call_target, not wrong Function id
        let call_edges: Vec<_> = result
            .edges
            .iter()
            .filter(|e| e.kind == EdgeKind::Calls)
            .collect();
        for e in call_edges {
            if e.to.contains("new") {
                assert!(
                    e.to.starts_with("call_target:"),
                    "ambiguous new must not resolve to a single method: {}",
                    e.to
                );
            }
        }
    }

    #[test]
    fn test_parse_navigation_edges() {
        let source = r#"
class User:
    id: int

    def get_id(self) -> int:
        return self.id
"#;
        let tree = parse_python(source);
        let path = Path::new("user.py");
        let result = extract(source, path, &tree);
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf));
        assert!(
            result
                .edges
                .iter()
                .any(|e| e.kind == EdgeKind::TypeReference)
        );
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::FieldAccess));
    }

    #[test]
    fn extracts_decorator_annotates() {
        let source = r#"
@property
def name(self):
    return self._name

@dataclass
class Item:
    x: int
"#;
        let tree = parse_python(source);
        let result = extract(source, Path::new("dec.py"), &tree);
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::Annotates),
            "decorators should emit Annotates edges"
        );
    }
}

const DECORATOR_QUERY: &str = r#"
(decorated_definition
  (decorator
    (identifier) @decorator)
  definition: (function_definition
    name: (identifier) @target))

(decorated_definition
  (decorator
    (call
      function: (identifier) @decorator))
  definition: (function_definition
    name: (identifier) @target))

(decorated_definition
  (decorator
    (identifier) @decorator)
  definition: (class_definition
    name: (identifier) @target))
"#;

fn augment_navigation_edges(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_python::LANGUAGE.into();
    let src = source.as_bytes();
    let root = tree.root_node();
    let fid = file_id(path);

    // Decorator → Annotates edges (decorator name on edge properties; target is method/function/class)
    if let Ok(dec_q) = Query::new(&lang, DECORATOR_QUERY) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&dec_q, root, src);
        while let Some(m) = matches.next() {
            let mut decorator = None::<String>;
            let mut target = None::<String>;
            let mut target_line = None::<u32>;
            for cap in m.captures.iter() {
                let cap_name = &dec_q.capture_names()[cap.index as usize];
                if *cap_name == "decorator" {
                    decorator = Some(super::common::node_text(cap.node, src).trim().to_string());
                } else if *cap_name == "target" {
                    target = Some(super::common::node_text(cap.node, src).trim().to_string());
                    // walk to definition entity for line
                    if let Some(parent) = cap.node.parent() {
                        target_line = Some(parent.start_position().row as u32 + 1);
                    } else {
                        target_line = Some(cap.node.start_position().row as u32 + 1);
                    }
                }
            }
            let (Some(decorator), Some(target), Some(line)) = (decorator, target, target_line)
            else {
                continue;
            };
            let target_id = result
                .nodes
                .iter()
                .find(|n| {
                    n.name == target
                        && n.line_number == Some(line)
                        && matches!(
                            n.kind,
                            EntityKind::Function | EntityKind::Method | EntityKind::Class
                        )
                })
                .map(|n| n.id.clone())
                .unwrap_or_else(|| {
                    // decorator may sit on line above def
                    result
                        .nodes
                        .iter()
                        .find(|n| {
                            n.name == target
                                && matches!(
                                    n.kind,
                                    EntityKind::Function | EntityKind::Method | EntityKind::Class
                                )
                        })
                        .map(|n| n.id.clone())
                        .unwrap_or_else(|| entity_id(&EntityKind::Function, path, &target, line))
                });
            let mut props = HashMap::new();
            props.insert("decorator".into(), decorator.clone());
            push_unique_edge(
                &mut result.edges,
                CodeEdge {
                    from: format!("call_target:{decorator}"),
                    to: target_id,
                    kind: EdgeKind::Annotates,
                    properties: props,
                },
            );
        }
    }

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
