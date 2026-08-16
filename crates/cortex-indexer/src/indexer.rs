use crate::build_detector::{BuildDetector, ProjectConfig};
use crate::deleted_paths::DeletedPathsHookHandle;
use crate::hash::{file_hash, path_hash_watermark_with_deletions};
use crate::incremental::{IndexChangePlan, IndexRunMode};
use cortex_core::index_scope::normalize_root;
use cortex_core::{
    CodeEdge, CodeNode, CortexError, CortexIgnoreOptions, CortexIgnoreWalker, EdgeKind, EntityKind,
    FileParseRecord, IndexedFile, Language, ParseCompleteness, Repository, Result,
    default_global_cortexignore_path, ensure_cortexignore_template,
};
use cortex_graph::{
    BranchIndexRecord, GraphClient, NodeWriter, create_branch_index, delete_branch_index,
    is_branch_index_current, load_file_parse_records, mark_branch_index_stale,
    upsert_file_tombstone,
};
use cortex_parser::ParserRegistry;
use rayon::prelude::*;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::{HashMap, HashSet};
use std::io::ErrorKind;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, Weak};
use std::time::{Duration, Instant};
use tracing::{Level, debug, info, instrument, span, warn};

use crate::edge_spill::{DeferredIndexedSpill, EdgeSpill};
use crate::parse_completeness::{
    cache_hit_parse_record, error_parse_record, file_parse_record, merge_index_parse_completeness,
    unreached_parse_record,
};

/// Process-global sled hash-cache handles keyed by canonical path.
static HASH_CACHE_REGISTRY: LazyLock<Mutex<HashMap<PathBuf, Weak<sled::Db>>>> =
    LazyLock::new(|| Mutex::new(HashMap::new()));

const HASH_CACHE_OPEN_ATTEMPTS: usize = 5;
const HASH_CACHE_RETRY_BASE_MS: u64 = 25;

fn sled_open_error_retryable(error: &sled::Error) -> bool {
    match error {
        sled::Error::Io(io_err) => {
            io_err.kind() == ErrorKind::WouldBlock
                || sled_open_error_text_retryable(io_err.to_string())
        }
        other => sled_open_error_text_retryable(other.to_string()),
    }
}

fn sled_open_error_text_retryable(error_text: impl AsRef<str>) -> bool {
    let text = error_text.as_ref().to_ascii_lowercase();
    [
        "could not acquire lock",
        "temporarily unavailable",
        "resource temporarily unavailable",
        "wouldblock",
    ]
    .iter()
    .any(|needle| text.contains(needle))
}

fn hash_cache_retry_backoff(attempt: usize) -> Duration {
    let exp = attempt.saturating_sub(1).min(4);
    let base_ms = HASH_CACHE_RETRY_BASE_MS.saturating_mul(1_u64 << exp);
    let jitter_ms = (attempt as u64).wrapping_mul(17) % 40;
    Duration::from_millis(base_ms.saturating_add(jitter_ms).max(1))
}

fn hash_cache_open_error(path: &Path, attempts: usize, error: sled::Error) -> CortexError {
    let detail = error.to_string();
    if sled_open_error_retryable(&error) {
        CortexError::Io(format!(
            "hash cache {path:?} is locked or temporarily unavailable after {attempts} open \
             attempts ({detail}); another process (for example a watch or daemon session) \
             likely holds the sled exclusive lock — stop it or set a distinct hash_cache_path \
             per pipeline (CortexConfig::hash_cache_path / IndexConfig::hash_cache_path); use \
             isolated paths in parallel CI jobs"
        ))
    } else {
        CortexError::Io(format!("open hash cache {path:?}: {detail}"))
    }
}

/// Returns true when this process already holds a live shared sled handle for `path`.
pub fn hash_cache_held_in_process(path: &Path) -> bool {
    let Ok(canon) = canonical_hash_cache_path(path) else {
        return false;
    };
    let Ok(registry) = HASH_CACHE_REGISTRY.lock() else {
        return false;
    };
    registry.get(&canon).and_then(Weak::upgrade).is_some()
}

fn canonical_hash_cache_path(path: &Path) -> Result<PathBuf> {
    if path.exists() {
        path.canonicalize()
            .map_err(|e| CortexError::Io(format!("canonicalize hash cache path {path:?}: {e}")))
    } else if let Some(parent) = path.parent() {
        if parent.as_os_str().is_empty() {
            return Ok(path.to_path_buf());
        }
        if parent.exists() {
            let parent_canon = parent.canonicalize().map_err(|e| {
                CortexError::Io(format!("canonicalize hash cache parent {parent:?}: {e}"))
            })?;
            let file_name = path.file_name().map(PathBuf::from).unwrap_or_default();
            Ok(parent_canon.join(file_name))
        } else {
            std::fs::create_dir_all(parent).map_err(|e| {
                CortexError::Io(format!("create hash cache directory {parent:?}: {e}"))
            })?;
            Ok(path.to_path_buf())
        }
    } else {
        Ok(path.to_path_buf())
    }
}

fn open_hash_cache_with_retry(path: &Path) -> std::result::Result<sled::Db, sled::Error> {
    let mut last_err = None;
    for attempt in 1..=HASH_CACHE_OPEN_ATTEMPTS {
        match sled::open(path) {
            Ok(db) => return Ok(db),
            Err(err) if sled_open_error_retryable(&err) && attempt < HASH_CACHE_OPEN_ATTEMPTS => {
                last_err = Some(err);
                std::thread::sleep(hash_cache_retry_backoff(attempt));
            }
            Err(err) => return Err(err),
        }
    }
    Err(last_err.expect("hash cache retry loop ended without capturing last error"))
}

pub(crate) fn acquire_shared_hash_cache(path: PathBuf) -> Result<Arc<sled::Db>> {
    let canon = canonical_hash_cache_path(&path)?;
    if let Some(parent) = canon.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| CortexError::Io(format!("create hash cache directory {parent:?}: {e}")))?;
    }

    {
        let registry = HASH_CACHE_REGISTRY
            .lock()
            .map_err(|e| CortexError::Io(format!("hash cache registry poisoned: {e}")))?;
        if let Some(existing) = registry.get(&canon).and_then(Weak::upgrade) {
            return Ok(existing);
        }
    }

    let db = open_hash_cache_with_retry(&canon)
        .map_err(|e| hash_cache_open_error(&canon, HASH_CACHE_OPEN_ATTEMPTS, e))?;
    let arc = Arc::new(db);

    let mut registry = HASH_CACHE_REGISTRY
        .lock()
        .map_err(|e| CortexError::Io(format!("hash cache registry poisoned: {e}")))?;
    registry.retain(|_, weak| weak.strong_count() > 0);
    if let Some(existing) = registry.get(&canon).and_then(Weak::upgrade) {
        return Ok(existing);
    }
    registry.insert(canon, Arc::downgrade(&arc));
    Ok(arc)
}

/// Default Rayon thread count when [`IndexConfig::indexer_parse_threads`] is `None`.
///
/// High-speed defaults use `Some(0)` (global Rayon pool). This fallback uses all host CPUs.
pub fn default_indexer_parse_threads() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get().max(1))
        .unwrap_or(1)
}

/// Configuration for indexing operations
#[derive(Clone, Serialize)]
pub struct IndexConfig {
    /// Maximum time allowed for indexing (0 = no timeout)
    pub timeout_secs: u64,
    /// Batch size for writing nodes/edges
    pub batch_size: usize,
    /// Maximum number of files to index (0 = unlimited)
    pub max_files: usize,
    /// Enable progress reporting
    pub progress_callback: Option<String>,
    /// Branch name for branch-aware indexing
    pub branch: Option<String>,
    /// Commit hash for the branch
    pub commit_hash: Option<String>,
    /// Repository path (for branch-aware indexing)
    pub repository_path: Option<String>,
    /// Skip indexing if branch is already current
    pub skip_if_current: bool,
    /// Cap rows per FalkorDB UNWIND write (None = no extra cap beyond `batch_size`).
    pub falkordb_unwind_batch_max: Option<usize>,
    /// Truncate `CodeNode.source` to this many UTF-8 characters (None = keep full source).
    pub graph_node_source_max_bytes: Option<usize>,
    /// Path for indexer hash cache (`sled`). None = [`Indexer::default_hash_cache_path`].
    pub hash_cache_path: Option<PathBuf>,
    /// When non-empty, discovery indexes only these files (repo-root-relative or absolute).
    pub include_files: Vec<PathBuf>,
    /// Extra exclude patterns merged with [`ProjectConfig::exclude_patterns`].
    pub extra_exclude_patterns: Vec<String>,
    /// Optional global `.cortexignore` path (defaults to `~/.cortex/cortexignore` when unset).
    pub global_cortexignore_path: Option<PathBuf>,
    /// Rayon pool size for parse-only work. `None` uses [`default_indexer_parse_threads`]
    /// (host parallelism minus one, at least 1). `Some(0)` uses the global Rayon pool instead.
    pub indexer_parse_threads: Option<usize>,
    /// When > 0, start parsing batch *N+1* while graph work runs for batch *N* (bounded to one in-flight batch).
    pub indexer_parse_pipeline_depth: usize,
    /// Files per Rayon parse batch (conservative default [`default_indexer_parse_batch_size`]).
    /// See [`CortexConfig::indexer_parse_batch_size`].
    pub indexer_parse_batch_size: usize,
    /// Parallel FalkorDB node chunk writes during deferred replay.
    pub falkordb_write_pool_size: usize,
    /// Delete branch graph before parse; skip deferred node spill (see [`CortexConfig::index_force_delete_branch_before_parse`]).
    pub wipe_branch_first: bool,
    /// Precompute incoming-caller reach during indexing (`0` = disabled).
    pub index_reach_depth: usize,
    /// Cap stored caller ids per symbol in the reach index.
    pub index_reach_max_ids: usize,
    /// Index-time MinHash+LSH clone detection (`SIMILAR_TO` edges).
    pub clone_detection_enabled: bool,
    /// Optional hook to evict vector chunks (or other side indexes) for deleted paths.
    #[serde(skip)]
    pub deleted_paths_hook: Option<DeletedPathsHookHandle>,
}

impl Default for IndexConfig {
    fn default() -> Self {
        let s = cortex_core::indexing_settings(cortex_core::IndexingProfile::Highspeed);
        Self {
            timeout_secs: 7200,
            batch_size: s.max_batch_size,
            max_files: 0,
            progress_callback: None,
            branch: None,
            commit_hash: None,
            repository_path: None,
            skip_if_current: true,
            falkordb_unwind_batch_max: s.falkordb_unwind_batch_max,
            graph_node_source_max_bytes: s.graph_node_source_max_bytes,
            hash_cache_path: None,
            include_files: Vec::new(),
            extra_exclude_patterns: Vec::new(),
            global_cortexignore_path: None,
            indexer_parse_threads: s.indexer_parse_threads,
            indexer_parse_pipeline_depth: s.indexer_parse_pipeline_depth,
            indexer_parse_batch_size: s.indexer_parse_batch_size,
            falkordb_write_pool_size: s.falkordb_write_pool_size,
            wipe_branch_first: false,
            index_reach_depth: 3,
            index_reach_max_ids: 64,
            clone_detection_enabled: false,
            deleted_paths_hook: None,
        }
    }
}

impl std::fmt::Debug for IndexConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("IndexConfig")
            .field("timeout_secs", &self.timeout_secs)
            .field("batch_size", &self.batch_size)
            .field("max_files", &self.max_files)
            .field("branch", &self.branch)
            .field("commit_hash", &self.commit_hash)
            .field("repository_path", &self.repository_path)
            .field("skip_if_current", &self.skip_if_current)
            .field("deleted_paths_hook", &self.deleted_paths_hook.is_some())
            .finish_non_exhaustive()
    }
}

