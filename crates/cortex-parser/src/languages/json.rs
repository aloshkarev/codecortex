use crate::parser_impl::ParseResult;
use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind, Language};
use std::collections::HashMap;
use std::path::Path;
use tree_sitter::{Query, QueryCursor, StreamingIterator};

fn file_id(path: &Path) -> String {
    format!("file:{}", path.display())
}

fn key_node_id(path: &Path, key_path: &str, line: u32) -> String {
    format!("JsonKey:{}:{}:{}", path.display(), key_path, line)
}

const IMPORT_KEYS: &[&str] = &[
    "$ref", "ref", "$schema", "extends", "include", "import", "imports",
];

fn json_unquote(raw: &str) -> String {
    raw.trim().trim_matches('"').trim_matches('\'').to_string()
}

fn json_string_value(source_bytes: &[u8], node: tree_sitter::Node) -> Option<String> {
    match node.kind() {
        "string_content" => std::str::from_utf8(&source_bytes[node.byte_range()])
            .ok()
            .map(|s| s.to_string()),
        "string" => std::str::from_utf8(&source_bytes[node.byte_range()])
            .ok()
            .map(json_unquote)
            .filter(|s| !s.is_empty()),
        _ => None,
    }
}

fn collect_json_string_values(source_bytes: &[u8], node: tree_sitter::Node) -> Vec<String> {
    if let Some(s) = json_string_value(source_bytes, node) {
        return vec![s];
    }
    if node.kind() != "array" {
        return Vec::new();
    }
    let mut out = Vec::new();
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        out.extend(collect_json_string_values(source_bytes, child));
    }
    out
}

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_json::LANGUAGE.into();
    let source_bytes = source.as_bytes();
    let file_node_id = file_id(path);

    let file_node = CodeNode {
        id: file_node_id.clone(),
        kind: EntityKind::File,
        name: path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string(),
        path: Some(path.display().to_string()),
        line_number: Some(1),
        lang: Some(Language::Json),
        source: None,
        docstring: None,
        properties: [("line_count".to_string(), source.lines().count().to_string())]
            .into_iter()
            .collect(),
    };

    let mut nodes = vec![file_node];
    let mut edges: Vec<CodeEdge> = Vec::new();
    let mut imports = Vec::new();
    let calls = Vec::new();

    let pair_query = Query::new(
        &lang,
        r#"
(pair
  key: (string (string_content) @key)
  value: (_) @value) @pair
"#,
    )
    .expect("json pair query");

    let key_cap = pair_query.capture_index_for_name("key").unwrap_or(0);
    let value_cap = pair_query.capture_index_for_name("value").unwrap_or(1);

    let mut cursor = QueryCursor::new();
    let mut matches = cursor.matches(&pair_query, tree.root_node(), source_bytes);

    let mut seen = HashMap::<String, String>::new();
    while let Some(m) = matches.next() {
        let mut key = None;
        let mut value_node = None;
        for c in m.captures {
            if c.index == key_cap {
                key = std::str::from_utf8(&source_bytes[c.node.byte_range()])
                    .ok()
                    .map(|s| s.to_string());
            } else if c.index == value_cap {
                value_node = Some(c.node);
            }
        }

        let Some(key_text) = key else { continue };
        let line = m
            .captures
            .first()
            .map(|c| c.node.start_position().row as u32 + 1)
            .unwrap_or(1);

        let path_suffix = if let Some(parent) = value_node {
            let kind = parent.kind();
            if kind == "object" {
                format!("{key_text}.object")
            } else if kind == "array" {
                format!("{key_text}.array")
            } else {
                key_text.clone()
            }
        } else {
            key_text.clone()
        };

        let id = key_node_id(path, path_suffix.as_str(), line);
        if seen.contains_key(&id) {
            continue;
        }
        seen.insert(id.clone(), key_text.clone());

        nodes.push(CodeNode {
            id: id.clone(),
            kind: EntityKind::Property,
            name: key_text.clone(),
            path: Some(path.display().to_string()),
            line_number: Some(line),
            lang: Some(Language::Json),
            source: None,
            docstring: None,
            properties: [("json_key".to_string(), key_text.clone())]
                .into_iter()
                .collect(),
        });

        edges.push(CodeEdge {
            from: file_node_id.clone(),
            to: id,
            kind: EdgeKind::Contains,
            properties: HashMap::new(),
        });

        // Graph IMPORTS from the *value* of $ref/import-like keys, not the key name.
        if IMPORT_KEYS.contains(&key_text.as_str()) {
            if let Some(value_node) = value_node {
                for target in collect_json_string_values(source_bytes, value_node) {
                    if target.is_empty() {
                        continue;
                    }
                    imports.push(target.clone());
                    edges.push(CodeEdge {
                        from: file_node_id.clone(),
                        to: format!("module:{target}"),
                        kind: EdgeKind::Imports,
                        properties: [
                            ("module".to_string(), target),
                            ("line_number".to_string(), line.to_string()),
                            ("json_key".to_string(), key_text.clone()),
                        ]
                        .into_iter()
                        .collect(),
                    });
                }
            }
        }
    }

    ParseResult {
        nodes,
        edges,
        imports,
        calls,
        has_error: false,
        error_node_count: 0,
    }
}

#[cfg(test)]
mod tests {
    use super::extract;
    use std::path::Path;
    use tree_sitter::Parser;

    #[test]
    fn extracts_json_keys_as_properties() {
        let source = r#"
            {
              "name": "codecortex",
              "scripts": { "build": "cargo build" },
              "$ref": "./schema.json"
            }
        "#;

        let mut parser = Parser::new();
        let language: tree_sitter::Language = tree_sitter_json::LANGUAGE.into();
        parser.set_language(&language).expect("set json grammar");
        let tree = parser.parse(source, None).expect("parse json");

        let result = extract(source, Path::new("package.json"), &tree);
        assert!(result.nodes.iter().any(|n| n.name == "name"));
        assert!(result.nodes.iter().any(|n| n.name == "scripts"));
        assert!(result.nodes.iter().any(|n| n.name == "$ref"));
        assert!(
            result.edges.iter().any(|e| {
                e.kind == cortex_core::EdgeKind::Imports && e.to == "module:./schema.json"
            }),
            "JSON $ref must emit File-IMPORTS to the value, not the key; edges={:?}",
            result.edges
        );
        assert!(
            result.imports.iter().any(|i| i == "./schema.json"),
            "imports vec should hold the $ref target path; got {:?}",
            result.imports
        );
        assert!(
            !result.imports.iter().any(|i| i == "$ref"),
            "key name $ref must not be treated as an import module"
        );
    }

    #[test]
    fn extracts_imports_array_values() {
        let source = r#"
            { "imports": ["./a.json", "./b.json"] }
        "#;
        let mut parser = Parser::new();
        let language: tree_sitter::Language = tree_sitter_json::LANGUAGE.into();
        parser.set_language(&language).expect("set json grammar");
        let tree = parser.parse(source, None).expect("parse json");
        let result = extract(source, Path::new("bundle.json"), &tree);
        assert!(result.imports.iter().any(|i| i == "./a.json"));
        assert!(result.imports.iter().any(|i| i == "./b.json"));
        assert_eq!(
            result
                .edges
                .iter()
                .filter(|e| e.kind == cortex_core::EdgeKind::Imports)
                .count(),
            2
        );
    }
}
