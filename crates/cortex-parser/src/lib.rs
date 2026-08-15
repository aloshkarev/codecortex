//! # CodeCortex Parser Library
//!
//! Multi-language source code parsing using Tree-sitter.
//!
//! ## Overview
//!
//! This crate provides parsing capabilities for multiple programming languages:
//!
//! - **Language Support**: Rust, C, C++, Python, Go, TypeScript, JavaScript, Java, PHP, Ruby, Kotlin, Swift, JSON, Shell
//! - **Parser Registry**: [`ParserRegistry`] for automatic language detection
//! - **Signature Extraction**: [`SignatureExtractor`] for function/method signatures
//! - **Parse Results**: [`ParseResult`] containing extracted code entities
//!
//! ## Supported Languages
//!
//! | Language | Extensions | Tree-sitter Grammar |
//! |----------|------------|---------------------|
//! | Rust | `.rs` | tree-sitter-rust |
//! | C | `.c`, `.h` | tree-sitter-c |
//! | C++ | `.cpp`, `.hpp`, `.cc`, `.cxx` | tree-sitter-cpp |
//! | Python | `.py` | tree-sitter-python |
//! | Go | `.go` | tree-sitter-go |
//! | TypeScript | `.ts`, `.tsx` | tree-sitter-typescript |
//! | JavaScript | `.js`, `.jsx`, `.mjs`, `.cjs` | tree-sitter-javascript |
//! | Java | `.java` | tree-sitter-java |
//! | PHP | `.php` | tree-sitter-php |
//! | Ruby | `.rb` | tree-sitter-ruby |
//! | Kotlin | `.kt`, `.kts` | tree-sitter-kotlin-ng |
//! | Swift | `.swift` | tree-sitter-swift |
//! | JSON | `.json` | tree-sitter-json |
//! | Shell | `.sh`, `.bash` | tree-sitter-bash |
//!
//! ## Example
//!
//! ```rust,no_run
//! use cortex_parser::ParserRegistry;
//! use std::path::Path;
//!
//! let registry = ParserRegistry::new();
//! let parser = registry.parser_for_path(Path::new("src/main.rs")).unwrap();
//! let result = parser.parse("fn main() {}", Path::new("src/main.rs"));
//! ```
//!
//! ## Feature Flags
//!
//! - **`full`** (default): all language grammars.
//! - **`lang-*`**: enable individual languages (e.g. `lang-rust`, `lang-python`) for smaller builds.

pub mod languages;
mod parse_pool;
mod parser_impl;
mod registry;
pub mod signature;
pub mod telemetry;

pub use parser_impl::{ParseResult, Parser};
pub use registry::ParserRegistry;
pub use signature::{Parameter, SelfType, Signature, SignatureExtractor, Visibility};
pub use telemetry::{CallName, CallNameSite, extract_call_name_args};
