//! T19: map real tree-sitter parse outcomes onto parse completeness.

use cortex_core::{
    FileParseRecord, ParseCompleteness, ParseFileOutcome, compute_parse_completeness,
};
use cortex_indexer::{
    cache_hit_parse_record, file_parse_record, merge_index_parse_completeness,
    merge_index_parse_completeness_from_graph_load, unreached_parse_record,
};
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

/// Deleted paths must drop graph rows even when the snapshot starts empty
/// (timeout skipped graph tombstones, so `graph_records` still contains them).
#[test]
fn deleted_paths_are_removed_after_graph_rows_load() {
    let graph = vec![
        rec("keep.rs", "rust", ParseFileOutcome::Ok),
        rec("gone.rs", "rust", ParseFileOutcome::Error),
    ];
    let this_run = vec![rec("keep.rs", "rust", ParseFileOutcome::Ok)];
    let completeness =
        merge_index_parse_completeness(graph, this_run, Vec::new(), vec!["gone.rs".to_string()]);
    assert_eq!(
        completeness.ratio(),
        Some(1.0),
        "deleted gone.rs must leave keep.rs as the whole index, got {completeness:?}"
    );
    match completeness {
        ParseCompleteness::Known { files_in_scope, .. } => assert_eq!(files_in_scope, 1),
        ParseCompleteness::Unknown => panic!("remaining indexed file must stay known"),
    }
}

#[test]
fn cache_hit_missing_from_graph_stays_in_the_denominator() {
    let completeness = merge_index_parse_completeness(
        Vec::new(),
        vec![cache_hit_parse_record(Path::new("cached.rs"))],
        Vec::new(),
        Vec::<String>::new(),
    );
    match completeness {
        ParseCompleteness::Known {
            files_in_scope,
            files_unreached,
            ratio,
            ..
        } => {
            assert_eq!(files_in_scope, 1);
            assert_eq!(files_unreached, 1);
            assert_eq!(ratio, 0.0);
        }
        ParseCompleteness::Unknown => {
            panic!("cache hit with empty graph must not silently leave the denominator")
        }
    }
}

#[test]
fn graph_row_load_error_is_unknown_not_this_run_ratio() {
    let this_run = vec![
        rec("a.rs", "rust", ParseFileOutcome::Ok),
        rec("b.rs", "rust", ParseFileOutcome::Ok),
        rec("c.rs", "rust", ParseFileOutcome::Ok),
        rec("d.rs", "rust", ParseFileOutcome::Ok),
        rec("e.rs", "rust", ParseFileOutcome::Ok),
    ];
    let completeness = merge_index_parse_completeness_from_graph_load(
        Err("failed to load file parse records"),
        this_run,
        Vec::new(),
        Vec::<String>::new(),
    );
    assert!(
        completeness.is_unknown(),
        "load failure must not publish this-run 5/5 as whole-index completeness, got {completeness:?}"
    );
}

#[test]
fn graph_row_load_ok_empty_still_overlays_this_run() {
    let this_run = vec![rec("a.rs", "rust", ParseFileOutcome::Ok)];
    let completeness = merge_index_parse_completeness_from_graph_load(
        Ok::<Vec<FileParseRecord>, &str>(Vec::new()),
        this_run,
        Vec::new(),
        Vec::<String>::new(),
    );
    assert_eq!(completeness.ratio(), Some(1.0));
}

#[test]
fn indexer_load_failure_does_not_feed_empty_graph_into_merge() {
    let src = include_str!("../src/indexer.rs");
    assert!(
        src.contains("merge_index_parse_completeness_from_graph_load"),
        "indexer must use merge_index_parse_completeness_from_graph_load so a load error cannot become Vec::new() + this-run 1.0"
    );
    let after = src
        .split("failed to load file parse records for completeness")
        .nth(1)
        .expect("indexer must log load failure for completeness");
    let window: String = after.chars().take(500).collect();
    assert!(
        !window.contains("Vec::new()"),
        "load-error arm must not substitute an empty graph snapshot: {window}"
    );
}

#[test]
fn cache_hit_does_not_replace_an_indexed_graph_row() {
    let graph = vec![rec("cached.rs", "rust", ParseFileOutcome::Ok)];
    let this_run = vec![cache_hit_parse_record(Path::new("cached.rs"))];
    let completeness =
        merge_index_parse_completeness(graph, this_run, Vec::new(), Vec::<String>::new());
    assert_eq!(completeness.ratio(), Some(1.0));
    match completeness {
        ParseCompleteness::Known { files_in_scope, .. } => assert_eq!(files_in_scope, 1),
        ParseCompleteness::Unknown => panic!("graph row must stay known"),
    }
}
