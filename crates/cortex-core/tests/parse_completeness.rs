//! T19: parse completeness is a share of files without parse errors.
//! Unknown is an explicit state, never 1.0, when the denominator is empty.

use cortex_core::{
    FileParseRecord, PARSE_COMPLETENESS_HARD_THRESHOLD, PARSE_COMPLETENESS_SOFT_THRESHOLD,
    ParseCompleteness, ParseCompletenessTrust, ParseFileOutcome, REASON_PARSE_COMPLETENESS,
    REASON_PARSE_COMPLETENESS_UNKNOWN, UNKNOWN_PARSE_LANGUAGE, apply_parse_update,
    classify_parse_completeness, compute_parse_completeness, include_paths_are_repository_scope,
    outcome_for_file_language, parse_completeness_reason,
};
use std::collections::BTreeMap;

fn rec(path: &str, language: &str, outcome: ParseFileOutcome) -> FileParseRecord {
    FileParseRecord::new(path, language, outcome)
}

#[test]
fn all_parsed_files_are_complete_overall_and_by_language() {
    let completeness = compute_parse_completeness([
        rec("a.rs", "rust", ParseFileOutcome::Ok),
        rec("b.rs", "rust", ParseFileOutcome::Ok),
        rec("c.py", "python", ParseFileOutcome::Ok),
    ]);
    match completeness {
        ParseCompleteness::Known {
            ratio,
            files_ok,
            files_in_scope,
            files_with_error,
            files_unreached,
            by_language,
        } => {
            assert_eq!(ratio, 1.0);
            assert_eq!(files_ok, 3);
            assert_eq!(files_in_scope, 3);
            assert_eq!(files_with_error, 0);
            assert_eq!(files_unreached, 0);
            assert_eq!(by_language.len(), 2);
            assert_eq!(by_language[0].language, "python");
            assert_eq!(by_language[0].ratio, 1.0);
            assert_eq!(by_language[1].language, "rust");
            assert_eq!(by_language[1].ratio, 1.0);
        }
        ParseCompleteness::Unknown => panic!("expected known completeness of 1.0"),
    }
}

#[test]
fn broken_file_lowers_completeness_only_in_that_language() {
    let completeness = compute_parse_completeness([
        rec("ok.rs", "rust", ParseFileOutcome::Ok),
        rec("bad.rs", "rust", ParseFileOutcome::Error),
        rec("ok.py", "python", ParseFileOutcome::Ok),
    ]);
    let ParseCompleteness::Known {
        ratio,
        files_ok,
        files_in_scope,
        files_with_error,
        by_language,
        ..
    } = completeness
    else {
        panic!("expected known completeness below 1.0");
    };
    assert_eq!(files_ok, 2);
    assert_eq!(files_in_scope, 3);
    assert_eq!(files_with_error, 1);
    assert_eq!(ratio, 2.0 / 3.0);
    let rust = by_language
        .iter()
        .find(|row| row.language == "rust")
        .expect("rust bucket");
    let python = by_language
        .iter()
        .find(|row| row.language == "python")
        .expect("python bucket");
    assert_eq!(rust.ratio, 0.5);
    assert_eq!(rust.files_with_error, 1);
    assert_eq!(python.ratio, 1.0);
    assert_eq!(python.files_with_error, 0);
}

#[test]
fn empty_selection_is_unknown_not_one() {
    let completeness = compute_parse_completeness(std::iter::empty::<FileParseRecord>());
    assert!(
        completeness.is_unknown(),
        "empty denominator must be unknown, got {completeness:?}"
    );
    assert_eq!(completeness.ratio(), None);
    let json = serde_json::to_value(&completeness).expect("serialize");
    assert_eq!(json["status"], "unknown");
    assert!(json.get("ratio").is_none() || json["ratio"].is_null());
}

#[test]
fn missing_persisted_fields_deserialize_as_unknown() {
    let from_empty = serde_json::from_str::<ParseCompleteness>("{}").expect("default object");
    assert!(from_empty.is_unknown());

    let from_null = serde_json::from_value::<Option<ParseCompleteness>>(serde_json::Value::Null)
        .expect("null option")
        .unwrap_or_default();
    assert!(from_null.is_unknown());
}

#[test]
fn unknown_language_stays_in_the_denominator() {
    let completeness = compute_parse_completeness([
        rec("ok.rs", "rust", ParseFileOutcome::Ok),
        rec("notes.bin", "", ParseFileOutcome::Error),
    ]);
    let ParseCompleteness::Known {
        ratio,
        files_in_scope,
        by_language,
        ..
    } = completeness
    else {
        panic!("expected known completeness, not unknown");
    };
    assert_eq!(files_in_scope, 2);
    assert_eq!(ratio, 0.5);
    assert!(
        by_language
            .iter()
            .any(|row| row.language == UNKNOWN_PARSE_LANGUAGE && row.files_in_scope == 1),
        "unknown language must be a published bucket, got {by_language:?}"
    );
}

#[test]
fn parse_target_without_language_is_error_not_omitted() {
    assert_eq!(
        outcome_for_file_language("", false),
        ParseFileOutcome::Error
    );
    assert_eq!(
        outcome_for_file_language("   ", false),
        ParseFileOutcome::Error
    );
    assert_eq!(
        outcome_for_file_language("rust", true),
        ParseFileOutcome::Error
    );
    assert_eq!(
        outcome_for_file_language("rust", false),
        ParseFileOutcome::Ok
    );
}