pub fn default_indexer_parse_batch_size() -> usize {
    cortex_core::DEFAULT_INDEXER_PARSE_BATCH_SIZE
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
/// Full report for one completed index run, including phase timings for performance work.
///
/// ## Reading the timeline
///
/// These **wall-clock** fields partition the run in order; together with
/// [`Self::phase_unattributed_secs`] they should approximate [`Self::duration_secs`]:
/// [`Self::phase_skip_guard_secs`], [`Self::phase_preflight_secs`], [`Self::phase_parse_loop_wall_secs`],
/// [`Self::phase_incremental_cleanup_secs`] *or* [`Self::phase_branch_delete_secs`],
/// [`Self::phase_deferred_node_write_secs`], [`Self::phase_call_targets_secs`],
/// [`Self::phase_edge_flush_secs`], [`Self::phase_resolve_call_targets_secs`],
/// [`Self::phase_resolve_type_references_secs`], [`Self::phase_resolve_field_accesses_secs`],
/// [`Self::phase_promotion_secs`].
///
/// **Inside the parse loop** (subset of [`Self::phase_parse_loop_wall_secs`], not added to the sum above):
/// [`Self::phase_parse_secs`] (CPU in batch workers only), [`Self::phase_incremental_graph_secs`],
/// [`Self::phase_node_write_secs`] (in-loop `write_nodes` only; deferred replay is
/// [`Self::phase_deferred_node_write_secs`]).
///
/// ## Mapping optimizations
///
/// - Faster parsing / Rayon tuning → [`Self::phase_parse_secs`] and possibly lower
///   [`Self::phase_parse_loop_wall_secs`].
/// - Memgraph edge throughput / batching → [`Self::phase_edge_flush_secs`], [`Self::edges_flushed`],
///   and [`Self::edge_flush_bolt_executions`].
/// - Fewer call edges or cheaper call-target work → [`Self::phase_call_targets_secs`],
///   [`Self::call_targets_upserted`], and downstream resolve times.
/// - Cheaper resolution queries → the three `phase_resolve_*` fields.
/// - Smaller forced rebuilds → [`Self::phase_branch_delete_secs`].
pub struct IndexReport {
    pub scanned_files: usize,
    pub indexed_files: usize,
    pub skipped_files: usize,
    /// Source files skipped by `.cortexignore` / `.gitignore` during discovery.
    #[serde(default)]
    pub ignored_file_count: usize,
    pub resolved_calls: usize,
    /// Detected build systems
    pub build_systems: Vec<String>,
    /// Number of compile commands loaded (for C/C++ projects)
    pub compile_commands_loaded: usize,
    /// Number of include paths detected
    pub include_paths_count: usize,
    /// Files whose tree-sitter parse reported ERROR nodes
    #[serde(default)]
    pub parse_error_files: usize,
    /// Total ERROR/missing node count across parses (best-effort)
    #[serde(default)]
    pub parse_error_nodes: usize,
    /// Time taken for indexing
    pub duration_secs: f64,
    /// Whether indexing timed out
    pub timed_out: bool,
    /// Branch that was indexed (if branch-aware)
    pub branch: Option<String>,
    /// Commit hash that was indexed
    pub commit_hash: Option<String>,
    /// Number of symbols indexed
    pub symbol_count: usize,
    /// Whether indexing was skipped (branch already current)
    pub skipped_reason: Option<String>,
    /// Execution mode used for this run.
    pub mode: IndexRunMode,
    /// Number of deleted files handled by graph cleanup/tombstones.
    pub deleted_files: usize,
    /// Number of file tombstones written.
    pub tombstoned_files: usize,
    /// Number of unchanged files skipped from cache.
    pub cache_hits: usize,
    /// Number of files parsed due to cache miss/force.
    pub cache_misses: usize,
    /// Cache skips that avoided reading file bytes (metadata matched sled JSON entry).
    pub cache_metadata_hits: usize,
    /// CPU seconds in parse worker batches only ([`parse_file_batch_timed`]); subset of
    /// [`Self::phase_parse_loop_wall_secs`]. Faster parsers / Rayon pool tuning show here first.
    pub phase_parse_secs: f64,
    /// Incremental-mode `delete_file_nodes_batch` / tombstone clears **inside** the parse loop only.
    pub phase_incremental_graph_secs: f64,
    /// `write_nodes` during the **main** parse loop only (not deferred replay).
    pub phase_node_write_secs: f64,
    /// Wall seconds: build detection, `upsert_repository`, file discovery, compile-command map,
    /// spill setup — everything before the file-chunk loop.
    pub phase_preflight_secs: f64,
    /// Wall seconds for the entire file-chunk `for` loop (parsing, defer spill pushes, in-loop
    /// graph deletes, in-loop `write_nodes`). Compare to [`Self::phase_parse_secs`] to see
    /// non-parser work inside the loop.
    pub phase_parse_loop_wall_secs: f64,
    /// Incremental mode after the loop: graph deletes + tombstones for deleted paths.
    pub phase_incremental_cleanup_secs: f64,
    /// Forced branch rebuild: `delete_branch_index` after parse (`force` + branch).
    pub phase_branch_delete_secs: f64,
    /// When `force` + branch defers node writes: replay spill + `write_nodes`.
    pub phase_deferred_node_write_secs: f64,
    /// NDJSON read + deserialize during deferred replay (`CORTEX_INDEX_PROFILE=1` or always tracked).
    #[serde(default)]
    pub deferred_spill_read_secs: f64,
    /// File/Directory node assembly during deferred replay.
    #[serde(default)]
    pub deferred_collect_secs: f64,
    /// FalkorDB/Memgraph `bulk_upsert_nodes` during deferred replay.
    #[serde(default)]
    pub deferred_write_nodes_secs: f64,
    /// Bytes written to the deferred node spill file.
    #[serde(default)]
    pub deferred_spill_bytes: u64,
    /// Bulk `CallTarget` upserts before edges reference them.
    pub phase_call_targets_secs: f64,
    /// Number of call-target rows upserted (same length as the resolve input set).
    pub call_targets_upserted: usize,
    /// Time flushing edges from spill to graph (`stream_to_writer`). Larger `batch_size` /
    /// `falkordb_unwind_batch_max`, `CortexConfig::falkordb_write_pool_size` greater than 1
    /// (parallel edge shards), or fewer edges show here.
    pub phase_edge_flush_secs: f64,
    /// Number of edges **attempted** during [`Self::phase_edge_flush_secs`].
    pub edges_flushed: u64,
    /// Edges that successfully MATCHED both endpoints and were written.
    /// When `edges_applied < edges_flushed`, endpoints were missing (silent graph holes).
    #[serde(default)]
    pub edges_applied: u64,
    /// Count of graph write executions during edge flush (Memgraph Bolt `UNWIND` per rel type;
    /// Grafeo native flush: one per chunk). Also exposed as query executions in reports — not
    /// Compare to [`Self::edges_flushed`] when
    /// tuning batches.
    pub edge_flush_bolt_executions: u64,
    /// Prototypes linked to definitions (`canonical_id`) this run.
    #[serde(default)]
    pub prototypes_linked: usize,
    pub phase_resolve_call_targets_secs: f64,
    pub phase_resolve_type_references_secs: f64,
    pub phase_resolve_field_accesses_secs: f64,
    /// Branch index record + sled cache promotion at end of a successful run (or stale record on timeout).
    pub phase_promotion_secs: f64,
    /// `skip_if_current` branch guard query when enabled (usually near zero).
    pub phase_skip_guard_secs: f64,
    /// `duration_secs` minus the sum of the phase fields above (rounding, logging, or gaps).
    pub phase_unattributed_secs: f64,
    /// Whether a configured max-files cap truncated the run.
    pub truncated: bool,
    /// Configured max-files cap, when any.
    pub max_files_cap: Option<usize>,
    /// Graph freshness state after this run.
    pub freshness: cortex_core::IndexFreshness,
    /// Whole-index parse completeness after this run (unknown when nothing was in scope).
    #[serde(default)]
    pub parse_completeness: ParseCompleteness,
    /// NDJSON read + deserialize during edge flush (set when `CORTEX_INDEX_PROFILE=1`).
    #[serde(default)]
    pub edge_spill_read_secs: f64,
    /// Time in `write_edges` / Bolt during edge flush (`CORTEX_INDEX_PROFILE=1`).
    #[serde(default)]
    pub edge_spill_bolt_secs: f64,
    /// Per-relationship-type Bolt time during edge flush (`CORTEX_INDEX_PROFILE=1`).
    #[serde(default)]
    pub edge_spill_bolt_by_rel_type: Vec<EdgeSpillRelTypeTiming>,
    /// FalkorDB `GRAPH.QUERY` stats when `CORTEX_FALKORDB_PROFILE=1` or `CORTEX_INDEX_PROFILE=1`.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub falkordb_profile: Option<cortex_graph::FalkorDbProfileSnapshot>,
}

/// Per Cypher relationship type timing from edge flush profiling.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EdgeSpillRelTypeTiming {
    pub rel_type: String,
    pub bolt_executions: u64,
    pub seconds: f64,
}

pub(crate) fn index_profile_enabled() -> bool {
    std::env::var("CORTEX_INDEX_PROFILE")
        .ok()
        .is_some_and(|v| matches!(v.as_str(), "1" | "true" | "yes"))
}

/// Progress update during indexing
#[derive(Debug, Clone, Serialize)]
pub struct IndexProgress {
    /// Current phase
    pub phase: IndexPhase,
    /// Files processed so far
    pub files_processed: usize,
    /// Total files to process
    pub total_files: usize,
    /// Percentage complete
    pub percent: f64,
}

#[derive(Debug, Clone, Copy, Serialize)]
pub enum IndexPhase {
    Scanning,
    Parsing,
    WritingNodes,
    WritingEdges,
    Resolving,
    Complete,
}

#[derive(Clone)]
pub struct Indexer {
    client: GraphClient,
    writer: NodeWriter,
    parser_registry: ParserRegistry,
    cache: Arc<sled::Db>,
    config: IndexConfig,
    parse_rayon_pool: Option<Arc<rayon::ThreadPool>>,
}

#[derive(Clone)]
struct ParseBatchContext {
    cache: Arc<sled::Db>,
    parser_registry: ParserRegistry,
    compile_cmd_index: Arc<HashMap<PathBuf, crate::build_detector::CompileCommand>>,
    force: bool,
    branch: Option<String>,
    commit_hash: Option<String>,
    repository_path: String,
    parse_rayon_pool: Option<Arc<rayon::ThreadPool>>,
    metadata_hits: Arc<AtomicUsize>,
    parse_error_files: Arc<AtomicUsize>,
    parse_error_nodes: Arc<AtomicUsize>,
    index_start: Instant,
    timeout: Option<Duration>,
    timed_out: Arc<AtomicBool>,
    processed: Arc<AtomicUsize>,
    telemetry: Arc<crate::telemetry::TelemetryExtractors>,
}

impl ParseBatchContext {
    fn parse_one_file(&self, path: &Path) -> Result<Option<IndexedFile>> {
        let result = self.parse_one_file_inner(path);
        self.processed.fetch_add(1, Ordering::Relaxed);
        result
    }

    fn parse_one_file_inner(&self, path: &Path) -> Result<Option<IndexedFile>> {
        if let Some(limit) = self.timeout
            && self.index_start.elapsed() > limit
        {
            self.timed_out.store(true, Ordering::Relaxed);
            return Err(CortexError::Timeout("Indexing timed out".to_string()));
        }

        let rev = self.commit_hash.as_deref().unwrap_or_default();
        let cache_key = cache_key_for_path(path, &self.repository_path, &self.branch);

        if !self.force
            && let Ok(Some(entry)) = self.cache.get(cache_key.as_bytes())
        {
            let er = entry.as_ref();
            if let Ok(state) = serde_json::from_slice::<crate::incremental::FileIndexState>(er)
                && state.unchanged_from_disk_metadata(path, rev)
            {
                self.metadata_hits.fetch_add(1, Ordering::Relaxed);
                return Ok(None);
            }
        }

        let source = std::fs::read_to_string(path).map_err(|e| CortexError::Io(e.to_string()))?;
        let hash = file_hash(&source);
        if !self.force
            && let Some(entry) = self
                .cache
                .get(cache_key.as_bytes())
                .map_err(|e| CortexError::Io(e.to_string()))?
            && cache_entry_matches(entry.as_ref(), path, &source, &hash, rev)
        {
            return Ok(None);
        }

        // Content sniff so C++ `.h` headers use the C++ grammar.
        let language = cortex_core::Language::from_path_with_source(path, &source)
            .or_else(|| cortex_core::Language::from_path(path))
            .ok_or_else(|| CortexError::UnsupportedLanguage(path.display().to_string()))?;

        // Prefer clang AST for C++ (and C) when feature + libclang + compile_commands entry.
        #[cfg(feature = "clang-cpp")]
        if matches!(language, Language::C | Language::Cpp) {
            if let Some(cmd) = lookup_compile_command(self.compile_cmd_index.as_ref(), path) {
                if cortex_clang::probe_libclang() {
                    let is_cpp = language == Language::Cpp;
                    let argv = cmd.argv();
                    let args = cortex_clang::clang_args_from_compile_argv(&argv, is_cpp);
                    let opts = cortex_clang::ClangParseOptions {
                        directory: cmd.directory.clone(),
                        args,
                        is_cpp,
                    };
                    match cortex_clang::parse_cpp_file(path, &opts) {
                        Ok(parsed) => {
                            if parsed.has_error {
                                self.parse_error_files.fetch_add(1, Ordering::Relaxed);
                                self.parse_error_nodes
                                    .fetch_add(parsed.error_node_count as usize, Ordering::Relaxed);
                            }
                            let mut nodes = parsed.nodes;
                            let edges = parsed.edges;
                            stamp_file_compile_props(&mut nodes, path, cmd, parsed.has_error);
                            let mut indexed = IndexedFile {
                                path: path.display().to_string(),
                                language,
                                content_hash: hash,
                                nodes,
                                edges,
                                parse_has_error: parsed.has_error,
                            };
                            self.telemetry.apply_to_file(
                                &mut indexed,
                                &source,
                                &self.repository_path,
                            );
                            return Ok(Some(indexed));
                        }
                        Err(e) => {
                            tracing::warn!(
                                path = %path.display(),
                                error = %e,
                                "clang parse failed; falling back to tree-sitter"
                            );
                        }
                    }
                }
            }
        }

        // Optional light ifdef strip for C/C++ when compile_commands defines exist.
        let source_for_parse = if matches!(language, Language::C | Language::Cpp) {
            if let Some(cmd) = lookup_compile_command(self.compile_cmd_index.as_ref(), path) {
                let defs = cmd.defines();
                if !defs.is_empty() {
                    crate::c_preprocess::strip_inactive_ifdefs(&source, &defs)
                } else {
                    source.clone()
                }
            } else {
                source.clone()
            }
        } else {
            source.clone()
        };

        let parser = self
            .parser_registry
            .parser_for_path_with_source(path, Some(&source_for_parse))?;

        let parsed = parser.parse(&source_for_parse, path)?;
        if parsed.has_error {
            self.parse_error_files.fetch_add(1, Ordering::Relaxed);
            self.parse_error_nodes
                .fetch_add(parsed.error_node_count as usize, Ordering::Relaxed);
        }

        let mut nodes = parsed.nodes;
        let edges = parsed.edges;
        // Stamp compile_commands metadata onto the File node (no full preprocess).
        if let Some(cmd) = lookup_compile_command(self.compile_cmd_index.as_ref(), path) {
            stamp_file_compile_props(&mut nodes, path, cmd, parsed.has_error);
        } else if parsed.has_error {
            stamp_file_error_flag(&mut nodes, path, true);
        }

        let mut indexed = IndexedFile {
            path: path.display().to_string(),
            language,
            content_hash: hash,
            nodes,
            edges,
            parse_has_error: parsed.has_error,
        };
        self.telemetry
            .apply_to_file(&mut indexed, &source_for_parse, &self.repository_path);
        Ok(Some(indexed))
    }
}

fn lookup_compile_command<'a>(
    index: &'a HashMap<PathBuf, crate::build_detector::CompileCommand>,
    path: &Path,
) -> Option<&'a crate::build_detector::CompileCommand> {
    let canon = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    if let Some(cmd) = index.get(&canon).or_else(|| index.get(path)) {
        return Some(cmd);
    }
    // Fallback: match by resolved path equality (keys may be non-canonical).
    index.values().find(|cmd| {
        let resolved = cmd.resolved_file_path();
        let rcanon = resolved.canonicalize().unwrap_or(resolved);
        rcanon == canon || cmd.file == path
    })
}

fn stamp_file_compile_props(
    nodes: &mut [CodeNode],
    path: &Path,
    cmd: &crate::build_detector::CompileCommand,
    has_error: bool,
) {
    let path_str = path.display().to_string();
    let defines = cmd.defines();
    let includes = cmd.resolved_include_paths();
    let def_str = defines
        .iter()
        .map(|(k, v)| match v {
            Some(val) => format!("{k}={val}"),
            None => k.clone(),
        })
        .collect::<Vec<_>>()
        .join(",");
    let inc_str = includes
        .iter()
        .map(|p| p.display().to_string())
        .collect::<Vec<_>>()
        .join(":");
    for node in nodes.iter_mut() {
        if node.kind == EntityKind::File
            && node
                .path
                .as_deref()
                .map(|p| p == path_str || p.ends_with(&path_str))
                .unwrap_or(false)
        {
            if !def_str.is_empty() {
                node.properties
                    .insert("compile_defines".into(), def_str.clone());
            }
            if !inc_str.is_empty() {
                node.properties
                    .insert("compile_include_paths".into(), inc_str.clone());
            }
            if has_error {
                node.properties
                    .insert("parse_has_error".into(), "true".into());
            }
        }
    }
}

/// Stamp visibility/signature properties from snippet using SignatureExtractor.
fn stamp_signatures_on_file(file: &mut IndexedFile) {
    for node in &mut file.nodes {
        if !matches!(
            node.kind,
            EntityKind::Function | EntityKind::Method | EntityKind::Struct | EntityKind::Class
        ) {
            continue;
        }
        let snippet = node.source.clone().unwrap_or_default();
        if snippet.is_empty() {
            continue;
        }
        if let Some(sig) = cortex_parser::SignatureExtractor::extract(node, &snippet) {
            node.properties
                .insert("visibility".into(), sig.visibility.to_string());
            if !sig.signature.is_empty() {
                let truncated: String = sig.signature.chars().take(512).collect();
                node.properties.insert("signature".into(), truncated);
            }
            if sig.is_async {
                node.properties.insert("is_async".into(), "true".into());
            }
            if sig.is_method {
                node.properties.insert("is_method".into(), "true".into());
            }
        }
    }
}

fn stamp_file_error_flag(nodes: &mut [CodeNode], path: &Path, has_error: bool) {
    if !has_error {
        return;
    }
    let path_str = path.display().to_string();
    let path_name = path
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default();
    let mut stamped = false;
    for node in nodes.iter_mut() {
        if node.kind != EntityKind::File {
            continue;
        }
        let matches = node
            .path
            .as_deref()
            .map(|p| {
                p == path_str
                    || p.ends_with(&path_str)
                    || path_str.ends_with(p)
                    || (!path_name.is_empty() && p.ends_with(path_name))
            })
            .unwrap_or(false)
            || node.id.starts_with("file:");
        if matches {
            node.properties
                .insert("parse_has_error".into(), "true".into());
            stamped = true;
        }
    }
    // Ensure at least one File shell carries the flag (collect_file_nodes may re-add later).
    if !stamped {
        if let Some(node) = nodes.iter_mut().find(|n| n.kind == EntityKind::File) {
            node.properties
                .insert("parse_has_error".into(), "true".into());
        }
    }
}

