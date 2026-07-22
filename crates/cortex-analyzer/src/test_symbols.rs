//! Shared predicates for recognizing test functions across analyze surfaces.
//!
//! Used by dead_code exclusion, find_tests, entry_points, and smell heuristics
//! so Rust `is_test`, GTest paths, and name prefixes stay consistent.

/// Cypher fragment (boolean expr) for "this Function|Method looks like a test".
/// Bind the symbol alias as `f` (or pass alias into [`cypher_is_test_alias`]).
pub fn cypher_is_test() -> &'static str {
    cypher_is_test_alias("f")
}

/// Same as [`cypher_is_test`] with a custom node alias.
pub fn cypher_is_test_alias(alias: &str) -> &'static str {
    // Static strings for common aliases to avoid format! in hot query builders.
    match alias {
        "f" => {
            "(coalesce(f.is_test, '') = 'true' \
             OR f.name STARTS WITH 'test_' \
             OR f.name STARTS WITH 'it_' \
             OR f.name STARTS WITH 'should_' \
             OR f.name STARTS WITH 'TEST_' \
             OR f.name STARTS WITH 'TEST_F' \
             OR f.name STARTS WITH 'TEST_P' \
             OR coalesce(f.annotations, '') CONTAINS 'test' \
             OR coalesce(f.annotations, '') CONTAINS 'Test' \
             OR coalesce(f.annotations, '') CONTAINS '@test' \
             OR coalesce(f.path, '') CONTAINS '/tests/' \
             OR coalesce(f.path, '') CONTAINS '/test/' \
             OR coalesce(f.path, '') ENDS WITH '_test.rs' \
             OR coalesce(f.path, '') ENDS WITH '_test.cc' \
             OR coalesce(f.path, '') ENDS WITH '_test.cpp' \
             OR coalesce(f.path, '') ENDS WITH '_test.c' \
             OR coalesce(f.path, '') ENDS WITH '_tests.c' \
             OR coalesce(f.path, '') ENDS WITH '_tests.cc' \
             OR coalesce(f.path, '') ENDS WITH '_spec.c' \
             OR coalesce(f.path, '') ENDS WITH 'test.c' \
             OR coalesce(f.path, '') CONTAINS '/test_' \
             OR f.name STARTS WITH 'check_' \
             OR f.name STARTS WITH 'unity_' \
             OR f.name STARTS WITH 'cmocka_')"
        }
        "test" => {
            "(coalesce(test.is_test, '') = 'true' \
             OR test.name STARTS WITH 'test_' \
             OR test.name STARTS WITH 'it_' \
             OR test.name STARTS WITH 'should_' \
             OR test.name STARTS WITH 'TEST_' \
             OR test.name STARTS WITH 'TEST_F' \
             OR test.name STARTS WITH 'TEST_P' \
             OR coalesce(test.annotations, '') CONTAINS 'test' \
             OR coalesce(test.annotations, '') CONTAINS 'Test' \
             OR coalesce(test.annotations, '') CONTAINS '@test' \
             OR coalesce(test.path, '') CONTAINS '/tests/' \
             OR coalesce(test.path, '') CONTAINS '/test/' \
             OR coalesce(test.path, '') ENDS WITH '_test.rs' \
             OR coalesce(test.path, '') ENDS WITH '_test.cc' \
             OR coalesce(test.path, '') ENDS WITH '_test.cpp' \
             OR coalesce(test.path, '') ENDS WITH '_test.c' \
             OR coalesce(test.path, '') ENDS WITH '_tests.c' \
             OR coalesce(test.path, '') ENDS WITH '_tests.cc' \
             OR coalesce(test.path, '') ENDS WITH '_spec.c' \
             OR coalesce(test.path, '') ENDS WITH 'test.c' \
             OR test.name STARTS WITH 'check_' \
             OR test.name STARTS WITH 'unity_' \
             OR test.name STARTS WITH 'cmocka_')"
        }
        "n" => {
            "(coalesce(n.is_test, '') = 'true' \
             OR n.name STARTS WITH 'test_' \
             OR n.name STARTS WITH 'it_' \
             OR n.name STARTS WITH 'should_' \
             OR n.name STARTS WITH 'TEST_' \
             OR n.name STARTS WITH 'TEST_F' \
             OR n.name STARTS WITH 'TEST_P' \
             OR coalesce(n.annotations, '') CONTAINS 'test' \
             OR coalesce(n.annotations, '') CONTAINS 'Test' \
             OR coalesce(n.annotations, '') CONTAINS '@test' \
             OR coalesce(n.path, '') CONTAINS '/tests/' \
             OR coalesce(n.path, '') CONTAINS '/test/' \
             OR coalesce(n.path, '') ENDS WITH '_test.rs' \
             OR coalesce(n.path, '') ENDS WITH '_test.cc' \
             OR coalesce(n.path, '') ENDS WITH '_test.cpp' \
             OR coalesce(n.path, '') ENDS WITH '_test.c' \
             OR coalesce(n.path, '') ENDS WITH '_tests.c' \
             OR coalesce(n.path, '') ENDS WITH '_spec.c' \
             OR coalesce(n.path, '') ENDS WITH 'test.c' \
             OR n.name STARTS WITH 'check_' \
             OR n.name STARTS WITH 'unity_' \
             OR n.name STARTS WITH 'cmocka_')"
        }
        _ => cypher_is_test_alias("f"),
    }
}

