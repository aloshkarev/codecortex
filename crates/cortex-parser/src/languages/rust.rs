use super::common::{
    CallCaptures, DefCaptures, ImportCaptures, InheritCaptures, ParamCaptures, VariableCaptures,
    augment_placeholder_edges, dedup_method_over_function, entity_id, extract_all, file_id,
    push_unique_edge,
};
use super::query_cache::once_query;
use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, EdgeKind, EntityKind, Language};
use std::collections::{HashMap, HashSet};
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

; Trait method signatures (no body) and default implementations
(trait_item
  body: (declaration_list
    (function_signature_item
      name: (identifier) @name) @method_entity))

(trait_item
  body: (declaration_list
    (function_item
      name: (identifier) @name) @method_entity))

(struct_item
  name: (type_identifier) @name) @struct_entity

(enum_item
  name: (type_identifier) @name) @enum_entity

(trait_item
  name: (type_identifier) @name) @trait_entity

; Struct / tuple-struct named fields
(field_declaration
  name: (field_identifier) @name) @field_entity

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

; turbofish method: obj.method::<T>()
(call_expression
  function: (generic_function
    function: (field_expression
      field: (field_identifier) @call)))

(call_expression
  function: (field_expression
    field: (field_identifier) @call))

(macro_invocation
  macro: (identifier) @call)

; path macros: tracing::info!, crate::assert_ok!
(macro_invocation
  macro: (scoped_identifier
    name: (identifier) @call))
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

; use foo::bar::{a, b} — path alone (mod_resolve maps modules); leaves joined in augment
(use_declaration
  argument: (scoped_use_list
    path: (_) @module))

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

; use foo::*
(use_declaration
  argument: (use_wildcard
    (scoped_identifier) @module))

(use_declaration
  argument: (use_wildcard
    (identifier) @module))

; Fallback: whole use declaration text (last resort; may be noisy)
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

(impl_item
  trait: (type_identifier) @parent
  type: (scoped_type_identifier
    name: (type_identifier) @child))

(impl_item
  trait: (scoped_type_identifier
    name: (type_identifier) @parent)
  type: (scoped_type_identifier
    name: (type_identifier) @child))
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

(impl_item
  type: (generic_type
    type: (type_identifier) @parent)
  body: (declaration_list
    (function_item
      name: (identifier) @method) @method_entity))

; Multi-file crates: impl crate::widgets::Widget { … } — leaf type name as parent_type
(impl_item
  type: (scoped_type_identifier
    name: (type_identifier) @parent)
  body: (declaration_list
    (function_item
      name: (identifier) @method) @method_entity))

(impl_item
  type: (generic_type
    type: (scoped_type_identifier
      name: (type_identifier) @parent))
  body: (declaration_list
    (function_item
      name: (identifier) @method) @method_entity))

(trait_item
  name: (type_identifier) @parent
  body: (declaration_list
    (function_signature_item
      name: (identifier) @method) @method_entity))

(trait_item
  name: (type_identifier) @parent
  body: (declaration_list
    (function_item
      name: (identifier) @method) @method_entity))
"#;

const HAS_FIELD_QUERY: &str = r#"
(struct_item
  name: (type_identifier) @type
  body: (field_declaration_list
    (field_declaration
      name: (field_identifier) @field)))

(enum_variant
  name: (identifier) @type
  body: (field_declaration_list
    (field_declaration
      name: (field_identifier) @field)))
"#;

// Attributes are attached via walk_rust_function_attrs (more reliable than fragile queries).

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
        // Real modules only (mod foo) — bare impl Type is no longer a Module entity
        DefCaptures {
            entity: def_q
                .capture_index_for_name("mod_entity")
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

    augment_rust_import_paths(source, path, tree, &mut result);
    augment_navigation_edges(source, path, tree, &mut result);
    // parent_type now available — finish self.method() qualifiers
    stamp_self_call_qualifiers(&mut result);
    stamp_import_bound_calls(source, tree, &mut result);
    augment_rust_has_field(source, path, tree, &mut result);
    augment_rust_attributes(source, path, tree, &mut result);
    result
}

/// Local name → origin path from `use` (aliases included). Conflicting bindings are dropped.
struct UseBindings {
    names: HashMap<String, String>,
    globs: Vec<String>,
    conflicts: HashSet<String>,
}

