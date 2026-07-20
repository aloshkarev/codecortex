//! Process-wide tree-sitter Query cache (compile once per language query).
//!
//! Avoids recompiling expensive Query::new on every file extract.

use std::sync::OnceLock;
use tree_sitter::{Language as TsLanguage, Query};

/// Compile `source` once into a static Query for the given tree-sitter language.
pub fn once_query(
    cell: &'static OnceLock<Query>,
    ts_lang: &TsLanguage,
    source: &'static str,
    label: &'static str,
) -> &'static Query {
    let lang = ts_lang.clone();
    cell.get_or_init(move || {
        Query::new(&lang, source).unwrap_or_else(|e| panic!("invalid {label} query: {e}"))
    })
}
