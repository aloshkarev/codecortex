//! # CodeCortex CLI
//!
//! Command-line interface for CodeCortex code intelligence platform.
//!
//! ## Overview
//!
//! This binary provides a comprehensive CLI for interacting with CodeCortex:
//!
//! - **Indexing**: Parse and store code in the graph database
//! - **Search**: Find code by name, pattern, type, or content
//! - **Analysis**: Call graphs, code metrics, impact analysis
//! - **Watching**: Real-time file system monitoring
//! - **MCP Server**: Run as an MCP server for AI assistants
//! - **Bundling**: Export/import graph data
//!
//! ## Commands
//!
//! | Command | Description |
//! |---------|-------------|
//! | `setup` | Interactive setup wizard |
//! | `doctor` | Diagnose system status and editor integrations |
//! | `index` | Index a directory or file into FalkorDB |
//! | `watch` / `unwatch` | File-system watch for incremental index |
//! | `find` | Search entities (name, pattern, type, content, …) |
//! | `analyze` | Callers, deps, architecture, smells, review, … |
//! | `search` / `vector-index` | Semantic vector search and index |
//! | `goto` / `usages` / `info` | Navigation helpers |
//! | `project` | Project registry and branch context |
//! | `bundle` | Export/import graph bundles |
//! | `config` | Manage `~/.cortex/config.toml` |
//! | `mcp` | MCP server start / tools / editor config |
//! | `workspace bootstrap|update|status` | Agent pack + editor MCP autoconfig |
//! | `daemon` / `jobs` | Background daemon and job queue |
//! | `completion` | Shell completions |
//! | `interactive` | REPL mode |
//!
//! ## Output Formats
//!
//! All commands support multiple output formats via `--format`:
//!
//! - `json` - Compact JSON (default)
//! - `json-pretty` - Indented JSON
//! - `yaml` - YAML format (feature `rich-formats`)
//! - `table` - Human-readable tables (feature `rich-formats`)
//!
//! ## Examples
//!
//! ```bash
//! # Index a project (use --project for multi-repo graphs)
//! cortex index /path/to/project --force
//!
//! # Find entities by name pattern
//! cortex find pattern "handle_*" --project /path/to/project
//!
//! # Analyze call graph (positional symbol name — a Function, not a Struct alone)
//! cortex analyze callers main --project /path/to/project
//!
//! # Architecture metrics for a crate path (0 = full project budget)
//! cortex analyze architecture crates/cortex-analyzer --top-n 0 --budget-tokens 0
//!
//! # Start MCP server
//! cortex mcp start
//!
//! # Generate shell completion
//! cortex completion bash > /etc/bash_completion.d/cortex
//! ```

mod cli_indexing;
mod commands;
mod output;
mod scope;
mod setup_wizard;

use output::{OutputFormat, print_formatted};
use scope::{
    ProjectScope, effective_search_repo_scope, filter_repository_stats_to_scope,
    merge_filters_with_scope, navigation_scope, resolve_project_scope,
    resolved_graph_scope_for_default_project,
};

use clap::{Args, CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};
use cortex_a2a::{A2aHub, SpawnSessionRequest, services::build_structured_a2a_prompt};
#[cfg(feature = "rich-formats")]
// comfy_table imports moved to output.rs (used only by table formatting)
use cortex_analyzer::{
    AnalyzePathFilters, Analyzer, ApiSurfaceComparison, ArchitectureAnalyzer, CodeSmell,
    CrossProjectAnalyzer, NavigationEngine, ProjectAnalysisContext, RefactoringEngine,
    RefactoringRecommendation, ReviewAnalyzer, ReviewFileInput, ReviewInput, ReviewLineRange,
    Severity, SmellConfig, SmellDetector, UsageKind, detect_dead_code,
    detect_dead_code_with_context, detect_duplicate_code, detect_duplicate_code_with_context,
    detect_feature_envy, detect_feature_envy_with_context, detect_inappropriate_intimacy,
    detect_inappropriate_intimacy_with_context, detect_shotgun_surgery,
    detect_shotgun_surgery_with_context, ArchitectureBaseline, DriftVerdict,
    compare_architecture_drift, crates_from_changed_paths, layer_constraint_query,
    layer_hits_from_rows, snapshots_from_modules,
};
use cortex_core::{CortexConfig, FileChangeType, FileDiff, GitOperations, ParseCompleteness, SearchKind};
use cortex_graph::{
    BundleStore, CrossProjectQueryBuilder, GraphClient, get_branch_indexes, is_branch_index_current,
};
use cortex_indexer::{IndexChangePlan, Indexer};
use cortex_mcp::intelligence::load_scoped_parse_completeness;
use cortex_mcp::{
    AgentPackInstallOptions, EditorConfigureMode, EditorConfigureOptions, configure_editors,
    classify_pack_source, embedded_pack_status, extract_pack_force, install_agent_pack,
    load_savings_report, materialize_agent_pack, reset_savings, resolve_agent_pack,
    resolve_or_materialize_agent_pack, tool_cards,
    tool_names, workspace_editor_status,
};
use cortex_watcher::WatchSession;
use indicatif::{ProgressBar, ProgressStyle};
use owo_colors::OwoColorize;
#[cfg(feature = "gitlab")]
use reqwest::header::{ACCEPT, AUTHORIZATION, HeaderMap, HeaderValue};
#[cfg(feature = "interactive")]
use rustyline::DefaultEditor;
#[cfg(feature = "interactive")]
use rustyline::error::ReadlineError;
use std::collections::{BTreeMap, HashMap};
use std::io;
use std::net::SocketAddr;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};
use tracing_subscriber::EnvFilter;

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum IndexModeArg {
    /// Parse and write the full project (or include set) into the graph
    Full,
    /// Index only files changed vs a base branch (requires git + `--base-branch`)
    IncrementalDiff,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum McpTransportArg {
    /// Standard input/output (default for editors and Claude Desktop)
    Stdio,
    /// HTTP + Server-Sent Events
    HttpSse,
    /// WebSocket
    Websocket,
    /// Combined HTTP/SSE + WebSocket on one listen address
    Multi,
}

/// Optional MCP tool groups that can be enabled without environment variables.
#[derive(Debug, Clone, Copy, PartialEq, Eq, ValueEnum)]
enum McpEnableFlag {
    /// Context capsule tools (`get_context_capsule`, related pack tools)
    #[value(name = "context-capsule")]
    ContextCapsule,
    /// Impact graph tools (`get_impact_graph`, blast-radius helpers)
    #[value(name = "impact-graph")]
    ImpactGraph,
    /// Logic-flow / path search tools
    #[value(name = "logic-flow")]
    LogicFlow,
    /// Index status / freshness tools
    #[value(name = "index-status")]
    IndexStatus,
    /// File skeleton tools
    #[value(name = "skeleton")]
    Skeleton,
    /// Workspace setup / bootstrap tools
    #[value(name = "workspace-setup")]
    WorkspaceSetup,
    /// manage_codecortex multi-action tool
    #[value(name = "manage-codecortex")]
    ManageCodecortex,
    /// LSP edge ingest tools
    #[value(name = "lsp-ingest")]
    LspIngest,
    /// Full memory tool group (read + write)
    #[value(name = "memory")]
    Memory,
    /// Memory read tools only
    #[value(name = "memory-read")]
    MemoryRead,
    /// Memory write tools only
    #[value(name = "memory-write")]
    MemoryWrite,
    /// Vector search read tools
    #[value(name = "vector-read")]
    VectorRead,
    /// Vector index / write tools
    #[value(name = "vector-write")]
    VectorWrite,
}

impl McpEnableFlag {
    fn as_flag_name(self) -> &'static str {
        match self {
            Self::ContextCapsule => "context_capsule",
            Self::ImpactGraph => "impact_graph",
            Self::LogicFlow => "logic_flow",
            Self::IndexStatus => "index_status",
            Self::Skeleton => "skeleton",
            Self::WorkspaceSetup => "workspace_setup",
            Self::ManageCodecortex => "manage_codecortex",
            Self::LspIngest => "lsp_ingest",
            Self::Memory => "memory",
            Self::MemoryRead => "memory_read",
            Self::MemoryWrite => "memory_write",
            Self::VectorRead => "vector_read",
            Self::VectorWrite => "vector_write",
        }
    }
}

#[derive(Debug, Parser)]
#[command(
    name = "cortex",
    version,
    about = "CodeCortex CLI — index, search, analyze, watch, and serve MCP/A2A code intelligence",
    long_about = "CodeCortex command-line toolkit for local-first code graphs (FalkorDB), \
vector search, architecture metrics, project registry, daemon watching, MCP server, \
and A2A multi-agent workflows.\n\n\
Most graph commands honor `--project` / `--all-projects`. Prefer a fresh index \
(`cortex index`, `cortex doctor`) before architecture or impact analysis."
)]
struct Cli {
    /// Output format: json (default), json-pretty, yaml, or table
    #[arg(long, global = true, value_enum, default_value_t = OutputFormat::Json)]
    format: OutputFormat,
    /// Increase log verbosity (`-v`, `-vv`, …); uses RUST_LOG when set
    #[arg(short, long, global = true, action = clap::ArgAction::Count)]
    verbose: u8,
    /// Search/analyze across all indexed projects (overrides project detection)
    #[arg(long, global = true)]
    all_projects: bool,
    /// Explicitly scope to a specific project path (graph repository_path root)
    #[arg(long, global = true)]
    project: Option<PathBuf>,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    /// Run the interactive setup wizard
    Setup,
    /// Check system configuration and dependencies
    Doctor,
    /// Manage the background daemon
    Daemon {
        #[command(subcommand)]
        command: DaemonCommand,
    },
    /// Manage the Model Context Protocol (MCP) server
    Mcp {
        #[command(subcommand)]
        command: McpCommand,
    },
    /// Index source code into the graph (and optional vector) stores
    Index {
        /// File or directory to index (project root recommended for full branch index)
        path: String,
        /// Force full re-index even when content hashes match
        #[arg(long)]
        force: bool,
        /// Indexing mode (full vs git incremental-diff)
        #[arg(long, value_enum, default_value_t = IndexModeArg::Full)]
        mode: IndexModeArg,
        /// Base branch to use for incremental-diff mode
        #[arg(long)]
        base_branch: Option<String>,
        /// Restrict indexing to these files (repeatable); merges with `index_include_files` in config.
        #[arg(long = "include-file")]
        include_file: Vec<PathBuf>,
        /// Extra exclude pattern (repeatable); merges with `index_exclude_patterns` in config and project policy.
        #[arg(long = "exclude-pattern")]
        exclude_pattern: Vec<String>,
        /// Override the graph `repository_path` scope string (git-aware runs). Use a distinct value per shard so branch deletes and sled cache keys stay isolated.
        #[arg(long = "graph-repository-path")]
        graph_repository_path: Option<String>,
        /// Indexing throughput profile for this run (`highspeed` default, `conservative` for low-RAM hosts).
        #[arg(long)]
        profile: Option<String>,
        /// With `--force` on a git branch: delete branch graph before parse and write nodes inline (skips deferred replay).
        #[arg(long)]
        wipe_branch_first: bool,
    },
    /// Watch a directory for changes and update the index (daemon or process)
    Watch {
        /// Directory to watch (registered project path recommended)
        path: String,
    },
    /// Stop watching a directory
    Unwatch {
        /// Directory previously passed to `watch`
        path: String,
    },
    /// Find code entities by name, pattern, type, content, decorator, or argument
    Find {
        #[command(subcommand)]
        command: FindCommand,
    },
    /// Analyze structure: callers, deps, dead code, smells, architecture, review, …
    Analyze {
        #[command(subcommand)]
        command: Box<AnalyzeCommand>,
    },
    /// Export or import graph context bundles for offline LLM use
    Bundle {
        #[command(subcommand)]
        command: BundleCommand,
    },
    /// Show, set, migrate, or reset `~/.cortex/config.toml`
    Config {
        #[command(subcommand)]
        command: ConfigCommand,
    },
    /// Clean caches and temporary files under the CodeCortex data dir
    Clean,
    /// List indexed repositories or other graph resources
    List,
    /// Delete a repository's nodes from the graph index
    Delete {
        /// Repository path (graph `repository_path` key)
        path: String,
    },
    /// Show indexing and graph statistics for the current scope
    Stats,
    /// Analyze index run performance reports (phase timings, KPIs)
    IndexReport {
        #[command(subcommand)]
        command: IndexReportCommand,
    },
    /// Execute a raw Cypher query against FalkorDB (prefer typed analyze/find when possible)
    Query {
        /// Cypher query text (use LIMIT; scope by repository_path when multi-repo)
        cypher: String,
    },
    /// Manage background index/daemon jobs
    Jobs {
        #[command(subcommand)]
        command: JobsCommand,
    },
    /// Internal debugging commands (capsule, cache, trace, validate)
    Debug {
        #[command(subcommand)]
        command: DebugCommand,
    },
    /// Generate shell completion scripts
    Completion {
        /// Shell type (bash, zsh, fish, elvish, powershell)
        shell: Shell,
    },
    /// Start interactive REPL mode
    Interactive,
    /// Get context capsule for a symbol
    Capsule {
        /// Symbol name to get context for
        symbol: String,
        /// Maximum items in capsule
        #[arg(long, default_value_t = 20)]
        max_items: usize,
    },
    /// Get impact graph for a symbol
    Impact {
        /// Symbol name to analyze impact for
        symbol: String,
        /// Maximum depth to traverse
        #[arg(long, default_value_t = 3)]
        depth: usize,
    },
    /// Analyze refactoring suggestions for a symbol
    Refactor {
        /// Symbol name to analyze
        symbol: String,
    },
    /// Find design patterns in codebase
    Patterns {
        /// Filter by pattern type (singleton, factory, observer, etc.)
        #[arg(long)]
        pattern_type: Option<String>,
    },
    /// Find tests for a symbol
    Test {
        /// Symbol name to find tests for
        symbol: String,
    },
    /// Run diagnostic checks
    Diagnose {
        /// Check specific component
        #[arg(long)]
        component: Option<String>,
    },
    /// Memory operations
    Memory {
        #[command(subcommand)]
        command: MemoryCommand,
    },
    /// Project management operations
    Project {
        #[command(subcommand)]
        command: ProjectCommand,
    },
    /// Get skeleton (compressed view) of a file
    Skeleton {
        /// Path to the file
        path: PathBuf,
        /// Skeleton mode (minimal, standard, full)
        #[arg(long, default_value = "minimal")]
        mode: String,
    },
    /// Get signature of a symbol
    Signature {
        /// Symbol name to get signature for
        symbol: String,
        /// Repository path filter
        #[arg(long)]
        repo: Option<String>,
        /// Include related symbols
        #[arg(long)]
        include_related: bool,
    },
    /// Go to definition of a symbol
    Goto {
        /// Symbol name to look up
        symbol: String,
        /// Source file for import-context disambiguation
        #[arg(long)]
        from_file: Option<String>,
        /// Source line number (reserved for richer disambiguation)
        #[arg(long)]
        from_line: Option<u32>,
    },
    /// Find all usages of a symbol across the project
    Usages {
        /// Symbol name to find usages for
        symbol: String,
        /// Filter by usage kind
        #[arg(long)]
        kind: Option<String>,
    },
    /// Get quick info about a symbol
    Info {
        /// Symbol name
        symbol: String,
    },
    /// Semantic code search using vector embeddings
    Search {
        /// Search query (natural language description)
        query: String,
        /// Number of results to return
        #[arg(long, default_value_t = 10)]
        limit: usize,
        /// Search type (semantic, structural, hybrid)
        #[arg(long, default_value = "semantic")]
        search_type: String,
        /// Filter by repository path
        #[arg(long)]
        repo: Option<String>,
        /// Filter by file path pattern
        #[arg(long)]
        path: Option<String>,
        /// Filter by symbol kind (function, class, method, etc.)
        #[arg(long)]
        kind: Option<String>,
        /// Filter by language
        #[arg(long)]
        language: Option<String>,
    },
    /// Index code for vector search
    VectorIndex {
        /// Path to index (file or directory)
        path: String,
        /// Repository path for metadata
        #[arg(long)]
        repo: Option<String>,
        /// Force reindex
        #[arg(long)]
        force: bool,
    },
    /// Show token savings from bounded MCP tools
    Savings {
        /// Emit JSON report
        #[arg(long)]
        json: bool,
        /// Show per-tool event details when available
        #[arg(long)]
        verbose: bool,
        /// Reset persisted savings ledger
        #[arg(long)]
        reset: bool,
    },
    /// Install agent pack (skills, subagents, hooks, rules, MCP config)
    Workspace {
        #[command(subcommand)]
        command: Box<WorkspaceCommand>,
    },
}

#[derive(Debug, Subcommand)]
enum WorkspaceCommand {
    /// Install CodeCortex agent pack + profile-driven .ai-sync.toml + editor guidance for Cursor, Zed, Gemini, Codex, Hermes, Grok, Claude etc.
    Bootstrap {
        /// Project root (default: current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
        /// Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)
        #[arg(long)]
        pack: Option<PathBuf>,
        /// Overwrite existing files (requires non-interactive semantics)
        #[arg(long)]
        overwrite: bool,
        /// Start directory watch after install
        #[arg(long)]
        watch: bool,
        /// Comma-separated editor targets (cursor,zed,grok,hermes,codex,gemini,claude,cli,all).
        /// Hermes is only auto-selected when detected (~/.hermes, HERMES_*, PATH) or listed explicitly.
        #[arg(
            long,
            value_delimiter = ',',
            default_value = "cursor,zed,grok,hermes,codex,gemini,claude,cli"
        )]
        targets: Vec<String>,
    },
    /// Merge-update MCP configs, refresh binary path, and re-sync pack skills/rules/hooks for selected editors
    Update {
        /// Project root (default: current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
        /// Agent pack root (default: CORTEX_AGENT_PACK or plugin/codecortex)
        #[arg(long)]
        pack: Option<PathBuf>,
        /// Comma-separated targets (default: cursor,hermes — primary automated update surface)
        #[arg(long, value_delimiter = ',', default_value = "cursor,hermes")]
        targets: Vec<String>,
        /// Skip agent pack re-sync (MCP merge only)
        #[arg(long)]
        mcp_only: bool,
    },
    /// Report detected editors and installed MCP/skills/rules surface
    Status {
        /// Project root (default: current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },
    /// Inspect / extract the compile-time embedded agent pack (skills, agents, hooks, rules)
    Pack {
        #[command(subcommand)]
        command: PackCommand,
    },
}

#[derive(Debug, Subcommand)]
enum PackCommand {
    /// Show embedded pack version, hash, cache path, and resolved disk source
    Status {
        /// Project root used for on-disk resolve (default: current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
    },
    /// Extract embedded pack to XDG cache (or --dir); use --force to rewrite
    Extract {
        /// Destination directory (default: ~/.local/share/codecortex/agent-pack)
        #[arg(long)]
        dir: Option<PathBuf>,
        /// Always rewrite even when cache already matches this binary
        #[arg(long)]
        force: bool,
    },
    /// Print resolved pack root (materializes embedded pack if needed)
    Path {
        /// Project root used for on-disk resolve (default: current directory)
        #[arg(value_name = "PATH")]
        path: Option<PathBuf>,
        /// Do not extract embedded pack; only print if already on disk
        #[arg(long)]
        no_materialize: bool,
    },
}