fn join_use_prefix(prefix: &str, rest: &str) -> String {
    let rest = rest.trim().trim_start_matches("::");
    if prefix.is_empty() {
        rest.to_string()
    } else if rest.is_empty() {
        prefix.to_string()
    } else {
        format!("{prefix}::{rest}")
    }
}

fn bind_use_name(out: &mut UseBindings, local: &str, origin: String) {
    if local.is_empty() || local == "self" || local == "crate" || local == "super" {
        return;
    }
    if out.conflicts.contains(local) {
        return;
    }
    if let Some(existing) = out.names.get(local) {
        if existing != &origin {
            out.names.remove(local);
            out.conflicts.insert(local.to_string());
        }
        return;
    }
    out.names.insert(local.to_string(), origin);
}

fn collect_use_tree(node: tree_sitter::Node<'_>, src: &[u8], prefix: &str, out: &mut UseBindings) {
    match node.kind() {
        "identifier" | "scoped_identifier" | "crate" | "self" | "super" => {
            let path = join_use_prefix(prefix, super::common::node_text(node, src).trim());
            if let Some(leaf) = path.rsplit("::").next().map(str::to_string) {
                bind_use_name(out, &leaf, path);
            }
        }
        "use_as_clause" => {
            let path_node = node.child_by_field_name("path");
            let alias_node = node.child_by_field_name("alias");
            let origin = path_node
                .map(|n| join_use_prefix(prefix, super::common::node_text(n, src).trim()))
                .filter(|s| !s.is_empty());
            let alias = alias_node
                .map(|n| super::common::node_text(n, src).trim().to_string())
                .filter(|s| !s.is_empty());
            if let (Some(origin), Some(alias)) = (origin, alias) {
                bind_use_name(out, &alias, origin);
            } else {
                let mut named = Vec::new();
                let mut walk = node.walk();
                for child in node.named_children(&mut walk) {
                    named.push(child);
                }
                if named.len() >= 2 {
                    let origin =
                        join_use_prefix(prefix, super::common::node_text(named[0], src).trim());
                    let alias = super::common::node_text(named[named.len() - 1], src)
                        .trim()
                        .to_string();
                    bind_use_name(out, &alias, origin);
                }
            }
        }
        "use_list" => {
            let mut walk = node.walk();
            for child in node.named_children(&mut walk) {
                collect_use_tree(child, src, prefix, out);
            }
        }
        "scoped_use_list" => {
            let path = node
                .child_by_field_name("path")
                .map(|n| super::common::node_text(n, src).trim().to_string())
                .unwrap_or_default();
            let next = join_use_prefix(prefix, &path);
            if let Some(list) = node.child_by_field_name("list") {
                collect_use_tree(list, src, &next, out);
            } else {
                let mut walk = node.walk();
                for child in node.named_children(&mut walk) {
                    if child.kind() == "use_list" {
                        collect_use_tree(child, src, &next, out);
                    }
                }
            }
        }
        "use_wildcard" => {
            let text = super::common::node_text(node, src).trim();
            let origin = text.trim_end_matches('*').trim_end_matches(':').trim();
            let path = join_use_prefix(prefix, origin);
            if !path.is_empty() {
                out.globs.push(path);
            }
        }
        _ => {
            let mut walk = node.walk();
            for child in node.named_children(&mut walk) {
                collect_use_tree(child, src, prefix, out);
            }
        }
    }
}

fn collect_rust_use_bindings(source: &str, tree: &tree_sitter::Tree) -> UseBindings {
    let src = source.as_bytes();
    let mut out = UseBindings {
        names: HashMap::new(),
        globs: Vec::new(),
        conflicts: HashSet::new(),
    };
    fn visit(node: tree_sitter::Node<'_>, src: &[u8], out: &mut UseBindings) {
        if node.kind() == "use_declaration" {
            if let Some(arg) = node.child_by_field_name("argument") {
                collect_use_tree(arg, src, "", out);
            } else {
                let mut walk = node.walk();
                for child in node.named_children(&mut walk) {
                    if child.kind() != "visibility_modifier" {
                        collect_use_tree(child, src, "", out);
                    }
                }
            }
            return;
        }
        let mut walk = node.walk();
        for child in node.named_children(&mut walk) {
            visit(child, src, out);
        }
    }
    visit(tree.root_node(), src, &mut out);
    out
}

