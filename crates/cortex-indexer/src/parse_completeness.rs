//! Whole-index parse completeness: this run overlaid on graph File nodes.

use cortex_core::{
    FileParseRecord, Language, ParseCompleteness, ParseFileOutcome, apply_parse_update,
    compute_parse_completeness,
};
use std::collections::BTreeMap;
use std::path::Path;

/// Map a parsed file onto a completeness row. Paths are merge keys only.
pub fn file_parse_record(path: &Path, language: Language, has_error: bool) -> FileParseRecord {
    FileParseRecord::new(
        path.display().to_string(),
        language.as_str(),
        if has_error {
            ParseFileOutcome::Error
        } else {
            ParseFileOutcome::Ok
        },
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

/// Completeness of the whole index after overlaying this run.
///
/// Graph rows are the current index. This-run `Ok`/`Error` replace those paths.
/// `Unreached` rows join the denominator only when the path is not already indexed,
/// so truncation/timeout cannot inflate the ratio and incremental runs cannot
/// report completeness over only the files they touched.
pub fn merge_index_parse_completeness(
    graph_records: impl IntoIterator<Item = FileParseRecord>,
    this_run: impl IntoIterator<Item = FileParseRecord>,
    unreached: impl IntoIterator<Item = FileParseRecord>,
    deleted: impl IntoIterator<Item = impl AsRef<str>>,
) -> ParseCompleteness {
    let mut snapshot = BTreeMap::new();
    apply_parse_update(&mut snapshot, graph_records, deleted);
    apply_parse_update(&mut snapshot, this_run, std::iter::empty::<&str>());
    apply_parse_update(&mut snapshot, unreached, std::iter::empty::<&str>());
    compute_parse_completeness(snapshot.into_values())
}
