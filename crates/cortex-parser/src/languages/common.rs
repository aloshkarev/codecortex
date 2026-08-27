/// Shared extraction driver used by all language modules.
///
/// tree-sitter 0.25 `QueryMatches` does not implement `Iterator`, so we use
/// `while let Some(m) = matches.next()` throughout. Function node ranges
/// are stored as `tree_sitter::Range` (Copy) to avoid `Node<'_>` lifetime
/// issues across call-site boundaries.
use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind, Language};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator, Tree};

// ── id / text helpers ─────────────────────────────────────────────────────────

pub fn file_id(path: &Path) -> String {
    format!("file:{}", path.display())
}

pub fn entity_id(kind: &EntityKind, path: &Path, name: &str, line: u32) -> String {
    format!(
        "{}:{}:{}:{}",
        kind.cypher_label(),
        path.display(),
        name,
        line
    )
}

pub fn node_text<'a>(node: Node<'_>, source: &'a [u8]) -> &'a str {
    std::str::from_utf8(&source[node.byte_range()]).unwrap_or_default()
}

/// Best-effort call qualifier (`Class` in `Class::method`, `mod` in `mod::fn`).
/// Also returns `"self"` for `self.method()` so the call pass can map to `parent_type`.
fn call_qualifier(call_node: Node<'_>, src: &[u8]) -> Option<String> {
    let mut cur = call_node;
    // Walk up a few levels looking for scoped/qualified identifier or field receiver
    for _ in 0..5 {
        let Some(parent) = cur.parent() else {
            break;
        };
        let pk = parent.kind();
        // self.foo / receiver.foo — only treat `self` as a special qualifier marker
        if pk == "field_expression"
            && let Some(value) = parent.child_by_field_name("value")
        {
            let t = node_text(value, src).trim();
            if t == "self" || t == "Self" {
                return Some("self".to_string());
            }
        }
        // generic_function wrapping scoped_identifier: Type::method::<T>
        if pk == "generic_function"
            && let Some(func) = parent.child_by_field_name("function")
            && (func.kind() == "scoped_identifier" || func.kind() == "qualified_identifier")
            && let Some(scope) = func.child_by_field_name("scope")
        {
            let t = node_text(scope, src).trim();
            let leaf = t.rsplit("::").next().unwrap_or(t).trim();
            if !leaf.is_empty() {
                return Some(leaf.to_string());
            }
        }
        if pk == "scoped_identifier"
            || pk == "qualified_identifier"
            || pk == "scoped_type_identifier"
        {
            // Prefer named scope field, else first named child that is not the call leaf
            if let Some(scope) = parent.child_by_field_name("scope") {
                let t = node_text(scope, src).trim();
                if !t.is_empty() {
                    // Take last segment of nested scope (crate::widgets::Widget → Widget)
                    let leaf = t.rsplit("::").next().unwrap_or(t).trim();
                    if !leaf.is_empty() {
                        return Some(leaf.to_string());
                    }
                }
            }
            let mut walk = parent.walk();
            for child in parent.named_children(&mut walk) {
                if child.id() == call_node.id() {
                    continue;
                }
                let ck = child.kind();
                if ck == "identifier"
                    || ck == "type_identifier"
                    || ck == "namespace_identifier"
                    || ck == "scoped_identifier"
                {
                    let t = node_text(child, src).trim();
                    let leaf = t.rsplit("::").next().unwrap_or(t).trim();
                    if !leaf.is_empty() && leaf != node_text(call_node, src).trim() {
                        return Some(leaf.to_string());
                    }
                }
            }
        }
        cur = parent;
    }
    None
}

// ── node / edge constructors ──────────────────────────────────────────────────

pub fn make_file_node(source: &str, path: &Path, lang: Language) -> CodeNode {
    let line_count = source.lines().count() as u32;
    CodeNode {
        id: file_id(path),
        kind: EntityKind::File,
        name: path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string(),
        path: Some(path.display().to_string()),
        line_number: Some(1),
        lang: Some(lang),
        source: None,
        docstring: None,
        properties: [("line_count".into(), line_count.to_string())]
            .into_iter()
            .collect(),
    }
}

fn truncate_source_snippet(source: &str, max_bytes: usize) -> String {
    if source.len() <= max_bytes {
        return source.to_string();
    }

    let cutoff = source
        .char_indices()
        .map(|(index, _)| index)
        .take_while(|&index| index <= max_bytes)
        .last()
        .unwrap_or(0);
    source[..cutoff].to_string()
}

