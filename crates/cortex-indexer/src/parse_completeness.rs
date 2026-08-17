//! Whole-index parse completeness: this run overlaid on graph File nodes.
//!
//! # Files without a determined language
//!
//! One rule, applied at every call site:
//!
//! 1. **Not a parse target.** Discovery never selected the file
//!    (`Language::from_path` returned `None`: README, `Cargo.toml`, and other
//!    non-source). It is not a completeness row and does not enter the
//!    denominator.
//! 2. **Parse target with unknown language.** A `File` node with empty `lang`,
//!    or `CortexError::UnsupportedLanguage` at parse time. Counted as `Error`
//!    in the `unknown` bucket. Stays in the denominator. Never `Ok`. Never
//!    dropped.
//! 3. **Cache hit (`Ok(None)`).** The file was not re-read this run. Completeness
//!    uses the graph row. If the graph has no row (graph cleared, sled cache
//!    intact), [`cache_hit_parse_record`] counts it as `Unreached` so it cannot
//!    silently leave the denominator while status stays `Known`.

use cortex_core::{
    FileParseRecord, Language, ParseCompleteness, ParseFileOutcome, apply_parse_update,
    compute_parse_completeness, outcome_for_file_language,
};
use std::collections::BTreeMap;
use std::path::Path;

/// Map a parsed file onto a completeness row. Paths are merge keys only.
pub fn file_parse_record(path: &Path, language: Language, has_error: bool) -> FileParseRecord {
    FileParseRecord::new(
        path.display().to_string(),
        language.as_str(),
        outcome_for_file_language(language.as_str(), has_error),
    )
}

/// Selected file that the indexer did not reach (timeout or truncation).
pub fn unreached_parse_record(path: &Path) -> FileParseRecord {
    let language = Language::from_path(path)
        .map(|language| language.as_str().to_string())
        .unwrap_or_default();
    FileParseRecord::new(
        path.display().to_string(),
        language,
        ParseFileOutcome::Unreached,
    )
}

/// Failed parse (unsupported language, IO, or other non-timeout error).
///
/// Unsupported language is rule 2: `Error`, unknown bucket if `from_path` is
/// empty, still in the denominator.
pub fn error_parse_record(path: &Path) -> FileParseRecord {
    let language = Language::from_path(path)
        .map(|language| language.as_str().to_string())
        .unwrap_or_default();
    FileParseRecord::new(
        path.display().to_string(),
        language,
        ParseFileOutcome::Error,
    )
}

/// Cache hit: file not re-parsed. Overlay as `Unreached` so a missing graph
/// row cannot silently leave the denominator; an existing graph row is kept.
pub fn cache_hit_parse_record(path: &Path) -> FileParseRecord {
    unreached_parse_record(path)
}

/// Completeness of the whole index after overlaying this run.
///
/// Graph rows are the current index. Deleted paths are applied **after** those
/// rows load: `apply_parse_update` removes first, then inserts, so passing
/// `deleted` together with `graph_records` on an empty snapshot would no-op the
/// removals and re-insert the deleted files. This-run `Ok`/`Error` replace
/// remaining paths. `Unreached` rows join the denominator only when the path is
/// not already indexed, so truncation/timeout cannot inflate the ratio and
/// incremental runs cannot report completeness over only the files they touched.
pub fn merge_index_parse_completeness(
    graph_records: impl IntoIterator<Item = FileParseRecord>,
    this_run: impl IntoIterator<Item = FileParseRecord>,
    unreached: impl IntoIterator<Item = FileParseRecord>,
    deleted: impl IntoIterator<Item = impl AsRef<str>>,
) -> ParseCompleteness {
    let mut snapshot = BTreeMap::new();
    apply_parse_update(&mut snapshot, graph_records, std::iter::empty::<&str>());
    apply_parse_update(&mut snapshot, std::iter::empty(), deleted);
    apply_parse_update(&mut snapshot, this_run, std::iter::empty::<&str>());
    apply_parse_update(&mut snapshot, unreached, std::iter::empty::<&str>());
    compute_parse_completeness(snapshot.into_values())
}

/// Whole-index completeness after loading existing File rows.
///
/// A failed load is [`ParseCompleteness::Unknown`]: this run must not stand in
/// for the rest of the index. An empty `Ok` snapshot is a first index, not a
/// load failure, and still overlays `this_run`.
pub fn merge_index_parse_completeness_from_graph_load<E>(
    graph_load: Result<Vec<FileParseRecord>, E>,
    this_run: impl IntoIterator<Item = FileParseRecord>,
    unreached: impl IntoIterator<Item = FileParseRecord>,
    deleted: impl IntoIterator<Item = impl AsRef<str>>,
) -> ParseCompleteness {
    match graph_load {
        Ok(records) => merge_index_parse_completeness(records, this_run, unreached, deleted),
        Err(_) => ParseCompleteness::Unknown,
    }
}
