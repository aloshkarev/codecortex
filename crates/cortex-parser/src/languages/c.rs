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

; Triple pointer return: int ***foo(void)
(function_definition
  declarator: (pointer_declarator
    declarator: (pointer_declarator
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (identifier) @name))))) @entity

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

; Nested pointer field: T **pp
(field_declaration
  declarator: (pointer_declarator
    declarator: (pointer_declarator
      declarator: (field_identifier) @name))) @field_entity

; Array field: char buf[N]
(field_declaration
  declarator: (array_declarator
    declarator: (field_identifier) @name)) @field_entity

; int *items[N] — pointer_declarator wraps array_declarator (same as argv[])
(field_declaration
  declarator: (pointer_declarator
    declarator: (array_declarator
      declarator: (field_identifier) @name))) @field_entity

; Function-pointer field: void (*cb)(void)
(field_declaration
  declarator: (function_declarator
    declarator: (parenthesized_declarator
      (pointer_declarator
        declarator: (field_identifier) @name)))) @field_entity

; Macros
(preproc_function_def
  name: (identifier) @name) @macro_entity

(preproc_def
  name: (identifier) @name) @macro_entity

; Enum variants
(enumerator
  name: (identifier) @name) @variant_entity

; File-scope static / const globals (common C pattern)
(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (identifier) @name) @const_entity)

(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (init_declarator
      declarator: (identifier) @name)) @const_entity)

; static/const pointer globals: const char *name = "x"
(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (pointer_declarator
      declarator: (identifier) @name)) @const_entity)

(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (init_declarator
      declarator: (pointer_declarator
        declarator: (identifier) @name))) @const_entity)

; static array / array-of-ptr globals
(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (array_declarator
      declarator: (identifier) @name)) @const_entity)

(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (array_declarator
      declarator: (pointer_declarator
        declarator: (identifier) @name))) @const_entity)

(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (init_declarator
      declarator: (array_declarator
        declarator: (identifier) @name))) @const_entity)

; static function-pointer global: static void (*hook)(void);
(translation_unit
  (declaration
    (storage_class_specifier) @_sc
    declarator: (function_declarator
      declarator: (parenthesized_declarator
        (pointer_declarator
          declarator: (identifier) @name)))) @const_entity)

(translation_unit
  (declaration
    (type_qualifier) @_tq
    declarator: (identifier) @name) @const_entity)

(translation_unit
  (declaration
    (type_qualifier) @_tq
    declarator: (init_declarator
      declarator: (identifier) @name)) @const_entity)

(translation_unit
  (declaration
    (type_qualifier) @_tq
    declarator: (pointer_declarator
      declarator: (identifier) @name)) @const_entity)

(translation_unit
  (declaration
    (type_qualifier) @_tq
    declarator: (init_declarator
      declarator: (pointer_declarator
        declarator: (identifier) @name))) @const_entity)

; Bare file-scope globals: int g; / int g = 1;
(translation_unit
  (declaration
    type: (_)
    declarator: (identifier) @name) @const_entity)

(translation_unit
  (declaration
    type: (_)
    declarator: (init_declarator
      declarator: (identifier) @name)) @const_entity)

(translation_unit
  (declaration
    type: (_)
    declarator: (array_declarator
      declarator: (identifier) @name)) @const_entity)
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

; (*p->fn)() / (*ops.run)()
(call_expression
  function: (parenthesized_expression
    (pointer_expression
      argument: (field_expression
        field: (field_identifier) @call))))

; (ops->run)(ops) — parenthesized field without explicit *
(call_expression
  function: (parenthesized_expression
    (field_expression
      field: (field_identifier) @call)))

; ((fn_t)p)(…) cast-wrapped call — capture the cast type name when simple
(call_expression
  function: (cast_expression
    type: (type_descriptor
      type: (type_identifier) @call)))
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

; char *argv[] — tree-sitter nests as pointer_declarator → array_declarator
(parameter_declaration
  declarator: (pointer_declarator
    declarator: (array_declarator
      declarator: (identifier) @param)))

; Function-pointer parameter: void (*cb)(int)
(parameter_declaration
  declarator: (function_declarator
    declarator: (parenthesized_declarator
      (pointer_declarator
        declarator: (identifier) @param))))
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
        DefCaptures {
            entity: def_q
                .capture_index_for_name("const_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Constant,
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
    stamp_c_static_linkage(source, path, tree, &mut result);
    stamp_c_static_from_snippet(&mut result);
    stamp_c_is_test(path, &mut result);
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

(struct_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (pointer_declarator
          declarator: (field_identifier) @field)))))