fn make_entity_node(
    kind: EntityKind,
    name: &str,
    path: &Path,
    line: u32,
    lang: Language,
    source_snippet: Option<&str>,
    cyclomatic: Option<u32>,
) -> CodeNode {
    let mut props: HashMap<String, String> = HashMap::new();
    if let Some(cc) = cyclomatic {
        props.insert("cyclomatic_complexity".into(), cc.to_string());
    }
    let module_path = file_path_to_module_path(path);
    let qualified_name = if module_path.is_empty() {
        name.to_string()
    } else {
        format!("{module_path}::{name}")
    };
    props.insert("qualified_name".into(), qualified_name);
    CodeNode {
        id: entity_id(&kind, path, name, line),
        kind,
        name: name.to_string(),
        path: Some(path.display().to_string()),
        line_number: Some(line),
        lang: Some(lang),
        source: source_snippet.map(|s| truncate_source_snippet(s, 4096)),
        docstring: None,
        properties: props,
    }
}

fn file_path_to_module_path(path: &Path) -> String {
    let mut s = path.to_string_lossy().replace('\\', "/");
    const SUFFIXES: &[&str] = &[
        ".rs", ".py", ".ts", ".tsx", ".js", ".jsx", ".mjs", ".cjs", ".go", ".java", ".kt", ".kts",
        ".php", ".rb", ".swift", ".json", ".sh", ".bash", ".c", ".h", ".cpp", ".hpp", ".cc",
        ".cxx",
    ];
    for suffix in SUFFIXES {
        if let Some(stripped) = s.strip_suffix(suffix) {
            s = stripped.to_string();
            break;
        }
    }
    if s.ends_with("/mod") {
        s.truncate(s.len() - 4);
    } else if s.ends_with("/__init__") {
        s.truncate(s.len() - 9);
    } else if s.ends_with("/index") {
        s.truncate(s.len() - 6);
    }
    s.trim_matches('/').replace('/', "::")
}

fn contains_edge(from: &str, to: &str) -> CodeEdge {
    CodeEdge {
        from: from.to_string(),
        to: to.to_string(),
        kind: EdgeKind::Contains,
        properties: HashMap::new(),
    }
}

/// Strip language-specific import keywords and delimiters so that Java's
/// `import java.util.List;`, PHP's `use App\Models\User;`, etc. are
/// normalized to just the module path.
fn normalize_import_text(raw: &str) -> String {
    let s = raw
        .trim_matches('"')
        .trim_matches('\'')
        .trim_matches('<')
        .trim_matches('>');
    // Strip leading keywords and trailing semicolons that leak through
    // when the tree-sitter query captures the whole declaration node.
    let s = s
        .trim_start_matches("import ")
        .trim_start_matches("package ")
        .trim_start_matches("use ")
        .trim_end_matches(';')
        .trim();
    // Java static imports: "static java.util.Collections.sort"
    let s = s.trim_start_matches("static ").trim();
    s.to_string()
}

fn imports_edge(from: &str, module: &str, line: u32) -> CodeEdge {
    CodeEdge {
        from: from.to_string(),
        to: format!("module:{}", module),
        kind: EdgeKind::Imports,
        properties: [
            ("module".into(), module.to_string()),
            ("line_number".into(), line.to_string()),
        ]
        .into_iter()
        .collect(),
    }
}

// ── capture-descriptor types ──────────────────────────────────────────────────

/// Maps capture indices produced by a *definition* query pattern.
pub struct DefCaptures {
    /// Capture index of the whole entity node (`@entity / @struct_entity / …`)
    pub entity: u32,
    /// Capture index of the name identifier (`@name`)
    pub name: u32,
    /// Entity kind this pattern represents
    pub kind: EntityKind,
}

pub struct CallCaptures {
    pub call: u32,
}

pub struct ImportCaptures {
    pub module: u32,
    /// Optional (capture_index, allowed_names) pair.
    /// When set, only matches whose captured text is in the allow-list are emitted.
    /// Used by Ruby to restrict imports to `require`/`require_relative`/`load`.
    pub method_filter: Option<(u32, &'static [&'static str])>,
}

pub struct InheritCaptures {
    pub child: u32,
    pub parent: u32,
    pub edge_kind: EdgeKind,
}

pub struct ParamCaptures {
    pub param: u32,
}

pub struct VariableCaptures {
    pub var: u32,
}

// ── unified extraction driver ─────────────────────────────────────────────────