#[test]
fn unreached_files_do_not_inflate_completeness() {
    let completeness = compute_parse_completeness([
        rec("a.rs", "rust", ParseFileOutcome::Ok),
        rec("b.rs", "rust", ParseFileOutcome::Ok),
        rec("c.rs", "rust", ParseFileOutcome::Unreached),
    ]);
    let ParseCompleteness::Known {
        ratio,
        files_in_scope,
        files_unreached,
        ..
    } = completeness
    else {
        panic!("expected known completeness");
    };
    assert_eq!(files_in_scope, 3);
    assert_eq!(files_unreached, 1);
    assert_eq!(ratio, 2.0 / 3.0);
}

#[test]
fn incremental_update_keeps_completeness_over_the_whole_index() {
    let mut snapshot = BTreeMap::new();
    apply_parse_update(
        &mut snapshot,
        [
            rec("a.rs", "rust", ParseFileOutcome::Ok),
            rec("b.rs", "rust", ParseFileOutcome::Ok),
            rec("c.rs", "rust", ParseFileOutcome::Ok),
            rec("bad.py", "python", ParseFileOutcome::Error),
        ],
        std::iter::empty::<&str>(),
    );
    let after_full = compute_parse_completeness(snapshot.values().cloned());
    assert_eq!(after_full.ratio(), Some(0.75));

    apply_parse_update(
        &mut snapshot,
        [
            rec("a.rs", "rust", ParseFileOutcome::Ok),
            rec("b.rs", "rust", ParseFileOutcome::Ok),
        ],
        std::iter::empty::<&str>(),
    );
    let after_incremental = compute_parse_completeness(snapshot.values().cloned());
    assert_eq!(
        after_incremental.ratio(),
        Some(0.75),
        "incremental parse of two good files must not report 1.0 over those two files"
    );
    match after_incremental {
        ParseCompleteness::Known {
            files_in_scope,
            by_language,
            ..
        } => {
            assert_eq!(files_in_scope, 4);
            assert!(
                by_language
                    .iter()
                    .any(|row| row.language == "python" && row.files_with_error == 1)
            );
        }
        ParseCompleteness::Unknown => panic!("whole-index completeness must stay known"),
    }
}

#[test]
fn unreached_does_not_replace_an_already_indexed_file() {
    let mut snapshot = BTreeMap::new();
    apply_parse_update(
        &mut snapshot,
        [rec("a.rs", "rust", ParseFileOutcome::Ok)],
        std::iter::empty::<&str>(),
    );
    apply_parse_update(
        &mut snapshot,
        [rec("a.rs", "rust", ParseFileOutcome::Unreached)],
        std::iter::empty::<&str>(),
    );
    assert_eq!(
        compute_parse_completeness(snapshot.values().cloned()).ratio(),
        Some(1.0)
    );
}

#[test]
fn published_summary_has_no_file_paths() {
    let completeness = compute_parse_completeness([rec(
        "/secret/repo/src/lib.rs",
        "rust",
        ParseFileOutcome::Error,
    )]);
    let json = serde_json::to_string(&completeness).expect("serialize");
    assert!(
        !json.contains("/secret"),
        "parse completeness JSON must not include file paths: {json}"
    );
    assert!(!json.contains("lib.rs"));
}

#[test]
fn empty_or_repo_root_include_paths_are_repository_scope() {
    assert!(include_paths_are_repository_scope("/repo", &[]));
    assert!(include_paths_are_repository_scope(
        "/repo",
        &["/repo".to_string()]
    ));
    assert!(include_paths_are_repository_scope(
        "/repo/",
        &["/repo".to_string()]
    ));
    assert!(!include_paths_are_repository_scope(
        "/repo",
        &["crates/wmg-cp".to_string()]
    ));
}

fn known_parse(
    files_ok: usize,
    files_in_scope: usize,
    files_with_error: usize,
) -> ParseCompleteness {
    ParseCompleteness::Known {
        ratio: files_ok as f64 / files_in_scope as f64,
        files_ok,
        files_in_scope,
        files_with_error,
        files_unreached: 0,
        by_language: Vec::new(),
    }
}

#[test]
fn twag_concept_scope_is_limited_not_allowed() {
    // Live TWAG File rows under concept/: 613/812 ≈ 0.7549, between 0.70 and 0.85.
    let ratio = 613.0 / 812.0;
    assert!(ratio < PARSE_COMPLETENESS_SOFT_THRESHOLD);
    assert!(ratio >= PARSE_COMPLETENESS_HARD_THRESHOLD);
    let completeness = known_parse(613, 812, 199);
    assert_eq!(
        classify_parse_completeness(&completeness),
        ParseCompletenessTrust::Limited
    );
    assert_eq!(
        parse_completeness_reason(&completeness),
        Some(REASON_PARSE_COMPLETENESS)
    );
}

#[test]
fn twag_crates_scope_stays_allowed() {
    let completeness = known_parse(1, 1, 0);
    assert_eq!(
        classify_parse_completeness(&completeness),
        ParseCompletenessTrust::Allowed
    );
    assert_eq!(parse_completeness_reason(&completeness), None);
}

#[test]
fn unknown_parse_completeness_is_limited_not_allowed() {
    assert_eq!(
        classify_parse_completeness(&ParseCompleteness::Unknown),
        ParseCompletenessTrust::Limited
    );
    assert_eq!(
        parse_completeness_reason(&ParseCompleteness::Unknown),
        Some(REASON_PARSE_COMPLETENESS_UNKNOWN)
    );
}

#[test]
fn ratio_below_hard_threshold_is_refused() {
    // Live TWAG C++ catalog 23/37 ≈ 0.6216.
    assert!(23.0 / 37.0 < PARSE_COMPLETENESS_HARD_THRESHOLD);
    let completeness = known_parse(23, 37, 14);
    assert_eq!(
        classify_parse_completeness(&completeness),
        ParseCompletenessTrust::Refused
    );
    assert_eq!(
        parse_completeness_reason(&completeness),
        Some(REASON_PARSE_COMPLETENESS)
    );
}