fn parse_file_batch_timed(
    ctx: Arc<ParseBatchContext>,
    paths: Vec<PathBuf>,
) -> Result<(Duration, Vec<Result<Option<IndexedFile>>>)> {
    let t0 = Instant::now();
    let out: Vec<Result<Option<IndexedFile>>> = {
        let run = || {
            paths
                .par_iter()
                .map(|path| ctx.parse_one_file(path))
                .collect()
        };
        match &ctx.parse_rayon_pool {
            Some(pool) => pool.install(run),
            None => run(),
        }
    };
    Ok((t0.elapsed(), out))
}

impl Indexer {
    #[instrument(skip(client))]
    pub fn new(client: GraphClient, batch_size: usize) -> Result<Self> {
        Self::with_config(
            client,
            IndexConfig {
                batch_size,
                ..Default::default()
            },
        )
    }

    /// Create an indexer with custom configuration
    #[instrument(skip(client))]
    pub fn with_config(client: GraphClient, config: IndexConfig) -> Result<Self> {
        let cache_path = config
            .hash_cache_path
            .clone()
            .unwrap_or_else(Self::default_hash_cache_path);
        let cache = acquire_shared_hash_cache(cache_path)?;
        let eff = effective_writer_batch(&config);
        let parse_rayon_pool = match config.indexer_parse_threads {
            Some(0) => None,
            Some(n) => Some(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(n)
                    .build()
                    .map_err(|e| CortexError::Io(e.to_string()))
                    .map(Arc::new)?,
            ),
            None => Some(
                rayon::ThreadPoolBuilder::new()
                    .num_threads(default_indexer_parse_threads())
                    .build()
                    .map_err(|e| CortexError::Io(e.to_string()))
                    .map(Arc::new)?,
            ),
        };
        Ok(Self {
            client: client.clone(),
            writer: NodeWriter::new(client, eff),
            parser_registry: ParserRegistry::new(),
            cache,
            config,
            parse_rayon_pool,
        })
    }

    /// Attach a hook invoked after graph tombstones are written for deleted files.
    pub fn with_deleted_paths_hook(mut self, hook: DeletedPathsHookHandle) -> Self {
        self.config.deleted_paths_hook = Some(hook);
        self
    }

    /// Build an indexer using settings from [`cortex_core::CortexConfig`].
    pub fn from_cortex_config(
        client: GraphClient,
        cortex: &cortex_core::CortexConfig,
    ) -> Result<Self> {
        Self::from_cortex_config_with_scan_extras(client, cortex, &[], &[])
    }

    /// Same as [`Self::from_cortex_config`], merging per-run include paths and exclude patterns
    /// (for example CLI `--include-file` / `--exclude-pattern` or project policy).
    pub fn from_cortex_config_with_scan_extras(
        client: GraphClient,
        cortex: &cortex_core::CortexConfig,
        extra_include_files: &[PathBuf],
        extra_exclude_patterns: &[String],
    ) -> Result<Self> {
        let mut c = IndexConfig::default();
        c.batch_size = cortex.max_batch_size;
        c.timeout_secs = cortex.indexer_timeout_secs;
        c.max_files = cortex.indexer_max_files;
        c.falkordb_unwind_batch_max = cortex.falkordb_unwind_batch_max;
        c.graph_node_source_max_bytes = cortex.graph_node_source_max_bytes;
        c.hash_cache_path = cortex.hash_cache_path.clone();
        c.include_files = cortex
            .index_include_files
            .iter()
            .chain(extra_include_files.iter())
            .cloned()
            .collect();
        c.extra_exclude_patterns = cortex
            .index_exclude_patterns
            .iter()
            .chain(extra_exclude_patterns.iter())
            .cloned()
            .collect();
        c.global_cortexignore_path = cortex.global_cortexignore_path.clone();
        c.indexer_parse_threads = cortex.indexer_parse_threads;
        c.indexer_parse_pipeline_depth = cortex.indexer_parse_pipeline_depth;
        c.indexer_parse_batch_size = cortex.indexer_parse_batch_size.max(1);
        c.falkordb_write_pool_size = cortex.falkordb_write_pool_size.max(1);
        c.wipe_branch_first = cortex.index_force_delete_branch_before_parse;
        c.index_reach_depth = cortex.index_reach_depth;
        c.index_reach_max_ids = cortex.index_reach_max_ids;
        c.clone_detection_enabled = cortex.clone_detection_enabled;
        Self::with_config(client, c)
    }

    /// Default sled hash cache path when [`IndexConfig::hash_cache_path`] is unset.
    pub fn default_hash_cache_path() -> PathBuf {
        let home = cortex_core::home_dir();
        PathBuf::from(home).join(".cortex").join("hashes.db")
    }

    /// Index a path without branch awareness (backward compatible)
    pub async fn index_path<P: AsRef<Path>>(&self, path: P) -> Result<IndexReport> {
        self.index_path_with_options(path, false).await
    }

    /// Index a path with branch awareness
    pub async fn index_path_with_branch<P: AsRef<Path>>(
        &self,
        path: P,
        branch: &str,
        commit_hash: &str,
    ) -> Result<IndexReport> {
        let index_path = path.as_ref().to_path_buf();
        self.index_path_with_branch_context(
            &index_path,
            branch,
            commit_hash,
            &index_path,
            false,
            true,
        )
        .await
    }

    /// Index a path with explicit branch and repository context
    pub async fn index_path_with_branch_context<P: AsRef<Path>, R: AsRef<Path>>(
        &self,
        path: P,
        branch: &str,
        commit_hash: &str,
        repository_path: R,
        force: bool,
        skip_if_current: bool,
    ) -> Result<IndexReport> {
        let mut config = self.config.clone();
        config.branch = Some(branch.to_string());
        config.commit_hash = Some(commit_hash.to_string());
        config.repository_path = Some(repository_path.as_ref().display().to_string());
        config.skip_if_current = skip_if_current;
        self.index_path_with_config(path, force, &config).await
    }

    /// Index a path using an explicit production change plan.
    pub async fn index_path_with_branch_change_plan<P: AsRef<Path>, R: AsRef<Path>>(
        &self,
        path: P,
        branch: &str,
        commit_hash: &str,
        repository_path: R,
        change_plan: IndexChangePlan,
        skip_if_current: bool,
    ) -> Result<IndexReport> {
        let mut config = self.config.clone();
        config.branch = Some(branch.to_string());
        config.commit_hash = Some(commit_hash.to_string());
        config.repository_path = Some(repository_path.as_ref().display().to_string());
        config.skip_if_current = skip_if_current;
        self.index_path_with_config_and_plan(path, false, &config, Some(change_plan))
            .await
    }

    /// Index with timeout support
    pub async fn index_path_with_timeout<P: AsRef<Path>>(
        &self,
        path: P,
        force: bool,
        timeout: Duration,
    ) -> Result<IndexReport> {
        let start = Instant::now();

        let result = tokio::select! {
            result = self.index_path_with_options(&path, force) => {
                let mut report = result?;
                report.duration_secs = start.elapsed().as_secs_f64();
                Ok(report)
            },
            _ = tokio::time::sleep(timeout) => {
                Err(CortexError::Timeout(format!(
                    "Indexing timed out after {:?}",
                    timeout
                )))
            }
        };

        result
    }

    pub async fn index_path_with_options<P: AsRef<Path>>(
        &self,
        path: P,
        force: bool,
    ) -> Result<IndexReport> {
        self.index_path_with_config(path, force, &self.config).await
    }

    /// Index with full configuration support including branch awareness
    #[instrument(skip(self, path, force, config), fields(branch = ?config.branch, commit = ?config.commit_hash))]
    async fn index_path_with_config<P: AsRef<Path>>(
        &self,
        path: P,
        force: bool,
        config: &IndexConfig,
    ) -> Result<IndexReport> {
        self.index_path_with_config_and_plan(path, force, config, None)
            .await
    }