/// Run definition, call, and import extraction in three passes and return
/// a fully-populated `ParseResult`.
///
/// Pass 1 — definitions: emits entity `CodeNode`s and `Contains` edges.
/// Pass 2 — calls: for each function range, restricts the call query to that
///           range with `QueryCursor::set_byte_range` (avoids `Node<'_>`
///           lifetime hazards).
/// Pass 3 — imports: emits `Imports` edges.
#[allow(clippy::too_many_arguments)]
pub fn extract_all(
    source: &str,
    path: &Path,
    lang: Language,
    tree: &Tree,
    def_query: &Query,
    def_capture_sets: &[DefCaptures],
    call_query: &Query,
    call_capture: &CallCaptures,
    import_query: &Query,
    import_capture: &ImportCaptures,
    inherit_query: Option<&Query>,
    inherit_capture: Option<&InheritCaptures>,
    param_query: Option<&Query>,
    param_capture: Option<&ParamCaptures>,
    variable_query: Option<&Query>,
    variable_capture: Option<&VariableCaptures>,
) -> ParseResult {
    let src = source.as_bytes();
    let root = tree.root_node();
    let fid = file_id(path);

    let mut nodes: Vec<CodeNode> = Vec::new();
    let mut edges: Vec<CodeEdge> = Vec::new();
    let mut seen_node_ids = HashSet::<String>::new();
    let mut seen_edge_ids = HashSet::<String>::new();
    let mut named_entities = HashMap::<String, String>::new();
    let mut imports = Vec::<String>::new();
    let mut calls = Vec::<String>::new();

    // ── pass 1: definitions ───────────────────────────────────────────────────
    // Collect (node_id, byte_range) for function nodes so we can scope call
    // queries in pass 2 without holding `Node<'_>` across the loop.
    let mut fn_ranges: Vec<(String, std::ops::Range<usize>)> = Vec::new();

    {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(def_query, root, src);
        while let Some(match_) = matches.next() {
            let caps: HashMap<u32, Node<'_>> =
                match_.captures.iter().map(|c| (c.index, c.node)).collect();

            for dc in def_capture_sets {
                let Some(entity_node) = caps.get(&dc.entity).copied() else {
                    continue;
                };
                let Some(name_node) = caps.get(&dc.name).copied() else {
                    continue;
                };

                let name = node_text(name_node, src).trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let line = entity_node.start_position().row as u32 + 1;
                let snippet = node_text(entity_node, src);
                let cc = matches!(dc.kind, EntityKind::Function | EntityKind::Method)
                    .then(|| cortex_core::compute_cyclomatic_complexity(snippet));

                let mut node =
                    make_entity_node(dc.kind.clone(), &name, path, line, lang, Some(snippet), cc);
                let nid = node.id.clone();
                if seen_edge_ids.insert(format!("{fid}|CONTAINS|{nid}")) {
                    edges.push(contains_edge(&fid, &nid));
                }
                if matches!(
                    dc.kind,
                    EntityKind::Class
                        | EntityKind::Struct
                        | EntityKind::Trait
                        | EntityKind::Interface
                        | EntityKind::Enum
                        | EntityKind::TypeAlias
                        | EntityKind::Module
                ) {
                    named_entities.insert(name.clone(), nid.clone());
                }

                if matches!(dc.kind, EntityKind::Function | EntityKind::Method) {
                    fn_ranges.push((nid, entity_node.byte_range()));
                    // Stamp prototype vs definition for resolve quality (C/C++/trait sigs)
                    let nk = entity_node.kind();
                    if nk.contains("definition")
                        || nk == "function_item"
                        || nk == "function_definition"
                    {
                        node.properties
                            .insert("is_definition".into(), "true".into());
                    } else if nk.contains("declaration")
                        || nk == "function_signature_item"
                        || nk == "field_declaration"
                        || nk == "declaration"
                    {
                        node.properties.insert("is_prototype".into(), "true".into());
                    }
                }
                if seen_node_ids.insert(node.id.clone()) {
                    nodes.push(node);
                }
                break; // one DefCaptures set matched — move to next query match
            }
        }
    }

    // Same-file CALL targets: unique bare names → real ids.
    // If multiple same name (header proto + def in one TU), prefer unique *definition*.
    // Overloads / multi methods without a unique def stay call_target: placeholders.
    let mut by_name: HashMap<String, Vec<&CodeNode>> = HashMap::new();
    for n in nodes.iter().filter(|n| {
        matches!(
            n.kind,
            EntityKind::Function | EntityKind::Method | EntityKind::Macro
        )
    }) {
        by_name.entry(n.name.clone()).or_default().push(n);
    }
    let local_fn_ids: HashMap<String, String> = by_name
        .into_iter()
        .filter_map(|(name, cands)| {
            if cands.len() == 1 {
                return Some((name, cands[0].id.clone()));
            }
            // Prefer unique is_definition among candidates
            let defs: Vec<_> = cands
                .iter()
                .filter(|n| n.properties.get("is_definition").map(String::as_str) == Some("true"))
                .collect();
            if defs.len() == 1 {
                return Some((name, defs[0].id.clone()));
            }
            // Prefer unique non-prototype
            let non_proto: Vec<_> = cands
                .iter()
                .filter(|n| n.properties.get("is_prototype").map(String::as_str) != Some("true"))
                .collect();
            if non_proto.len() == 1 {
                return Some((name, non_proto[0].id.clone()));
            }
            None
        })
        .collect();

    // ── pass 2: calls scoped to each function's byte range ───────────────────
    for (fn_id, range) in &fn_ranges {
        let mut cursor = QueryCursor::new();
        cursor.set_byte_range(range.clone());
        let mut matches = cursor.matches(call_query, root, src);
        while let Some(m) = matches.next() {
            let caps: HashMap<u32, Node<'_>> =
                m.captures.iter().map(|c| (c.index, c.node)).collect();
            let Some(call_node) = caps.get(&call_capture.call).copied() else {
                continue;
            };
            let callee = node_text(call_node, src).trim().to_string();
            if callee.is_empty() {
                continue;
            }
            calls.push(callee.clone());
            let line = call_node.start_position().row as u32 + 1;
            // Qualifier from scoped/qualified parent (Class::foo). self.foo is deferred:
            // parent_type is stamped after this pass (Rust/C++ MemberOf augment).
            let mut qualifier = call_qualifier(call_node, src);
            let receiver_self = qualifier.as_deref() == Some("self");
            if receiver_self {
                qualifier = nodes
                    .iter()
                    .find(|n| n.id == *fn_id)
                    .and_then(|n| n.properties.get("parent_type").cloned());
            }
            // Same-file unique *bare* names rewire to the local Function/Method.
            // Qualified calls (`Type::new`, `crate::fn`) stay `call_target:` even
            // when a unique same-file `new` exists — otherwise `Other::new()` is
            // stolen by a random unique Function. Indexer resolves via parent_type/import.
            let to_id = if qualifier.as_ref().is_none() {
                local_fn_ids
                    .get(&callee)
                    .cloned()
                    .unwrap_or_else(|| format!("call_target:{callee}"))
            } else {
                let q = qualifier.as_deref().unwrap_or("");
                format!("call_target:{q}::{callee}")
            };
            let mut props = HashMap::new();
            props.insert("callee_name".into(), callee.clone());
            props.insert("line_number".into(), line.to_string());
            let is_method_call = call_node.kind() == "field_identifier"
                || call_node
                    .parent()
                    .is_some_and(|p| p.kind() == "field_expression");
            if let Some(q) = qualifier {
                props.insert("callee_qualifier".into(), q);
                if is_method_call {
                    props.insert("callee_kind".into(), "method".into());
                } else {
                    props.insert("callee_kind".into(), "qualified".into());
                }
            } else if is_method_call {
                props.insert("callee_kind".into(), "method".into());
            } else {
                props.insert("callee_kind".into(), "free".into());
            }
            if receiver_self {
                props.insert("receiver_self".into(), "true".into());
            }
            let e = CodeEdge {
                from: fn_id.clone(),
                to: to_id,
                kind: EdgeKind::Calls,
                properties: props,
            };
            let edge_key = format!("{}|CALLS|{}|{}", e.from, e.to, line);
            if seen_edge_ids.insert(edge_key) {
                edges.push(e);
            }
        }
    }

    // ── pass 3: imports ───────────────────────────────────────────────────────
    {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(import_query, root, src);
        while let Some(m) = matches.next() {
            let caps: HashMap<u32, Node<'_>> =
                m.captures.iter().map(|c| (c.index, c.node)).collect();
            let Some(mod_node) = caps.get(&import_capture.module).copied() else {
                continue;
            };

            // If a method filter is configured (e.g. Ruby), only accept
            // matches whose method capture text is in the allow-list.
            if let Some((method_idx, allowed)) = import_capture.method_filter {
                let ok = caps
                    .get(&method_idx)
                    .map(|n| {
                        let name = node_text(*n, src).trim();
                        allowed.contains(&name)
                    })
                    .unwrap_or(false);
                if !ok {
                    continue;
                }
            }

            let raw = node_text(mod_node, src).trim();
            let module = normalize_import_text(raw);
            if module.is_empty() {
                continue;
            }
            imports.push(module.clone());
            let line = mod_node.start_position().row as u32 + 1;
            let e = imports_edge(&fid, &module, line);
            let edge_key = format!("{}|IMPORTS|{}|{}", e.from, e.to, line);
            if seen_edge_ids.insert(edge_key) {
                edges.push(e);
            }
        }
    }

    // ── pass 4: inheritance / implementation relationships ───────────────────
    if let (Some(inherit_q), Some(inherit_cap)) = (inherit_query, inherit_capture) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(inherit_q, root, src);
        while let Some(m) = matches.next() {
            let caps: HashMap<u32, Node<'_>> =
                m.captures.iter().map(|c| (c.index, c.node)).collect();
            let Some(child_node) = caps.get(&inherit_cap.child).copied() else {
                continue;
            };
            let Some(parent_node) = caps.get(&inherit_cap.parent).copied() else {
                continue;
            };
            let child_name = node_text(child_node, src).trim().to_string();
            let parent_name = node_text(parent_node, src).trim().to_string();
            if child_name.is_empty() || parent_name.is_empty() {
                continue;
            }
            // Leaf names for multi-file resolve (crate::foo::Type → Type)
            let child_leaf = child_name
                .rsplit("::")
                .next()
                .unwrap_or(&child_name)
                .to_string();
            let parent_leaf = parent_name
                .rsplit("::")
                .next()
                .unwrap_or(&parent_name)
                .to_string();
            // Remote types: still emit Implements/Inherits to CallTarget so index can rewrite.
            let from_id = named_entities
                .get(&child_leaf)
                .or_else(|| named_entities.get(&child_name))
                .cloned()
                .unwrap_or_else(|| format!("call_target:{child_leaf}"));
            let to_id = named_entities
                .get(&parent_leaf)
                .or_else(|| named_entities.get(&parent_name))
                .cloned()
                .unwrap_or_else(|| format!("call_target:{parent_leaf}"));
            let edge_key = format!(
                "{}|{}|{}",
                from_id,
                inherit_cap.edge_kind.cypher_rel_type(),
                to_id
            );
            if !seen_edge_ids.insert(edge_key) {
                continue;
            }
            let mut props = HashMap::new();
            // Stamp for cross-file Implements resolve (Rust trait impls)
            if inherit_cap.edge_kind == EdgeKind::Implements {
                props.insert("implemented_type".into(), child_leaf);
                props.insert("implements_trait".into(), parent_leaf);
            } else {
                props.insert("symbol_name".into(), parent_leaf);
            }
            edges.push(CodeEdge {
                from: from_id,
                to: to_id,
                kind: inherit_cap.edge_kind.clone(),
                properties: props,
            });
        }
    }

    // ── pass 5: function parameters ───────────────────────────────────────────
    // Iterate every capture with the param index (Go multi-name `a, b int` yields
    // multiple identifier captures in one match — HashMap would drop all but one).
    if let (Some(param_q), Some(param_cap)) = (param_query, param_capture) {
        for (fn_id, range) in &fn_ranges {
            let mut cursor = QueryCursor::new();
            cursor.set_byte_range(range.clone());
            let mut matches = cursor.matches(param_q, root, src);
            while let Some(m) = matches.next() {
                for cap in m.captures.iter() {
                    if cap.index != param_cap.param {
                        continue;
                    }
                    let param_node = cap.node;
                    let param_name = node_text(param_node, src).trim().to_string();
                    if param_name.is_empty() {
                        continue;
                    }
                    let line = param_node.start_position().row as u32 + 1;
                    let param_id = format!("{fn_id}:param:{param_name}:{line}");
                    if seen_node_ids.insert(param_id.clone()) {
                        nodes.push(CodeNode {
                            id: param_id.clone(),
                            kind: EntityKind::Parameter,
                            name: param_name.clone(),
                            path: Some(path.display().to_string()),
                            line_number: Some(line),
                            lang: Some(lang),
                            source: None,
                            docstring: None,
                            properties: HashMap::new(),
                        });
                        if seen_edge_ids.insert(format!("{fid}|CONTAINS|{param_id}")) {
                            edges.push(contains_edge(&fid, &param_id));
                        }
                    }
                    let has_param_key = format!("{fn_id}|HAS_PARAMETER|{param_id}");
                    if seen_edge_ids.insert(has_param_key) {
                        edges.push(CodeEdge {
                            from: fn_id.clone(),
                            to: param_id,
                            kind: EdgeKind::HasParameter,
                            properties: HashMap::new(),
                        });
                    }
                }
            }
        }
    }

    // ── pass 6: variable extraction ───────────────────────────────────────────
    if let (Some(var_q), Some(var_cap)) = (variable_query, variable_capture) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(var_q, root, src);
        while let Some(m) = matches.next() {
            let caps: HashMap<u32, Node<'_>> =
                m.captures.iter().map(|c| (c.index, c.node)).collect();
            let Some(var_node) = caps.get(&var_cap.var).copied() else {
                continue;
            };
            let var_name = node_text(var_node, src).trim().to_string();
            if var_name.is_empty() {
                continue;
            }
            let line = var_node.start_position().row as u32 + 1;
            // Must match `entity_id` (PascalCase cypher_label prefix), not a short alias.
            let var_id = entity_id(&EntityKind::Variable, path, &var_name, line);
            if seen_node_ids.insert(var_id.clone()) {
                nodes.push(CodeNode {
                    id: var_id.clone(),
                    kind: EntityKind::Variable,
                    name: var_name,
                    path: Some(path.display().to_string()),
                    line_number: Some(line),
                    lang: Some(lang),
                    source: None,
                    docstring: None,
                    properties: HashMap::new(),
                });
                if seen_edge_ids.insert(format!("{fid}|CONTAINS|{var_id}")) {
                    edges.push(contains_edge(&fid, &var_id));
                }
            }
        }
    }

    // Prepend file node
    let mut all_nodes = vec![make_file_node(source, path, lang)];
    all_nodes.extend(nodes);
    ParseResult {
        nodes: all_nodes,
        edges,
        imports,
        calls,
        has_error: false,
        error_node_count: 0,
    }
}

