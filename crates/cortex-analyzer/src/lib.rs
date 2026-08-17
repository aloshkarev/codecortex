//! # CodeCortex Analyzer Library
//!
//! Code analysis queries for call graphs, dependencies, and code metrics.
//!
//! ## Overview
//!
//! This crate provides analysis functionality:
//!
//! - **Analyzer**: [`Analyzer`] for building Cypher queries for code analysis
//! - **Search Types**: Find by name, pattern, type, or content
//! - **Call Graphs**: Find callers, callees, and call chains
//! - **Code Metrics**: Complexity analysis, dead code detection
//! - **Code Smells**: [`SmellDetector`] detects long functions, deep nesting, magic numbers
//! - **Coupling Analysis**: [`CouplingAnalyzer`] measures module dependencies
//! - **Cohesion Metrics**: [`CohesionMetrics`] measures how well module elements belong together
//! - **Duplication Detection**: [`DuplicationDetector`] finds duplicate code blocks
//!
//! ## Query Types
//!
//! | Query Type | Description |
//! |------------|-------------|
//! | `find_code` | Search symbols by name/pattern/type/content |
//! | `callers` | Find functions that call a target |
//! | `callees` | Find functions called by a target |
//! | `call_chain` | Find path between two symbols |
//! | `dead_code` | Find unreachable code |
//! | `complexity` | Calculate cyclomatic complexity |
//!
//! ## Code Quality Analysis
//!
//! ```rust
//! use cortex_analyzer::{SmellDetector, SmellConfig, CouplingAnalyzer, DuplicationDetector};
//!
//! // Detect code smells
//! let detector = SmellDetector::new();
//! let smells = detector.detect("fn long_fn() { /* ... */ }", "test.rs");
//!
//! // Analyze coupling
//! let mut coupling = CouplingAnalyzer::new();
//! coupling.add_dependency("module_a", "module_b");
//! let metrics = coupling.analyze_coupling("module_a");
//!
//! // Find duplicates
//! let dup_detector = DuplicationDetector::new();
//! let sources = vec![("a.rs".to_string(), "code...".to_string())];
//! let duplicates = dup_detector.find_duplicates(&sources);
//! ```
//!
//! ## Example
//!
//! ```rust,no_run
//! use cortex_analyzer::Analyzer;
//! use cortex_graph::GraphClient;
//! use cortex_core::SearchKind;
//!
//! # async fn example(client: GraphClient) -> cortex_core::Result<()> {
//! let analyzer = Analyzer::new(client);
//!
//! // Find code by name (uses parameterized queries internally for safety)
//! let results = analyzer.find_code("UserRepository", SearchKind::Name, None).await?;
//! # Ok(())
//! # }
//! ```

mod analyzer;
pub mod architecture;
pub mod architecture_drift;
pub mod clones;
pub mod code_smells;
pub mod context;
pub mod coupling;
pub mod cross_project;
pub mod duplication;
pub mod fix_task;
pub mod metrics;
pub mod navigation;
pub mod refactoring;
pub mod review;
pub mod smells;
pub mod symbol_resolve;
pub mod telemetry;
pub mod test_symbols;

pub use analyzer::{AnalyzePathFilters, Analyzer};
pub use architecture::{
    ArchitectureAnalyzeOptions, ArchitectureAnalyzer, ArchitectureHotspots,
    ArchitectureQualityReport, ArchitectureSummary, ArchitectureZone, ModuleArchitectureMetrics,
    d_metric_for_module, metric_guide,
};
pub use architecture_drift::{
    ArchitectureBaseline, ArchitectureDriftReport, CrateBaseline, CrateSnapshot, DriftRules,
    DriftVerdict, LayerConstraint, LayerConstraintQuery, LayerViolationHit,
    REASON_NO_CRATES_SCORED, compare_architecture_drift, crates_from_changed_paths,
    layer_constraint_query, layer_hits_from_rows, snapshots_from_modules,
};
pub use clones::{CloneCandidate, FunctionBody, find_clone_pairs, tokenize_body};
pub use code_smells::{
    CodeSmell, FunctionMetrics, MAX_REVIEW_GRAPH_IMPACT_SYMBOLS, MAX_SMELL_SOURCE_BYTES, Severity,
    SmellCategory, SmellConfig, SmellDetector, SmellType,
};
pub use context::{ProjectAnalysisContext, ProjectSymbolIndex, SymbolLocation, TypeDefInfo};
pub use coupling::{
    CohesionMetrics, CohesionType, CouplingAnalyzer, CouplingMetrics, CouplingRelation,
    CouplingType, ModuleGranularity, discover_crate_roots, extract_module_from_path,
    is_abstract_kind, module_key_from_path, module_key_with_granularity, path_prefix_matches,
    repo_relative_path,
};
pub use cross_project::{
    ApiSurfaceComparison, CrossProjectAnalyzer, CrossProjectLocation, CrossProjectMatch,
    SharedDependency,
};
pub use duplication::{CodeLocation, DuplicateBlock, DuplicationConfig, DuplicationDetector};
pub use fix_task::{
    ApiContract, ArchRisk, BlastRadius, FixTaskInputs, FixTaskPack, PrimarySymbol, TestPack,
    assemble_fix_task, crate_name_from_path, default_forbidden_prefixes, source_dir_for_file,
    suggest_forbidden_paths,
};
pub use metrics::{
    HalsteadMetrics, compute_halstead, maintainability_index, maintainability_index_from_source,
};
pub use navigation::{
    BranchStructuralDiff, DefinitionConfidence, DefinitionResult, ImpactEntry, ModifiedSymbolEntry,
    NavigationEngine, QuickInfo, QuickInfoMetrics, StructuralDiffSummary, SymbolDiffEntry,
    UsageKind, UsageResult, extract_signature_from_source,
};
pub use refactoring::{
    Priority, RefactoringEngine, RefactoringRecommendation, RefactoringTechnique,
};
pub use review::{
    ReviewAnalyzer, ReviewFileInput, ReviewInput, ReviewLineRange, ReviewRefactorFinding,
    ReviewReport, ReviewSmellFinding, ReviewSummary,
};
pub use smells::{
    SmellCategory as SmellsCategory, detect_alternative_classes, detect_comments,
    detect_data_classes, detect_data_clumps, detect_dead_code, detect_dead_code_with_context,
    detect_deep_nesting, detect_divergent_change, detect_duplicate_code,
    detect_duplicate_code_with_context, detect_feature_envy, detect_feature_envy_with_context,
    detect_inappropriate_intimacy, detect_inappropriate_intimacy_with_context,
    detect_large_classes, detect_lazy_classes, detect_long_functions, detect_long_parameter_lists,
    detect_message_chains, detect_middle_man, detect_parallel_inheritance,
    detect_primitive_obsession, detect_refused_bequest, detect_shotgun_surgery,
    detect_shotgun_surgery_with_context, detect_speculative_generality, detect_switch_statements,
    detect_temporary_fields,
};
pub use symbol_resolve::{
    ResolveOutcome, ResolveSymbolInput, SymbolHit, SymbolResolver, callable_kinds_cypher_list,
    definitional_kind_cypher_predicate, entity_kind_from_graph_kind, is_callable_kind,
    is_definitional_kind, normalize_repo_relative_file, normalize_repo_scope,
    type_definition_kind_cypher_predicate,
};
pub use telemetry::{SpanEmitter, TelemetrySpanInfo};
