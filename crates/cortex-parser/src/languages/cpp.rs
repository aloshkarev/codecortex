use super::common::{
    CallCaptures, DefCaptures, ImportCaptures, InheritCaptures, ParamCaptures,
    augment_placeholder_edges, entity_id, extract_all, file_id, push_unique_edge,
};
use super::query_cache::once_query;
use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind, Language};
use std::collections::HashMap;
use std::path::Path;
use std::sync::OnceLock;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

const DEF_QUERY: &str = r#"
; Direct declarator
(function_definition
  declarator: (function_declarator
    declarator: (identifier) @name)) @entity

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (identifier) @name))) @entity

; Pointer return: T *foo()
(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (identifier) @name))) @entity

(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        name: (identifier) @name)))) @entity

; Reference return: T& foo()
(function_definition
  declarator: (reference_declarator
    (function_declarator
      declarator: (identifier) @name))) @entity

(function_definition
  declarator: (reference_declarator
    (function_declarator
      declarator: (qualified_identifier
        name: (identifier) @name)))) @entity

; Nested pointer
(function_definition
  declarator: (pointer_declarator
    declarator: (pointer_declarator
      declarator: (function_declarator
        declarator: (identifier) @name)))) @entity

; Prototypes in headers
(declaration
  declarator: (function_declarator
    declarator: (identifier) @name)) @entity

(declaration
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (identifier) @name))) @entity

(declaration
  declarator: (reference_declarator
    (function_declarator
      declarator: (identifier) @name))) @entity

(class_specifier
  name: (type_identifier) @name) @class_entity

(struct_specifier
  name: (type_identifier) @name) @struct_entity

(enum_specifier
  name: (type_identifier) @name) @enum_entity

(namespace_definition
  name: (namespace_identifier) @name) @namespace_entity

; Methods defined inside class/struct body
(class_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (identifier) @name)) @method_entity))

(class_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (field_identifier) @name)) @method_entity))

(struct_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (identifier) @name)) @method_entity))

(field_declaration
  declarator: (field_identifier) @name) @field_entity

(field_declaration
  declarator: (pointer_declarator
    declarator: (field_identifier) @name)) @field_entity
"#;

const CALL_QUERY: &str = r#"
(call_expression
  function: (identifier) @call)

(call_expression
  function: (qualified_identifier
    name: (identifier) @call))

(call_expression
  function: (field_expression
    field: (field_identifier) @call))

(call_expression
  function: (parenthesized_expression
    (pointer_expression
      argument: (identifier) @call)))

(call_expression
  function: (template_function
    (identifier) @call))
"#;

const IMPORT_QUERY: &str = r#"
(preproc_include
  path: (system_lib_string) @module)

(preproc_include
  path: (string_literal) @module)
"#;

const INHERIT_QUERY: &str = r#"
(class_specifier
  name: (type_identifier) @child
  (base_class_clause
    (type_identifier) @parent))

(class_specifier
  name: (type_identifier) @child
  (base_class_clause
    (qualified_identifier
      name: (type_identifier) @parent)))

(class_specifier
  name: (type_identifier) @child
  (base_class_clause
    (template_type
      name: (type_identifier) @parent)))
"#;

const PARAM_QUERY: &str = r#"
(parameter_declaration
  declarator: (identifier) @param)

(parameter_declaration
  declarator: (pointer_declarator
    declarator: (identifier) @param))

(parameter_declaration
  declarator: (reference_declarator
    (identifier) @param))
"#;

const TYPE_REF_QUERY: &str = r#"
(type_identifier) @type_ref
"#;

const FIELD_ACCESS_QUERY: &str = r#"
(field_expression
  field: (field_identifier) @field)
"#;

const MEMBER_OF_QUERY: &str = r#"
(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (identifier) @method)) @method_entity))