// ── navigation placeholder helpers ────────────────────────────────────────────

/// Build a map of symbol name → node id for same-file navigation resolution.
pub fn local_symbol_index(nodes: &[CodeNode]) -> HashMap<String, String> {
    let mut index = HashMap::new();
    for node in nodes {
        let resolvable = matches!(
            node.kind,
            EntityKind::Class
                | EntityKind::Struct
                | EntityKind::Trait
                | EntityKind::Interface
                | EntityKind::Enum
                | EntityKind::TypeAlias
                | EntityKind::Variable
                | EntityKind::Constant
                | EntityKind::Parameter
                | EntityKind::Property
        );
        if resolvable {
            index
                .entry(node.name.clone())
                .or_insert_with(|| node.id.clone());
        }
    }
    index
}

pub fn call_target_id(name: &str) -> String {
    format!("call_target:{name}")
}

/// Resolve a navigation symbol to a concrete node id or a `call_target:` placeholder.
pub fn resolve_navigation_target(name: &str, local_symbols: &HashMap<String, String>) -> String {
    local_symbols
        .get(name)
        .cloned()
        .unwrap_or_else(|| call_target_id(name))
}

pub fn push_unique_edge(edges: &mut Vec<CodeEdge>, edge: CodeEdge) {
    let exists = edges
        .iter()
        .any(|e| e.from == edge.from && e.to == edge.to && e.kind == edge.kind);
    if !exists {
        edges.push(edge);
    }
}