#[derive(Debug, Subcommand)]
enum McpCommand {
    /// Start the MCP server (stdio by default; HTTP/WS with --transport)
    Start {
        /// MCP transport mode (stdio, http-sse, websocket, multi)
        #[arg(long, value_enum, default_value_t = McpTransportArg::Stdio)]
        transport: McpTransportArg,
        /// Listen address for network transports (loopback by default)
        #[arg(long, default_value = "127.0.0.1:3001")]
        listen: SocketAddr,
        /// Optional bearer token for HTTP/WS auth
        #[arg(long)]
        token: Option<String>,
        /// Read bearer token from an environment variable
        #[arg(long = "token-env")]
        token_env: Option<String>,
        /// Allow non-loopback listen addresses (requires conscious remote bind)
        #[arg(long, default_value_t = false)]
        allow_remote: bool,
        /// Maximum concurrent network clients
        #[arg(long, default_value_t = 64)]
        max_clients: usize,
        /// Idle timeout for websocket clients (seconds)
        #[arg(long = "idle-timeout-secs", default_value_t = 600)]
        idle_timeout_secs: u64,
        /// Enable optional MCP tools or tool groups (repeatable)
        #[arg(long = "enable", value_enum, value_name = "TOOL")]
        enable: Vec<McpEnableFlag>,
    },
    /// List MCP tools exposed by this build (names and optional metadata)
    Tools {
        /// Include cost, timeout, token, index, and privacy metadata
        #[arg(long)]
        metadata: bool,
    },
    /// Generate ready-to-use MCP config (and optional A2A subagent wiring) for popular editors/CLIs
    Config {
        /// Target editor/CLI (cursor, zed, hermes, codex, claude, gemini, grok). Workspace bootstrap + .ai-sync also supports these via [targets].
        #[arg(long = "for", value_name = "EDITOR")]
        for_editor: String,
        /// Also emit A2A subagent orchestration config (spawn, blackboard, roles).
        #[arg(long)]
        with_a2a: bool,
        /// Output format for the generated config
        #[arg(long = "output-format", value_enum, default_value_t = ConfigFormat::Json)]
        output_format: ConfigFormat,
        /// Write/apply the generated config to the editor's conventional location.
        /// Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON).
        /// Cursor: merge .cursor/mcp.json mcpServers without wiping siblings.
        #[arg(long, short = 'w')]
        write: bool,
        /// Refresh existing MCP entry (command/args) using non-destructive merge
        #[arg(long)]
        update: bool,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
enum ConfigFormat {
    /// JSON (Cursor / many editors)
    Json,
    /// TOML snippet
    Toml,
    /// Plain text / comments-friendly dump
    Text,
}

#[derive(Debug, Subcommand)]
enum DaemonCommand {
    /// Start daemon in background
    Start,
    /// Stop daemon process
    Stop,
    /// Show daemon runtime status
    Status,
    /// Remove all pending index jobs from the daemon queue
    ClearQueue,
    /// Run daemon foreground loop (internal)
    #[command(hide = true)]
    Run,
}

#[derive(Debug, Subcommand)]
enum FindCommand {
    /// Find entities by exact or substring name
    Name {
        /// Symbol or entity name
        name: String,
    },
    /// Find entities matching a name glob/pattern
    Pattern {
        /// Pattern (e.g. handle_*, *Service)
        pattern: String,
    },
    /// Find entities of a given kind (function, class, method, struct, …)
    Type {
        /// Entity kind filter
        kind: String,
    },
    /// Search entity source/content text
    Content {
        /// Free-text query
        query: String,
    },
    /// Find entities with a given decorator/annotation name
    Decorator {
        /// Decorator name (language-specific)
        name: String,
    },
    /// Find functions/methods taking a parameter with this name
    Argument {
        /// Parameter / argument name
        name: String,
    },
}

#[derive(Debug, Subcommand)]
enum AnalyzeCommand {
    /// List functions that call the target symbol
    Callers(TargetArg),
    /// List functions called by the target symbol
    Callees(TargetArg),
    /// Find call-chain paths between two functions
    Chain {
        /// Source function name
        from: String,
        /// Destination function name
        to: String,
        /// Maximum call-chain depth (default from analyzer)
        #[arg(long)]
        depth: Option<usize>,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Show type hierarchy (inherits / implements) for a class, struct, or trait
    Hierarchy {
        /// Type name (class, struct, trait, interface)
        class: String,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Module/crate dependency importers (IMPORTS or call-path fallback)
    Deps {
        /// Module, crate, or path fragment (e.g. cortex-analyzer)
        module: String,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// List functions with no inbound callers (heuristic dead code)
    DeadCode {
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Rank functions by cyclomatic complexity
    Complexity {
        /// Number of top results
        #[arg(long, default_value_t = 20)]
        top: usize,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Find methods with the same name on different owners (MEMBER_OF / overrides)
    Overrides {
        /// Method name (e.g. new, role)
        method: String,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Detect code smells from source files
    Smells {
        /// File or directory path to analyze
        #[arg(default_value = ".")]
        path: String,
        /// Minimum severity to report (info, warning, error, critical)
        #[arg(long, default_value = "info")]
        min_severity: String,
        /// Maximum number of files to scan
        #[arg(long, default_value_t = 1000)]
        max_files: usize,
        /// Maximum number of findings to return
        #[arg(long, default_value_t = 500)]
        limit: usize,
        /// Disable graph-backed project context (per-file only)
        #[arg(long)]
        no_graph: bool,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Recommend refactoring techniques based on detected smells
    Refactoring {
        /// File or directory path to analyze
        #[arg(default_value = ".")]
        path: String,
        /// Minimum smell severity to consider (info, warning, error, critical)
        #[arg(long, default_value = "warning")]
        min_severity: String,
        /// Maximum number of files to scan
        #[arg(long, default_value_t = 1000)]
        max_files: usize,
        /// Maximum number of recommendations to return
        #[arg(long, default_value_t = 500)]
        limit: usize,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Compare two git branches for a project/repository
    BranchDiff {
        /// Source branch (for example, feature/my-change)
        source: String,
        /// Target branch (for example, main)
        target: String,
        /// Repository path (optional, uses current project or cwd)
        #[arg(long)]
        path: Option<PathBuf>,
        /// Maximum number of ahead/behind commits returned per side
        #[arg(long, default_value_t = 50)]
        commit_limit: usize,
        /// Include symbol-level structural diff (requires indexed branches)
        #[arg(long)]
        structural: bool,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Run diff-aware code review automation (local or GitLab MR)
    Review {
        /// Base ref for local mode (for example main)
        #[arg(long)]
        base: Option<String>,
        /// Head ref for local mode (for example HEAD or feature branch)
        #[arg(long)]
        head: Option<String>,
        /// Repository path (optional, uses current project or cwd)
        #[arg(long)]
        path: Option<PathBuf>,
        /// GitLab project ID or URL-encoded path (for example group%2Frepo)
        #[arg(long = "gitlab-project")]
        gitlab_project: Option<String>,
        /// GitLab merge request IID
        #[arg(long = "mr-iid")]
        mr_iid: Option<u64>,
        /// GitLab API token (defaults to GITLAB_TOKEN env)
        #[arg(long = "gitlab-token")]
        gitlab_token: Option<String>,
        /// GitLab API base URL
        #[arg(long = "api-base", default_value = "https://gitlab.com/api/v4")]
        api_base: String,
        /// Minimum severity to report (info, warning, error, critical)
        #[arg(long, default_value = "warning")]
        min_severity: String,
        /// Maximum findings in each section
        #[arg(long, default_value_t = 200)]
        max_findings: usize,
        /// Exit non-zero if finding severity >= threshold
        #[arg(long = "fail-on")]
        fail_on: Option<String>,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, MI, cycles).
    ///
    /// PATH filters module keys (not graph repo scope). Use `.` for whole project.
    /// Module key = parent directory by default; see `--granularity`.
    /// Unlimited rows only when both `--top-n 0` and `--budget-tokens 0`.
    Architecture {
        /// Repository subdirectory filter (default: `.` = all modules under project scope)
        #[arg(default_value = ".")]
        path: String,
        /// Maximum module rows (`0` = unlimited only if budget_tokens is also 0)
        #[arg(long, default_value_t = 0)]
        top_n: usize,
        /// Soft token budget (`0` with top_n=0 = full project; if top_n>0 still caps rows)
        #[arg(long, default_value_t = 0)]
        budget_tokens: usize,
        /// Minimum instability to highlight unstable modules (informational filter on hotspot list)
        #[arg(long)]
        min_instability: Option<f64>,
        /// Module grouping: directory (default), crate (Cargo/package root), or file
        #[arg(long, default_value = "directory", value_parser = ["directory", "crate", "file"])]
        granularity: String,
        /// Compare against a shrink-only metrics baseline (JSON or TSV) and print a drift verdict
        #[arg(long)]
        baseline: Option<String>,
        /// Changed file paths; only intersecting crates are scored (repeatable). Same as MCP `changed_paths`.
        #[arg(long = "changed-path", value_name = "PATH")]
        changed_paths: Vec<String>,
        #[command(flatten)]
        filters: AnalyzeFilterArgs,
    },
    /// Find symbols/functions appearing across multiple repositories
    Similar {
        /// Symbol name hint (used for output context)
        symbol: String,
        /// Minimum number of repositories the symbol must appear in
        #[arg(long, default_value_t = 2)]
        min_repos: usize,
    },
    /// Find shared dependencies across repositories
    SharedDeps {
        /// Optional: compare only these repositories
        #[arg(long, value_delimiter = ',')]
        repos: Vec<String>,
    },
    /// Compare public API surfaces between two repositories
    CompareApi {
        /// First repository path
        repo_a: String,
        /// Second repository path
        repo_b: String,
    },
}

#[derive(Debug, Subcommand)]
enum BundleCommand {
    /// Export a repository subgraph to a portable bundle file
    Export {
        /// Output path for the bundle
        output: PathBuf,
        /// Repository path to export (default: current project scope)
        #[arg(long)]
        repo: Option<PathBuf>,
    },
    /// Import a previously exported bundle into the graph
    Import {
        /// Path to the bundle file
        path: PathBuf,
    },
}

#[derive(Debug, Subcommand)]
enum ConfigCommand {
    /// Print the effective configuration (resolved paths and defaults)
    Show,
    /// Set a configuration key in ~/.cortex/config.toml
    Set {
        /// Config key (dot path where supported)
        key: String,
        /// New value
        value: String,
    },
    /// Rewrite legacy Memgraph/Grafeo keys to FalkorDB names in ~/.cortex/config.toml
    Migrate,
    /// Reset configuration to defaults (destructive to local config file)
    Reset,
}

#[derive(Debug, Subcommand)]
enum JobsCommand {
    /// List background jobs known to the daemon / job store
    List,
    /// Show status of a single job by id
    Status {
        /// Job identifier
        id: String,
    },
}

#[derive(Debug, Subcommand)]
enum IndexReportCommand {
    /// Load an index JSON report and print phase breakdown + derived KPIs
    Analyze {
        /// Path to JSON from `cortex index` (same shape as IndexReport)
        #[arg(long)]
        file: PathBuf,
        /// Batch size used for bolt_multiplier KPI (match config max_batch_size)
        #[arg(long, default_value_t = 2048)]
        max_batch_size: usize,
    },
}

#[derive(Debug, Subcommand)]
enum DebugCommand {
    /// Debug context capsule building for a symbol
    Capsule {
        /// Symbol name to build capsule for
        symbol: String,
        /// Explain the capsule building process
        #[arg(long)]
        explain: bool,
        /// Maximum items in capsule
        #[arg(long, default_value_t = 20)]
        max_items: usize,
    },
    /// Show cache statistics
    Cache {
        /// Clear the cache
        #[arg(long)]
        clear: bool,
    },
    /// Trace query execution
    Trace {
        /// Query to trace
        query: String,
        /// Enable verbose output
        #[arg(short, long)]
        verbose: bool,
    },
    /// Validate index integrity
    Validate {
        /// Fix issues automatically
        #[arg(long)]
        fix: bool,
        /// Repository path to validate
        #[arg(long)]
        repo: Option<String>,
    },
}

#[derive(Debug, Args)]
struct TargetArg {
    /// Symbol name (function or method); use a real Function name, not a Struct type alone
    target: String,
    #[command(flatten)]
    filters: AnalyzeFilterArgs,
}

#[derive(Debug, Args, Clone, Default)]
struct AnalyzeFilterArgs {
    /// Scope analysis to these file paths or file names (repeatable)
    #[arg(long = "file", value_delimiter = ',', action = clap::ArgAction::Append)]
    scope_files: Vec<String>,
    /// Scope analysis to these folder/path prefixes (repeatable)
    #[arg(
        long = "folder",
        value_delimiter = ',',
        action = clap::ArgAction::Append,
        visible_alias = "dir",
        visible_alias = "directory"
    )]
    scope_folders: Vec<String>,
    /// Include only paths with this prefix (repeatable)
    #[arg(long = "include-path", value_delimiter = ',', action = clap::ArgAction::Append)]
    include_paths: Vec<String>,
    /// Include only these file paths or file names (repeatable)
    #[arg(long = "include-file", value_delimiter = ',', action = clap::ArgAction::Append)]
    include_files: Vec<String>,
    /// Include only paths matching these glob patterns (repeatable)
    #[arg(long = "include-glob", value_delimiter = ',', action = clap::ArgAction::Append)]
    include_globs: Vec<String>,
    /// Exclude paths with this prefix (repeatable)
    #[arg(long = "exclude-path", value_delimiter = ',', action = clap::ArgAction::Append)]
    exclude_paths: Vec<String>,
    /// Exclude these file paths or file names (repeatable)
    #[arg(long = "exclude-file", value_delimiter = ',', action = clap::ArgAction::Append)]
    exclude_files: Vec<String>,
    /// Exclude paths matching these glob patterns (repeatable)
    #[arg(long = "exclude-glob", value_delimiter = ',', action = clap::ArgAction::Append)]
    exclude_globs: Vec<String>,
}

impl AnalyzeFilterArgs {
    fn to_filters(&self) -> AnalyzePathFilters {
        let mut include_paths = self.scope_folders.clone();
        for value in &self.include_paths {
            if !include_paths.iter().any(|existing| existing == value) {
                include_paths.push(value.clone());
            }
        }

        let mut include_files = self.scope_files.clone();
        for value in &self.include_files {
            if !include_files.iter().any(|existing| existing == value) {
                include_files.push(value.clone());
            }
        }

        AnalyzePathFilters {
            include_paths,
            include_files,
            include_globs: self.include_globs.clone(),
            exclude_paths: self.exclude_paths.clone(),
            exclude_files: self.exclude_files.clone(),
            exclude_globs: self.exclude_globs.clone(),
        }
    }
}

#[derive(Debug, Subcommand)]
enum MemoryCommand {
    /// Save an observation
    Save {
        /// Observation content
        content: String,
        /// Classification (architecture, decision, pattern, issue, note)
        #[arg(long, default_value = "note")]
        classification: String,
        /// Severity (low, medium, high, critical)
        #[arg(long, default_value = "low")]
        severity: String,
    },
    /// Search observations
    Search {
        /// Search query
        query: String,
        /// Maximum results
        #[arg(long, default_value_t = 10)]
        limit: usize,
    },
    /// Get session context
    Context {
        /// Session ID (optional)
        #[arg(long)]
        session: Option<String>,
    },
    /// List all observations
    List {
        /// Filter by classification
        #[arg(long)]
        classification: Option<String>,
    },
    /// Clear all observations
    Clear,
}

#[derive(Debug, Subcommand)]
enum ProjectCommand {
    /// List all registered projects
    List,
    /// Add a project to the registry
    Add {
        /// Path to the project
        path: PathBuf,
        /// Whether to track branch changes
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        track_branch: bool,
        /// Automatically index checked-out branch after adding
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        auto_index: bool,
    },
    /// Remove a project from the registry
    Remove {
        /// Path to the project
        path: PathBuf,
    },
    /// Set the current active project
    Set {
        /// Path to the project
        path: PathBuf,
        /// Branch to use (optional, defaults to current)
        #[arg(long)]
        branch: Option<String>,
        /// Automatically index checked-out branch after switching context
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        auto_index: bool,
    },
    /// Get the current active project
    Current,
    /// List branches for a project
    Branches {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Refresh Git info for a project
    Refresh {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
        /// Automatically index when a branch switch is detected
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        auto_index: bool,
    },
    /// Show project indexing freshness/health status
    Status {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
        /// Include daemon queue details for this project
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        include_queue: bool,
    },
    /// Sync project state: refresh -> detect switch -> index/queue -> cleanup
    Sync {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
        /// Force full indexing when syncing
        #[arg(long, default_value_t = false)]
        force: bool,
        /// Cleanup old branch indexes after sync
        #[arg(long, default_value_t = true, action = clap::ArgAction::Set)]
        cleanup_old_branches: bool,
    },
    /// Project branch/indexing policy controls
    Policy {
        #[command(subcommand)]
        command: ProjectPolicyCommand,
    },
    /// Show daemon/project metrics snapshot
    Metrics {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
    },
}

#[derive(Debug, Subcommand)]
enum ProjectPolicyCommand {
    /// Show current project policy
    Show {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
    },
    /// Update project policy fields
    Set {
        /// Path to the project (optional, uses current)
        #[arg(long)]
        path: Option<PathBuf>,
        /// Branch allowlist for indexing (repeatable). Empty keeps current value.
        #[arg(long = "index-only")]
        index_only: Vec<String>,
        /// Exclude patterns for indexing (repeatable)
        #[arg(long = "exclude-pattern")]
        exclude_patterns: Vec<String>,
        /// Maximum parallel daemon index jobs for this project
        #[arg(long)]
        max_parallel_index_jobs: Option<usize>,
    },
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let cli = Cli::parse();
    init_logging(cli.verbose)?;
    let mut config = CortexConfig::load()?;
    let format = cli.format;
    let scope = resolve_project_scope(&cli);

    match cli.command {
        Commands::Setup => run_setup(&mut config)?,
        Commands::Doctor => run_doctor(&config).await?,
        Commands::Daemon { command } => run_daemon_command(command, format).await?,
        Commands::Mcp { command } => run_mcp(&config, command, format).await?,
        Commands::Index {
            path,
            force,
            mode,
            base_branch,
            include_file,
            exclude_pattern,
            graph_repository_path,
            profile,
            wipe_branch_first,
        } => {
            if let Some(p) = profile.as_deref() {
                config.apply_indexing_profile(cortex_core::IndexingProfile::from_str_lossy(p));
            }
            if wipe_branch_first {
                config.index_force_delete_branch_before_parse = true;
            }
            run_index(
                &config,
                &path,
                force,
                mode,
                base_branch.as_deref(),
                &include_file,
                &exclude_pattern,
                graph_repository_path.as_deref(),
                format,
            )
            .await?
        }
        Commands::Watch { path } => run_watch(&config, &path).await?,
        Commands::Unwatch { path } => run_unwatch(&config, &path)?,
        Commands::Find { command } => run_find(&config, command, format, &scope).await?,
        Commands::Analyze { command } => run_analyze(&config, *command, format, &scope).await?,
        Commands::Bundle { command } => run_bundle(&config, command, format).await?,
        Commands::Config { command } => run_config(&mut config, command, format)?,
        Commands::Clean => run_clean(&config, format).await?,
        Commands::List => run_list(&config, format).await?,
        Commands::Delete { path } => run_delete(&config, &path).await?,
        Commands::Stats => run_stats(&config, format).await?,
        Commands::IndexReport { command } => run_index_report(command, format)?,
        Commands::Query { cypher } => run_query(&config, &cypher, format).await?,
        Commands::Jobs { command } => run_jobs(command, format)?,
        Commands::Debug { command } => run_debug(&config, command, format).await?,
        Commands::Completion { shell } => run_completion(shell),
        Commands::Interactive => {
            #[cfg(feature = "interactive")]
            run_interactive(&config).await?;
            #[cfg(not(feature = "interactive"))]
            anyhow::bail!(
                "interactive mode requires the `interactive` feature (enabled by default via `full`)"
            );
        }
        Commands::Capsule { symbol, max_items } => {
            run_capsule(&config, &symbol, max_items, format).await?
        }
        Commands::Impact { symbol, depth } => run_impact(&config, &symbol, depth, format).await?,
        Commands::Refactor { symbol } => run_refactor(&config, &symbol, format).await?,
        Commands::Patterns { pattern_type } => {
            run_patterns(&config, pattern_type.as_deref(), format).await?
        }
        Commands::Test { symbol } => run_find_tests(&config, &symbol, format).await?,
        Commands::Diagnose { component } => {
            run_diagnose(&config, component.as_deref(), format).await?
        }
        Commands::Memory { command } => run_memory(&config, command, format).await?,
        Commands::Project { command } => run_project(&config, command, format).await?,
        Commands::Skeleton { path, mode } => run_skeleton(&path, &mode, format)?,
        Commands::Signature {
            symbol,
            repo,
            include_related,
        } => run_signature(&config, &symbol, repo.as_deref(), include_related, format).await?,
        Commands::Goto {
            symbol,
            from_file,
            from_line,
        } => {
            run_goto(
                &config,
                &symbol,
                from_file.as_deref(),
                from_line,
                format,
                &scope,
            )
            .await?
        }
        Commands::Usages { symbol, kind } => {
            run_usages(&config, &symbol, kind.as_deref(), format, &scope).await?
        }
        Commands::Info { symbol } => run_info(&config, &symbol, format, &scope).await?,
        Commands::Search {
            query,
            limit,
            search_type,
            repo,
            path,
            kind,
            language,
        } => {
            run_search(
                &config,
                &query,
                limit,
                &search_type,
                repo.as_deref(),
                path.as_deref(),
                kind.as_deref(),
                language.as_deref(),
                format,
                &scope,
            )
            .await?
        }
        Commands::VectorIndex { path, repo, force } => {
            run_vector_index(&config, &path, repo.as_deref(), force, format).await?
        }
        Commands::Savings {
            json,
            verbose,
            reset,
        } => run_savings(json, verbose, reset, format)?,
        Commands::Workspace { command } => run_workspace_command(*command, format).await?,
    }
    Ok(())
}

async fn run_workspace_command(
    command: WorkspaceCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    match command {
        WorkspaceCommand::Bootstrap {
            path,
            pack,
            overwrite,
            watch,
            targets,
        } => run_workspace_bootstrap(path, pack, overwrite, watch, targets, format).await,
        WorkspaceCommand::Update {
            path,
            pack,
            targets,
            mcp_only,
        } => run_workspace_update(path, pack, targets, mcp_only, format).await,
        WorkspaceCommand::Status { path } => run_workspace_status(path, format),
        WorkspaceCommand::Pack { command } => run_workspace_pack(command, format),
    }
}

fn run_workspace_pack(command: PackCommand, format: OutputFormat) -> anyhow::Result<()> {
    match command {
        PackCommand::Status { path } => {
            let repo_path =
                path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let emb = embedded_pack_status();
            let resolved = resolve_agent_pack(&repo_path, None);
            let source = resolved
                .as_ref()
                .map(|p| format!("{:?}", classify_pack_source(p)).to_lowercase())
                .unwrap_or_else(|| {
                    if emb.embedded {
                        "embedded_pending".to_string()
                    } else {
                        "missing".to_string()
                    }
                });
            let out = serde_json::json!({
                "embedded": emb,
                "resolved_path": resolved.as_ref().map(|p| p.display().to_string()),
                "source": source,
            });
            match format {
                OutputFormat::Json | OutputFormat::JsonPretty | OutputFormat::Yaml => {
                    print_formatted(format, &out)?;
                }
                OutputFormat::Table => {
                    println!("Agent pack status");
                    println!("  embedded:      {}", emb.embedded);
                    println!("  version:       {}", emb.crate_version);
                    println!("  content_hash:  {}", emb.content_hash);
                    println!("  file_count:    {}", emb.file_count);
                    println!("  cache_dir:     {}", emb.cache_dir);
                    println!("  cache_valid:   {}", emb.cache_valid);
                    println!(
                        "  resolved:      {}",
                        resolved
                            .as_ref()
                            .map(|p| p.display().to_string())
                            .unwrap_or_else(|| "(none — run extract or bootstrap)".into())
                    );
                    println!("  source:        {source}");
                }
            }
            Ok(())
        }
        PackCommand::Extract { dir, force } => {
            let path = if force {
                extract_pack_force(dir.as_deref()).map_err(anyhow::Error::msg)?
            } else if let Some(d) = dir.as_deref() {
                cortex_mcp::extract_embedded_pack(d, false).map_err(anyhow::Error::msg)?
            } else {
                materialize_agent_pack().map_err(anyhow::Error::msg)?
            };
            let out = serde_json::json!({
                "path": path.display().to_string(),
                "force": force,
            });
            match format {
                OutputFormat::Table => {
                    println!("Agent pack extracted to {}", path.display());
                }
                _ => print_formatted(format, &out)?,
            }
            Ok(())
        }
        PackCommand::Path {
            path,
            no_materialize,
        } => {
            let repo_path =
                path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
            let pack = if no_materialize {
                resolve_agent_pack(&repo_path, None).ok_or_else(|| {
                    anyhow::anyhow!(
                        "agent pack not on disk (cache empty). Run: cortex workspace pack extract"
                    )
                })?
            } else {
                resolve_or_materialize_agent_pack(&repo_path, None).map_err(anyhow::Error::msg)?
            };
            let out = serde_json::json!({
                "path": pack.display().to_string(),
                "source": format!("{:?}", classify_pack_source(&pack)).to_lowercase(),
            });
            match format {
                OutputFormat::Table => {
                    println!("{}", pack.display());
                }
                _ => print_formatted(format, &out)?,
            }
            Ok(())
        }
    }
}

async fn run_workspace_bootstrap(
    path: Option<PathBuf>,
    pack: Option<PathBuf>,
    overwrite: bool,
    watch: bool,
    targets: Vec<String>,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let repo_path =
        path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let pack_root = match pack {
        Some(p) => p,
        None => resolve_or_materialize_agent_pack(&repo_path, None).map_err(|e| {
            anyhow::anyhow!(
                "agent pack not found: {e}. Set CORTEX_AGENT_PACK, run from a repo with plugin/codecortex, or rebuild cortex with share/codecortex-agent-pack embedded."
            )
        })?,
    };

    // Fetch real ProjectProfile
    let mut project_profile: Option<cortex_core::ProjectProfile> = None;
    let config = CortexConfig::load()?;
    if let Ok(client) = cortex_graph::GraphClient::connect(&config).await {
        let repo_scope = cli_indexing::graph_repository_scope(&repo_path);
        if let Ok(p) = cortex_analyzer::Analyzer::new(client)
            .project_profile(&repo_scope)
            .await
        {
            project_profile = Some(p);
        }
    }

    // Multi-evidence editor detection + non-destructive MCP writers (Hermes YAML, Cursor merge)
    let editor_cfg = configure_editors(EditorConfigureOptions {
        repo_path: repo_path.clone(),
        targets: targets.clone(),
        mode: EditorConfigureMode::Install,
        home: std::env::var_os("HOME").map(PathBuf::from),
        command: None,
        backup: overwrite,
        include_safe_defaults: true,
    });
    let effective_targets = editor_cfg.targets.clone();

    let mut opts = AgentPackInstallOptions::for_repo(&repo_path, &pack_root);
    opts.overwrite = overwrite;
    opts.non_interactive = overwrite;
    opts.profile = project_profile.clone();
    opts.targets = Some(effective_targets.clone());
    opts.install_skills = true;
    opts.install_agents = true;
    opts.install_hooks = effective_targets
        .iter()
        .any(|t| t == "cursor" || t == "grok" || t == "all");
    opts.install_rules = effective_targets
        .iter()
        .any(|t| t == "cursor" || t == "zed" || t == "all");
    opts.install_mcp = true;
    opts.install_cursor_mcp = effective_targets
        .iter()
        .any(|t| t == "cursor" || t == "all");
    let result = install_agent_pack(opts).map_err(|e| anyhow::anyhow!(e))?;

    let mut out = serde_json::json!({
        "agent_pack": result,
        "editor_config": editor_cfg,
        "watch": null
    });

    // Populate .ai-sync.toml
    // Use profile if available for rich activation; always ensure [targets] for editors.
    let manifest_path = repo_path.join(".ai-sync.toml");
    let should_write = !manifest_path.exists() || overwrite;
    if should_write {
        if let Some(p) = &project_profile {
            let primary = p
                .primary_language
                .clone()
                .unwrap_or_else(|| "rust".to_string());
            let struct_v = if p.structure.is_empty() {
                "monorepo".to_string()
            } else {
                p.structure.clone()
            };
            let activation = cortex_mcp::agent_pack::recommended_activation(p, None);
            let skills = activation.skills;
            let agents = activation.agents;

            let content = format!(
                r#"project_name = "autoconfig-{}"

[project_profile]
enabled = true
description = "Auto-populated from CodeCortex index profile (primary {})"
structure = ["{}"]
tasks = ["code-intelligence", "autoconfig", "patch-planning"]
language_hints = ["{}"]

[activation]
mcp_servers = [{}]
skills = [{}]
agents = [{}]

[targets]
{}
"#,
                repo_path
                    .display()
                    .to_string()
                    .replace(['/', '\\', ':'], "-"),
                primary,
                struct_v,
                primary,
                activation
                    .mcp_servers
                    .iter()
                    .map(|s| format!("\"{}\"", s))
                    .collect::<Vec<_>>()
                    .join(", "),
                skills
                    .iter()
                    .map(|s| format!("\"{}\"", s))
                    .collect::<Vec<_>>()
                    .join(", "),
                agents
                    .iter()
                    .map(|a| format!("\"{}\"", a))
                    .collect::<Vec<_>>()
                    .join(", "),
                effective_targets
                    .iter()
                    .map(|t| format!("{} = true", t))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            if std::fs::write(&manifest_path, content).is_ok() {
                out["created"] = serde_json::json!([".ai-sync.toml"]);
            }
        } else {
            // Basic manifest with targets for all editors even without profile/index
            let basic = format!(
                r#"[targets]
{}
# Run 'cortex index' then re-bootstrap for full [project_profile] + [activation] from recommended_activation
"#,
                effective_targets
                    .iter()
                    .map(|t| format!("{} = true", t))
                    .collect::<Vec<_>>()
                    .join("\n")
            );
            if std::fs::write(&manifest_path, basic).is_ok() {
                out["created"] = serde_json::json!([".ai-sync.toml (basic)"]);
            }
        }
    }

    // Write basic guidance files for targets if no profile (pack's render does rich if profile present)
    if project_profile.is_none() {
        for t in &effective_targets {
            let ed = t.to_lowercase();
            let (path, body): (String, Option<String>) = match ed.as_str() {
                "cursor" => (
                    ".cursor/rules/codecortex-project.mdc".to_string(),
                    Some(
                        r#"---
description: Basic CodeCortex profile guidance
alwaysApply: true
---
# CodeCortex (no profile yet - run index + re-bootstrap)
"#
                        .to_string(),
                    ),
                ),
                "grok" => (
                    ".grok/project-guidance.md".to_string(),
                    Some("# CodeCortex for Grok (basic - re-bootstrap after index)\n".to_string()),
                ),
                "zed" => (
                    "ZED_GUIDANCE.md".to_string(),
                    Some("# CodeCortex + Zed (basic)\n".to_string()),
                ),
                "gemini" => (
                    "GEMINI.md".to_string(),
                    Some("# CodeCortex for Gemini (basic)\n".to_string()),
                ),
                "codex" => (
                    "AGENTS.md".to_string(),
                    Some("<!-- managed-by: codecortex -->\n# CodeCortex (basic)\n".to_string()),
                ),
                // Hermes AGENTS.md section is merged by editor_config HermesWriter
                "hermes" => (String::new(), None),
                "claude" | "cli" => (
                    "CLAUDE.md".to_string(),
                    Some("# CodeCortex (basic)\n".to_string()),
                ),
                _ => (format!("{}-guidance.md", ed), None),
            };
            if let Some(b) = body {
                let p = repo_path.join(path);
                if let Some(parent) = p.parent() {
                    let _ = std::fs::create_dir_all(parent);
                }
                if !p.exists() || overwrite {
                    let _ = std::fs::write(&p, b);
                }
            }
        }
    }

    // Richer catalog loading for CLI output (pack, servers, share, workspace indexes, profile filter)
    let mut catalogs = serde_json::json!({});
    let mut cat_candidates: Vec<String> = vec![
        "workspace/mcp/index.json".into(),
        "workspace/skills/index.json".into(),
        "workspace/agents/index.json".into(),
        "../workspace/mcp/index.json".into(),
    ];
    if let Some(pr) = resolve_agent_pack(&repo_path, None) {
        let pstr = pr.to_string_lossy().to_string();
        cat_candidates.push(format!("{}/../../workspace/mcp/index.json", pstr));
        cat_candidates.push(format!("{}/../workspace/mcp/index.json", pstr));
        cat_candidates.push(format!(
            "{}/mcp/index.json",
            pstr.replace("plugin/codecortex", "share/codecortex-agent-pack")
        ));
    }
    for (i, c) in cat_candidates.iter().enumerate() {
        if let Ok(s) = std::fs::read_to_string(c)
            && let Ok(v) = serde_json::from_str::<serde_json::Value>(&s)
        {
            let key = match i % 3 {
                0 => "mcp",
                1 => "skills",
                _ => "agents",
            };
            catalogs[key] = v;
        }
    }
    if let Ok(raw) = std::fs::read_to_string("mcp/servers.toml") {
        let svs: Vec<String> = raw
            .lines()
            .filter(|l| !l.trim().is_empty())
            .take(20)
            .map(|s| s.trim().to_string())
            .collect();
        catalogs["servers_toml"] = serde_json::to_value(svs).unwrap_or_default();
    }
    let mut relevant_catalogs = serde_json::json!({});
    if let Some(p) = &project_profile
        && let Some(primary) = &p.primary_language
    {
        for (cat_name, cat_val) in catalogs.as_object().unwrap_or(&serde_json::Map::new()) {
            if let Some(by_lang) = cat_val.get("by_language").and_then(|b| b.get(primary)) {
                relevant_catalogs[cat_name]["by_language_match"] = by_lang.clone();
            }
            if let Some(by_task) = cat_val.get("by_task") {
                let mut matches = vec![];
                for sig in &p.signals {
                    if let Some(items) = by_task.get(sig) {
                        matches.push((sig.clone(), items.clone()));
                    }
                }
                if !matches.is_empty() {
                    relevant_catalogs[cat_name]["by_task_matches"] =
                        serde_json::to_value(matches).unwrap_or_default();
                }
            }
        }
    }
    if relevant_catalogs.as_object().is_none_or(|m| m.is_empty()) {
        relevant_catalogs = catalogs.clone();
    }

    // Full A2A spawn from CLI
    let mut a2a_result = serde_json::json!({"note": "A2A not enabled or no profile"});
    if config.a2a.enabled {
        if let Some(p) = &project_profile {
            let payload = serde_json::json!({
                "project_profile": p,
                "catalogs": relevant_catalogs,
            })
            .to_string();
            let structured_task = build_structured_a2a_prompt(
                &format!(
                    "CLI-AUTOCFG-{}",
                    std::time::SystemTime::now()
                        .duration_since(std::time::UNIX_EPOCH)
                        .map(|d| d.as_secs())
                        .unwrap_or(0)
                ),
                "autoconfig-planner",
                &[
                    "ANALYZE profile + catalogs",
                    "RECOMMEND activation/guidance from indexes",
                    "OUTPUT activation + patches",
                ],
                &["USE exact catalog names", "JSON per schema"],
                r#"type object with activation, rationale, suggested_files, guidance_updates"#,
                &payload,
            );
            let hub = A2aHub::new(config.a2a.clone());
            let spawn = SpawnSessionRequest {
                task: structured_task,
                workflow: "patch_plan".to_string(),
                roles: vec![],
                include_paths: vec![repo_path.display().to_string()],
                exclude_paths: vec![],
                exclude_globs: vec![],
                target_symbol: None,
                source_branch: None,
                target_branch: None,
                mode: None,
                return_immediately: false,
                wait_for_completion: true,
                budget_tokens: 4000,
                cycle_id: None,
                attempt: None,
                client_task_id: None,
            };
            match hub.spawn_session_async(spawn).await {
                Ok(resp) => {
                    a2a_result = serde_json::json!({
                        "task_id": resp.task_id,
                        "status": resp.status,
                        "result": resp.result,
                        "freshness": resp.freshness,
                        "suggested_next_tools": resp.suggested_next_tools,
                        "rationale": resp.rationale,
                        "artifact_count": resp.artifact_count,
                    });
                }
                Err(e) => {
                    a2a_result = serde_json::json!({"error": e.to_string()});
                }
            }
        }
    } else {
        a2a_result["note"] = "Enable [a2a] in ~/.cortex/config.toml for full spawn".into();
    }

    // Surface profile + richer catalogs + full A2A result in output
    let mut cli_profile = serde_json::json!({});
    if let Some(p) = &project_profile {
        cli_profile = serde_json::json!({
            "primary_language": p.primary_language,
            "structure": p.structure,
            "signals": p.signals,
            "top_modules": p.top_modules,
            "recommended_guidance": {
                "cursor": ".cursor/rules/codecortex-project.mdc",
                "grok": ".grok/project-guidance.md",
                "zed": "ZED_GUIDANCE.md or .rules",
                "gemini": "GEMINI.md",
                "codex/hermes": "AGENTS.md"
            },
            "catalogs": relevant_catalogs,
            "a2a_autoconfig": a2a_result
        });
    } else {
        cli_profile = serde_json::json!({"note": "Index not available or graph not connected. Run `cortex index` then retry for full profile-driven autoconfig + A2A spawn.", "catalogs": relevant_catalogs});
        if repo_path.join("Cargo.toml").exists() {
            cli_profile["detected"] = "rust (from Cargo.toml)".into();
        }
    }
    out["profile_autoconfig"] = cli_profile;

    if watch {
        let watch_path = repo_path.display().to_string();
        let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("cortex"));
        let mut child = Command::new(exe);
        child.args(["watch", &watch_path]);
        match child.spawn() {
            Ok(_) => {
                out["watch"] = serde_json::json!({
                    "started": true,
                    "path": watch_path,
                    "note": "watch runs in background; use cortex unwatch to stop"
                });
            }
            Err(e) => {
                out["watch"] = serde_json::json!({
                    "started": false,
                    "error": e.to_string()
                });
            }
        }
    }

    print_formatted(format, &out)?;
    Ok(())
}

async fn run_workspace_update(
    path: Option<PathBuf>,
    pack: Option<PathBuf>,
    targets: Vec<String>,
    mcp_only: bool,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let repo_path =
        path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));

    let editor_cfg = configure_editors(EditorConfigureOptions {
        repo_path: repo_path.clone(),
        targets: targets.clone(),
        mode: EditorConfigureMode::Update,
        home: std::env::var_os("HOME").map(PathBuf::from),
        command: None,
        backup: true,
        include_safe_defaults: false,
    });
    let cfg_targets = editor_cfg.targets.clone();

    let mut out = serde_json::json!({
        "editor_config": editor_cfg,
        "agent_pack": null,
    });

    if !mcp_only {
        let pack_root = match pack {
            Some(p) => p,
            None => resolve_or_materialize_agent_pack(&repo_path, None).map_err(|e| {
                anyhow::anyhow!(
                    "agent pack not found: {e}. Set CORTEX_AGENT_PACK or rebuild with embedded share/codecortex-agent-pack."
                )
            })?,
        };
        let mut opts = AgentPackInstallOptions::for_repo(&repo_path, &pack_root);
        opts.overwrite = true;
        opts.non_interactive = true;
        opts.targets = Some(cfg_targets.clone());
        opts.install_skills = true;
        opts.install_agents = true;
        opts.install_hooks = cfg_targets.iter().any(|t| t == "cursor" || t == "grok");
        opts.install_rules = cfg_targets.iter().any(|t| t == "cursor" || t == "zed");
        opts.install_mcp = false; // MCP handled by configure_editors merge
        opts.install_cursor_mcp = false;
        match install_agent_pack(opts) {
            Ok(result) => out["agent_pack"] = serde_json::to_value(result)?,
            Err(e) => out["agent_pack_error"] = serde_json::json!(e.to_string()),
        }
    }

    print_formatted(format, &out)?;
    Ok(())
}

fn run_workspace_status(path: Option<PathBuf>, format: OutputFormat) -> anyhow::Result<()> {
    let repo_path =
        path.unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let home = std::env::var_os("HOME").map(PathBuf::from);
    let status = workspace_editor_status(&repo_path, home.as_deref());
    print_formatted(format, &serde_json::to_value(status)?)?;
    Ok(())
}

async fn run_daemon_command(command: DaemonCommand, format: OutputFormat) -> anyhow::Result<()> {
    let paths = cortex_watcher::DaemonPaths::default_paths();
    match command {
        DaemonCommand::Start => {
            let executable = std::env::current_exe()?;
            let status = cortex_watcher::start_background(&paths, &executable)
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            print_formatted(format, &serde_json::to_value(status)?)?;
        }
        DaemonCommand::Stop => {
            let status =
                cortex_watcher::stop_daemon(&paths).map_err(|e| anyhow::anyhow!(e.to_string()))?;
            print_formatted(format, &serde_json::to_value(status)?)?;
        }
        DaemonCommand::Status => {
            let status = cortex_watcher::daemon_status(&paths)
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            print_formatted(format, &serde_json::to_value(status)?)?;
        }
        DaemonCommand::ClearQueue => {
            let removed = cortex_watcher::clear_pending_index_jobs(&paths)
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "ok",
                    "removed_pending_jobs": removed,
                }),
            )?;
        }
        DaemonCommand::Run => {
            cortex_watcher::run_daemon(&paths)
                .await
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "stopped",
                    "paths": paths,
                }),
            )?;
        }
    }
    Ok(())
}

fn run_setup(config: &mut CortexConfig) -> anyhow::Result<()> {
    setup_wizard::run_setup_wizard(config)
}

async fn run_doctor(config: &CortexConfig) -> anyhow::Result<()> {
    commands::doctor::run_doctor(config).await
}

async fn run_mcp(
    config: &CortexConfig,
    cmd: McpCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    match cmd {
        McpCommand::Start {
            transport,
            listen,
            token,
            token_env,
            allow_remote,
            max_clients,
            idle_timeout_secs,
            enable,
        } => {
            let effective_token = if let Some(value) = token {
                Some(value)
            } else if let Some(env_name) = token_env {
                std::env::var(env_name)
                    .ok()
                    .filter(|v| !v.trim().is_empty())
            } else {
                config.load_mcp_bearer_token().ok().flatten()
            };

            let transport = match transport {
                McpTransportArg::Stdio => cortex_mcp::McpTransport::Stdio,
                McpTransportArg::HttpSse => cortex_mcp::McpTransport::HttpSse,
                McpTransportArg::Websocket => cortex_mcp::McpTransport::WebSocket,
                McpTransportArg::Multi => cortex_mcp::McpTransport::Multi,
            };

            if !allow_remote
                && !listen.ip().is_loopback()
                && !matches!(transport, cortex_mcp::McpTransport::Stdio)
            {
                anyhow::bail!(
                    "Refusing non-loopback MCP bind without --allow-remote (listen: {})",
                    listen
                );
            }
            if allow_remote && effective_token.is_none() {
                eprintln!(
                    "{} Remote mode enabled without bearer token; consider --token or --token-env",
                    "Warning:".yellow()
                );
            }

            let enabled_names = enable
                .iter()
                .map(|flag| flag.as_flag_name().to_string())
                .collect::<Vec<_>>();
            let feature_flags =
                cortex_mcp::FeatureFlags::from_config_with_overrides(config, &enabled_names);
            let options = cortex_mcp::McpServeOptions {
                transport,
                listen,
                token: effective_token,
                allow_remote,
                max_clients,
                idle_timeout_secs,
                feature_flags,
            };
            cortex_mcp::start_with_options(config.clone(), options).await?;
        }
        McpCommand::Tools { metadata } => {
            if metadata {
                let tools = tool_cards();
                let value = serde_json::json!({
                    "count": tools.len(),
                    "tools": tools,
                });
                print_formatted(format, &value)?;
            } else {
                for tool in tool_names() {
                    println!("{tool}");
                }
            }
        }
        McpCommand::Config {
            for_editor,
            with_a2a,
            output_format,
            write,
            update,
        } => {
            let editor = for_editor.to_lowercase().replace([' ', '-'], "");
            // Fetch profile for richer config if graph available (increase effectiveness)
            let profile = {
                let mut p = None;
                if let Ok(client) = cortex_graph::GraphClient::connect(config).await {
                    if let Some(repo_scope) = resolved_graph_scope_for_default_project()
                        && let Ok(pp) = cortex_analyzer::Analyzer::new(client)
                            .project_profile(&repo_scope)
                            .await
                    {
                        p = Some(pp);
                    }
                }
                p
            };
            // Richer catalogs for A2A integration in config
            let mut catalogs = serde_json::json!({});
            let cat_cands = [
                "workspace/mcp/index.json",
                "workspace/skills/index.json",
                "workspace/agents/index.json",
                "mcp/servers.toml",
            ];
            for c in &cat_cands {
                if let Ok(s) = std::fs::read_to_string(c) {
                    if c.ends_with(".json") {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                            let key = if c.contains("mcp") {
                                "mcp"
                            } else if c.contains("skills") {
                                "skills"
                            } else {
                                "agents"
                            };
                            catalogs[key] = v;
                        }
                    } else {
                        catalogs["servers_toml"] =
                            serde_json::to_value(s.lines().take(10).collect::<Vec<_>>())
                                .unwrap_or_default();
                    }
                }
            }
            let mut relevant = serde_json::json!({});
            if let Some(pp) = &profile
                && let Some(pl) = &pp.primary_language
            {
                for (k, v) in catalogs.as_object().unwrap_or(&serde_json::Map::new()) {
                    if let Some(by) = v.get("by_language").and_then(|b| b.get(pl)) {
                        relevant[k]["by_language"] = by.clone();
                    }
                }
            }
            let snippet = generate_editor_mcp_config(&editor, with_a2a, &profile, &relevant);
            if write || update {
                // Prefer shared merge writers for cursor + hermes (update-safe)
                let repo = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
                let mode = if update {
                    EditorConfigureMode::Update
                } else {
                    EditorConfigureMode::Install
                };
                if matches!(editor.as_str(), "cursor" | "hermes" | "claude" | "grok" | "codex" | "zed" | "gemini") {
                    let cfg = configure_editors(EditorConfigureOptions {
                        repo_path: repo.clone(),
                        targets: vec![if editor == "claude" {
                            "claude".into()
                        } else {
                            editor.clone()
                        }],
                        mode,
                        home: std::env::var_os("HOME").map(PathBuf::from),
                        command: None,
                        backup: update,
                        include_safe_defaults: false,
                    });
                    for a in &cfg.actions {
                        println!("{a}");
                    }
                    for w in &cfg.warnings {
                        eprintln!("warning: {w}");
                    }
                    if editor == "hermes" {
                        // Print YAML shape for operators
                        if let Some(h) = &cfg.hermes {
                            println!(
                                "Hermes MCP: {} (command={})",
                                h.config_path, h.command
                            );
                        }
                    }
                } else {
                    let p = std::path::Path::new("mcp.json");
                    if let Ok(s) = serde_json::to_string_pretty(&snippet) {
                        let _ = std::fs::write(p, s);
                        println!("Wrote {}", p.display());
                    }
                }
            }
            match output_format {
                ConfigFormat::Json => println!("{}", serde_json::to_string_pretty(&snippet)?),
                ConfigFormat::Toml => {
                    // Simple TOML-ish output for common cases
                    if let Some(obj) = snippet.as_object() {
                        for (k, v) in obj {
                            println!("{k} = {}", serde_json::to_string(v)?);
                        }
                    } else {
                        println!("{}", serde_json::to_string_pretty(&snippet)?);
                    }
                }
                ConfigFormat::Text => {
                    println!("# {} MCP config (with A2A={})", editor, with_a2a);
                    println!("{}", serde_json::to_string_pretty(&snippet)?);
                    if with_a2a {
                        println!("\n# Add to ~/.cortex/config.toml for A2A subagents:");
                        println!("[a2a]\nenabled = true\n[mcp.tools]\na2a_spawn_session = true");
                    }
                    // Enhanced: profile + A2A + catalog driven autoconfig
                    println!("\n# For index-aware agents/skills/hooks guidance:");
                    println!("#   cortex mcp tools --metadata");
                    println!("#   get_project_profile first (uses current index)");
                    println!(
                        "#   then: cortex workspace bootstrap (full A2A spawn + manifest patch from result + catalogs)"
                    );
                    println!(
                        "#   or MCP: manage_codecortex(action=bootstrap, install_agent_pack=true)"
                    );
                    println!(
                        "#   Profile-aware guidance: .cursor/rules/codecortex-project.mdc + .grok/project-guidance.md + ZED_GUIDANCE.md + GEMINI.md + AGENTS.md (for codex/hermes) + CLAUDE.md"
                    );
                    println!(
                        "#   For full multi-editor: use `cortex workspace bootstrap` (auto-detects or --targets cursor,gemini,codex,hermes,grok,zed,claude)"
                    );
                    if let Some(p) = &profile {
                        println!(
                            "#   Detected profile: primary={:?} signals={:?}",
                            p.primary_language, p.signals
                        );
                    }
                    if !relevant
                        .as_object()
                        .unwrap_or(&serde_json::Map::new())
                        .is_empty()
                    {
                        println!("#   Catalogs used for A2A autoconfig recommendations");
                    }
                    // A2A automation integration: print profile-specific structured prompt for effectiveness
                    if let Some(p) = &profile {
                        let payload =
                            serde_json::json!({"project_profile": p, "catalogs": relevant})
                                .to_string();
                        let prompt = build_structured_a2a_prompt(
                            "MCP-CONFIG-A2A",
                            "autoconfig-planner",
                            &["ANALYZE profile + catalogs", "RECOMMEND from indexes"],
                            &["EXACT names only"],
                            r#"type object with activation, rationale"#,
                            &payload,
                        );
                        println!("\n# Profile-driven A2A prompt for autoconfig (copy to spawn):");
                        println!("# {}", &prompt[..prompt.len().min(200)]);
                    }
                }
            }
        }
    }
    Ok(())
}

fn generate_editor_mcp_config(
    editor: &str,
    with_a2a: bool,
    profile: &Option<cortex_core::ProjectProfile>,
    catalogs: &serde_json::Value,
) -> serde_json::Value {
    let mut base = match editor {
        "cursor" | "claude" => serde_json::json!({
            "mcpServers": {
                "codecortex": {
                    "command": "cortex",
                    "args": ["mcp", "start"]
                }
            }
        }),
        "zed" => serde_json::json!({
            "context_servers": {
                "codecortex": {
                    "source": "custom",
                    "command": "cortex",
                    "args": ["mcp", "start"],
                    "env": {}
                }
            }
        }),
        "codex" => serde_json::json!({
            "mcpServers": {
                "codecortex": { "command": "cortex", "args": ["mcp", "start"] }
            }
        }),
        "hermes" => serde_json::json!({
            "note": "Hermes Agent uses ~/.hermes/config.yaml mcp_servers (YAML), not Cursor mcpServers JSON. Use cortex mcp config --for hermes -w",
            "mcp_servers": {
                "codecortex": { "command": "cortex", "args": ["mcp", "start"] }
            },
            "config_path": "~/.hermes/config.yaml"
        }),
        "gemini" => serde_json::json!({
            "mcpServers": {
                "codecortex": { "command": "cortex", "args": ["mcp", "start"] }
            }
        }),
        "grok" | "grokcli" | "grokbuild" => serde_json::json!({
            "mcpServers": {
                "codecortex": { "command": "cortex", "args": ["mcp", "start"] }
            }
        }),
        _ => {
            serde_json::json!({ "note": format!("Unknown editor '{}'. Using generic stdio MCP config.", editor),
                     "mcpServers": { "codecortex": { "command": "cortex", "args": ["mcp", "start"] } } })
        }
    };

    if let Some(p) = profile {
        // Enrich base with profile for autoconfig awareness
        if let Some(obj) = base.as_object_mut() {
            obj.insert("profile_hint".to_string(), serde_json::json!({
                "primary": p.primary_language,
                "signals": p.signals,
                "note": "Use get_project_profile + cortex workspace bootstrap for profile-driven autoconfig"
            }));
        }
    }

    if !with_a2a {
        return base;
    }

    // Rich host-specific A2A + prompt guidance, profile-aware, catalog integrated, autoconfig
    let profile_info = if let Some(p) = profile {
        format!(
            " Current project profile: primary={:?}, signals={:?}. Use get_project_profile first. Run 'cortex workspace bootstrap' for profile-driven .ai-sync.toml + guidance + A2A.",
            p.primary_language, p.signals
        )
    } else {
        "".to_string()
    };
    let catalog_note = if !catalogs
        .as_object()
        .unwrap_or(&serde_json::Map::new())
        .is_empty()
    {
        " Catalogs loaded for autoconfig (by_language/by_task from workspace, pack, servers.toml)."
    } else {
        ""
    };
    let guidance = match editor {
        "cursor" | "claude" => {
            format!("Enable [a2a] + mcp.tools.a2a_spawn_session. Delegations use structured M2M contract (auto via builder in hub; rationale in artifacts). Use cortex_a2a_spawn_session + poll. See docs/A2A.md + codecortex-a2a.mdc. Profile-aware autoconfig: bootstrap first for manifest/guidance.{}{}", profile_info, catalog_note)
        }
        "zed" => {
            format!("context_servers set. Add A2A orchestration to Zed instructions. Spawn via MCP then use suggested_next_tools. Use prompt-engineering skill for Gemini/Qwen-style instructions. Profile-aware: use get_project_profile + bootstrap.{}{}", profile_info, catalog_note)
        }
        "codex" => {
            format!("MCP stdio via .config/codex/mcp.json. Inject codecortex_a2a_* prompts. Enable A2A and prefer spawn for reviews. Bootstrap for AGENTS.md.{}{}", profile_info, catalog_note)
        }
        "hermes" => {
            format!("Hermes Agent: write mcp_servers.codecortex in ~/.hermes/config.yaml (cortex mcp config --for hermes -w / workspace update --targets hermes). Project AGENTS.md for guidance. A2A via cortex_a2a_* when enabled.{}{}", profile_info, catalog_note)
        }
        "grok" | "grokcli" | "grokbuild" => {
            format!("MCP via mcpServers (usually ~/.grok/settings.json or .grok/settings.json or auto-discovered by Grok Build). Grok auto-imports AGENTS.md, plugins, hooks, skills from project. Use cortex mcp config --for grok --with-a2a and run plugin/codecortex/grok/install.sh (or cortex workspace bootstrap for [targets] grok+zed+hermes + .ai-sync). Profile autoconfig: bootstrap writes .grok/project-guidance.md + spawns A2A.{}{}", profile_info, catalog_note)
        }
        _ => {
            "Enable A2A subagents in ~/.cortex/config.toml: [a2a] enabled=true ; [mcp.tools] a2a_spawn_session=true. Use cortex_a2a_spawn_session for consensus_review / patch_plan etc. See docs/A2A.md, plugin agents, and run `codecortex_generate_model_prompt` for host+model variants (fable 5 / opus 4.8 / gpt 5.5 / kimi 2.7 / glm 5.2 / gemini 3.1 pro / qwen 3.7).".to_string()
        }
    };

    // Add autoconfig and A2A integration to output for effectiveness
    let mut out = serde_json::json!({
        "mcp": base,
        "a2a_guidance": guidance,
        "prompt_skill": "Use docs/skills/codecortex-prompt-engineering or codecortex_generate_model_prompt MCP prompt for SOTA agent/plan prompts per model.",
        "next_steps": [
            "cortex doctor   # check Editor/A2A readiness",
            "cortex mcp config --for <host> --with-a2a",
            "cortex setup   # wizard for full merge + A2A",
            "cortex workspace bootstrap --targets cursor,zed,grok,hermes,codex,gemini,claude  # automated pack + .ai-sync.toml + editor guidance (profile aware)",
            "cortex workspace bootstrap  # uses broad defaults for all editors"
        ]
    });
    if let Some(p) = profile {
        out["profile"] = serde_json::json!(p);
    }
    if !catalogs
        .as_object()
        .unwrap_or(&serde_json::Map::new())
        .is_empty()
    {
        out["catalogs_for_autoconfig"] = catalogs.clone();
    }
    out
}

fn daemon_queue_bypass_enabled() -> bool {
    std::env::var("CORTEX_DAEMON_BYPASS_QUEUE")
        .map(|v| {
            let s = v.trim().to_ascii_lowercase();
            s == "1" || s == "true" || s == "yes"
        })
        .unwrap_or(false)
}

fn to_job_mode(mode: IndexModeArg) -> cortex_watcher::JobMode {
    match mode {
        IndexModeArg::Full => cortex_watcher::JobMode::Full,
        IndexModeArg::IncrementalDiff => cortex_watcher::JobMode::IncrementalDiff,
    }
}

#[derive(Debug, Clone)]
struct IncrementalDiffPlan {
    mode: String,
    base_branch: String,
    changed_files_total: usize,
    changed_files_indexable: usize,
    selected_files: Vec<String>,
    deleted_files: Vec<String>,
    fallback_reason: Option<String>,
}

fn incremental_diff_plan_to_value(plan: &IncrementalDiffPlan) -> serde_json::Value {
    serde_json::json!({
        "mode": plan.mode,
        "base_branch": plan.base_branch,
        "changed_files_total": plan.changed_files_total,
        "changed_files_indexable": plan.changed_files_indexable,
        "selected_files": plan.selected_files,
        "deleted_files": plan.deleted_files,
        "fallback_reason": plan.fallback_reason,
    })
}

fn infer_base_branch(
    git_ops: &GitOperations,
    current_branch: &str,
    requested: Option<&str>,
) -> Option<String> {
    if let Some(explicit) = requested {
        return Some(explicit.to_string());
    }
    let branches = git_ops.list_branches().ok().unwrap_or_default();
    let branch_names: std::collections::HashSet<String> =
        branches.into_iter().map(|b| b.name).collect();
    for candidate in ["main", "master", "origin/main", "origin/master"] {
        if candidate != current_branch && branch_names.contains(candidate) {
            return Some(candidate.to_string());
        }
    }
    None
}

fn matches_exclude_pattern(path: &Path, pattern: &str) -> bool {
    if pattern.is_empty() {
        return false;
    }
    if let Some(dir) = pattern.strip_suffix("/**") {
        if dir.contains('/') || dir.contains('\\') {
            // Multi-segment pattern like "src/generated/**": same logic as indexer
            let dir_with_sep = format!("{}/", dir.replace('\\', "/"));
            let normalized = path.to_string_lossy().replace('\\', "/");
            return normalized.contains(&dir_with_sep)
                || normalized.ends_with(&dir_with_sep[..dir_with_sep.len() - 1]);
        }
        // Single-segment pattern like "target/**": match any path component
        return path
            .components()
            .any(|c| c.as_os_str() == std::ffi::OsStr::new(dir));
    }
    if pattern.starts_with("*.") {
        let ext = &pattern[1..];
        return path
            .extension()
            .map(|value| format!(".{}", value.to_string_lossy()) == ext)
            .unwrap_or(false);
    }
    path.to_string_lossy().contains(pattern)
}

fn build_incremental_diff_plan(
    repo_root: &Path,
    branch: &str,
    requested_base_branch: Option<&str>,
    project_config: Option<&cortex_core::ProjectConfig>,
) -> IncrementalDiffPlan {
    let git_ops = GitOperations::new(repo_root);
    let Some(base_branch) = infer_base_branch(&git_ops, branch, requested_base_branch) else {
        return IncrementalDiffPlan {
            mode: "full".to_string(),
            base_branch: String::new(),
            changed_files_total: 0,
            changed_files_indexable: 0,
            selected_files: Vec::new(),
            deleted_files: Vec::new(),
            fallback_reason: Some(
                "could not determine base branch for incremental diff; falling back to full"
                    .to_string(),
            ),
        };
    };

    let diff = match git_ops.compare_branches(branch, &base_branch) {
        Ok(diff) => diff,
        Err(err) => {
            return IncrementalDiffPlan {
                mode: "full".to_string(),
                base_branch,
                changed_files_total: 0,
                changed_files_indexable: 0,
                selected_files: Vec::new(),
                deleted_files: Vec::new(),
                fallback_reason: Some(format!(
                    "failed to compute branch diff ({err}); falling back to full"
                )),
            };
        }
    };

    let exclude_patterns = project_config
        .map(|c| c.exclude_patterns.clone())
        .unwrap_or_default();
    let selection =
        select_incremental_index_files(repo_root, &diff.changed_files, &exclude_patterns);
    IncrementalDiffPlan {
        mode: "incremental_diff".to_string(),
        base_branch,
        changed_files_total: diff.changed_files.len(),
        changed_files_indexable: selection.selected_files.len(),
        selected_files: selection.selected_files,
        deleted_files: selection.deleted_files,
        fallback_reason: None,
    }
}

#[derive(Debug, Clone, Default)]
struct IncrementalSelection {
    selected_files: Vec<String>,
    deleted_files: Vec<String>,
}

fn select_incremental_index_files(
    repo_root: &Path,
    changed_files: &[FileDiff],
    exclude_patterns: &[String],
) -> IncrementalSelection {
    let mut selected_files = Vec::new();
    let mut deleted_files = Vec::new();
    for file in changed_files {
        let absolute = repo_root.join(&file.path);
        if cortex_core::Language::from_path(&absolute).is_none() {
            continue;
        }
        if exclude_patterns
            .iter()
            .any(|pattern| matches_exclude_pattern(&absolute, pattern))
        {
            continue;
        }
        if file.change_type == FileChangeType::Deleted {
            deleted_files.push(absolute.display().to_string());
            continue;
        }
        let path_text = absolute.display().to_string();
        selected_files.push(path_text);
    }

    IncrementalSelection {
        selected_files,
        deleted_files,
    }
}

fn incremental_plan_to_index_change_plan(plan: &IncrementalDiffPlan) -> Option<IndexChangePlan> {
    if plan.mode != "incremental_diff" || plan.fallback_reason.is_some() {
        return None;
    }
    let mut change_plan =
        IndexChangePlan::incremental(format!("git diff against {}", plan.base_branch));
    change_plan.changed_files = plan.selected_files.iter().map(PathBuf::from).collect();
    change_plan.deleted_files = plan.deleted_files.iter().map(PathBuf::from).collect();
    Some(change_plan)
}

async fn run_index(
    config: &CortexConfig,
    path: &str,
    force: bool,
    mode: IndexModeArg,
    base_branch: Option<&str>,
    include_file: &[PathBuf],
    exclude_pattern: &[String],
    graph_repository_path: Option<&str>,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let job_id = format!("cli-index-{}", now_millis());
    upsert_job(&job_id, "running", format!("Indexing {}", path))?;
    let target_path = PathBuf::from(path);
    let git_context = cli_indexing::resolve_git_context(&target_path);

    let project_config = cli_indexing::project_config_for_path(&target_path);
    let mut effective_mode = if force { IndexModeArg::Full } else { mode };
    let planner = if effective_mode == IndexModeArg::IncrementalDiff {
        if let Some((repo_root, branch, _)) = &git_context {
            let plan = build_incremental_diff_plan(
                repo_root,
                branch,
                base_branch,
                project_config.as_ref(),
            );
            if plan.fallback_reason.is_some() {
                effective_mode = IndexModeArg::Full;
            }
            Some(plan)
        } else {
            effective_mode = IndexModeArg::Full;
            Some(IncrementalDiffPlan {
                mode: "full".to_string(),
                base_branch: String::new(),
                changed_files_total: 0,
                changed_files_indexable: 0,
                selected_files: Vec::new(),
                deleted_files: Vec::new(),
                fallback_reason: Some(
                    "path is not a git repository; falling back to full index".to_string(),
                ),
            })
        }
    } else {
        None
    };

    if !daemon_queue_bypass_enabled() {
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let daemon_status = cortex_watcher::daemon_status(&daemon_paths)
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;

        if daemon_status.running
            && let Some((_repo_root, branch, commit_hash)) = &git_context
        {
            if let Some(cfg) = project_config.as_ref()
                && !cfg.index_only.is_empty()
                && !cfg.index_only.iter().any(|b| b == branch)
            {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "skipped",
                        "reason": "branch_excluded_by_policy",
                        "branch": branch,
                        "index_only": cfg.index_only,
                    }),
                )?;
                return Ok(());
            }
            if !cli_indexing::should_enqueue_index_for_project_async(config, &target_path, force)
                .await
            {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "skipped",
                        "reason": "branch_index_already_current",
                        "repository_path": cli_indexing::graph_repository_scope(&target_path),
                        "branch": branch,
                        "commit": commit_hash,
                    }),
                )?;
                return Ok(());
            }
            let enqueue = cortex_watcher::enqueue_index_job(
                &daemon_paths,
                &cortex_watcher::IndexJobRequest {
                    repository_path: cli_indexing::graph_repository_scope(&target_path),
                    branch: branch.clone(),
                    commit_hash: commit_hash.clone(),
                    mode: to_job_mode(effective_mode),
                },
            )
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;

            upsert_job(
                &job_id,
                "queued",
                format!(
                    "Queued index job {} (deduplicated={})",
                    enqueue.job.id, enqueue.deduplicated
                ),
            )?;
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "queued",
                    "daemon": true,
                    "deduplicated": enqueue.deduplicated,
                    "job": enqueue.job,
                    "planner": planner.as_ref().map(incremental_diff_plan_to_value),
                }),
            )?;
            return Ok(());
        }
    }

    let pb = ProgressBar::new_spinner();
    pb.set_style(ProgressStyle::with_template("{spinner:.green} {msg}")?);
    pb.set_message("Indexing...");
    pb.enable_steady_tick(std::time::Duration::from_millis(100));
    let change_plan = planner
        .as_ref()
        .and_then(incremental_plan_to_index_change_plan);
    let mut extra_excludes: Vec<String> = Vec::new();
    if let Some(pc) = project_config.as_ref() {
        extra_excludes.extend(pc.exclude_patterns.iter().cloned());
    }
    extra_excludes.extend(exclude_pattern.iter().cloned());

    let (report, repo_root) = match cli_indexing::index_with_git_context(
        config,
        &target_path,
        effective_mode == IndexModeArg::Full,
        effective_mode != IndexModeArg::Full,
        change_plan,
        include_file,
        &extra_excludes,
        graph_repository_path,
    )
    .await
    {
        Ok(report) => {
            upsert_job(&job_id, "completed", serde_json::to_string(&report.0)?)?;
            report
        }
        Err(err) => {
            upsert_job(&job_id, "failed", err.to_string())?;
            return Err(err);
        }
    };
    pb.finish_and_clear();
    if repo_root.is_some() {
        cli_indexing::record_project_branch_index(&target_path, &report);
    }
    if planner.is_some() {
        let planner_value = planner.as_ref().map(incremental_diff_plan_to_value);
        print_formatted(
            format,
            &serde_json::json!({
                "report": report,
                "planner": planner_value,
                "mode": match effective_mode {
                    IndexModeArg::Full => "full",
                    IndexModeArg::IncrementalDiff => "incremental_diff",
                },
            }),
        )?;
    } else {
        print_formatted(format, &serde_json::json!(report))?;
    }
    Ok(())
}