(struct_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (array_declarator
        declarator: (field_identifier) @field))))

(struct_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (array_declarator
          declarator: (field_identifier) @field)))))

(struct_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (function_declarator
        declarator: (parenthesized_declarator
          (pointer_declarator
            declarator: (field_identifier) @field))))))

; Anonymous typedef struct { … } Name — capture typedef name as @struct
(type_definition
  type: (struct_specifier
    body: (field_declaration_list
      (field_declaration
        declarator: (field_identifier) @field)))
  declarator: (type_identifier) @struct)

(type_definition
  type: (struct_specifier
    body: (field_declaration_list
      (field_declaration
        declarator: (pointer_declarator
          declarator: (field_identifier) @field))))
  declarator: (type_identifier) @struct)

(type_definition
  type: (struct_specifier
    body: (field_declaration_list
      (field_declaration
        declarator: (pointer_declarator
          declarator: (pointer_declarator
            declarator: (field_identifier) @field)))))
  declarator: (type_identifier) @struct)

(type_definition
  type: (struct_specifier
    body: (field_declaration_list
      (field_declaration
        declarator: (array_declarator
          declarator: (field_identifier) @field))))
  declarator: (type_identifier) @struct)

(type_definition
  type: (struct_specifier
    body: (field_declaration_list
      (field_declaration
        declarator: (pointer_declarator
          declarator: (array_declarator
            declarator: (field_identifier) @field)))))
  declarator: (type_identifier) @struct)

(type_definition
  type: (struct_specifier
    body: (field_declaration_list
      (field_declaration
        declarator: (function_declarator
          declarator: (parenthesized_declarator
            (pointer_declarator
              declarator: (field_identifier) @field))))))
  declarator: (type_identifier) @struct)

(union_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (field_identifier) @field)))

(union_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (field_identifier) @field))))

(union_specifier
  name: (type_identifier) @struct
  body: (field_declaration_list
    (field_declaration
      declarator: (array_declarator
        declarator: (field_identifier) @field))))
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
        if !result.nodes.iter().any(|n| n.id == field_id) {
            result.nodes.push(cortex_core::CodeNode {
                id: field_id.clone(),
                kind: EntityKind::Field,
                name: field_name.clone(),
                path: Some(path.display().to_string()),
                line_number: Some(field_line),
                lang: Some(Language::C),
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
                from: struct_id,
                to: field_id,
                kind: EdgeKind::HasField,
                properties: HashMap::new(),
            },
        );
    }
}

/// Fallback: stamp `is_static` from source snippet when attribute order defeated the query.
fn stamp_c_static_from_snippet(result: &mut ParseResult) {
    for n in result.nodes.iter_mut() {
        if n.kind != EntityKind::Function {
            continue;
        }
        if n.properties.get("is_static").map(String::as_str) == Some("true") {
            continue;
        }
        let Some(src) = n.source.as_deref() else {
            continue;
        };
        // Leading tokens before `(` — allow attributes / inline before static
        let head = src.split('(').next().unwrap_or(src);
        let tokens: Vec<&str> = head
            .split(|c: char| c.is_whitespace() || c == '*' || c == '\n')
            .filter(|t| !t.is_empty())
            .collect();
        if tokens.contains(&"static") {
            n.properties.insert("is_static".into(), "true".into());
            n.properties.insert("linkage".into(), "internal".into());
        }
    }
}

/// Stamp `is_test` for C test files / names (analyzer Cypher can use prop directly).
fn stamp_c_is_test(path: &Path, result: &mut ParseResult) {
    let path_s = path.to_string_lossy().replace('\\', "/");
    let path_is_test = path_s.contains("/tests/")
        || path_s.contains("/test/")
        || path_s.ends_with("_test.c")
        || path_s.ends_with("_tests.c")
        || path_s.ends_with("_spec.c")
        || path_s.ends_with("/test.c")
        || path_s == "test.c";
    for n in result.nodes.iter_mut() {
        if !matches!(n.kind, EntityKind::Function | EntityKind::Method) {
            continue;
        }
        let name_is_test = n.name.starts_with("test_")
            || n.name.starts_with("TEST_")
            || n.name.starts_with("check_")
            || n.name.starts_with("unity_")
            || n.name.starts_with("cmocka_");
        if path_is_test || name_is_test {
            n.properties.insert("is_test".into(), "true".into());
        }
    }
}