fn is_type_definition_parent(kind: &str) -> bool {
    matches!(
        kind,
        "struct_item"
            | "struct_specifier"
            | "class_declaration"
            | "class_definition"
            | "interface_declaration"
            | "enum_item"
            | "enum_declaration"
            | "enum_specifier"
            | "trait_item"
            | "trait_declaration"
            | "type_alias_declaration"
            | "type_item"
            | "impl_item"
            | "object_declaration"
    )
}

/// True when `node` names a type (struct/class/enum/trait) rather than referencing one.
pub fn is_type_definition_site(node: Node<'_>) -> bool {
    let Some(parent) = node.parent() else {
        return false;
    };
    if is_type_definition_parent(parent.kind()) {
        return true;
    }
    parent.kind() == "type_spec"
        && parent
            .child_by_field_name("name")
            .is_some_and(|name_node| name_node.id() == node.id())
}

/// True when `node` is the callee of a call expression (e.g. `obj.method()`).
pub fn is_call_expression_callee(node: Node<'_>) -> bool {
    let mut current = Some(node);
    while let Some(n) = current {
        let Some(parent) = n.parent() else {
            break;
        };
        if parent.kind() == "call_expression" || parent.kind() == "call" {
            let callee = parent
                .child_by_field_name("function")
                .or_else(|| parent.child_by_field_name("method"));
            if callee.is_some_and(|func| {
                node.start_byte() >= func.start_byte() && node.end_byte() <= func.end_byte()
            }) {
                return true;
            }
        }
        current = Some(parent);
    }
    false
}

