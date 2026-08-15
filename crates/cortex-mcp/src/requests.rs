//! Request DTOs for MCP tools.
//! Extracted from handler.rs to reduce god-object size and allow reuse/sharing of common filter types.
//! Follows the code review recommendation to consolidate DTOs.

use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, JsonSchema)]
pub struct IndexPathReq {
    /// Directory or file path to index
    pub path: String,
    /// Force a full parse/write pass instead of trusting the local hash cache.
    /// Defaults to true for MCP calls so an agent can repair an empty/stale graph reliably.
    pub force: Option<bool>,
    /// Also perform vector indexing for semantic retrieval
    pub include_vector: Option<bool>,
    /// Block until the background index job completes (bounded by wait_timeout_secs)
    pub wait: Option<bool>,
    /// Max seconds to wait when wait is true (default 600)
    pub wait_timeout_secs: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PathReq {
    /// Directory or file path
    pub path: String,
    /// Required for destructive graph delete (delete_repository)
    pub confirm: Option<bool>,
    /// When true, report what would be deleted without mutating state
    pub dry_run: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeadCodeReq {
    pub include_paths: Option<Vec<String>>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct VectorIndexRepositoryReq {
    /// Directory path to index
    pub path: String,
    /// Optional repository identifier
    pub repo_path: Option<String>,
    /// Optional git branch
    pub branch: Option<String>,
    /// Optional source revision
    pub revision: Option<String>,
    pub include_paths: Option<Vec<String>>,
    pub max_files: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct VectorIndexFileReq {
    /// File path to index
    pub path: String,
    /// Optional repository identifier
    pub repo_path: Option<String>,
    /// Optional git branch
    pub branch: Option<String>,
    /// Optional source revision
    pub revision: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct VectorSearchReq {
    /// Natural-language or keyword search query (e.g. "auth token refresh", "where is login validated")
    pub query: String,
    /// Maximum number of results to return (default often 10–20)
    pub k: Option<usize>,
    /// Restrict search to this repository path
    pub repo_path: Option<String>,
    /// Restrict search to files under this path prefix
    pub path: Option<String>,
    /// Filter by node kind (e.g. function, class, method)
    pub kind: Option<String>,
    /// Filter by language (e.g. rust, python, typescript)
    pub language: Option<String>,
    /// One of: semantic | hybrid | structural (default: semantic)
    pub search_type: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct VectorIndexStatusReq {
    /// Repository path to check; omit for all repos
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct VectorDeleteRepositoryReq {
    /// Repository identifier/path whose vector index should be removed
    pub repo_path: String,
    pub confirm: Option<bool>,
    pub dry_run: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SimilarAcrossReq {
    /// Minimum number of repositories in which symbol should appear
    pub min_repos: Option<usize>,
    /// Maximum matches to return (default 200, max 1000)
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SharedDepsReq {
    /// Optional explicit repository filter list
    pub repos: Vec<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CompareApiReq {
    pub repo_a: String,
    pub repo_b: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CrossProjectSearchReq {
    pub query: String,
    pub repositories: Vec<String>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GoToDefReq {
    pub symbol: String,
    pub qualified_name: Option<String>,
    pub from_file: Option<String>,
    pub from_line: Option<u32>,
    /// Graph repository scope when no current project is set
    pub repo_path: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindUsagesReq {
    pub symbol: String,
    pub qualified_name: Option<String>,
    pub from_file: Option<String>,
    pub kind: Option<String>,
    pub repo_path: Option<String>,
    pub branch: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct QuickInfoReq {
    pub symbol: String,
    pub repo_path: Option<String>,
    pub branch: Option<String>,
    /// Return `not_modified` when content matches this etag.
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct BranchStructuralDiffReq {
    pub source_branch: String,
    pub target_branch: String,
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct PrReviewReq {
    pub base_ref: Option<String>,
    pub head_ref: Option<String>,
    /// Review scope path (subdir or repo); git root is resolved for diffs
    pub path: Option<String>,
    /// Repository scope when no current project is set
    pub repo_path: Option<String>,
    pub min_severity: Option<String>,
    pub max_findings: Option<usize>,
    pub budget_tokens: Option<usize>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct FindCodeReq {
    /// Search string: symbol name, regex pattern, or content snippet depending on kind
    pub query: String,
    /// One of: name | pattern | type | content  (default: pattern)
    pub kind: Option<String>,
    /// Optional path prefix filter
    pub path_filter: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RelationshipReq {
    /// One of: find_callers | find_callees | find_all_callers | find_all_callees |
    ///         class_hierarchy | dead_code | overrides | module_deps | variable_scope |
    ///         call_chain | find_importers | find_by_decorator | find_by_argument | find_complexity
    pub query_type: String,
    pub target: Option<String>,
    pub target2: Option<String>,
    pub depth: Option<usize>,
    /// Include only paths with these prefixes
    pub include_paths: Option<Vec<String>>,
    /// Include only these files (path or file name)
    pub include_files: Option<Vec<String>>,
    /// Include only paths matching these glob patterns
    pub include_globs: Option<Vec<String>>,
    /// Exclude paths with these prefixes
    pub exclude_paths: Option<Vec<String>>,
    /// Exclude these files (path or file name)
    pub exclude_files: Option<Vec<String>>,
    /// Exclude paths matching these glob patterns
    pub exclude_globs: Option<Vec<String>>,
    /// Maximum rows to return (expensive queries; default 500, max 2000)
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CypherReq {
    /// Cypher query string (e.g. MATCH (n:CodeNode) RETURN n LIMIT 10)
    pub query: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ComplexityReq {
    pub top_n: Option<u64>,
    /// Include only paths with these prefixes
    pub include_paths: Option<Vec<String>>,
    /// Include only these files (path or file name)
    pub include_files: Option<Vec<String>>,
    /// Include only paths matching these glob patterns
    pub include_globs: Option<Vec<String>>,
    /// Exclude paths with these prefixes
    pub exclude_paths: Option<Vec<String>>,
    /// Exclude these files (path or file name)
    pub exclude_files: Option<Vec<String>>,
    /// Exclude paths matching these glob patterns
    pub exclude_globs: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ArchitectureReq {
    /// Repository path (canonical scope); omit for cwd/default project
    pub repo_path: Option<String>,
    /// Optional branch override for ProjectAnalysisContext
    pub branch: Option<String>,
    /// Include only modules with these path prefixes (e.g. `crates/cortex-analyzer`)
    pub include_paths: Option<Vec<String>>,
    /// Exclude modules under these path prefixes
    pub exclude_paths: Option<Vec<String>>,
    /// Soft token budget for MI sampling (`0` with top_n=0 = unlimited; default 6000)
    pub budget_tokens: Option<u64>,
    /// Maximum module rows (`0` = unlimited only if budget_tokens is also 0; default 20)
    pub top_n: Option<u64>,
    /// Module grouping: directory (default), crate, or file
    pub granularity: Option<String>,
    /// Optional minimum instability filter for unstable_modules list
    pub min_instability: Option<f64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AnalyzeCodeSmellsReq {
    /// Directory or file to scan (default: current project / cwd)
    pub path: Option<String>,
    /// Minimum severity: info | low | medium | high | critical (default: low)
    pub min_severity: Option<String>,
    /// Max source files to scan (default: 200)
    pub max_files: Option<u64>,
    /// Max smells to return (0 = all; default: 200)
    pub limit: Option<u64>,
    /// Skip graph-backed contextual smells
    pub no_graph: Option<bool>,
    pub include_paths: Option<Vec<String>>,
    pub include_files: Option<Vec<String>>,
    pub include_globs: Option<Vec<String>>,
    pub exclude_paths: Option<Vec<String>>,
    pub exclude_files: Option<Vec<String>>,
    pub exclude_globs: Option<Vec<String>>,
}

/// Thin alias for graph relationship modes (overrides, hierarchy, deps, call chain).
#[derive(Debug, Deserialize, JsonSchema)]
pub struct RelationshipAliasReq {
    pub target: Option<String>,
    pub target2: Option<String>,
    pub depth: Option<usize>,
    pub include_paths: Option<Vec<String>>,
    pub include_files: Option<Vec<String>>,
    pub include_globs: Option<Vec<String>>,
    pub exclude_paths: Option<Vec<String>>,
    pub exclude_files: Option<Vec<String>>,
    pub exclude_globs: Option<Vec<String>>,
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct JobStatusReq {
    pub id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExportBundleReq {
    pub repository_path: String,
    pub output_path: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ContextCapsuleReq {
    /// Task or topic description (e.g. "refactor auth", "find bug in login")
    pub query: String,
    /// Return `not_modified` when capsule matches this etag.
    pub if_none_match: Option<String>,
    /// Optional intent hint (e.g. debug, refactor, onboard); can improve ranking
    pub task_intent: Option<String>,
    /// Restrict to this repository path
    pub repo_path: Option<String>,
    /// Approximate token budget for returned snippets (default 6000, max 12000)
    pub max_tokens: Option<usize>,
    /// Maximum number of items to return (default 40, max 100)
    pub max_items: Option<usize>,
    /// Whether to include test files in results
    pub include_tests: Option<bool>,
    /// Path substrings to filter by (e.g. ["src/auth"]); items must match at least one
    pub path_filter: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct PatchContextReq {
    pub task: String,
    pub include_paths: Option<Vec<String>>,
    pub exclude_paths: Option<Vec<String>>,
    pub budget_tokens: Option<usize>,
    pub mode: Option<String>,
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DeltaContextReq {
    pub source_branch: Option<String>,
    pub target_branch: Option<String>,
    pub repo_path: Option<String>,
    pub include_paths: Option<Vec<String>>,
    pub exclude_paths: Option<Vec<String>>,
    pub budget_tokens: Option<usize>,
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct TestContextReq {
    pub symbol: String,
    pub repo_path: Option<String>,
    pub budget_tokens: Option<usize>,
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ApiContractReq {
    pub symbol: String,
    pub repo_path: Option<String>,
    pub include_related: Option<bool>,
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SummarizeModuleReq {
    pub path: String,
    pub repo_path: Option<String>,
    pub budget_tokens: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct EstimateContextCostReq {
    pub task: String,
    pub mode: Option<String>,
    pub include_paths: Option<Vec<String>>,
    pub budget_tokens: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RecommendToolsReq {
    /// User task or agent goal, e.g. "fix auth refresh bug" or "review this PR"
    pub task: String,
    /// Optional explicit intent: patch, review, search, impact, test, freshness, memory, project
    pub intent: Option<String>,
    /// Optional path/module scope used to prefer bounded context tools
    pub include_paths: Option<Vec<String>>,
    /// Optional repository path for examples and scope reporting
    pub repo_path: Option<String>,
    /// Context budget; lower budgets prefer metadata/signature tools
    pub budget_tokens: Option<usize>,
    /// Set false when the client should avoid tools that can return source snippets
    pub allow_source: Option<bool>,
    /// Known freshness: fresh, stale, partial, unknown. Stale states add repair tools first.
    pub freshness: Option<String>,
    /// Maximum recommendations to return
    pub limit: Option<usize>,
    /// High-level artifact or workflow: bugfix, review, explore, navigate, incident
    pub artifact: Option<String>,
    /// Primary language hint (e.g. rust, typescript) for routing
    pub language: Option<String>,
    /// Known symbol or path fragment to bias toward API/navigation tools
    pub symbol_hint: Option<String>,
    /// When true, avoid vector-heavy tools in sequences unless explicitly needed
    pub graph_only: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ToolsSearchReq {
    pub query: String,
    pub max_results: Option<usize>,
    pub promote: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ToolProfileReq {
    pub tool: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ToolGuidanceReq {
    /// Exact MCP tool name to describe. If omitted, task-based filtered cards are returned.
    pub tool_name: Option<String>,
    /// Optional user task for task-relevant guidance cards.
    pub task: Option<String>,
    /// Maximum cards to return for task-based mode.
    pub limit: Option<usize>,
    /// Same routing hints as `recommend_tools` for consistent card filtering
    pub artifact: Option<String>,
    pub language: Option<String>,
    pub symbol_hint: Option<String>,
    pub graph_only: Option<bool>,
    pub budget_tokens: Option<usize>,
    pub freshness: Option<String>,
}

#[derive(Debug, Deserialize, Serialize, JsonSchema)]
pub struct ImpactGraphReq {
    /// Symbol name (function, class, method) to get call graph for
    pub symbol: String,
    /// Optional type hint: function, class, method, etc.
    pub symbol_type: Option<String>,
    /// Restrict to this repository path
    pub repo_path: Option<String>,
    /// Traversal depth (default 2–3; higher can be slow)
    pub depth: Option<usize>,
    /// Include importers/dependents in the graph
    pub include_importers: Option<bool>,
    /// Include test files in the graph
    pub include_tests: Option<bool>,
    /// Soft cap on response size; marks partial when truncated
    pub budget_tokens: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct LogicFlowReq {
    /// Starting symbol (e.g. entry point or caller)
    pub from_symbol: String,
    /// Ending symbol (e.g. target function or callee)
    pub to_symbol: String,
    /// Restrict to this repository path
    pub repo_path: Option<String>,
    /// Maximum number of paths to return
    pub max_paths: Option<usize>,
    /// Maximum traversal depth per path
    pub max_depth: Option<usize>,
    /// If true, return partial paths when full path is not found
    pub allow_partial: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SkeletonReq {
    /// File path (relative to repo or absolute) to get skeleton for
    pub path: String,
    /// Optional mode (e.g. full, compact); implementation-dependent
    pub mode: Option<String>,
    /// Repository root when path is relative
    pub repo_path: Option<String>,
    /// Return `not_modified` when skeleton matches this etag.
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct IndexStatusReq {
    /// Repository path to check; omit for all repos
    pub repo_path: Option<String>,
    /// Include list of background jobs
    pub include_jobs: Option<bool>,
    /// Include watcher status (watched paths)
    pub include_watcher: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct WorkspaceSetupReq {
    pub repo_path: Option<String>,
    pub detect_agents: Option<bool>,
    pub generate_configs: Option<bool>,
    pub install_git_hooks: Option<bool>,
    pub non_interactive: Option<bool>,
    pub overwrite: Option<bool>,
    /// Install skills, subagents, hooks, and rules from the CodeCortex agent pack
    pub install_agent_pack: Option<bool>,
    /// Override agent pack root (default: CORTEX_AGENT_PACK, plugin/codecortex, or share/)
    pub agent_pack_root: Option<String>,
    /// Write `.cursor/mcp.json` (defaults to true when `generate_configs` is true)
    pub install_cursor_mcp: Option<bool>,
    /// Target platforms/editors for guidance + pack: cursor, zed, grok, hermes, codex, gemini, cli, all
    pub targets: Option<Vec<String>>,
    /// Start directory watch after setup (same as watch_directory)
    pub enable_watch: Option<bool>,
    /// Extra paths to watch; defaults to `repo_path`
    pub watch_paths: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aSpawnSessionReq {
    /// High-level task for the A2A session.
    pub task: String,
    /// Workflow template (e.g. consensus_review).
    pub workflow: Option<String>,
    /// Agent roles to involve.
    pub roles: Option<Vec<String>>,
    pub include_paths: Option<Vec<String>>,
    pub exclude_paths: Option<Vec<String>>,
    pub exclude_globs: Option<Vec<String>>,
    pub target_symbol: Option<String>,
    pub source_branch: Option<String>,
    pub target_branch: Option<String>,
    pub mode: Option<String>,
    pub return_immediately: Option<bool>,
    pub wait_for_completion: Option<bool>,
    pub budget_tokens: Option<u32>,
    /// Closed-loop cycle id (UUIDv4) for idempotency and blackboard keys.
    pub cycle_id: Option<String>,
    /// Closed-loop attempt number (max 3).
    pub attempt: Option<u32>,
    /// Caller task id combined with cycle_id+attempt for idempotent spawn.
    pub client_task_id: Option<String>,
    /// Optional webhook URL registered as push config on spawn.
    pub push_callback_url: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aGetTaskReq {
    pub task_id: String,
    pub history_length: Option<i32>,
    pub spec_json: Option<bool>,
    /// When false, omit artifacts from GetTask response (spec §2.3).
    pub include_artifacts: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aSendMessageReq {
    pub message: String,
    pub context_id: Option<String>,
    pub task_id: Option<String>,
    pub return_immediately: Option<bool>,
    pub workflow: Option<String>,
    pub include_paths: Option<Vec<String>>,
    /// When true (default), auto-wrap message using build_structured_a2a_prompt (M2M contract).
    pub use_structured: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aListTasksReq {
    pub context_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aCancelTaskReq {
    pub task_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aSubscribeTaskReq {
    pub task_id: String,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct A2aListPushConfigsReq {
    /// When omitted, returns all push configs (may be empty)
    pub task_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ManageCodecortexReq {
    pub repo_path: Option<String>,
    /// assess (default), bootstrap, update, status, detect_editors, or repair_plan
    pub action: Option<String>,
    /// Task description for recommend_tools
    pub task: Option<String>,
    /// Run agent pack install (bootstrap action)
    pub install_agent_pack: Option<bool>,
    pub agent_pack_root: Option<String>,
    /// Start or confirm directory watch
    pub enable_watch: Option<bool>,
    pub watch_paths: Option<Vec<String>>,
    /// When true, queue graph indexing if freshness is stale/unknown
    pub auto_repair: Option<bool>,
    /// Editor targets for bootstrap/update (cursor, hermes, …)
    pub targets: Option<Vec<String>>,
}

#[derive(Debug, Clone, Deserialize, Serialize, JsonSchema)]
pub struct LspEdgeInput {
    pub caller_fqn: String,
    pub callee_fqn: String,
    pub file: String,
    pub line: u64,
    pub confidence: Option<f64>,
    pub source: Option<String>,
}

// Additional DTOs extracted from handler (completion of move)
#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindClonesReq {
    /// Optional path substring filter.
    pub path: Option<String>,
    /// Repository scope (defaults to current project).
    pub repo_path: Option<String>,
    /// Minimum Jaccard similarity (default 0.85).
    pub min_jaccard: Option<f64>,
    /// Maximum clone pairs to return (default 100).
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SubmitLspEdgesReq {
    pub repo_path: String,
    pub edges: Vec<LspEdgeInput>,
    pub merge_mode: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SaveObservationReq {
    pub repo_path: Option<String>,
    pub text: String,
    pub severity: Option<String>,
    pub confidence: Option<f64>,
    pub symbol_refs: Option<Vec<String>>,
    pub tags: Option<Vec<String>>,
    pub classification: Option<String>,
    pub session_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SessionContextReq {
    pub repo_path: Option<String>,
    pub session_id: Option<String>,
    pub include_previous: Option<usize>,
    pub max_items: Option<usize>,
    pub include_stale: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SearchMemoryReq {
    pub query: String,
    pub repo_path: Option<String>,
    pub max_items: Option<usize>,
    pub include_stale: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct GetSignatureReq {
    /// Symbol name to look up (function, method, struct, enum)
    pub symbol: String,
    /// Repository path filter (optional)
    pub repo_path: Option<String>,
    /// Include related signatures (implementations, overrides)
    pub include_related: Option<bool>,
    /// Return `not_modified` when signatures match this etag.
    pub if_none_match: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindTestsReq {
    /// Symbol name to find tests for
    pub symbol: String,
    /// Repository path filter (optional)
    pub repo_path: Option<String>,
    /// Include integration tests
    pub include_integration: Option<bool>,
    /// Maximum number of tests to return
    pub max_results: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ExplainResultReq {
    /// Original query to explain
    pub query: String,
    /// Tool that was used (optional, helps with context)
    pub tool: Option<String>,
    /// Repository path filter (optional)
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CtxStatsReq {
    /// Buffered response handle (defaults to the most recent capture)
    pub response_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProjectProfileReq {
    /// Repository path (optional; defaults to current or cwd)
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CtxGrepReq {
    /// Substring to search for within the buffered response
    pub pattern: String,
    /// Buffered response handle (defaults to the most recent capture)
    pub response_id: Option<String>,
    /// Context lines before each match
    pub before: Option<usize>,
    /// Context lines after each match
    pub after: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CtxSliceReq {
    /// Inclusive start character offset
    pub from: usize,
    /// Exclusive end character offset
    pub to: usize,
    /// Buffered response handle (defaults to the most recent capture)
    pub response_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CtxPeekReq {
    /// Number of leading lines to return (default 20)
    pub lines: Option<usize>,
    /// Buffered response handle (defaults to the most recent capture)
    pub response_id: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AnalyzeRefactoringReq {
    /// Symbol to analyze for refactoring
    pub symbol: String,
    /// Type of change being considered
    pub change_type: Option<String>,
    /// Repository path filter (optional)
    pub repo_path: Option<String>,
    /// Include detailed breakdown
    pub detailed: Option<bool>,
    /// Include only paths with these prefixes
    pub include_paths: Option<Vec<String>>,
    /// Include only these files (path or file name)
    pub include_files: Option<Vec<String>>,
    /// Include only paths matching these glob patterns
    pub include_globs: Option<Vec<String>>,
    /// Exclude paths with these prefixes
    pub exclude_paths: Option<Vec<String>>,
    /// Exclude these files (path or file name)
    pub exclude_files: Option<Vec<String>>,
    /// Exclude paths matching these glob patterns
    pub exclude_globs: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct DiagnoseReq {
    /// Type of diagnostic to run: index_health, graph_connectivity, cache_status, all
    pub check: Option<String>,
    /// Repository path (for index health checks)
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindPatternsReq {
    /// Pattern to search for: builder, factory, singleton, repository, service, handler, middleware, observer, strategy
    pub pattern: Option<String>,
    /// Repository path filter (optional)
    pub repo_path: Option<String>,
    /// Minimum confidence threshold (0.0-1.0)
    pub min_confidence: Option<f64>,
    /// Maximum results to return
    pub max_results: Option<usize>,
    /// Include only paths with these prefixes
    pub include_paths: Option<Vec<String>>,
    /// Include only these files (path or file name)
    pub include_files: Option<Vec<String>>,
    /// Include only paths matching these glob patterns
    pub include_globs: Option<Vec<String>>,
    /// Exclude paths with these prefixes
    pub exclude_paths: Option<Vec<String>>,
    /// Exclude these files (path or file name)
    pub exclude_files: Option<Vec<String>>,
    /// Exclude paths matching these glob patterns
    pub exclude_globs: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct AddProjectReq {
    /// Path to the project directory
    pub path: String,
    /// Optional name for the project (defaults to directory name)
    pub name: Option<String>,
    /// Whether to track branch changes (default: true)
    pub track_branch: Option<bool>,
    /// Branches to keep indexed even when inactive
    pub pinned_branches: Option<Vec<String>>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct RemoveProjectReq {
    /// Path to the project directory
    pub path: String,
    /// Whether to delete associated index data
    pub delete_data: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct SetProjectReq {
    /// Path to the project directory
    pub path: String,
    /// Branch to switch to (optional, defaults to current)
    pub branch: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListBranchesReq {
    /// Path to project (optional, uses current project if not specified)
    pub path: Option<String>,
    /// Whether to include remote branches
    pub include_remote: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProjectStatusReq {
    /// Path to project (optional, uses current project)
    pub path: Option<String>,
    /// Include queue details
    pub include_queue: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProjectSyncReq {
    /// Path to project (optional, uses current project)
    pub path: Option<String>,
    /// Force full index mode
    pub force: Option<bool>,
    /// Cleanup old branches after sync
    pub cleanup_old_branches: Option<bool>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProjectBranchDiffReq {
    /// Source branch
    pub source: String,
    /// Target branch
    pub target: String,
    /// Path to project (optional, uses current project)
    pub path: Option<String>,
    /// Commit limit for ahead/behind lists
    pub commit_limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProjectQueueStatusReq {
    /// Path to project (optional filter)
    pub path: Option<String>,
    /// Maximum jobs returned
    pub limit: Option<usize>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ProjectMetricsReq {
    /// Path to project (optional, uses current project)
    pub path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct FindSpanEmittersReq {
    /// Span name (e.g. `wmg.gtpc.create_session`)
    pub span_name: String,
    /// When true, also return up to 20 distinct caller names (CALLS*1..3)
    pub include_callers: Option<bool>,
    /// Token budget for the response envelope (caps emitter rows)
    pub budget_tokens: Option<u64>,
    /// Graph repository scope when no current project is set
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct ListTelemetrySpansReq {
    /// Optional crate/path substring filter on emitter files
    pub crate_filter: Option<String>,
    /// Graph repository scope when no current project is set
    pub repo_path: Option<String>,
    /// Maximum rows (default 200, max 2000)
    pub limit: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CheckSpanCoverageReq {
    /// Graph repository scope / scan root
    pub repo_path: Option<String>,
    /// Token budget for the response envelope
    pub budget_tokens: Option<u64>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct CheckArchitectureDriftReq {
    /// Path to baseline JSON or TSV (absolute or relative to repo_path)
    pub baseline_path: String,
    /// Optional changed paths; only crates intersecting these paths are gated
    pub changed_paths: Option<Vec<String>>,
    /// Graph repository scope when no current project is set
    pub repo_path: Option<String>,
}

#[derive(Debug, Deserialize, JsonSchema)]
pub struct BuildFixTaskReq {
    /// OpenTelemetry span names from TraceWeaver / findings (may be empty).
    pub span_names: Option<Vec<String>>,
    /// Causal-chain stage label (opaque to this tool).
    pub chain_stage: Option<String>,
    /// Broken symbol or stage hint when span lookup is empty.
    pub broken_at: Option<String>,
    /// Write-scope hint used as include_paths seed.
    pub include_paths_hint: Option<Vec<String>>,
    /// Hard cap for the composed pack (one call instead of five).
    pub budget_tokens: Option<u64>,
    /// Graph repository scope when no current project is set.
    pub repo_path: Option<String>,
}