/// Stamp `is_static=true` on Functions with `static` storage class (file-local linkage).
///
/// Matches by entity-node start line (same as `extract_all`) so multi-line
/// `static int *\nfoo(void)` still links; falls back to name+path among Functions.
fn stamp_c_static_linkage(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_c::LANGUAGE.into();
    let qstr = r#"
(function_definition
  (storage_class_specifier) @sc
  declarator: (function_declarator
    declarator: (identifier) @name)) @fn

(function_definition
  (storage_class_specifier) @sc
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (identifier) @name))) @fn

(function_definition
  (storage_class_specifier) @sc
  declarator: (pointer_declarator
    declarator: (pointer_declarator
      declarator: (function_declarator
        declarator: (identifier) @name)))) @fn

(declaration
  (storage_class_specifier) @sc
  declarator: (function_declarator
    declarator: (identifier) @name)) @fn

(declaration
  (storage_class_specifier) @sc
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (identifier) @name))) @fn
"#;
    let Ok(q) = Query::new(&lang, qstr) else {
        return;
    };
    let src = source.as_bytes();
    let path_s = path.display().to_string();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&q, tree.root_node(), src);
    while let Some(m) = matches.next() {
        let mut name = None::<String>;
        let mut entity_line = None::<u32>;
        let mut is_static = false;
        for cap in m.captures.iter() {
            let cname = q.capture_names()[cap.index as usize];
            match cname {
                "name" => {
                    name = Some(super::common::node_text(cap.node, src).trim().to_string());
                }
                "fn" => {
                    // Same line basis as extract_all (entity node start).
                    entity_line = Some(cap.node.start_position().row as u32 + 1);
                }
                "sc" => {
                    let t = super::common::node_text(cap.node, src).trim();
                    if t == "static" {
                        is_static = true;
                    }
                }
                _ => {}
            }
        }
        if !is_static {
            continue;
        }
        let Some(name) = name else {
            continue;
        };
        let stamped = if let Some(line) = entity_line {
            let id = entity_id(&EntityKind::Function, path, &name, line);
            if let Some(n) = result.nodes.iter_mut().find(|n| n.id == id) {
                n.properties.insert("is_static".into(), "true".into());
                n.properties.insert("linkage".into(), "internal".into());
                true
            } else {
                false
            }
        } else {
            false
        };
        if !stamped {
            // Fallback: unique Function with this name in this file
            let mut matches_idx: Vec<usize> = result
                .nodes
                .iter()
                .enumerate()
                .filter(|(_, n)| {
                    n.kind == EntityKind::Function
                        && n.name == name
                        && n.path.as_deref() == Some(path_s.as_str())
                })
                .map(|(i, _)| i)
                .collect();
            if matches_idx.len() == 1 {
                let i = matches_idx.remove(0);
                result.nodes[i]
                    .properties
                    .insert("is_static".into(), "true".into());
                result.nodes[i]
                    .properties
                    .insert("linkage".into(), "internal".into());
            } else if let Some(line) = entity_line
                && let Some(i) = matches_idx
                    .into_iter()
                    .find(|&i| result.nodes[i].line_number == Some(line))
            {
                result.nodes[i]
                    .properties
                    .insert("is_static".into(), "true".into());
                result.nodes[i]
                    .properties
                    .insert("linkage".into(), "internal".into());
            }
        }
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
    fn extracts_file_scope_static_and_const() {
        let source = r#"
            static int counter = 0;
            const char *name = "x";
            static const int FLAG = 1;
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("globals.c"), &tree);
        let constants: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.kind == EntityKind::Constant)
            .map(|n| n.name.as_str())
            .collect();
        assert!(
            constants.contains(&"counter")
                || constants.contains(&"FLAG")
                || constants.contains(&"name"),
            "file-scope static/const should be Constant, got {:?}",
            result
                .nodes
                .iter()
                .map(|n| format!("{:?} {}", n.kind, n.name))
                .collect::<Vec<_>>()
        );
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
            result.nodes.iter().any(|n| n.name == "Point"
                && matches!(n.kind, EntityKind::Struct | EntityKind::TypeAlias))
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::Field && n.name == "x")
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "U" && n.kind == EntityKind::Struct)
        );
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

    #[test]
    fn extracts_macros_and_enum_variants() {
        let source = r#"
            #define MAX_LEN 64
            #define SQR(x) ((x)*(x))
            enum Color { Red, Green, Blue };
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("macro.h"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "MAX_LEN" && n.kind == EntityKind::Macro)
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "SQR" && n.kind == EntityKind::Macro)
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Red" && n.kind == EntityKind::EnumVariant)
        );
    }

    #[test]
    fn stamps_static_linkage_including_multiline() {
        let source = r#"
            static void helper(void) {}
            static int *
            make_local(void) { return 0; }
            static inline int add(int a, int b) { return a + b; }
            int public_api(void) { return 0; }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("local.c"), &tree);
        for name in ["helper", "make_local", "add"] {
            let n = result
                .nodes
                .iter()
                .find(|n| n.name == name && n.kind == EntityKind::Function)
                .unwrap_or_else(|| panic!("missing {name}"));
            assert_eq!(
                n.properties.get("is_static").map(String::as_str),
                Some("true"),
                "{name} must be is_static"
            );
            assert_eq!(
                n.properties.get("linkage").map(String::as_str),
                Some("internal")
            );
        }
        let pub_fn = result
            .nodes
            .iter()
            .find(|n| n.name == "public_api")
            .expect("public_api");
        assert_ne!(
            pub_fn.properties.get("is_static").map(String::as_str),
            Some("true")
        );
    }

    #[test]
    fn extracts_argv_style_and_fn_ptr_params() {
        let source = r#"
            int main(int argc, char *argv[]) {
                return argc;
            }
            void register_cb(void (*cb)(int)) {
                (*cb)(1);
            }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("argv.c"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::Parameter && n.name == "argv"),
            "argv[] param must be extracted"
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.kind == EntityKind::Parameter && n.name == "cb"),
            "fn-ptr param must be extracted"
        );
    }

    #[test]
    fn extracts_anonymous_typedef_struct_fields() {
        let source = r#"
            typedef struct {
                char buf[16];
                int *p;
                void (*cb)(void);
            } Box;
            void use(Box *b) { b->buf[0] = 0; }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("box.h"), &tree);
        assert!(result.nodes.iter().any(
            |n| n.name == "Box" && matches!(n.kind, EntityKind::TypeAlias | EntityKind::Struct)
        ));
        for field in ["buf", "p", "cb"] {
            assert!(
                result
                    .nodes
                    .iter()
                    .any(|n| n.kind == EntityKind::Field && n.name == field),
                "field {field} missing"
            );
        }
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::HasField),
            "HasField edges expected for typedef struct"
        );
    }

    #[test]
    fn extracts_ops_table_parenthesized_field_call() {
        let source = r#"
            struct Ops { void (*run)(void *); };
            void dispatch(struct Ops *ops) {
                (ops->run)(ops);
            }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("ops.c"), &tree);
        assert!(
            result.calls.iter().any(|c| c == "run"),
            "parenthesized field call must capture run, got {:?}",
            result.calls
        );
    }

    #[test]
    fn same_file_call_prefers_definition_over_prototype() {
        let source = r#"
            int api_add(int a, int b);
            int api_add(int a, int b) { return a + b; }
            int main(void) { return api_add(1, 2); }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("api.c"), &tree);
        let def = result
            .nodes
            .iter()
            .find(|n| {
                n.name == "api_add"
                    && n.properties.get("is_definition").map(String::as_str) == Some("true")
            })
            .expect("definition");
        let call = result
            .edges
            .iter()
            .find(|e| {
                e.kind == EdgeKind::Calls
                    && e.properties.get("callee_name").map(String::as_str) == Some("api_add")
            })
            .expect("CALLS api_add");
        assert_eq!(call.to, def.id, "same-file CALL must land on definition");
    }

    #[test]
    fn stamps_static_via_snippet_when_attribute_prefix() {
        // Even if query misses attribute-heavy forms, snippet fallback should catch static.
        let source = r#"
            static void helper(void) { }
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("attr.c"), &tree);
        let h = result
            .nodes
            .iter()
            .find(|n| n.name == "helper")
            .expect("helper");
        assert_eq!(
            h.properties.get("is_static").map(String::as_str),
            Some("true")
        );
    }

    #[test]
    fn stamps_is_test_for_test_file_path() {
        let source = r#"
            void suite_setup(void) {}
            void test_add(void) {}
        "#;
        let tree = parse_c(source);
        let result = extract(source, Path::new("src/math_test.c"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .filter(|n| n.kind == EntityKind::Function)
                .all(|n| n.properties.get("is_test").map(String::as_str) == Some("true")),
            "functions in *_test.c should be is_test"
        );
        let by_name = extract(source, Path::new("src/lib.c"), &tree);
        let t = by_name
            .nodes
            .iter()
            .find(|n| n.name == "test_add")
            .expect("test_add");
        assert_eq!(
            t.properties.get("is_test").map(String::as_str),
            Some("true")
        );
    }
}
