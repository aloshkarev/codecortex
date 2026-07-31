//! FalkorDB Cypher parameter bridging.
//!
//! The official `falkordb` Rust client exposes `with_params` as `HashMap<String, String>`
//! (`CYPHER key=value` prefixes). Map-typed parameters are unreliable in the protocol, so
//! bulk `UNWIND $batch` writes inline the list-of-maps literal into the query text.

use std::collections::HashMap;

/// Typed Cypher query parameter for FalkorDB inline batch substitution.
#[derive(Debug, Clone, PartialEq)]
pub enum GraphParam {
    Null,
    Bool(bool),
    Int(i64),
    Float(f64),
    String(String),
    List(Vec<GraphParam>),
    Map(HashMap<String, GraphParam>),
}

/// Escape a string for use inside single-quoted Cypher literals.
pub fn escape_cypher_string(s: &str) -> String {
    s.replace('\\', "\\\\").replace('\'', "\\'")
}

/// Render a [`GraphParam`] as a Cypher literal (for inline batch substitution).
pub fn query_param_to_cypher_literal(param: &GraphParam) -> String {
    match param {
        GraphParam::Null => "null".to_string(),
        GraphParam::Bool(b) => b.to_string(),
        GraphParam::Int(i) => i.to_string(),
        GraphParam::Float(f) => f.to_string(),
        GraphParam::String(s) => format!("'{}'", escape_cypher_string(s)),
        GraphParam::List(items) => {
            let inner: Vec<String> = items.iter().map(query_param_to_cypher_literal).collect();
            format!("[{}]", inner.join(", "))
        }
        GraphParam::Map(m) => {
            let pairs: Vec<String> = m
                .iter()
                .map(|(k, v)| format!("{}: {}", k, query_param_to_cypher_literal(v)))
                .collect();
            format!("{{{}}}", pairs.join(", "))
        }
    }
}

/// Scalar params for `CYPHER key=value` prefixes (non-batch).
pub fn query_param_to_cypher_scalar(param: &GraphParam) -> String {
    match param {
        GraphParam::String(s) => format!("'{}'", escape_cypher_string(s)),
        GraphParam::Int(i) => i.to_string(),
        GraphParam::Float(f) => f.to_string(),
        GraphParam::Bool(b) => b.to_string(),
        GraphParam::Null => "null".to_string(),
        other => query_param_to_cypher_literal(other),
    }
}

/// True when `c` can continue a Cypher parameter name after `$name`.
fn is_param_name_continuation(c: char) -> bool {
    c.is_ascii_alphanumeric() || c == '_'
}

/// Replace `$key` with `literal` only at parameter-name word boundaries.
///
/// Prevents `$id` from matching inside `$ids` (naive `str::replace` would corrupt the longer name).
pub fn replace_param_placeholder(cypher: &str, key: &str, literal: &str) -> String {
    let needle = format!("${key}");
    if key.is_empty() || !cypher.contains(&needle) {
        return cypher.to_string();
    }
    let mut out = String::with_capacity(cypher.len().saturating_add(literal.len()));
    let mut rest = cypher;
    while let Some(idx) = rest.find(&needle) {
        out.push_str(&rest[..idx]);
        let after = &rest[idx + needle.len()..];
        let continues = after
            .chars()
            .next()
            .is_some_and(is_param_name_continuation);
        if continues {
            // Keep `$` and resume after it so a longer name (e.g. `$ids`) can match later.
            out.push('$');
            rest = &rest[idx + 1..];
        } else {
            out.push_str(literal);
            rest = after;
        }
    }
    out.push_str(rest);
    out
}