    async fn index_path_with_config_and_plan<P: AsRef<Path>>(
        &self,
        path: P,
        force: bool,
        config: &IndexConfig,
        explicit_plan: Option<IndexChangePlan>,
    ) -> Result<IndexReport> {
        let span = span!(Level::INFO, "indexing");
        let _enter = span.enter();
        let start = Instant::now();
        if cortex_graph::falkordb_profile_enabled() {
            self.client.reset_falkordb_profile();
        }
        let root = normalize_root(path.as_ref());
        info!(
            path = %root.display(),
            force = force,
            branch = ?config.branch.as_deref(),
            "Starting index operation"
        );

        let repository_path = config
            .repository_path
            .clone()
            .unwrap_or_else(|| root.display().to_string());

        let branch = config.branch.clone();
        let commit_hash = config.commit_hash.clone();
        let mut phase_skip_guard_secs = 0.0;

        if config.skip_if_current
            && let (Some(br), Some(ch)) = (&branch, &commit_hash)
        {
            let sg = Instant::now();
            if is_branch_index_current(&self.client, &repository_path, br, ch).await? {
                phase_skip_guard_secs = sg.elapsed().as_secs_f64();
                let parse_completeness =
                    load_file_parse_records(&self.client, &repository_path, Some(br))
                        .await
                        .map(|records| {
                            merge_index_parse_completeness(
                                records,
                                Vec::new(),
                                Vec::new(),
                                Vec::<String>::new(),
                            )
                        })
                        .unwrap_or(ParseCompleteness::Unknown);
                return Ok(IndexReport {
                    scanned_files: 0,
                    indexed_files: 0,
                    skipped_files: 0,
                    ignored_file_count: 0,
                    resolved_calls: 0,
                    build_systems: vec![],
                    compile_commands_loaded: 0,
                    include_paths_count: 0,
                    parse_error_files: 0,
                    parse_error_nodes: 0,
                    duration_secs: start.elapsed().as_secs_f64(),
                    timed_out: false,
                    branch: Some(br.clone()),
                    commit_hash: Some(ch.clone()),
                    symbol_count: 0,
                    skipped_reason: Some("Branch index already current".to_string()),
                    mode: IndexRunMode::Skipped,
                    deleted_files: 0,
                    tombstoned_files: 0,
                    cache_hits: 0,
                    cache_misses: 0,
                    cache_metadata_hits: 0,
                    phase_parse_secs: 0.0,
                    phase_incremental_graph_secs: 0.0,
                    phase_node_write_secs: 0.0,
                    phase_preflight_secs: 0.0,
                    phase_parse_loop_wall_secs: 0.0,
                    phase_incremental_cleanup_secs: 0.0,
                    phase_branch_delete_secs: 0.0,
                    phase_deferred_node_write_secs: 0.0,
                    deferred_spill_read_secs: 0.0,
                    deferred_collect_secs: 0.0,
                    deferred_write_nodes_secs: 0.0,
                    deferred_spill_bytes: 0,
                    phase_call_targets_secs: 0.0,
                    call_targets_upserted: 0,
                    phase_edge_flush_secs: 0.0,
                    edges_flushed: 0,
                    edges_applied: 0,
                    edge_flush_bolt_executions: 0,
                    prototypes_linked: 0,
                    phase_resolve_call_targets_secs: 0.0,
                    phase_resolve_type_references_secs: 0.0,
                    phase_resolve_field_accesses_secs: 0.0,
                    phase_promotion_secs: 0.0,
                    phase_skip_guard_secs,
                    phase_unattributed_secs: (start.elapsed().as_secs_f64()
                        - phase_skip_guard_secs)
                        .max(0.0),
                    truncated: false,
                    max_files_cap: None,
                    freshness: cortex_core::IndexFreshness::Fresh,
                    parse_completeness,
                    edge_spill_read_secs: 0.0,
                    edge_spill_bolt_secs: 0.0,
                    edge_spill_bolt_by_rel_type: Vec::new(),
                    falkordb_profile: None,
                });
            }
            phase_skip_guard_secs = sg.elapsed().as_secs_f64();
        }

        let timeout_duration = if config.timeout_secs > 0 {
            Some(Duration::from_secs(config.timeout_secs))
        } else {
            None
        };

        let preflight_t0 = Instant::now();
        let detector = BuildDetector::new(&root);
        let project_config = detector.detect();

        let repository = Repository {
            path: repository_path.clone(),
            name: project_config.name.clone().unwrap_or_else(|| {
                root.file_name()
                    .and_then(|s| s.to_str())
                    .unwrap_or("repository")
                    .to_string()
            }),
            watched: false,
        };
        self.client.upsert_repository(&repository).await?;

        let mut change_plan = explicit_plan.unwrap_or_else(|| {
            if force {
                IndexChangePlan::full("forced full index")
            } else if !config.include_files.is_empty() {
                IndexChangePlan::incremental("explicit include file set")
            } else {
                IndexChangePlan::incremental("hash-cache incremental scan")
            }
        });

        let (files, ignored_file_count) = if !change_plan.changed_files.is_empty() {
            normalize_explicit_source_files(
                root.as_path(),
                &project_config,
                &change_plan.changed_files,
                &config.extra_exclude_patterns,
                config.global_cortexignore_path.as_deref(),
            )
        } else {
            collect_source_files_with_config(
                root.as_path(),
                &project_config,
                &config.include_files,
                &config.extra_exclude_patterns,
                config.global_cortexignore_path.as_deref(),
            )
        };
        let scanned_files = files.len();
        let (files, truncated_unreached): (Vec<PathBuf>, Vec<PathBuf>) =
            if config.max_files > 0 && files.len() > config.max_files {
                change_plan.truncated = true;
                change_plan.max_files_cap = Some(config.max_files);
                let mut iter = files.into_iter();
                let kept: Vec<_> = iter.by_ref().take(config.max_files).collect();
                (kept, iter.collect())
            } else {
                (files, Vec::new())
            };

        // Only infer deletions when discovery is a complete repo scan. Partial
        // sets (explicit changed_files, include_files, max_files truncation)
        // would otherwise treat every other cached path as deleted and wipe the graph.
        // Complete Full / force scans also infer: force rewrites existing files but
        // does not remove graph/cache entries for paths gone from the tree.
        let discovery_is_complete_repo_scan = change_plan.changed_files.is_empty()
            && config.include_files.is_empty()
            && !change_plan.truncated;
        let should_infer_deletions = discovery_is_complete_repo_scan
            && change_plan.deleted_files.is_empty()
            && (change_plan.mode == IndexRunMode::Incremental
                || change_plan.mode == IndexRunMode::Full
                || force);
        if should_infer_deletions {
            let discovered: HashSet<String> =
                files.iter().map(|p| p.display().to_string()).collect();
            match detect_hash_cache_deletions(
                self.cache.as_ref(),
                &repository_path,
                &branch,
                &discovered,
            ) {
                Ok(cache_deletions) if !cache_deletions.is_empty() => {
                    info!(
                        target: "cortex_indexer::metrics",
                        deleted_from_cache = cache_deletions.len(),
                        "hash-cache: detected files removed since last index"
                    );
                    change_plan.deleted_files = cache_deletions;
                }
                Ok(_) => {}
                Err(e) => {
                    warn!(
                        "hash-cache deletion scan failed ({e}); stale graph nodes may remain for removed files"
                    );
                }
            }
        }

        // Build compile command index for C/C++ files (canonical + resolved keys).
        let compile_cmd_index: Arc<HashMap<PathBuf, crate::build_detector::CompileCommand>> =
            Arc::new({
                let mut map = HashMap::new();
                for cmd in &project_config.compile_commands {
                    let resolved = cmd.resolved_file_path();
                    let canon = resolved.canonicalize().unwrap_or_else(|_| resolved.clone());
                    map.insert(canon, cmd.clone());
                    map.insert(resolved, cmd.clone());
                    map.insert(cmd.file.clone(), cmd.clone());
                }
                map
            });

        // Small repos: inline node writes beat spill + deferred replay (PERF-102).
        // Inline force+branch must delete the previous branch graph *before* parse — post-parse
        // delete would remove the nodes written during the loop.
        const INLINE_NODE_WRITE_FILE_THRESHOLD: usize = 96;
        let defer_node_writes = force
            && branch.is_some()
            && !config.wipe_branch_first
            && files.len() > INLINE_NODE_WRITE_FILE_THRESHOLD;
        let delete_branch_before_parse =
            force && branch.is_some() && (config.wipe_branch_first || !defer_node_writes);
        if defer_node_writes {
            info!(
                target: "cortex_indexer::metrics",
                "defer_node_writes enabled (force + branch): nodes spill to disk and replay after parse; \
                 prefer incremental-diff without --force, or --wipe-branch-first for inline writes"
            );
        } else if force && branch.is_some() && !config.wipe_branch_first {
            info!(
                target: "cortex_indexer::metrics",
                scanned_files = files.len(),
                threshold = INLINE_NODE_WRITE_FILE_THRESHOLD,
                "inline node writes (small force+branch repo; branch graph deleted before parse)"
            );
        }
        if delete_branch_before_parse {
            info!(
                target: "cortex_indexer::metrics",
                wipe_branch_first = config.wipe_branch_first,
                "deleting branch graph before parse"
            );
        }
        let processed = Arc::new(AtomicUsize::new(0));
        let timed_out = Arc::new(AtomicBool::new(false));
        let repo_id = format!("repo:{}", repository_path);
        let mut seen_dirs = HashSet::new();
        let mut edge_spill = EdgeSpill::new()?;
        let mut reach_acc = if config.index_reach_depth > 0 {
            Some(crate::reach::ReachAccumulator::default())
        } else {
            None
        };
        let mut clone_acc = if config.clone_detection_enabled {
            Some(crate::clones::CloneAccumulator::default())
        } else {
            None
        };
        let mut defer_spill = if defer_node_writes {
            Some(DeferredIndexedSpill::new()?)
        } else {
            None
        };
        let mut cache_pairs = Vec::<(String, String)>::new();
        let mut run_parse_records = Vec::<FileParseRecord>::new();
        let mut seen_parse_paths = HashSet::<String>::new();
        let mut indexed_file_count = 0usize;
        let mut skipped_files = 0usize;
        let mut symbol_count = 0usize;
        let mut deleted_files = 0usize;
        let mut tombstoned_files = 0usize;
        let parse_batch_size = config.indexer_parse_batch_size.max(1);
        let source_cap = config.graph_node_source_max_bytes;
        let write_chunk = effective_writer_batch(config);
        let phase_preflight_secs = preflight_t0.elapsed().as_secs_f64();

        info!(
            target: "cortex_indexer::metrics",
            phase = "discover",
            scanned_files = files.len(),
            elapsed_ms = start.elapsed().as_millis() as u64,
            "index phase"
        );
        rss_log("after_discover");

        let mut phase_parse = Duration::ZERO;
        let mut phase_incremental_graph = Duration::ZERO;
        let mut phase_node_write = Duration::ZERO;
        let mut phase_branch_delete_secs = 0.0;
        let mut branch_deleted_before_parse = false;

        if delete_branch_before_parse && let Some(br) = branch.as_deref() {
            let branch_del = Instant::now();
            let deleted = delete_branch_index(&self.client, &repository_path, br).await?;
            clear_branch_file_tombstones(&self.client, &repository_path, Some(br)).await?;
            deleted_files += deleted;
            phase_branch_delete_secs = branch_del.elapsed().as_secs_f64();
            branch_deleted_before_parse = true;
            info!(
                target: "cortex_indexer::metrics",
                phase = "branch_delete",
                when = "before_parse",
                elapsed_ms = (phase_branch_delete_secs * 1000.0) as u64,
                deleted_nodes = deleted,
                "index phase"
            );
        }

        let metadata_hits = Arc::new(AtomicUsize::new(0));
        let parse_error_files = Arc::new(AtomicUsize::new(0));
        let parse_error_nodes = Arc::new(AtomicUsize::new(0));
        let telemetry = Arc::new(
            crate::telemetry::TelemetryExtractors::load_from_repo(Path::new(&repository_path))
                .unwrap_or_else(|e| {
                    warn!(error = %e, "failed to load .cortex/span-extractors.toml");
                    crate::telemetry::TelemetryExtractors::default()
                }),
        );
        let parse_ctx = Arc::new(ParseBatchContext {
            cache: self.cache.clone(),
            parser_registry: self.parser_registry.clone(),
            compile_cmd_index: Arc::clone(&compile_cmd_index),
            force,
            branch: branch.clone(),
            commit_hash: commit_hash.clone(),
            repository_path: repository_path.clone(),
            parse_rayon_pool: self.parse_rayon_pool.clone(),
            metadata_hits: Arc::clone(&metadata_hits),
            parse_error_files: Arc::clone(&parse_error_files),
            parse_error_nodes: Arc::clone(&parse_error_nodes),
            index_start: start,
            timeout: timeout_duration,
            timed_out: Arc::clone(&timed_out),
            processed: Arc::clone(&processed),
            telemetry,
        });
        let files_arc = Arc::new(files);
        let include_index =
            crate::include_resolve::IncludeIndex::from_paths(files_arc.iter().cloned(), &root);
        // Project-wide -I from build detection
        let project_include_dirs: Vec<std::path::PathBuf> = {
            let detector = crate::build_detector::BuildDetector::new(&root);
            detector.detect().include_paths
        };
        let chunk_count = files_arc.len().div_ceil(parse_batch_size);
        let pipeline_on = config.indexer_parse_pipeline_depth > 0;

        let mut lookahead: Option<
            tokio::task::JoinHandle<
                std::result::Result<(Duration, Vec<Result<Option<IndexedFile>>>), String>,
            >,
        > = None;

        // Accumulate type/method nodes for cross-TU C++ MemberOf after all files parse.
        let mut member_of_nodes: Vec<CodeNode> = Vec::new();
        // Type nodes for dual-end IMPLEMENTS rewrite (Rust multi-file trait impls).
        let mut type_nodes_for_implements: Vec<CodeNode> = Vec::new();
        let mut pending_implements: Vec<CodeEdge> = Vec::new();
        // All callables for global prototype↔definition linking (cross-file).
        let mut all_callables: Vec<CodeNode> = Vec::new();
        let parse_loop_t0 = Instant::now();
        for i in 0..chunk_count {
            if timed_out.load(Ordering::Relaxed) {
                break;
            }

            let batch_start = i * parse_batch_size;
            let batch_end = ((i + 1) * parse_batch_size).min(files_arc.len());
            let batch_paths: Vec<PathBuf> = files_arc[batch_start..batch_end].to_vec();
            let batch_paths_for_tally = batch_paths.clone();

            let (d_parse, parsed) = if pipeline_on {
                if i == 0 {
                    parse_file_batch_timed(Arc::clone(&parse_ctx), batch_paths)?
                } else {
                    let h = lookahead.take().expect("parse lookahead join");
                    h.await
                        .map_err(|e| CortexError::Io(format!("parse batch join: {e}")))?
                        .map_err(CortexError::Io)?
                }
            } else {
                parse_file_batch_timed(Arc::clone(&parse_ctx), batch_paths)?
            };
            phase_parse += d_parse;

            if pipeline_on && i + 1 < chunk_count {
                let ctx2 = Arc::clone(&parse_ctx);
                let next_start = (i + 1) * parse_batch_size;
                let next_end = ((i + 2) * parse_batch_size).min(files_arc.len());
                let next_paths: Vec<PathBuf> = files_arc[next_start..next_end].to_vec();
                lookahead = Some(tokio::task::spawn_blocking(move || {
                    parse_file_batch_timed(ctx2, next_paths).map_err(|e| e.to_string())
                }));
            }

            let incremental_paths: Vec<String> = parsed
                .iter()
                .filter_map(|it| {
                    if let Ok(Some(f)) = it {
                        Some(f.path.clone())
                    } else {
                        None
                    }
                })
                .collect();
            let t_inc = Instant::now();
            if !incremental_paths.is_empty()
                && (change_plan.mode == IndexRunMode::Incremental || force)
            {
                self.client
                    .delete_file_nodes_batch(
                        &repository_path,
                        branch.as_deref(),
                        &incremental_paths,
                    )
                    .await?;
                self.client
                    .clear_file_tombstones_batch(
                        &repository_path,
                        branch.as_deref(),
                        &incremental_paths,
                    )
                    .await?;
            }
            phase_incremental_graph += t_inc.elapsed();

            let mut batch_nodes = Vec::new();
            for (batch_path, item) in batch_paths_for_tally.iter().zip(parsed) {
                match item {
                    Ok(Some(mut file)) => {
                        indexed_file_count += 1;
                        seen_parse_paths.insert(file.path.clone());
                        run_parse_records.push(file_parse_record(
                            Path::new(&file.path),
                            file.language,
                            file.parse_has_error,
                        ));
                        // Resolve C/C++ includes and Rust mods before spilling edges
                        let file_path = std::path::PathBuf::from(&file.path);
                        let mut extra_inc = project_include_dirs.clone();
                        if let Some(cmd) =
                            lookup_compile_command(compile_cmd_index.as_ref(), &file_path)
                        {
                            extra_inc.extend(cmd.resolved_include_paths());
                        }
                        let _ = crate::include_resolve::resolve_imports_on_file(
                            &mut file,
                            &include_index,
                            &extra_inc,
                        );
                        let _ = crate::mod_resolve::resolve_rust_mods_on_file(&mut file, &root);
                        // Unify parser absolute `file:…` edge ends with root-relative File shells
                        let _ = crate::include_resolve::rewrite_file_endpoint_ids(&mut file, &root);
                        // C/C++: root-relative entity paths/ids so clang + tree-sitter share canonical_id
                        if matches!(file.language, Language::C | Language::Cpp) {
                            let _ =
                                crate::include_resolve::normalize_entity_paths(&mut file, &root);
                        }
                        stamp_signatures_on_file(&mut file);
                        // Per-file link first (same-TU duals); global pass after loop.
                        let _ =
                            crate::prototype_link::link_prototypes_to_definitions(&mut file.nodes);
                        for n in &file.nodes {
                            if matches!(n.kind, EntityKind::Class | EntityKind::Struct)
                                || (matches!(n.kind, EntityKind::Method | EntityKind::Function)
                                    && n.properties.contains_key("parent_type"))
                            {
                                member_of_nodes.push(n.clone());
                            }
                            if matches!(
                                n.kind,
                                EntityKind::Class
                                    | EntityKind::Struct
                                    | EntityKind::Trait
                                    | EntityKind::Enum
                                    | EntityKind::TypeAlias
                                    | EntityKind::Interface
                            ) {
                                type_nodes_for_implements.push(n.clone());
                            }
                            if matches!(n.kind, EntityKind::Function | EntityKind::Method) {
                                all_callables.push(n.clone());
                            }
                        }
                        // Buffer IMPLEMENTS for dual-end CallTarget rewrite after all types known
                        let mut keep_edges = Vec::with_capacity(file.edges.len());
                        for e in file.edges.drain(..) {
                            if e.kind == EdgeKind::Implements {
                                pending_implements.push(e);
                            } else {
                                keep_edges.push(e);
                            }
                        }
                        file.edges = keep_edges;
                        symbol_count += file.nodes.len();
                        if let Some(acc) = clone_acc.as_mut() {
                            acc.push_file(&file);
                        }
                        cache_pairs.push((file.path.clone(), file.content_hash.clone()));
                        if defer_node_writes {
                            spill_file_edges(
                                &root,
                                &repo_id,
                                &mut seen_dirs,
                                &mut edge_spill,
                                reach_acc.as_mut(),
                                &mut file,
                            )?;
                            defer_spill
                                .as_mut()
                                .expect("defer spill when forced branch index")
                                .push(&file)?;
                            continue;
                        }

                        append_indexed_file_graph(
                            &root,
                            &repo_id,
                            &branch,
                            &repository_path,
                            &mut seen_dirs,
                            &mut batch_nodes,
                            &mut edge_spill,
                            reach_acc.as_mut(),
                            source_cap,
                            &mut file,
                        )?;
                    }
                    Ok(None) => {
                        skipped_files += 1;
                        seen_parse_paths.insert(batch_path.display().to_string());
                        run_parse_records.push(cache_hit_parse_record(batch_path));
                    }
                    Err(e) => {
                        eprintln!("Warning: Failed to parse file: {}", e);
                        skipped_files += 1;
                        seen_parse_paths.insert(batch_path.display().to_string());
                        if matches!(e, CortexError::Timeout(_)) {
                            run_parse_records.push(unreached_parse_record(batch_path));
                        } else {
                            run_parse_records.push(error_parse_record(batch_path));
                        }
                    }
                }
            }

            let t_write = Instant::now();
            if !batch_nodes.is_empty() {
                self.writer.write_nodes(&batch_nodes).await?;
            }
            phase_node_write += t_write.elapsed();
        }
        let phase_parse_loop_wall_secs = parse_loop_t0.elapsed().as_secs_f64();

        // Global prototype↔definition link (header + .c/.cpp across files).
        // On the inline path, re-upsert immediately so `canonical_id` lands as bulk props.
        // On the deferred spill path, nodes are wiped by branch delete before replay — hold
        // linked callables and re-upsert *after* `replay_deferred_node_spill` instead.
        let prototypes_linked =
            crate::prototype_link::link_prototypes_to_definitions(&mut all_callables);
        let linked_callables: Vec<CodeNode> = all_callables
            .into_iter()
            .filter(|n| n.properties.contains_key("canonical_id"))
            .collect();
        if !linked_callables.is_empty() && !defer_node_writes {
            self.writer.write_nodes(&linked_callables).await?;
            info!(
                target: "cortex_indexer::metrics",
                phase = "prototype_link",
                linked = prototypes_linked,
                upserted = linked_callables.len(),
                "cross-file prototype→definition canonical_id"
            );
        }

        // Cross-TU MemberOf for C++ out-of-line methods (class in .h, body in .cpp).
        // Incremental reindex of a lone .cpp does not re-parse the header — hydrate
        // Class/Struct by parent_type name from the existing graph when missing in-batch.
        let missing_parents = crate::member_of_resolve::missing_parent_type_names(&member_of_nodes);
        if !missing_parents.is_empty() {
            match self
                .client
                .load_class_struct_by_names(&repository_path, branch.as_deref(), &missing_parents)
                .await
            {
                Ok(hydrated) if !hydrated.is_empty() => {
                    info!(
                        target: "cortex_indexer::metrics",
                        phase = "member_of_hydrate",
                        names = missing_parents.len(),
                        hydrated = hydrated.len(),
                        "hydrated Class/Struct from graph for cross-TU MemberOf"
                    );
                    member_of_nodes.extend(hydrated);
                }
                Ok(_) => {}
                Err(e) => {
                    tracing::warn!(
                        error = %e,
                        "member_of hydrate failed; cross-TU MemberOf may be incomplete"
                    );
                }
            }
        }
        let cross_tu_edges =
            crate::member_of_resolve::resolve_cross_file_member_of(&member_of_nodes);
        for edge in &cross_tu_edges {
            edge_spill.push(edge)?;
        }
        if !cross_tu_edges.is_empty() {
            info!(
                target: "cortex_indexer::metrics",
                phase = "cross_tu_member_of",
                count = cross_tu_edges.len(),
                "MemberOf edges for parent_type methods"
            );
        }

        // Dual-end IMPLEMENTS rewrite (Rust multi-file trait impls with CallTarget shells)
        let implements_rewritten = crate::implements_resolve::resolve_implements_calltargets(
            &type_nodes_for_implements,
            &mut pending_implements,
        );
        for edge in &pending_implements {
            edge_spill.push(edge)?;
        }
        if !pending_implements.is_empty() {
            info!(
                target: "cortex_indexer::metrics",
                phase = "implements_resolve",
                total = pending_implements.len(),
                rewritten = implements_rewritten,
                "IMPLEMENTS CallTarget endpoints rewritten onto unique types"
            );
        }

        info!(
            target: "cortex_indexer::metrics",
            phase = "parse",
            elapsed_ms = phase_parse.as_millis() as u64,
            parse_pipeline = pipeline_on,
            incremental_graph_ms = phase_incremental_graph.as_millis() as u64,
            node_write_ms = phase_node_write.as_millis() as u64,
            "index phase"
        );
        rss_log("after_parse");

        let timed_out = timed_out.load(Ordering::Relaxed);
        change_plan.cache_hits = skipped_files;
        change_plan.cache_misses = indexed_file_count;

        let mut phase_incremental_cleanup_secs = 0.0;

        // Apply explicit or inferred deletions on any complete-scan path (Incremental,
        // Full, or force). Partial plans only reach here with explicit deleted_files.
        if !timed_out && !change_plan.deleted_files.is_empty() {
            let t_ic = Instant::now();
            let del_paths: Vec<String> = change_plan
                .deleted_files
                .iter()
                .map(|p| p.display().to_string())
                .collect();
            deleted_files += self
                .client
                .delete_file_nodes_batch(&repository_path, branch.as_deref(), &del_paths)
                .await?;
            for path_text in &del_paths {
                upsert_file_tombstone(
                    &self.client,
                    &repository_path,
                    branch.as_deref(),
                    path_text,
                    commit_hash.as_deref(),
                    "deleted",
                )
                .await?;
                tombstoned_files += 1;
            }
            if let Some(hook) = &config.deleted_paths_hook {
                let evicted = hook
                    .on_deleted_paths(&repository_path, branch.as_deref(), &del_paths)
                    .await?;
                if evicted > 0 {
                    info!(
                        target: "cortex_indexer::metrics",
                        evicted_vector_chunks = evicted,
                        deleted_paths = del_paths.len(),
                        "evicted vector chunks for deleted paths"
                    );
                }
            }
            phase_incremental_cleanup_secs = t_ic.elapsed().as_secs_f64();
        }
        if defer_node_writes
            && !timed_out
            && !branch_deleted_before_parse
            && let Some(br) = branch.as_deref()
        {
            // Deferred force+branch rebuild: delete the previous branch graph only after
            // parsing completes, so a timeout cannot erase a healthy existing index.
            let branch_del = Instant::now();
            let deleted = delete_branch_index(&self.client, &repository_path, br).await?;
            clear_branch_file_tombstones(&self.client, &repository_path, Some(br)).await?;
            deleted_files += deleted;
            phase_branch_delete_secs = branch_del.elapsed().as_secs_f64();
            info!(
                target: "cortex_indexer::metrics",
                phase = "branch_delete",
                elapsed_ms = (phase_branch_delete_secs * 1000.0) as u64,
                deleted_nodes = deleted,
                "index phase"
            );
            info!(
                repository_path = %repository_path,
                branch = br,
                deleted_nodes = deleted,
                "Deleted previous branch graph before forced reindex"
            );
        }

        let mut phase_deferred_node_write_secs = 0.0;
        let mut deferred_spill_read_secs = 0.0;
        let mut deferred_collect_secs = 0.0;
        let mut deferred_write_nodes_secs = 0.0;
        let mut deferred_spill_bytes = 0u64;
        if defer_node_writes {
            let t_def = Instant::now();
            if let Some(ds) = defer_spill.take() {
                deferred_spill_bytes = ds.spill_bytes();
                let (read_secs, collect_secs, write_secs) = replay_deferred_node_spill(
                    &self.writer,
                    ds,
                    &root,
                    &branch,
                    &repository_path,
                    &mut seen_dirs,
                    source_cap,
                    write_chunk,
                    config.falkordb_write_pool_size,
                )
                .await?;
                deferred_spill_read_secs = read_secs;
                deferred_collect_secs = collect_secs;
                deferred_write_nodes_secs = write_secs;
            }
            // Spill was written before global prototype link; re-upsert linked callables so
            // force+deferred rebuilds keep cross-TU canonical_id (not only per-file stamps).
            if !timed_out && !linked_callables.is_empty() {
                self.writer.write_nodes(&linked_callables).await?;
                info!(
                    target: "cortex_indexer::metrics",
                    phase = "prototype_link_deferred",
                    linked = prototypes_linked,
                    upserted = linked_callables.len(),
                    "cross-file prototype→definition canonical_id after deferred replay"
                );
            }
            phase_deferred_node_write_secs = t_def.elapsed().as_secs_f64();
        }

        rss_log("after_nodes");

        let mut call_targets_upserted = 0usize;
        let mut phase_call_targets_secs = 0.0;
        let mut edges_written = 0u64;
        let mut edges_applied = 0u64;
        let mut edge_flush_bolt_executions = 0u64;
        let mut phase_edge_flush_secs = 0.0;
        let mut edge_spill_read_secs = 0.0;
        let mut edge_spill_bolt_secs = 0.0;
        let mut edge_spill_bolt_by_rel_type: Vec<EdgeSpillRelTypeTiming> = Vec::new();
        let mut resolved_calls = 0usize;
        let mut phase_resolve_call_targets_secs = 0.0;
        let mut phase_resolve_type_references_secs = 0.0;
        let mut phase_resolve_field_accesses_secs = 0.0;

        // Timed-out runs already wrote a partial node set; do not materialize
        // incomplete reach/clones/edges or promote resolution against that subset.
        if timed_out {
            warn!(
                "Indexing timed out — skipping reach/clones/edge materialization and call resolve for {}",
                repository_path
            );
        } else {
            if let Some(acc) = reach_acc.as_ref() {
                let reach_index = crate::reach::compute_reach_index(
                    acc,
                    config.index_reach_depth,
                    config.index_reach_max_ids,
                );
                crate::reach::write_reach_to_graph(&self.client, &reach_index, write_chunk).await?;
                info!(
                    target: "cortex_indexer::metrics",
                    phase = "reach_index",
                    symbols = reach_index.entries.len(),
                    depth = config.index_reach_depth,
                    "reach index written"
                );
            }

            if let Some(acc) = clone_acc.as_ref() {
                let pairs = crate::clones::compute_clone_pairs(acc);
                // Always replace SIMILAR_TO when clone detection runs (including incremental).
                crate::clones::write_clone_edges_to_graph(
                    &self.client,
                    &repository_path,
                    &pairs,
                    write_chunk,
                    true,
                )
                .await?;
                info!(
                    target: "cortex_indexer::metrics",
                    phase = "clone_index",
                    pairs = pairs.len(),
                    bodies = acc.bodies().len(),
                    "clone edges written"
                );
            }

            // Module placeholders for IMPORTS edges: edge UNWIND MATCHes both endpoints, so
            // missing Module nodes silently drop every import relationship.
            let module_targets = edge_spill.take_module_target_pairs();
            if !module_targets.is_empty() {
                let mut module_nodes = Vec::with_capacity(module_targets.len());
                for (id, name) in &module_targets {
                    module_nodes.push(CodeNode {
                        id: id.clone(),
                        kind: EntityKind::Module,
                        name: name.clone(),
                        path: None,
                        line_number: None,
                        lang: None,
                        source: None,
                        docstring: None,
                        properties: HashMap::new(),
                    });
                }
                self.writer.write_nodes(&module_nodes).await?;
                info!(
                    target: "cortex_indexer::metrics",
                    phase = "module_targets",
                    count = module_targets.len(),
                    "upserted Module placeholders for IMPORTS edges"
                );
            }

            let call_targets = edge_spill.take_call_target_pairs();
            call_targets_upserted = call_targets.len();
            let ct_phase = Instant::now();
            self.client
                .bulk_upsert_call_targets(
                    &call_targets,
                    Some(repository_path.as_str()),
                    branch.as_deref(),
                )
                .await?;
            phase_call_targets_secs = ct_phase.elapsed().as_secs_f64();
            info!(
                target: "cortex_indexer::metrics",
                phase = "call_targets",
                count = call_targets.len(),
                elapsed_ms = ct_phase.elapsed().as_millis() as u64,
                "index phase"
            );

            let edge_flush_t0 = Instant::now();
            let profile_edges = index_profile_enabled();
            let mut edge_bolt_profile = if profile_edges {
                Some(cortex_graph::EdgeWriteProfile::default())
            } else {
                None
            };
            let (attempted, applied, bolt_execs, edge_flush_detail) = edge_spill
                .stream_to_writer(&self.writer, write_chunk, edge_bolt_profile.as_mut())
                .await?;
            edges_written = attempted;
            edges_applied = applied;
            edge_flush_bolt_executions = bolt_execs;
            phase_edge_flush_secs = edge_flush_t0.elapsed().as_secs_f64();
            if edges_written > 0 && edges_applied < edges_written {
                let skipped = edges_written - edges_applied;
                let ratio = edges_applied as f64 / edges_written as f64;
                if ratio < 0.99 {
                    tracing::warn!(
                        attempted = edges_written,
                        applied = edges_applied,
                        skipped,
                        ratio,
                        "edge flush applied/attempted below 0.99 — missing endpoints?"
                    );
                }
            }
            if let Some(detail) = edge_flush_detail {
                let mut by_rel = edge_bolt_profile
                    .map(|p| {
                        let mut rows: Vec<EdgeSpillRelTypeTiming> = p
                            .by_rel
                            .into_iter()
                            .map(|(rel_type, stats)| EdgeSpillRelTypeTiming {
                                rel_type,
                                bolt_executions: stats.bolt_executions,
                                seconds: stats.elapsed.as_secs_f64(),
                            })
                            .collect();
                        rows.sort_by(|a, b| {
                            b.seconds
                                .partial_cmp(&a.seconds)
                                .unwrap_or(std::cmp::Ordering::Equal)
                        });
                        rows
                    })
                    .unwrap_or_default();
                if by_rel.is_empty() {
                    by_rel = Vec::new();
                }
                edge_spill_read_secs = detail.read_secs;
                edge_spill_bolt_secs = detail.bolt_secs;
                edge_spill_bolt_by_rel_type = by_rel;
            }
            debug!(
                target: "cortex_indexer::metrics",
                phase = "write_edges",
                edges = edges_written,
                bolt_executions = edge_flush_bolt_executions,
                "edge spill flush complete"
            );
            rss_log("after_edges");

            let touched_ct: Vec<String> = call_targets.iter().map(|(id, _)| id.clone()).collect();
            let r1 = Instant::now();
            resolved_calls = match self
                .client
                .resolve_call_targets(&repository_path, branch.as_deref(), &touched_ct)
                .await
            {
                Ok(result) => {
                    // Residual CallTargets are normal (stdlib, ambiguous overloads, macros).
                    // Only warn when resolution made no progress despite open CallTargets.
                    if result.resolved == 0 && (result.ambiguous > 0 || result.unresolved > 0) {
                        tracing::warn!(
                            target: "cortex_indexer::metrics",
                            resolved = result.resolved,
                            ambiguous = result.ambiguous,
                            unresolved = result.unresolved,
                            "resolve_call_targets left all CallTargets unmerged"
                        );
                    } else if result.ambiguous > 0 || result.unresolved > 0 {
                        tracing::info!(
                            target: "cortex_indexer::metrics",
                            resolved = result.resolved,
                            ambiguous = result.ambiguous,
                            unresolved = result.unresolved,
                            "resolve_call_targets complete with residual CallTargets (external/ambiguous)"
                        );
                    }
                    result.resolved
                }
                Err(e) => {
                    tracing::warn!(
                        target: "cortex_indexer::metrics",
                        error = %e,
                        "resolve_call_targets failed; continuing with resolved_calls=0"
                    );
                    0
                }
            };
            phase_resolve_call_targets_secs = r1.elapsed().as_secs_f64();
            info!(
                target: "cortex_indexer::metrics",
                phase = "resolve_call_targets",
                elapsed_ms = r1.elapsed().as_millis() as u64,
                resolved_calls,
                "index phase"
            );
            let type_resolve = async {
                let t = Instant::now();
                let n = match self
                    .client
                    .resolve_type_references(&repository_path, branch.as_deref())
                    .await
                {
                    Ok(n) => n,
                    Err(e) => {
                        tracing::warn!(
                            target: "cortex_indexer::metrics",
                            error = %e,
                            "resolve_type_references failed"
                        );
                        0
                    }
                };
                (t.elapsed(), n)
            };
            let field_resolve = async {
                let t = Instant::now();
                let n = match self
                    .client
                    .resolve_field_accesses(&repository_path, branch.as_deref())
                    .await
                {
                    Ok(n) => n,
                    Err(e) => {
                        tracing::warn!(
                            target: "cortex_indexer::metrics",
                            error = %e,
                            "resolve_field_accesses failed"
                        );
                        0
                    }
                };
                (t.elapsed(), n)
            };
            let ((type_elapsed, _resolved_type_refs), (field_elapsed, _resolved_field_accesses)) =
                tokio::join!(type_resolve, field_resolve);
            phase_resolve_type_references_secs = type_elapsed.as_secs_f64();
            phase_resolve_field_accesses_secs = field_elapsed.as_secs_f64();
            info!(
                target: "cortex_indexer::metrics",
                phase = "resolve_type_references",
                elapsed_ms = type_elapsed.as_millis() as u64,
                "index phase"
            );
            info!(
                target: "cortex_indexer::metrics",
                phase = "resolve_field_accesses",
                elapsed_ms = field_elapsed.as_millis() as u64,
                "index phase"
            );
            // Cross-file INHERITS/IMPLEMENTS that still point at CallTarget placeholders
            match self
                .client
                .resolve_inherit_implements(&repository_path, branch.as_deref())
                .await
            {
                Ok(n) if n > 0 => {
                    info!(
                        target: "cortex_indexer::metrics",
                        phase = "resolve_inherit_implements",
                        resolved = n,
                        "INHERITS/IMPLEMENTS CallTargets rewritten to unique types"
                    );
                }
                Ok(_) => {}
                Err(e) => {
                    tracing::warn!(
                        target: "cortex_indexer::metrics",
                        error = %e,
                        "resolve_inherit_implements failed"
                    );
                }
            }
            rss_log("after_resolve");
        }

        let build_systems: Vec<String> = project_config
            .build_systems
            .iter()
            .map(|b| b.to_string())
            .collect();

        // Whole-index completeness: graph File nodes overlaid with this run.
        // Unreached selected files join the denominator only if they are not
        // already indexed, so timeout/truncation cannot inflate the ratio.
        let mut leftover_unreached: Vec<FileParseRecord> = files_arc
            .iter()
            .filter(|path| !seen_parse_paths.contains(&path.display().to_string()))
            .map(|path| unreached_parse_record(path))
            .collect();
        leftover_unreached.extend(
            truncated_unreached
                .iter()
                .map(|path| unreached_parse_record(path)),
        );
        let deleted_paths: Vec<String> = change_plan
            .deleted_files
            .iter()
            .map(|path| path.display().to_string())
            .collect();
        let graph_records = match load_file_parse_records(
            &self.client,
            &repository_path,
            branch.as_deref(),
        )
        .await
        {
            Ok(records) => records,
            Err(e) => {
                warn!(error = %e, "failed to load file parse records for completeness");
                Vec::new()
            }
        };
        let parse_completeness = merge_index_parse_completeness(
            graph_records,
            run_parse_records,
            leftover_unreached,
            deleted_paths,
        );

        // Only promote to "current" if the run completed without timeout.
        // A timed-out run is partial; recording it as current would cause
        // future runs to skip re-indexing, leaving the graph stale.
        let promo_t0 = Instant::now();
        if !timed_out {
            if let (Some(br), Some(ch)) = (&branch, &commit_hash) {
                let mut record = BranchIndexRecord::new(
                    &repository_path,
                    br,
                    ch,
                    indexed_file_count,
                    symbol_count,
                    start.elapsed().as_millis() as u64,
                );
                // Watermark must cover the full branch cache, not only files reparsed
                // this run — otherwise incremental promotions under-report scope.
                let watermark_pairs = merge_branch_cache_path_hashes(
                    self.cache.as_ref(),
                    &repository_path,
                    &branch,
                    &cache_pairs,
                    &change_plan.deleted_files,
                )?;
                record.file_hash_watermark = Some(file_hash_watermark_for_run(
                    &watermark_pairs,
                    &change_plan.deleted_files,
                ));
                record.worktree_hash = Some(worktree_hash_from_plan(&change_plan, ch));
                record.parse_completeness = parse_completeness.clone();
                create_branch_index(&self.client, &record).await?;
            }

            write_cache_entry_pairs(
                self.cache.as_ref(),
                &cache_pairs,
                &repository_path,
                &branch,
                &commit_hash,
            )?;
            write_deleted_cache_entries(
                self.cache.as_ref(),
                &change_plan.deleted_files,
                &repository_path,
                &branch,
                &commit_hash,
            )?;
        } else {
            warn!(
                "Indexing timed out — skipping cache promotion and marking branch index stale for {}",
                repository_path
            );
            if let Some(br) = branch.as_deref() {
                mark_branch_index_stale(&self.client, &repository_path, br).await?;
            }
        }
        let phase_promotion_secs = promo_t0.elapsed().as_secs_f64();

        let duration_secs = start.elapsed().as_secs_f64();
        let accounted_phases = phase_skip_guard_secs
            + phase_preflight_secs
            + phase_parse_loop_wall_secs
            + phase_incremental_cleanup_secs
            + phase_branch_delete_secs
            + phase_deferred_node_write_secs
            + phase_call_targets_secs
            + phase_edge_flush_secs
            + phase_resolve_call_targets_secs
            + phase_resolve_type_references_secs
            + phase_resolve_field_accesses_secs
            + phase_promotion_secs;
        let phase_unattributed_secs = (duration_secs - accounted_phases).max(0.0);

        let falkordb_profile = if cortex_graph::falkordb_profile_enabled() {
            self.client.falkordb_profile_snapshot(true)
        } else {
            None
        };

        Ok(IndexReport {
            scanned_files,
            indexed_files: indexed_file_count,
            skipped_files,
            ignored_file_count,
            resolved_calls,
            build_systems,
            compile_commands_loaded: project_config.compile_commands.len(),
            include_paths_count: project_config.include_paths.len(),
            parse_error_files: parse_error_files.load(Ordering::Relaxed),
            parse_error_nodes: parse_error_nodes.load(Ordering::Relaxed),
            duration_secs,
            timed_out,
            branch,
            commit_hash,
            symbol_count,
            skipped_reason: None,
            mode: change_plan.mode,
            deleted_files,
            tombstoned_files,
            cache_hits: change_plan.cache_hits,
            cache_misses: change_plan.cache_misses,
            cache_metadata_hits: metadata_hits.load(Ordering::Relaxed),
            phase_parse_secs: phase_parse.as_secs_f64(),
            phase_incremental_graph_secs: phase_incremental_graph.as_secs_f64(),
            phase_node_write_secs: phase_node_write.as_secs_f64(),
            phase_preflight_secs,
            phase_parse_loop_wall_secs,
            phase_incremental_cleanup_secs,
            phase_branch_delete_secs,
            phase_deferred_node_write_secs,
            deferred_spill_read_secs,
            deferred_collect_secs,
            deferred_write_nodes_secs,
            deferred_spill_bytes,
            phase_call_targets_secs,
            call_targets_upserted,
            phase_edge_flush_secs,
            edges_flushed: edges_written,
            edges_applied,
            edge_flush_bolt_executions,
            prototypes_linked,
            phase_resolve_call_targets_secs,
            phase_resolve_type_references_secs,
            phase_resolve_field_accesses_secs,
            phase_promotion_secs,
            phase_skip_guard_secs,
            phase_unattributed_secs,
            truncated: change_plan.truncated,
            max_files_cap: change_plan.max_files_cap,
            freshness: if timed_out {
                cortex_core::IndexFreshness::Partial
            } else {
                cortex_core::IndexFreshness::Fresh
            },
            parse_completeness,
            edge_spill_read_secs,
            edge_spill_bolt_secs,
            edge_spill_bolt_by_rel_type,
            falkordb_profile,
        })
    }