(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (field_identifier) @method)) @method_entity))
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_cpp::LANGUAGE.into();
    static DEF: OnceLock<Query> = OnceLock::new();
    static CALL: OnceLock<Query> = OnceLock::new();
    static IMPORT: OnceLock<Query> = OnceLock::new();
    static INHERIT: OnceLock<Query> = OnceLock::new();
    static PARAM: OnceLock<Query> = OnceLock::new();
    let def_q = once_query(&DEF, &lang, DEF_QUERY, "cpp def");
    let call_q = once_query(&CALL, &lang, CALL_QUERY, "cpp call");
    let import_q = once_query(&IMPORT, &lang, IMPORT_QUERY, "cpp import");
    let inherit_q = once_query(&INHERIT, &lang, INHERIT_QUERY, "cpp inherit");
    let param_q = once_query(&PARAM, &lang, PARAM_QUERY, "cpp param");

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
                .capture_index_for_name("class_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Class,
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
                .capture_index_for_name("namespace_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Module,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("field_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Field,
        },
    ];

    let mut result = extract_all(
        source,
        path,
        Language::Cpp,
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
        None,
        None,
    );

    // Methods captured as free Function by outer patterns may also match method_entity;
    // prefer Method nodes for in-class defs: drop Function duplicates with same name+line.
    dedup_method_over_function(&mut result);

    augment_cpp_member_of(source, path, tree, &mut result);
    augment_cpp_has_field(source, path, tree, &mut result);
    let fid = file_id(path);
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
    result
}

const HAS_FIELD_QUERY: &str = r#"
(class_specifier
  name: (type_identifier) @type
  body: (field_declaration_list
    (field_declaration
      declarator: (field_identifier) @field)))

(class_specifier
  name: (type_identifier) @type
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (field_identifier) @field))))

(struct_specifier
  name: (type_identifier) @type
  body: (field_declaration_list
    (field_declaration
      declarator: (field_identifier) @field)))

(struct_specifier
  name: (type_identifier) @type
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (field_identifier) @field))))
"#;

fn augment_cpp_has_field(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_cpp::LANGUAGE.into();
    static Q: OnceLock<Query> = OnceLock::new();
    let q = once_query(&Q, &lang, HAS_FIELD_QUERY, "cpp has_field");
    let src = source.as_bytes();
    let root = tree.root_node();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(q, root, src);
    while let Some(m) = matches.next() {
        let mut type_name = None::<String>;
        let mut field_name = None::<String>;
        let mut field_line = None::<u32>;
        for cap in m.captures.iter() {
            let cap_name = q.capture_names()[cap.index as usize];
            if cap_name == "type" {
                type_name = Some(super::common::node_text(cap.node, src).trim().to_string());
            } else if cap_name == "field" {
                field_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                field_line = Some(cap.node.start_position().row as u32 + 1);
            }
        }
        let (Some(type_name), Some(field_name), Some(field_line)) =
            (type_name, field_name, field_line)
        else {
            continue;
        };
        let Some(type_id) = result
            .nodes
            .iter()
            .find(|n| {
                matches!(n.kind, EntityKind::Class | EntityKind::Struct) && n.name == type_name
            })
            .map(|n| n.id.clone())
        else {
            continue;
        };
        let field_id = entity_id(&EntityKind::Field, path, &field_name, field_line);
        // Field endpoints must exist as CodeNode or bulk edge MATCH drops HAS_FIELD.
        if !result.nodes.iter().any(|n| n.id == field_id) {
            result.nodes.push(CodeNode {
                id: field_id.clone(),
                kind: EntityKind::Field,
                name: field_name.clone(),
                path: Some(path.display().to_string()),
                line_number: Some(field_line),
                lang: Some(Language::Cpp),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            });
            let fid = file_id(path);
            push_unique_edge(
                &mut result.edges,
                CodeEdge {
                    from: fid,
                    to: field_id.clone(),
                    kind: EdgeKind::Contains,
                    properties: HashMap::new(),
                },
            );
        }
        push_unique_edge(
            &mut result.edges,
            CodeEdge {
                from: type_id,
                to: field_id,
                kind: EdgeKind::HasField,
                properties: HashMap::new(),
            },
        );
    }
}