/// Stamp `parent_type` on the node that matches `name` + `line`.
pub fn stamp_parent_type(nodes: &mut [CodeNode], name: &str, line: u32, parent_type: &str) {
    if let Some(n) = nodes
        .iter_mut()
        .find(|n| n.name == name && n.line_number == Some(line))
    {
        n.properties
            .insert("parent_type".into(), parent_type.to_string());
    }
}

/// Drop free-function nodes that were also extracted as methods (same name+line+path).
///
/// Rewrites edge endpoints that pointed at removed Function ids onto the surviving
/// Method id so bulk edge MATCH does not silently drop CONTAINS/CALLS/HAS_PARAMETER.
pub fn dedup_method_over_function(nodes: &mut Vec<CodeNode>, edges: &mut [CodeEdge]) {
    let method_by_key: HashMap<(String, Option<u32>, Option<String>), String> = nodes
        .iter()
        .filter(|n| n.kind == EntityKind::Method)
        .map(|n| {
            (
                (n.name.clone(), n.line_number, n.path.clone()),
                n.id.clone(),
            )
        })
        .collect();
    if method_by_key.is_empty() {
        return;
    }

    let mut remap: HashMap<String, String> = HashMap::new();
    for n in nodes.iter().filter(|n| n.kind == EntityKind::Function) {
        let key = (n.name.clone(), n.line_number, n.path.clone());
        if let Some(method_id) = method_by_key.get(&key)
            && method_id != &n.id
        {
            remap.insert(n.id.clone(), method_id.clone());
        }
    }
    if remap.is_empty() {
        return;
    }

    nodes.retain(|n| !remap.contains_key(&n.id));
    for edge in edges.iter_mut() {
        if let Some(new_id) = remap.get(&edge.from) {
            edge.from = new_id.clone();
        }
        if let Some(new_id) = remap.get(&edge.to) {
            edge.to = new_id.clone();
        }
    }
}