    #[allow(dead_code)]
    fn update_cache_entries(
        &self,
        files: &[IndexedFile],
        repository_path: &str,
        branch: &Option<String>,
        commit_hash: &Option<String>,
    ) -> Result<()> {
        write_cache_entries(
            self.cache.as_ref(),
            files,
            repository_path,
            branch,
            commit_hash,
        )
    }

    /// Get current indexing progress
    pub fn get_progress(&self, processed: usize, total: usize) -> IndexProgress {
        let percent = if total > 0 {
            (processed as f64 / total as f64) * 100.0
        } else {
            0.0
        };

        IndexProgress {
            phase: IndexPhase::Parsing,
            files_processed: processed,
            total_files: total,
            percent,
        }
    }
}

fn cache_key_for_path(path: &Path, repository_path: &str, branch: &Option<String>) -> String {
    let path_key = path.display();
    if let Some(branch) = branch {
        format!("{repository_path}::{branch}::{path_key}")
    } else {
        format!("{repository_path}::{path_key}")
    }
}

fn hash_cache_key_prefix(repository_path: &str, branch: &Option<String>) -> String {
    if let Some(branch) = branch {
        format!("{repository_path}::{branch}::")
    } else {
        format!("{repository_path}::")
    }
}

/// Paths present in the sled hash cache as indexed but absent from the current discovery set.
fn detect_hash_cache_deletions(
    cache: &sled::Db,
    repository_path: &str,
    branch: &Option<String>,
    discovered_paths: &HashSet<String>,
) -> Result<Vec<PathBuf>> {
    use crate::incremental::FileIndexStatus;

    let prefix = hash_cache_key_prefix(repository_path, branch);
    let mut deleted = Vec::new();
    for item in cache.scan_prefix(prefix.as_bytes()) {
        let (key, value) = item.map_err(|e| CortexError::Io(e.to_string()))?;
        let key_str = String::from_utf8_lossy(&key);
        let Some(path_str) = key_str.strip_prefix(&prefix) else {
            continue;
        };
        if discovered_paths.contains(path_str) {
            continue;
        }
        if let Ok(state) = serde_json::from_slice::<crate::incremental::FileIndexState>(&value)
            && state.status == FileIndexStatus::Deleted
        {
            continue;
        }
        deleted.push(PathBuf::from(path_str));
    }
    Ok(deleted)
}

