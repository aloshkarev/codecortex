//! Language-agnostic extraction of telemetry call name arguments.
//!
//! Callee names and the name-argument index come from repository config
//! (`.cortex/span-extractors.toml`). This module does not hard-code product
//! prefixes such as `wmg.`.

use crate::languages::common::node_text;
use crate::languages::query_cache::once_query;
use cortex_core::Language;
use std::path::Path;
use std::sync::OnceLock;
use tree_sitter::{Node, Query, QueryCursor, StreamingIterator};

/// How a telemetry name argument was represented in source.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CallName {
    /// A string (or raw string) literal that can be indexed statically.
    Literal(String),
    /// Name is computed at runtime (`format!`, identifier, concat, …).
    Dynamic { reason: String },
}

/// One matching call site found in a source file.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CallNameSite {
    pub callee: String,
    pub line: u32,
    pub name: CallName,
    pub enclosing_function: Option<String>,
    pub enclosing_function_line: Option<u32>,
}

/// Extract name arguments from calls whose callee matches `callees`.
///
/// `callees` may be short names (`start_span`) or qualified paths
/// (`wmg_telemetry::start_span`). Matching is language-aware for Rust;
/// other languages currently return no sites.
pub fn extract_call_name_args(
    source: &str,
    _path: &Path,
    language: Language,
    callees: &[&str],
    name_arg_index: usize,
) -> Vec<CallNameSite> {
    if callees.is_empty() {
        return Vec::new();
    }
    match language {
        Language::Rust => extract_rust_call_name_args(source, callees, name_arg_index),
        _ => Vec::new(),
    }
}

#[cfg(feature = "lang-rust")]
const RUST_CALL_ARGS_QUERY: &str = r#"
(call_expression
  function: (identifier) @callee
  arguments: (arguments) @args)

(call_expression
  function: (scoped_identifier) @callee
  arguments: (arguments) @args)

(call_expression
  function: (generic_function
    function: (identifier) @callee)
  arguments: (arguments) @args)

(call_expression
  function: (generic_function
    function: (scoped_identifier) @callee)
  arguments: (arguments) @args)

(call_expression
  function: (field_expression
    field: (field_identifier) @callee)
  arguments: (arguments) @args)
"#;

#[cfg(feature = "lang-rust")]
fn extract_rust_call_name_args(
    source: &str,
    callees: &[&str],
    name_arg_index: usize,
) -> Vec<CallNameSite> {
    let mut parser = tree_sitter::Parser::new();
    if parser
        .set_language(&tree_sitter_rust::LANGUAGE.into())
        .is_err()
    {
        return Vec::new();
    }
    let Some(tree) = parser.parse(source, None) else {
        return Vec::new();
    };
    let lang: tree_sitter::Language = tree_sitter_rust::LANGUAGE.into();
    static QUERY: OnceLock<Query> = OnceLock::new();
    let query = once_query(&QUERY, &lang, RUST_CALL_ARGS_QUERY, "rust telemetry calls");
    let callee_idx = query.capture_index_for_name("callee").unwrap_or(0);
    let args_idx = query.capture_index_for_name("args").unwrap_or(1);
    let src = source.as_bytes();
    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(query, tree.root_node(), src);
    let mut sites = Vec::new();
    while let Some(m) = matches.next() {
        let mut callee_node = None;
        let mut args_node = None;
        for cap in m.captures {
            if cap.index == callee_idx {
                callee_node = Some(cap.node);
            } else if cap.index == args_idx {
                args_node = Some(cap.node);
            }
        }
        let Some(callee_node) = callee_node else {
            continue;
        };
        let Some(args_node) = args_node else {
            continue;
        };
        let callee_text = node_text(callee_node, src).trim();
        if !callee_matches(callee_text, callees) {
            continue;
        }
        let Some(arg) = nth_named_child(args_node, name_arg_index) else {
            continue;
        };
        let (enclosing_function, enclosing_function_line) = enclosing_function(callee_node, src);
        sites.push(CallNameSite {
            callee: callee_text.to_string(),
            line: (arg.start_position().row + 1) as u32,
            name: classify_name_arg(arg, src),
            enclosing_function,
            enclosing_function_line,
        });
    }
    sites
}

#[cfg(not(feature = "lang-rust"))]
fn extract_rust_call_name_args(
    _source: &str,
    _callees: &[&str],
    _name_arg_index: usize,
) -> Vec<CallNameSite> {
    Vec::new()
}

