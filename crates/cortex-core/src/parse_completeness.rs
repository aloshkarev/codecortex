//! Parse completeness: share of in-scope files without parse errors.
//!
//! Completeness is a property of the index, not of the last incremental run.
//! An empty denominator is [`ParseCompleteness::Unknown`], never `1.0`.

use serde::{Deserialize, Deserializer, Serialize};
use std::collections::BTreeMap;

/// Language bucket for files whose language could not be determined.
pub const UNKNOWN_PARSE_LANGUAGE: &str = "unknown";

/// Soft threshold: below this, scoped parse completeness limits high-confidence claims.
///
/// Calibrated on TWAG `tt-trust-campaign` (T20). 0.85 keeps whole-TWAG and fully
/// parsed Rust crates Allowed; C and `concept/` become Limited.
pub const PARSE_COMPLETENESS_SOFT_THRESHOLD: f64 = 0.85;

/// Hard threshold: below this, scoped parse completeness refuses high-confidence claims.
pub const PARSE_COMPLETENESS_HARD_THRESHOLD: f64 = 0.70;

/// Machine-readable reason: scoped parse completeness is below a threshold.
pub const REASON_PARSE_COMPLETENESS: &str = "parse_completeness";
/// Machine-readable reason: scoped parse completeness could not be computed.
pub const REASON_PARSE_COMPLETENESS_UNKNOWN: &str = "parse_completeness_unknown";

/// Trust classification of parse completeness. Completeness never raises trust.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParseCompletenessTrust {
    Allowed,
    Limited,
    Refused,
}

impl ParseCompletenessTrust {
    pub fn label(self) -> &'static str {
        match self {
            Self::Allowed => "allowed",
            Self::Limited => "limited",
            Self::Refused => "refused",
        }
    }
}

/// Classify completeness for high-confidence gates. Unknown is Limited, never Allowed.
pub fn classify_parse_completeness(completeness: &ParseCompleteness) -> ParseCompletenessTrust {
    match completeness {
        ParseCompleteness::Unknown => ParseCompletenessTrust::Limited,
        ParseCompleteness::Known { ratio, .. } => {
            if *ratio < PARSE_COMPLETENESS_HARD_THRESHOLD {
                ParseCompletenessTrust::Refused
            } else if *ratio < PARSE_COMPLETENESS_SOFT_THRESHOLD {
                ParseCompletenessTrust::Limited
            } else {
                ParseCompletenessTrust::Allowed
            }
        }
    }
}

/// Distinguishable reason token, or `None` when completeness does not limit claims.
pub fn parse_completeness_reason(completeness: &ParseCompleteness) -> Option<&'static str> {
    match completeness {
        ParseCompleteness::Unknown => Some(REASON_PARSE_COMPLETENESS_UNKNOWN),
        ParseCompleteness::Known { .. } => match classify_parse_completeness(completeness) {
            ParseCompletenessTrust::Allowed => None,
            ParseCompletenessTrust::Limited | ParseCompletenessTrust::Refused => {
                Some(REASON_PARSE_COMPLETENESS)
            }
        },
    }
}

/// Outcome of one in-scope file for completeness accounting.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ParseFileOutcome {
    /// Parsed without tree-sitter / clang ERROR nodes.
    Ok,
    /// Parsed with errors, or parse itself failed.
    Error,
    /// Selected for indexing but not reached (timeout, truncation).
    Unreached,
}

/// One file in the completeness denominator. Paths are merge keys only and
/// must not appear in published [`ParseCompleteness`] JSON.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileParseRecord {
    pub path: String,
    pub language: String,
    pub outcome: ParseFileOutcome,
}

impl FileParseRecord {
    pub fn new(
        path: impl Into<String>,
        language: impl Into<String>,
        outcome: ParseFileOutcome,
    ) -> Self {
        Self {
            path: path.into(),
            language: normalize_language(language.into()),
            outcome,
        }
    }
}

/// Per-language completeness. Empty languages are omitted, never reported as 1.0.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct LanguageParseCompleteness {
    pub language: String,
    pub ratio: f64,
    pub files_ok: usize,
    pub files_in_scope: usize,
    pub files_with_error: usize,
    pub files_unreached: usize,
}

/// Parse completeness of an index (or of a proposed snapshot of one).
///
/// `Unknown` is an explicit state: nothing was in scope, or an older index
/// record has no completeness fields. It is not `0.0` and not `1.0`.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(tag = "status", rename_all = "snake_case")]
#[derive(Default)]
pub enum ParseCompleteness {
    #[default]
    Unknown,
    Known {
        ratio: f64,
        files_ok: usize,
        files_in_scope: usize,
        files_with_error: usize,
        files_unreached: usize,
        by_language: Vec<LanguageParseCompleteness>,
    },
}

impl<'de> Deserialize<'de> for ParseCompleteness {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = ParseCompletenessDto::deserialize(deserializer)?;
        Ok(raw.into_completeness())
    }
}

#[derive(Debug, Default, Deserialize)]
struct ParseCompletenessDto {
    #[serde(default)]
    status: String,
    #[serde(default)]
    ratio: Option<f64>,
    #[serde(default)]
    files_ok: usize,
    #[serde(default)]
    files_in_scope: usize,
    #[serde(default)]
    files_with_error: usize,
    #[serde(default)]
    files_unreached: usize,
    #[serde(default)]
    by_language: Vec<LanguageParseCompleteness>,
}