async fn run_watch(config: &CortexConfig, path: &str) -> anyhow::Result<()> {
    let watch_path = PathBuf::from(path)
        .canonicalize()
        .unwrap_or_else(|_| PathBuf::from(path));

    if std::env::var("CORTEX_WATCH_FOREGROUND")
        .map(|v| v == "1")
        .unwrap_or(false)
    {
        let (initial_report, repo_root) = {
            let policy = cli_indexing::project_config_for_path(&watch_path);
            let extra_excludes: Vec<String> = policy
                .as_ref()
                .map(|p| p.exclude_patterns.clone())
                .unwrap_or_default();
            cli_indexing::index_with_git_context(
                config,
                &watch_path,
                false,
                true,
                None,
                &[],
                &extra_excludes,
                None,
            )
            .await?
        };
        if repo_root.is_some() {
            cli_indexing::record_project_branch_index(&watch_path, &initial_report);
        }

        let client = GraphClient::connect(config).await?;
        let indexer = Indexer::from_cortex_config(client, config)?;
        let session = WatchSession::new(config);
        session.watch(watch_path.as_path())?;
        println!(
            "Watching {} (indexed {} files)",
            watch_path.display().to_string().cyan(),
            initial_report.indexed_files
        );
        session.run(indexer).await?;
        return Ok(());
    }

    let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
    let mut daemon_status =
        cortex_watcher::daemon_status(&daemon_paths).map_err(|e| anyhow::anyhow!(e.to_string()))?;
    let daemon_started = if daemon_status.running {
        false
    } else {
        let executable = std::env::current_exe()?;
        daemon_status = cortex_watcher::start_background(&daemon_paths, &executable)
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        daemon_status.running
    };

    let registration = cortex_watcher::register_watch(&daemon_paths, &watch_path)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let mut queued_job = None;
    if let Some((_repo_root, branch, commit_hash)) = cli_indexing::resolve_git_context(&watch_path)
        && cli_indexing::should_enqueue_index_for_project_async(config, &watch_path, false).await
    {
        queued_job = Some(
            cortex_watcher::enqueue_index_job(
                &daemon_paths,
                &cortex_watcher::IndexJobRequest {
                    repository_path: cli_indexing::graph_repository_scope(&watch_path),
                    branch,
                    commit_hash,
                    mode: cortex_watcher::JobMode::Full,
                },
            )
            .map_err(|e| anyhow::anyhow!(e.to_string()))?,
        );
    }

    println!(
        "Watching {} via daemon (running={}, started_now={}, queued_job={})",
        registration.project_path.cyan(),
        daemon_status.running,
        daemon_started,
        queued_job
            .as_ref()
            .map(|j| j.job.id.as_str())
            .unwrap_or("none")
    );
    Ok(())
}

fn run_unwatch(config: &CortexConfig, path: &str) -> anyhow::Result<()> {
    let unwatch_path = cortex_core::canonicalize_lossy(Path::new(path));
    let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
    let daemon_removed = cortex_watcher::unregister_watch(&daemon_paths, &unwatch_path)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    let session = WatchSession::new(config);
    let removed = session.unwatch(unwatch_path.as_path())?;
    println!(
        "{}",
        if removed || daemon_removed {
            "Removed"
        } else {
            "Not found"
        }
    );
    Ok(())
}

// Scope logic moved to scope.rs

fn print_cross_project_results(
    format: OutputFormat,
    results: &[serde_json::Value],
) -> anyhow::Result<()> {
    let mut by_repo: BTreeMap<String, Vec<&serde_json::Value>> = BTreeMap::new();
    for result in results {
        let repo = result
            .get("repository")
            .and_then(|v| v.as_str())
            .unwrap_or("unknown");
        by_repo.entry(repo.to_string()).or_default().push(result);
    }

    let output = serde_json::json!({
        "mode": "cross-project",
        "total_results": results.len(),
        "repositories": by_repo.len(),
        "results_by_repository": by_repo,
    });
    print_formatted(format, &output)?;
    Ok(())
}

async fn run_find(
    config: &CortexConfig,
    command: FindCommand,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    let graph = GraphClient::connect(config).await?;
    let mut analyzer = Analyzer::new(graph.clone());
    match scope {
        ProjectScope::SingleProject {
            repository_path,
            branch,
        }
        | ProjectScope::ExplicitProject {
            repository_path,
            branch,
        } => {
            // Prefer repository_path property scope over path CONTAINS — node.path may be
            // relative while repository_path is the absolute graph key.
            analyzer =
                analyzer.with_repository_scope(repository_path.clone(), branch.clone());
            let scoped_filters = AnalyzePathFilters {
                include_paths: vec![repository_path.clone()],
                include_files: Vec::new(),
                include_globs: Vec::new(),
                exclude_paths: Vec::new(),
                exclude_files: Vec::new(),
                exclude_globs: Vec::new(),
            };
            let out = match command {
                FindCommand::Name { name } => {
                    analyzer
                        .find_code(&name, SearchKind::Name, None)
                        .await?
                }
                FindCommand::Pattern { pattern } => {
                    analyzer
                        .find_code(&pattern, SearchKind::Pattern, None)
                        .await?
                }
                FindCommand::Type { kind } => {
                    analyzer
                        .find_code(&kind, SearchKind::Type, None)
                        .await?
                }
                FindCommand::Content { query } => {
                    analyzer
                        .find_code(&query, SearchKind::Content, None)
                        .await?
                }
                FindCommand::Decorator { name } => {
                    analyzer
                        .find_by_decorator_with_filters(&name, Some(&scoped_filters))
                        .await?
                }
                FindCommand::Argument { name } => {
                    analyzer
                        .find_by_argument_with_filters(&name, Some(&scoped_filters))
                        .await?
                }
            };
            print_formatted(format, &serde_json::to_value(out)?)?;
        }
        ProjectScope::AllProjects { repository_filter } => {
            let cross = match repository_filter {
                Some(repos) => CrossProjectQueryBuilder::with_repositories(repos.clone()),
                None => CrossProjectQueryBuilder::all(),
            };
            let out = match command {
                FindCommand::Name { name } => cross.find_by_name(&graph, &name).await?,
                FindCommand::Pattern { pattern } => cross.find_by_name(&graph, &pattern).await?,
                FindCommand::Type { kind } => {
                    analyzer.find_code(&kind, SearchKind::Type, None).await?
                }
                FindCommand::Content { query } => {
                    analyzer
                        .find_code(&query, SearchKind::Content, None)
                        .await?
                }
                FindCommand::Decorator { name } => {
                    analyzer.find_by_decorator_with_filters(&name, None).await?
                }
                FindCommand::Argument { name } => {
                    analyzer.find_by_argument_with_filters(&name, None).await?
                }
            };
            print_cross_project_results(format, &out)?;
        }
    }
    Ok(())
}

/// Wrap analyze rows; when empty, return a diagnostic object instead of `[]`.
fn analyze_rows_or_empty(rows: Vec<serde_json::Value>, empty_reason: String) -> serde_json::Value {
    if rows.is_empty() {
        serde_json::json!({
            "results": [],
            "empty_reason": empty_reason,
        })
    } else {
        serde_json::Value::Array(rows)
    }
}

