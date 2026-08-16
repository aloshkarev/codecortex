//! T19: map real tree-sitter parse outcomes onto parse completeness.

use cortex_core::{
    FileParseRecord, ParseCompleteness, ParseFileOutcome, compute_parse_completeness,
};
use cortex_indexer::{file_parse_record, merge_index_parse_completeness, unreached_parse_record};
use cortex_parser::ParserRegistry;
use std::fs;
use std::path::Path;
use tempfile::TempDir;

fn rec(path: &str, language: &str, outcome: ParseFileOutcome) -> FileParseRecord {
    FileParseRecord::new(path, language, outcome)
}

fn parse_repo(root: &Path) -> Vec<FileParseRecord> {
    let registry = ParserRegistry::new();
    let mut records = Vec::new();
    for entry in fs::read_dir(root).expect("read dir") {
        let path = entry.expect("entry").path();
        if !path.is_file() {
            continue;
        }
        let Some(language) = cortex_core::Language::from_path(&path) else {
            continue;
        };
        let source = fs::read_to_string(&path).expect("read source");
        let parser = registry
            .parser_for_path_with_source(&path, Some(&source))
            .expect("parser");
        let parsed = parser.parse(&source, &path).expect("parse");
        records.push(file_parse_record(&path, language, parsed.has_error));
    }
    records
}

#[test]
fn all_valid_files_in_a_repository_are_complete() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("a.rs"), "fn a() {}\n").unwrap();
    fs::write(dir.path().join("b.rs"), "pub fn b() { a(); }\n").unwrap();
    fs::write(dir.path().join("c.py"), "def c():\n    return 1\n").unwrap();

    let completeness = compute_parse_completeness(parse_repo(dir.path()));
    match completeness {
        ParseCompleteness::Known {
            ratio,
            files_in_scope,
            by_language,
            ..
        } => {
            assert_eq!(files_in_scope, 3);
            assert_eq!(ratio, 1.0);
            assert!(by_language.iter().all(|row| row.ratio == 1.0));
        }
        ParseCompleteness::Unknown => panic!("populated repo must not be unknown"),
    }
}

#[test]
fn broken_file_lowers_completeness_in_that_language() {
    let dir = TempDir::new().unwrap();
    fs::write(dir.path().join("ok.rs"), "fn ok() {}\n").unwrap();
    fs::write(dir.path().join("bad.rs"), "fn broken({{{(((((\n").unwrap();
    fs::write(dir.path().join("ok.py"), "def ok():\n    return 1\n").unwrap();

    let records = parse_repo(dir.path());
    assert!(
        records
            .iter()
            .any(|r| r.path.ends_with("bad.rs") && r.outcome == ParseFileOutcome::Error),
        "tree-sitter must flag the broken Rust file, got {records:?}"
    );

    let completeness = compute_parse_completeness(records);
    let ParseCompleteness::Known {
        ratio, by_language, ..
    } = completeness
    else {
        panic!("expected known completeness below 1.0");
    };
    assert!(ratio < 1.0);
    let rust = by_language
        .iter()
        .find(|row| row.language == "rust")
        .expect("rust");
    let python = by_language
        .iter()
        .find(|row| row.language == "python")
        .expect("python");
    assert!(rust.ratio < 1.0);
    assert_eq!(rust.files_with_error, 1);
    assert_eq!(python.ratio, 1.0);
}

#[test]
fn empty_repository_selection_is_unknown() {
    let dir = TempDir::new().unwrap();
    let completeness = compute_parse_completeness(parse_repo(dir.path()));
    assert!(completeness.is_unknown());
}

#[test]
fn incremental_merge_keeps_completeness_over_the_whole_index() {
    let graph = vec![
        rec("a.rs", "rust", ParseFileOutcome::Ok),
        rec("b.rs", "rust", ParseFileOutcome::Ok),
        rec("c.rs", "rust", ParseFileOutcome::Ok),
        rec("bad.py", "python", ParseFileOutcome::Error),
    ];
    let this_run = vec![
        rec("a.rs", "rust", ParseFileOutcome::Ok),
        rec("b.rs", "rust", ParseFileOutcome::Ok),
    ];
    let completeness =
        merge_index_parse_completeness(graph, this_run, Vec::new(), Vec::<String>::new());
    assert_eq!(completeness.ratio(), Some(0.75));
    match completeness {
        ParseCompleteness::Known { files_in_scope, .. } => assert_eq!(files_in_scope, 4),
        ParseCompleteness::Unknown => panic!("whole index must stay known"),
    }
}

#[test]
fn truncated_unreached_files_stay_in_the_denominator() {
    let graph = vec![rec("a.rs", "rust", ParseFileOutcome::Ok)];
    let this_run = vec![rec("a.rs", "rust", ParseFileOutcome::Ok)];
    let unreached = vec![unreached_parse_record(Path::new("skipped.rs"))];
    let completeness =
        merge_index_parse_completeness(graph, this_run, unreached, Vec::<String>::new());
    assert_eq!(completeness.ratio(), Some(0.5));
}
