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

; Pointer/ref return in-class definitions: T* get() { } / T& ref() { }
; tree-sitter-cpp uses field_identifier for in-class method names.
(class_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (field_identifier) @name)) @method_entity)))

(class_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (identifier) @name)) @method_entity)))

(class_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (reference_declarator
        (function_declarator
          declarator: (field_identifier) @name)) @method_entity)))

(class_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (reference_declarator
        (function_declarator
          declarator: (identifier) @name)) @method_entity)))

(struct_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (identifier) @name)) @method_entity))

(struct_specifier
  body: (field_declaration_list
    (function_definition
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (field_identifier) @name)) @method_entity)))

(field_declaration
  declarator: (field_identifier) @name) @field_entity

(field_declaration
  declarator: (pointer_declarator
    declarator: (field_identifier) @name)) @field_entity

; In-class method *declarations* (headers: void foo();)
(class_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (function_declarator
        declarator: (identifier) @name)) @method_entity))

(class_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (function_declarator
        declarator: (field_identifier) @name)) @method_entity))

(class_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (field_identifier) @name)) @method_entity)))

(class_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (identifier) @name)) @method_entity)))

(class_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (reference_declarator
        (function_declarator
          declarator: (field_identifier) @name)) @method_entity)))

(class_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (reference_declarator
        (function_declarator
          declarator: (identifier) @name)) @method_entity)))

(struct_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (function_declarator
        declarator: (identifier) @name)) @method_entity))

(struct_specifier
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (field_identifier) @name)) @method_entity)))

; Out-of-line methods: Ret Class::method(...) — only when scope is present.
; Free ns::helper() remains Function via demote_unparented_methods when parent is not a type.
; tree-sitter-cpp models nested names as name:(qualified_identifier), not scope:(qualified_identifier).
; Class::method
(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      scope: (namespace_identifier) @out_class
      name: (identifier) @name)) @method_entity)

; ns::Class::method — parent_type is innermost scope before the method name
(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        scope: (namespace_identifier) @out_class
        name: (identifier) @name))) @method_entity)

; a::b::Class::method
(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @out_class
          name: (identifier) @name)))) @method_entity)

; a::b::c::Class::method (depth 4)
(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        name: (qualified_identifier
          name: (qualified_identifier
            scope: (namespace_identifier) @out_class
            name: (identifier) @name))))) @method_entity)

; Pointer return out-of-line: T* Class::make() / T* ns::Class::make()
(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @out_class
        name: (identifier) @name))) @method_entity)

(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @out_class
          name: (identifier) @name)))) @method_entity)

; Reference return out-of-line: T& Class::ref()
(function_definition
  declarator: (reference_declarator
    (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @out_class
        name: (identifier) @name))) @method_entity)

(function_definition
  declarator: (reference_declarator
    (function_declarator
      declarator: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @out_class
          name: (identifier) @name)))) @method_entity)

; Qualified free prototypes (headers): void Widget::run(); / void ns::Widget::run();
(declaration
  declarator: (function_declarator
    declarator: (qualified_identifier
      scope: (namespace_identifier) @out_class
      name: (identifier) @name)) @method_entity)

(declaration
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        scope: (namespace_identifier) @out_class
        name: (identifier) @name))) @method_entity)

(declaration
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @out_class
        name: (identifier) @name))) @method_entity)

; Macros
(preproc_function_def
  name: (identifier) @name) @macro_entity

(preproc_def
  name: (identifier) @name) @macro_entity

; Enum variants
(enumerator
  name: (identifier) @name) @variant_entity

; Template class/struct (type name still captured via nested class/struct patterns;
; also mark via dedicated template type captures when present)
(template_declaration
  (class_specifier
    name: (type_identifier) @name) @class_entity)

(template_declaration
  (struct_specifier
    name: (type_identifier) @name) @struct_entity)

(template_declaration
  (function_definition
    declarator: (function_declarator
      declarator: (identifier) @name)) @entity)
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

(struct_specifier
  name: (type_identifier) @child
  (base_class_clause
    (type_identifier) @parent))

(struct_specifier
  name: (type_identifier) @child
  (base_class_clause
    (qualified_identifier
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

(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (field_declaration
      declarator: (function_declarator
        declarator: (identifier) @method)) @method_entity))

(struct_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (function_definition
      declarator: (function_declarator
        declarator: (identifier) @method)) @method_entity))

(struct_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (field_declaration
      declarator: (function_declarator
        declarator: (identifier) @method)) @method_entity))