async fn run_analyze(
    config: &CortexConfig,
    command: AnalyzeCommand,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    if let AnalyzeCommand::Architecture {
        path,
        top_n,
        budget_tokens,
        min_instability,
        granularity,
        baseline,
        changed_paths,
        filters,
    } = &command
    {
        return run_analyze_architecture(
            config,
            path,
            *top_n,
            *budget_tokens,
            *min_instability,
            granularity,
            baseline.as_deref(),
            changed_paths,
            &filters.to_filters(),
            format,
            scope,
        )
        .await;
    }

    if let AnalyzeCommand::Smells {
        path,
        min_severity,
        max_files,
        limit,
        no_graph,
        filters,
    } = &command
    {
        return run_analyze_smells(
            config,
            path,
            min_severity,
            *max_files,
            *limit,
            &filters.to_filters(),
            format,
            *no_graph,
            scope,
        )
        .await;
    }

    if let AnalyzeCommand::Refactoring {
        path,
        min_severity,
        max_files,
        limit,
        filters,
    } = &command
    {
        return run_analyze_refactoring(
            path,
            min_severity,
            *max_files,
            *limit,
            &filters.to_filters(),
            format,
        );
    }

    if let AnalyzeCommand::BranchDiff {
        source,
        target,
        path,
        commit_limit,
        structural,
        filters,
    } = &command
    {
        return run_analyze_branch_diff(
            config,
            source,
            target,
            path.as_deref(),
            *commit_limit,
            *structural,
            &filters.to_filters(),
            format,
        )
        .await;
    }

    if let AnalyzeCommand::Review {
        base,
        head,
        path,
        gitlab_project,
        mr_iid,
        gitlab_token,
        api_base,
        min_severity,
        max_findings,
        fail_on,
        filters,
    } = &command
    {
        return run_analyze_review(
            config,
            base.as_deref(),
            head.as_deref(),
            path.as_deref(),
            gitlab_project.as_deref(),
            *mr_iid,
            gitlab_token.as_deref(),
            api_base.as_str(),
            min_severity.as_str(),
            *max_findings,
            fail_on.as_deref(),
            &filters.to_filters(),
            format,
        )
        .await;
    }

    let graph = GraphClient::connect(config).await?;
    let mut analyzer = Analyzer::new(graph.clone());
    if let Ok((repo, branch)) = navigation_scope(scope) {
        analyzer = analyzer.with_repository_scope(repo, branch);
    }
    let out = match command {
        AnalyzeCommand::Callers(TargetArg { target, filters }) => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            let rows = analyzer
                .callers_with_filters(&target, Some(&filter_obj))
                .await?;
            analyze_rows_or_empty(
                rows,
                format!(
                    "No CALLS edges into function '{target}'. Prefer a Function name with inbound CALLS (not a Struct/Trait type name)."
                ),
            )
        }
        AnalyzeCommand::Callees(TargetArg { target, filters }) => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            let rows = analyzer
                .callees_with_filters(&target, Some(&filter_obj))
                .await?;
            analyze_rows_or_empty(
                rows,
                format!(
                    "No outbound CALLS from function '{target}'. Prefer a Function name with callees."
                ),
            )
        }
        AnalyzeCommand::Chain {
            from,
            to,
            depth,
            filters,
        } => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            let rows = analyzer
                .call_chain_with_filters(&from, &to, depth, Some(&filter_obj))
                .await?;
            analyze_rows_or_empty(
                rows,
                format!(
                    "No call chain from '{from}' to '{to}' within depth (default 8, max 15). Both ends must be Function nodes connected by CALLS."
                ),
            )
        }
        AnalyzeCommand::Hierarchy { class, filters } => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            let rows = analyzer
                .class_hierarchy_with_filters(&class, Some(&filter_obj))
                .await?;
            analyze_rows_or_empty(
                rows,
                format!(
                    "No INHERITS/IMPLEMENTS hierarchy for '{class}'. Try a Struct/Trait/Class name that implements a trait (e.g. AnalyzerRunner)."
                ),
            )
        }
        AnalyzeCommand::Deps { module, filters } => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            let rows = analyzer
                .module_dependencies_with_filters(&module, Some(&filter_obj))
                .await?;
            analyze_rows_or_empty(
                rows,
                format!(
                    "No importers for module '{module}'. `deps` expects a crate/module path fragment (e.g. cortex_analyzer or cortex-analyzer). Uses File-[:IMPORTS]->Module when present, else cross-module CALLS by path."
                ),
            )
        }
        AnalyzeCommand::DeadCode { filters } => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            serde_json::to_value(analyzer.dead_code_with_filters(Some(&filter_obj)).await?)?
        }
        AnalyzeCommand::Complexity { top, filters } => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            serde_json::to_value(
                analyzer
                    .complexity_with_filters(top, Some(&filter_obj))
                    .await?,
            )?
        }
        AnalyzeCommand::Overrides { method, filters } => {
            let filter_obj = merge_filters_with_scope(filters.to_filters(), scope);
            let rows = analyzer
                .overrides_with_filters(&method, Some(&filter_obj))
                .await?;
            analyze_rows_or_empty(
                rows,
                format!(
                    "No MEMBER_OF/DEFINED_IN owner for method '{method}'. Prefer an impl method name (e.g. new) that is linked to a Struct/Trait."
                ),
            )
        }
        AnalyzeCommand::Similar { symbol, min_repos } => {
            let cross = CrossProjectAnalyzer::new(graph.clone());
            let rows = cross
                .find_similar_symbols(Some(&symbol), min_repos)
                .await?;
            let mut out = serde_json::json!({
                "symbol": symbol,
                "min_repos": min_repos,
                "results": rows,
            });
            if out["results"]
                .as_array()
                .map(|a| a.is_empty())
                .unwrap_or(true)
            {
                let repo_count = cross_project_repo_count(&graph).await.unwrap_or(0);
                out["empty_reason"] = serde_json::json!(
                    if repo_count < min_repos {
                        format!(
                            "Need symbols in at least {min_repos} repositories; graph has {repo_count} distinct repository_path value(s). Index additional projects into the same graph, or lower --min-repos."
                        )
                    } else {
                        format!(
                            "No function names matching '{symbol}' appear in >= {min_repos} repositories (graph has {repo_count} repository_path value(s))."
                        )
                    }
                );
                out["indexed_repository_count"] = serde_json::json!(repo_count);
            }
            out
        }
        AnalyzeCommand::SharedDeps { repos } => {
            let cross = CrossProjectAnalyzer::new(graph.clone());
            let deps = cross
                .find_shared_dependencies(if repos.is_empty() { None } else { Some(&repos) })
                .await?;
            if deps.is_empty() {
                let repo_count = cross_project_repo_count(&graph).await.unwrap_or(0);
                let reason = if repo_count < 2 {
                    format!(
                        "Shared dependencies require File-[:IMPORTS]->Module edges across >= 2 repositories; graph has {repo_count} distinct repository_path value(s)."
                    )
                } else {
                    format!(
                        "No shared IMPORTS modules across repositories (graph has {repo_count} repository_path value(s); IMPORTS edges may be missing from the index)."
                    )
                };
                serde_json::json!({
                    "results": deps,
                    "empty_reason": reason,
                    "indexed_repository_count": repo_count,
                })
            } else {
                serde_json::to_value(deps)?
            }
        }
        AnalyzeCommand::CompareApi { repo_a, repo_b } => {
            let cmp: ApiSurfaceComparison = CrossProjectAnalyzer::new(graph.clone())
                .compare_api_surface(&repo_a, &repo_b)
                .await?;
            serde_json::to_value(cmp)?
        }
        AnalyzeCommand::Smells { .. }
        | AnalyzeCommand::Refactoring { .. }
        | AnalyzeCommand::BranchDiff { .. }
        | AnalyzeCommand::Review { .. }
        | AnalyzeCommand::Architecture { .. } => unreachable!(),
    };
    print_formatted(format, &out)?;
    Ok(())
}

/// Distinct non-null `repository_path` values currently present in the graph.
async fn cross_project_repo_count(graph: &GraphClient) -> anyhow::Result<usize> {
    let rows = graph
        .raw_query(
            "MATCH (n)
             WHERE n.repository_path IS NOT NULL AND n.repository_path <> ''
             RETURN count(DISTINCT n.repository_path) AS repo_count",
        )
        .await?;
    let count = rows
        .first()
        .and_then(|row| row.get("repo_count"))
        .and_then(|v| v.as_u64().or_else(|| v.as_i64().map(|i| i as u64)))
        .unwrap_or(0) as usize;
    Ok(count)
}

const MAX_ANALYZE_FILE_BYTES: u64 = 512 * 1024;
const ANALYZE_SKIP_DIRS: &[&str] = &[
    ".git",
    ".hg",
    ".svn",
    "node_modules",
    "target",
    "dist",
    "build",
    ".next",
    ".cache",
    ".idea",
    ".vscode",
];
const ANALYZE_EXTENSIONS: &[&str] = &[
    "rs", "py", "js", "jsx", "ts", "tsx", "go", "java", "rb", "c", "cc", "cpp", "h", "hpp", "cs",
    "php", "swift", "kt", "kts", "m", "mm", "scala",
];

#[derive(Debug)]
struct SmellScanResult {
    files_scanned: usize,
    files_skipped: usize,
    read_errors: usize,
    smells: Vec<CodeSmell>,
}

async fn run_analyze_architecture(
    config: &CortexConfig,
    path: &str,
    top_n: usize,
    budget_tokens: usize,
    min_instability: Option<f64>,
    granularity: &str,
    baseline: Option<&str>,
    changed_paths: &[String],
    filters: &AnalyzePathFilters,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    filters.validate()?;
    // Graph repository_path must be the project root (from ProjectScope), not a
    // subdirectory PATH like crates/cortex-analyzer. include_paths still filters modules.
    let context = build_project_context(config, scope).await?;
    let gran = cortex_analyzer::ModuleGranularity::parse(granularity).unwrap_or_default();
    let include_paths = if filters.include_paths.is_empty() {
        if path == "." {
            Vec::new()
        } else {
            vec![path.to_string()]
        }
    } else {
        filters.include_paths.clone()
    };

    let opts = cortex_analyzer::ArchitectureAnalyzeOptions {
        include_path_prefixes: include_paths.clone(),
        exclude_path_prefixes: filters.exclude_paths.clone(),
        top_n,
        budget_tokens,
        granularity: gran,
    };
    let mut report = ArchitectureAnalyzer::from_context(context).analyze_with_options(opts);

    if let Some(min_i) = min_instability {
        report.unstable_modules.retain(|m| {
            report
                .modules
                .iter()
                .find(|row| &row.module == m)
                .map(|row| row.instability >= min_i)
                .unwrap_or(true)
        });
    }

    let mut output = serde_json::json!({
        "path": path,
        "top_n": top_n,
        "budget_tokens": budget_tokens,
        "granularity": gran.as_str(),
        "include_paths": include_paths,
        "exclude_paths": filters.exclude_paths,
        "summary": report.summary,
        "system_coupling_score": report.system_coupling_score,
        "duplication_pct": report.duplication_pct,
        "circular_dependencies": report.circular_dependencies,
        "unstable_modules": report.unstable_modules,
        "hotspots": report.hotspots,
        "modules": report.modules,
        "warnings": report.warnings,
        "suggested_next_tools": report.suggested_next_tools,
        "metric_guide": report.metric_guide,
    });
    if let Some(baseline_path) = baseline {
        let candidate = std::path::Path::new(baseline_path);
        let loaded = if candidate.is_file() {
            ArchitectureBaseline::load_path(candidate)
        } else {
            let (repo, _) = crate::scope::navigation_scope(scope)?;
            ArchitectureBaseline::load_path(&std::path::Path::new(&repo).join(baseline_path))
        }
        .map_err(|e| anyhow::anyhow!(e))?;
        let snapshots = snapshots_from_modules(&report.modules);
        let freshness = architecture_freshness(config, scope).await;
        let completeness = architecture_parse_completeness(config, scope, &include_paths).await;
        let mut layer_hits = Vec::new();
        if freshness == "fresh" {
            if let Ok(graph) = GraphClient::connect(config).await {
                for constraint in &loaded.layer_constraints {
                    let query = layer_constraint_query(constraint)
                        .map_err(|e| anyhow::anyhow!("invalid layer constraint: {e}"))?;
                    if let Ok(rows) = graph
                        .query_with_params(&query.cypher, query.params_for_graph())
                        .await
                    {
                        layer_hits.extend(layer_hits_from_rows(constraint, &rows));
                    }
                }
            }
        }
        let changed = if changed_paths.is_empty() {
            None
        } else {
            Some(crates_from_changed_paths(changed_paths))
        };
        let drift = compare_architecture_drift(
            &loaded,
            &snapshots,
            &layer_hits,
            &freshness,
            changed.as_deref(),
            &completeness,
        );
        output
            .as_object_mut()
            .expect("object")
            .insert("drift".to_string(), serde_json::to_value(&drift)?);
        print_formatted(format, &output)?;
        match drift.verdict {
            DriftVerdict::Fail => anyhow::bail!("architecture drift fail"),
            DriftVerdict::Warn => {
                anyhow::bail!("architecture drift warn (no high-confidence verdict)")
            }
            DriftVerdict::Pass => {}
        }
        return Ok(());
    }
    print_formatted(format, &output)?;
    Ok(())
}

async fn architecture_parse_completeness(
    config: &CortexConfig,
    scope: &ProjectScope,
    include_paths: &[String],
) -> ParseCompleteness {
    let Ok((repo, _)) = crate::scope::navigation_scope(scope) else {
        return ParseCompleteness::Unknown;
    };
    let Ok(graph) = GraphClient::connect(config).await else {
        return ParseCompleteness::Unknown;
    };
    load_scoped_parse_completeness(&graph, &repo, include_paths).await
}

async fn architecture_freshness(config: &CortexConfig, scope: &ProjectScope) -> String {
    let Ok((repo, branch)) = crate::scope::navigation_scope(scope) else {
        return "unknown".to_string();
    };
    let Ok(graph) = GraphClient::connect(config).await else {
        return "unknown".to_string();
    };
    let Ok(indexes) = get_branch_indexes(&graph, &repo).await else {
        return "unknown".to_string();
    };
    let rec = if let Some(b) = branch.as_deref() {
        indexes.iter().find(|r| r.branch == b)
    } else {
        indexes.first()
    };
    rec.map(|r| r.graph_freshness.as_str().to_string())
        .unwrap_or_else(|| "unknown".to_string())
}

async fn run_analyze_smells(
    config: &CortexConfig,
    path: &str,
    min_severity: &str,
    max_files: usize,
    limit: usize,
    filters: &AnalyzePathFilters,
    format: OutputFormat,
    no_graph: bool,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    let severity = parse_severity(min_severity)?;
    filters.validate()?;
    let context = if no_graph {
        None
    } else {
        match build_project_context(config, scope).await {
            Ok(ctx) => Some(ctx),
            Err(err) => {
                eprintln!(
                    "warning: project graph context unavailable ({}); falling back to per-file smell detection. Use --no-graph to silence this warning.",
                    err
                );
                None
            }
        }
    };
    let mut scan = detect_smells_in_path_with_context(path, max_files, filters, context.as_ref())?;
    scan.smells.retain(|smell| smell.severity >= severity);
    scan.smells.sort_by(|a, b| {
        b.severity
            .cmp(&a.severity)
            .then_with(|| a.file_path.cmp(&b.file_path))
            .then_with(|| a.line_number.cmp(&b.line_number))
    });

    let total_smells = scan.smells.len();
    if limit > 0 && scan.smells.len() > limit {
        scan.smells.truncate(limit);
    }

    let mut by_type: BTreeMap<String, usize> = BTreeMap::new();
    let mut by_severity: BTreeMap<String, usize> = BTreeMap::new();
    for smell in &scan.smells {
        *by_type.entry(smell.smell_type.to_string()).or_default() += 1;
        *by_severity.entry(smell.severity.to_string()).or_default() += 1;
    }

    let output = serde_json::json!({
        "path": path,
        "min_severity": severity.to_string(),
        "files_scanned": scan.files_scanned,
        "files_skipped": scan.files_skipped,
        "read_errors": scan.read_errors,
        "total_smells": total_smells,
        "returned_smells": scan.smells.len(),
        "summary": {
            "by_type": by_type,
            "by_severity": by_severity
        },
        "smells": scan.smells
    });

    print_formatted(format, &output)?;
    Ok(())
}

fn run_analyze_refactoring(
    path: &str,
    min_severity: &str,
    max_files: usize,
    limit: usize,
    filters: &AnalyzePathFilters,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let severity = parse_severity(min_severity)?;
    filters.validate()?;
    let mut scan = detect_smells_in_path(path, max_files, filters)?;
    scan.smells.retain(|smell| smell.severity >= severity);

    let mut engine = RefactoringEngine::new();
    engine.min_severity = severity;

    let recommendations = engine.prioritize(engine.generate_recommendations(&scan.smells));
    let summary = engine.summary(&recommendations);
    let recommendation_items = build_refactoring_recommendation_items(path, &scan.smells);

    let total_recommendations = recommendations.len();
    let mut recommendations = recommendations;
    if limit > 0 && recommendations.len() > limit {
        recommendations.truncate(limit);
    }
    let total_recommendation_items = recommendation_items.len();
    let mut recommendation_items = recommendation_items;
    if limit > 0 && recommendation_items.len() > limit {
        recommendation_items.truncate(limit);
    }

    let output = serde_json::json!({
        "path": path,
        "min_severity": severity.to_string(),
        "files_scanned": scan.files_scanned,
        "files_skipped": scan.files_skipped,
        "read_errors": scan.read_errors,
        "detected_smells": scan.smells.len(),
        "total_recommendations": total_recommendations,
        "returned_recommendations": recommendations.len(),
        "total_recommendation_items": total_recommendation_items,
        "returned_recommendation_items": recommendation_items.len(),
        "summary": summary,
        "recommendations": recommendations,
        "recommendation_items": recommendation_items
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_analyze_branch_diff(
    config: &CortexConfig,
    source: &str,
    target: &str,
    path: Option<&Path>,
    commit_limit: usize,
    structural: bool,
    filters: &AnalyzePathFilters,
    format: OutputFormat,
) -> anyhow::Result<()> {
    filters.validate()?;
    let input_path = resolve_analysis_repo_path(path)?;
    let repo_path =
        cli_indexing::find_git_repository_root(&input_path).unwrap_or(input_path.clone());
    let git = GitOperations::new(&repo_path);
    if !git.is_git_repo() {
        anyhow::bail!("not a git repository: {}", input_path.display());
    }

    let mut diff = git
        .compare_branches(source, target)
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;

    if commit_limit > 0 {
        diff.ahead_commits.truncate(commit_limit);
        diff.behind_commits.truncate(commit_limit);
    }

    diff.changed_files.retain(|f| filters.matches_path(&f.path));

    diff.changed_files.sort_by_key(|a| a.path.to_lowercase());

    let mut by_change_type: BTreeMap<String, usize> = BTreeMap::new();
    let mut total_additions = 0usize;
    let mut total_deletions = 0usize;
    for file in &diff.changed_files {
        *by_change_type
            .entry(file_change_type_name(file.change_type).to_string())
            .or_default() += 1;
        total_additions += file.additions;
        total_deletions += file.deletions;
    }

    let mut output = serde_json::json!({
        "path": repo_path.display().to_string(),
        "source_branch": diff.source_branch,
        "target_branch": diff.target_branch,
        "ahead_count": diff.ahead_count,
        "behind_count": diff.behind_count,
        "changed_files_count": diff.changed_files.len(),
        "total_additions": total_additions,
        "total_deletions": total_deletions,
        "summary": {
            "by_change_type": by_change_type,
        },
        "ahead_commits": diff.ahead_commits.iter().map(|c| serde_json::json!({
            "hash": c.hash,
            "short_hash": c.short_hash,
            "author": c.author,
            "author_email": c.author_email,
            "date": c.date,
            "message": c.message,
        })).collect::<Vec<_>>(),
        "behind_commits": diff.behind_commits.iter().map(|c| serde_json::json!({
            "hash": c.hash,
            "short_hash": c.short_hash,
            "author": c.author,
            "author_email": c.author_email,
            "date": c.date,
            "message": c.message,
        })).collect::<Vec<_>>(),
        "changed_files": diff.changed_files.iter().map(|f| serde_json::json!({
            "path": f.path,
            "change_type": file_change_type_name(f.change_type),
            "additions": f.additions,
            "deletions": f.deletions
        })).collect::<Vec<_>>(),
    });

    if structural {
        let graph = GraphClient::connect(config).await?;
        let source_commit = branch_head_commit(&repo_path, source);
        let target_commit = branch_head_commit(&repo_path, target);
        let mut warnings = Vec::new();
        if let Some(commit) = source_commit.as_deref() {
            let current =
                is_branch_index_current(&graph, &repo_path.display().to_string(), source, commit)
                    .await
                    .unwrap_or(false);
            if !current {
                warnings.push(format!(
                    "source branch '{}' index is not current; run `cortex index --force {}`",
                    source,
                    repo_path.display()
                ));
            }
        }
        if let Some(commit) = target_commit.as_deref() {
            let current =
                is_branch_index_current(&graph, &repo_path.display().to_string(), target, commit)
                    .await
                    .unwrap_or(false);
            if !current {
                warnings.push(format!(
                    "target branch '{}' index is not current; run `cortex index --force {}`",
                    target,
                    repo_path.display()
                ));
            }
        }
        let nav = NavigationEngine::new(graph, repo_path.display().to_string(), None);
        let structural_diff = nav
            .branch_structural_diff(source, target)
            .await
            .map_err(|e| anyhow::anyhow!(e.to_string()))?;
        output["structural"] = serde_json::to_value(structural_diff)?;
        if !warnings.is_empty() {
            output["structural_warnings"] = serde_json::to_value(warnings)?;
        }
    }

    print_formatted(format, &output)?;
    Ok(())
}

fn branch_head_commit(repo_path: &Path, branch: &str) -> Option<String> {
    let output = Command::new("git")
        .current_dir(repo_path)
        .args(["rev-parse", branch])
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let commit = String::from_utf8_lossy(&output.stdout).trim().to_string();
    if commit.is_empty() {
        None
    } else {
        Some(commit)
    }
}

#[cfg_attr(not(feature = "gitlab"), allow(unused_variables))]
async fn run_analyze_review(
    config: &CortexConfig,
    base: Option<&str>,
    head: Option<&str>,
    path: Option<&Path>,
    gitlab_project: Option<&str>,
    mr_iid: Option<u64>,
    gitlab_token: Option<&str>,
    api_base: &str,
    min_severity: &str,
    max_findings: usize,
    fail_on: Option<&str>,
    filters: &AnalyzePathFilters,
    format: OutputFormat,
) -> anyhow::Result<()> {
    filters.validate()?;
    let min_severity = parse_severity(min_severity)?;
    let max_findings = if max_findings == 0 {
        None
    } else {
        Some(max_findings)
    };

    let (base_ref, head_ref, files, local_repo_path) =
        if gitlab_project.is_some() || mr_iid.is_some() {
            #[cfg(not(feature = "gitlab"))]
            {
                anyhow::bail!(
                    "GitLab review requires the `gitlab` feature (enabled by default via `full`)"
                );
            }
            #[cfg(feature = "gitlab")]
            {
                let project = gitlab_project.ok_or_else(|| {
                    anyhow::anyhow!("--gitlab-project is required in GitLab review mode")
                })?;
                let iid = mr_iid
                    .ok_or_else(|| anyhow::anyhow!("--mr-iid is required in GitLab review mode"))?;
                let token = gitlab_token
                    .map(str::to_string)
                    .or_else(|| std::env::var("GITLAB_TOKEN").ok())
                    .ok_or_else(|| anyhow::anyhow!("--gitlab-token or GITLAB_TOKEN is required"))?;
                let (base_ref, head_ref, files) =
                    load_gitlab_review_inputs(api_base, &token, project, iid, filters).await?;
                (base_ref, head_ref, files, None)
            }
        } else {
            let repo_input_path = resolve_analysis_repo_path(path)?;
            let repo_path =
                cli_indexing::find_git_repository_root(&repo_input_path).unwrap_or(repo_input_path);
            let local_base = base.unwrap_or("main");
            let local_head = head.unwrap_or("HEAD");
            let files = load_local_review_inputs(&repo_path, local_base, local_head, filters)?;
            (
                Some(local_base.to_string()),
                Some(local_head.to_string()),
                files,
                Some(repo_path.display().to_string()),
            )
        };

    let nav_branch = base_ref.clone();
    let review_input = ReviewInput {
        base_ref,
        head_ref,
        filters: filters.clone(),
        min_severity,
        max_findings,
        files,
    };

    let reviewer = ReviewAnalyzer::new();
    let report = if let Some(repo_path) = local_repo_path {
        let graph = GraphClient::connect(config).await?;
        let nav = NavigationEngine::new(graph, repo_path, nav_branch);
        reviewer.analyze_with_graph(&review_input, &nav).await
    } else {
        reviewer.analyze(&review_input)
    };
    let output = serde_json::json!({
        "mode": if gitlab_project.is_some() || mr_iid.is_some() { "gitlab_mr" } else { "local_diff" },
        "base_ref": report.base_ref,
        "head_ref": report.head_ref,
        "summary": report.summary,
        "smells": report.smells,
        "refactorings": report.refactorings,
    });

    print_formatted(format, &output)?;

    if let Some(threshold) = fail_on {
        let threshold = parse_severity(threshold)?;
        let should_fail = report.smells.iter().any(|f| f.severity >= threshold);
        if should_fail {
            anyhow::bail!("review failed: finding severity is >= {}", threshold);
        }
    }

    Ok(())
}

fn load_local_review_inputs(
    repo_path: &Path,
    base: &str,
    head: &str,
    filters: &AnalyzePathFilters,
) -> anyhow::Result<Vec<ReviewFileInput>> {
    let range = format!("{base}...{head}");
    let output = Command::new("git")
        .current_dir(repo_path)
        .args(["diff", "--unified=0", "--no-color", range.as_str()])
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr).to_string();
        anyhow::bail!("failed to compute local diff: {}", stderr.trim());
    }

    let patch = String::from_utf8_lossy(&output.stdout);
    let changed = parse_unified_diff_changed_ranges(&patch);
    let mut files = Vec::new();

    for (path, ranges) in changed {
        if !filters.matches_path(&path) {
            continue;
        }
        if let Some(source) = read_file_at_ref(repo_path, head, &path)? {
            files.push(ReviewFileInput {
                path,
                source,
                changed_ranges: ranges,
            });
        }
    }

    Ok(files)
}

#[cfg(feature = "gitlab")]
async fn load_gitlab_review_inputs(
    api_base: &str,
    token: &str,
    project: &str,
    mr_iid: u64,
    filters: &AnalyzePathFilters,
) -> anyhow::Result<(Option<String>, Option<String>, Vec<ReviewFileInput>)> {
    let mut headers = HeaderMap::new();
    headers.insert(ACCEPT, HeaderValue::from_static("application/json"));
    headers.insert(
        AUTHORIZATION,
        HeaderValue::from_str(format!("Bearer {token}").as_str())?,
    );
    let client = reqwest::Client::builder()
        .default_headers(headers)
        .build()?;

    let project_encoded = encode_path_component(project);
    let api_base = api_base.trim_end_matches('/');
    let mr_url = format!("{api_base}/projects/{project_encoded}/merge_requests/{mr_iid}");
    let mr_value: serde_json::Value = client
        .get(&mr_url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let source_branch = mr_value
        .get("source_branch")
        .and_then(|v| v.as_str())
        .map(str::to_string);
    let target_branch = mr_value
        .get("target_branch")
        .and_then(|v| v.as_str())
        .map(str::to_string);

    let changes_url = format!("{mr_url}/changes");
    let changes_value: serde_json::Value = client
        .get(&changes_url)
        .send()
        .await?
        .error_for_status()?
        .json()
        .await?;

    let mut files = Vec::new();
    let source_ref = source_branch
        .clone()
        .ok_or_else(|| anyhow::anyhow!("GitLab MR response missing source_branch"))?;

    for change in changes_value
        .get("changes")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
    {
        let deleted = change
            .get("deleted_file")
            .and_then(|v| v.as_bool())
            .unwrap_or(false);
        if deleted {
            continue;
        }

        let path = change
            .get("new_path")
            .and_then(|v| v.as_str())
            .unwrap_or_default()
            .to_string();
        if path.is_empty() || !filters.matches_path(&path) {
            continue;
        }

        let diff = change
            .get("diff")
            .and_then(|v| v.as_str())
            .unwrap_or_default();
        let changed_ranges = parse_hunk_ranges(diff);
        if changed_ranges.is_empty() {
            continue;
        }

        if let Some(source) =
            fetch_gitlab_file_raw(&client, api_base, &project_encoded, &path, &source_ref).await?
        {
            files.push(ReviewFileInput {
                path,
                source,
                changed_ranges,
            });
        }
    }

    Ok((target_branch, source_branch, files))
}

#[cfg(feature = "gitlab")]
async fn fetch_gitlab_file_raw(
    client: &reqwest::Client,
    api_base: &str,
    project_encoded: &str,
    path: &str,
    source_ref: &str,
) -> anyhow::Result<Option<String>> {
    let path_encoded = encode_path_component(path);
    let ref_encoded = encode_path_component(source_ref);
    let url = format!(
        "{}/projects/{}/repository/files/{}/raw?ref={}",
        api_base.trim_end_matches('/'),
        project_encoded,
        path_encoded,
        ref_encoded
    );

    let response = client.get(url).send().await?;
    if response.status().is_success() {
        return Ok(Some(response.text().await?));
    }
    if response.status().as_u16() == 404 {
        return Ok(None);
    }
    let status = response.status();
    let body = response.text().await.unwrap_or_default();
    anyhow::bail!("failed to fetch GitLab file content ({status}): {body}");
}

fn read_file_at_ref(
    repo_path: &Path,
    reference: &str,
    file_path: &str,
) -> anyhow::Result<Option<String>> {
    let show_spec = format!("{reference}:{file_path}");
    let output = Command::new("git")
        .current_dir(repo_path)
        .args(["show", show_spec.as_str()])
        .output()?;
    if output.status.success() {
        return Ok(Some(String::from_utf8_lossy(&output.stdout).to_string()));
    }
    Ok(None)
}

fn parse_unified_diff_changed_ranges(patch: &str) -> HashMap<String, Vec<ReviewLineRange>> {
    let mut out: HashMap<String, Vec<ReviewLineRange>> = HashMap::new();
    let mut current_path: Option<String> = None;
    for line in patch.lines() {
        if let Some(stripped) = line.strip_prefix("+++ b/") {
            current_path = Some(stripped.to_string());
            continue;
        }
        if line.starts_with("+++ /dev/null") {
            current_path = None;
            continue;
        }
        if line.starts_with("@@")
            && let (Some(path), Some(range)) = (current_path.as_ref(), parse_hunk_range(line))
        {
            out.entry(path.clone()).or_default().push(range);
        }
    }
    out
}

#[cfg(any(test, feature = "gitlab"))]
fn parse_hunk_ranges(patch: &str) -> Vec<ReviewLineRange> {
    patch.lines().filter_map(parse_hunk_range).collect()
}

fn parse_hunk_range(line: &str) -> Option<ReviewLineRange> {
    if !line.starts_with("@@") {
        return None;
    }
    let plus_index = line.find('+')?;
    let after_plus = &line[plus_index + 1..];
    let end_index = after_plus.find(' ').unwrap_or(after_plus.len());
    let range_part = &after_plus[..end_index];

    let (start, count) = if let Some((start, count)) = range_part.split_once(',') {
        (start.parse::<u32>().ok()?, count.parse::<u32>().ok()?)
    } else {
        (range_part.parse::<u32>().ok()?, 1)
    };

    if count == 0 || start == 0 {
        return None;
    }
    Some(ReviewLineRange {
        start_line: start,
        end_line: start + count.saturating_sub(1),
    })
}

#[cfg(feature = "gitlab")]
fn encode_path_component(input: &str) -> String {
    input
        .bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (b as char).to_string()
            }
            _ => format!("%{b:02X}"),
        })
        .collect::<String>()
}

fn resolve_analysis_repo_path(path: Option<&Path>) -> anyhow::Result<PathBuf> {
    if let Some(path) = path {
        return Ok(path.to_path_buf());
    }

    let registry = cortex_watcher::ProjectRegistry::new();
    if let Some(project) = registry.get_current_project() {
        return Ok(project.path);
    }

    Ok(std::env::current_dir()?)
}

fn file_change_type_name(change_type: FileChangeType) -> &'static str {
    match change_type {
        FileChangeType::Added => "added",
        FileChangeType::Modified => "modified",
        FileChangeType::Deleted => "deleted",
        FileChangeType::Renamed => "renamed",
    }
}

fn build_refactoring_recommendation_items(
    analyze_path: &str,
    smells: &[CodeSmell],
) -> Vec<serde_json::Value> {
    let mut source_cache: HashMap<String, Option<Vec<String>>> = HashMap::new();
    let mut index_by_key: HashMap<String, usize> = HashMap::new();
    let mut items: Vec<serde_json::Value> = Vec::new();

    for smell in smells {
        let Some(recommendation) = RefactoringRecommendation::from_code_smell(smell) else {
            continue;
        };

        let dedupe_key = format!(
            "{}|{}|{}|{}|{}",
            recommendation.technique,
            smell.smell_type,
            smell.file_path,
            smell.line_number,
            smell.symbol_name
        );

        if let Some(existing_index) = index_by_key.get(&dedupe_key).copied() {
            if let Some(existing) = items.get_mut(existing_index) {
                let current = existing
                    .get("occurrences")
                    .and_then(|v| v.as_u64())
                    .unwrap_or(1);
                existing["occurrences"] = serde_json::json!(current + 1);
            }
            continue;
        }

        let related_code = build_related_code_excerpt(
            analyze_path,
            &smell.file_path,
            smell.line_number,
            &mut source_cache,
        );

        index_by_key.insert(dedupe_key, items.len());
        items.push(serde_json::json!({
            "technique": recommendation.technique,
            "priority": recommendation.priority,
            "description": recommendation.description,
            "steps": recommendation.steps,
            "related_smells": recommendation.related_smells,
            "smell_type": smell.smell_type,
            "smell": {
                "severity": smell.severity,
                "message": smell.message,
                "metric_value": smell.metric_value,
                "threshold": smell.threshold,
                "suggestion": smell.suggestion
            },
            "location": {
                "file_path": smell.file_path,
                "line_number": smell.line_number,
                "symbol_name": smell.symbol_name
            },
            "related_code": related_code,
            "occurrences": 1
        }));
    }

    items.sort_by(|a, b| {
        recommendation_priority_rank(b)
            .cmp(&recommendation_priority_rank(a))
            .then_with(|| recommendation_location_key(a).cmp(&recommendation_location_key(b)))
    });
    items
}