/// Emit `TYPE_REFERENCE` and `FIELD_ACCESS` edges, resolving same-file symbols when possible.
#[allow(clippy::too_many_arguments)]
pub fn augment_placeholder_edges(
    source: &str,
    file_node_id: &str,
    tree: &Tree,
    ts_lang: &tree_sitter::Language,
    type_ref_query: &str,
    field_access_query: &str,
    nodes: &[CodeNode],
    edges: &mut Vec<CodeEdge>,
) {
    let src = source.as_bytes();
    let root = tree.root_node();
    let local_symbols = local_symbol_index(nodes);

    if let Ok(type_q) = Query::new(ts_lang, type_ref_query) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&type_q, root, src);
        while let Some(m) = matches.next() {
            for cap in m.captures.iter() {
                if is_type_definition_site(cap.node) {
                    continue;
                }
                let name = node_text(cap.node, src).trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let mut props = HashMap::new();
                props.insert("symbol_name".into(), name.clone());
                push_unique_edge(
                    edges,
                    CodeEdge {
                        from: file_node_id.to_string(),
                        to: resolve_navigation_target(&name, &local_symbols),
                        kind: EdgeKind::TypeReference,
                        properties: props,
                    },
                );
            }
        }
    }

    if let Ok(field_q) = Query::new(ts_lang, field_access_query) {
        let mut cursor = QueryCursor::new();
        let mut matches = cursor.matches(&field_q, root, src);
        while let Some(m) = matches.next() {
            for cap in m.captures.iter() {
                if is_call_expression_callee(cap.node) {
                    continue;
                }
                let name = node_text(cap.node, src).trim().to_string();
                if name.is_empty() {
                    continue;
                }
                let mut props = HashMap::new();
                props.insert("symbol_name".into(), name.clone());
                push_unique_edge(
                    edges,
                    CodeEdge {
                        from: file_node_id.to_string(),
                        to: resolve_navigation_target(&name, &local_symbols),
                        kind: EdgeKind::FieldAccess,
                        properties: props,
                    },
                );
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{
        call_target_id, entity_id, file_id, file_path_to_module_path, is_call_expression_callee,
        is_type_definition_site, local_symbol_index, normalize_import_text,
        resolve_navigation_target, truncate_source_snippet,
    };
    use cortex_core::{CodeNode, EntityKind, Language};
    use std::collections::HashMap;
    use std::path::Path;

    #[test]
    fn truncate_source_snippet_preserves_utf8_boundaries() {
        let source = "€".repeat(2000);

        let truncated = truncate_source_snippet(&source, 4096);

        assert!(truncated.len() <= 4096);
        assert!(truncated.chars().all(|c| c == '€'));
        assert_eq!(truncated.len() % '€'.len_utf8(), 0);
    }

    #[test]
    fn normalize_import_strips_java_import() {
        assert_eq!(
            normalize_import_text("import java.util.List;"),
            "java.util.List"
        );
    }

    #[test]
    fn normalize_import_strips_java_package() {
        assert_eq!(normalize_import_text("package com.example;"), "com.example");
    }

    #[test]
    fn normalize_import_strips_java_static_import() {
        assert_eq!(
            normalize_import_text("import static java.util.Collections.sort;"),
            "java.util.Collections.sort"
        );
    }

    #[test]
    fn normalize_import_strips_php_use() {
        assert_eq!(
            normalize_import_text("use App\\Models\\User;"),
            "App\\Models\\User"
        );
    }

    #[test]
    fn normalize_import_strips_quotes() {
        assert_eq!(normalize_import_text("\"lodash\""), "lodash");
        assert_eq!(normalize_import_text("'express'"), "express");
    }

    #[test]
    fn normalize_import_noop_for_clean_module() {
        assert_eq!(normalize_import_text("os.path"), "os.path");
    }

    #[test]
    fn file_path_to_module_path_strips_common_extensions() {
        assert_eq!(
            file_path_to_module_path(Path::new("src/models/user.kt")),
            "src::models::user"
        );
        assert_eq!(
            file_path_to_module_path(Path::new("lib/helper.php")),
            "lib::helper"
        );
    }

    #[test]
    fn resolve_navigation_target_prefers_local_symbol() {
        let mut locals = HashMap::new();
        // IDs use EntityKind::cypher_label() prefixes (PascalCase), e.g. Struct:… / Variable:…
        locals.insert("User".into(), "Struct:src/user.rs:User:1".into());
        assert_eq!(
            resolve_navigation_target("User", &locals),
            "Struct:src/user.rs:User:1"
        );
        assert_eq!(
            resolve_navigation_target("Remote", &locals),
            call_target_id("Remote")
        );
    }

    #[test]
    fn local_symbol_index_collects_types_and_fields() {
        let nodes = vec![
            CodeNode {
                id: "Struct:main.rs:Point:1".into(),
                kind: EntityKind::Struct,
                name: "Point".into(),
                path: None,
                line_number: None,
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            },
            CodeNode {
                id: "Variable:main.rs:x:2".into(),
                kind: EntityKind::Variable,
                name: "x".into(),
                path: None,
                line_number: None,
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            },
        ];
        let index = local_symbol_index(&nodes);
        assert_eq!(index.get("Point").unwrap(), "Struct:main.rs:Point:1");
        assert_eq!(index.get("x").unwrap(), "Variable:main.rs:x:2");
    }

    #[test]
    fn dedup_method_remaps_edges_to_surviving_method_id() {
        use cortex_core::{CodeEdge, EdgeKind};
        let path = Path::new("src/a.rs");
        let fn_id = entity_id(&EntityKind::Function, path, "foo", 10);
        let method_id = entity_id(&EntityKind::Method, path, "foo", 10);
        let mut nodes = vec![
            CodeNode {
                id: fn_id.clone(),
                kind: EntityKind::Function,
                name: "foo".into(),
                path: Some(path.display().to_string()),
                line_number: Some(10),
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            },
            CodeNode {
                id: method_id.clone(),
                kind: EntityKind::Method,
                name: "foo".into(),
                path: Some(path.display().to_string()),
                line_number: Some(10),
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            },
        ];
        let mut edges = vec![CodeEdge {
            from: file_id(path),
            to: fn_id.clone(),
            kind: EdgeKind::Contains,
            properties: HashMap::new(),
        }];
        super::dedup_method_over_function(&mut nodes, &mut edges);
        assert_eq!(nodes.len(), 1);
        assert_eq!(nodes[0].id, method_id);
        assert_eq!(edges[0].to, method_id);
        assert_ne!(edges[0].to, fn_id);
    }

    #[test]
    fn entity_id_uses_pascal_case_cypher_label_prefix() {
        use std::path::Path;
        let path = Path::new("main.rs");
        assert_eq!(
            entity_id(&EntityKind::Function, path, "main", 1),
            "Function:main.rs:main:1"
        );
        assert_eq!(
            entity_id(&EntityKind::Struct, path, "Point", 1),
            "Struct:main.rs:Point:1"
        );
        assert_eq!(
            entity_id(&EntityKind::Variable, path, "x", 2),
            "Variable:main.rs:x:2"
        );
        assert_eq!(file_id(path), "file:main.rs");
        assert_eq!(call_target_id("foo"), "call_target:foo");
    }

    #[test]
    #[cfg(feature = "lang-rust")]
    fn rust_type_definition_site_detected() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let source = "struct Point { x: i32 }";
        let tree = parser.parse(source, None).unwrap();
        let type_node = tree
            .root_node()
            .descendant_for_byte_range(7, 12)
            .expect("type identifier");
        assert!(is_type_definition_site(type_node));
    }

    #[test]
    #[cfg(feature = "lang-rust")]
    fn rust_call_expression_callee_detected() {
        let mut parser = tree_sitter::Parser::new();
        parser
            .set_language(&tree_sitter_rust::LANGUAGE.into())
            .unwrap();
        let source = "fn main() { obj.method(); }";
        let tree = parser.parse(source, None).unwrap();
        let field_node = tree
            .root_node()
            .descendant_for_byte_range(
                source.find("method").unwrap(),
                source.find("method").unwrap() + 6,
            )
            .expect("method identifier");
        assert!(is_call_expression_callee(field_node));
    }
}
