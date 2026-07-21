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
(function_item
  name: (identifier) @name) @entity

(impl_item
  body: (declaration_list
    (function_item
      name: (identifier) @name) @method_entity))

(struct_item
  name: (type_identifier) @name) @struct_entity

(enum_item
  name: (type_identifier) @name) @enum_entity

(trait_item
  name: (type_identifier) @name) @trait_entity

(impl_item
  type: (type_identifier) @name) @impl_entity

(type_item
  name: (type_identifier) @name) @type_alias_entity

(const_item
  name: (identifier) @name) @const_entity

(static_item
  name: (identifier) @name) @const_entity

(macro_definition
  name: (identifier) @name) @macro_entity

(mod_item
  name: (identifier) @name) @mod_entity

(enum_item
  body: (enum_variant_list
    (enum_variant
      name: (identifier) @name) @variant_entity))
"#;

const CALL_QUERY: &str = r#"
(call_expression
  function: (identifier) @call)

(call_expression
  function: (scoped_identifier
    name: (identifier) @call))

(call_expression
  function: (generic_function
    function: (identifier) @call))

(call_expression
  function: (generic_function
    function: (scoped_identifier
      name: (identifier) @call)))

(call_expression
  function: (field_expression
    field: (field_identifier) @call))

(macro_invocation
  macro: (identifier) @call)
"#;

const IMPORT_QUERY: &str = r#"
; Prefer leaf module paths when possible
(use_declaration
  argument: (scoped_identifier) @module)

(use_declaration
  argument: (identifier) @module)

(use_declaration
  argument: (use_as_clause
    path: (scoped_identifier) @module))

(use_declaration
  argument: (use_as_clause
    path: (identifier) @module))

; use foo::{bar, baz}
(use_declaration
  argument: (use_list
    (identifier) @module))

(use_declaration
  argument: (use_list
    (scoped_identifier) @module))

; use foo::bar::{a, b}
(use_declaration
  argument: (scoped_use_list
    path: (_) @prefix
    list: (use_list
      (identifier) @module)))

(use_declaration
  argument: (scoped_use_list
    path: (_) @prefix
    list: (use_list
      (scoped_identifier) @module)))

; Fallback: whole use declaration text
(use_declaration) @module
"#;

const INHERIT_QUERY: &str = r#"
(impl_item
  trait: (type_identifier) @parent
  type: (type_identifier) @child)

(impl_item
  trait: (scoped_type_identifier
    name: (type_identifier) @parent)
  type: (type_identifier) @child)

(impl_item
  trait: (generic_type
    type: (type_identifier) @parent)
  type: (type_identifier) @child)

(impl_item
  trait: (type_identifier) @parent
  type: (generic_type
    type: (type_identifier) @child))
"#;

const PARAM_QUERY: &str = r#"
(parameter
  pattern: (identifier) @param)

(self_parameter) @param
"#;

const VARIABLE_QUERY: &str = r#"
(let_declaration
  pattern: (identifier) @var)
"#;

const MEMBER_OF_QUERY: &str = r#"
(impl_item
  type: (type_identifier) @parent
  body: (declaration_list
    (function_item
      name: (identifier) @method) @method_entity))
"#;

const TYPE_REF_QUERY: &str = r#"
(type_identifier) @type_ref
"#;