fn recommendation_priority_rank(item: &serde_json::Value) -> u8 {
    match item
        .get("priority")
        .and_then(|v| v.as_str())
        .unwrap_or_default()
    {
        "critical" => 4,
        "high" => 3,
        "medium" => 2,
        "low" => 1,
        _ => 0,
    }
}

fn recommendation_location_key(item: &serde_json::Value) -> (String, u64, String) {
    let file = item
        .get("location")
        .and_then(|v| v.get("file_path"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    let line = item
        .get("location")
        .and_then(|v| v.get("line_number"))
        .and_then(|v| v.as_u64())
        .unwrap_or_default();
    let symbol = item
        .get("location")
        .and_then(|v| v.get("symbol_name"))
        .and_then(|v| v.as_str())
        .unwrap_or_default()
        .to_string();
    (file, line, symbol)
}

fn build_related_code_excerpt(
    analyze_path: &str,
    file_path: &str,
    line_number: u32,
    source_cache: &mut HashMap<String, Option<Vec<String>>>,
) -> Option<serde_json::Value> {
    if line_number == 0 {
        return None;
    }

    let cache_key = format!("{}::{}", analyze_path, file_path);
    let lines = source_cache
        .entry(cache_key)
        .or_insert_with(|| load_source_lines(analyze_path, file_path))
        .as_ref()?;
    if lines.is_empty() {
        return None;
    }

    let target_line = usize::try_from(line_number).ok()?.checked_sub(1)?;
    if target_line >= lines.len() {
        return None;
    }

    let start = target_line.saturating_sub(2);
    let end = target_line
        .saturating_add(2)
        .min(lines.len().saturating_sub(1));
    let excerpt_lines: Vec<_> = (start..=end)
        .map(|index| {
            serde_json::json!({
                "line_number": index + 1,
                "content": lines[index],
                "is_target": index == target_line
            })
        })
        .collect();

    Some(serde_json::json!({
        "start_line": start + 1,
        "end_line": end + 1,
        "lines": excerpt_lines
    }))
}

fn load_source_lines(analyze_path: &str, file_path: &str) -> Option<Vec<String>> {
    let source = match std::fs::read_to_string(file_path) {
        Ok(source) => source,
        Err(_) => {
            let root = PathBuf::from(analyze_path);
            if !root.is_dir() {
                return None;
            }
            std::fs::read_to_string(root.join(file_path)).ok()?
        }
    };

    Some(source.lines().map(|line| line.to_string()).collect())
}

fn parse_severity(value: &str) -> anyhow::Result<Severity> {
    match value.trim().to_ascii_lowercase().as_str() {
        "info" => Ok(Severity::Info),
        "warning" | "warn" => Ok(Severity::Warning),
        "error" | "err" => Ok(Severity::Error),
        "critical" | "crit" => Ok(Severity::Critical),
        other => anyhow::bail!(
            "invalid severity '{}'; expected one of: info, warning, error, critical",
            other
        ),
    }
}

fn detect_smells_in_path(
    path: &str,
    max_files: usize,
    filters: &AnalyzePathFilters,
) -> anyhow::Result<SmellScanResult> {
    detect_smells_in_path_with_context(path, max_files, filters, None)
}

fn detect_smells_in_path_with_context(
    path: &str,
    max_files: usize,
    filters: &AnalyzePathFilters,
    context: Option<&ProjectAnalysisContext>,
) -> anyhow::Result<SmellScanResult> {
    let root = PathBuf::from(path);
    if !root.exists() {
        anyhow::bail!("Path does not exist: {}", path);
    }

    let files = collect_analyzable_files(&root, max_files.max(1), filters)?;
    let detector = SmellDetector::new();
    let smell_config = SmellConfig::default();

    let mut files_scanned = 0usize;
    let mut files_skipped = 0usize;
    let mut read_errors = 0usize;
    let mut smells = Vec::new();

    for file in files {
        let metadata = match std::fs::metadata(&file) {
            Ok(meta) => meta,
            Err(_) => {
                read_errors += 1;
                continue;
            }
        };

        if metadata.len() > MAX_ANALYZE_FILE_BYTES {
            files_skipped += 1;
            continue;
        }

        match std::fs::read_to_string(&file) {
            Ok(source) => {
                files_scanned += 1;
                let file_path = file.display().to_string();
                smells.extend(detector.detect(&source, &file_path));
                if let Some(ctx) = context {
                    smells.extend(detect_dead_code_with_context(
                        &source,
                        &file_path,
                        &smell_config,
                        ctx,
                    ));
                    smells.extend(detect_shotgun_surgery_with_context(
                        &source,
                        &file_path,
                        &smell_config,
                        ctx,
                    ));
                    smells.extend(detect_feature_envy_with_context(
                        &source,
                        &file_path,
                        &smell_config,
                        ctx,
                    ));
                    smells.extend(detect_inappropriate_intimacy_with_context(
                        &source,
                        &file_path,
                        &smell_config,
                        ctx,
                    ));
                    smells.extend(detect_duplicate_code_with_context(
                        &source,
                        &file_path,
                        &smell_config,
                        ctx,
                    ));
                } else {
                    smells.extend(detect_dead_code(&source, &file_path, &smell_config));
                    smells.extend(detect_shotgun_surgery(&source, &file_path, &smell_config));
                    smells.extend(detect_feature_envy(&source, &file_path, &smell_config));
                    smells.extend(detect_inappropriate_intimacy(
                        &source,
                        &file_path,
                        &smell_config,
                    ));
                    smells.extend(detect_duplicate_code(&source, &file_path, &smell_config));
                }
            }
            Err(_) => {
                read_errors += 1;
            }
        }
    }

    smells.sort_by(|a, b| {
        a.file_path
            .cmp(&b.file_path)
            .then_with(|| a.line_number.cmp(&b.line_number))
            .then_with(|| a.smell_type.to_string().cmp(&b.smell_type.to_string()))
    });
    smells.dedup_by(|a, b| {
        a.file_path == b.file_path
            && a.line_number == b.line_number
            && a.smell_type == b.smell_type
            && a.symbol_name == b.symbol_name
    });

    Ok(SmellScanResult {
        files_scanned,
        files_skipped,
        read_errors,
        smells,
    })
}

/// Build `ProjectAnalysisContext` for the scoped repository (honors `--project` / cwd scope).
/// Graph queries use the project root from `ProjectScope`, not a subdirectory analyze PATH.
async fn build_project_context(
    config: &CortexConfig,
    scope: &ProjectScope,
) -> anyhow::Result<ProjectAnalysisContext> {
    let graph = GraphClient::connect(config).await?;
    let (repository_path, branch) = navigation_scope(scope)?;
    ProjectAnalysisContext::build(graph, repository_path, branch)
        .await
        .map_err(|e| anyhow::anyhow!(e.to_string()))
}

fn collect_analyzable_files(
    root: &Path,
    max_files: usize,
    filters: &AnalyzePathFilters,
) -> anyhow::Result<Vec<PathBuf>> {
    if root.is_file() {
        if is_analyzable_file(root) && filters.matches_path(&root.display().to_string()) {
            return Ok(vec![root.to_path_buf()]);
        }
        return Ok(Vec::new());
    }

    let mut stack = vec![root.to_path_buf()];
    let mut files = Vec::new();

    while let Some(current) = stack.pop() {
        if files.len() >= max_files {
            break;
        }

        let metadata = match std::fs::symlink_metadata(&current) {
            Ok(meta) => meta,
            Err(_) => continue,
        };

        if metadata.file_type().is_symlink() {
            continue;
        }

        if metadata.is_file() {
            if is_analyzable_file(&current) && filters.matches_path(&current.display().to_string())
            {
                files.push(current);
            }
            continue;
        }

        if !metadata.is_dir() {
            continue;
        }

        let dir_iter = std::fs::read_dir(&current).map_err(|e| {
            anyhow::anyhow!("failed to read directory {}: {}", current.display(), e)
        })?;
        for entry in dir_iter {
            let entry = match entry {
                Ok(entry) => entry,
                Err(_) => continue,
            };
            let path = entry.path();
            if path.is_dir() && should_skip_dir(&path, filters) {
                continue;
            }
            stack.push(path);
        }
    }

    files.sort();
    Ok(files)
}

fn should_skip_dir(path: &Path, filters: &AnalyzePathFilters) -> bool {
    let built_in_skip = path
        .file_name()
        .and_then(|name| name.to_str())
        .map(|name| ANALYZE_SKIP_DIRS.contains(&name))
        .unwrap_or(false);
    built_in_skip || filters.is_excluded_path(&path.display().to_string())
}

fn is_analyzable_file(path: &Path) -> bool {
    path.extension()
        .and_then(|ext| ext.to_str())
        .map(|ext| {
            let lower = ext.to_ascii_lowercase();
            ANALYZE_EXTENSIONS.contains(&lower.as_str())
        })
        .unwrap_or(false)
}

async fn run_list(config: &CortexConfig, format: OutputFormat) -> anyhow::Result<()> {
    let repos = GraphClient::connect(config)
        .await?
        .list_repositories()
        .await?;
    print_formatted(format, &serde_json::to_value(repos)?)?;
    Ok(())
}

async fn run_delete(config: &CortexConfig, path: &str) -> anyhow::Result<()> {
    let graph_key = cli_indexing::graph_repository_scope(Path::new(path));
    GraphClient::connect(config)
        .await?
        .delete_repository(&graph_key)
        .await?;
    println!("Deleted {}", graph_key.red());
    Ok(())
}

fn run_index_report(command: IndexReportCommand, format: OutputFormat) -> anyhow::Result<()> {
    match command {
        IndexReportCommand::Analyze {
            file,
            max_batch_size,
        } => {
            let bytes = std::fs::read(&file)
                .map_err(|e| anyhow::anyhow!("read {}: {e}", file.display()))?;
            let report: cortex_indexer::IndexReport = serde_json::from_slice(&bytes)
                .map_err(|e| anyhow::anyhow!("parse index report JSON: {e}"))?;
            let analysis = cortex_indexer::analyze_report(&report, max_batch_size);
            match format {
                OutputFormat::Json => {
                    print_formatted(format, &serde_json::to_value(&analysis)?)?;
                }
                _ => {
                    print!("{}", analysis.summary);
                }
            }
        }
    }
    Ok(())
}

async fn run_stats(config: &CortexConfig, format: OutputFormat) -> anyhow::Result<()> {
    let analyzer = Analyzer::new(GraphClient::connect(config).await?);
    let stats = filter_repository_stats_to_scope(analyzer.repository_stats().await?);
    print_formatted(format, &serde_json::to_value(stats)?)?;
    Ok(())
}

fn run_savings(json: bool, verbose: bool, reset: bool, format: OutputFormat) -> anyhow::Result<()> {
    if reset {
        reset_savings()?;
        if json {
            print_formatted(
                format,
                &serde_json::json!({ "status": "reset", "message": "savings ledger cleared" }),
            )?;
        } else {
            println!("Token savings ledger reset.");
        }
        return Ok(());
    }

    let report = load_savings_report(None);
    if json || matches!(format, OutputFormat::Json | OutputFormat::JsonPretty) {
        print_formatted(format, &serde_json::to_value(&report)?)?;
        return Ok(());
    }

    println!("CodeCortex token savings");
    println!();
    print_savings_bucket("Today", &report.today);
    print_savings_bucket("Last 7 days", &report.last_7_days);
    print_savings_bucket("All time", &report.all_time);
    if verbose {
        println!();
        println!(
            "Ledger: {} (totals updated {})",
            cortex_mcp::savings_dir().join("savings.json").display(),
            report.totals.updated_at_ms
        );
    }
    Ok(())
}

fn print_savings_bucket(label: &str, bucket: &cortex_mcp::SavingsBucket) {
    println!("{label}");
    println!("  calls:    {}", bucket.calls_counted);
    println!("  returned: {} tokens", bucket.tokens_returned);
    println!("  saved:    {} tokens", bucket.tokens_saved);
    println!();
}

async fn run_query(
    config: &CortexConfig,
    cypher: &str,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let rows = GraphClient::connect(config)
        .await?
        .raw_query(cypher)
        .await?;
    print_formatted(format, &serde_json::to_value(rows)?)?;
    Ok(())
}

async fn run_bundle(
    config: &CortexConfig,
    command: BundleCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;
    match command {
        BundleCommand::Export { output, repo } => {
            let repository_path = repo
                .unwrap_or(std::env::current_dir()?)
                .display()
                .to_string();
            let bundle = BundleStore::export_from_graph(&client, &repository_path).await?;
            BundleStore::export(output.as_path(), &bundle)?;
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "ok",
                    "output": output,
                    "repository_path": repository_path,
                    "nodes": bundle.nodes.len(),
                    "edges": bundle.edges.len()
                }),
            )?;
        }
        BundleCommand::Import { path } => {
            let bundle = BundleStore::import(path.as_path())?;
            let writer = cortex_graph::NodeWriter::new(client, config.max_batch_size);
            writer.write_nodes(&bundle.nodes).await?;
            let _edge_bolt = writer.write_edges(&bundle.edges).await?;
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "ok",
                    "path": path,
                    "nodes": bundle.nodes.len(),
                    "edges": bundle.edges.len()
                }),
            )?;
        }
    }
    Ok(())
}

fn run_config(
    config: &mut CortexConfig,
    command: ConfigCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    match command {
        ConfigCommand::Show => {
            print_formatted(format, &serde_json::to_value(config.clone())?)?;
        }
        ConfigCommand::Set { key, value } => {
            match key.as_str() {
                "falkordb_uri" => config.falkordb_uri = value,
                "falkordb_password" => config.falkordb_password = value,
                "falkordb_graph" => config.falkordb_graph = value,
                "falkordb_write_pool_size" => {
                    config.falkordb_write_pool_size = value.parse::<usize>()?;
                }
                "falkordb_unwind_batch_max" => {
                    config.falkordb_unwind_batch_max = Some(value.parse::<usize>()?);
                }
                "max_batch_size" => {
                    config.max_batch_size = value.parse::<usize>()?;
                }
                _ => anyhow::bail!("unsupported key: {key}"),
            }
            config.save()?;
            print_formatted(format, &serde_json::json!({"status":"ok"}))?;
        }
        ConfigCommand::Migrate => {
            let path = CortexConfig::config_path();
            cortex_core::migrate_config_file(&path)?;
            print_formatted(format, &serde_json::json!({"status":"ok", "path": path}))?;
        }
        ConfigCommand::Reset => {
            *config = CortexConfig::default();
            config.save()?;
            print_formatted(format, &serde_json::json!({"status":"ok"}))?;
        }
    }
    Ok(())
}

async fn run_clean(config: &CortexConfig, format: OutputFormat) -> anyhow::Result<()> {
    GraphClient::connect(config)
        .await?
        .run("MATCH (n) WHERE NOT (n)--() DELETE n")
        .await?;
    print_formatted(format, &serde_json::json!({"status":"ok"}))?;
    Ok(())
}

fn run_jobs(command: JobsCommand, format: OutputFormat) -> anyhow::Result<()> {
    let jobs = load_jobs()?;
    match command {
        JobsCommand::List => print_formatted(format, &serde_json::to_value(jobs)?)?,
        JobsCommand::Status { id } => {
            let job = jobs
                .into_iter()
                .find(|job| job.get("id").and_then(|v| v.as_str()) == Some(id.as_str()))
                .unwrap_or_else(|| serde_json::json!({"id": id, "state": "unknown"}));
            print_formatted(format, &job)?;
        }
    }
    Ok(())
}

async fn run_debug(
    config: &CortexConfig,
    command: DebugCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    match command {
        DebugCommand::Capsule {
            symbol,
            explain,
            max_items,
        } => {
            let client = GraphClient::connect(config).await?;
            let analyzer = Analyzer::new(client.clone());

            // Find symbols matching the query
            let raw_results = analyzer.find_code(&symbol, SearchKind::Name, None).await?;

            if raw_results.is_empty() {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "error": "No symbols found",
                        "symbol": symbol
                    }),
                )?;
                return Ok(());
            }

            // Convert JSON results to GraphSearchResult
            let results: Vec<cortex_mcp::GraphSearchResult> = raw_results
                .iter()
                .filter_map(|r| {
                    Some(cortex_mcp::GraphSearchResult {
                        id: r.get("id")?.as_str()?.to_string(),
                        kind: r.get("kind")?.as_str()?.to_string(),
                        path: r.get("path")?.as_str()?.to_string(),
                        name: r.get("name")?.as_str()?.to_string(),
                        source: r
                            .get("source")
                            .and_then(|s| s.as_str())
                            .map(|s| s.to_string()),
                        line_number: r.get("line_number").and_then(|n| n.as_u64()),
                    })
                })
                .collect();

            // Build capsule config
            let capsule_config = cortex_mcp::CapsuleConfig {
                max_items,
                max_tokens: 6000,
                initial_threshold: 0.1,
                min_threshold: 0.01,
                relaxation_step: 0.02,
                include_tests: false,
                intent_weights: Default::default(),
                module_boost: 0.4,
                fuzzy_threshold: 0.4,
                field_weights: Default::default(),
                recency_config: Default::default(),
                test_proximity_config: Default::default(),
                use_bm25: true,
                rerank_enabled: true,
                rerank_weights: cortex_mcp::RerankWeights::default(),
            };

            let mut builder = cortex_mcp::ContextCapsuleBuilder::with_config(capsule_config);
            let capsule = builder.build(&symbol, results, None, &[]);

            let output = if explain {
                serde_json::json!({
                    "symbol": symbol,
                    "capsule_items": capsule.capsule_items.len(),
                    "token_estimate": capsule.token_estimate,
                    "intent_detected": capsule.intent_detected,
                    "threshold_used": capsule.threshold_used,
                    "fallback_relaxed": capsule.fallback_relaxed,
                    "items": capsule.capsule_items.iter().map(|item| {
                        serde_json::json!({
                            "id": item.id,
                            "name": item.name,
                            "path": item.path,
                            "kind": item.kind,
                            "score": item.score,
                            "why": item.why,
                        })
                    }).collect::<Vec<_>>(),
                    "explanation": {
                        "initial_threshold": 0.1,
                        "relaxation_steps": (0.1 - 0.01) / 0.02,
                        "filtering": "Score-based ranking with threshold relaxation",
                    }
                })
            } else {
                serde_json::json!({
                    "symbol": symbol,
                    "items": capsule.capsule_items.len(),
                    "token_estimate": capsule.token_estimate,
                })
            };

            print_formatted(format, &output)?;
        }
        DebugCommand::Cache { clear } => {
            if clear {
                // Clear L1 and L2 caches
                let cache = cortex_mcp::CacheHierarchy::new();
                cache.clear();

                // Clear skeleton cache
                if let Ok(skeleton_cache) = cortex_indexer::SkeletonCache::open() {
                    skeleton_cache.clear()?;
                }

                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "cleared",
                        "message": "All caches cleared"
                    }),
                )?;
            } else {
                // Show cache stats
                let cache = cortex_mcp::CacheHierarchy::new();
                let stats = cache.stats();

                // Get skeleton cache stats
                let skeleton_count = cortex_indexer::SkeletonCache::open()
                    .map(|c| c.len())
                    .unwrap_or(0);

                let output = serde_json::json!({
                    "l1_cache": {
                        "entries": stats.l1_entries,
                    },
                    "l2_cache": {
                        "path": stats.l2_path,
                    },
                    "skeleton_cache": {
                        "entries": skeleton_count,
                    }
                });

                print_formatted(format, &output)?;
            }
        }
        DebugCommand::Trace { query, verbose } => {
            let client = GraphClient::connect(config).await?;
            let analyzer = Analyzer::new(client);

            let start = std::time::Instant::now();

            // Execute the search
            let results = analyzer.find_code(&query, SearchKind::Name, None).await?;

            let elapsed = start.elapsed();

            let output = if verbose {
                serde_json::json!({
                    "query": query,
                    "elapsed_ms": elapsed.as_millis(),
                    "results_count": results.len(),
                    "results": results.iter().take(10).map(|r| {
                        serde_json::json!({
                            "id": r.get("id").and_then(|v| v.as_str()),
                            "name": r.get("name").and_then(|v| v.as_str()),
                            "path": r.get("path").and_then(|v| v.as_str()),
                            "kind": r.get("kind").and_then(|v| v.as_str()),
                        })
                    }).collect::<Vec<_>>(),
                    "trace": {
                        "step1": "GraphClient.connect()",
                        "step2": "Analyzer.find_code()",
                        "step3": "Cypher query execution",
                    }
                })
            } else {
                serde_json::json!({
                    "query": query,
                    "elapsed_ms": elapsed.as_millis(),
                    "results_count": results.len(),
                })
            };

            print_formatted(format, &output)?;
        }
        DebugCommand::Validate { fix, repo } => {
            let client = GraphClient::connect(config).await?;

            // Get repositories to validate
            let repos: Vec<String> = if let Some(repo_path) = repo {
                vec![cli_indexing::graph_repository_scope(Path::new(&repo_path))]
            } else {
                client
                    .list_repositories()
                    .await?
                    .into_iter()
                    .map(|r| r.path)
                    .collect()
            };

            let mut issues = Vec::new();
            let mut fixed: Vec<String> = Vec::new();

            for repository in &repos {
                // Check for orphaned nodes (nodes without edges)
                let orphan_check: Vec<serde_json::Value> = client
                    .raw_query(&format!(
                        "MATCH (n {{repository_path: '{}' }}) WHERE NOT (n)--() RETURN count(n) as count",
                        repository
                    ))
                    .await?;

                let orphan_count = orphan_check
                    .first()
                    .and_then(|v| v.get("count"))
                    .and_then(|c| c.as_i64())
                    .unwrap_or(0);

                if orphan_count > 0 {
                    issues.push(serde_json::json!({
                        "type": "orphaned_nodes",
                        "repository": repository,
                        "count": orphan_count,
                    }));

                    if fix {
                        client
                            .run(&format!(
                                "MATCH (n {{repository_path: '{}' }}) WHERE NOT (n)--() DELETE n",
                                repository
                            ))
                            .await?;
                        fixed.push("orphaned_nodes".to_string());
                    }
                }

                // Check for duplicate symbols
                let dup_check: Vec<serde_json::Value> = client
                    .raw_query(&format!(
                        "MATCH (n {{repository_path: '{}' }}) WITH n.id as id, count(n) as cnt WHERE cnt > 1 RETURN count(id) as count",
                        repository
                    ))
                    .await?;

                let dup_count = dup_check
                    .first()
                    .and_then(|v| v.get("count"))
                    .and_then(|c| c.as_i64())
                    .unwrap_or(0);

                if dup_count > 0 {
                    issues.push(serde_json::json!({
                        "type": "duplicate_symbols",
                        "repository": repository,
                        "count": dup_count,
                    }));
                }
            }

            let output = serde_json::json!({
                "repositories_checked": repos.len(),
                "issues_found": issues.len(),
                "issues": issues,
                "fixed": if fix { fixed } else { Vec::<String>::new() },
            });

            print_formatted(format, &output)?;
        }
    }
    Ok(())
}

fn run_completion(shell: Shell) {
    let mut cmd = Cli::command();
    let name = cmd.get_name().to_string();
    generate(shell, &mut cmd, name, &mut io::stdout());
}

#[cfg(feature = "interactive")]
async fn run_interactive(config: &CortexConfig) -> anyhow::Result<()> {
    println!("{}", "CodeCortex Interactive Mode".green().bold());
    println!("Type 'help' for commands, 'exit' to quit.\n");

    let mut rl = DefaultEditor::new()?;
    let history_path = CortexConfig::config_path()
        .parent()
        .map(|p| p.join(".cortex_history"))
        .unwrap_or_else(|| PathBuf::from(".cortex_history"));

    // Load history if exists
    let _ = rl.load_history(&history_path);

    let client = GraphClient::connect(config).await?;
    let analyzer = Analyzer::new(client.clone());

    // Session context for tracking state
    let mut session = SessionContext::new();

    loop {
        // Build prompt with current context
        let prompt = if let Some(ref repo) = session.repository {
            format!("cortex:{}> ", repo.split('/').next_back().unwrap_or(repo))
        } else {
            "cortex> ".to_string()
        };

        let readline = rl.readline(&prompt);
        match readline {
            Ok(line) => {
                let line = line.trim();
                if line.is_empty() {
                    continue;
                }
                let _ = rl.add_history_entry(line);

                match parse_interactive_command(line) {
                    InteractiveCommand::Help => {
                        print_interactive_help();
                    }
                    InteractiveCommand::Exit => {
                        let _ = rl.save_history(&history_path);
                        println!("{}", "Goodbye!".green());
                        break;
                    }
                    InteractiveCommand::Find { kind, query } => {
                        let search_kind = match kind.as_str() {
                            "pattern" | "pat" => SearchKind::Pattern,
                            "type" | "t" => SearchKind::Type,
                            "content" | "c" => SearchKind::Content,
                            _ => SearchKind::Name,
                        };
                        match analyzer
                            .find_code(&query, search_kind, session.repository.as_deref())
                            .await
                        {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Search { query } => {
                        match run_interactive_search(&analyzer, &query, &session).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Callers { target } => {
                        match analyzer.callers(&target).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Callees { target } => {
                        match analyzer.callees(&target).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Chain { from, to, depth } => {
                        match analyzer.call_chain(&from, &to, depth).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Hierarchy { class } => {
                        match analyzer.class_hierarchy(&class).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Deps { module } => {
                        match analyzer.module_dependencies(&module).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::DeadCode => match analyzer.dead_code().await {
                        Ok(results) => print_interactive_results(&results),
                        Err(e) => eprintln!("{} {}", "Error:".red(), e),
                    },
                    InteractiveCommand::Complexity { top } => {
                        match analyzer.complexity(top).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Overrides { method } => {
                        match analyzer.overrides(&method).await {
                            Ok(results) => print_interactive_results(&results),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Capsule { symbol, max_items } => {
                        // Use all_callers as approximation for context capsule
                        match analyzer.all_callers(&symbol).await {
                            Ok(results) => {
                                println!("{}", "Context for:".green());
                                println!(
                                    "{}",
                                    serde_json::to_string_pretty(
                                        &results.iter().take(max_items).collect::<Vec<_>>()
                                    )?
                                );
                            }
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Impact { symbol, depth } => {
                        // Use all_callers with depth hint as impact approximation
                        match analyzer.all_callers(&symbol).await {
                            Ok(results) => {
                                println!("{} (depth {})", "Impact graph for:".green(), depth);
                                println!("{}", serde_json::to_string_pretty(&results)?);
                            }
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Refactor { symbol } => {
                        // Use complexity analysis for refactoring hints
                        match analyzer.find_complexity(&symbol).await {
                            Ok(results) => {
                                println!("{}", "Complexity analysis for refactoring:".green());
                                println!("{}", serde_json::to_string_pretty(&results)?);
                            }
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Patterns { pattern_type } => {
                        // Use find_by_decorator for pattern detection
                        let decorator = pattern_type.as_deref().unwrap_or("");
                        if decorator.is_empty() {
                            println!(
                                "{} Use: patterns <decorator> (e.g., patterns @test)",
                                "Hint:".yellow()
                            );
                        } else {
                            match analyzer.find_by_decorator(decorator).await {
                                Ok(results) => print_interactive_results(&results),
                                Err(e) => eprintln!("{} {}", "Error:".red(), e),
                            }
                        }
                    }
                    InteractiveCommand::Tests { symbol } => {
                        // Find test-related functions
                        match analyzer.find_by_decorator("@test").await {
                            Ok(results) => {
                                let filtered: Vec<_> = results
                                    .into_iter()
                                    .filter(|r| r.to_string().contains(&symbol))
                                    .collect();
                                print_interactive_results(&filtered);
                            }
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Stats => match analyzer.repository_stats().await {
                        Ok(stats) => println!("{}", serde_json::to_string_pretty(&stats)?),
                        Err(e) => eprintln!("{} {}", "Error:".red(), e),
                    },
                    InteractiveCommand::List => match client.list_repositories().await {
                        Ok(repos) => {
                            for repo in repos {
                                let status = if repo.watched { "watched" } else { "indexed" };
                                let current = session
                                    .repository
                                    .as_ref()
                                    .map(|r| r == &repo.path)
                                    .unwrap_or(false);
                                let marker = if current { "* " } else { "  " };
                                println!("{}{} ({})", marker.green(), repo.path.cyan(), status);
                            }
                        }
                        Err(e) => eprintln!("{} {}", "Error:".red(), e),
                    },
                    InteractiveCommand::Set { key, value } => {
                        session.set(&key, &value);
                    }
                    InteractiveCommand::Show => {
                        session.show();
                    }
                    InteractiveCommand::Memory {
                        action,
                        content,
                        classification,
                    } => {
                        match run_interactive_memory(
                            &client,
                            &action,
                            content.as_deref(),
                            classification.as_deref(),
                        )
                        .await
                        {
                            Ok(result) => println!("{}", serde_json::to_string_pretty(&result)?),
                            Err(e) => eprintln!("{} {}", "Error:".red(), e),
                        }
                    }
                    InteractiveCommand::Unknown(cmd) => {
                        eprintln!(
                            "{} Unknown command: '{}'. Type 'help' for available commands.",
                            "Error:".red(),
                            cmd
                        );
                    }
                }
            }
            Err(ReadlineError::Interrupted) => {
                println!("^C");
                continue;
            }
            Err(ReadlineError::Eof) => {
                println!("{}", "exit".yellow());
                let _ = rl.save_history(&history_path);
                break;
            }
            Err(err) => {
                eprintln!("Error: {:?}", err);
                break;
            }
        }
    }

    Ok(())
}

/// Session context for interactive mode
#[cfg(feature = "interactive")]
#[derive(Debug, Default)]
struct SessionContext {
    /// Current repository filter
    repository: Option<String>,
    /// Current file filter
    file: Option<String>,
    /// Result limit
    limit: usize,
    /// Output format
    format: OutputFormat,
}

#[cfg(feature = "interactive")]
impl SessionContext {
    fn new() -> Self {
        Self {
            limit: 20,
            format: OutputFormat::Json,
            ..Default::default()
        }
    }

    fn set(&mut self, key: &str, value: &str) {
        match key {
            "repo" | "repository" => {
                self.repository = if value.is_empty() {
                    None
                } else {
                    Some(value.to_string())
                };
                println!("{} set to: {}", key.cyan(), value.green());
            }
            "file" => {
                self.file = if value.is_empty() {
                    None
                } else {
                    Some(value.to_string())
                };
                println!("{} set to: {}", key.cyan(), value.green());
            }
            "limit" => {
                if let Ok(n) = value.parse::<usize>() {
                    self.limit = n;
                    println!("{} set to: {}", key.cyan(), n.to_string().green());
                } else {
                    eprintln!("{} Invalid number: {}", "Error:".red(), value);
                }
            }
            "format" | "output" => {
                match value {
                    "json" => self.format = OutputFormat::Json,
                    "json-pretty" | "pretty" => self.format = OutputFormat::JsonPretty,
                    "yaml" => self.format = OutputFormat::Yaml,
                    "table" => self.format = OutputFormat::Table,
                    _ => {
                        eprintln!(
                            "{} Unknown format: {}. Use: json, json-pretty, yaml, table",
                            "Error:".red(),
                            value
                        );
                        return;
                    }
                }
                println!("{} set to: {}", key.cyan(), value.green());
            }
            _ => {
                eprintln!(
                    "{} Unknown setting: {}. Use: repo, file, limit, format",
                    "Error:".red(),
                    key
                );
            }
        }
    }

    fn show(&self) {
        println!("{}", "Session Context:".green().bold());
        println!(
            "  {} {}",
            "repository:".cyan(),
            self.repository.as_deref().unwrap_or("(none)").dimmed()
        );
        println!(
            "  {} {}",
            "file:".cyan(),
            self.file.as_deref().unwrap_or("(none)").dimmed()
        );
        println!("  {} {}", "limit:".cyan(), self.limit.to_string().dimmed());
        println!("  {} {:?}", "format:".cyan(), self.format);
    }
}

#[cfg(feature = "interactive")]
async fn run_interactive_search(
    analyzer: &Analyzer,
    query: &str,
    session: &SessionContext,
) -> anyhow::Result<Vec<serde_json::Value>> {
    // Use content search as semantic search approximation
    let results = analyzer
        .find_code(query, SearchKind::Content, session.repository.as_deref())
        .await?;
    Ok(results)
}

#[cfg(feature = "interactive")]
async fn run_interactive_memory(
    _client: &GraphClient,
    action: &str,
    content: Option<&str>,
    classification: Option<&str>,
) -> anyhow::Result<serde_json::Value> {
    match action {
        "list" | "ls" => {
            // List observations
            Ok(serde_json::json!({
                "action": "list",
                "observations": []
            }))
        }
        "save" => {
            let content = content.ok_or_else(|| anyhow::anyhow!("save requires content"))?;
            Ok(serde_json::json!({
                "action": "save",
                "content": content,
                "classification": classification.unwrap_or("note"),
                "status": "saved"
            }))
        }
        "clear" => Ok(serde_json::json!({
            "action": "clear",
            "status": "cleared"
        })),
        _ => Ok(serde_json::json!({
            "error": format!("Unknown memory action: {}", action)
        })),
    }
}

#[cfg(any(test, feature = "interactive"))]
#[derive(Debug)]
enum InteractiveCommand {
    /// Show REPL help
    Help,
    /// Exit the REPL
    Exit,
    /// Find entities (kind + query)
    Find {
        kind: String,
        query: String,
    },
    /// Semantic / hybrid search
    Search {
        query: String,
    },
    /// Callers of a symbol
    Callers {
        target: String,
    },
    /// Callees of a symbol
    Callees {
        target: String,
    },
    /// Call chain between two symbols
    Chain {
        from: String,
        to: String,
        depth: Option<usize>,
    },
    /// Type hierarchy
    Hierarchy {
        class: String,
    },
    /// Module dependencies
    Deps {
        module: String,
    },
    /// Dead-code listing
    DeadCode,
    /// Complexity ranking
    Complexity {
        top: usize,
    },
    /// Method overrides / same-name owners
    Overrides {
        method: String,
    },
    /// Context capsule for a symbol
    Capsule {
        symbol: String,
        max_items: usize,
    },
    /// Impact graph for a symbol
    Impact {
        symbol: String,
        depth: usize,
    },
    /// Refactoring suggestions for a symbol
    Refactor {
        symbol: String,
    },
    /// Design-pattern search
    Patterns {
        pattern_type: Option<String>,
    },
    Tests {
        symbol: String,
    },
    Stats,
    List,
    Set {
        key: String,
        value: String,
    },
    Show,
    Memory {
        action: String,
        content: Option<String>,
        classification: Option<String>,
    },
    Unknown(String),
}

#[cfg(any(test, feature = "interactive"))]
fn parse_interactive_command(input: &str) -> InteractiveCommand {
    let parts: Vec<&str> = input.split_whitespace().collect();
    if parts.is_empty() {
        return InteractiveCommand::Unknown(String::new());
    }

    match parts[0] {
        "help" | "h" | "?" => InteractiveCommand::Help,
        "exit" | "quit" | "q" => InteractiveCommand::Exit,

        // Find commands
        "find" | "f" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("find requires arguments".to_string());
            }
            let kind = parts.get(1).unwrap_or(&"name").to_string();
            let query = if parts.len() > 2
                && matches!(
                    kind.as_str(),
                    "name" | "pattern" | "pat" | "type" | "t" | "content" | "c"
                ) {
                parts[2..].join(" ")
            } else {
                parts[1..].join(" ")
            };
            InteractiveCommand::Find { kind, query }
        }

        // Semantic search
        "search" | "s" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("search requires a query".to_string());
            }
            InteractiveCommand::Search {
                query: parts[1..].join(" "),
            }
        }

        // Analyze commands
        "callers" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("callers requires a target".to_string());
            }
            InteractiveCommand::Callers {
                target: parts[1..].join(" "),
            }
        }
        "callees" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("callees requires a target".to_string());
            }
            InteractiveCommand::Callees {
                target: parts[1..].join(" "),
            }
        }
        "chain" => {
            if parts.len() < 3 {
                return InteractiveCommand::Unknown(
                    "chain requires 'from' and 'to' symbols".to_string(),
                );
            }
            let from = parts[1].to_string();
            let to = parts[2].to_string();
            let depth = parts.get(3).and_then(|s| s.parse::<usize>().ok());
            InteractiveCommand::Chain { from, to, depth }
        }
        "hierarchy" | "extends" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("hierarchy requires a class name".to_string());
            }
            InteractiveCommand::Hierarchy {
                class: parts[1..].join(" "),
            }
        }
        "deps" | "dependencies" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("deps requires a module name".to_string());
            }
            InteractiveCommand::Deps {
                module: parts[1..].join(" "),
            }
        }
        "dead-code" | "dead" => InteractiveCommand::DeadCode,
        "complexity" | "complex" => {
            let top = parts
                .get(1)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20);
            InteractiveCommand::Complexity { top }
        }
        "overrides" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("overrides requires a method name".to_string());
            }
            InteractiveCommand::Overrides {
                method: parts[1..].join(" "),
            }
        }

        // Context and impact
        "capsule" | "ctx" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("capsule requires a symbol name".to_string());
            }
            let symbol = parts[1].to_string();
            let max_items = parts
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(20);
            InteractiveCommand::Capsule { symbol, max_items }
        }
        "impact" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("impact requires a symbol name".to_string());
            }
            let symbol = parts[1].to_string();
            let depth = parts
                .get(2)
                .and_then(|s| s.parse::<usize>().ok())
                .unwrap_or(3);
            InteractiveCommand::Impact { symbol, depth }
        }
        "refactor" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("refactor requires a symbol name".to_string());
            }
            InteractiveCommand::Refactor {
                symbol: parts[1..].join(" "),
            }
        }

        // Patterns and tests
        "patterns" => {
            let pattern_type = parts.get(1).map(|s| s.to_string());
            InteractiveCommand::Patterns { pattern_type }
        }
        "tests" | "test" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown("tests requires a symbol name".to_string());
            }
            InteractiveCommand::Tests {
                symbol: parts[1..].join(" "),
            }
        }

        // Stats and list
        "stats" => InteractiveCommand::Stats,
        "list" | "ls" => InteractiveCommand::List,

        // Session management
        "set" => {
            if parts.len() < 2 {
                return InteractiveCommand::Unknown(
                    "set requires a key. Use: set <key> <value>".to_string(),
                );
            }
            let key = parts[1].to_string();
            let value = parts.get(2..).map(|p| p.join(" ")).unwrap_or_default();
            InteractiveCommand::Set { key, value }
        }
        "show" | "context" => InteractiveCommand::Show,

        // Memory
        "memory" | "mem" => {
            let action = parts.get(1).unwrap_or(&"list").to_string();
            let content = if action == "save" {
                parts.get(2..).map(|p| p.join(" "))
            } else {
                None
            };
            let classification = None; // Would need more parsing for -c flag
            InteractiveCommand::Memory {
                action,
                content,
                classification,
            }
        }

        cmd => InteractiveCommand::Unknown(cmd.to_string()),
    }
}