fn callee_matches(observed: &str, patterns: &[&str]) -> bool {
    let observed_last = observed.rsplit("::").next().unwrap_or(observed);
    patterns.iter().any(|pattern| {
        if *pattern == observed {
            return true;
        }
        let pattern_last = pattern.rsplit("::").next().unwrap_or(pattern);
        observed_last == pattern_last
    })
}

fn nth_named_child(node: Node<'_>, index: usize) -> Option<Node<'_>> {
    node.named_child(u32::try_from(index).ok()?)
}

fn unwrap_expr(mut node: Node<'_>) -> Node<'_> {
    for _ in 0..8 {
        match node.kind() {
            "reference_expression"
            | "unary_expression"
            | "parenthesized_expression"
            | "try_expression"
            | "await_expression" => {
                if let Some(child) = node.named_child(0) {
                    node = child;
                } else {
                    return node;
                }
            }
            _ => return node,
        }
    }
    node
}

fn classify_name_arg(node: Node<'_>, source: &[u8]) -> CallName {
    if contains_format_like_macro(node, source) {
        return CallName::Dynamic {
            reason: "format_macro".to_string(),
        };
    }
    let inner = unwrap_expr(node);
    match inner.kind() {
        "string_literal" | "raw_string_literal" => {
            match unquote_rust_string(node_text(inner, source)) {
                Some(s) => CallName::Literal(s),
                None => CallName::Dynamic {
                    reason: "unparseable_string".to_string(),
                },
            }
        }
        "macro_invocation" => CallName::Dynamic {
            reason: "macro".to_string(),
        },
        "identifier" | "scoped_identifier" => CallName::Dynamic {
            reason: "non_literal".to_string(),
        },
        other => CallName::Dynamic {
            reason: format!("non_literal:{other}"),
        },
    }
}

fn contains_format_like_macro(node: Node<'_>, source: &[u8]) -> bool {
    let mut stack = vec![node];
    while let Some(cur) = stack.pop() {
        if cur.kind() == "macro_invocation" {
            let name = macro_invocation_name(cur, source);
            if matches!(name.as_str(), "format" | "concat" | "format_args") {
                return true;
            }
        }
        let mut walk = cur.walk();
        for child in cur.children(&mut walk) {
            stack.push(child);
        }
    }
    false
}

fn macro_invocation_name(node: Node<'_>, source: &[u8]) -> String {
    if let Some(name) = node.child_by_field_name("macro") {
        return node_text(name, source)
            .rsplit("::")
            .next()
            .unwrap_or("")
            .trim()
            .to_string();
    }
    node.named_child(0)
        .map(|n| {
            node_text(n, source)
                .rsplit("::")
                .next()
                .unwrap_or("")
                .trim()
                .to_string()
        })
        .unwrap_or_default()
}

fn enclosing_function(mut node: Node<'_>, source: &[u8]) -> (Option<String>, Option<u32>) {
    while let Some(parent) = node.parent() {
        if (parent.kind() == "function_item" || parent.kind() == "function_signature_item")
            && let Some(name_node) = parent.child_by_field_name("name")
        {
            let name = node_text(name_node, source).to_string();
            let line = (parent.start_position().row + 1) as u32;
            return (Some(name), Some(line));
        }
        node = parent;
    }
    (None, None)
}

fn unquote_rust_string(raw: &str) -> Option<String> {
    let t = raw.trim();
    if let Some(rest) = t.strip_prefix('r') {
        let hashes = rest.bytes().take_while(|b| *b == b'#').count();
        let inner = rest.get(hashes..)?;
        let inner = inner.strip_prefix('"')?;
        let suffix = format!("\"{}", "#".repeat(hashes));
        let inner = inner.strip_suffix(&suffix)?;
        return Some(inner.to_string());
    }
    let inner = t.strip_prefix('"')?.strip_suffix('"')?;
    Some(unescape_rust_string(inner))
}

fn unescape_rust_string(s: &str) -> String {
    let mut out = String::with_capacity(s.len());
    let mut chars = s.chars();
    while let Some(c) = chars.next() {
        if c != '\\' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('n') => out.push('\n'),
            Some('t') => out.push('\t'),
            Some('r') => out.push('\r'),
            Some('\\') => out.push('\\'),
            Some('"') => out.push('"'),
            Some('\'') => out.push('\''),
            Some(other) => {
                out.push('\\');
                out.push(other);
            }
            None => out.push('\\'),
        }
    }
    out
}