; Out-of-line: Class::method / ns::Class::method / a::b::Class::method / depth-4
(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      scope: (namespace_identifier) @class
      name: (identifier) @method)) @method_entity)

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @class
          name: (identifier) @method)))) @method_entity)

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        name: (qualified_identifier
          name: (qualified_identifier
            scope: (namespace_identifier) @class
            name: (identifier) @method))))) @method_entity)

; Pointer/ref out-of-line MemberOf
(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @class
          name: (identifier) @method)))) @method_entity)

(function_definition
  declarator: (reference_declarator
    (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

; In-class pointer/ref method decls for MemberOf (field_identifier)
(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (field_declaration
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (field_identifier) @method)) @method_entity)))

(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (field_declaration
      declarator: (reference_declarator
        (function_declarator
          declarator: (field_identifier) @method)) @method_entity)))

(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (function_definition
      declarator: (pointer_declarator
        declarator: (function_declarator
          declarator: (field_identifier) @method)) @method_entity)))

(class_specifier
  name: (type_identifier) @class
  body: (field_declaration_list
    (function_definition
      declarator: (reference_declarator
        (function_declarator
          declarator: (field_identifier) @method)) @method_entity)))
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
    demote_unparented_methods(&mut result);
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

/// Free `ns::fn` is often labeled Method (qualified_identifier). Demote to Function when
/// `parent_type` is missing, or when parent is known in-file as a namespace/Module only.
/// Keep Methods whose parent is a Class/Struct in-file **or** unknown (likely another TU).
fn demote_unparented_methods(result: &mut ParseResult) {
    use cortex_core::EntityKind;
    let type_names: std::collections::HashSet<String> = result
        .nodes
        .iter()
        .filter(|n| matches!(n.kind, EntityKind::Class | EntityKind::Struct))
        .map(|n| n.name.clone())
        .collect();
    let namespace_names: std::collections::HashSet<String> = result
        .nodes
        .iter()
        .filter(|n| n.kind == EntityKind::Module)
        .map(|n| n.name.clone())
        .collect();
    for n in &mut result.nodes {
        if n.kind != EntityKind::Method {
            continue;
        }
        let parent = n.properties.get("parent_type").cloned().unwrap_or_default();
        // Demote free functions (no parent) and free namespace functions (parent is Module only).
        // Never demote merely because parent Class lives in another TU / header.
        let should_demote = if parent.is_empty() {
            true
        } else if type_names.contains(&parent) {
            false
        } else {
            namespace_names.contains(&parent)
        };
        if !should_demote {
            continue;
        }
        if let (Some(path), Some(line)) = (n.path.clone(), n.line_number) {
            let new_id = format!("Function:{}:{}:{}", path, n.name, line);
            let old_id = n.id.clone();
            n.id = new_id.clone();
            n.kind = EntityKind::Function;
            n.properties.remove("parent_type");
            n.properties
                .insert("demoted_from_method".into(), "true".into());
            for e in &mut result.edges {
                if e.from == old_id {
                    e.from = new_id.clone();
                }
                if e.to == old_id {
                    e.to = new_id.clone();
                }
            }
        } else {
            n.kind = EntityKind::Function;
            n.properties.remove("parent_type");
        }
    }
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
            n.kind == EntityKind::Method
                && n.name == method_name
                && n.line_number == Some(method_line)
        }) {
            entity_id(&EntityKind::Method, path, &method_name, method_line)
        } else {
            entity_id(&EntityKind::Function, path, &method_name, method_line)
        };
        // Always stamp parent_type for cross-TU indexer MemberOf pass
        if let Some(node) = result.nodes.iter_mut().find(|n| n.id == from) {
            node.properties
                .insert("parent_type".into(), class_name.clone());
        }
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

    // Out-of-line methods with parent_type but no same-file class still get the property
    // (cross-TU MemberOf is completed in the indexer when the class is in another file).
    stamp_out_of_line_parent_types(source, path, tree, result);
}