/// Cypher: treat C/C++ header prototypes as non-primary callables for dead_code/complexity.
pub fn cypher_is_prototype_alias(alias: &str) -> &'static str {
    match alias {
        "f" => "coalesce(f.is_prototype, '') = 'true'",
        "n" => "coalesce(n.is_prototype, '') = 'true'",
        "test" => "coalesce(test.is_prototype, '') = 'true'",
        _ => "coalesce(f.is_prototype, '') = 'true'",
    }
}

/// Path/name heuristic for source smells (no graph props).
pub fn is_test_path_or_name(file_path: &str, symbol_name: &str) -> bool {
    let path = file_path.replace('\\', "/");
    if path.contains("/tests/")
        || path.contains("/test/")
        || path.starts_with("tests/")
        || path.starts_with("test/")
        || path.ends_with("_test.rs")
        || path.ends_with("_test.c")
        || path.ends_with("_test.cc")
        || path.ends_with("_test.cpp")
        || path.ends_with("_tests.rs")
        || path.ends_with("_tests.c")
        || path.ends_with("_tests.cc")
        || path.ends_with("_spec.c")
        || path.ends_with("/test.c")
        || path.ends_with("test.c")
        || path.contains("/test_")
    {
        return true;
    }
    symbol_name.starts_with("test_")
        || symbol_name.starts_with("TEST_")
        || symbol_name.starts_with("TEST_F")
        || symbol_name.starts_with("TEST_P")
        || symbol_name.starts_with("check_")
        || symbol_name.starts_with("unity_")
        || symbol_name.starts_with("cmocka_")
        || symbol_name.ends_with("_test")
        || (symbol_name.contains("test_") && symbol_name.contains("_enum_variants"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn path_heuristics_cover_c_cpp_test_files() {
        assert!(is_test_path_or_name("src/foo_test.cc", "suite"));
        assert!(is_test_path_or_name("src/foo_test.cpp", "suite"));
        assert!(is_test_path_or_name("src/foo_test.c", "suite"));
        assert!(is_test_path_or_name("crate/src/lib.rs", "test_foo"));
        assert!(!is_test_path_or_name("src/widget.cpp", "run"));
    }

    #[test]
    fn cypher_fragments_nonempty() {
        assert!(cypher_is_test().contains("is_test"));
        assert!(cypher_is_prototype_alias("f").contains("is_prototype"));
    }
}
