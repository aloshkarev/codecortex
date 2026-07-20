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
; Direct declarator
(function_definition
  declarator: (function_declarator
    declarator: (identifier) @name)) @entity

; Pointer return: int *foo(void)
(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (identifier) @name))) @entity

; Nested pointer: int **foo(void)
(function_definition
  declarator: (pointer_declarator
    declarator: (pointer_declarator
      declarator: (function_declarator
        declarator: (identifier) @name)))) @entity

; Header prototypes (no body)
(declaration
  declarator: (function_declarator
    declarator: (identifier) @name)) @entity

(declaration
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (identifier) @name))) @entity

(struct_specifier
  name: (type_identifier) @name) @struct_entity

(union_specifier
  name: (type_identifier) @name) @struct_entity

(enum_specifier
  name: (type_identifier) @name) @enum_entity

(type_definition
  declarator: (type_identifier) @name) @typedef_entity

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
  function: (field_expression
    field: (field_identifier) @call))

(call_expression
  function: (parenthesized_expression
    (pointer_expression
      argument: (identifier) @call)))
"#;

const IMPORT_QUERY: &str = r#"
(preproc_include
  path: (system_lib_string) @module)

(preproc_include
  path: (string_literal) @module)
"#;

const PARAM_QUERY: &str = r#"
(parameter_declaration
  declarator: (identifier) @param)

(parameter_declaration
  declarator: (pointer_declarator
    declarator: (identifier) @param))

(parameter_declaration
  declarator: (pointer_declarator
    declarator: (pointer_declarator
      declarator: (identifier) @param)))

(parameter_declaration
  declarator: (array_declarator
    declarator: (identifier) @param))
"#;

const TYPE_REF_QUERY: &str = r#"
(type_identifier) @type_ref
"#;

const FIELD_ACCESS_QUERY: &str = r#"
(field_expression
  field: (field_identifier) @field)
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_c::LANGUAGE.into();
    static DEF: OnceLock<Query> = OnceLock::new();
    static CALL: OnceLock<Query> = OnceLock::new();
    static IMPORT: OnceLock<Query> = OnceLock::new();
    static PARAM: OnceLock<Query> = OnceLock::new();
    let def_q = once_query(&DEF, &lang, DEF_QUERY, "c def");
    let call_q = once_query(&CALL, &lang, CALL_QUERY, "c call");
    let import_q = once_query(&IMPORT, &lang, IMPORT_QUERY, "c import");
    let param_q = once_query(&PARAM, &lang, PARAM_QUERY, "c param");

    let def_sets = vec![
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
                .capture_index_for_name("typedef_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::TypeAlias,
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
        Language::C,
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

    augment_c_has_field(source, path, tree, &mut result);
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
(struct_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (field_identifier) @field)))

(struct_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (field_identifier) @field))))

(union_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (field_identifier) @field)))
"#;

fn augment_c_has_field(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_c::LANGUAGE.into();
    static Q: OnceLock<Query> = OnceLock::new();
    let q = once_query(&Q, &lang, HAS_FIELD_QUERY, "c has_field");
    let src = source.as_bytes();
    let root = tree.root_node();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(q, root, src);
    while let Some(m) = matches.next() {
        let mut struct_name = None::<String>;
        let mut field_name = None::<String>;
        let mut field_line = None::<u32>;
        for cap in m.captures.iter() {
            let name = &q.capture_names()[cap.index as usize];
            match *name {
                "struct" => {
                    struct_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                }
                "field" => {
                    field_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                    field_line = Some(cap.node.start_position().row as u32 + 1);
                }
                _ => {}
            }
        }
        let (Some(struct_name), Some(field_name), Some(field_line)) =
            (struct_name, field_name, field_line)
        else {
            continue;
        };
        let Some(struct_id) = result
            .nodes
            .iter()
            .find(|n| {
                matches!(n.kind, EntityKind::Struct | EntityKind::TypeAlias)
                    && n.name == struct_name
            })
            .map(|n| n.id.clone())
        else {
            continue;
        };
        let field_id = entity_id(&EntityKind::Field, path, &field_name, field_line);
        push_unique_edge(
            &mut result.edges,
            CodeEdge {
                from: struct_id,
                to: field_id,
                kind: EdgeKind::HasField,
                properties: HashMap::new(),
            },
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::EdgeKind;
    use tree_sitter::Parser;

    fn parse_c(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_c::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap()
    }

    #[test]
    fn extracts_c_field_calls() {
        let source = r#"
            struct Api { void (*ping)(int); };
            void run(struct Api api) { api.ping(1); }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("api.c"), &tree);

        assert!(result.calls.iter().any(|call| call == "ping"));
    }

    #[test]
    fn extracts_c_dereferenced_function_pointer_calls() {
        let source = r#"
            void run(void (*cb)(int)) {
                (*cb)(1);
            }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("callbacks.c"), &tree);

        assert!(result.calls.iter().any(|call| call == "cb"));
    }

    #[test]
    fn extracts_pointer_return_function() {
        let source = r#"
            int *make_buffer(int n) {
                return 0;
            }
            char **make_table(void) {
                return 0;
            }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("ptr.c"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "make_buffer" && n.kind == EntityKind::Function),
            "pointer-return function must be indexed"
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "make_table" && n.kind == EntityKind::Function),
            "nested pointer-return function must be indexed"
        );
    }

    #[test]
    fn extracts_function_prototype_in_header() {
        let source = r#"
            int *alloc(size_t n);
            void free_buf(void *p);
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("api.h"), &tree);
        assert!(result.nodes.iter().any(|n| n.name == "alloc"));
        assert!(result.nodes.iter().any(|n| n.name == "free_buf"));
    }

    #[test]
    fn extracts_c_pointer_parameters() {
        let source = r#"
            void write_value(int *out_value) {
                *out_value = 42;
            }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("params.c"), &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::Parameter && n.name == "out_value")
        );
    }

    #[test]
    fn extracts_typedef_union_fields_and_nav() {
        let source = r#"
            typedef struct Point {
                int x;
                int y;
            } Point;
            union U { int i; float f; };
            void use(Point p) {
                int z = p.x;
            }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("types.c"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Point" && matches!(n.kind, EntityKind::Struct | EntityKind::TypeAlias))
        );
        assert!(result.nodes.iter().any(|n| n.kind == EntityKind::Field && n.name == "x"));
        assert!(result.nodes.iter().any(|n| n.name == "U" && n.kind == EntityKind::Struct));
        assert!(
            result
                .edges
                .iter()
                .any(|e| e.kind == EdgeKind::FieldAccess || e.kind == EdgeKind::TypeReference)
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::HasField),
            "struct should HAS_FIELD its members"
        );
    }
}