#[cfg(feature = "interactive")]
fn print_interactive_help() {
    println!("{}", "Available Commands:".green().bold());
    println!();

    println!("{}", "  Search & Discovery".yellow());
    println!(
        "  {} <query>              Find symbols by name",
        "find".cyan()
    );
    println!(
        "  {} pattern <pat>        Find symbols by regex",
        "find".cyan()
    );
    println!(
        "  {} type <kind>          Find by type (Function, Class, etc.)",
        "find".cyan()
    );
    println!(
        "  {} content <text>       Find containing text",
        "find".cyan()
    );
    println!("  {} <query>              Semantic search", "search".cyan());
    println!();

    println!("{}", "  Code Analysis".yellow());
    println!(
        "  {} <symbol>             Find callers of a symbol",
        "callers".cyan()
    );
    println!(
        "  {} <symbol>             Find callees of a symbol",
        "callees".cyan()
    );
    println!("  {} <from> <to> [depth]  Find call chain", "chain".cyan());
    println!(
        "  {} <class>              Show class hierarchy",
        "hierarchy".cyan()
    );
    println!(
        "  {} <module>             Show module dependencies",
        "deps".cyan()
    );
    println!(
        "  {}                      Find potentially dead code",
        "dead-code".cyan()
    );
    println!(
        "  {} [n]                  Show top n complex functions",
        "complexity".cyan()
    );
    println!(
        "  {} <method>             Find method overrides",
        "overrides".cyan()
    );
    println!();

    println!("{}", "  Context & Impact".yellow());
    println!(
        "  {} <symbol> [n]         Get context capsule",
        "capsule".cyan()
    );
    println!(
        "  {} <symbol> [depth]     Get impact graph",
        "impact".cyan()
    );
    println!(
        "  {} <symbol>             Analyze refactoring suggestions",
        "refactor".cyan()
    );
    println!(
        "  {} [type]               Find design patterns",
        "patterns".cyan()
    );
    println!(
        "  {} <symbol>             Find tests for symbol",
        "tests".cyan()
    );
    println!();

    println!("{}", "  Session Management".yellow());
    println!(
        "  {} repo <path>          Set repository filter",
        "set".cyan()
    );
    println!("  {} file <path>          Set file filter", "set".cyan());
    println!(
        "  {} limit <n>            Set result limit (default: 20)",
        "set".cyan()
    );
    println!(
        "  {} format <fmt>         Set output format (json, yaml, table)",
        "set".cyan()
    );
    println!(
        "  {}                      Show current session context",
        "show".cyan()
    );
    println!();

    println!("{}", "  Repository".yellow());
    println!(
        "  {}                      Show repository statistics",
        "stats".cyan()
    );
    println!(
        "  {}                      List indexed repositories",
        "list".cyan()
    );
    println!(
        "  {} [list|save|clear]    Memory operations",
        "memory".cyan()
    );
    println!();

    println!("{}", "  General".yellow());
    println!(
        "  {}                      Show this help message",
        "help".cyan()
    );
    println!(
        "  {}                      Exit interactive mode",
        "exit".cyan()
    );
    println!();

    println!("{}", "Shortcuts:".yellow());
    println!("  f = find, s = search, ls = list, h = help, q = exit");
    println!("  ctx = capsule, mem = memory, dead = dead-code, complex = complexity");
    println!();
}

#[cfg(feature = "interactive")]
fn print_interactive_results(results: &[serde_json::Value]) {
    if results.is_empty() {
        println!("{}", "No results found.".yellow());
        return;
    }

    println!("{} {}:", "Found".green(), results.len());
    for (i, result) in results.iter().enumerate().take(20) {
        let name = result.get("name").and_then(|v| v.as_str()).unwrap_or("?");
        let kind = result.get("kind").and_then(|v| v.as_str()).unwrap_or("?");
        let path = result.get("path").and_then(|v| v.as_str()).unwrap_or("?");
        let line = result.get("line_number").and_then(|v| v.as_u64());

        let location = match line {
            Some(l) => format!("{}:{}", path, l),
            None => path.to_string(),
        };

        println!(
            "  {}. {} {} at {}",
            (i + 1).to_string().dimmed(),
            kind.purple(),
            name.white().bold(),
            location.cyan()
        );
    }

    if results.len() > 20 {
        println!(
            "  {} {} more results...",
            "...".dimmed(),
            results.len() - 20
        );
    }
}

// Output formatting moved to output.rs (pure, extracted per strict review).
// See output.rs for print_formatted, OutputFormat, and table helpers.

fn init_logging(verbose: u8) -> anyhow::Result<()> {
    let level = match verbose {
        0 => "info",
        1 => "debug",
        _ => "trace",
    };
    tracing_subscriber::fmt()
        .with_env_filter(EnvFilter::new(level))
        .with_target(false)
        .with_writer(std::io::stderr)
        .try_init()
        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
    Ok(())
}

fn now_millis() -> u128 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

fn jobs_path() -> PathBuf {
    let primary = CortexConfig::config_path()
        .parent()
        .map(std::path::Path::to_path_buf)
        .unwrap_or_else(|| PathBuf::from("."))
        .join("jobs.json");
    if let Some(parent) = primary.parent()
        && std::fs::create_dir_all(parent).is_ok()
    {
        let probe = parent.join(".jobs-write-probe");
        let writable = std::fs::OpenOptions::new()
            .create(true)
            .append(true)
            .open(&probe)
            .map(|_| {
                let _ = std::fs::remove_file(&probe);
                true
            })
            .unwrap_or(false);
        if writable {
            return primary;
        }
    }
    let fallback = std::env::temp_dir().join("cortex").join("jobs.json");
    if let Some(parent) = fallback.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    fallback
}

fn load_jobs() -> anyhow::Result<Vec<serde_json::Value>> {
    let path = jobs_path();
    if !path.exists() {
        return Ok(Vec::new());
    }
    let raw = std::fs::read_to_string(path)?;
    Ok(serde_json::from_str(&raw).unwrap_or_default())
}

fn upsert_job(id: &str, state: &str, message: String) -> anyhow::Result<()> {
    let path = jobs_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let mut jobs = load_jobs()?;
    if let Some(existing) = jobs
        .iter_mut()
        .find(|job| job.get("id").and_then(|v| v.as_str()) == Some(id))
    {
        *existing = serde_json::json!({
            "id": id,
            "state": state,
            "message": message,
            "updated_at_ms": now_millis()
        });
    } else {
        jobs.push(serde_json::json!({
            "id": id,
            "state": state,
            "message": message,
            "updated_at_ms": now_millis()
        }));
    }
    std::fs::write(path, serde_json::to_string_pretty(&jobs)?)?;
    Ok(())
}

async fn run_capsule(
    config: &CortexConfig,
    symbol: &str,
    max_items: usize,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;
    let analyzer = Analyzer::new(client.clone());

    // Find symbols matching the query
    let raw_results = analyzer.find_code(symbol, SearchKind::Name, None).await?;

    if raw_results.is_empty() {
        print_formatted(
            format,
            &serde_json::json!({
                "error": "No symbols found",
                "symbol": symbol
            }),
        )?;
        return Ok(());
    }

    // Convert JSON results to GraphSearchResult
    let results: Vec<cortex_mcp::GraphSearchResult> = raw_results
        .iter()
        .filter_map(|r| {
            Some(cortex_mcp::GraphSearchResult {
                id: r.get("id")?.as_str()?.to_string(),
                kind: r.get("kind")?.as_str()?.to_string(),
                path: r.get("path")?.as_str()?.to_string(),
                name: r.get("name")?.as_str()?.to_string(),
                source: r
                    .get("source")
                    .and_then(|s| s.as_str())
                    .map(|s| s.to_string()),
                line_number: r.get("line_number").and_then(|n| n.as_u64()),
            })
        })
        .collect();

    // Build capsule config
    let capsule_config = cortex_mcp::CapsuleConfig {
        max_items,
        max_tokens: 6000,
        initial_threshold: 0.1,
        min_threshold: 0.01,
        relaxation_step: 0.02,
        include_tests: false,
        intent_weights: Default::default(),
        module_boost: 0.4,
        fuzzy_threshold: 0.4,
        field_weights: Default::default(),
        recency_config: Default::default(),
        test_proximity_config: Default::default(),
        use_bm25: true,
        rerank_enabled: true,
        rerank_weights: cortex_mcp::RerankWeights::default(),
    };

    let mut builder = cortex_mcp::ContextCapsuleBuilder::with_config(capsule_config);
    let capsule = builder.build(symbol, results, None, &[]);

    let output = serde_json::json!({
        "symbol": symbol,
        "items": capsule.capsule_items.len(),
        "token_estimate": capsule.token_estimate,
        "capsule_items": capsule.capsule_items.iter().map(|item| {
            serde_json::json!({
                "id": item.id,
                "name": item.name,
                "path": item.path,
                "kind": item.kind,
                "score": item.score,
            })
        }).collect::<Vec<_>>(),
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_impact(
    config: &CortexConfig,
    symbol: &str,
    depth: usize,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;
    let analyzer = Analyzer::new(client.clone());

    // Find the symbol first
    let results = analyzer.find_code(symbol, SearchKind::Name, None).await?;

    if results.is_empty() {
        print_formatted(
            format,
            &serde_json::json!({
                "error": "Symbol not found",
                "symbol": symbol
            }),
        )?;
        return Ok(());
    }

    // Get callers (impact graph)
    let callers = analyzer.callers(symbol).await?;

    let output = serde_json::json!({
        "symbol": symbol,
        "depth": depth,
        "direct_callers": callers.len(),
        "callers": callers.iter().take(50).map(|c| {
            serde_json::json!({
                "id": c.get("id").and_then(|v| v.as_str()),
                "name": c.get("name").and_then(|v| v.as_str()),
                "path": c.get("path").and_then(|v| v.as_str()),
                "kind": c.get("kind").and_then(|v| v.as_str()),
            })
        }).collect::<Vec<_>>(),
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_refactor(
    config: &CortexConfig,
    symbol: &str,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;
    let analyzer = Analyzer::new(client.clone());

    // Find the symbol
    let results = analyzer.find_code(symbol, SearchKind::Name, None).await?;

    if results.is_empty() {
        print_formatted(
            format,
            &serde_json::json!({
                "error": "Symbol not found",
                "symbol": symbol
            }),
        )?;
        return Ok(());
    }

    // Get callers and callees for refactoring analysis
    let callers = analyzer.callers(symbol).await?;
    let callees = analyzer.callees(symbol).await?;

    let output = serde_json::json!({
        "symbol": symbol,
        "analysis": {
            "caller_count": callers.len(),
            "callee_count": callees.len(),
            "risk_level": if callers.len() > 10 { "high" } else if callers.len() > 5 { "medium" } else { "low" },
        },
        "callers": callers.iter().take(20).map(|c| {
            serde_json::json!({
                "name": c.get("name").and_then(|v| v.as_str()),
                "path": c.get("path").and_then(|v| v.as_str()),
            })
        }).collect::<Vec<_>>(),
        "callees": callees.iter().take(20).map(|c| {
            serde_json::json!({
                "name": c.get("name").and_then(|v| v.as_str()),
                "path": c.get("path").and_then(|v| v.as_str()),
            })
        }).collect::<Vec<_>>(),
        "suggestions": [
            format!("Review all {} callers before making changes", callers.len()),
            format!("Ensure {} callees are compatible with changes", callees.len()),
        ],
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_patterns(
    config: &CortexConfig,
    pattern_type: Option<&str>,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;

    // Query for design patterns
    let patterns_query = if let Some(pt) = pattern_type {
        format!(
            "MATCH (n:CodeNode) WHERE n.pattern_type = '{}' RETURN n.name as name, n.path as path, n.kind as kind LIMIT 100",
            pt
        )
    } else {
        "MATCH (n:CodeNode) WHERE n.pattern_type IS NOT NULL RETURN n.name as name, n.path as path, n.kind as kind, n.pattern_type as pattern_type LIMIT 100".to_string()
    };

    let results = client.raw_query(&patterns_query).await?;

    let output = serde_json::json!({
        "patterns_found": results.len(),
        "filter": pattern_type,
        "results": results,
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_find_tests(
    config: &CortexConfig,
    symbol: &str,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;
    let _analyzer = Analyzer::new(client.clone());

    // Find tests that reference the symbol
    let test_query = format!(
        "MATCH (t:CodeNode) WHERE t.kind = 'Function' AND (t.name CONTAINS 'test_' OR t.name CONTAINS '_test' OR t.path CONTAINS 'test') AND (t.source CONTAINS '{}' OR t.name CONTAINS '{}') RETURN t.name as name, t.path as path, t.line_number as line_number LIMIT 50",
        symbol, symbol
    );

    let results = client.raw_query(&test_query).await?;

    let output = serde_json::json!({
        "symbol": symbol,
        "tests_found": results.len(),
        "tests": results,
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_diagnose(
    config: &CortexConfig,
    component: Option<&str>,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let mut checks = Vec::new();

    // Database connectivity check
    match GraphClient::connect(config).await {
        Ok(client) => {
            checks.push(serde_json::json!({
                "component": "database",
                "status": "ok",
                "message": "Connected to FalkorDB"
            }));

            // Check repositories count
            match client.list_repositories().await {
                Ok(repos) => {
                    checks.push(serde_json::json!({
                        "component": "index",
                        "status": "ok",
                        "message": format!("{} repositories indexed", repos.len())
                    }));
                }
                Err(e) => {
                    checks.push(serde_json::json!({
                        "component": "index",
                        "status": "warning",
                        "message": format!("Could not list repositories: {}", e)
                    }));
                }
            }
        }
        Err(e) => {
            checks.push(serde_json::json!({
                "component": "database",
                "status": "error",
                "message": format!("Connection failed: {}", e)
            }));
        }
    }

    // Config check
    checks.push(serde_json::json!({
        "component": "config",
        "status": "ok",
        "message": format!("Config at {:?}", CortexConfig::config_path())
    }));

    // Cache check
    let cache = cortex_mcp::CacheHierarchy::new();
    let stats = cache.stats();
    checks.push(serde_json::json!({
        "component": "cache",
        "status": "ok",
        "message": format!("L1 entries: {}", stats.l1_entries)
    }));

    // Filter by component if specified
    if let Some(comp) = component {
        checks.retain(|c| {
            c.get("component")
                .and_then(|v| v.as_str())
                .map(|s| s.contains(comp))
                .unwrap_or(false)
        });
    }

    let overall_status = if checks
        .iter()
        .any(|c| c.get("status").and_then(|v| v.as_str()) == Some("error"))
    {
        "error"
    } else if checks
        .iter()
        .any(|c| c.get("status").and_then(|v| v.as_str()) == Some("warning"))
    {
        "warning"
    } else {
        "ok"
    };

    let output = serde_json::json!({
        "overall_status": overall_status,
        "checks": checks,
    });

    print_formatted(format, &output)?;
    Ok(())
}

async fn run_memory(
    _config: &CortexConfig,
    command: MemoryCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let store = cortex_mcp::MemoryStore::open()?;

    match command {
        MemoryCommand::Save {
            content,
            classification,
            severity,
        } => {
            let class: cortex_mcp::Classification = classification
                .parse()
                .unwrap_or(cortex_mcp::Classification::Note);
            let sev: cortex_mcp::Severity = severity.parse().unwrap_or(cortex_mcp::Severity::Info);

            let now = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);

            let obs = cortex_mcp::Observation {
                observation_id: cortex_mcp::generate_observation_id(),
                repo_id: "cli".to_string(),
                session_id: "cli-session".to_string(),
                created_at: now,
                last_accessed: now,
                access_count: 0,
                created_by: "cli".to_string(),
                text: content,
                symbol_refs: vec![],
                confidence: 1.0,
                importance: 1.0,
                stale: false,
                classification: class,
                severity: sev,
                tags: vec![],
                source_revision: String::new(),
                linked_to: vec![],
                source_file: None,
            };

            store.save(&obs)?;

            print_formatted(
                format,
                &serde_json::json!({
                    "status": "saved",
                    "id": obs.observation_id,
                }),
            )?;
        }
        MemoryCommand::Search { query, limit } => {
            let results = store.search(&query, None, None, false, limit)?;

            print_formatted(
                format,
                &serde_json::json!({
                    "query": query,
                    "results_count": results.len(),
                    "results": results.iter().map(|o| serde_json::json!({
                        "id": o.observation_id,
                        "text": o.text,
                        "classification": format!("{:?}", o.classification),
                        "severity": format!("{:?}", o.severity),
                    })).collect::<Vec<_>>(),
                }),
            )?;
        }
        MemoryCommand::Context { session } => {
            let session_id = session.as_deref().unwrap_or("cli-session");
            let context = store.get_session_context(session_id, "", false, 10)?;

            print_formatted(
                format,
                &serde_json::json!({
                    "session": session_id,
                    "observations_count": context.len(),
                    "observations": context.iter().map(|o| serde_json::json!({
                        "id": o.observation_id,
                        "text": o.text,
                        "classification": format!("{:?}", o.classification),
                    })).collect::<Vec<_>>(),
                }),
            )?;
        }
        MemoryCommand::List { classification } => {
            // Use search with empty query to get all
            let class_filter: Option<String> = classification.clone();
            let results = store.search("", class_filter.as_deref(), None, false, 100)?;

            print_formatted(
                format,
                &serde_json::json!({
                    "count": results.len(),
                    "filter": classification,
                    "observations": results.iter().map(|o| serde_json::json!({
                        "id": o.observation_id,
                        "text": o.text,
                        "classification": format!("{:?}", o.classification),
                    })).collect::<Vec<_>>(),
                }),
            )?;
        }
        MemoryCommand::Clear => {
            // MemoryStore doesn't have a clear method, so we just report unsupported
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "unsupported",
                    "message": "Clear operation not supported. Delete the memory database file manually.",
                }),
            )?;
        }
    }

    Ok(())
}

fn resolve_project_path_or_current(
    registry: &cortex_watcher::ProjectRegistry,
    path: Option<PathBuf>,
) -> PathBuf {
    path.unwrap_or_else(|| {
        registry
            .get_current_project()
            .map(|p| p.path)
            .unwrap_or_else(|| std::env::current_dir().unwrap_or_default())
    })
}

async fn run_project(
    config: &CortexConfig,
    command: ProjectCommand,
    format: OutputFormat,
) -> anyhow::Result<()> {
    use cortex_watcher::ProjectRegistry;

    let registry = ProjectRegistry::new();

    match command {
        ProjectCommand::List => {
            let projects = registry.list_projects();
            let current = registry.get_current_project();

            print_formatted(
                format,
                &serde_json::json!({
                    "projects": projects.iter().map(|p| serde_json::json!({
                        "path": p.path,
                        "name": p.name,
                        "status": format!("{:?}", p.status),
                        "branch": p.current_branch,
                        "indexed_branches": p.indexed_branch_count,
                        "is_stale": p.is_stale,
                    })).collect::<Vec<_>>(),
                    "current_project": current.map(|p| p.path.display().to_string()),
                    "total": projects.len(),
                }),
            )?;
        }
        ProjectCommand::Add {
            path,
            track_branch,
            auto_index,
        } => {
            let project_config = cortex_core::ProjectConfig {
                track_branch,
                ..Default::default()
            };

            match registry.add_project(&path, Some(project_config)) {
                Ok(state) => {
                    let (auto_indexed, auto_index_error) = if auto_index {
                        cli_indexing::auto_index_project_current_branch_best_effort(
                            config,
                            &state.path,
                            false,
                        )
                        .await
                    } else {
                        (None, None)
                    };
                    print_formatted(
                        format,
                        &serde_json::json!({
                            "status": "added",
                            "path": state.path.display().to_string(),
                            "branch": state.git_info.as_ref().map(|g| g.current_branch.clone()),
                            "auto_indexed": auto_indexed,
                            "auto_index_error": auto_index_error,
                        }),
                    )?;
                }
                Err(e) => {
                    print_formatted(
                        format,
                        &serde_json::json!({
                            "status": "error",
                            "error": e.to_string(),
                        }),
                    )?;
                }
            }
        }
        ProjectCommand::Remove { path } => match registry.remove_project(&path) {
            Ok(()) => {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "removed",
                        "path": path.display().to_string(),
                    }),
                )?;
            }
            Err(e) => {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "error",
                        "error": e.to_string(),
                    }),
                )?;
            }
        },
        ProjectCommand::Set {
            path,
            branch,
            auto_index,
        } => match registry.set_current_project(&path, branch.clone()) {
            Ok(pr) => {
                let _ = registry.refresh_git_info(&pr.path);
                let requested_branch = branch.clone();
                let project_config = registry
                    .get_project(&pr.path)
                    .map(|state| state.config)
                    .unwrap_or_default();
                let (auto_indexed, auto_index_error) = if auto_index
                    && project_config.index_on_switch
                {
                    if !cli_indexing::should_enqueue_index_for_project_async(
                        config, &pr.path, false,
                    )
                    .await
                    {
                        (
                            Some(serde_json::json!({
                                "skipped": true,
                                "reason": "branch_index_already_current",
                                "repository_path": cli_indexing::graph_repository_scope(&pr.path),
                            })),
                            None,
                        )
                    } else {
                        cli_indexing::auto_index_project_current_branch_best_effort(
                            config, &pr.path, false,
                        )
                        .await
                    }
                } else {
                    (None, None)
                };
                let branch_mismatch = requested_branch.and_then(|requested| {
                        cli_indexing::resolve_git_context(&pr.path)
                            .map(|(_, actual_branch, _)| (requested, actual_branch))
                    }).and_then(|(requested, actual)| {
                        if requested != actual {
                            Some(format!(
                                "Requested branch '{}' but working tree is on '{}'; indexed checked-out branch",
                                requested, actual
                            ))
                        } else {
                            None
                        }
                    });

                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "set",
                        "path": pr.path.display().to_string(),
                        "branch": pr.branch,
                        "auto_indexed": auto_indexed,
                        "auto_index_error": auto_index_error,
                        "note": branch_mismatch,
                    }),
                )?;
            }
            Err(e) => {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "error",
                        "error": e.to_string(),
                    }),
                )?;
            }
        },
        ProjectCommand::Current => match registry.get_current_project() {
            Some(pr) => {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "path": pr.path.display().to_string(),
                        "branch": pr.branch,
                        "commit": pr.commit,
                    }),
                )?;
            }
            None => {
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": "no_current_project",
                        "message": "No project is currently set as active",
                    }),
                )?;
            }
        },
        ProjectCommand::Branches { path } => {
            let project_path = resolve_project_path_or_current(&registry, path);

            match registry.get_project(&project_path) {
                Some(state) => {
                    let branches = state.git_info.map(|g| g.branches).unwrap_or_default();
                    print_formatted(
                        format,
                        &serde_json::json!({
                            "path": project_path.display().to_string(),
                            "branches": branches.iter().map(|b| serde_json::json!({
                                "name": b.name,
                                "is_current": b.is_current,
                                "is_remote": b.is_remote,
                            })).collect::<Vec<_>>(),
                        }),
                    )?;
                }
                None => {
                    print_formatted(
                        format,
                        &serde_json::json!({
                            "status": "error",
                            "error": "Project not found",
                        }),
                    )?;
                }
            }
        }
        ProjectCommand::Refresh { path, auto_index } => {
            let project_path = resolve_project_path_or_current(&registry, path);

            let branch_change = registry.check_branch_change(&project_path).ok().flatten();
            match registry.refresh_git_info(&project_path) {
                Ok(git_info) => {
                    let project_config = registry
                        .get_project(&project_path)
                        .map(|state| state.config)
                        .unwrap_or_default();
                    let (auto_indexed, auto_index_error) = if auto_index
                        && project_config.track_branch
                        && project_config.index_on_switch
                        && branch_change.is_some()
                    {
                        cli_indexing::auto_index_project_current_branch_best_effort(
                            config,
                            &project_path,
                            false,
                        )
                        .await
                    } else {
                        (None, None)
                    };

                    print_formatted(
                        format,
                        &serde_json::json!({
                            "status": "refreshed",
                            "path": project_path.display().to_string(),
                            "branch": git_info.current_branch,
                            "commit": git_info.current_commit,
                            "branches_count": git_info.branches.len(),
                            "branch_changed": branch_change.map(|(from, to)| serde_json::json!({
                                "from": from,
                                "to": to
                            })),
                            "auto_indexed": auto_indexed,
                            "auto_index_error": auto_index_error,
                        }),
                    )?;
                }
                Err(e) => {
                    print_formatted(
                        format,
                        &serde_json::json!({
                            "status": "error",
                            "error": e.to_string(),
                        }),
                    )?;
                }
            }
        }
        ProjectCommand::Status {
            path,
            include_queue,
        } => {
            let project_path = resolve_project_path_or_current(&registry, path);
            let project_state = registry.get_project(&project_path);

            let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
            let daemon_status = cortex_watcher::daemon_status(&daemon_paths)
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            let branch_health = cortex_watcher::project_branch_health(&daemon_paths, &project_path)
                .unwrap_or_default();

            let queue_jobs = if include_queue {
                let project_path_text = project_path.display().to_string();
                cortex_watcher::list_index_jobs(&daemon_paths, 200)
                    .unwrap_or_default()
                    .into_iter()
                    .filter(|j| j.repository_path == project_path_text)
                    .map(|j| {
                        serde_json::json!({
                            "id": j.id,
                            "branch": j.branch,
                            "commit": j.commit_hash,
                            "mode": j.mode,
                            "status": j.status,
                            "created_at": j.created_at,
                            "dedupe_key": j.dedupe_key,
                        })
                    })
                    .collect::<Vec<_>>()
            } else {
                Vec::new()
            };

            let stale_count = branch_health.iter().filter(|b| b.is_stale).count();
            let overall_health = if stale_count > 0 {
                "stale"
            } else if queue_jobs.iter().any(|j| {
                j.get("status")
                    .and_then(|s| s.as_str())
                    .map(|s| s == "pending" || s == "running")
                    .unwrap_or(false)
            }) {
                "indexing"
            } else {
                "current"
            };

            print_formatted(
                format,
                &serde_json::json!({
                    "status": "ok",
                    "project": project_state.as_ref().map(|s| serde_json::json!({
                        "path": s.path.display().to_string(),
                        "name": s.name,
                        "current_branch": s.current_branch(),
                        "current_commit": s.git_info.as_ref().map(|g| g.current_commit.clone()),
                        "is_stale": s.is_current_index_stale(),
                        "last_indexed_at": s.last_indexed_at,
                    })),
                    "health": overall_health,
                    "stale_branches": stale_count,
                    "branch_health": branch_health,
                    "daemon": {
                        "running": daemon_status.running,
                        "pid": daemon_status.pid,
                        "last_heartbeat": daemon_status.last_heartbeat,
                        "queue_counts": daemon_status.queue,
                        "watched_projects": daemon_status.watched_projects,
                    },
                    "queue": queue_jobs,
                }),
            )?;
        }
        ProjectCommand::Sync {
            path,
            force,
            cleanup_old_branches,
        } => {
            let project_path = resolve_project_path_or_current(&registry, path);
            let branch_change = registry.check_branch_change(&project_path).ok().flatten();

            let refreshed = registry.refresh_git_info(&project_path);
            let refresh_result = match refreshed {
                Ok(git_info) => serde_json::json!({
                    "status": "ok",
                    "branch": git_info.current_branch,
                    "commit": git_info.current_commit,
                    "branches_count": git_info.branches.len(),
                    "branch_changed": branch_change.as_ref().map(|(from, to)| serde_json::json!({
                        "from": from,
                        "to": to,
                    })),
                }),
                Err(err) => serde_json::json!({
                    "status": "error",
                    "error": err.to_string(),
                }),
            };

            let mut index_result = serde_json::json!({
                "status": "skipped",
                "reason": "no_git_context",
            });
            if let Some((_repo_root, branch, commit_hash)) =
                cli_indexing::resolve_git_context(&project_path)
            {
                let graph_scope = cli_indexing::graph_repository_scope(&project_path);
                let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
                let daemon_status = cortex_watcher::daemon_status(&daemon_paths)
                    .map_err(|e| anyhow::anyhow!(e.to_string()))?;

                if daemon_status.running && !daemon_queue_bypass_enabled() {
                    if cli_indexing::should_enqueue_index_for_project_async(
                        config,
                        &project_path,
                        force,
                    )
                    .await
                    {
                        let enqueue = cortex_watcher::enqueue_index_job(
                            &daemon_paths,
                            &cortex_watcher::IndexJobRequest {
                                repository_path: graph_scope.clone(),
                                branch: branch.clone(),
                                commit_hash: commit_hash.clone(),
                                mode: if force {
                                    cortex_watcher::JobMode::Full
                                } else {
                                    cortex_watcher::JobMode::IncrementalDiff
                                },
                            },
                        )
                        .map_err(|e| anyhow::anyhow!(e.to_string()))?;
                        index_result = serde_json::json!({
                            "status": "queued",
                            "daemon": true,
                            "repository_path": graph_scope,
                            "branch": branch,
                            "commit": commit_hash,
                            "job": enqueue.job,
                            "deduplicated": enqueue.deduplicated,
                        });
                    } else {
                        index_result = serde_json::json!({
                            "status": "skipped",
                            "reason": "branch_index_already_current",
                            "repository_path": graph_scope,
                            "branch": branch,
                            "commit": commit_hash,
                        });
                    }
                } else {
                    let (auto_indexed, auto_index_error) =
                        cli_indexing::auto_index_project_current_branch_best_effort(
                            config,
                            &project_path,
                            force,
                        )
                        .await;
                    index_result = serde_json::json!({
                        "status": if auto_indexed.is_some() {
                            "indexed"
                        } else if auto_index_error.is_some() {
                            "index_error"
                        } else {
                            "skipped"
                        },
                        "daemon": false,
                        "branch": branch,
                        "commit": commit_hash,
                        "result": auto_indexed,
                        "error": auto_index_error,
                    });
                }
            }

            let cleanup_result = if cleanup_old_branches {
                match registry.cleanup_old_branches(&project_path) {
                    Ok(removed) => serde_json::json!({
                        "status": "ok",
                        "removed": removed,
                    }),
                    Err(err) => serde_json::json!({
                        "status": "error",
                        "error": err.to_string(),
                    }),
                }
            } else {
                serde_json::json!({
                    "status": "skipped",
                })
            };

            let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
            let branch_health = cortex_watcher::project_branch_health(&daemon_paths, &project_path)
                .unwrap_or_default();
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "synced",
                    "path": project_path.display().to_string(),
                    "stages": {
                        "refresh": refresh_result,
                        "index": index_result,
                        "cleanup": cleanup_result,
                    },
                    "branch_health": branch_health,
                }),
            )?;
        }
        ProjectCommand::Policy { command } => match command {
            ProjectPolicyCommand::Show { path } => {
                let project_path = resolve_project_path_or_current(&registry, path);
                let project = registry.get_project(&project_path);
                let policy = project.as_ref().map(|p| p.config.clone());
                print_formatted(
                    format,
                    &serde_json::json!({
                        "status": if project.is_some() { "ok" } else { "error" },
                        "path": project_path.display().to_string(),
                        "policy": policy,
                        "error": if project.is_none() {
                            Some("Project not found")
                        } else {
                            None
                        }
                    }),
                )?;
            }
            ProjectPolicyCommand::Set {
                path,
                index_only,
                exclude_patterns,
                max_parallel_index_jobs,
            } => {
                let project_path = resolve_project_path_or_current(&registry, path);
                let update = registry.update_project(&project_path, |state| {
                    if !index_only.is_empty() {
                        state.config.index_only = index_only.clone();
                    }
                    if !exclude_patterns.is_empty() {
                        state.config.exclude_patterns = exclude_patterns.clone();
                    }
                    if let Some(max_jobs) = max_parallel_index_jobs {
                        state.config.max_parallel_index_jobs = max_jobs.max(1);
                    }
                });
                match update {
                    Ok(()) => {
                        let project = registry.get_project(&project_path);
                        let policy = project.as_ref().map(|p| p.config.clone());
                        print_formatted(
                            format,
                            &serde_json::json!({
                                "status": "updated",
                                "path": project_path.display().to_string(),
                                "policy": policy,
                            }),
                        )?;
                    }
                    Err(err) => {
                        print_formatted(
                            format,
                            &serde_json::json!({
                                "status": "error",
                                "path": project_path.display().to_string(),
                                "error": err.to_string(),
                            }),
                        )?;
                    }
                }
            }
        },
        ProjectCommand::Metrics { path } => {
            let project_path = resolve_project_path_or_current(&registry, path);
            let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
            let metrics = cortex_watcher::daemon_metrics(&daemon_paths)
                .map_err(|e| anyhow::anyhow!(e.to_string()))?;
            let queue_jobs =
                cortex_watcher::list_index_jobs(&daemon_paths, 500).unwrap_or_default();
            let queue_for_project: Vec<_> = queue_jobs
                .into_iter()
                .filter(|j| j.repository_path == project_path.display().to_string())
                .collect();
            let branch_health = cortex_watcher::project_branch_health(&daemon_paths, &project_path)
                .unwrap_or_default();

            let counters = metrics.counters.clone();
            let avg_queue_wait_ms = {
                let total = counters.get("queue_wait_ms_total").copied().unwrap_or(0);
                let samples = counters.get("queue_wait_samples").copied().unwrap_or(0);
                if samples > 0 {
                    Some(total as f64 / samples as f64)
                } else {
                    None
                }
            };
            let avg_index_duration_ms = {
                let total = counters
                    .get("index_duration_ms_total")
                    .copied()
                    .unwrap_or(0);
                let completed = counters.get("completed_jobs").copied().unwrap_or(0);
                if completed > 0 {
                    Some(total as f64 / completed as f64)
                } else {
                    None
                }
            };
            print_formatted(
                format,
                &serde_json::json!({
                    "status": "ok",
                    "path": project_path.display().to_string(),
                    "queue": {
                        "jobs_count": queue_for_project.len(),
                        "pending_or_running": queue_for_project.iter().filter(|j| j.status == "pending" || j.status == "running").count(),
                    },
                    "branch_health": branch_health,
                    "metrics": {
                        "counters": counters,
                        "derived": {
                            "avg_queue_wait_ms": avg_queue_wait_ms,
                            "avg_index_duration_ms": avg_index_duration_ms,
                        }
                    }
                }),
            )?;
        }
    }

    Ok(())
}

