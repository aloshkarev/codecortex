//! Ruby language parser using Tree-sitter queries

use super::common::{
    CallCaptures, DefCaptures, ImportCaptures, InheritCaptures, entity_id, extract_all,
};
use crate::parser_impl::ParseResult;
use cortex_core::{EdgeKind, EntityKind, Language};
use std::collections::HashMap;
use std::path::Path;
use tree_sitter::{Node, Query, Tree};

const DEF_QUERY: &str = r#"
(class
  name: (constant) @name) @class_entity

(module
  name: (constant) @name) @module_entity

(method
  name: (identifier) @name) @func_entity

(singleton_method
  name: (identifier) @name) @method_entity
"#;

const CALL_QUERY: &str = r#"
(call
  method: (identifier) @call)
"#;

const IMPORT_QUERY: &str = r#"
(call
  method: (identifier) @method
  arguments: (argument_list
    (string) @module))
"#;

const INHERIT_QUERY: &str = r#"
(class
  name: (constant) @child
  superclass: (superclass
    (constant) @parent))
"#;

pub fn extract(source: &str, path: &Path, tree: &tree_sitter::Tree) -> ParseResult {
    let lang: tree_sitter::Language = tree_sitter_ruby::LANGUAGE.into();

    let def_q = Query::new(&lang, DEF_QUERY).expect("ruby def query");
    let call_q = Query::new(&lang, CALL_QUERY).expect("ruby call query");
    let import_q = Query::new(&lang, IMPORT_QUERY).expect("ruby import query");
    let inherit_q = Query::new(&lang, INHERIT_QUERY).ok();

    let def_sets = vec![
        DefCaptures {
            entity: def_q.capture_index_for_name("class_entity").unwrap_or(0),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Class,
        },
        DefCaptures {
            entity: def_q
                .capture_index_for_name("module_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Module,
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
                .capture_index_for_name("func_entity")
                .unwrap_or(u32::MAX),
            name: def_q.capture_index_for_name("name").unwrap_or(1),
            kind: EntityKind::Function,
        },
    ];

    let mut result = extract_all(
        source,
        path,
        Language::Ruby,
        tree,
        &def_q,
        &def_sets,
        &call_q,
        &CallCaptures {
            call: call_q.capture_index_for_name("call").unwrap_or(0),
        },
        &import_q,
        &ImportCaptures {
            module: import_q.capture_index_for_name("module").unwrap_or(0),
            method_filter: Some((
                import_q
                    .capture_index_for_name("method")
                    .unwrap_or(u32::MAX),
                &["require", "require_relative", "load", "autoload"],
            )),
        },
        inherit_q.as_ref(),
        inherit_q
            .as_ref()
            .map(|q| InheritCaptures {
                child: q.capture_index_for_name("child").unwrap_or(0),
                parent: q.capture_index_for_name("parent").unwrap_or(1),
                edge_kind: EdgeKind::Inherits,
            })
            .as_ref(),
        None,
        None,
        None,
        None,
    );
    promote_nested_ruby_methods(source, path, tree, &mut result);
    result
}

fn ancestor_is_class_or_module(mut node: Node<'_>) -> bool {
    while let Some(parent) = node.parent() {
        if parent.kind() == "class" || parent.kind() == "module" {
            return true;
        }
        node = parent;
    }
    false
}

/// Tree-sitter Ruby cannot nest `(class (method …))` in the def query; promote
/// in-class / in-module `def` nodes to Method after extract.
fn promote_nested_ruby_methods(source: &str, path: &Path, tree: &Tree, result: &mut ParseResult) {
    let src = source.as_bytes();
    let mut remap: HashMap<String, String> = HashMap::new();
    fn walk(
        node: Node<'_>,
        src: &[u8],
        path: &Path,
        result: &mut ParseResult,
        remap: &mut HashMap<String, String>,
    ) {
        if node.kind() == "method" && ancestor_is_class_or_module(node) {
            let line = node.start_position().row as u32 + 1;
            let name = node
                .child_by_field_name("name")
                .map(|n| super::common::node_text(n, src).trim().to_string())
                .unwrap_or_default();
            if !name.is_empty() {
                if let Some(n) = result
                    .nodes
                    .iter_mut()
                    .find(|n| n.name == name && n.line_number == Some(line))
                {
                    if n.kind == EntityKind::Function {
                        let new_id = entity_id(&EntityKind::Method, path, &name, line);
                        remap.insert(n.id.clone(), new_id.clone());
                        n.id = new_id;
                        n.kind = EntityKind::Method;
                    }
                }
            }
        }
        let mut cursor = node.walk();
        for child in node.children(&mut cursor) {
            walk(child, src, path, result, remap);
        }
    }
    walk(tree.root_node(), src, path, result, &mut remap);
    if remap.is_empty() {
        return;
    }
    for edge in result.edges.iter_mut() {
        if let Some(new_id) = remap.get(&edge.from) {
            edge.from = new_id.clone();
        }
        if let Some(new_id) = remap.get(&edge.to) {
            edge.to = new_id.clone();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tree_sitter::Parser;

    fn parse_ruby(source: &str) -> tree_sitter::Tree {
        let mut parser = Parser::new();
        parser
            .set_language(&tree_sitter_ruby::LANGUAGE.into())
            .unwrap();
        parser.parse(source, None).unwrap()
    }

    #[test]
    fn test_parse_simple_class() {
        let source = r#"
            class HelloWorld
              def main(args)
                puts "Hello, World!"
              end
            end
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("hello_world.rb");
        let result = extract(source, path, &tree);

        assert!(!result.nodes.is_empty());
        assert!(result.nodes.iter().any(|n| n.name == "HelloWorld"));
    }

    #[test]
    fn test_parse_module() {
        let source = r#"
            module MyModule
              class MyClass
              end
            end
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("my_module.rb");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "MyModule" && n.kind == EntityKind::Module)
        );
    }

    #[test]
    fn test_parse_class_method_is_method_kind() {
        let source = r#"
            class User
              def greet(name)
                "Hello"
              end
            end
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("user.rb");
        let result = extract(source, path, &tree);
        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "greet" && n.kind == EntityKind::Method),
            "in-class Ruby methods must be Method; nodes={:?}",
            result.nodes
        );
    }

    #[test]
    fn test_parse_standalone_method() {
        let source = r#"
            def greet(name)
              "Hello, #{name}"
            end
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("greet.rb");
        let result = extract(source, path, &tree);

        assert!(
            result
                .nodes
                .iter()
                .any(|n| n.name == "greet" && n.kind == EntityKind::Function)
        );
    }

    #[test]
    fn test_require_import_detected() {
        let source = r#"
            require "json"
            require_relative "helper"
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("app.rb");
        let result = extract(source, path, &tree);
        assert!(result.imports.contains(&"json".to_string()));
        assert!(result.imports.contains(&"helper".to_string()));
    }

    #[test]
    fn test_non_require_calls_not_imported() {
        let source = r#"
            puts "hello"
            print "world"
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("app.rb");
        let result = extract(source, path, &tree);
        assert!(
            result.imports.is_empty(),
            "puts/print should not produce import edges; got: {:?}",
            result.imports
        );
    }

    #[test]
    fn test_parse_inheritance() {
        let source = r#"
            class Child < Parent
            end
        "#;
        let tree = parse_ruby(source);
        let path = Path::new("child.rb");
        let result = extract(source, path, &tree);

        assert!(result.nodes.iter().any(|n| n.name == "Child"));
        assert!(
            result
                .edges
                .iter()
                .any(|e| matches!(e.kind, EdgeKind::Inherits))
        );
    }
}