/// Stamp `callee_import` on free-function CALLS bound by a `use` in this file.
fn stamp_import_bound_calls(source: &str, tree: &tree_sitter::Tree, result: &mut ParseResult) {
    let bindings = collect_rust_use_bindings(source, tree);
    let unique_glob = if bindings.globs.len() == 1 {
        Some(format!("{}::*", bindings.globs[0]))
    } else {
        None
    };
    for edge in &mut result.edges {
        if edge.kind != EdgeKind::Calls {
            continue;
        }
        if edge.properties.get("callee_kind").map(String::as_str) != Some("free") {
            continue;
        }
        if edge.properties.contains_key("callee_qualifier") {
            continue;
        }
        let Some(name) = edge.properties.get("callee_name").cloned() else {
            continue;
        };
        if let Some(origin) = bindings.names.get(&name) {
            edge.properties
                .insert("callee_import".into(), origin.clone());
        } else if let Some(glob) = unique_glob.as_ref() {
            edge.properties.insert("callee_import".into(), glob.clone());
        }
    }
}

/// After MemberOf stamps `parent_type`, set `callee_qualifier` on `self.method()` CALLS.
fn stamp_self_call_qualifiers(result: &mut ParseResult) {
    let parent_of: std::collections::HashMap<String, String> = result
        .nodes
        .iter()
        .filter_map(|n| {
            n.properties
                .get("parent_type")
                .map(|p| (n.id.clone(), p.clone()))
        })
        .collect();
    for edge in &mut result.edges {
        if edge.kind != EdgeKind::Calls {
            continue;
        }
        if edge.properties.get("receiver_self").map(String::as_str) != Some("true") {
            continue;
        }
        if edge.properties.contains_key("callee_qualifier") {
            continue;
        }
        if let Some(pt) = parent_of.get(&edge.from) {
            edge.properties
                .insert("callee_qualifier".into(), pt.clone());
            edge.properties
                .insert("callee_kind".into(), "qualified".into());
        }
    }
}

/// Rebuild `crate::path::{Leaf}` imports as full paths for multi-file mod_resolve.
fn augment_rust_import_paths(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
    let qstr = r#"
(use_declaration
  argument: (scoped_use_list
    path: (_) @prefix
    list: (use_list
      (identifier) @leaf)))

(use_declaration
  argument: (scoped_use_list
    path: (_) @prefix
    list: (use_list
      (scoped_identifier) @leaf)))
"#;
    let Ok(q) = Query::new(&lang, qstr) else {
        return;
    };
    let src = source.as_bytes();
    let fid = file_id(path);
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&q, tree.root_node(), src);
    let mut extra: Vec<(String, u32)> = Vec::new();
    while let Some(m) = matches.next() {
        let mut prefix = None::<String>;
        let mut leaf = None::<String>;
        let mut line = 1u32;
        for cap in m.captures.iter() {
            let name = q.capture_names()[cap.index as usize];
            let text = super::common::node_text(cap.node, src).trim().to_string();
            if name == "prefix" {
                prefix = Some(text);
            } else if name == "leaf" {
                leaf = Some(text);
                line = cap.node.start_position().row as u32 + 1;
            }
        }
        let (Some(prefix), Some(leaf)) = (prefix, leaf) else {
            continue;
        };
        // leaf may be nested scoped — take full text; join
        let full = if leaf.starts_with(&format!("{prefix}::")) {
            leaf
        } else {
            format!("{prefix}::{leaf}")
        };
        if !result.imports.iter().any(|i| i == &full) {
            result.imports.push(full.clone());
        }
        extra.push((full, line));
    }
    for (full, line) in extra {
        let to = format!("module:{full}");
        if result
            .edges
            .iter()
            .any(|e| e.kind == EdgeKind::Imports && e.to == to)
        {
            continue;
        }
        result.edges.push(CodeEdge {
            from: fid.clone(),
            to,
            kind: EdgeKind::Imports,
            properties: HashMap::from([
                ("module".into(), full),
                ("line_number".into(), line.to_string()),
            ]),
        });
    }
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
    let module_path = {
        let mut s = path.to_string_lossy().replace('\\', "/");
        if let Some(stripped) = s.strip_suffix(".rs") {
            s = stripped.to_string();
        }
        if s.ends_with("/mod") {
            s.truncate(s.len() - 4);
        }
        s.trim_matches('/').replace('/', "::")
    };

    // MEMBER_OF edges from impl/trait methods to parent type; parent-aware QN.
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
            let from = entity_id(&EntityKind::Method, path, &method_name, method_line);
            // Always stamp parent_type (type may live in another file — indexer MemberOf).
            if let Some(node) = result.nodes.iter_mut().find(|n| n.id == from) {
                let qn = if module_path.is_empty() {
                    format!("{parent_name}::{method_name}")
                } else {
                    format!("{module_path}::{parent_name}::{method_name}")
                };
                node.properties.insert("qualified_name".into(), qn);
                node.properties
                    .insert("parent_type".into(), parent_name.clone());
            }
            // Same-file MemberOf only when the type node is present in this TU.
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

