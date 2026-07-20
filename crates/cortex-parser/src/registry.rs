use crate::parser_impl::{Parser, TreeSitterParser};
use cortex_core::{CortexError, Language, Result};
use std::collections::HashMap;
use std::path::Path;
use std::sync::Arc;

#[derive(Clone)]
pub struct ParserRegistry {
    parsers: HashMap<Language, Arc<dyn Parser>>,
}

impl ParserRegistry {
    pub fn new() -> Self {
        let mut parsers: HashMap<Language, Arc<dyn Parser>> = HashMap::new();
        macro_rules! register {
            ($feature:literal, $lang:expr) => {
                #[cfg(feature = $feature)]
                parsers.insert($lang, Arc::new(TreeSitterParser::new($lang)));
            };
        }
        register!("lang-rust", Language::Rust);
        register!("lang-c", Language::C);
        register!("lang-cpp", Language::Cpp);
        register!("lang-python", Language::Python);
        register!("lang-go", Language::Go);
        register!("lang-typescript", Language::TypeScript);
        register!("lang-javascript", Language::JavaScript);
        register!("lang-java", Language::Java);
        register!("lang-php", Language::Php);
        register!("lang-ruby", Language::Ruby);
        register!("lang-kotlin", Language::Kotlin);
        register!("lang-swift", Language::Swift);
        register!("lang-json", Language::Json);
        register!("lang-shell", Language::Shell);
        Self { parsers }
    }

    pub fn parser_for_path(&self, path: &Path) -> Result<Arc<dyn Parser>> {
        self.parser_for_path_with_source(path, None)
    }

    /// Prefer when source is available so `.h` headers can be classified as C++.
    pub fn parser_for_path_with_source(
        &self,
        path: &Path,
        source: Option<&str>,
    ) -> Result<Arc<dyn Parser>> {
        let language = match source {
            Some(src) => Language::from_path_with_source(path, src),
            None => Language::from_path(path),
        }
        .ok_or_else(|| CortexError::UnsupportedLanguage(path.display().to_string()))?;
        self.parsers.get(&language).cloned().ok_or_else(|| {
            let feature = match language {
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
            };
            CortexError::UnsupportedLanguage(format!(
                "{language:?} parser not enabled for {}; enable `cortex-parser/{feature}`",
                path.display()
            ))
        })
    }
}

impl Default for ParserRegistry {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn parser_registry_new() {
        let registry = ParserRegistry::new();
        assert!(!registry.parsers.is_empty());
    }

    #[test]
    fn parser_registry_default() {
        let registry = ParserRegistry::default();
        assert_eq!(registry.parsers.len(), ParserRegistry::new().parsers.len());
    }

    #[cfg(feature = "lang-rust")]
    #[test]
    fn parser_for_path_rust() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("src/main.rs");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[cfg(feature = "lang-python")]
    #[test]
    fn parser_for_path_python() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("app.py");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[cfg(feature = "lang-go")]
    #[test]
    fn parser_for_path_go() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("main.go");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[cfg(feature = "lang-typescript")]
    #[test]
    fn parser_for_path_typescript() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("index.ts");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());

        let path = PathBuf::from("component.tsx");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[cfg(feature = "lang-javascript")]
    #[test]
    fn parser_for_path_javascript() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("index.js");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());

        let path = PathBuf::from("module.mjs");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[cfg(feature = "lang-c")]
    #[test]
    fn parser_for_path_c() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("main.c");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[cfg(feature = "lang-cpp")]
    #[test]
    fn parser_for_path_cpp() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("main.cpp");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());

        let path = PathBuf::from("header.hpp");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }

    #[test]
    fn parser_for_path_unsupported() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("README.md");
        let result = registry.parser_for_path(&path);
        assert!(result.is_err());
    }

    #[test]
    fn parser_for_path_no_extension() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("Makefile");
        let result = registry.parser_for_path(&path);
        assert!(result.is_err());
    }

    #[test]
    fn parser_registry_clone() {
        let registry = ParserRegistry::new();
        let cloned = registry.clone();
        assert_eq!(registry.parsers.len(), cloned.parsers.len());
    }

    #[cfg(feature = "lang-typescript")]
    #[test]
    fn parser_for_path_with_complex_path() {
        let registry = ParserRegistry::new();
        let path = PathBuf::from("/home/user/projects/myapp/src/components/Button.tsx");
        let result = registry.parser_for_path(&path);
        assert!(result.is_ok());
    }
}
