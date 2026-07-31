use cortex_analyzer::clones::{
    find_clone_pairs, minhash_signature, tokenize_body, FunctionBody,
};
use cortex_analyzer::code_smells::{SmellConfig, SmellDetector};
use cortex_analyzer::smells::{
    detect_alternative_classes, detect_comments, detect_data_classes, detect_data_clumps,
    detect_dead_code, detect_divergent_change, detect_duplicate_code, detect_large_classes,
    detect_lazy_classes, detect_long_functions, detect_long_parameter_lists,
    detect_parallel_inheritance, detect_primitive_obsession, detect_refused_bequest,
    detect_shotgun_surgery, detect_speculative_generality, detect_switch_statements,
    detect_temporary_fields,
};

#[test]
fn test_find_clone_pairs_empty_and_short_inputs() {
    // Empty list
    let pairs = find_clone_pairs(&[], 3, 0.8);
    assert!(pairs.is_empty());

    // Below min_tokens
    let short_body = FunctionBody {
        id: "short".into(),
        path: "short.rs".into(),
        tokens: vec!["fn".into(), "a".into()],
    };
    let pairs = find_clone_pairs(&[short_body], 3, 0.8);
    assert!(pairs.is_empty());
}

#[test]
fn test_find_clone_pairs_extreme_thresholds() {
    let tokens = tokenize_body("fn test_func() { let val = 42; return val + 1; }");
    let bodies = vec![
        FunctionBody {
            id: "f1".into(),
            path: "f1.rs".into(),
            tokens: tokens.clone(),
        },
        FunctionBody {
            id: "f2".into(),
            path: "f2.rs".into(),
            tokens,
        },
    ];

    // Threshold = 0.0
    let pairs_zero = find_clone_pairs(&bodies, 3, 0.0);
    assert_eq!(pairs_zero.len(), 1);

    // Threshold > 1.0 (impossible match)
    let pairs_high = find_clone_pairs(&bodies, 3, 1.5);
    assert!(pairs_high.is_empty());
}

#[test]
fn test_minhash_signature_empty_tokens() {
    let sig = minhash_signature(&[]);
    assert!(sig.is_none());
}

#[test]
fn test_smell_detectors_missing_class_keys() {
    let config = SmellConfig::default();
    let malformed_inputs = [
        "struct { fn foo() {} }",
        "class { field1; method1(); }",
        "impl { fn test() {} }",
        "struct Foo {\n fn bar() {\n struct Inner {\n }\n",
        "class Outer {\n class Inner {\n method();\n }\n",
        "struct MissingBrace\n fn orphan_method() {}",
        "class NoBody;",
        "pub struct {\n  a: i32\n}",
    ];

    for input in malformed_inputs {
        let _ = detect_divergent_change(input, "test.rs", &config);
        let _ = detect_lazy_classes(input, "test.rs", &config);
        let _ = detect_alternative_classes(input, "test.rs", &config);
        let _ = detect_large_classes(input, "test.rs", &config);
        let _ = detect_parallel_inheritance(input, "test.rs", &config);
    }
}

#[test]
fn test_smell_detectors_missing_colon_delimiters() {
    let config = SmellConfig::default();
    let no_colon_inputs = [
        "struct FieldNoColon {\n  pub name String\n  age u32\n}",
        "class JavaField {\n  private String name;\n  int age;\n}",
        "struct ColonsEverywhere {\n  :\n  :::\n  :value\n  key:\n  a : b : c\n}",
        "fn no_colon_params(a i32, b String) -> bool {}",
        "pub struct Mixed {\n  valid: String,\n  invalid_no_colon u32\n}",
    ];

    for input in no_colon_inputs {
        let _ = detect_large_classes(input, "test.rs", &config);
        let _ = detect_alternative_classes(input, "test.rs", &config);
        let _ = detect_data_classes(input, "test.rs", &config);
        let _ = detect_temporary_fields(input, "test.rs", &config);
        let _ = detect_primitive_obsession(input, "test.rs", &config);
        let _ = detect_refused_bequest(input, "test.rs", &config);
    }
}

#[test]
fn test_smell_detectors_malformed_inputs() {
    let config = SmellConfig::default();
    let malformed_inputs = [
        "",
        "   \n\t\r\n   ",
        "::{{}}::;;;::((()))",
        "fn (((((((((",
        "struct struct class class impl impl fn fn",
        "🦀 🚀 👾 ⚡ 🎯",
        "struct 🦀 { 🚀: i32, ⚡: String }",
        "fn func_with_unclosed_string() { let s = \"hello; }",
        "match x { => => => }",
        "// comment only\n/* block comment */",
    ];

    for input in malformed_inputs {
        let _ = detect_divergent_change(input, "test.rs", &config);
        let _ = detect_lazy_classes(input, "test.rs", &config);
        let _ = detect_alternative_classes(input, "test.rs", &config);
        let _ = detect_large_classes(input, "test.rs", &config);
        let _ = detect_long_functions(input, "test.rs", &config);
        let _ = detect_long_parameter_lists(input, "test.rs", &config);
        let _ = detect_data_clumps(input, "test.rs", &config);
        let _ = detect_switch_statements(input, "test.rs", &config);
        let _ = detect_comments(input, "test.rs", &config);
        let _ = detect_dead_code(input, "test.rs", &config);
        let _ = detect_duplicate_code(input, "test.rs", &config);
        let _ = detect_speculative_generality(input, "test.rs", &config);
        let _ = detect_shotgun_surgery(input, "test.rs", &config);
    }
}

#[test]
fn test_smell_detector_wrapper_stress() {
    let detector = SmellDetector::new();
    let stress_sources = [
        "",
        "fn () {}",
        "struct S { a: int, b: int, c: int, d: int, e: int, f: int }",
        "class C {\n  def m1(self, a, b, c, d, e, f, g):\n    pass\n}",
        "pub fn long_chain() { a().b().c().d().e().f().g().h(); }",
        "// test \n// test \n// test",
        "match a { 1 => 1, 2 => 2, 3 => 3, 4 => 4, 5 => 5, 6 => 6, 7 => 7, 8 => 8 }",
    ];

    for src in stress_sources {
        let smells = detector.detect(src, "stress.rs");
        // Ensure result vector is valid (not panicked)
        let _ = smells.len();
    }
}