fn augment_rust_has_field(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
    static Q: OnceLock<Query> = OnceLock::new();
    let q = once_query(&Q, &lang, HAS_FIELD_QUERY, "rust has_field");
    let src = source.as_bytes();
    let root = tree.root_node();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(q, root, src);
    while let Some(m) = matches.next() {
        let mut type_name = None::<String>;
        let mut field_name = None::<String>;
        let mut field_line = None::<u32>;
        for cap in m.captures.iter() {
            let cap_name = &q.capture_names()[cap.index as usize];
            if *cap_name == "type" {
                type_name = Some(super::common::node_text(cap.node, src).trim().to_string());
            } else if *cap_name == "field" {
                field_name = Some(super::common::node_text(cap.node, src).trim().to_string());
                field_line = Some(cap.node.start_position().row as u32 + 1);
            }
        }
        let (Some(type_name), Some(field_name), Some(field_line)) =
            (type_name, field_name, field_line)
        else {
            continue;
        };
        let Some(parent_id) = result
            .nodes
            .iter()
            .find(|n| {
                matches!(
                    n.kind,
                    EntityKind::Struct
                        | EntityKind::Enum
                        | EntityKind::EnumVariant
                        | EntityKind::Class
                ) && n.name == type_name
            })
            .map(|n| n.id.clone())
        else {
            continue;
        };
        let field_id = entity_id(&EntityKind::Field, path, &field_name, field_line);
        // Ensure Field node exists (DEF query usually already created it)
        if !result.nodes.iter().any(|n| n.id == field_id) {
            result.nodes.push(cortex_core::CodeNode {
                id: field_id.clone(),
                kind: EntityKind::Field,
                name: field_name,
                path: Some(path.display().to_string()),
                line_number: Some(field_line),
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            });
        }
        push_unique_edge(
            &mut result.edges,
            CodeEdge {
                from: parent_id,
                to: field_id,
                kind: EdgeKind::HasField,
                properties: HashMap::new(),
            },
        );
    }
}

fn augment_rust_attributes(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    walk_rust_function_attrs(source, path, tree, result);
}

fn parse_attr_item_text(text: &str) -> Vec<String> {
    let mut attrs = Vec::new();
    let t = text.trim();
    let inner = t
        .strip_prefix("#[")
        .or_else(|| t.strip_prefix("#!["))
        .unwrap_or(t)
        .trim_end_matches(']')
        .trim();
    // Path before arguments: test, tokio::test, cfg(test)
    let path_part = inner.split(['(', '=', ' ']).next().unwrap_or(inner).trim();
    if !path_part.is_empty() {
        attrs.push(path_part.to_string());
        if let Some(leaf) = path_part.rsplit("::").next()
            && leaf != path_part
        {
            attrs.push(leaf.to_string());
        }
    }
    attrs
}

fn apply_attrs_to_fn(
    path: &Path,
    name: &str,
    line: u32,
    attrs: &[String],
    result: &mut ParseResult,
) {
    if attrs.is_empty() {
        return;
    }
    let joined = attrs.join(",");
    // Exact test attrs only (avoid bare cfg(test) alone marking non-tests)
    let is_test = attrs.iter().any(|a| {
        a == "test"
            || a.ends_with("::test")
            || a == "tokio::test"
            || a == "async_std::test"
            || a == "rstest"
            || a.ends_with("::rstest")
            || a == "test_case"
            || a.starts_with("test_case")
            || a.ends_with("::test_case")
            || (a.starts_with("cfg_attr") && a.contains("test"))
    });
    for kind in [EntityKind::Function, EntityKind::Method] {
        let id = entity_id(&kind, path, name, line);
        if let Some(n) = result.nodes.iter_mut().find(|n| n.id == id) {
            n.properties.insert("annotations".into(), joined.clone());
            if is_test {
                n.properties.insert("is_test".into(), "true".into());
            }
        }
    }
}

