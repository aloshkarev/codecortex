//! Thread-local reuse of `tree_sitter::Parser` instances.
//!
//! Creating and `set_language` on every file parse dominated CPU on large repos.
//! Rayon workers each get one parser per [`cortex_core::Language`].

use cortex_core::{CortexError, Language, Result};
use std::cell::RefCell;
use std::collections::HashMap;
use std::path::Path;
use tree_sitter::{Language as TsLanguage, Parser as TsParser, Tree};

fn language_feature_name(lang: Language) -> &'static str {
    match lang {
        Language::Rust => "lang-rust",
        Language::C => "lang-c",
        Language::Cpp => "lang-cpp",
        Language::Python => "lang-python",
        Language::Go => "lang-go",
        Language::TypeScript => "lang-typescript",
        Language::JavaScript => "lang-javascript",
        Language::Java => "lang-java",
        Language::Php => "lang-php",
        Language::Ruby => "lang-ruby",
        Language::Kotlin => "lang-kotlin",
        Language::Swift => "lang-swift",
        Language::Json => "lang-json",
        Language::Shell => "lang-shell",
    }
}

fn ts_language(lang: Language) -> Result<TsLanguage> {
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
        Language::TypeScript => Ok(tree_sitter_typescript::LANGUAGE_TYPESCRIPT.into()),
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
        lang => Err(CortexError::UnsupportedLanguage(format!(
            "{lang:?} parser not enabled; enable the `cortex-parser/{}` feature",
            language_feature_name(lang)
        ))),
    }
}

thread_local! {
    static PARSERS: RefCell<HashMap<Language, TsParser>> = RefCell::new(HashMap::new());
}

/// Parse `source` with a thread-local parser for `language`.
pub fn parse_tree(language: Language, source: &str, path: &Path) -> Result<Tree> {
    let ts_lang = ts_language(language)?;
    PARSERS.with(|cell| {
        let mut map = cell.borrow_mut();
        let entry = map.entry(language).or_insert_with(|| {
            let mut parser = TsParser::new();
            parser
                .set_language(&ts_lang)
                .expect("tree-sitter language setup is static");
            parser
        });
        entry.parse(source, None).ok_or_else(|| CortexError::Parse {
            path: path.display().to_string(),
            message: "tree-sitter produced no tree".into(),
        })
    })
}