impl ParseCompletenessDto {
    fn into_completeness(self) -> ParseCompleteness {
        if self.status != "known" || self.files_in_scope == 0 {
            return ParseCompleteness::Unknown;
        }
        ParseCompleteness::Known {
            ratio: self
                .ratio
                .unwrap_or_else(|| ratio(self.files_ok, self.files_in_scope)),
            files_ok: self.files_ok,
            files_in_scope: self.files_in_scope,
            files_with_error: self.files_with_error,
            files_unreached: self.files_unreached,
            by_language: self.by_language,
        }
    }
}

impl ParseCompleteness {
    pub fn is_unknown(&self) -> bool {
        matches!(self, Self::Unknown)
    }

    pub fn ratio(&self) -> Option<f64> {
        match self {
            Self::Unknown => None,
            Self::Known { ratio, .. } => Some(*ratio),
        }
    }
}

/// Outcome for a parse-target file given its stored language and error flag.
///
/// Empty/whitespace `lang` is always [`ParseFileOutcome::Error`]. A parse target
/// with no determined language is never `Ok` and never omitted from the
/// denominator. Non-targets never become a [`FileParseRecord`] at all.
pub fn outcome_for_file_language(lang: &str, parse_has_error: bool) -> ParseFileOutcome {
    if lang.trim().is_empty() || parse_has_error {
        ParseFileOutcome::Error
    } else {
        ParseFileOutcome::Ok
    }
}

/// Overlay a run onto a whole-index snapshot.
///
/// `Ok` / `Error` replace the previous row for that path. `Unreached` is inserted
/// only when the path is not already in the index, so a timeout cannot erase a
/// previously indexed file or silently shrink the denominator.
pub fn apply_parse_update(
    snapshot: &mut BTreeMap<String, FileParseRecord>,
    update: impl IntoIterator<Item = FileParseRecord>,
    deleted: impl IntoIterator<Item = impl AsRef<str>>,
) {
    for path in deleted {
        snapshot.remove(path.as_ref());
    }
    for record in update {
        match record.outcome {
            ParseFileOutcome::Unreached => {
                snapshot.entry(record.path.clone()).or_insert(record);
            }
            ParseFileOutcome::Ok | ParseFileOutcome::Error => {
                snapshot.insert(record.path.clone(), record);
            }
        }
    }
}

/// Completeness over `records`. Duplicate paths keep the last record.
///
/// The denominator is every in-scope file: parsed ok, parsed with error,
/// unreached, and unknown-language. Ignored / non-source files are not passed
/// in by the caller and therefore are not in the denominator.
pub fn compute_parse_completeness(
    records: impl IntoIterator<Item = FileParseRecord>,
) -> ParseCompleteness {
    let mut by_path: BTreeMap<String, FileParseRecord> = BTreeMap::new();
    for record in records {
        by_path.insert(record.path.clone(), record);
    }
    if by_path.is_empty() {
        return ParseCompleteness::Unknown;
    }

    let mut language_acc: BTreeMap<String, LanguageAcc> = BTreeMap::new();
    let mut files_ok = 0usize;
    let mut files_with_error = 0usize;
    let mut files_unreached = 0usize;

    for record in by_path.values() {
        let acc = language_acc.entry(record.language.clone()).or_default();
        acc.files_in_scope += 1;
        match record.outcome {
            ParseFileOutcome::Ok => {
                files_ok += 1;
                acc.files_ok += 1;
            }
            ParseFileOutcome::Error => {
                files_with_error += 1;
                acc.files_with_error += 1;
            }
            ParseFileOutcome::Unreached => {
                files_unreached += 1;
                acc.files_unreached += 1;
            }
        }
    }

    let files_in_scope = by_path.len();
    let by_language = language_acc
        .into_iter()
        .map(|(language, acc)| LanguageParseCompleteness {
            language,
            ratio: ratio(acc.files_ok, acc.files_in_scope),
            files_ok: acc.files_ok,
            files_in_scope: acc.files_in_scope,
            files_with_error: acc.files_with_error,
            files_unreached: acc.files_unreached,
        })
        .collect();

    ParseCompleteness::Known {
        ratio: ratio(files_ok, files_in_scope),
        files_ok,
        files_in_scope,
        files_with_error,
        files_unreached,
        by_language,
    }
}

#[derive(Default)]
struct LanguageAcc {
    files_ok: usize,
    files_in_scope: usize,
    files_with_error: usize,
    files_unreached: usize,
}

fn ratio(ok: usize, scope: usize) -> f64 {
    if scope == 0 {
        // Callers must not build Known with an empty scope; keep a defined value.
        0.0
    } else {
        ok as f64 / scope as f64
    }
}

fn normalize_language(language: String) -> String {
    let trimmed = language.trim();
    if trimmed.is_empty() {
        UNKNOWN_PARSE_LANGUAGE.to_string()
    } else {
        trimmed.to_ascii_lowercase()
    }
}

fn normalize_scope_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim()
        .trim_end_matches('/')
        .to_string()
}

/// True when completeness should use every File in the repository.
///
/// Empty `include_paths`, or include_paths that are only the repository root,
/// is the whole index — not a silently invented 1.0 over zero files.
pub fn include_paths_are_repository_scope(repository_path: &str, include_paths: &[String]) -> bool {
    if include_paths.is_empty() {
        return true;
    }
    let repo = normalize_scope_path(repository_path);
    include_paths.iter().all(|path| {
        let normalized = normalize_scope_path(path);
        normalized.is_empty() || normalized == repo
    })
}