fn walk_rust_function_attrs(
    source: &str,
    path: &Path,
    tree: &tree_sitter::Tree,
    result: &mut ParseResult,
) {
    let src = source.as_bytes();
    // In tree-sitter-rust, attribute_item is often a *sibling* of function_item
    // (or method) under declaration_list / source_file, not a child of the fn.
    let mut stack = vec![tree.root_node()];
    while let Some(parent) = stack.pop() {
        let mut pending_attrs: Vec<String> = Vec::new();
        let mut cursor = parent.walk();
        // Include unnamed children so we don't drop structure; we only care about named kinds
        let children: Vec<_> = parent.children(&mut cursor).collect();
        for child in children {
            match child.kind() {
                "attribute_item" | "inner_attribute_item" => {
                    let text = super::common::node_text(child, src);
                    pending_attrs.extend(parse_attr_item_text(text));
                }
                "function_item" | "function_signature_item" => {
                    // Also attrs nested as children of the function (some grammar versions)
                    let mut nested = pending_attrs.clone();
                    let mut fc = child.walk();
                    for sub in child.children(&mut fc) {
                        if sub.kind() == "attribute_item" {
                            nested.extend(parse_attr_item_text(super::common::node_text(sub, src)));
                        }
                    }
                    let name = child
                        .child_by_field_name("name")
                        .map(|n| super::common::node_text(n, src).trim().to_string());
                    if let Some(name) = name {
                        let line = child.start_position().row as u32 + 1;
                        apply_attrs_to_fn(path, &name, line, &nested, result);
                    }
                    pending_attrs.clear();
                    if child.is_named() {
                        stack.push(child);
                    }
                }
                other
                    if other.ends_with("_item")
                        || other == "declaration_list"
                        || other == "source_file"
                        || other == "impl_item"
                        || other == "trait_item"
                        || other == "mod_item" =>
                {
                    // Attributes apply only to the immediately following item
                    if other != "attribute_item" {
                        pending_attrs.clear();
                    }
                    if child.is_named() {
                        stack.push(child);
                    }
                }
                _ => {
                    // Non-item nodes clear pending attrs (e.g. comments might not)
                    if child.is_named() && !matches!(child.kind(), "line_comment" | "block_comment")
                    {
                        pending_attrs.clear();
                        stack.push(child);
                    }
                }
            }
        }
    }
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

        // Bare impl Type must NOT create a Module entity (re-index note for old graphs)
        assert!(
            !result
                .nodes
                .iter()
                .any(|n| n.name == "Point" && n.kind == EntityKind::Module),
            "impl blocks must not be Module entities"
        );
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "new" && n.kind == EntityKind::Method)
        );
        assert!(
            result
                .edges
                .iter()
                .any(|e| matches!(e.kind, EdgeKind::MemberOf))
        );
    }

    #[test]
    fn test_parse_struct_fields_has_field() {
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
                .any(|n| n.name == "x" && n.kind == EntityKind::Field)
        );
        assert!(
            result
                .edges
                .iter()
                .any(|e| matches!(e.kind, EdgeKind::HasField)),
            "struct fields need HasField edges"
        );
    }

    #[test]
    fn test_parse_trait_methods_member_of() {
        let source = r#"
            trait Drawable {
                fn draw(&self);
                fn label(&self) -> &'static str { "d" }
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("drawable.rs");
        let result = extract(source, path, &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "draw" && n.kind == EntityKind::Method),
            "trait method signatures should be Method nodes"
        );
        assert!(
            result.edges.iter().any(|e| {
                matches!(e.kind, EdgeKind::MemberOf)
                    && result.nodes.iter().any(|n| {
                        n.id == e.to && n.name == "Drawable" && n.kind == EntityKind::Trait
                    })
            }),
            "trait methods should MemberOf trait"
        );
    }

    #[test]
    fn test_parse_test_attribute() {
        let source = r#"
            #[test]
            fn it_works() {
                assert_eq!(2 + 2, 4);
            }
        "#;
        let tree = parse_rust(source);
        let path = Path::new("lib.rs");
        let result = extract(source, path, &tree);
        let f = result
            .nodes
            .iter()
            .find(|n| n.name == "it_works")
            .expect("test fn");
        assert_eq!(
            f.properties.get("is_test").map(String::as_str),
            Some("true"),
            "#[test] should set is_test; annotations={:?}",
            f.properties.get("annotations")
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
        assert!(
            !var.id.starts_with("var:"),
            "legacy lowercase var: prefix is forbidden"
        );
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

    #[test]
    fn impl_methods_stamp_parent_type_without_local_struct() {
        // Struct defined elsewhere; impl-only file should still set parent_type for MemberOf.
        let source = r#"
            impl Widget {
                pub fn run(&self) {}
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("widget_impl.rs"), &tree);
        let run = result
            .nodes
            .iter()
            .find(|n| n.name == "run" && n.kind == EntityKind::Method)
            .expect("impl method");
        assert_eq!(
            run.properties.get("parent_type").map(String::as_str),
            Some("Widget")
        );
    }

    #[test]
    fn scoped_impl_stamps_parent_type_leaf() {
        let source = r#"
            impl crate::widgets::Widget {
                pub fn run(&self) {}
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("widgets/impls.rs"), &tree);
        let run = result
            .nodes
            .iter()
            .find(|n| n.name == "run" && n.kind == EntityKind::Method)
            .expect("scoped impl method");
        assert_eq!(
            run.properties.get("parent_type").map(String::as_str),
            Some("Widget"),
            "leaf type name expected for cross-file MemberOf, got {:?}",
            run.properties.get("parent_type")
        );
    }

    #[test]
    fn scoped_impl_memberof_when_struct_in_file() {
        let source = r#"
            pub struct Widget;
            impl crate::file::Widget {
                pub fn x(&self) {}
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("file.rs"), &tree);
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::MemberOf),
            "same-file Struct Widget should get MemberOf from scoped impl"
        );
    }

    #[test]
    fn ufcs_and_self_calls_set_callee_qualifier() {
        let source = r#"
            struct Widget;
            impl Widget {
                fn run(&self) {
                    self.helper();
                }
                fn helper(&self) {}
            }
            fn free() {
                Widget::run(&Widget);
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("w.rs"), &tree);
        let ufcs = result.edges.iter().find(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("run")
                && e.from.contains("free")
        });
        assert!(
            ufcs.and_then(|e| e.properties.get("callee_qualifier").map(String::as_str))
                == Some("Widget"),
            "UFCS Widget::run should set callee_qualifier=Widget, got {:?}",
            result
                .edges
                .iter()
                .filter(|e| e.kind == EdgeKind::Calls)
                .map(|e| (&e.properties, &e.from))
                .collect::<Vec<_>>()
        );
        let self_call = result.edges.iter().find(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str) == Some("helper")
        });
        assert!(
            self_call
                .and_then(|e| e.properties.get("callee_qualifier"))
                .map(String::as_str)
                == Some("Widget"),
            "self.helper() inside impl Widget should qualify Widget"
        );
    }

    #[test]
    fn remote_trait_impl_emits_implements_with_props() {
        // Type and trait not defined in this TU — still emit Implements for index resolve.
        let source = r#"
            impl crate::draw::Drawable for crate::geom::Point {
                fn draw(&self) {}
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("impls.rs"), &tree);
        assert!(
            result.edges.iter().any(|e| e.kind == EdgeKind::Implements),
            "remote impl should still emit Implements, edges={:?}",
            result
                .edges
                .iter()
                .map(|e| format!("{:?}", e.kind))
                .collect::<Vec<_>>()
        );
        let imp = result
            .edges
            .iter()
            .find(|e| e.kind == EdgeKind::Implements)
            .unwrap();
        assert_eq!(
            imp.properties.get("implemented_type").map(String::as_str),
            Some("Point")
        );
        assert_eq!(
            imp.properties.get("implements_trait").map(String::as_str),
            Some("Drawable")
        );
        let draw = result
            .nodes
            .iter()
            .find(|n| n.name == "draw" && n.kind == EntityKind::Method)
            .expect("draw method");
        assert_eq!(
            draw.properties.get("parent_type").map(String::as_str),
            Some("Point")
        );
    }

    #[test]
    fn grouped_use_reconstructs_full_paths() {
        let source = r#"
            use crate::widgets::{Button, Label};
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("imports.rs"), &tree);
        assert!(
            result
                .imports
                .iter()
                .any(|m| m == "crate::widgets::Button" || m.contains("crate::widgets")),
            "expected reconstructed crate::widgets paths, got {:?}",
            result.imports
        );
        assert!(
            result.edges.iter().any(|e| {
                e.kind == EdgeKind::Imports
                    && (e.to.contains("crate::widgets::Button")
                        || e.properties
                            .get("module")
                            .map(|m| m.contains("crate::widgets"))
                            .unwrap_or(false))
            }),
            "IMPORTS edges should carry full paths"
        );
    }

    #[test]
    fn same_file_macro_call_resolves_to_macro_node() {
        let source = r#"
            macro_rules! my_macro {
                () => {};
            }
            fn use_it() {
                my_macro!();
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("m.rs"), &tree);
        let macro_node = result
            .nodes
            .iter()
            .find(|n| n.name == "my_macro" && n.kind == EntityKind::Macro)
            .expect("macro");
        assert!(
            result
                .edges
                .iter()
                .any(|e| e.kind == EdgeKind::Calls && e.to == macro_node.id),
            "same-file unique macro call should CALL the Macro node, got {:?}",
            result
                .edges
                .iter()
                .filter(|e| e.kind == EdgeKind::Calls)
                .map(|e| &e.to)
                .collect::<Vec<_>>()
        );
    }

    fn call_prop<'a>(
        result: &'a ParseResult,
        caller: &str,
        callee: &str,
        key: &str,
    ) -> Option<&'a str> {
        result.edges.iter().find_map(|e| {
            if e.kind != EdgeKind::Calls {
                return None;
            }
            if !e.from.contains(caller) {
                return None;
            }
            if e.properties.get("callee_name").map(String::as_str) != Some(callee) {
                return None;
            }
            e.properties.get(key).map(String::as_str)
        })
    }

    #[test]
    fn grouped_use_stamps_callee_import_on_free_call() {
        let source = r#"
            use rgtpv2c_session::{prepare_create_session, prepare_modify_bearer};
            fn begin_create_session() {
                prepare_create_session();
                prepare_modify_bearer();
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("gtp_session.rs"), &tree);
        assert_eq!(
            call_prop(
                &result,
                "begin_create_session",
                "prepare_create_session",
                "callee_import"
            ),
            Some("rgtpv2c_session::prepare_create_session"),
            "grouped use must bind the free-call name to its crate path"
        );
        assert_eq!(
            call_prop(
                &result,
                "begin_create_session",
                "prepare_modify_bearer",
                "callee_import"
            ),
            Some("rgtpv2c_session::prepare_modify_bearer"),
        );
    }

    #[test]
    fn use_as_stamps_callee_import_with_original_path() {
        let source = r#"
            use other_crate::real_name as local_name;
            fn caller() {
                local_name();
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("alias.rs"), &tree);
        assert_eq!(
            call_prop(&result, "caller", "local_name", "callee_import"),
            Some("other_crate::real_name"),
            "use as must bind the local alias, not the original leaf, to the origin path"
        );
    }

    #[test]
    fn method_call_does_not_inherit_use_binding() {
        let source = r#"
            use libcrate::prepare_create_session;
            fn caller(obj: T) {
                prepare_create_session();
                obj.prepare_create_session();
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("mixed.rs"), &tree);
        assert_eq!(
            call_prop(&result, "caller", "prepare_create_session", "callee_import"),
            Some("libcrate::prepare_create_session"),
        );
        let method = result.edges.iter().find(|e| {
            e.kind == EdgeKind::Calls
                && e.properties.get("callee_name").map(String::as_str)
                    == Some("prepare_create_session")
                && e.properties.get("callee_kind").map(String::as_str) == Some("method")
        });
        assert!(method.is_some(), "field call must be callee_kind=method");
        assert!(
            !method.unwrap().properties.contains_key("callee_import"),
            "method calls must not inherit the free-function use binding"
        );
    }

    #[test]
    fn glob_use_stamps_crate_glob_origin() {
        let source = r#"
            use helper_crate::*;
            fn caller() {
                remote_helper();
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("glob.rs"), &tree);
        assert_eq!(
            call_prop(&result, "caller", "remote_helper", "callee_import"),
            Some("helper_crate::*"),
        );
    }

    #[test]
    fn crate_path_use_stamps_callee_import() {
        let source = r#"
            use crate::util::helper;
            fn run() {
                helper();
            }
        "#;
        let tree = parse_rust(source);
        let result = extract(source, Path::new("app.rs"), &tree);
        assert_eq!(
            call_prop(&result, "run", "helper", "callee_import"),
            Some("crate::util::helper"),
        );
    }
}
