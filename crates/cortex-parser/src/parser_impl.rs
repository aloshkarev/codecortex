use crate::languages;
use crate::parse_pool;
#[cfg(not(feature = "full"))]
use cortex_core::CortexError;
use cortex_core::{CodeEdge, CodeNode, Language, Result};
use std::path::Path;

#[derive(Debug, Clone, Default)]
pub struct ParseResult {
    pub nodes: Vec<CodeNode>,
    pub edges: Vec<CodeEdge>,
    /// Raw import strings (informational; edges are in `edges`)
    pub imports: Vec<String>,
    /// Raw call strings (informational; edges are in `edges`)
    pub calls: Vec<String>,
    /// Tree-sitter reported ERROR nodes under the root (syntax incomplete/broken).
    pub has_error: bool,
    /// Count of ERROR nodes (best-effort; 0 when has_error is false).
    pub error_node_count: u32,
}

pub trait Parser: Send + Sync {
    fn parse(&self, source: &str, path: &Path) -> Result<ParseResult>;
}

#[derive(Clone)]
pub struct TreeSitterParser {
    language: Language,
}

impl TreeSitterParser {
    pub fn new(language: Language) -> Self {
        Self { language }
    }
}

impl Parser for TreeSitterParser {
    fn parse(&self, source: &str, path: &Path) -> Result<ParseResult> {
        let tree = parse_pool::parse_tree(self.language, source, path)?;

        let mut result = match self.language {
            #[cfg(feature = "lang-rust")]
            Language::Rust => languages::rust::extract(source, path, &tree),
            #[cfg(feature = "lang-c")]
            Language::C => languages::c::extract(source, path, &tree),
            #[cfg(feature = "lang-cpp")]
            Language::Cpp => languages::cpp::extract(source, path, &tree),
            #[cfg(feature = "lang-python")]
            Language::Python => languages::python::extract(source, path, &tree),
            #[cfg(feature = "lang-go")]
            Language::Go => languages::go::extract(source, path, &tree),
            #[cfg(feature = "lang-typescript")]
            Language::TypeScript => languages::typescript::extract(source, path, &tree),
            #[cfg(feature = "lang-javascript")]
            Language::JavaScript => languages::javascript::extract(source, path, &tree),
            #[cfg(feature = "lang-java")]
            Language::Java => languages::java::extract(source, path, &tree),
            #[cfg(feature = "lang-php")]
            Language::Php => languages::php::extract(source, path, &tree),
            #[cfg(feature = "lang-ruby")]
            Language::Ruby => languages::ruby::extract(source, path, &tree),
            #[cfg(feature = "lang-kotlin")]
            Language::Kotlin => languages::kotlin::extract(source, path, &tree),
            #[cfg(feature = "lang-swift")]
            Language::Swift => languages::swift::extract(source, path, &tree),
            #[cfg(feature = "lang-json")]
            Language::Json => languages::json::extract(source, path, &tree),
            #[cfg(feature = "lang-shell")]
            Language::Shell => languages::shell::extract(source, path, &tree),
            #[cfg(not(feature = "full"))]
            lang => {
                let feat = format!("lang-{}", format!("{:?}", lang).to_ascii_lowercase());
                return Err(CortexError::UnsupportedLanguage(format!(
                    "{lang:?} parser not enabled; enable the `cortex-parser/{feat}` feature"
                )));
            }
        };

        let root = tree.root_node();
        result.has_error = root.has_error();
        if result.has_error {
            result.error_node_count = count_error_nodes(root);
        }

        Ok(result)
    }
}

fn count_error_nodes(node: tree_sitter::Node<'_>) -> u32 {
    let mut n = 0u32;
    if node.is_error() || node.is_missing() {
        n += 1;
    }
    let mut cursor = node.walk();
    for child in node.children(&mut cursor) {
        n = n.saturating_add(count_error_nodes(child));
    }
    n
}
