//! Thread-local reuse of `tree_sitter::Parser` instances.
//!
//! Creating and `set_language` on every file parse dominated CPU on large repos.
//! Rayon workers each get one parser per [`ParserSlot`] (language, plus a
//! dedicated TSX slot so `.tsx` does not reuse the TypeScript grammar).

use cortex_core::{CortexError, Language, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::collections::hash_map::Entry;
use std::path::Path;
use tree_sitter::{Language as TsLanguage, Parser as TsParser, Tree};

/// Cache key: TypeScript and TSX are distinct tree-sitter grammars.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
enum ParserSlot {
    Lang(Language),
    TypeScriptTsx,
}

fn is_tsx_path(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .is_some_and(|e| e.eq_ignore_ascii_case("tsx"))
}

fn parser_slot(language: Language, path: &Path) -> ParserSlot {
    if language == Language::TypeScript && is_tsx_path(path) {
        ParserSlot::TypeScriptTsx
    } else {
        ParserSlot::Lang(language)
    }
}

fn ts_language(lang: Language, path: &Path) -> Result<TsLanguage> {
    match lang {
        #[cfg(feature = "lang-rust")]
        Language::Rust => Ok(tree_sitter_rust::LANGUAGE.into()),
        #[cfg(feature = "lang-c")]
        Language::C => Ok(tree_sitter_c::LANGUAGE.into()),
        #[cfg(feature = "lang-cpp")]
        Language::Cpp => Ok(tree_sitter_cpp::LANGUAGE.into()),
        #[cfg(feature = "lang-python")]
        Language::Python => Ok(tree_sitter_python::LANGUAGE.into()),
        #[cfg(feature = "lang-go")]
        Language::Go => Ok(tree_sitter_go::LANGUAGE.into()),
        #[cfg(feature = "lang-typescript")]
        Language::TypeScript => {
            if is_tsx_path(path) {
                Ok(tree_sitter_typescript::LANGUAGE_TSX.into())
            } else {
                Ok(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into())
            }
        }
        #[cfg(feature = "lang-javascript")]
        Language::JavaScript => Ok(tree_sitter_javascript::LANGUAGE.into()),
        #[cfg(feature = "lang-java")]
        Language::Java => Ok(tree_sitter_java::LANGUAGE.into()),
        #[cfg(feature = "lang-php")]
        Language::Php => Ok(tree_sitter_php::LANGUAGE_PHP.into()),
        #[cfg(feature = "lang-ruby")]
        Language::Ruby => Ok(tree_sitter_ruby::LANGUAGE.into()),
        #[cfg(feature = "lang-kotlin")]
        Language::Kotlin => Ok(tree_sitter_kotlin_ng::LANGUAGE.into()),
        #[cfg(feature = "lang-swift")]
        Language::Swift => Ok(tree_sitter_swift::LANGUAGE.into()),
        #[cfg(feature = "lang-json")]
        Language::Json => Ok(tree_sitter_json::LANGUAGE.into()),
        #[cfg(feature = "lang-shell")]
        Language::Shell => Ok(tree_sitter_bash::LANGUAGE.into()),
        #[cfg(not(feature = "full"))]
        lang => {
            let feat = format!("lang-{}", format!("{:?}", lang).to_ascii_lowercase());
            Err(CortexError::UnsupportedLanguage(format!(
                "{lang:?} parser not enabled; enable the `cortex-parser/{feat}` feature"
            )))
        }
    }
}

thread_local! {
    static PARSERS: RefCell<HashMap<ParserSlot, TsParser>> = RefCell::new(HashMap::new());
}

/// Parse `source` with a thread-local parser for `language`.
pub fn parse_tree(language: Language, source: &str, path: &Path) -> Result<Tree> {
    let ts_lang = ts_language(language, path)?;
    let slot = parser_slot(language, path);
    PARSERS.with(|cell| {
        let mut map = cell.borrow_mut();
        let parser = match map.entry(slot) {
            Entry::Occupied(entry) => entry.into_mut(),
            Entry::Vacant(entry) => {
                let mut parser = TsParser::new();
                parser
                    .set_language(&ts_lang)
                    .map_err(|e| CortexError::Parse {
                        path: path.display().to_string(),
                        message: format!("tree-sitter language setup failed: {e}"),
                    })?;
                entry.insert(parser)
            }
        };
        parser
            .parse(source, None)
            .ok_or_else(|| CortexError::Parse {
                path: path.display().to_string(),
                message: "tree-sitter produced no tree".into(),
            })
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parse_tree_success() {
        let path = Path::new("test.rs");
        let tree = parse_tree(Language::Rust, "fn hello() {}", path).unwrap();
        assert_eq!(tree.root_node().kind(), "source_file");
    }

    #[cfg(feature = "lang-typescript")]
    const TSX_BUTTON: &str = r#"
export function Button(props: { label: string }) {
  return <button className="btn">{props.label}</button>;
}
"#;

    #[cfg(feature = "lang-typescript")]
    #[test]
    fn parse_tsx_jsx_without_error() {
        let tree = parse_tree(Language::TypeScript, TSX_BUTTON, Path::new("Button.tsx")).unwrap();
        assert!(
            !tree.root_node().has_error(),
            "`.tsx` must use LANGUAGE_TSX so JSX is not ERROR"
        );
    }

    #[cfg(feature = "lang-typescript")]
    #[test]
    fn parse_ts_then_tsx_does_not_reuse_typescript_grammar() {
        let ts = parse_tree(
            Language::TypeScript,
            "export function n(): number { return 1; }",
            Path::new("n.ts"),
        )
        .unwrap();
        assert!(!ts.root_node().has_error());
        let tsx = parse_tree(Language::TypeScript, TSX_BUTTON, Path::new("B.tsx")).unwrap();
        assert!(
            !tsx.root_node().has_error(),
            "thread-local cache must not reuse LANGUAGE_TYPESCRIPT for `.tsx`"
        );
    }
}
