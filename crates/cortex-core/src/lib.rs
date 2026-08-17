//! # CodeCortex Core Library
//!
//! Core types, error handling, and utilities for the CodeCortex code intelligence system.
//!
//! ## Overview
//!
//! This crate provides the foundational types and utilities used across all CodeCortex crates:
//!
//! - **Code Models**: [`CodeNode`], [`CodeEdge`], [`Repository`] for representing code structure
//! - **Language Support**: [`Language`] enum with detection from file extensions (14 languages)
//! - **Complexity Analysis**: [`compute_cyclomatic_complexity`] for code complexity metrics
//! - **Configuration**: [`CortexConfig`] for application settings
//! - **Error Handling**: [`CortexError`] and [`Result`] types
//! - **Project Management**: [`ProjectState`], [`GitInfo`] for project tracking
//! - **Git Operations**: [`GitOperations`] for history traversal, blame, and branch comparison
//!
//! ## Supported Languages
//!
//! | Language | Extensions |
//! |----------|------------|
//! | Rust | `.rs` |
//! | Python | `.py` |
//! | Go | `.go` |
//! | TypeScript | `.ts`, `.tsx` |
//! | JavaScript | `.js`, `.jsx`, `.mjs`, `.cjs` |
//! | C | `.c`, `.h` |
//! | C++ | `.cpp`, `.hpp`, `.cc`, `.cxx` |
//! | Java | `.java` |
//! | PHP | `.php` |
//! | Ruby | `.rb` |
//! | Kotlin | `.kt`, `.kts` |
//! | Swift | `.swift` |
//! | JSON | `.json` |
//! | Shell | `.sh`, `.bash`, `.zsh` |
//!
//! ## Example
//!
//! ```rust
//! use cortex_core::{CodeNode, EntityKind, Language, compute_cyclomatic_complexity};
//!
//! // Create a code node
//! let node = CodeNode {
//!     id: "func:main".to_string(),
//!     kind: EntityKind::Function,
//!     name: "main".to_string(),
//!     path: Some("src/main.rs".to_string()),
//!     line_number: Some(1),
//!     lang: Some(Language::Rust),
//!     source: Some("fn main() {}".to_string()),
//!     docstring: None,
//!     properties: Default::default(),
//! };
//!
//! // Compute complexity
//! let complexity = compute_cyclomatic_complexity("fn test() { if x { a } else { b } }");
//! assert_eq!(complexity, 2);
//! ```
//!
//! ## Feature Flags
//!
//! - **`full`** (default): config, git, ignore walking, project state, MCP/A2A config, token helpers.
//! - **`exact-tokens`** (default, requires `full`): enables `tiktoken-rs` cl100k_base counting. When disabled,
//!   [`count_tokens`] uses a chars/4 heuristic only (faster builds, no BPE dependency).

pub mod complexity;
pub mod error;
pub mod language;
pub mod model;
pub mod parse_completeness;

#[cfg(feature = "full")]
pub mod a2a_blackboard;
#[cfg(feature = "full")]
pub mod a2a_config;
#[cfg(feature = "full")]
pub mod config;
#[cfg(feature = "full")]
pub mod git;
#[cfg(feature = "full")]
pub mod ignore;
#[cfg(feature = "full")]
pub mod index_scope;
#[cfg(feature = "full")]
pub mod mcp_config;
#[cfg(feature = "full")]
pub mod path_scope;
#[cfg(feature = "full")]
pub mod project;
#[cfg(feature = "full")]
pub mod tokens;

#[cfg(feature = "full")]
pub use a2a_blackboard::{A2aBlackboard, AgentInsightRecord, insight_id};
#[cfg(feature = "full")]
pub use a2a_config::{
    A2aBlackboardConfig, A2aClosedLoopConfig, A2aConfig, A2aConsensusReviewConfig, A2aRoleConfig,
    A2aRoleMode, A2aServerConfig, A2aTaskStoreKind, A2aValidateConfig, A2aWorkflowsConfig,
    ValidateBuildPlan,
};
pub use complexity::{
    ComplexityRating, compute_cognitive_complexity, compute_cyclomatic_complexity,
};
#[cfg(feature = "full")]
pub use config::{
    CortexConfig, DEFAULT_INDEXER_PARSE_BATCH_SIZE, IndexingProfile, IndexingSettings, LlmConfig,
    PoolConfig, RerankWeightsConfig, VectorConfig, active_indexing_profile_from_env,
    default_write_pool_size, home_dir, home_dir_opt, indexing_settings, migrate_config_file,
    validate_falkordb_uri,
};
pub use error::{CortexError, Result};
#[cfg(feature = "full")]
pub use git::{
    BlameLine, BranchDiff, CommitInfo, FileChangeType, FileDiff, GitError, GitOperations,
};
#[cfg(feature = "full")]
pub use ignore::CollectFilesResult;
#[cfg(feature = "full")]
pub use ignore::{
    CORTEXIGNORE_FILENAME, CortexIgnoreOptions, CortexIgnoreWalker,
    DEFAULT_GLOBAL_CORTEXIGNORE_REL, default_global_cortexignore_path,
    ensure_cortexignore_template, is_policy_excluded,
};
#[cfg(feature = "full")]
pub use index_scope::{
    canonical_display_path, canonicalize_lossy, find_git_repository_root,
    graph_repository_path_for_index,
};
pub use language::Language;
#[cfg(feature = "full")]
pub use mcp_config::{McpConfig, McpNetworkConfig, McpProfileKind, McpToolsConfig};
pub use model::{
    CodeEdge, CodeNode, EdgeKind, EntityKind, FreshnessReport, IndexFreshness, IndexedFile,
    ProjectProfile, Repository, SearchKind,
};
pub use parse_completeness::{
    FileParseRecord, LanguageParseCompleteness, PARSE_COMPLETENESS_HARD_THRESHOLD,
    PARSE_COMPLETENESS_SOFT_THRESHOLD, ParseCompleteness, ParseCompletenessTrust, ParseFileOutcome,
    REASON_PARSE_COMPLETENESS, REASON_PARSE_COMPLETENESS_UNKNOWN, UNKNOWN_PARSE_LANGUAGE,
    apply_parse_update, classify_parse_completeness, compute_parse_completeness,
    include_paths_are_repository_scope, outcome_for_file_language, parse_completeness_reason,
};
#[cfg(feature = "full")]
pub use path_scope::AnalyzePathFilters;
#[cfg(feature = "full")]
pub use project::{
    BranchIndexInfo, BranchInfo, GitInfo, ProjectConfig, ProjectRef, ProjectState, ProjectStatus,
    ProjectSummary, SyncResult,
};
#[cfg(feature = "full")]
pub use tokens::{count_tokens, estimate_baseline_from_sample, tokenizer_name};