/// Build complete path→hash pairs for BranchIndex watermark: all non-deleted sled
/// entries for the branch, overlaid with hashes from this run, minus deleted paths.
fn merge_branch_cache_path_hashes(
    cache: &sled::Db,
    repository_path: &str,
    branch: &Option<String>,
    run_pairs: &[(String, String)],
    deleted: &[PathBuf],
) -> Result<Vec<(String, String)>> {
    use crate::incremental::FileIndexStatus;
    use std::collections::HashMap;

    let prefix = hash_cache_key_prefix(repository_path, branch);
    let mut map: HashMap<String, String> = HashMap::new();
    for item in cache.scan_prefix(prefix.as_bytes()) {
        let (key, value) = item.map_err(|e| CortexError::Io(e.to_string()))?;
        let key_str = String::from_utf8_lossy(&key);
        let Some(path_str) = key_str.strip_prefix(&prefix) else {
            continue;
        };
        if let Ok(state) = serde_json::from_slice::<crate::incremental::FileIndexState>(&value) {
            if state.status == FileIndexStatus::Deleted {
                continue;
            }
            if !state.content_hash.is_empty() {
                map.insert(path_str.to_string(), state.content_hash);
            }
        } else if let Ok(hash) = serde_json::from_slice::<String>(&value) {
            // Legacy raw-hash sled entries.
            map.insert(path_str.to_string(), hash);
        }
    }
    for (path, hash) in run_pairs {
        map.insert(path.clone(), hash.clone());
    }
    for path in deleted {
        map.remove(&path.display().to_string());
    }
    Ok(map.into_iter().collect())
}