const OUT_OF_LINE_PARENT_QUERY: &str = r#"
; Innermost scope before method name is parent type (Class::m / ns::Class::m / deeper / pointer)
(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      scope: (namespace_identifier) @class
      name: (identifier) @method)) @method_entity)

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @class
          name: (identifier) @method)))) @method_entity)

(function_definition
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        name: (qualified_identifier
          name: (qualified_identifier
            scope: (namespace_identifier) @class
            name: (identifier) @method))))) @method_entity)

(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(function_definition
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        name: (qualified_identifier
          scope: (namespace_identifier) @class
          name: (identifier) @method)))) @method_entity)

(function_definition
  declarator: (reference_declarator
    (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(declaration
  declarator: (function_declarator
    declarator: (qualified_identifier
      scope: (namespace_identifier) @class
      name: (identifier) @method)) @method_entity)

(declaration
  declarator: (function_declarator
    declarator: (qualified_identifier
      name: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(declaration
  declarator: (pointer_declarator
    declarator: (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)

(declaration
  declarator: (reference_declarator
    (function_declarator
      declarator: (qualified_identifier
        scope: (namespace_identifier) @class
        name: (identifier) @method))) @method_entity)
"#;

fn stamp_out_of_line_parent_types(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_cpp::LANGUAGE.into();
    static Q: OnceLock<Query> = OnceLock::new();
    let q = once_query(
        &Q,
        &lang,
        OUT_OF_LINE_PARENT_QUERY,
        "cpp out_of_line_parent",
    );
    let src = source.as_bytes();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(q, tree.root_node(), src);
    while let Some(m) = matches.next() {
        let mut class_name = None::<String>;
        let mut method_name = None::<String>;
        let mut method_line = None::<u32>;
        for cap in m.captures.iter() {
            let cap_name = &q.capture_names()[cap.index as usize];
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
        for kind in [EntityKind::Method, EntityKind::Function] {
            let id = entity_id(&kind, path, &method_name, method_line);
            if let Some(node) = result.nodes.iter_mut().find(|n| n.id == id) {
                node.properties
                    .insert("parent_type".into(), class_name.clone());
            }
        }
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
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Base" && n.kind == EntityKind::Class)
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "Derived" && n.kind == EntityKind::Class)
        );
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

    #[test]
    fn extracts_header_method_decl_and_out_of_line() {
        let source = r#"
            class Widget {
            public:
                void run();
                int value;
            };
            void Widget::run() {}
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("widget.cpp"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "run" && n.kind == EntityKind::Method),
            "header method decl and/or out-of-line should be Method"
        );
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf),
            "methods should MemberOf Widget"
        );
    }

    #[test]
    fn extracts_struct_inheritance() {
        let source = r#"
            struct Base {};
            struct Derived : Base {
                void go() {}
            };
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("struct_inh.cpp"), &tree);
        assert!(result.edges.iter().any(|e| e.kind == EdgeKind::Inherits));
    }

    #[test]
    fn extracts_macros_and_enum_variants() {
        let source = r#"
            #define FLAG 1
            enum class Mode { On, Off };
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("macro.hpp"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "FLAG" && n.kind == EntityKind::Macro)
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "On" && n.kind == EntityKind::EnumVariant)
                || result.nodes.iter().any(|n| n.name == "Mode"),
            "enum or variants should be present"
        );
    }

    #[test]
    fn namespace_free_function_not_method_when_no_class() {
        let source = r#"
            namespace util {
                int helper() { return 1; }
            }
            int util::helper() { return 2; }
        "#;
        // Out-of-line util::helper with no class named util should demote to Function
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("util.cpp"), &tree);
        let helpers: Vec<_> = result.nodes.iter().filter(|n| n.name == "helper").collect();
        assert!(!helpers.is_empty(), "helper should be extracted");
        // At least one should be Function (demoted free ns function)
        assert!(
            helpers.iter().any(|n| n.kind == EntityKind::Function),
            "namespace free function should be Function, got {:?}",
            helpers.iter().map(|n| &n.kind).collect::<Vec<_>>()
        );
    }

    #[test]
    fn class_method_keeps_method_kind() {
        let source = r#"
            class Widget {
            public:
                void run();
            };
            void Widget::run() {}
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("w.cpp"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "run" && n.kind == EntityKind::Method),
            "Widget::run must stay Method"
        );
    }

    #[test]
    fn nested_namespace_class_method_is_method_with_parent_type() {
        let source = r#"
            namespace outer {
              class Widget {
              public:
                void run();
              };
            }
            void outer::Widget::run() {}
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("nested.cpp"), &tree);
        let run = result
            .nodes
            .iter()
            .find(|n| n.name == "run" && n.kind == EntityKind::Method)
            .expect("outer::Widget::run should be Method");
        assert_eq!(
            run.properties.get("parent_type").map(String::as_str),
            Some("Widget"),
            "parent_type should be innermost class, got {:?}",
            run.properties.get("parent_type")
        );
    }

    #[test]
    fn deep_nested_namespace_class_method() {
        let source = r#"
            void a::b::Widget::go() {}
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("deep.cpp"), &tree);
        let go = result
            .nodes
            .iter()
            .find(|n| n.name == "go" && n.kind == EntityKind::Method)
            .expect("a::b::Widget::go should be Method (cross-TU class)");
        assert_eq!(
            go.properties.get("parent_type").map(String::as_str),
            Some("Widget")
        );
    }

    #[test]
    fn local_helper_type_does_not_demote_cross_tu_method() {
        // .cpp defines a local Helper struct AND out-of-line Widget::run from header.
        // Must not demote Widget::run just because Widget is not in this TU's type set.
        let source = r#"
            struct Helper { int x; };
            void Widget::run() {}
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("impl.cpp"), &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "run" && n.kind == EntityKind::Method),
            "Widget::run must stay Method despite local Helper type"
        );
        let run = result.nodes.iter().find(|n| n.name == "run").unwrap();
        assert_eq!(
            run.properties.get("parent_type").map(String::as_str),
            Some("Widget")
        );
    }

    #[test]
    fn in_class_pointer_and_ref_methods_are_methods() {
        let source = r#"
            class Widget {
            public:
                int* get();
                int& ref();
                int* make() { return nullptr; }
            };
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("ptr_methods.hpp"), &tree);
        for name in ["get", "ref", "make"] {
            let m = result
                .nodes
                .iter()
                .find(|n| n.name == name && n.kind == EntityKind::Method)
                .unwrap_or_else(|| panic!("{name} should be Method"));
            assert_eq!(
                m.properties.get("parent_type").map(String::as_str),
                Some("Widget"),
                "{name} parent_type"
            );
        }
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf),
            "MemberOf expected for in-class pointer methods"
        );
    }

    #[test]
    fn out_of_line_pointer_return_method_parent_type() {
        let source = r#"
            class Widget {
            public:
                int* make();
            };
            int* Widget::make() { return nullptr; }
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("widget_ptr.cpp"), &tree);
        let makes: Vec<_> = result
            .nodes
            .iter()
            .filter(|n| n.name == "make" && n.kind == EntityKind::Method)
            .collect();
        assert!(
            !makes.is_empty(),
            "Widget::make should be Method, got {:?}",
            result
                .nodes
                .iter()
                .filter(|n| n.name == "make")
                .map(|n| format!("{:?}", n.kind))
                .collect::<Vec<_>>()
        );
        assert!(
            makes
                .iter()
                .any(|n| n.properties.get("parent_type").map(String::as_str) == Some("Widget"))
        );
    }

    #[test]
    fn qualified_prototype_is_method_with_parent_type() {
        let source = r#"
            void Widget::run();
            int* Widget::make();
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("widget_fwd.hpp"), &tree);
        for name in ["run", "make"] {
            let m = result
                .nodes
                .iter()
                .find(|n| n.name == name && n.kind == EntityKind::Method)
                .unwrap_or_else(|| panic!("qualified prototype {name} should be Method"));
            assert_eq!(
                m.properties.get("parent_type").map(String::as_str),
                Some("Widget")
            );
        }
    }

    #[test]
    fn four_segment_out_of_line_parent_type() {
        let source = r#"
            void a::b::c::Widget::go() {}
        "#;
        let tree = parse_cpp(source);
        let result = extract(source, Path::new("deep4.cpp"), &tree);
        let go = result
            .nodes
            .iter()
            .find(|n| n.name == "go" && n.kind == EntityKind::Method)
            .expect("a::b::c::Widget::go should be Method");
        assert_eq!(
            go.properties.get("parent_type").map(String::as_str),
            Some("Widget")
        );
    }
}