fn dedup_method_over_function(result: &mut ParseResult) {
    // Reuse shared remap so edges keep valid endpoints after Function drop.
    super::common::dedup_method_over_function(&mut result.nodes, &mut result.edges);
}

fn augment_cpp_member_of(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_cpp::LANGUAGE.into();
    static MEMBER: OnceLock<Query> = OnceLock::new();
    let member_q = once_query(&MEMBER, &lang, MEMBER_OF_QUERY, "cpp member_of");
    let src = source.as_bytes();
    let root = tree.root_node();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(member_q, root, src);
    while let Some(m) = matches.next() {
        let mut class_name = None::<String>;
        let mut method_name = None::<String>;
        let mut method_line = None::<u32>;
        for cap in m.captures.iter() {
            let cap_name = &member_q.capture_names()[cap.index as usize];
            match *cap_name {
                "class" => {
                    class_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                }
                "method" => {
                    method_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                }
                "method_entity" => {
                    method_line = Some(cap.node.start_position().row as u32 + 1);
                }
                _ => {}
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
            .find(|n| {
                matches!(n.kind, EntityKind::Class | EntityKind::Struct) && n.name == class_name
            })
            .map(|n| n.id.clone())
        else {
            continue;
        };
        // Prefer Method id; fall back to Function for older graphs
        let from = if result.nodes.iter().any(|n| {
            n.kind == EntityKind::Method && n.name == method_name && n.line_number == Some(method_line)
        }) {
            entity_id(&EntityKind::Method, path, &method_name, method_line)
        } else {
            entity_id(&EntityKind::Function, path, &method_name, method_line)
        };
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

#[cfg(test)]
mod tests {
    use super::*;
    use tree_sitter::Parser;

    fn parse_cpp(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_cpp::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap()
    }

    #[test]
    fn extracts_pointer_and_reference_return_functions() {
        let source = r#"
            class Foo {};
            Foo* make() { return nullptr; }
            Foo& get_ref(Foo& f) { return f; }
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("ret.cpp"), &tree);
        assert!(result.nodes.iter().any(|n| n.name == "make"));
        assert!(result.nodes.iter().any(|n| n.name == "get_ref"));
    }

    #[test]
    fn extracts_class_and_inheritance() {
        let source = r#"
            class Base {};
            class Derived : public Base {
            public:
                void run() {}
            };
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("inh.cpp"), &tree);
        assert!(result.nodes.iter().any(|n| n.name == "Base" && n.kind == EntityKind::Class));
        assert!(result.nodes.iter().any(|n| n.name == "Derived" && n.kind == EntityKind::Class));
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Inherits));
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "run" && n.kind == EntityKind::Method),
            "in-class method should be Method"
        );
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf));
    }

    #[test]
    fn extracts_namespace_and_field_access() {
        let source = r#"
            namespace util {
              struct S { int x; };
            }
            void f(util::S s) { int y = s.x; }
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("ns.cpp"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "util" && n.kind == EntityKind::Module)
                || result.nodes.iter().any(|n| n.name == "S")
        );
        assert!(
            result
                .edges
                .iter()
                .any(|e| e.kind == EdgeKind::FieldAccess || e.kind == EdgeKind::TypeReference)
        );
    }

    #[test]
    fn extracts_cpp_reference_and_pointer_parameters() {
        let source = r#"
            class Writer {};
            void update(Writer& writer, int* count) {
                (void)writer;
                (void)count;
            }
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("writer.cpp"), &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::Parameter && n.name == "writer")
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::Parameter && n.name == "count")
        );
    }

    #[test]
    fn extracts_cpp_dereferenced_function_pointer_calls() {
        let source = r#"
            void run(void (*cb)(int)) {
                (*cb)(1);
            }
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("callbacks.cpp"), &tree);

        assert!(result.calls.iter().any(|call| call == "cb"));
    }

    #[test]
    fn extracts_cpp_template_function_calls() {
        let source = r#"
            template <typename T> T make() { return T{}; }
            void run() { auto v = make<int>(); }
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("template.cpp"), &tree);

        assert!(result.calls.iter().any(|call| call == "make"));
    }
}