async fn clear_branch_file_tombstones(
    client: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<()> {
    let branch_value = branch.unwrap_or("");
    let cypher = r#"
        MATCH (t:FileTombstone {repository_path: $repository_path, branch: $branch})
        DELETE t
        "#;
    let params = vec![
        ("repository_path", repository_path.to_string()),
        ("branch", branch_value.to_string()),
    ];
    client.query_with_params(cypher, params).await?;
    Ok(())
}

fn effective_writer_batch(config: &IndexConfig) -> usize {
    let b = config.batch_size.max(1);
    match config.falkordb_unwind_batch_max {
        Some(m) if m > 0 => b.min(m),
        _ => b,
    }
}

/// Best-effort RSS sample (Linux `/proc/self/statm`); no-op on other platforms.
fn rss_log(label: &'static str) {
    #[cfg(target_os = "linux")]
    {
        if let Ok(contents) = std::fs::read_to_string("/proc/self/statm") {
            let mut parts = contents.split_whitespace();
            if let (Some(size), Some(rss)) = (parts.next(), parts.next()) {
                if let (Ok(size), Ok(rss)) = (size.parse::<u64>(), rss.parse::<u64>()) {
                    let page = 4096u64;
                    info!(
                        target: "cortex_indexer::metrics",
                        phase = "rss",
                        label,
                        size_kb = size.saturating_mul(page) / 1024,
                        rss_kb = rss.saturating_mul(page) / 1024,
                        "memory sample"
                    );
                }
            }
        }
    }
    #[cfg(not(target_os = "linux"))]
    {
        let _ = label;
    }
}

fn apply_source_cap(nodes: &mut [CodeNode], max_bytes: Option<usize>) {
    let Some(max) = max_bytes.filter(|&m| m > 0) else {
        return;
    };
    for node in nodes.iter_mut() {
        if let Some(ref mut src) = node.source
            && src.len() > max
        {
            let mut end = max;
            while end > 0 && !src.is_char_boundary(end) {
                end -= 1;
            }
            src.truncate(end);
        }
    }
}

/// Replay deferred spill: returns `(read_secs, collect_secs, write_secs)`.
async fn replay_deferred_node_spill(
    writer: &cortex_graph::NodeWriter,
    spill: crate::edge_spill::DeferredIndexedSpill,
    root: &Path,
    branch: &Option<String>,
    repository_path: &str,
    seen_dirs: &mut HashSet<String>,
    source_cap: Option<usize>,
    write_chunk: usize,
    write_parallel: usize,
) -> Result<(f64, f64, f64)> {
    use std::io::BufRead;

    let reader = spill.into_buffered_reader()?;
    let flush_at = write_chunk.max(1);
    let mut pending: Vec<CodeNode> = Vec::new();
    let mut read_time = Duration::ZERO;
    let mut collect_time = Duration::ZERO;
    let mut write_time = Duration::ZERO;

    for line in reader.lines() {
        let t_read = Instant::now();
        let line = line.map_err(|e| CortexError::Io(e.to_string()))?;
        if line.is_empty() {
            continue;
        }
        let mut record = crate::edge_spill::parse_deferred_spill_line(&line)?;
        read_time += t_read.elapsed();

        let t_collect = Instant::now();
        let mut batch_nodes = Vec::new();
        replay_deferred_file_nodes(
            root,
            branch,
            repository_path,
            seen_dirs,
            &mut batch_nodes,
            source_cap,
            &mut record,
        )?;
        collect_time += t_collect.elapsed();

        pending.append(&mut batch_nodes);
        if pending.len() >= flush_at {
            let t_write = Instant::now();
            writer
                .write_nodes_concurrent(&pending, write_parallel)
                .await?;
            write_time += t_write.elapsed();
            pending.clear();
        }
    }
    if !pending.is_empty() {
        let t_write = Instant::now();
        writer
            .write_nodes_concurrent(&pending, write_parallel)
            .await?;
        write_time += t_write.elapsed();
    }

    Ok((
        read_time.as_secs_f64(),
        collect_time.as_secs_f64(),
        write_time.as_secs_f64(),
    ))
}

/// Fast replay: reuse parsed symbol nodes from spill; only add File/Directory shells.
fn replay_deferred_file_nodes(
    root: &Path,
    branch: &Option<String>,
    repository_path: &str,
    seen_dirs: &mut HashSet<String>,
    nodes: &mut Vec<CodeNode>,
    source_cap: Option<usize>,
    record: &mut crate::edge_spill::DeferredFileRecord,
) -> Result<()> {
    append_file_and_directory_nodes(root, branch, repository_path, seen_dirs, nodes, record)?;
    let branch_props = build_branch_properties(branch, repository_path);
    let mut file_nodes = record.nodes()?;
    for node in &mut file_nodes {
        merge_branch_properties(&mut node.properties, &branch_props);
    }
    apply_source_cap(&mut file_nodes, source_cap);
    nodes.append(&mut file_nodes);
    Ok(())
}

fn append_file_and_directory_nodes(
    root: &Path,
    branch: &Option<String>,
    repository_path: &str,
    _seen_dirs: &mut HashSet<String>,
    nodes: &mut Vec<CodeNode>,
    record: &crate::edge_spill::DeferredFileRecord,
) -> Result<()> {
    let file_path = PathBuf::from(&record.path);
    let file_id = crate::include_resolve::graph_file_id(root, &file_path);

    nodes.push(CodeNode {
        id: file_id,
        kind: EntityKind::File,
        name: file_path
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or_default()
            .to_string(),
        path: Some(record.path.clone()),
        line_number: Some(1),
        lang: Some(record.language),
        source: None,
        docstring: None,
        properties: build_branch_properties(branch, repository_path),
    });

    let chain = directory_chain(root, &file_path);
    for dir in chain {
        let dir_key = dir.display().to_string();
        let dir_id = format!("dir:{dir_key}");
        if nodes.iter().any(|n| n.id == dir_id) {
            continue;
        }
        nodes.push(CodeNode {
            id: dir_id,
            kind: EntityKind::Directory,
            name: dir
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or_default()
                .to_string(),
            path: Some(dir_key),
            line_number: Some(1),
            lang: None,
            source: None,
            docstring: None,
            properties: build_branch_properties(branch, repository_path),
        });
    }
    Ok(())
}

fn append_indexed_file_graph(
    root: &Path,
    repo_id: &str,
    branch: &Option<String>,
    repository_path: &str,
    seen_dirs: &mut HashSet<String>,
    nodes: &mut Vec<CodeNode>,
    edge_spill: &mut EdgeSpill,
    reach_acc: Option<&mut crate::reach::ReachAccumulator>,
    source_cap: Option<usize>,
    file: &mut IndexedFile,
) -> Result<()> {
    spill_file_edges(root, repo_id, seen_dirs, edge_spill, reach_acc, file)?;
    collect_file_nodes(
        root,
        branch,
        repository_path,
        seen_dirs,
        nodes,
        source_cap,
        file,
    )?;
    Ok(())
}

/// Spill structural and symbol edges during parse when node writes are deferred.
fn spill_file_edges(
    root: &Path,
    repo_id: &str,
    seen_dirs: &mut HashSet<String>,
    edge_spill: &mut EdgeSpill,
    mut reach_acc: Option<&mut crate::reach::ReachAccumulator>,
    file: &mut IndexedFile,
) -> Result<()> {
    let file_path = PathBuf::from(&file.path);
    let file_id = crate::include_resolve::graph_file_id(root, &file_path);

    let chain = directory_chain(root, &file_path);
    let mut parent = repo_id.to_string();
    for dir in chain {
        let dir_key = dir.display().to_string();
        let dir_id = format!("dir:{dir_key}");
        if seen_dirs.insert(dir_key) {
            edge_spill.push(&CodeEdge {
                from: parent,
                to: dir_id.clone(),
                kind: EdgeKind::Contains,
                properties: HashMap::new(),
            })?;
        }
        parent = dir_id;
    }
    edge_spill.push(&CodeEdge {
        from: parent,
        to: file_id,
        kind: EdgeKind::Contains,
        properties: HashMap::new(),
    })?;

    for edge in file.edges.drain(..) {
        if let Some(acc) = reach_acc.as_mut() {
            acc.push_edge(&edge);
        }
        edge_spill.push(&edge)?;
    }
    Ok(())
}

/// Build graph nodes for one file (no edges — use [`spill_file_edges`] when deferring writes).
fn collect_file_nodes(
    root: &Path,
    branch: &Option<String>,
    repository_path: &str,
    seen_dirs: &mut HashSet<String>,
    nodes: &mut Vec<CodeNode>,
    source_cap: Option<usize>,
    file: &mut IndexedFile,
) -> Result<()> {
    let record = crate::edge_spill::DeferredFileRecord::from(&*file);
    let shell_start = nodes.len();
    append_file_and_directory_nodes(root, branch, repository_path, seen_dirs, nodes, &record)?;

    // Propagate parse errors onto the stable File shell (parser File nodes may be
    // dropped by rewrite_file_endpoint_ids / dual File upserts).
    let parse_err = file.parse_has_error
        || file
            .nodes
            .iter()
            .any(|n| n.properties.get("parse_has_error").map(String::as_str) == Some("true"));
    if parse_err {
        for n in nodes.iter_mut().skip(shell_start) {
            if n.kind == EntityKind::File {
                n.properties.insert("parse_has_error".into(), "true".into());
            }
        }
    }

    let branch_props = build_branch_properties(branch, repository_path);
    for node in &mut file.nodes {
        merge_branch_properties(&mut node.properties, &branch_props);
    }
    apply_source_cap(&mut file.nodes, source_cap);
    nodes.append(&mut file.nodes);
    Ok(())
}

#[allow(dead_code)]
fn write_cache_entries(
    cache: &sled::Db,
    files: &[IndexedFile],
    repository_path: &str,
    branch: &Option<String>,
    commit_hash: &Option<String>,
) -> Result<()> {
    for file in files {
        let cache_key = cache_key_for_path(Path::new(&file.path), repository_path, branch);
        let state = crate::incremental::FileIndexState::from_content(
            Path::new(&file.path),
            "",
            repository_path,
            branch.as_deref(),
            commit_hash.as_deref().unwrap_or_default(),
        );
        let mut state = state;
        state.content_hash = file.content_hash.clone();
        state.file_size = std::fs::metadata(&file.path).map(|m| m.len()).unwrap_or(0);
        let value = serde_json::to_vec(&state).map_err(|e| CortexError::Io(e.to_string()))?;
        cache
            .insert(cache_key.as_bytes(), value)
            .map_err(|e| CortexError::Io(e.to_string()))?;
    }
    cache.flush().map_err(|e| CortexError::Io(e.to_string()))?;
    Ok(())
}

fn write_cache_entry_pairs(
    cache: &sled::Db,
    files: &[(String, String)],
    repository_path: &str,
    branch: &Option<String>,
    commit_hash: &Option<String>,
) -> Result<()> {
    for (path, content_hash) in files {
        let cache_key = cache_key_for_path(Path::new(path), repository_path, branch);
        let mut state = crate::incremental::FileIndexState::from_content(
            Path::new(path),
            "",
            repository_path,
            branch.as_deref(),
            commit_hash.as_deref().unwrap_or_default(),
        );
        state.content_hash = content_hash.clone();
        state.file_size = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let value = serde_json::to_vec(&state).map_err(|e| CortexError::Io(e.to_string()))?;
        cache
            .insert(cache_key.as_bytes(), value)
            .map_err(|e| CortexError::Io(e.to_string()))?;
    }
    cache.flush().map_err(|e| CortexError::Io(e.to_string()))?;
    Ok(())
}

fn write_deleted_cache_entries(
    cache: &sled::Db,
    files: &[PathBuf],
    repository_path: &str,
    branch: &Option<String>,
    commit_hash: &Option<String>,
) -> Result<()> {
    for path in files {
        let cache_key = cache_key_for_path(path, repository_path, branch);
        let state = crate::incremental::FileIndexState::tombstone(
            path,
            repository_path,
            branch.as_deref(),
            commit_hash.as_deref().unwrap_or_default(),
        );
        let value = serde_json::to_vec(&state).map_err(|e| CortexError::Io(e.to_string()))?;
        cache
            .insert(cache_key.as_bytes(), value)
            .map_err(|e| CortexError::Io(e.to_string()))?;
    }
    cache.flush().map_err(|e| CortexError::Io(e.to_string()))?;
    Ok(())
}

fn cache_entry_matches(
    raw: &[u8],
    path: &Path,
    source: &str,
    content_hash: &str,
    revision: &str,
) -> bool {
    // Backward compatibility: older cache entries were stored as raw SHA-256 bytes.
    if raw == content_hash.as_bytes() {
        return true;
    }

    serde_json::from_slice::<crate::incremental::FileIndexState>(raw)
        .map(|state| state.matches_content(path, source, revision))
        .unwrap_or(false)
}

fn build_ignore_walker(
    scan_path: &Path,
    project: &ProjectConfig,
    extra_exclude_patterns: &[String],
    global_ignore_path: Option<&Path>,
) -> CortexIgnoreWalker {
    let scan_root = normalize_root(scan_path);
    let repo_root = cortex_core::find_git_repository_root(&scan_root)
        .map(|p| p.canonicalize().unwrap_or(p))
        .unwrap_or_else(|| scan_root.clone());

    let template_root = if repo_root.is_dir() {
        repo_root.clone()
    } else {
        scan_root.clone()
    };
    let default_patterns = cortex_core::ProjectConfig::default().ignore_patterns;
    let _ = ensure_cortexignore_template(&template_root, &default_patterns);

    let mut policy = project.exclude_patterns.clone();
    policy.extend_from_slice(extra_exclude_patterns);

    let global = global_ignore_path
        .map(PathBuf::from)
        .or_else(default_global_cortexignore_path);

    CortexIgnoreWalker::new(CortexIgnoreOptions {
        repo_root,
        scan_root: Some(scan_root),
        global_ignore_path: global,
        respect_gitignore: true,
        respect_cortexignore: true,
        include_hidden: false,
        policy_excludes: policy,
        count_ignored_skips: true,
    })
}

fn normalize_explicit_source_files(
    root: &Path,
    config: &ProjectConfig,
    files: &[PathBuf],
    extra_exclude_patterns: &[String],
    global_ignore_path: Option<&Path>,
) -> (Vec<PathBuf>, usize) {
    let walker = build_ignore_walker(root, config, extra_exclude_patterns, global_ignore_path);
    walker
        .collect_files_with_stats(root, Some(files), |p| {
            cortex_core::Language::from_path(p).is_some()
        })
        .map(|stats| (stats.files, stats.ignored_by_rules))
        .unwrap_or((Vec::new(), 0))
}

fn collect_source_files_with_config(
    path: &Path,
    project: &ProjectConfig,
    include_files: &[PathBuf],
    extra_exclude_patterns: &[String],
    global_ignore_path: Option<&Path>,
) -> (Vec<PathBuf>, usize) {
    let walker = build_ignore_walker(path, project, extra_exclude_patterns, global_ignore_path);
    let include = if include_files.is_empty() {
        None
    } else {
        Some(include_files)
    };
    walker
        .collect_files_with_stats(path, include, |p| {
            cortex_core::Language::from_path(p).is_some()
        })
        .map(|stats| (stats.files, stats.ignored_by_rules))
        .unwrap_or((Vec::new(), 0))
}

/// Discover indexable source files using the same ignore rules as graph indexing.
pub fn collect_discoverable_source_files(
    path: &Path,
    project: &ProjectConfig,
    include_files: &[PathBuf],
    extra_exclude_patterns: &[String],
    global_ignore_path: Option<&Path>,
) -> Vec<PathBuf> {
    collect_source_files_with_config(
        path,
        project,
        include_files,
        extra_exclude_patterns,
        global_ignore_path,
    )
    .0
}

fn file_hash_watermark_for_run(indexed: &[(String, String)], deleted: &[PathBuf]) -> String {
    let deleted_owned: Vec<String> = deleted
        .iter()
        .map(|path| path.to_string_lossy().into_owned())
        .collect();
    path_hash_watermark_with_deletions(
        indexed
            .iter()
            .map(|(path, hash)| (path.as_str(), hash.as_str())),
        deleted_owned.iter().map(|path| path.as_str()),
    )
}

#[allow(dead_code)]
fn file_hash_watermark_pairs(files: &[(String, String)]) -> String {
    file_hash_watermark_for_run(files, &[])
}

#[allow(dead_code)]
fn file_hash_watermark(files: &[IndexedFile]) -> String {
    path_hash_watermark_with_deletions(
        files
            .iter()
            .map(|file| (file.path.as_str(), file.content_hash.as_str())),
        std::iter::empty::<&str>(),
    )
}

fn worktree_hash_from_plan(plan: &IndexChangePlan, commit_hash: &str) -> String {
    let mut hasher = Sha256::new();
    hasher.update(commit_hash.as_bytes());
    for path in &plan.changed_files {
        hasher.update(path.to_string_lossy().as_bytes());
        hasher.update(b"\0changed\0");
    }
    for path in &plan.deleted_files {
        hasher.update(path.to_string_lossy().as_bytes());
        hasher.update(b"\0deleted\0");
    }
    format!("{:x}", hasher.finalize())
}

/// Attach branch/repo metadata without cloning the whole map per node.
fn merge_branch_properties(node: &mut HashMap<String, String>, branch: &HashMap<String, String>) {
    for (k, v) in branch {
        node.insert(k.clone(), v.clone());
    }
}

/// Build branch properties map for node properties
fn build_branch_properties(
    branch: &Option<String>,
    repository_path: &str,
) -> HashMap<String, String> {
    let mut props = HashMap::new();
    if let Some(br) = branch {
        props.insert("branch".to_string(), br.clone());
    }
    props.insert("repository_path".to_string(), repository_path.to_string());
    props
}

fn directory_chain(root: &Path, file_path: &Path) -> Vec<PathBuf> {
    let Some(parent) = file_path.parent() else {
        return Vec::new();
    };
    let rel_parent = parent.strip_prefix(root).unwrap_or(parent);
    let mut chain = Vec::new();
    let mut current = root.to_path_buf();
    for component in rel_parent.components() {
        current.push(component);
        if current != root {
            chain.push(current.clone());
        }
    }
    chain
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_core::Language;
    use tempfile::TempDir;

    #[test]
    fn file_hash_watermark_for_run_includes_deletions() {
        let indexed = vec![("src/keep.rs".to_string(), "abc".to_string())];
        let baseline = file_hash_watermark_for_run(&indexed, &[]);
        let with_delete = file_hash_watermark_for_run(&indexed, &[PathBuf::from("src/removed.rs")]);
        assert_ne!(baseline, with_delete);
    }

    #[test]
    fn test_build_branch_properties() {
        let branch = Some("main".to_string());
        let props = build_branch_properties(&branch, "/path/to/repo");
        assert_eq!(props.get("branch"), Some(&"main".to_string()));
        assert_eq!(
            props.get("repository_path"),
            Some(&"/path/to/repo".to_string())
        );
    }

    #[test]
    fn test_build_branch_properties_none() {
        let branch = None;
        let props = build_branch_properties(&branch, "/path/to/repo");
        assert_eq!(props.get("branch"), None);
        assert_eq!(
            props.get("repository_path"),
            Some(&"/path/to/repo".to_string())
        );
    }

    #[test]
    fn test_index_config_default() {
        let hs = cortex_core::indexing_settings(cortex_core::IndexingProfile::Highspeed);
        let config = IndexConfig::default();
        assert_eq!(config.timeout_secs, 7200);
        assert_eq!(config.batch_size, hs.max_batch_size);
        assert!(config.branch.is_none());
        assert!(config.commit_hash.is_none());
        assert!(config.skip_if_current);
        assert_eq!(
            config.falkordb_unwind_batch_max,
            hs.falkordb_unwind_batch_max
        );
        assert_eq!(
            config.graph_node_source_max_bytes,
            hs.graph_node_source_max_bytes
        );
        assert_eq!(
            config.indexer_parse_pipeline_depth,
            hs.indexer_parse_pipeline_depth
        );
        assert_eq!(config.indexer_parse_batch_size, hs.indexer_parse_batch_size);
    }

    #[test]
    fn default_indexer_parse_threads_respects_host() {
        let n = default_indexer_parse_threads();
        assert!(n >= 1);
        if let Ok(ap) = std::thread::available_parallelism() {
            assert_eq!(n, ap.get().max(1));
        }
    }

    #[test]
    fn test_index_report_default() {
        let report = IndexReport::default();
        assert_eq!(report.scanned_files, 0);
        assert_eq!(report.indexed_files, 0);
        assert!(report.branch.is_none());
        assert!(report.skipped_reason.is_none());
    }

    #[test]
    fn test_file_hash() {
        use crate::hash::file_hash;

        let hash1 = file_hash("test content");
        let hash2 = file_hash("test content");
        let hash3 = file_hash("different content");

        assert_eq!(hash1, hash2);
        assert_ne!(hash1, hash3);
        assert_eq!(hash1.len(), 64); // SHA-256 produces 64 hex chars
    }

    #[test]
    fn test_cache_key_for_path_branch_scoped() {
        let path = Path::new("/repo/src/main.rs");
        let key_main = cache_key_for_path(path, "/repo", &Some("main".to_string()));
        let key_dev = cache_key_for_path(path, "/repo", &Some("dev".to_string()));
        assert_ne!(key_main, key_dev);
    }

    #[test]
    fn test_cache_key_for_path_without_branch() {
        let path = Path::new("/repo/src/main.rs");
        let key = cache_key_for_path(path, "/repo", &None);
        assert_eq!(key, "/repo::/repo/src/main.rs");
    }

    #[test]
    fn test_normalize_root_file() {
        let temp_dir = tempfile::tempdir().unwrap();
        let file_path = temp_dir.path().join("test.rs");
        std::fs::write(&file_path, "fn main() {}").unwrap();

        let normalized = normalize_root(&file_path);
        // Core normalize_root applies lossy canonicalization; compare against canonical form of parent.
        let expected = temp_dir
            .path()
            .canonicalize()
            .unwrap_or_else(|_| temp_dir.path().to_path_buf());
        assert_eq!(normalized, expected);
    }

    #[test]
    fn test_normalize_root_dir() {
        let path = PathBuf::from("/some/path");
        let normalized = normalize_root(&path);
        assert_eq!(normalized, PathBuf::from("/some/path"));
    }

    #[test]
    fn test_directory_chain() {
        let root = PathBuf::from("/repo");
        let file_path = PathBuf::from("/repo/src/lib/mod.rs");
        let chain = directory_chain(&root, &file_path);

        assert_eq!(chain.len(), 2);
        assert_eq!(chain[0], PathBuf::from("/repo/src"));
        assert_eq!(chain[1], PathBuf::from("/repo/src/lib"));
    }

    #[test]
    fn test_directory_chain_root_file() {
        let root = PathBuf::from("/repo");
        let file_path = PathBuf::from("/repo/main.rs");
        let chain = directory_chain(&root, &file_path);
        assert!(chain.is_empty());
    }

    #[test]
    fn test_collect_source_files_with_include_filter() {
        let temp = tempfile::tempdir().unwrap();
        let a = temp.path().join("a.rs");
        let b = temp.path().join("b.rs");
        let nested = temp.path().join("nested");
        std::fs::create_dir_all(&nested).unwrap();
        let c = nested.join("c.rs");
        std::fs::write(&a, "fn a() {}").unwrap();
        std::fs::write(&b, "fn b() {}").unwrap();
        std::fs::write(&c, "fn c() {}").unwrap();
        let cfg = ProjectConfig::default();
        let include = vec![PathBuf::from("a.rs"), PathBuf::from("nested/c.rs")];
        let (files, _) = collect_source_files_with_config(temp.path(), &cfg, &include, &[], None);

        let a = a.canonicalize().unwrap();
        let b = b.canonicalize().unwrap();
        let c = c.canonicalize().unwrap();
        assert_eq!(files.len(), 2);
        assert!(files.contains(&a));
        assert!(files.contains(&c));
        assert!(!files.contains(&b));
    }

    #[test]
    fn test_collect_source_files_include_filter_avoids_full_walk_and_missing_files() {
        let temp = tempfile::tempdir().unwrap();
        let keep = temp.path().join("keep.rs");
        let ignored_dir = temp.path().join("ignored");
        std::fs::create_dir_all(&ignored_dir).unwrap();
        let ignored = ignored_dir.join("ignored.rs");
        let unsupported = temp.path().join("notes.txt");
        std::fs::write(&keep, "fn keep() {}").unwrap();
        std::fs::write(&ignored, "fn ignored() {}").unwrap();
        std::fs::write(&unsupported, "notes").unwrap();
        let cfg = ProjectConfig {
            exclude_patterns: vec!["ignored/**".to_string()],
            ..Default::default()
        };
        let include = vec![
            PathBuf::from("keep.rs"),
            PathBuf::from("ignored/ignored.rs"),
            PathBuf::from("notes.txt"),
            PathBuf::from("missing.rs"),
        ];
        let (files, _) = collect_source_files_with_config(temp.path(), &cfg, &include, &[], None);

        assert_eq!(files, vec![keep.canonicalize().unwrap()]);
    }

    #[test]
    fn test_collect_source_files_with_extra_exclude_patterns() {
        let temp = tempfile::tempdir().unwrap();
        let a = temp.path().join("a.rs");
        let b = temp.path().join("b.rs");
        std::fs::write(&a, "fn a() {}").unwrap();
        std::fs::write(&b, "fn b() {}").unwrap();
        let cfg = ProjectConfig::default();
        let (files, _) =
            collect_source_files_with_config(temp.path(), &cfg, &[], &["b.rs".to_string()], None);

        assert_eq!(files.len(), 1);
        assert_eq!(files[0], a.canonicalize().unwrap());
    }

    #[test]
    fn test_collect_source_files_respects_cortexignore() {
        let temp = tempfile::tempdir().unwrap();
        std::fs::write(temp.path().join(".cortexignore"), "skip.rs\n").unwrap();
        std::fs::write(temp.path().join("keep.rs"), "fn keep() {}").unwrap();
        std::fs::write(temp.path().join("skip.rs"), "fn skip() {}").unwrap();
        let cfg = ProjectConfig::default();
        let (files, _) = collect_source_files_with_config(temp.path(), &cfg, &[], &[], None);
        assert_eq!(files.len(), 1);
        assert!(files[0].ends_with("keep.rs"));
    }

    #[test]
    fn test_multi_segment_exclude_pattern() {
        let temp = tempfile::tempdir().unwrap();
        let gen_dir = temp.path().join("src").join("generated");
        std::fs::create_dir_all(&gen_dir).unwrap();
        let keep = temp.path().join("src").join("main.rs");
        let exclude = gen_dir.join("auto.rs");
        std::fs::write(&keep, "fn keep() {}").unwrap();
        std::fs::write(&exclude, "fn gen() {}").unwrap();
        let cfg = ProjectConfig {
            exclude_patterns: vec!["src/generated/**".to_string()],
            ..Default::default()
        };
        let (files, _) = collect_source_files_with_config(temp.path(), &cfg, &[], &[], None);
        assert!(
            files.iter().any(|f| f.ends_with("main.rs")),
            "main.rs should be included"
        );
        assert!(
            !files.iter().any(|f| f.ends_with("auto.rs")),
            "src/generated/auto.rs should be excluded by multi-segment pattern"
        );
    }

    #[test]
    fn test_update_cache_entries_writes_branch_scoped_hashes() {
        let cache = sled::Config::new().temporary(true).open().unwrap();
        let files = vec![IndexedFile {
            path: "/repo/src/main.rs".to_string(),
            language: cortex_core::Language::Rust,
            content_hash: "abc123".to_string(),
            nodes: Vec::new(),
            edges: Vec::new(),
            parse_has_error: false,
        }];

        write_cache_entries(
            &cache,
            &files,
            "/repo",
            &Some("main".to_string()),
            &Some("rev1".to_string()),
        )
        .unwrap();

        let value = cache
            .get("/repo::main::/repo/src/main.rs")
            .unwrap()
            .unwrap();
        let state: crate::incremental::FileIndexState = serde_json::from_slice(&value).unwrap();
        assert_eq!(state.content_hash, "abc123");
        assert_eq!(state.branch.as_deref(), Some("main"));
        assert_eq!(state.revision, "rev1");
    }

    #[test]
    fn detect_hash_cache_deletions_finds_removed_paths() {
        let cache = sled::Config::new().temporary(true).open().unwrap();
        let repo = "/repo";
        let branch = Some("main".to_string());
        let keep = PathBuf::from("/repo/src/keep.rs");
        let removed = PathBuf::from("/repo/src/removed.rs");

        let keep_state = crate::incremental::FileIndexState::from_content(
            &keep,
            "fn keep() {}",
            repo,
            Some("main"),
            "rev1",
        );
        let removed_state = crate::incremental::FileIndexState::from_content(
            &removed,
            "fn removed() {}",
            repo,
            Some("main"),
            "rev1",
        );
        cache
            .insert(
                cache_key_for_path(&keep, repo, &branch).as_bytes(),
                serde_json::to_vec(&keep_state).unwrap(),
            )
            .unwrap();
        cache
            .insert(
                cache_key_for_path(&removed, repo, &branch).as_bytes(),
                serde_json::to_vec(&removed_state).unwrap(),
            )
            .unwrap();

        let discovered: HashSet<String> = HashSet::from([keep.display().to_string()]);
        let deleted = detect_hash_cache_deletions(&cache, repo, &branch, &discovered).unwrap();
        assert_eq!(deleted, vec![removed]);
    }

    #[test]
    fn detect_hash_cache_deletions_ignores_existing_tombstones() {
        let cache = sled::Config::new().temporary(true).open().unwrap();
        let repo = "/repo";
        let branch = Some("main".to_string());
        let removed = PathBuf::from("/repo/src/removed.rs");
        let tombstone =
            crate::incremental::FileIndexState::tombstone(&removed, repo, Some("main"), "rev1");
        cache
            .insert(
                cache_key_for_path(&removed, repo, &branch).as_bytes(),
                serde_json::to_vec(&tombstone).unwrap(),
            )
            .unwrap();

        let deleted = detect_hash_cache_deletions(&cache, repo, &branch, &HashSet::new()).unwrap();
        assert!(deleted.is_empty());
    }

    /// Mirrors the deletion-inference gate in `index_path_with_config_and_plan`.
    fn would_infer_deletions(
        plan: &IndexChangePlan,
        include_files_empty: bool,
        force: bool,
    ) -> bool {
        let discovery_is_complete =
            plan.changed_files.is_empty() && include_files_empty && !plan.truncated;
        discovery_is_complete
            && plan.deleted_files.is_empty()
            && (plan.mode == IndexRunMode::Incremental || plan.mode == IndexRunMode::Full || force)
    }

    #[test]
    fn partial_discovery_must_not_infer_deletions() {
        // Gate used in index_path_with_config_and_plan: partial change plans must
        // not treat non-discovered cache keys as deleted.
        let partial = IndexChangePlan {
            mode: IndexRunMode::Incremental,
            changed_files: vec![PathBuf::from("/repo/src/one.rs")],
            deleted_files: Vec::new(),
            truncated: false,
            ..Default::default()
        };
        assert!(!would_infer_deletions(&partial, true, false));
        assert!(!would_infer_deletions(&partial, true, true));

        let include_scoped = IndexChangePlan {
            mode: IndexRunMode::Incremental,
            changed_files: Vec::new(),
            deleted_files: Vec::new(),
            truncated: false,
            ..Default::default()
        };
        assert!(!would_infer_deletions(&include_scoped, false, false));

        let truncated = IndexChangePlan {
            mode: IndexRunMode::Incremental,
            changed_files: Vec::new(),
            deleted_files: Vec::new(),
            truncated: true,
            ..Default::default()
        };
        assert!(!would_infer_deletions(&truncated, true, true));

        let full_scan = IndexChangePlan {
            mode: IndexRunMode::Incremental,
            changed_files: Vec::new(),
            deleted_files: Vec::new(),
            truncated: false,
            ..Default::default()
        };
        assert!(would_infer_deletions(&full_scan, true, false));
    }

    #[test]
    fn full_or_force_complete_discovery_must_infer_deletions() {
        let full = IndexChangePlan {
            mode: IndexRunMode::Full,
            changed_files: Vec::new(),
            deleted_files: Vec::new(),
            truncated: false,
            ..Default::default()
        };
        assert!(would_infer_deletions(&full, true, false));
        assert!(would_infer_deletions(&full, true, true));

        let incremental_force = IndexChangePlan {
            mode: IndexRunMode::Incremental,
            changed_files: Vec::new(),
            deleted_files: Vec::new(),
            truncated: false,
            ..Default::default()
        };
        assert!(would_infer_deletions(&incremental_force, true, true));

        // Partial discovery must still refuse inference even under force.
        let partial_force = IndexChangePlan {
            mode: IndexRunMode::Full,
            changed_files: vec![PathBuf::from("/repo/src/one.rs")],
            deleted_files: Vec::new(),
            truncated: false,
            ..Default::default()
        };
        assert!(!would_infer_deletions(&partial_force, true, true));
    }

    #[test]
    fn merge_branch_cache_path_hashes_includes_untouched_entries() {
        let cache = sled::Config::new().temporary(true).open().unwrap();
        let repo = "/repo";
        let branch = Some("main".to_string());
        let keep = PathBuf::from("/repo/src/keep.rs");
        let changed = PathBuf::from("/repo/src/changed.rs");
        let removed = PathBuf::from("/repo/src/removed.rs");

        let keep_state = crate::incremental::FileIndexState::from_content(
            &keep,
            "fn keep() {}",
            repo,
            Some("main"),
            "rev1",
        );
        let changed_old = crate::incremental::FileIndexState::from_content(
            &changed,
            "fn old() {}",
            repo,
            Some("main"),
            "rev1",
        );
        let removed_state = crate::incremental::FileIndexState::from_content(
            &removed,
            "fn gone() {}",
            repo,
            Some("main"),
            "rev1",
        );
        for (path, state) in [
            (&keep, &keep_state),
            (&changed, &changed_old),
            (&removed, &removed_state),
        ] {
            cache
                .insert(
                    cache_key_for_path(path, repo, &branch).as_bytes(),
                    serde_json::to_vec(state).unwrap(),
                )
                .unwrap();
        }

        let run_pairs = vec![(changed.display().to_string(), "new-hash".to_string())];
        let merged =
            merge_branch_cache_path_hashes(&cache, repo, &branch, &run_pairs, &[removed.clone()])
                .unwrap();
        let map: HashMap<_, _> = merged.into_iter().collect();
        assert_eq!(
            map.get(&keep.display().to_string()),
            Some(&keep_state.content_hash)
        );
        assert_eq!(
            map.get(&changed.display().to_string()),
            Some(&"new-hash".to_string())
        );
        assert!(!map.contains_key(&removed.display().to_string()));
    }

    #[test]
    fn test_cache_entry_matches_unified_state_and_rejects_tombstone() {
        let dir = TempDir::new().unwrap();
        let file = dir.path().join("src.rs");
        std::fs::write(&file, "fn main() {}").unwrap();
        let state = crate::incremental::FileIndexState::from_content(
            &file,
            "fn main() {}",
            dir.path().to_str().unwrap(),
            Some("main"),
            "rev1",
        );
        let raw = serde_json::to_vec(&state).unwrap();
        assert!(cache_entry_matches(
            &raw,
            &file,
            "fn main() {}",
            &state.content_hash,
            "rev1"
        ));

        let tombstone = crate::incremental::FileIndexState::tombstone(
            &file,
            dir.path().to_str().unwrap(),
            Some("main"),
            "rev1",
        );
        let raw = serde_json::to_vec(&tombstone).unwrap();
        assert!(!cache_entry_matches(
            &raw,
            &file,
            "fn main() {}",
            &state.content_hash,
            "rev1"
        ));
    }

    #[test]
    fn hash_cache_held_in_process_tracks_open_cache() {
        let dir = tempfile::tempdir().unwrap();
        let cache_path = dir.path().join("hashes.db");
        let unknown = dir.path().join("other.db");

        assert!(!hash_cache_held_in_process(&unknown));
        assert!(!hash_cache_held_in_process(&cache_path));

        let _cache = acquire_shared_hash_cache(cache_path.clone()).unwrap();
        assert!(hash_cache_held_in_process(&cache_path));
        assert!(!hash_cache_held_in_process(&unknown));
    }

    #[tokio::test(flavor = "current_thread")]
    async fn two_indexers_on_same_cache_path_succeed_in_one_process() {
        let dir = tempfile::tempdir().unwrap();
        let cache_path = dir.path().join("hashes.db");

        let exclusive = sled::open(&cache_path).unwrap();
        assert!(
            sled::open(&cache_path).is_err(),
            "second exclusive sled::open on the same path should fail"
        );
        drop(exclusive);

        let cache_a = acquire_shared_hash_cache(cache_path.clone()).unwrap();
        let cache_b = acquire_shared_hash_cache(cache_path.clone()).unwrap();
        cache_a.insert(b"probe", b"1").unwrap();
        assert_eq!(
            cache_b.get(b"probe").unwrap().as_deref(),
            Some(b"1" as &[u8])
        );

        let config = IndexConfig {
            hash_cache_path: Some(cache_path.clone()),
            indexer_parse_threads: Some(0),
            ..Default::default()
        };
        if let Ok(Ok(client)) = tokio::time::timeout(
            Duration::from_millis(500),
            cortex_graph::GraphClient::connect(&cortex_core::CortexConfig::default()),
        )
        .await
        {
            Indexer::with_config(client.clone(), config.clone())
                .expect("first indexer on shared cache path");
            Indexer::with_config(client, config).expect("second indexer on shared cache path");
        } else {
            let third = acquire_shared_hash_cache(cache_path).unwrap();
            assert_eq!(
                third.get(b"probe").unwrap().as_deref(),
                Some(b"1" as &[u8]),
                "shared hash cache remains usable without a live graph client"
            );
        }
    }

    #[test]
    fn defer_path_spills_edges_once_collect_has_no_symbol_edges() {
        let tmp = TempDir::new().unwrap();
        let root = tmp.path();
        let repo_id = "repo:test";
        let branch = Some("main".to_string());
        let repository_path = "/test";
        let mut seen_dirs = HashSet::new();
        let mut edge_spill = EdgeSpill::new().unwrap();
        let mut file = IndexedFile {
            path: "src/lib.rs".to_string(),
            language: Language::Rust,
            content_hash: "abc".to_string(),
            nodes: vec![CodeNode {
                id: "sym:1".to_string(),
                kind: EntityKind::Function,
                name: "foo".to_string(),
                path: Some("src/lib.rs".to_string()),
                line_number: Some(1),
                lang: Some(Language::Rust),
                source: None,
                docstring: None,
                properties: HashMap::new(),
            }],
            edges: vec![CodeEdge {
                from: "sym:1".to_string(),
                to: "sym:2".to_string(),
                kind: EdgeKind::Calls,
                properties: HashMap::new(),
            }],
            parse_has_error: false,
        };
        spill_file_edges(
            root,
            repo_id,
            &mut seen_dirs,
            &mut edge_spill,
            None,
            &mut file,
        )
        .unwrap();
        assert!(file.edges.is_empty());
        // repo→dir…→file (deduped CONTAINS) + 1 symbol edge
        assert!(edge_spill.edge_count() >= 3);

        let mut nodes = Vec::new();
        collect_file_nodes(
            root,
            &branch,
            repository_path,
            &mut seen_dirs,
            &mut nodes,
            None,
            &mut file,
        )
        .unwrap();
        assert!(file.edges.is_empty());
        assert_eq!(edge_spill.edge_count(), 3);
        assert!(!nodes.is_empty());
    }
}