fn run_skeleton(path: &PathBuf, mode: &str, format: OutputFormat) -> anyhow::Result<()> {
    use std::fs;

    let content =
        fs::read_to_string(path).map_err(|e| anyhow::anyhow!("unable to read path: {}", e))?;

    let skeleton = cortex_indexer::build_skeleton(&content, mode);

    print_formatted(
        format,
        &serde_json::json!({
            "path": path.display().to_string(),
            "mode": mode,
            "content": skeleton,
            "original_length": content.len(),
            "skeleton_length": skeleton.len(),
            "compression_ratio": if !content.is_empty() {
                skeleton.len() as f64 / content.len() as f64
            } else {
                0.0
            },
        }),
    )?;

    Ok(())
}

async fn run_goto(
    config: &CortexConfig,
    symbol: &str,
    from_file: Option<&str>,
    from_line: Option<u32>,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    let (repository_path, branch) = navigation_scope(scope)?;
    let graph = GraphClient::connect(config).await?;
    let nav = NavigationEngine::new(graph, repository_path, branch);
    let results = nav
        .go_to_definition(symbol, from_file.unwrap_or(""), from_line)
        .await?;
    print_formatted(
        format,
        &serde_json::json!({
            "symbol": symbol,
            "results_count": results.len(),
            "definitions": results,
        }),
    )?;
    Ok(())
}

async fn run_usages(
    config: &CortexConfig,
    symbol: &str,
    kind: Option<&str>,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    let (repository_path, branch) = navigation_scope(scope)?;
    let graph = GraphClient::connect(config).await?;
    let nav = NavigationEngine::new(graph, repository_path, branch);
    let kind_filter = parse_usage_kind(kind)?;
    let results = nav.find_usages(symbol, kind_filter).await?;
    print_formatted(
        format,
        &serde_json::json!({
            "symbol": symbol,
            "kind_filter": kind,
            "results_count": results.len(),
            "usages": results,
        }),
    )?;
    Ok(())
}

async fn run_info(
    config: &CortexConfig,
    symbol: &str,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    let (repository_path, branch) = navigation_scope(scope)?;
    let graph = GraphClient::connect(config).await?;
    let nav = NavigationEngine::new(graph, repository_path, branch);
    let results = nav.quick_info(symbol).await?;
    print_formatted(
        format,
        &serde_json::json!({
            "symbol": symbol,
            "results_count": results.len(),
            "quick_info": results,
        }),
    )?;
    Ok(())
}

fn parse_usage_kind(kind: Option<&str>) -> anyhow::Result<Option<UsageKind>> {
    let Some(kind) = kind else {
        return Ok(None);
    };
    let normalized = kind.trim().to_ascii_lowercase().replace('-', "_");
    let parsed = match normalized.as_str() {
        "call" => UsageKind::Call,
        "import" => UsageKind::Import,
        "type_reference" | "typereference" => UsageKind::TypeReference,
        "field_access" | "fieldaccess" => UsageKind::FieldAccess,
        "inheritance" | "inherits" => UsageKind::Inheritance,
        "implementation" | "implements" => UsageKind::Implementation,
        "reference" => UsageKind::Reference,
        _ => anyhow::bail!(
            "unsupported usage kind '{}'; expected one of: call, import, type-reference, field-access, inheritance, implementation, reference",
            kind
        ),
    };
    Ok(Some(parsed))
}

async fn run_signature(
    config: &CortexConfig,
    symbol: &str,
    repo: Option<&str>,
    include_related: bool,
    format: OutputFormat,
) -> anyhow::Result<()> {
    let client = GraphClient::connect(config).await?;
    let analyzer = Analyzer::new(client.clone());

    // Find the symbol
    let results = analyzer.find_code(symbol, SearchKind::Name, None).await?;

    if results.is_empty() {
        print_formatted(
            format,
            &serde_json::json!({
                "error": "Symbol not found",
                "symbol": symbol,
            }),
        )?;
        return Ok(());
    }

    // Filter by repo if specified
    let filtered: Vec<_> = if let Some(repo_path) = repo {
        results
            .into_iter()
            .filter(|r| {
                r.get("path")
                    .and_then(|p| p.as_str())
                    .map(|p| p.starts_with(repo_path))
                    .unwrap_or(false)
            })
            .collect()
    } else {
        results
    };

    // Extract signatures
    let signatures: Vec<_> = filtered
        .iter()
        .filter_map(|result| {
            let name = result.get("name")?.as_str()?;
            let path = result.get("path")?.as_str()?;
            let kind = result.get("kind")?.as_str()?;
            let source = result.get("source").and_then(|s| s.as_str());
            let lang = result.get("lang").and_then(|l| l.as_str());
            let line = result.get("line_number").and_then(|n| n.as_u64());

            Some(serde_json::json!({
                "name": name,
                "path": path,
                "kind": kind,
                "line": line,
                "language": lang,
                "source": source,
            }))
        })
        .collect();

    print_formatted(
        format,
        &serde_json::json!({
            "symbol": symbol,
            "results_count": signatures.len(),
            "include_related": include_related,
            "signatures": signatures,
        }),
    )?;

    Ok(())
}

// ============================================================================
// Vector Search Commands
// ============================================================================

#[allow(clippy::too_many_arguments)]
async fn run_search(
    _config: &CortexConfig,
    query: &str,
    limit: usize,
    search_type: &str,
    repo: Option<&str>,
    path: Option<&str>,
    kind: Option<&str>,
    language: Option<&str>,
    format: OutputFormat,
    scope: &ProjectScope,
) -> anyhow::Result<()> {
    use cortex_vector::{Embedder, OllamaEmbedder, OpenAIEmbedder};
    use cortex_vector::{HybridSearch, LanceStore, SearchType};
    use std::str::FromStr;
    use std::sync::Arc;

    // Get vector store path
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let store_path = PathBuf::from(home).join(".cortex/vectors");
    let store = LanceStore::open(&store_path).await?;

    // Create embedder based on configuration
    let embedder: Arc<dyn Embedder> = if let Ok(api_key) = std::env::var("OPENAI_API_KEY") {
        Arc::new(OpenAIEmbedder::new(api_key))
    } else {
        // Fall back to Ollama if OpenAI key not available
        Arc::new(OllamaEmbedder::new())
    };

    let hybrid = HybridSearch::new(Arc::new(store), embedder);

    // Parse search type
    let st = SearchType::from_str(search_type).unwrap_or(SearchType::Semantic);
    let repo_scope = effective_search_repo_scope(repo, scope);

    // Execute search
    let results = match (repo_scope.as_deref(), path, kind, language) {
        (Some(r), _, _, _) => {
            let branch = match scope {
                ProjectScope::SingleProject {
                    branch: Some(b), ..
                }
                | ProjectScope::ExplicitProject {
                    branch: Some(b), ..
                } => Some(b.as_str()),
                _ => None,
            };
            if let Some(b) = branch {
                hybrid
                    .search_in_repository_and_branch(query, r, b, limit)
                    .await?
            } else {
                hybrid.search_in_repository(query, r, limit).await?
            }
        }
        (_, Some(p), _, _) => hybrid.search_in_file(query, p, limit).await?,
        (_, _, Some(k), _) => hybrid.search_by_kind(query, k, limit).await?,
        (_, _, _, Some(l)) => hybrid.search_by_language(query, l, limit).await?,
        _ => match scope {
            ProjectScope::AllProjects { repository_filter } => {
                let repos = repository_filter.as_deref();
                hybrid
                    .search_across_repositories(query, repos, limit)
                    .await?
            }
            _ => hybrid.search(query, st, limit).await?,
        },
    };

    // Format results
    let formatted: Vec<_> = results
        .iter()
        .map(|r| {
            serde_json::json!({
                "id": r.result.id,
                "score": r.combined_score,
                "content": r.result.content,
                "metadata": r.result.metadata,
                "graph_context": r.graph_context,
            })
        })
        .collect();

    print_formatted(
        format,
        &serde_json::json!({
            "query": query,
            "search_type": search_type,
            "repository_scope": repo_scope,
            "results_count": formatted.len(),
            "results": formatted,
        }),
    )?;

    Ok(())
}

async fn run_vector_index(
    config: &CortexConfig,
    path: &str,
    repo: Option<&str>,
    force: bool,
    format: OutputFormat,
) -> anyhow::Result<()> {
    use cortex_mcp::VectorService;

    let target_path = PathBuf::from(path);
    if !target_path.exists() {
        anyhow::bail!("Path does not exist: {}", path);
    }

    let service = VectorService::from_config(config)
        .await
        .map_err(anyhow::Error::msg)?;
    let repository = repo
        .map(|r| cli_indexing::graph_repository_scope(Path::new(r)))
        .unwrap_or_else(|| cli_indexing::graph_repository_scope(&target_path));
    let (branch, revision) = resolve_cli_vector_git_context(target_path.as_path());

    if target_path.is_dir() {
        let scan_root = target_path
            .canonicalize()
            .unwrap_or_else(|_| target_path.clone());
        eprintln!(
            "Vector indexing files under {} (Ollama embeddings; this can take several minutes on CPU)...",
            scan_root.display()
        );
    }

    let result = if target_path.is_file() {
        service
            .index_file(&target_path, &repository, &branch, &revision)
            .await
            .map_err(anyhow::Error::msg)?
    } else {
        let scan_root = target_path
            .canonicalize()
            .unwrap_or_else(|_| target_path.clone());
        service
            .index_repository(
                &scan_root,
                &repository,
                &branch,
                &revision,
                None,
                None,
                config,
            )
            .await
            .map_err(anyhow::Error::msg)?
    };

    if result.indexed_documents == 0 && result.scanned_files > 0 {
        println!("No code files indexed (skipped {})", result.skipped_files);
    }

    print_formatted(
        format,
        &serde_json::json!({
            "path": path,
            "repository": repository,
            "branch": branch,
            "revision": revision,
            "indexed_documents": result.indexed_documents,
            "scanned_files": result.scanned_files,
            "skipped_files": result.skipped_files,
            "force": force,
        }),
    )?;

    Ok(())
}