const FIELD_ACCESS_QUERY: &str = r#"
(field_expression
  field: (field_identifier) @field)
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
    static DEF: OnceLock<Query> = OnceLock::new();
    static CALL: OnceLock<Query> = OnceLock::new();
    static IMPORT: OnceLock<Query> = OnceLock::new();
    static INHERIT: OnceLock<Query> = OnceLock::new();
    static PARAM: OnceLock<Query> = OnceLock::new();
    static VAR: OnceLock<Query> = OnceLock::new();
    let def_q = once_query(&DEF, &lang, DEF_QUERY, "rust def");
    let call_q = once_query(&CALL, &lang, CALL_QUERY, "rust call");
    let import_q = once_query(&IMPORT, &lang, IMPORT_QUERY, "rust import");
    let inherit_q = once_query(&INHERIT, &lang, INHERIT_QUERY, "rust inherit");
    let param_q = once_query(&PARAM, &lang, PARAM_QUERY, "rust param");
    let var_q = once_query(&VAR, &lang, VARIABLE_QUERY, "rust var");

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
                .capture_index_for_name("struct_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Struct,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("enum_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Enum,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("trait_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Trait,
        },
        // Real modules (mod foo)
        DefCaptures {
            entity: def_q
                .capture_index_for_name("mod_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Module,
        },
        // impl blocks still as Module for id stability with existing graphs
        DefCaptures {
            entity: def_q
                .capture_index_for_name("impl_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Module,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("type_alias_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::TypeAlias,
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
                .capture_index_for_name("macro_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Macro,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("variant_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::EnumVariant,
        },
    ];

    let mut result = extract_all(
        source,
        path,
        Language::Rust,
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
            edge_kind: EdgeKind::Implements,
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

    augment_navigation_edges(source, path, tree, &mut result);
    result
}

fn augment_navigation_edges(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
    let src = source.as_bytes();
    let root = tree.root_node();
    let fid = file_id(path);

    // MEMBER_OF edges from impl methods to parent type.
    if let Ok(member_q) = Query::new(&lang, MEMBER_OF_QUERY) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&member_q, root, src);
        while let Some(m) = matches.next() {
            let mut parent_name = None::<String>;
            let mut method_name = None::<String>;
            let mut method_line = None::<u32>;
            for cap in m.captures.iter() {
                let cap_name = &member_q.capture_names()[cap.index as usize];
                if *cap_name == "parent" {
                    parent_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                } else if *cap_name == "method" {
                    method_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                } else if *cap_name == "method_entity" {
                    method_line = Some(cap.node.start_position().row as u32 + 1);
                }
            }
            let (Some(parent_name), Some(method_name), Some(method_line)) =
                (parent_name, method_name, method_line)
            else {
                continue;
            };
            let Some(parent) = result
                .nodes
                .iter()
                .find(|n| {
                    matches!(
                        n.kind,
                        EntityKind::Struct
                            | EntityKind::Class
                            | EntityKind::Trait
                            | EntityKind::Enum
                            | EntityKind::TypeAlias
                    ) && n.name == parent_name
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

#[cfg(test)]
mod tests {
    use super::*;
    use tree_sitter::Parser;

    fn parse_rust(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap()
    }

    #[test]
    fn test_parse_function() {
        let source = r#"
            fn main() {
                println!("hello");
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("main.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "main" && n.kind == EntityKind::Function)
        );
    }

    #[test]
    fn test_parse_struct() {
        let source = r#"
            struct Point {
                x: i32,
                y: i32,
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("point.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Point" && n.kind == EntityKind::Struct)
        );
    }

    #[test]
    fn test_parse_enum() {
        let source = r#"
            enum Color {
                Red,
                Green,
                Blue,
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("color.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Color" && n.kind == EntityKind::Enum)
        );
    }

    #[test]
    fn test_parse_trait() {
        let source = r#"
            trait Drawable {
                fn draw(&self);
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("drawable.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Drawable" && n.kind == EntityKind::Trait)
        );
    }

    #[test]
    fn test_parse_impl() {
        let source = r#"
            struct Point;
            impl Point {
                fn new() -> Self { Point }
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("point.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Point" && n.kind == EntityKind::Module)
        );
    }

    #[test]
    fn test_parse_type_alias() {
        let source = r#"
            type Result<T> = std::result::Result<T, Box<dyn std::error::Error>>;
        "#;
        let tree = parse_rust(source);
        let path = Path::new("result.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Result" && n.kind == EntityKind::TypeAlias)
        );
    }

    #[test]
    fn test_parse_const() {
        let source = r#"
            const MAX_SIZE: usize = 1024;
        "#;
        let tree = parse_rust(source);
        let path = Path::new("config.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "MAX_SIZE" && n.kind == EntityKind::Constant)
        );
    }

    #[test]
    fn test_parse_macro() {
        let source = r#"
            macro_rules! vec_of_strings {
                ($($x:expr),*) => {
                    vec![$($x.to_string()),*]
                };
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("macros.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "vec_of_strings" && n.kind == EntityKind::Macro)
        );
    }

    #[test]
    fn test_parse_trait_impl() {
        let source = r#"
            struct Point;
            trait Drawable { fn draw(&self); }
            impl Drawable for Point {
                fn draw(&self) {}
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("point.rs");
        let result = extract(source, path, &tree);

        assert!(
            result
                .edges
                .iter()
                .any(|e| matches!(e.kind, EdgeKind::Implements))
        );
    }

    #[test]
    fn test_parse_result_populates_calls_and_imports() {
        let source = r#"
            use foo;

            fn helper() {}

            fn main() {
                helper();
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("main.rs");
        let result = extract(source, path, &tree);

        assert!(result.calls.iter().any(|call| call == "helper"));
        assert!(result.imports.iter().any(|module| module == "foo"));
    }

    #[test]
    fn test_parse_long_utf8_function_source_does_not_panic() {
        let body = "€".repeat(2000);
        let source = format!("fn unicode() {{ let text = \"{body}\"; }}");
        let tree = parse_rust(&source);
        let path = Path::new("unicode.rs");
        let result = extract(&source, path, &tree);

        let function = result
            .nodes
            .iter()
            .find(|node| node.name == "unicode" && node.kind == EntityKind::Function)
            .expect("unicode function should be extracted");

        let snippet = function
            .source
            .as_deref()
            .expect("function snippet should be present");
        assert!(snippet.len() <= 4096);
        assert!(snippet.contains("fn unicode()"));
    }

    #[test]
    fn test_variable_id_uses_entity_id_prefix() {
        let source = r#"
            fn main() {
                let answer = 42;
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("vars.rs");
        let result = extract(source, path, &tree);
        let var = result
            .nodes
            .iter()
            .find(|n| n.name == "answer" && n.kind == EntityKind::Variable)
            .expect("let binding should produce a Variable node");
        assert!(
            var.id.starts_with("Variable:"),
            "variable ids must use PascalCase EntityKind prefix, got {}",
            var.id
        );
        assert!(!var.id.starts_with("var:"), "legacy lowercase var: prefix is forbidden");
    }

    #[test]
    fn test_parse_scoped_and_generic_calls() {
        let source = r#"
            fn run() {
                std::mem::drop::<i32>(1);
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("calls.rs");
        let result = extract(source, path, &tree);

        assert!(result.calls.iter().any(|call| call == "drop"));
    }

    #[test]
    fn test_parse_grouped_use_imports() {
        let source = r#"
            use std::{io, fs};
            use crate::module::{TypeA, TypeB};
        "#;
        let tree = parse_rust(source);
        let path = Path::new("imports.rs");
        let result = extract(source, path, &tree);

        assert!(result.imports.iter().any(|m| m == "std::{io, fs}"));
        assert!(
            result
                .imports
                .iter()
                .any(|m| m == "crate::module::{TypeA, TypeB}")
        );
    }

    #[test]
    fn test_parse_navigation_edges() {
        let source = r#"
            struct Profile { id: i32 }
            struct User { id: i32 }
            impl User {
                fn get_id(&self) -> Profile { Profile { id: self.id } }
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("user.rs");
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
    fn test_type_reference_resolves_local_struct() {
        let source = r#"
            struct Profile { id: i32 }
            struct User { profile: Profile }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("user.rs");
        let result = extract(source, path, &tree);
        let profile = result
            .nodes
            .iter()
            .find(|n| n.name == "Profile" && n.kind == EntityKind::Struct)
            .expect("Profile struct");
        assert!(
            result
                .edges
                .iter()
                .any(|e| { e.kind == EdgeKind::TypeReference && e.to == profile.id }),
            "TYPE_REFERENCE should resolve same-file struct without call_target placeholder"
        );
    }
}
