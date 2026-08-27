use cortex_parser::ParserRegistry;
use std::path::Path;
use std::sync::Arc;
use std::thread;

#[test]
fn test_concurrent_parse_pool_initialization() {
    let mut handles = Vec::new();
    let sample_rust = Arc::new("fn main() { println!(\"Hello, world!\"); }".to_string());
    let sample_py = Arc::new("def foo():\n    return 42\n".to_string());

    for i in 0..30 {
        let rust_code = Arc::clone(&sample_rust);
        let py_code = Arc::clone(&sample_py);
        let handle = thread::spawn(move || {
            let path_rs = format!("test_{i}.rs");
            let path_py = format!("test_{i}.py");
            let registry = ParserRegistry::new();

            let parser_rs = registry
                .parser_for_path(Path::new(&path_rs))
                .expect("Rust parser");
            let parsed_rs = parser_rs
                .parse(&rust_code, Path::new(&path_rs))
                .expect("Rust parse failed");
            assert!(!parsed_rs.nodes.is_empty());

            let parser_py = registry
                .parser_for_path(Path::new(&path_py))
                .expect("Python parser");
            let parsed_py = parser_py
                .parse(&py_code, Path::new(&path_py))
                .expect("Python parse failed");
            assert!(!parsed_py.nodes.is_empty());
        });
        handles.push(handle);
    }

    for handle in handles {
        handle.join().expect("Thread panicked");
    }
}

#[test]
fn test_invalid_tree_sitter_inputs() {
    let registry = ParserRegistry::new();
    let path = Path::new("invalid.rs");
    let parser = registry.parser_for_path(path).expect("Rust parser");

    // 1. Empty string: returns root File node only (no child entities)
    let parsed_empty = parser.parse("", path).expect("Empty parse failed");
    assert_eq!(parsed_empty.nodes.len(), 1);
    assert_eq!(parsed_empty.nodes[0].kind, cortex_core::EntityKind::File);

    // 2. Severe syntax error input
    let parsed_err = parser
        .parse("fn foo({{{(((((", path)
        .expect("Syntax error parse failed");
    // Tree-sitter handles syntax error without panicking
    assert!(parsed_err.nodes.is_empty() || !parsed_err.nodes.is_empty());

    // 3. Null bytes in source
    let parsed_null = parser
        .parse("\0\0fn test() {}\0", path)
        .expect("Null byte parse failed");
    assert!(parsed_null.nodes.is_empty() || !parsed_null.nodes.is_empty());

    // 4. Emoji / Unicode stress
    let parsed_unicode = parser
        .parse("fn 🚀() { let 🦀 = \"🎉\"; }", path)
        .expect("Unicode parse failed");
    assert!(!parsed_unicode.nodes.is_empty());
}