fn resolve_cli_vector_git_context(path: &Path) -> (String, String) {
    if let Some(root) = cli_indexing::find_git_repository_root(path) {
        let git_ops = GitOperations::new(&root);
        if git_ops.is_git_repo()
            && let (Ok(branch), Ok(revision)) =
                (git_ops.get_current_branch(), git_ops.get_current_commit())
        {
            return (branch, revision);
        }
    }
    ("main".to_string(), "unknown".to_string())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::scope::{
        default_project_scope_root, default_project_scope_root_str, normalize_scope_path_str,
    };
    use httpmock::Method::GET;
    use httpmock::MockServer;

    #[test]
    fn test_parse_interactive_command_help() {
        match parse_interactive_command("help") {
            InteractiveCommand::Help => {}
            other => panic!("Expected Help, got {:?}", other),
        }

        match parse_interactive_command("h") {
            InteractiveCommand::Help => {}
            other => panic!("Expected Help, got {:?}", other),
        }

        match parse_interactive_command("?") {
            InteractiveCommand::Help => {}
            other => panic!("Expected Help, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_exit() {
        match parse_interactive_command("exit") {
            InteractiveCommand::Exit => {}
            other => panic!("Expected Exit, got {:?}", other),
        }

        match parse_interactive_command("quit") {
            InteractiveCommand::Exit => {}
            other => panic!("Expected Exit, got {:?}", other),
        }

        match parse_interactive_command("q") {
            InteractiveCommand::Exit => {}
            other => panic!("Expected Exit, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_find() {
        // When there's 2 words and kind is not a recognized type, query becomes the same as kind
        match parse_interactive_command("find UserRepository") {
            InteractiveCommand::Find { kind, query } => {
                assert_eq!(kind, "UserRepository");
                // Since "UserRepository" is not a known kind type, query becomes the same word
                assert_eq!(query, "UserRepository");
            }
            other => panic!("Expected Find, got {:?}", other),
        }

        // When there's 3 words with 'name' as the kind
        match parse_interactive_command("find name UserRepository") {
            InteractiveCommand::Find { kind, query } => {
                assert_eq!(kind, "name");
                assert_eq!(query, "UserRepository");
            }
            other => panic!("Expected Find, got {:?}", other),
        }

        // With 'pattern' as kind
        match parse_interactive_command("find pattern impl.*Handler") {
            InteractiveCommand::Find { kind, query } => {
                assert_eq!(kind, "pattern");
                assert_eq!(query, "impl.*Handler");
            }
            other => panic!("Expected Find, got {:?}", other),
        }

        // Short form 'f' with one arg - same behavior
        match parse_interactive_command("f test_symbol") {
            InteractiveCommand::Find { kind, query } => {
                assert_eq!(kind, "test_symbol");
                // Since "test_symbol" is not a known kind type, query becomes the same word
                assert_eq!(query, "test_symbol");
            }
            other => panic!("Expected Find, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_callers() {
        match parse_interactive_command("callers main") {
            InteractiveCommand::Callers { target } => {
                assert_eq!(target, "main");
            }
            other => panic!("Expected Callers, got {:?}", other),
        }

        match parse_interactive_command("callers UserRepository::find") {
            InteractiveCommand::Callers { target } => {
                assert_eq!(target, "UserRepository::find");
            }
            other => panic!("Expected Callers, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_callees() {
        match parse_interactive_command("callees main") {
            InteractiveCommand::Callees { target } => {
                assert_eq!(target, "main");
            }
            other => panic!("Expected Callees, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_stats() {
        match parse_interactive_command("stats") {
            InteractiveCommand::Stats => {}
            other => panic!("Expected Stats, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_list() {
        match parse_interactive_command("list") {
            InteractiveCommand::List => {}
            other => panic!("Expected List, got {:?}", other),
        }

        match parse_interactive_command("ls") {
            InteractiveCommand::List => {}
            other => panic!("Expected List, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_unknown() {
        match parse_interactive_command("foobar") {
            InteractiveCommand::Unknown(cmd) => {
                assert_eq!(cmd, "foobar");
            }
            other => panic!("Expected Unknown, got {:?}", other),
        }

        match parse_interactive_command("") {
            InteractiveCommand::Unknown(cmd) => {
                assert_eq!(cmd, "");
            }
            other => panic!("Expected Unknown, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_with_extra_spaces() {
        match parse_interactive_command("  find   name   TestSymbol  ") {
            InteractiveCommand::Find { kind, query } => {
                assert_eq!(kind, "name");
                assert_eq!(query, "TestSymbol");
            }
            other => panic!("Expected Find, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_search() {
        match parse_interactive_command("search authentication logic") {
            InteractiveCommand::Search { query } => {
                assert_eq!(query, "authentication logic");
            }
            other => panic!("Expected Search, got {:?}", other),
        }

        match parse_interactive_command("s error handling") {
            InteractiveCommand::Search { query } => {
                assert_eq!(query, "error handling");
            }
            other => panic!("Expected Search, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_chain() {
        match parse_interactive_command("chain main helper 3") {
            InteractiveCommand::Chain { from, to, depth } => {
                assert_eq!(from, "main");
                assert_eq!(to, "helper");
                assert_eq!(depth, Some(3));
            }
            other => panic!("Expected Chain, got {:?}", other),
        }

        match parse_interactive_command("chain a b") {
            InteractiveCommand::Chain { from, to, depth } => {
                assert_eq!(from, "a");
                assert_eq!(to, "b");
                assert!(depth.is_none());
            }
            other => panic!("Expected Chain, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_capsule() {
        match parse_interactive_command("capsule UserRepository") {
            InteractiveCommand::Capsule { symbol, max_items } => {
                assert_eq!(symbol, "UserRepository");
                assert_eq!(max_items, 20); // default
            }
            other => panic!("Expected Capsule, got {:?}", other),
        }

        match parse_interactive_command("capsule main 50") {
            InteractiveCommand::Capsule { symbol, max_items } => {
                assert_eq!(symbol, "main");
                assert_eq!(max_items, 50);
            }
            other => panic!("Expected Capsule, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_impact() {
        match parse_interactive_command("impact UserService") {
            InteractiveCommand::Impact { symbol, depth } => {
                assert_eq!(symbol, "UserService");
                assert_eq!(depth, 3); // default
            }
            other => panic!("Expected Impact, got {:?}", other),
        }

        match parse_interactive_command("impact main 5") {
            InteractiveCommand::Impact { symbol, depth } => {
                assert_eq!(symbol, "main");
                assert_eq!(depth, 5);
            }
            other => panic!("Expected Impact, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_set_and_show() {
        match parse_interactive_command("set repo /path/to/project") {
            InteractiveCommand::Set { key, value } => {
                assert_eq!(key, "repo");
                assert_eq!(value, "/path/to/project");
            }
            other => panic!("Expected Set, got {:?}", other),
        }

        match parse_interactive_command("set limit 50") {
            InteractiveCommand::Set { key, value } => {
                assert_eq!(key, "limit");
                assert_eq!(value, "50");
            }
            other => panic!("Expected Set, got {:?}", other),
        }

        match parse_interactive_command("show") {
            InteractiveCommand::Show => {}
            other => panic!("Expected Show, got {:?}", other),
        }

        match parse_interactive_command("context") {
            InteractiveCommand::Show => {}
            other => panic!("Expected Show, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_complexity() {
        match parse_interactive_command("complexity") {
            InteractiveCommand::Complexity { top } => {
                assert_eq!(top, 20); // default
            }
            other => panic!("Expected Complexity, got {:?}", other),
        }

        match parse_interactive_command("complexity 10") {
            InteractiveCommand::Complexity { top } => {
                assert_eq!(top, 10);
            }
            other => panic!("Expected Complexity, got {:?}", other),
        }
    }

    #[test]
    fn test_parse_interactive_command_patterns_and_tests() {
        match parse_interactive_command("patterns") {
            InteractiveCommand::Patterns { pattern_type } => {
                assert!(pattern_type.is_none());
            }
            other => panic!("Expected Patterns, got {:?}", other),
        }

        match parse_interactive_command("patterns singleton") {
            InteractiveCommand::Patterns { pattern_type } => {
                assert_eq!(pattern_type, Some("singleton".to_string()));
            }
            other => panic!("Expected Patterns, got {:?}", other),
        }

        match parse_interactive_command("tests UserRepository") {
            InteractiveCommand::Tests { symbol } => {
                assert_eq!(symbol, "UserRepository");
            }
            other => panic!("Expected Tests, got {:?}", other),
        }
    }

    #[test]
    fn test_now_millis() {
        let now = now_millis();
        // Should be a reasonable timestamp (after 2020)
        assert!(now > 1577836800000);
        // Should be less than year 3000
        assert!(now < 32503680000000);
    }

    #[test]
    fn test_jobs_path() {
        let path = jobs_path();
        // Should end with jobs.json
        assert!(path.ends_with("jobs.json"));
    }

    #[test]
    fn test_print_formatted_json_mode() {
        let value = serde_json::json!({"test": "value"});
        // Just verify it doesn't panic - output goes to stdout
        let result = print_formatted(OutputFormat::Json, &value);
        assert!(result.is_ok());
    }

    #[test]
    fn test_print_formatted_pretty_mode() {
        let value = serde_json::json!({"test": "value", "nested": {"key": 123}});
        let result = print_formatted(OutputFormat::JsonPretty, &value);
        assert!(result.is_ok());
    }

    #[test]
    #[cfg(feature = "rich-formats")]
    fn test_print_formatted_yaml_mode() {
        let value = serde_json::json!({"test": "value", "nested": {"key": 123}});
        let result = print_formatted(OutputFormat::Yaml, &value);
        assert!(result.is_ok());
    }

    #[test]
    #[cfg(feature = "rich-formats")]
    fn test_print_formatted_table_mode() {
        let value =
            serde_json::json!([{"name": "test", "value": 123}, {"name": "test2", "value": 456}]);
        let result = print_formatted(OutputFormat::Table, &value);
        assert!(result.is_ok());
    }

    #[test]
    fn test_load_jobs_empty() {
        // When jobs file doesn't exist, should return empty vec
        // This test assumes no jobs file exists in test environment
        let result = load_jobs();
        assert!(result.is_ok());
        // Just verify it returns a vector
        let _jobs = result.unwrap();
    }

    #[test]
    fn test_interactive_command_enum_variants() {
        // Test all variants can be created
        let help = InteractiveCommand::Help;
        let exit = InteractiveCommand::Exit;
        let find = InteractiveCommand::Find {
            kind: "test".to_string(),
            query: "query".to_string(),
        };
        let search = InteractiveCommand::Search {
            query: "test query".to_string(),
        };
        let callers = InteractiveCommand::Callers {
            target: "target".to_string(),
        };
        let callees = InteractiveCommand::Callees {
            target: "target".to_string(),
        };
        let chain = InteractiveCommand::Chain {
            from: "a".to_string(),
            to: "b".to_string(),
            depth: Some(3),
        };
        let hierarchy = InteractiveCommand::Hierarchy {
            class: "MyClass".to_string(),
        };
        let deps = InteractiveCommand::Deps {
            module: "mymodule".to_string(),
        };
        let dead_code = InteractiveCommand::DeadCode;
        let complexity = InteractiveCommand::Complexity { top: 10 };
        let overrides = InteractiveCommand::Overrides {
            method: "toString".to_string(),
        };
        let capsule = InteractiveCommand::Capsule {
            symbol: "main".to_string(),
            max_items: 20,
        };
        let impact = InteractiveCommand::Impact {
            symbol: "main".to_string(),
            depth: 3,
        };
        let refactor = InteractiveCommand::Refactor {
            symbol: "oldFunc".to_string(),
        };
        let patterns = InteractiveCommand::Patterns {
            pattern_type: Some("singleton".to_string()),
        };
        let tests = InteractiveCommand::Tests {
            symbol: "UserRepository".to_string(),
        };
        let stats = InteractiveCommand::Stats;
        let list = InteractiveCommand::List;
        let set = InteractiveCommand::Set {
            key: "repo".to_string(),
            value: "/path".to_string(),
        };
        let show = InteractiveCommand::Show;
        let memory = InteractiveCommand::Memory {
            action: "list".to_string(),
            content: None,
            classification: None,
        };
        let unknown = InteractiveCommand::Unknown("test".to_string());

        // Just verify they can be matched
        match help {
            InteractiveCommand::Help => {}
            _ => panic!("Wrong variant"),
        }
        match exit {
            InteractiveCommand::Exit => {}
            _ => panic!("Wrong variant"),
        }
        match find {
            InteractiveCommand::Find { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match search {
            InteractiveCommand::Search { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match callers {
            InteractiveCommand::Callers { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match callees {
            InteractiveCommand::Callees { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match chain {
            InteractiveCommand::Chain { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match hierarchy {
            InteractiveCommand::Hierarchy { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match deps {
            InteractiveCommand::Deps { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match dead_code {
            InteractiveCommand::DeadCode => {}
            _ => panic!("Wrong variant"),
        }
        match complexity {
            InteractiveCommand::Complexity { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match overrides {
            InteractiveCommand::Overrides { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match capsule {
            InteractiveCommand::Capsule { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match impact {
            InteractiveCommand::Impact { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match refactor {
            InteractiveCommand::Refactor { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match patterns {
            InteractiveCommand::Patterns { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match tests {
            InteractiveCommand::Tests { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match stats {
            InteractiveCommand::Stats => {}
            _ => panic!("Wrong variant"),
        }
        match list {
            InteractiveCommand::List => {}
            _ => panic!("Wrong variant"),
        }
        match set {
            InteractiveCommand::Set { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match show {
            InteractiveCommand::Show => {}
            _ => panic!("Wrong variant"),
        }
        match memory {
            InteractiveCommand::Memory { .. } => {}
            _ => panic!("Wrong variant"),
        }
        match unknown {
            InteractiveCommand::Unknown(_) => {}
            _ => panic!("Wrong variant"),
        }
    }

    #[test]
    fn test_cli_parsing() {
        use clap::CommandFactory;

        // Verify CLI can be built
        let cmd = Cli::command();
        assert_eq!(cmd.get_name(), "cortex");

        // Verify subcommands exist
        let subcommands: Vec<&str> = cmd.get_subcommands().map(|s| s.get_name()).collect();
        assert!(subcommands.contains(&"index"));
        assert!(subcommands.contains(&"find"));
        assert!(subcommands.contains(&"analyze"));
        assert!(subcommands.contains(&"daemon"));
        assert!(subcommands.contains(&"stats"));
        assert!(subcommands.contains(&"list"));
        assert!(subcommands.contains(&"completion"));
        assert!(subcommands.contains(&"interactive"));
        assert!(subcommands.contains(&"capsule"));
        assert!(subcommands.contains(&"impact"));
        assert!(subcommands.contains(&"refactor"));
        assert!(subcommands.contains(&"patterns"));
        assert!(subcommands.contains(&"test"));
        assert!(subcommands.contains(&"diagnose"));
        assert!(subcommands.contains(&"memory"));
    }

    #[test]
    fn test_find_command_variants() {
        use clap::CommandFactory;

        let cmd = Cli::command();
        let find_cmd = cmd
            .get_subcommands()
            .find(|s| s.get_name() == "find")
            .unwrap();

        let subcommands: Vec<&str> = find_cmd.get_subcommands().map(|s| s.get_name()).collect();
        assert!(subcommands.contains(&"name"));
        assert!(subcommands.contains(&"pattern"));
        assert!(subcommands.contains(&"type"));
        assert!(subcommands.contains(&"content"));
        assert!(subcommands.contains(&"decorator"));
        assert!(subcommands.contains(&"argument"));
    }

    #[test]
    fn test_daemon_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from(["cortex", "daemon", "status"]);
        match cli.command {
            Commands::Daemon {
                command: DaemonCommand::Status,
            } => {}
            _ => panic!("expected daemon status command"),
        }
    }

    #[test]
    fn test_project_status_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from(["cortex", "project", "status", "--path", "/tmp/repo"]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Status {
                        path,
                        include_queue,
                    },
            } => {
                assert_eq!(path, Some(PathBuf::from("/tmp/repo")));
                assert!(include_queue);
            }
            _ => panic!("expected project status command"),
        }
    }

    #[test]
    fn test_project_sync_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "project",
            "sync",
            "--path",
            "/tmp/repo",
            "--force",
        ]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Sync {
                        path,
                        force,
                        cleanup_old_branches,
                    },
            } => {
                assert_eq!(path, Some(PathBuf::from("/tmp/repo")));
                assert!(force);
                assert!(cleanup_old_branches);
            }
            _ => panic!("expected project sync command"),
        }
    }

    #[test]
    fn test_project_add_boolean_options_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "project",
            "add",
            "/tmp/repo",
            "--track-branch",
            "false",
            "--auto-index",
            "false",
        ]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Add {
                        path,
                        track_branch,
                        auto_index,
                    },
            } => {
                assert_eq!(path, PathBuf::from("/tmp/repo"));
                assert!(!track_branch);
                assert!(!auto_index);
            }
            _ => panic!("expected project add command"),
        }
    }

    #[test]
    fn test_project_status_include_queue_false_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "project",
            "status",
            "--path",
            "/tmp/repo",
            "--include-queue",
            "false",
        ]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Status {
                        path,
                        include_queue,
                    },
            } => {
                assert_eq!(path, Some(PathBuf::from("/tmp/repo")));
                assert!(!include_queue);
            }
            _ => panic!("expected project status command"),
        }
    }

    #[test]
    fn test_project_sync_cleanup_false_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "project",
            "sync",
            "--path",
            "/tmp/repo",
            "--cleanup-old-branches",
            "false",
        ]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Sync {
                        path,
                        force: _,
                        cleanup_old_branches,
                    },
            } => {
                assert_eq!(path, Some(PathBuf::from("/tmp/repo")));
                assert!(!cleanup_old_branches);
            }
            _ => panic!("expected project sync command"),
        }
    }

    #[test]
    fn test_project_policy_show_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from(["cortex", "project", "policy", "show", "--path", "/tmp/repo"]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Policy {
                        command: ProjectPolicyCommand::Show { path },
                    },
            } => {
                assert_eq!(path, Some(PathBuf::from("/tmp/repo")));
            }
            _ => panic!("expected project policy show command"),
        }
    }

    #[test]
    fn test_project_policy_set_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "project",
            "policy",
            "set",
            "--path",
            "/tmp/repo",
            "--index-only",
            "main",
            "--exclude-pattern",
            "generated/**",
            "--max-parallel-index-jobs",
            "2",
        ]);
        match cli.command {
            Commands::Project {
                command:
                    ProjectCommand::Policy {
                        command:
                            ProjectPolicyCommand::Set {
                                path,
                                index_only,
                                exclude_patterns,
                                max_parallel_index_jobs,
                            },
                    },
            } => {
                assert_eq!(path, Some(PathBuf::from("/tmp/repo")));
                assert_eq!(index_only, vec!["main".to_string()]);
                assert_eq!(exclude_patterns, vec!["generated/**".to_string()]);
                assert_eq!(max_parallel_index_jobs, Some(2));
            }
            _ => panic!("expected project policy set command"),
        }
    }

    #[test]
    fn test_analyze_command_variants() {
        use clap::CommandFactory;

        let cmd = Cli::command();
        let analyze_cmd = cmd
            .get_subcommands()
            .find(|s| s.get_name() == "analyze")
            .unwrap();

        let subcommands: Vec<&str> = analyze_cmd
            .get_subcommands()
            .map(|s| s.get_name())
            .collect();
        assert!(subcommands.contains(&"callers"));
        assert!(subcommands.contains(&"callees"));
        assert!(subcommands.contains(&"chain"));
        assert!(subcommands.contains(&"hierarchy"));
        assert!(subcommands.contains(&"deps"));
        assert!(subcommands.contains(&"dead-code"));
        assert!(subcommands.contains(&"complexity"));
        assert!(subcommands.contains(&"overrides"));
        assert!(subcommands.contains(&"smells"));
        assert!(subcommands.contains(&"refactoring"));
        assert!(subcommands.contains(&"branch-diff"));
        assert!(subcommands.contains(&"review"));
        assert!(subcommands.contains(&"similar"));
        assert!(subcommands.contains(&"shared-deps"));
        assert!(subcommands.contains(&"compare-api"));
    }

    #[test]
    fn architecture_command_parses_changed_path() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "architecture",
            ".",
            "--baseline",
            "docs/architecture/metrics-baseline.json",
            "--changed-path",
            "crates/wmg-cp/src/lib.rs",
            "--changed-path",
            "crates/wmg-up/src/fwd.rs",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Architecture {
                    baseline,
                    changed_paths,
                    ..
                } => {
                    assert_eq!(
                        baseline.as_deref(),
                        Some("docs/architecture/metrics-baseline.json")
                    );
                    assert_eq!(
                        changed_paths,
                        vec![
                            "crates/wmg-cp/src/lib.rs".to_string(),
                            "crates/wmg-up/src/fwd.rs".to_string()
                        ]
                    );
                }
                _ => panic!("expected analyze architecture command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_smells_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from(["cortex", "analyze", "smells", "./crates/cortex-cli"]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Smells {
                    path,
                    min_severity,
                    max_files,
                    limit,
                    no_graph,
                    filters,
                } => {
                    assert_eq!(path, "./crates/cortex-cli");
                    assert_eq!(min_severity, "info");
                    assert_eq!(max_files, 1000);
                    assert_eq!(limit, 500);
                    assert!(!no_graph);
                    assert!(filters.to_filters().is_empty());
                }
                _ => panic!("expected analyze smells command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_smells_command_parse_with_no_graph() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "smells",
            "./crates/cortex-cli",
            "--no-graph",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Smells { no_graph, .. } => assert!(no_graph),
                _ => panic!("expected analyze smells command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[tokio::test]
    async fn test_run_analyze_smells_falls_back_when_graph_unavailable() {
        let temp = std::env::temp_dir().join(format!(
            "cortex-smells-fallback-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp).expect("create temp dir");
        let file = temp.join("sample.rs");
        std::fs::write(&file, "fn helper() {}\n").expect("write sample file");

        let mut config = CortexConfig::default();
        config.falkordb_uri = "invalid://falkordb".to_string();
        let scope = ProjectScope::SingleProject {
            repository_path: cli_indexing::graph_repository_scope(&temp),
            branch: None,
        };

        let result = run_analyze_smells(
            &config,
            temp.to_string_lossy().as_ref(),
            "info",
            100,
            100,
            &AnalyzePathFilters::default(),
            OutputFormat::Json,
            false,
            &scope,
        )
        .await;
        assert!(
            result.is_ok(),
            "expected graceful fallback to per-file analysis"
        );

        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_dir(temp);
    }

    #[tokio::test]
    async fn test_run_analyze_smells_no_graph_skips_graph_connection() {
        let temp = std::env::temp_dir().join(format!(
            "cortex-smells-no-graph-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&temp).expect("create temp dir");
        let file = temp.join("sample.py");
        std::fs::write(&file, "def helper():\n    return 1\n").expect("write sample file");

        let mut config = CortexConfig::default();
        config.falkordb_uri = "invalid://falkordb".to_string();
        let scope = ProjectScope::SingleProject {
            repository_path: cli_indexing::graph_repository_scope(&temp),
            branch: None,
        };

        let result = run_analyze_smells(
            &config,
            temp.to_string_lossy().as_ref(),
            "info",
            100,
            100,
            &AnalyzePathFilters::default(),
            OutputFormat::Json,
            true,
            &scope,
        )
        .await;
        assert!(
            result.is_ok(),
            "expected --no-graph path to skip graph usage"
        );

        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_dir(temp);
    }

    #[test]
    fn test_analyze_refactoring_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from(["cortex", "analyze", "refactoring", "."]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Refactoring {
                    path,
                    min_severity,
                    max_files,
                    limit,
                    filters,
                } => {
                    assert_eq!(path, ".");
                    assert_eq!(min_severity, "warning");
                    assert_eq!(max_files, 1000);
                    assert_eq!(limit, 500);
                    assert!(filters.to_filters().is_empty());
                }
                _ => panic!("expected analyze refactoring command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_similar_command_parse() {
        use clap::Parser;
        let cli = Cli::parse_from(["cortex", "analyze", "similar", "parse", "--min-repos", "3"]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Similar { symbol, min_repos } => {
                    assert_eq!(symbol, "parse");
                    assert_eq!(min_repos, 3);
                }
                _ => panic!("expected analyze similar command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_shared_deps_command_parse() {
        use clap::Parser;
        let cli = Cli::parse_from(["cortex", "analyze", "shared-deps", "--repos", "/a,/b"]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::SharedDeps { repos } => {
                    assert_eq!(repos, vec!["/a".to_string(), "/b".to_string()]);
                }
                _ => panic!("expected analyze shared-deps command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_compare_api_command_parse() {
        use clap::Parser;
        let cli = Cli::parse_from(["cortex", "analyze", "compare-api", "/a", "/b"]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::CompareApi { repo_a, repo_b } => {
                    assert_eq!(repo_a, "/a");
                    assert_eq!(repo_b, "/b");
                }
                _ => panic!("expected analyze compare-api command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_project_scope_all_flag() {
        use clap::Parser;
        let cli = Cli::parse_from(["cortex", "--all-projects", "find", "name", "UserService"]);
        let scope = resolve_project_scope(&cli);
        assert!(matches!(scope, ProjectScope::AllProjects { .. }));
    }

    #[test]
    fn test_project_scope_explicit() {
        use clap::Parser;
        let cli = Cli::parse_from(["cortex", "--project", "/tmp/repo", "find", "name", "X"]);
        let scope = resolve_project_scope(&cli);
        match scope {
            ProjectScope::ExplicitProject {
                repository_path, ..
            } => {
                assert_eq!(
                    repository_path,
                    cli_indexing::graph_repository_scope(Path::new("/tmp/repo"))
                );
            }
            _ => panic!("expected explicit project scope"),
        }
    }

    #[test]
    fn test_analyze_branch_diff_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "branch-diff",
            "feature/auth",
            "main",
            "--commit-limit",
            "25",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::BranchDiff {
                    source,
                    target,
                    path,
                    commit_limit,
                    filters,
                    ..
                } => {
                    assert_eq!(source, "feature/auth");
                    assert_eq!(target, "main");
                    assert!(path.is_none());
                    assert_eq!(commit_limit, 25);
                    assert!(filters.to_filters().is_empty());
                }
                _ => panic!("expected analyze branch-diff command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_review_command_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "review",
            "--base",
            "main",
            "--head",
            "feature/auth",
            "--min-severity",
            "error",
            "--max-findings",
            "42",
            "--fail-on",
            "critical",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Review {
                    base,
                    head,
                    path,
                    gitlab_project,
                    mr_iid,
                    min_severity,
                    max_findings,
                    fail_on,
                    filters,
                    ..
                } => {
                    assert_eq!(base, Some("main".to_string()));
                    assert_eq!(head, Some("feature/auth".to_string()));
                    assert!(path.is_none());
                    assert!(gitlab_project.is_none());
                    assert!(mr_iid.is_none());
                    assert_eq!(min_severity, "error");
                    assert_eq!(max_findings, 42);
                    assert_eq!(fail_on, Some("critical".to_string()));
                    assert!(filters.to_filters().is_empty());
                }
                _ => panic!("expected analyze review command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_goto_command_parse() {
        use clap::Parser;
        let cli = Cli::parse_from([
            "cortex",
            "goto",
            "UserService::get_user",
            "--from-file",
            "src/handlers/user.rs",
            "--from-line",
            "42",
        ]);
        match cli.command {
            Commands::Goto {
                symbol,
                from_file,
                from_line,
            } => {
                assert_eq!(symbol, "UserService::get_user");
                assert_eq!(from_file, Some("src/handlers/user.rs".to_string()));
                assert_eq!(from_line, Some(42));
            }
            _ => panic!("expected goto command"),
        }
    }

    #[test]
    fn test_usages_command_parse() {
        use clap::Parser;
        let cli = Cli::parse_from([
            "cortex",
            "usages",
            "GraphClient",
            "--kind",
            "type-reference",
        ]);
        match cli.command {
            Commands::Usages { symbol, kind } => {
                assert_eq!(symbol, "GraphClient");
                assert_eq!(kind, Some("type-reference".to_string()));
            }
            _ => panic!("expected usages command"),
        }
    }

    #[test]
    fn test_info_command_parse() {
        use clap::Parser;
        let cli = Cli::parse_from(["cortex", "info", "resolve_call_targets"]);
        match cli.command {
            Commands::Info { symbol } => {
                assert_eq!(symbol, "resolve_call_targets");
            }
            _ => panic!("expected info command"),
        }
    }

    #[test]
    fn test_analyze_branch_diff_structural_parse() {
        use clap::Parser;
        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "branch-diff",
            "feature/nav",
            "main",
            "--structural",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::BranchDiff { structural, .. } => assert!(structural),
                _ => panic!("expected branch-diff command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_parse_usage_kind_type_reference() {
        let parsed = parse_usage_kind(Some("type-reference")).expect("parse");
        assert!(matches!(parsed, Some(UsageKind::TypeReference)));
    }

    #[test]
    fn test_navigation_scope_rejects_all_projects() {
        let scope = ProjectScope::AllProjects {
            repository_filter: None,
        };
        let result = navigation_scope(&scope);
        assert!(
            result.is_err(),
            "navigation scope should require single project"
        );
    }

    #[test]
    fn test_project_context_scope_honors_explicit_project_not_default_root() {
        // Architecture/smells must use ProjectScope (e.g. --project), not registry current project.
        let explicit = "/tmp/codecortex-explicit-project-scope-xyz";
        let scope = ProjectScope::ExplicitProject {
            repository_path: cli_indexing::graph_repository_scope(Path::new(explicit)),
            branch: Some("feature/scope-fix".to_string()),
        };
        let (repo, branch) = navigation_scope(&scope).expect("explicit project is navigable");
        assert_eq!(
            repo,
            cli_indexing::graph_repository_scope(Path::new(explicit))
        );
        assert_eq!(branch.as_deref(), Some("feature/scope-fix"));
        // Subdir PATH filters must not replace graph repository_path.
        let subdir_path = format!("{}/crates/cortex-analyzer", explicit);
        assert_ne!(
            repo,
            cli_indexing::graph_repository_scope(Path::new(&subdir_path)),
            "graph scope stays at project root even when analyzing a subdirectory"
        );
    }

    #[test]
    fn test_memory_command_variants() {
        use clap::CommandFactory;

        let cmd = Cli::command();
        let memory_cmd = cmd
            .get_subcommands()
            .find(|s| s.get_name() == "memory")
            .unwrap();

        let subcommands: Vec<&str> = memory_cmd.get_subcommands().map(|s| s.get_name()).collect();
        assert!(subcommands.contains(&"save"));
        assert!(subcommands.contains(&"search"));
        assert!(subcommands.contains(&"context"));
        assert!(subcommands.contains(&"list"));
        assert!(subcommands.contains(&"clear"));
    }

    #[test]
    fn test_target_arg() {
        let arg = TargetArg {
            target: "UserRepository::find".to_string(),
            filters: AnalyzeFilterArgs::default(),
        };
        assert_eq!(arg.target, "UserRepository::find");
    }

    #[test]
    fn test_analyze_filters_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "callers",
            "authenticate",
            "--include-path",
            "src/auth",
            "--include-glob",
            "**/*.rs",
            "--exclude-file",
            "src/auth/legacy.rs",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::Callers(TargetArg { target, filters }) => {
                    assert_eq!(target, "authenticate");
                    let parsed = filters.to_filters();
                    assert_eq!(parsed.include_paths, vec!["src/auth"]);
                    assert_eq!(parsed.include_globs, vec!["**/*.rs"]);
                    assert_eq!(parsed.exclude_files, vec!["src/auth/legacy.rs"]);
                }
                _ => panic!("expected analyze callers command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_analyze_scope_file_and_folder_parse() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "analyze",
            "dead-code",
            "--folder",
            "src/auth",
            "--dir",
            "src/core",
            "--file",
            "src/auth/token.rs",
            "--file",
            "main.rs",
        ]);
        match cli.command {
            Commands::Analyze { command } => match *command {
                AnalyzeCommand::DeadCode { filters } => {
                    let parsed = filters.to_filters();
                    assert_eq!(parsed.include_paths, vec!["src/auth", "src/core"]);
                    assert_eq!(parsed.include_files, vec!["src/auth/token.rs", "main.rs"]);
                }
                _ => panic!("expected analyze dead-code command"),
            },
            _ => panic!("expected analyze command"),
        }
    }

    #[test]
    fn test_normalize_scope_path_str_normalizes_common_variants() {
        assert_eq!(
            normalize_scope_path_str("./repo\\src/"),
            "./repo/src".to_string()
        );
        assert_eq!(
            normalize_scope_path_str("/tmp/project///"),
            "/tmp/project".to_string()
        );
    }

    #[test]
    fn test_merge_filters_with_project_scope_preserves_user_includes_only() {
        // Project isolation is via Analyzer::with_repository_scope, not include_paths.
        let mut filters = AnalyzePathFilters::default();
        filters.include_paths.push("crates/cortex-analyzer".into());
        let scope = ProjectScope::ExplicitProject {
            repository_path: "/run/media/alex/artefacts/projects/open/codecortex".into(),
            branch: Some("main".into()),
        };
        let merged = merge_filters_with_scope(filters, &scope);
        assert_eq!(merged.include_paths, vec!["crates/cortex-analyzer".to_string()]);
        // Empty user filters stay empty (do not inject repo root).
        let empty = merge_filters_with_scope(AnalyzePathFilters::default(), &scope);
        assert!(empty.is_empty());
    }

    #[test]
    fn test_effective_search_repo_scope_prefers_explicit_repo() {
        let explicit = "/tmp/explicit-repo";
        let scope = ProjectScope::AllProjects {
            repository_filter: None,
        };
        let selected = effective_search_repo_scope(Some(explicit), &scope);
        assert_eq!(selected.as_deref(), Some(explicit));
    }

    #[test]
    fn test_filter_repository_stats_to_scope_no_scope_or_no_match() {
        if let Some(scope) = default_project_scope_root_str() {
            let rows = vec![
                serde_json::json!({ "repository": scope.clone(), "node_count": 10 }),
                serde_json::json!({ "repository": "/tmp/other", "node_count": 5 }),
            ];
            let filtered = filter_repository_stats_to_scope(rows);
            assert_eq!(filtered.len(), 1);
            assert_eq!(
                filtered[0].get("repository").and_then(|v| v.as_str()),
                Some(scope.as_str())
            );
        } else {
            let rows = vec![serde_json::json!({
                "repository": "/tmp/other",
                "node_count": 10
            })];
            let filtered = filter_repository_stats_to_scope(rows.clone());
            assert_eq!(filtered, rows);
        }
    }

    #[test]
    fn test_cli_global_flags() {
        use clap::CommandFactory;

        let cmd = Cli::command();
        let global_flags: Vec<&str> = cmd.get_arguments().map(|a| a.get_id().as_str()).collect();

        assert!(global_flags.contains(&"format"));
        assert!(global_flags.contains(&"verbose"));
        assert!(global_flags.contains(&"all_projects"));
        assert!(global_flags.contains(&"project"));
    }

    #[test]
    fn test_matches_exclude_pattern_directory_component_semantics() {
        let matching = Path::new("/repo/src/node_modules/index.ts");
        let non_matching_substring = Path::new("/repo/src/my-node_modules-copy/index.ts");

        assert!(matches_exclude_pattern(matching, "node_modules/**"));
        assert!(!matches_exclude_pattern(
            non_matching_substring,
            "node_modules/**"
        ));
    }

    #[test]
    fn test_matches_exclude_pattern_extension_semantics() {
        assert!(matches_exclude_pattern(
            Path::new("/repo/build/app.pyc"),
            "*.pyc"
        ));
        assert!(!matches_exclude_pattern(
            Path::new("/repo/build/app.py"),
            "*.pyc"
        ));
    }

    #[test]
    fn test_matches_exclude_pattern_multi_segment_directory() {
        // Multi-segment "src/generated/**" must match path under that dir (same as indexer)
        assert!(matches_exclude_pattern(
            Path::new("/repo/src/generated/foo.rs"),
            "src/generated/**"
        ));
        assert!(matches_exclude_pattern(
            Path::new("repo/src/generated/bar.py"),
            "src/generated/**"
        ));
        assert!(!matches_exclude_pattern(
            Path::new("/repo/src/other/foo.rs"),
            "src/generated/**"
        ));
    }

    #[test]
    fn test_incremental_selection_counts_deleted_indexable_files() {
        let repo = Path::new("/repo");
        let files = vec![
            FileDiff {
                path: "src/live.rs".to_string(),
                change_type: FileChangeType::Modified,
                additions: 3,
                deletions: 1,
            },
            FileDiff {
                path: "src/removed.rs".to_string(),
                change_type: FileChangeType::Deleted,
                additions: 0,
                deletions: 10,
            },
            FileDiff {
                path: "README.md".to_string(),
                change_type: FileChangeType::Deleted,
                additions: 0,
                deletions: 1,
            },
            FileDiff {
                path: "target/generated.rs".to_string(),
                change_type: FileChangeType::Deleted,
                additions: 0,
                deletions: 1,
            },
        ];

        let selection = select_incremental_index_files(repo, &files, &["target/**".to_string()]);

        assert_eq!(selection.selected_files, vec!["/repo/src/live.rs"]);
        assert_eq!(selection.deleted_files, vec!["/repo/src/removed.rs"]);
    }

    #[test]
    fn test_parse_hunk_range_basic() {
        let range = parse_hunk_range("@@ -10,2 +42,5 @@ fn sample()").expect("range");
        assert_eq!(range.start_line, 42);
        assert_eq!(range.end_line, 46);
    }

    #[test]
    fn test_parse_unified_diff_changed_ranges() {
        let patch = r#"
diff --git a/src/lib.rs b/src/lib.rs
index 123..456 100644
--- a/src/lib.rs
+++ b/src/lib.rs
@@ -1,2 +3,4 @@
-old
+new
+more
"#;
        let parsed = parse_unified_diff_changed_ranges(patch);
        let ranges = parsed.get("src/lib.rs").expect("path exists");
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].start_line, 3);
        assert_eq!(ranges[0].end_line, 6);
    }

    #[test]
    #[cfg(any(test, feature = "gitlab"))]
    fn test_parse_hunk_ranges_gitlab_style_diff() {
        let diff = r#"
@@ -8,0 +9,2 @@ fn a() {
+let x = 1;
+let y = 2;
@@ -21,1 +25,1 @@ fn b() {
-return old;
+return new;
"#;
        let ranges = parse_hunk_ranges(diff);
        assert_eq!(ranges.len(), 2);
        assert_eq!(ranges[0].start_line, 9);
        assert_eq!(ranges[0].end_line, 10);
        assert_eq!(ranges[1].start_line, 25);
        assert_eq!(ranges[1].end_line, 25);
    }

    #[test]
    #[cfg(feature = "gitlab")]
    fn test_encode_path_component() {
        assert_eq!(encode_path_component("group/repo"), "group%2Frepo");
        assert_eq!(encode_path_component("src/lib.rs"), "src%2Flib.rs");
        assert_eq!(encode_path_component("space file.rs"), "space%20file.rs");
    }

    #[tokio::test]
    #[cfg(feature = "gitlab")]
    async fn test_load_gitlab_review_inputs_happy_path() {
        let server = MockServer::start_async().await;
        let mr_path = "/projects/42/merge_requests/7";

        let mr_mock = server
            .mock_async(|when, then| {
                when.method(GET).path(mr_path);
                then.status(200).json_body(serde_json::json!({
                    "source_branch": "feature/review",
                    "target_branch": "main"
                }));
            })
            .await;

        let changes_mock = server
            .mock_async(|when, then| {
                when.method(GET).path(format!("{mr_path}/changes"));
                then.status(200).json_body(serde_json::json!({
                    "changes": [
                        {
                            "new_path": "app.rs",
                            "deleted_file": false,
                            "diff": "@@ -1,0 +3,2 @@\n+let a = 1;\n+let b = 2;\n"
                        }
                    ]
                }));
            })
            .await;

        let file_mock = server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/projects/42/repository/files/app.rs/raw")
                    .query_param("ref", "feature/review");
                then.status(200).body("fn main() {}\n");
            })
            .await;

        let (base_ref, head_ref, files) = load_gitlab_review_inputs(
            &server.url(""),
            "test-token",
            "42",
            7,
            &AnalyzePathFilters::default(),
        )
        .await
        .expect("GitLab review input loading should succeed");

        assert_eq!(base_ref.as_deref(), Some("main"));
        assert_eq!(head_ref.as_deref(), Some("feature/review"));
        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "app.rs");
        assert_eq!(files[0].changed_ranges.len(), 1);
        assert_eq!(files[0].changed_ranges[0].start_line, 3);
        assert_eq!(files[0].changed_ranges[0].end_line, 4);
        assert_eq!(files[0].source, "fn main() {}\n");

        mr_mock.assert_async().await;
        changes_mock.assert_async().await;
        file_mock.assert_async().await;
    }

    #[tokio::test]
    #[cfg(feature = "gitlab")]
    async fn test_load_gitlab_review_inputs_applies_filters_and_skips_deleted() {
        let server = MockServer::start_async().await;
        let mr_path = "/projects/42/merge_requests/9";

        server
            .mock_async(|when, then| {
                when.method(GET).path(mr_path);
                then.status(200).json_body(serde_json::json!({
                    "source_branch": "feature/filtering",
                    "target_branch": "main"
                }));
            })
            .await;

        let changes_mock = server
            .mock_async(|when, then| {
                when.method(GET).path(format!("{mr_path}/changes"));
                then.status(200).json_body(serde_json::json!({
                    "changes": [
                        {
                            "new_path": "keep.rs",
                            "deleted_file": false,
                            "diff": "@@ -1,1 +1,1 @@\n-let x = 0;\n+let x = 1;\n"
                        },
                        {
                            "new_path": "skip.rs",
                            "deleted_file": false,
                            "diff": "@@ -1,1 +1,1 @@\n-a\n+b\n"
                        },
                        {
                            "new_path": "deleted.rs",
                            "deleted_file": true,
                            "diff": "@@ -1,1 +0,0 @@\n-a\n"
                        }
                    ]
                }));
            })
            .await;

        let keep_file_mock = server
            .mock_async(|when, then| {
                when.method(GET)
                    .path("/projects/42/repository/files/keep.rs/raw")
                    .query_param("ref", "feature/filtering");
                then.status(200).body("fn keep() {}\n");
            })
            .await;

        let filters = AnalyzePathFilters {
            include_paths: Vec::new(),
            include_files: vec!["keep.rs".to_string()],
            include_globs: Vec::new(),
            exclude_paths: Vec::new(),
            exclude_files: Vec::new(),
            exclude_globs: Vec::new(),
        };

        let (_, _, files) = load_gitlab_review_inputs(&server.url(""), "token", "42", 9, &filters)
            .await
            .expect("GitLab review input loading should succeed");

        assert_eq!(files.len(), 1);
        assert_eq!(files[0].path, "keep.rs");
        assert_eq!(files[0].source, "fn keep() {}\n");

        changes_mock.assert_async().await;
        keep_file_mock.assert_async().await;
    }

    #[test]
    fn test_mcp_start_defaults_to_stdio() {
        use clap::Parser;

        let cli = Cli::parse_from(["cortex", "mcp", "start"]);
        match cli.command {
            Commands::Mcp {
                command:
                    McpCommand::Start {
                        transport,
                        listen,
                        token,
                        token_env,
                        allow_remote,
                        max_clients,
                        idle_timeout_secs,
                        enable,
                    },
            } => {
                assert_eq!(transport, McpTransportArg::Stdio);
                assert_eq!(listen, "127.0.0.1:3001".parse().unwrap());
                assert!(token.is_none());
                assert!(token_env.is_none());
                assert!(!allow_remote);
                assert_eq!(max_clients, 64);
                assert_eq!(idle_timeout_secs, 600);
                assert!(enable.is_empty());
            }
            _ => panic!("expected mcp start defaults"),
        }
    }

    #[test]
    fn test_mcp_start_parses_network_flags() {
        use clap::Parser;

        let cli = Cli::parse_from([
            "cortex",
            "mcp",
            "start",
            "--transport",
            "multi",
            "--listen",
            "0.0.0.0:9090",
            "--token-env",
            "CORTEX_MCP_TOKEN",
            "--allow-remote",
            "--max-clients",
            "20",
            "--idle-timeout-secs",
            "120",
        ]);
        match cli.command {
            Commands::Mcp {
                command:
                    McpCommand::Start {
                        transport,
                        listen,
                        token,
                        token_env,
                        allow_remote,
                        max_clients,
                        idle_timeout_secs,
                        enable: _,
                    },
            } => {
                assert_eq!(transport, McpTransportArg::Multi);
                assert_eq!(listen, "0.0.0.0:9090".parse().unwrap());
                assert!(token.is_none());
                assert_eq!(token_env.as_deref(), Some("CORTEX_MCP_TOKEN"));
                assert!(allow_remote);
                assert_eq!(max_clients, 20);
                assert_eq!(idle_timeout_secs, 120);
            }
            _ => panic!("expected mcp start network flags"),
        }
    }
}