/// Build FalkorDB `CYPHER` prefix params and optionally rewrite list/map `$params` to inline literals.
pub fn prepare_cypher_query(
    cypher: &str,
    params: HashMap<String, GraphParam>,
) -> (String, HashMap<String, String>) {
    let mut cypher = cypher.to_string();
    let mut string_params = HashMap::new();
    let mut inlined_keys = Vec::new();

    // Longer names first so `$ids` is rewritten before a shorter `$id` (extra safety).
    let mut list_map: Vec<(&String, &GraphParam)> = params
        .iter()
        .filter(|(_, v)| matches!(v, GraphParam::List(_) | GraphParam::Map(_)))
        .collect();
    list_map.sort_by_key(|(b, _)| std::cmp::Reverse(b.len()));

    for (key, value) in list_map {
        let placeholder = format!("${key}");
        if cypher.contains(&placeholder) {
            let literal = query_param_to_cypher_literal(value);
            let next = replace_param_placeholder(&cypher, key, &literal);
            if next != cypher {
                cypher = next;
                inlined_keys.push(key.clone());
            }
        }
    }

    for (key, value) in params {
        if inlined_keys.iter().any(|k| k == &key) {
            continue;
        }
        string_params.insert(key, query_param_to_cypher_scalar(&value));
    }

    (cypher, string_params)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn scalar_string_quoted_for_cypher_prefix() {
        let mut params = HashMap::new();
        params.insert(
            "repo".to_string(),
            GraphParam::String("/tmp/my/repo".to_string()),
        );
        let (_, remaining) = prepare_cypher_query("RETURN 1", params);
        assert_eq!(
            remaining.get("repo").map(String::as_str),
            Some("'/tmp/my/repo'")
        );
    }

    #[test]
    fn inline_paths_replaces_dollar_paths() {
        let mut params = HashMap::new();
        params.insert(
            "paths".to_string(),
            GraphParam::List(vec![
                GraphParam::String("a.rs".to_string()),
                GraphParam::String("b.rs".to_string()),
            ]),
        );
        let (cypher, remaining) = prepare_cypher_query("UNWIND $paths AS path RETURN path", params);
        assert!(cypher.contains("'a.rs'"));
        assert!(!cypher.contains("$paths"));
        assert!(remaining.is_empty());
    }

    #[test]
    fn inline_batch_replaces_dollar_batch() {
        let mut params = HashMap::new();
        let mut item = HashMap::new();
        item.insert("id".to_string(), GraphParam::String("n1".to_string()));
        item.insert("name".to_string(), GraphParam::String("main".to_string()));
        params.insert(
            "batch".to_string(),
            GraphParam::List(vec![GraphParam::Map(item)]),
        );

        let (cypher, remaining) =
            prepare_cypher_query("UNWIND $batch AS item RETURN item.id", params);
        assert!(cypher.starts_with("UNWIND [{"));
        assert!(cypher.contains("id: 'n1'"));
        assert!(cypher.contains("name: 'main'"));
        assert!(!cypher.contains("$batch"));
        assert!(remaining.is_empty());
    }

    #[test]
    fn shorter_param_does_not_replace_inside_longer_name() {
        let mut params = HashMap::new();
        params.insert(
            "id".to_string(),
            GraphParam::List(vec![GraphParam::String("solo".to_string())]),
        );
        let (cypher, remaining) =
            prepare_cypher_query("UNWIND $ids AS x MATCH (n {id: $id}) RETURN n", params);
        assert!(
            cypher.contains("$ids"),
            "shorter $id must not clobber $ids: {cypher}"
        );
        assert!(
            cypher.contains("MATCH (n {id: ['solo']})"),
            "standalone $id should be inlined: {cypher}"
        );
        // `$id` was inlined; `$ids` remains (not a provided list param).
        assert!(
            replace_param_placeholder(&cypher, "id", "X") == cypher,
            "no bare $id left to replace: {cypher}"
        );
        assert!(remaining.is_empty());
    }

    #[test]
    fn both_id_and_ids_inline_without_corruption() {
        let mut params = HashMap::new();
        params.insert(
            "id".to_string(),
            GraphParam::List(vec![GraphParam::String("one".to_string())]),
        );
        params.insert(
            "ids".to_string(),
            GraphParam::List(vec![
                GraphParam::String("a".to_string()),
                GraphParam::String("b".to_string()),
            ]),
        );
        let (cypher, remaining) =
            prepare_cypher_query("UNWIND $ids AS x RETURN $id AS y", params);
        assert!(
            cypher.contains("UNWIND ['a', 'b'] AS x"),
            "ids list: {cypher}"
        );
        assert!(cypher.contains("RETURN ['one'] AS y"), "id list: {cypher}");
        assert!(!cypher.contains("$id"), "{cypher}");
        assert!(!cypher.contains("$ids"), "{cypher}");
        assert!(remaining.is_empty());
    }

    #[test]
    fn replace_param_placeholder_word_boundary_unit() {
        let s = replace_param_placeholder("UNWIND $ids AS x RETURN $id", "id", "X");
        assert_eq!(s, "UNWIND $ids AS x RETURN X");
        let s2 = replace_param_placeholder("$id $id2 $id", "id", "Z");
        assert_eq!(s2, "Z $id2 Z");
    }

    #[test]
    fn map_param_inlined_with_word_boundary() {
        let mut map = HashMap::new();
        map.insert("k".to_string(), GraphParam::Int(1));
        let mut params = HashMap::new();
        params.insert("cfg".to_string(), GraphParam::Map(map));
        let (cypher, remaining) = prepare_cypher_query("RETURN $cfg AS c, $cfgs AS d", params);
        assert!(cypher.contains("RETURN {k: 1} AS c"), "{cypher}");
        assert!(cypher.contains("$cfgs"), "must not clobber $cfgs: {cypher}");
        assert!(remaining.is_empty());
    }
}
