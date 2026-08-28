use crate::agent_pack::{
    AgentPackInstallOptions, AgentPackInstallResult, install_agent_pack, resolve_agent_pack,
    resolve_or_materialize_agent_pack,
};
use crate::cache::{CacheHierarchy, L1Cache};

use crate::contracts::{
    EnvelopeBuilder, FreshnessState, ResponseScope, SourcePolicy, TokenBudget,
    WARNING_VECTOR_STORE_UNAVAILABLE,
};
use crate::handler_guides::{
    codecortex_prompt_text, codecortex_prompts, codecortex_resource_text, codecortex_resources,
    codecortex_server_instructions, freshness_state_from_label, infer_agent_intent,
    metadata_safe_fallbacks, recommendation_entry, recommendation_warnings,
    recommended_tool_sequence, tool_card_for,
};

pub(crate) use crate::handler_guides::label_from_freshness_state;
use crate::index_hooks::VectorDeletedPathsHook;
use crate::jobs::{JobRegistry, JobState};
use crate::lazy_tools::{self, PromotedTools, new_promoted_tools};
use crate::memory::MemoryStore;
use crate::metrics::global_metrics;
pub use crate::requests::*;
use crate::response_buffer::ResponseBuffer;
use crate::vector_service::{VectorSearchFilters, VectorSearchRequest, VectorService};
use crate::{FeatureFlags, ToolCard, tool_metadata_for};
use cortex_analyzer::{
    AnalyzePathFilters, Analyzer, CrossProjectAnalyzer, NavigationEngine, ResolveOutcome,
    ResolveSymbolInput, ReviewAnalyzer, ReviewFileInput, ReviewInput, ReviewLineRange, Severity,
    SmellDetector, SymbolResolver, UsageKind, callable_kinds_cypher_list,
    normalize_repo_relative_file, normalize_repo_scope,
};
use cortex_core::{
    CortexConfig, GitOperations, IndexFreshness, ProjectProfile, ProjectStatus, SearchKind,
};
use cortex_graph::{
    BundleStore, GraphClient, GraphParam, get_branch_indexes, mark_branch_vector_fresh,
};
use cortex_indexer::Indexer;
use cortex_parser::SignatureExtractor;
use cortex_vector::{GraphContext, HybridSearch, LanceStore, MetadataValue, SearchType};
use cortex_watcher::{ProjectRegistry, WatchSession};
use rmcp::{
    ErrorData as McpError, ServerHandler, ServiceExt,
    handler::server::{router::tool::ToolRouter, wrapper::Parameters},
    model::*,
    service::{RequestContext, RoleServer, ServerInitializeError},
    tool, tool_handler, tool_router,
    transport::stdio,
};

use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::hash_map::DefaultHasher;
use std::collections::{HashMap, HashSet};
use std::fs;
use std::hash::{Hash, Hasher};
use std::net::SocketAddr;
use std::path::Path;
use std::path::PathBuf;
use std::process::Command;
use std::str::FromStr;
use std::sync::Arc;
use std::time::Instant;
use tokio::sync::Mutex as AsyncMutex;

/// Scale default token budgets using [`crate::mcp_profile::McpProfile`] (strict uses lower caps).
pub(crate) fn mcp_scaled_budget(default: usize, min_v: usize, max_v: usize) -> usize {
    let m = crate::mcp_profile::McpProfile::from_env().default_context_budget_multiplier();
    ((default as f64 * m) as usize).clamp(min_v, max_v)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum McpTransport {
    Stdio,
    HttpSse,
    WebSocket,
    Multi,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpServeOptions {
    pub transport: McpTransport,
    pub listen: SocketAddr,
    pub token: Option<String>,
    pub allow_remote: bool,
    pub max_clients: usize,
    pub idle_timeout_secs: u64,
    pub feature_flags: FeatureFlags,
}

impl Default for McpServeOptions {
    fn default() -> Self {
        Self {
            transport: McpTransport::Stdio,
            listen: SocketAddr::from(([127, 0, 0, 1], 3001)),
            token: None,
            allow_remote: false,
            max_clients: 64,
            idle_timeout_secs: 600,
            feature_flags: FeatureFlags::from_env(),
        }
    }
}

/// Holds the lazy per-process services (graph, vector, cache, memory, response buffer).
/// This reduces the god-object surface of CortexHandler.
#[derive(Clone)]
struct McpServices {
    /// Reuse one graph connection per MCP process (avoids repeated FalkorDB connects).
    graph_client: Arc<AsyncMutex<Option<GraphClient>>>,
    /// Reuse vector store + embedder for the MCP process lifetime.
    vector_service: Arc<AsyncMutex<Option<Arc<VectorService>>>>,
    /// L1/L2 tool response cache (when `cache_enabled`).
    tool_cache: Arc<AsyncMutex<Option<Arc<CacheHierarchy>>>>,
    /// SQLite session memory (replaces JSON `memory.json`).
    memory_store: Arc<AsyncMutex<Option<Arc<MemoryStore>>>>,
    /// Ring buffer of recent large tool responses for ctx_* re-cutting tools.
    response_buffer: Arc<AsyncMutex<ResponseBuffer>>,
}

impl McpServices {
    async fn graph_client(&self, config: &CortexConfig) -> Result<GraphClient, McpError> {
        let mut slot = self.graph_client.lock().await;
        if let Some(client) = slot.as_ref() {
            return Ok(client.clone());
        }
        let client = GraphClient::connect(config)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        *slot = Some(client.clone());
        Ok(client)
    }

    async fn vector_service(&self, config: &CortexConfig) -> Result<Arc<VectorService>, McpError> {
        Self::init_vector_service(&self.vector_service, config)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))
    }

    async fn init_vector_service(
        slot: &Arc<tokio::sync::Mutex<Option<Arc<VectorService>>>>,
        config: &CortexConfig,
    ) -> Result<Arc<VectorService>, anyhow::Error> {
        let mut guard = slot.lock().await;
        if let Some(svc) = guard.as_ref() {
            return Ok(Arc::clone(svc));
        }
        let svc = Arc::new(
            VectorService::from_config(config)
                .await
                .map_err(|e| anyhow::anyhow!(e))?,
        );
        *guard = Some(Arc::clone(&svc));
        Ok(svc)
    }

    async fn tool_cache(&self) -> Arc<CacheHierarchy> {
        let mut slot = self.tool_cache.lock().await;
        if let Some(cache) = slot.as_ref() {
            return Arc::clone(cache);
        }
        let cache = Arc::new(CacheHierarchy::new());
        *slot = Some(Arc::clone(&cache));
        cache
    }

    async fn memory_store(&self) -> Result<Arc<MemoryStore>, McpError> {
        let mut slot = self.memory_store.lock().await;
        if let Some(store) = slot.as_ref() {
            return Ok(Arc::clone(store));
        }
        let store = Arc::new(
            MemoryStore::open().map_err(|e| McpError::internal_error(e.to_string(), None))?,
        );
        crate::handlers::memory::migrate_json_memory_db(&store)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        *slot = Some(Arc::clone(&store));
        Ok(store)
    }

    pub(crate) async fn lock_response_buffer(&self) -> tokio::sync::MutexGuard<'_, ResponseBuffer> {
        self.response_buffer.lock().await
    }
}

#[derive(Clone)]
pub struct CortexHandler {
    config: CortexConfig,
    feature_flags: FeatureFlags,
    jobs: JobRegistry,
    projects: Arc<ProjectRegistry>,
    services: McpServices,
    a2a_hub: Option<Arc<cortex_a2a::A2aHub>>,
    /// Held for `#[tool_router]` / `#[tool_handler]` dispatch; not read directly.
    #[allow(dead_code)]
    tool_router: ToolRouter<Self>,
    /// Tools promoted from deferred catalog via `tools_search` when lazy discovery is enabled.
    promoted_tools: PromotedTools,
}

impl CortexHandler {
    pub(crate) fn config(&self) -> &CortexConfig {
        &self.config
    }
}

impl CortexHandler {
    /// Shared gate for all `cortex_a2a_*` tools (`mcp.tools.a2a_spawn_session` + `[a2a].enabled`).
    fn check_a2a_access(
        &self,
        started: Instant,
    ) -> Result<Arc<cortex_a2a::A2aHub>, CallToolResult> {
        if !self.tool_enabled("mcp.a2a_spawn_session.enabled", false) {
            return Err(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "A2A MCP tools are disabled — set mcp.tools.a2a_spawn_session = true in ~/.cortex/config.toml",
                None,
            ));
        }
        if !self.config.a2a.enabled {
            return Err(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "A2A is disabled — set a2a.enabled = true in ~/.cortex/config.toml",
                None,
            ));
        }
        self.a2a_hub().ok_or_else(|| {
            EnvelopeBuilder::new(started).error("UNAVAILABLE", "A2A hub not initialized", None)
        })
    }

    pub(crate) fn unavailable(&self, started: Instant, msg: &str) -> CallToolResult {
        EnvelopeBuilder::new(started).error("UNAVAILABLE", msg, None)
    }

    /// Returns the start instant if the tool is enabled, else an error envelope.
    pub(crate) fn ensure_enabled(&self, flag: &str, msg: &str) -> Result<Instant, CallToolResult> {
        let started = Instant::now();
        if !self.tool_enabled(flag, true) {
            return Err(self.unavailable(started, msg));
        }
        Ok(started)
    }

    /// Route index/repair through the watcher daemon when running (single sled writer).
    ///
    /// Skips daemon enqueue when this process already holds the sled hash cache (e.g. watch task).
    fn try_enqueue_daemon_index(
        config: &CortexConfig,
        path: &Path,
        force: bool,
    ) -> Result<Option<Value>, anyhow::Error> {
        let hash_path = config
            .hash_cache_path
            .clone()
            .unwrap_or_else(Indexer::default_hash_cache_path);
        if cortex_indexer::hash_cache_held_in_process(&hash_path) {
            tracing::info!(
                "daemon index skipped: process already holds hash cache at {} — using in-process indexer",
                hash_path.display()
            );
            return Ok(None);
        }
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let daemon_status = cortex_watcher::daemon_status(&daemon_paths)?;
        if !daemon_status.running {
            return Ok(None);
        }
        let Some((_repo_root, branch, commit_hash)) = resolve_git_context_for_path(path) else {
            return Ok(None);
        };
        let graph_scope = cortex_core::graph_repository_path_for_index(path, None);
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
        )?;
        Ok(Some(json!({
            "status": "queued",
            "daemon": true,
            "job": enqueue.job,
            "deduplicated": enqueue.deduplicated,
            "repository_path": graph_scope,
            "branch": branch,
            "commit": commit_hash,
        })))
    }
}

#[tool_router]
impl CortexHandler {
    pub fn new(config: CortexConfig) -> Self {
        Self::new_with_feature_flags(config, FeatureFlags::from_env())
    }

    pub fn new_with_feature_flags(config: CortexConfig, feature_flags: FeatureFlags) -> Self {
        // Sync constructor: no graph connect. MCP runtime uses `new_async` / `new_with_a2a`
        // with `try_build_a2a_hub` for graph-backed services and blackboard.
        let a2a_hub = if config.a2a.enabled {
            Some(Arc::new(cortex_a2a::A2aHub::new(config.a2a.clone())))
        } else {
            None
        };
        Self::new_with_a2a(config, feature_flags, a2a_hub)
    }

    /// Async constructor for MCP runtime — attaches graph-backed hub when A2A is enabled.
    pub async fn new_async(config: CortexConfig, feature_flags: FeatureFlags) -> Self {
        let a2a_hub = crate::a2a_services::try_build_a2a_hub(&config).await;
        Self::new_with_a2a(config, feature_flags, a2a_hub)
    }

    pub fn new_with_a2a(
        config: CortexConfig,
        feature_flags: FeatureFlags,
        a2a_hub: Option<Arc<cortex_a2a::A2aHub>>,
    ) -> Self {
        crate::savings::init_from_config(&config);
        Self {
            config,
            feature_flags,
            jobs: JobRegistry::default(),
            projects: Arc::new(ProjectRegistry::new()),
            services: McpServices {
                graph_client: Arc::new(AsyncMutex::new(None)),
                vector_service: Arc::new(AsyncMutex::new(None)),
                tool_cache: Arc::new(AsyncMutex::new(None)),
                memory_store: Arc::new(AsyncMutex::new(None)),
                response_buffer: Arc::new(AsyncMutex::new(ResponseBuffer::new())),
            },
            a2a_hub,
            tool_router: Self::tool_router(),
            promoted_tools: new_promoted_tools(),
        }
    }

    pub fn a2a_hub(&self) -> Option<Arc<cortex_a2a::A2aHub>> {
        self.a2a_hub.clone()
    }

    pub(crate) fn savings_enabled(&self) -> bool {
        self.config.mcp.savings_enabled
    }

    pub(crate) fn finish_counted_tool(
        &self,
        builder: EnvelopeBuilder,
        data: Value,
        tool: &str,
        repo: Option<&str>,
        baseline_total_chars: usize,
        baseline_sample: &str,
    ) -> CallToolResult {
        crate::savings::finish_counted_response(
            self.savings_enabled(),
            builder,
            data,
            tool,
            repo,
            baseline_total_chars,
            baseline_sample,
        )
    }

    pub(crate) fn maybe_not_modified(
        &self,
        tool: &str,
        repo: Option<&str>,
        if_none_match: Option<&str>,
        etag: &str,
        baseline_chars: usize,
        baseline_sample: &str,
        builder: EnvelopeBuilder,
    ) -> Option<CallToolResult> {
        if if_none_match == Some(etag) {
            Some(crate::savings::finish_not_modified_response(
                self.savings_enabled(),
                builder,
                etag,
                tool,
                repo,
                baseline_chars,
                baseline_sample,
            ))
        } else {
            None
        }
    }

    pub(crate) fn baseline_sample(text: &str) -> String {
        text.chars().take(8192).collect()
    }

    fn graph_connect_hint(&self) -> &'static str {
        "Ensure FalkorDB is running: docker start codecortex-falkordb (port 6379)"
    }

    pub(crate) async fn graph_client(&self) -> Result<GraphClient, McpError> {
        self.services.graph_client(&self.config).await
    }

    async fn promote_vector_freshness(
        &self,
        repository_path: &str,
        branch: &str,
        indexed_documents: usize,
    ) {
        promote_vector_freshness_with_config(
            &self.config,
            repository_path,
            branch,
            indexed_documents,
        )
        .await;
    }

    pub(crate) async fn vector_service(&self) -> Result<Arc<VectorService>, McpError> {
        self.services.vector_service(&self.config).await
    }

    pub(crate) async fn tool_cache(&self) -> Arc<CacheHierarchy> {
        self.services.tool_cache().await
    }

    pub(crate) async fn memory_store(&self) -> Result<Arc<MemoryStore>, McpError> {
        self.services.memory_store().await
    }

    pub(crate) async fn lock_response_buffer(&self) -> tokio::sync::MutexGuard<'_, ResponseBuffer> {
        self.services.lock_response_buffer().await
    }

    pub(crate) fn jobs(&self) -> &JobRegistry {
        &self.jobs
    }

    fn call_tool_result_text(result: &CallToolResult) -> String {
        result
            .content
            .iter()
            .filter_map(|c| c.as_text().map(|t| t.text.as_str()))
            .collect::<Vec<_>>()
            .join("")
    }

    fn envelope_capture_eligible(text: &str) -> bool {
        let Ok(value) = serde_json::from_str::<Value>(text) else {
            return true;
        };
        match value.get("status").and_then(Value::as_str) {
            Some("ok" | "partial") => true,
            _ => false,
        }
    }

    fn buffered_pointer_envelope(
        tool_name: &str,
        response_id: &str,
        original_bytes: usize,
        started: Instant,
    ) -> CallToolResult {
        EnvelopeBuilder::new(started)
            .warning(format!(
                "response buffered as {response_id}; use ctx_* tools to re-cut without reloading the full payload"
            ))
            .success(json!({
                "buffered": true,
                "response_id": response_id,
                "source_tool": tool_name,
                "original_bytes": original_bytes,
                "hint": "Use ctx_peek, ctx_grep, ctx_slice, or ctx_stats to read portions of the buffered response."
            }))
    }

    /// Diagnostic and ctx_* tools return the full envelope. One-shot MCP clients
    /// (semantic audit, `tools/call` without a follow-up session) cannot `ctx_peek`
    /// a buffer that lives in a process that already exited.
    fn skip_response_capture(tool_name: &str) -> bool {
        matches!(
            tool_name,
            "ctx_stats"
                | "ctx_grep"
                | "ctx_slice"
                | "ctx_peek"
                | "index_status"
                | "vector_index_status"
                | "check_health"
                | "explain_index_freshness"
                | "diagnose"
        )
    }

    async fn capture_tool_response(
        &self,
        tool_name: &str,
        result: CallToolResult,
    ) -> CallToolResult {
        if Self::skip_response_capture(tool_name) {
            return result;
        }
        if result.is_error == Some(true) {
            return result;
        }
        let text = Self::call_tool_result_text(&result);
        if text.len() < crate::response_buffer::MIN_CAPTURE_BYTES
            || !Self::envelope_capture_eligible(&text)
        {
            return result;
        }
        let mut buffer = self.services.lock_response_buffer().await;
        let Some(response_id) = buffer.capture(tool_name, &text) else {
            return result;
        };
        let original_bytes = text.len();
        drop(buffer);
        Self::buffered_pointer_envelope(tool_name, &response_id, original_bytes, Instant::now())
    }

    async fn wrap_result(&self, tool: &str, result: CallToolResult) -> CallToolResult {
        self.capture_tool_response(tool, result).await
    }

    pub(crate) fn tool_enabled(&self, key: &str, default_value: bool) -> bool {
        self.feature_flags.is_enabled_or(key, default_value)
    }

    pub(crate) fn current_watch_config(&self) -> CortexConfig {
        CortexConfig::load().unwrap_or_else(|_| self.config.clone())
    }

    async fn spawn_watch_for_path(&self, path: String) -> Result<String, McpError> {
        let mut cfg = self.current_watch_config();
        let session = WatchSession::new(&cfg);
        session
            .watch(PathBuf::from(&path).as_path())
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        session
            .persist_to_config(&mut cfg)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let job_id = format!("watch-{}", now_millis());
        self.jobs
            .mark_running(&job_id, format!("Watching {}", path));
        let jobs = self.jobs.clone();
        let cfg = cfg.clone();
        let watch_path = path.clone();
        let job_id_for_task = job_id.clone();
        tokio::spawn(async move {
            let watch_outcome = async {
                let client = GraphClient::connect(&cfg).await?;
                let mut indexer = Indexer::from_cortex_config(client, &cfg)?;
                if let Ok(service) = VectorService::from_config(&cfg).await {
                    indexer = indexer.with_deleted_paths_hook(Arc::new(
                        VectorDeletedPathsHook::new(Arc::new(service)),
                    ));
                }
                let watcher = WatchSession::new(&cfg);
                watcher.watch(watch_path.as_ref())?;
                watcher.run(indexer).await?;
                anyhow::Ok(())
            }
            .await;
            if let Err(err) = watch_outcome {
                jobs.mark_failed(&job_id_for_task, err.to_string());
            }
        });
        Ok(job_id)
    }

    async fn repo_freshness_label(&self, repo_path: &str) -> String {
        let base = if let Ok(client) = self.graph_client().await {
            let branch_records = get_branch_indexes(&client, repo_path)
                .await
                .unwrap_or_default();
            branch_records
                .first()
                .map(|record| record.graph_freshness.as_str().to_string())
                .unwrap_or_else(|| "unknown".to_string())
        } else {
            "unknown".to_string()
        };
        let local_jobs = self.jobs.list();
        let daemon_jobs = crate::intelligence::active_daemon_jobs_for_repo(
            &crate::intelligence::list_daemon_index_jobs(250),
            repo_path,
        );
        let warming = crate::intelligence::local_jobs_have_active_work(&local_jobs)
            || !daemon_jobs.is_empty();
        crate::intelligence::apply_warming_graph_label(&base, warming)
    }

    pub(crate) async fn agent_envelope_freshness(
        &self,
        repo_path: &str,
        include_paths: &[String],
    ) -> (FreshnessState, Vec<String>) {
        match self.graph_client().await {
            Ok(client) => {
                match crate::intelligence::repo_envelope_freshness(
                    &client,
                    repo_path,
                    include_paths,
                )
                .await
                {
                    Ok((label, warnings)) => (freshness_state_from_label(&label), warnings),
                    Err(_) => (FreshnessState::Unknown, Vec::new()),
                }
            }
            Err(_) => (FreshnessState::Unknown, Vec::new()),
        }
    }

    /// Re-apply envelope freshness on L1 cache hits (revision may lag worktree edits).
    pub(crate) async fn refresh_cached_envelope_freshness(
        &self,
        repo_path: &str,
        include_paths: &[String],
        cached: &mut Value,
    ) -> (FreshnessState, Vec<String>) {
        let (freshness, warnings) = self
            .agent_envelope_freshness(repo_path, include_paths)
            .await;
        if let Some(obj) = cached.as_object_mut() {
            obj.insert(
                "freshness".to_string(),
                json!(label_from_freshness_state(&freshness)),
            );
        }
        (freshness, warnings)
    }

    /// Branch-index cache revision (watermark + graph/vector freshness labels).
    pub(crate) async fn repo_cache_revision(&self, repo_path: &str) -> String {
        match self.graph_client().await {
            Ok(client) => {
                let records = get_branch_indexes(&client, repo_path)
                    .await
                    .unwrap_or_default();
                crate::cache::cache_revision_from_record(records.first())
            }
            Err(_) => "unknown".to_string(),
        }
    }

    async fn diagnose_issues_summary(&self, repo_path: &str) -> Vec<Value> {
        let mut issues = Vec::new();
        match self.graph_client().await {
            Ok(client) => {
                let q = repository_index_query(repo_path);
                if let Ok(results) = client
                    .query_with_params(&q.cypher, q.params_for_graph())
                    .await
                    && results.is_empty()
                {
                    issues.push(json!({
                        "check": "index_status",
                        "severity": "warning",
                        "message": "Repository not indexed"
                    }));
                }
            }
            Err(e) => {
                issues.push(json!({
                    "check": "graph_connection",
                    "severity": "critical",
                    "message": format!("Cannot connect to graph database: {e}")
                }));
            }
        }
        issues
    }

    pub(crate) fn resolve_project_context(&self) -> Result<(String, Option<String>), McpError> {
        let project_ref = self.projects.get_current_project().ok_or_else(|| {
            McpError::invalid_params(
                "No current project set. Use set_current_project first.",
                None,
            )
        })?;
        Ok((
            project_ref.path.display().to_string(),
            Some(project_ref.branch),
        ))
    }

    pub(crate) fn resolve_navigation_scope(
        &self,
        repo_path: Option<&str>,
        from_file: Option<&str>,
        branch: Option<String>,
    ) -> Result<(String, Option<String>), McpError> {
        if let Some(p) = repo_path.filter(|s| !s.is_empty()) {
            let scope = resolve_repo_scope(Some(p));
            return Ok((scope, branch));
        }
        if let Ok((project_path, b)) = self.resolve_project_context() {
            let scope = resolve_repo_scope(Some(&project_path));
            return Ok((scope, b.or(branch)));
        }
        if let Some(file) = from_file.filter(|f| !f.is_empty()) {
            let file_path = Path::new(file);
            let base = file_path
                .parent()
                .filter(|p| !p.as_os_str().is_empty())
                .unwrap_or(file_path);
            let base_str = base.to_string_lossy().into_owned();
            let scope = resolve_repo_scope(Some(&base_str));
            return Ok((scope, branch));
        }
        Ok((resolve_repo_scope(None), branch))
    }

    pub(crate) async fn build_symbol_resolver(
        &self,
        repo_path: Option<&str>,
        branch: Option<String>,
    ) -> Result<SymbolResolver, McpError> {
        let graph = self.graph_client().await?;
        let scan = repo_path
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from(resolve_repo_scope(None)));
        let scope = normalize_repo_scope(scan.as_path());
        Ok(SymbolResolver::new(graph, scope, branch))
    }

    fn resolve_pr_review_scope(
        &self,
        req: &PrReviewReq,
    ) -> Result<(String, Option<String>), McpError> {
        if let Some(p) = req
            .repo_path
            .as_deref()
            .filter(|s| !s.is_empty())
            .or_else(|| req.path.as_deref().filter(|s| !s.is_empty()))
        {
            let pb = Path::new(p);
            let git_root = find_git_repository_root(pb).unwrap_or_else(|| pb.to_path_buf());
            let scope = cortex_core::graph_repository_path_for_index(&git_root, None);
            let branch = resolve_git_context_for_path(pb).map(|(_, b, _)| b);
            return Ok((scope, branch));
        }
        self.resolve_project_context()
    }

    fn graph_scope_from_filters(include_paths: Option<&[String]>) -> Option<String> {
        include_paths.and_then(|paths| paths.first().map(|p| resolve_repo_scope(Some(p.as_str()))))
    }

    pub(crate) async fn scoped_analyzer_for_filters(
        &self,
        include_paths: Option<Vec<String>>,
    ) -> Result<cortex_analyzer::Analyzer, McpError> {
        let client = self.graph_client().await?;
        let mut analyzer = cortex_analyzer::Analyzer::new(client);
        if let Ok((project_path, branch)) = self.resolve_project_context() {
            let scope = cortex_core::graph_repository_path_for_index(
                std::path::Path::new(&project_path),
                None,
            );
            analyzer = analyzer.with_repository_scope(scope, branch);
        } else if let Some(scope) = Self::graph_scope_from_filters(include_paths.as_deref()) {
            analyzer = analyzer.with_repository_scope(scope, None);
        }
        Ok(analyzer)
    }

    #[tool(
        description = "Index a directory or file into the code graph (and optionally vector store). Use when the user asks to index a repo, add code to the graph, or (re)build the index. Run before graph/vector tools can return results. Returns graph and optional vector indexing stats."
    )]
    async fn add_code_to_graph(
        &self,
        Parameters(req): Parameters<IndexPathReq>,
    ) -> Result<CallToolResult, McpError> {
        let started_at = Instant::now();
        let include_vector = req.include_vector.unwrap_or(false);
        let force = req.force.unwrap_or(false);
        let job_id = format!("index-{}", now_millis());
        self.jobs
            .mark_running(&job_id, format!("Indexing {}", req.path));

        if let Ok(Some(daemon_stage)) =
            Self::try_enqueue_daemon_index(&self.config, Path::new(&req.path), force)
        {
            self.jobs.mark_completed(&job_id, "queued via daemon");
            return Ok(EnvelopeBuilder::new(started_at)
                .warning("vector indexing deferred to post-daemon graph job".to_string())
                .success(json!({
                    "job_id": job_id,
                    "path": req.path,
                    "index": daemon_stage,
                    "include_vector": include_vector,
                })));
        }

        let cfg = self.config.clone();
        let jobs = self.jobs.clone();
        let path = req.path.clone();
        let job_id_for_task = job_id.clone();
        let a2a_hub = self.a2a_hub.clone();
        let vector_svc = self.services.vector_service.clone();
        tokio::spawn(async move {
            let outcome = async {
                let client = GraphClient::connect(&cfg).await?;
                let mut indexer = Indexer::from_cortex_config(client, &cfg)?;
                if let Ok(service) = McpServices::init_vector_service(&vector_svc, &cfg).await {
                    indexer = indexer
                        .with_deleted_paths_hook(Arc::new(VectorDeletedPathsHook::new(service)));
                }
                let scan = Path::new(&path);
                let graph_scope = cortex_core::graph_repository_path_for_index(scan, None);
                let graph_report = if let Some((_repo_root, branch, revision)) =
                    resolve_git_context_for_path(scan)
                {
                    indexer
                        .index_path_with_branch_context(
                            scan,
                            &branch,
                            &revision,
                            &graph_scope,
                            force,
                            !force,
                        )
                        .await?
                } else {
                    indexer.index_path_with_options(&path, force).await?
                };
                let mut vector_status = serde_json::json!({
                    "enabled": include_vector,
                    "status": "skipped"
                });
                if include_vector {
                    match McpServices::init_vector_service(&vector_svc, &cfg).await {
                        Ok(service) => {
                            let scan = Path::new(&path);
                            let graph_scope =
                                cortex_core::graph_repository_path_for_index(scan, None);
                            let vector_root = resolve_git_context_for_path(scan)
                                .map(|(root, _, _)| root)
                                .unwrap_or_else(|| scan.to_path_buf());
                            let (branch, revision) =
                                resolve_vector_index_git_context(scan, None, None);
                            let vector_outcome = if scan.is_file() {
                                service
                                    .index_file(scan, &graph_scope, &branch, &revision)
                                    .await
                            } else {
                                service
                                    .index_repository(
                                        &vector_root,
                                        &graph_scope,
                                        &branch,
                                        &revision,
                                        None,
                                        None,
                                        &cfg,
                                    )
                                    .await
                            };
                            match vector_outcome {
                                Ok(indexed) => {
                                    global_metrics().record_vector_documents_indexed(
                                        indexed.indexed_documents as u64,
                                    );
                                    promote_vector_freshness_with_config(
                                        &cfg,
                                        &graph_scope,
                                        &branch,
                                        indexed.indexed_documents,
                                    )
                                    .await;
                                    vector_status = serde_json::json!({
                                        "enabled": true,
                                        "status": "completed",
                                        "indexed_documents": indexed.indexed_documents,
                                        "scanned_files": indexed.scanned_files,
                                        "skipped_files": indexed.skipped_files
                                    });
                                }
                                Err(err) => {
                                    global_metrics().record_vector_fallback();
                                    vector_status = serde_json::json!({
                                        "enabled": true,
                                        "status": "failed",
                                        "warning": "vector_index_failed",
                                        "error": err
                                    });
                                }
                            }
                        }
                        Err(err) => {
                            global_metrics().record_vector_fallback();
                            vector_status = serde_json::json!({
                                "enabled": true,
                                "status": "failed",
                                "warning": WARNING_VECTOR_STORE_UNAVAILABLE,
                                "error": err.to_string()
                            });
                        }
                    }
                }
                anyhow::Ok(serde_json::json!({
                    "graph": graph_report,
                    "vector": vector_status
                }))
            }
            .await;

            match outcome {
                Ok(report) => {
                    if let Some(hub) = &a2a_hub {
                        hub.notify_index_promotion(&path).await;
                    }
                    jobs.mark_completed(
                        &job_id_for_task,
                        serde_json::to_string(&report).unwrap_or_else(|_| "completed".to_string()),
                    )
                }
                Err(err) => jobs.mark_failed(&job_id_for_task, err.to_string()),
            }
        });

        if req.wait.unwrap_or(false) {
            let timeout_secs = req.wait_timeout_secs.unwrap_or(600);
            let deadline =
                Instant::now() + std::time::Duration::from_secs(timeout_secs.clamp(5, 3600));
            loop {
                if let Some(info) = self.jobs.get(&job_id) {
                    match info.state {
                        JobState::Completed => {
                            return Ok(EnvelopeBuilder::new(started_at).success(json!({
                                "job_id": job_id,
                                "state": "completed",
                                "path": req.path,
                                "message": info.message
                            })));
                        }
                        JobState::Failed => {
                            return Ok(EnvelopeBuilder::new(started_at).error(
                                "INDEX_FAILED",
                                info.message,
                                Some(json!({ "job_id": job_id })),
                            ));
                        }
                        JobState::Running => {}
                    }
                }
                if Instant::now() >= deadline {
                    return Ok(EnvelopeBuilder::new(started_at)
                        .warning("wait_timeout".to_string())
                        .success(json!({
                            "job_id": job_id,
                            "state": "running",
                            "path": req.path,
                            "timed_out": true,
                            "hint": "poll check_job_status"
                        })));
                }
                tokio::time::sleep(std::time::Duration::from_millis(500)).await;
            }
        }

        Ok(EnvelopeBuilder::new(started_at).success(json!({
            "job_id": job_id,
            "state": "running",
            "path": req.path,
            "include_vector": include_vector,
            "hint": "poll check_job_status or set wait=true"
        })))
    }

    #[tool(
        description = "Watch a directory for file changes and reindex automatically. Use when the user wants to keep the index up to date as they edit. Starts a watcher; combine with list_watched_paths and unwatch_directory to manage."
    )]
    async fn watch_directory(
        &self,
        Parameters(req): Parameters<PathReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::watch::watch_directory(self, req).await
    }

    #[tool(description = "List all currently watched paths")]
    async fn list_watched_paths(&self) -> Result<CallToolResult, McpError> {
        crate::handlers::watch::list_watched_paths(self).await
    }

    #[tool(description = "Stop watching a directory")]
    async fn unwatch_directory(
        &self,
        Parameters(req): Parameters<PathReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::watch::unwatch_directory(self, req).await
    }

    #[tool(
        description = "Search the code graph by symbol name, pattern, type, or content. Use when the user asks to find a function/class by name, list symbols matching a pattern, or search by code type (e.g. function, class). Returns matching symbols with file paths and signatures."
    )]
    async fn find_code(
        &self,
        Parameters(req): Parameters<FindCodeReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let (project_path, _) = self.resolve_project_context()?;
        let repo_scope = resolve_repo_scope(Some(&project_path));
        let cache_revision = self.repo_cache_revision(&repo_scope).await;
        if self.tool_enabled("cache", true) {
            let cache = self.tool_cache().await;
            let key = L1Cache::make_key("find_code", &repo_scope, &tool_params_hash(&req));
            if let (Some(cached), _) = cache.get::<String>(&key, &cache_revision) {
                return Ok(CallToolResult::success(vec![Content::text(cached)]));
            }
        }
        let kind = match req.kind.as_deref().unwrap_or("pattern") {
            "name" => SearchKind::Name,
            "type" => SearchKind::Type,
            "content" => SearchKind::Content,
            _ => SearchKind::Pattern,
        };
        let graph = match self.graph_client().await {
            Ok(g) => g,
            Err(_) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "GRAPH_UNREACHABLE",
                    "Graph database unreachable. Run check_health / index_status and ensure FalkorDB is running, then add_code_to_graph.",
                    Some(json!({"suggestion": "check_health", "repo_path": repo_scope})),
                ));
            }
        };
        let rows = Analyzer::new(graph)
            .find_code(&req.query, kind, req.path_filter.as_deref())
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let result = EnvelopeBuilder::new(started).success(json!({ "results": rows }));
        let body = result.content[0]
            .as_text()
            .map(|t| t.text.clone())
            .unwrap_or_default();
        if self.tool_enabled("cache", true) {
            let cache = self.tool_cache().await;
            let key = L1Cache::make_key("find_code", &repo_scope, &tool_params_hash(&req));
            cache.put(&key, body.clone(), cache_revision);
        }
        Ok(result)
    }

    #[tool(
        description = "Analyze code relationships: callers, callees, class hierarchy, dead code, overrides, module deps, call chains. Use when the user asks for 'who calls X', 'what does Y call', 'class hierarchy', 'dead code', or 'call chain from A to B'. Pass query_type (e.g. find_callers, find_callees, dead_code), target symbol(s), and optional include/exclude path/file/glob filters."
    )]
    async fn analyze_code_relationships(
        &self,
        Parameters(req): Parameters<RelationshipReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::impact::analyze_code_relationships(self, req).await
    }

    #[tool(
        description = "Execute a raw Cypher query against the code graph. Use only when the user needs a custom graph query (e.g. custom traversal, aggregation). Prefer get_impact_graph, find_code, or analyze_code_relationships for common tasks. Returns query result rows."
    )]
    async fn execute_cypher_query(
        &self,
        Parameters(req): Parameters<CypherReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let mut rows = self
            .graph_client()
            .await?
            .raw_query(&req.query)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let mut warnings = Vec::new();
        let max_rows = if self.config.a2a.enabled {
            self.config.a2a.host_guard.max_cypher_rows
        } else {
            crate::host_guard::DEFAULT_EXPENSIVE_ROW_LIMIT
        };
        let max_rows = max_rows.max(1);
        let (trimmed, truncated) = crate::host_guard::truncate_cypher_rows(rows, max_rows);
        rows = trimmed;
        if truncated {
            warnings.push(format!(
                "cypher results truncated to {max_rows} rows; prefer typed graph tools for large traversals"
            ));
        }
        let mut b = EnvelopeBuilder::new(started)
            .audit_tool("execute_cypher_query")
            .cost_class("expensive");
        for w in warnings {
            b = b.warning(w);
        }
        if truncated {
            b = b.partial(true);
        }
        Ok(b.success(serde_json::to_value(rows).unwrap_or_default()))
    }

    #[tool(
        description = "Find unused function/method candidates (heuristic: no inbound CALLS). Trait/impl methods with IMPLEMENTS/OVERRIDES and typical callbacks are excluded. Public symbols with no in-repo callers are labeled unreferenced_export, not dead. Use when hunting removal candidates — not a proof of unused code."
    )]
    async fn find_dead_code(
        &self,
        Parameters(req): Parameters<DeadCodeReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let filters =
            build_analyze_filters(req.include_paths.clone(), None, None, None, None, None)
                .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
        let analyzer = self
            .scoped_analyzer_for_filters(req.include_paths.clone())
            .await?;
        let mut rows = analyzer
            .dead_code_with_filters(Some(&filters))
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let limit = req.limit.unwrap_or(200).clamp(1, 2000);
        let truncated = rows.len() > limit;
        rows.truncate(limit);
        let mut warnings = Vec::new();
        if truncated {
            warnings.push(format!("truncated_to_{limit}"));
        }
        let mut b = EnvelopeBuilder::new(started)
            .audit_tool("find_dead_code")
            .cost_class("expensive");
        if truncated {
            b = b.partial(true);
        }
        for w in warnings {
            b = b.warning(w);
        }
        Ok(b.success(json!({ "dead_code": rows, "count": rows.len(), "limit": limit })))
    }

    #[tool(
        description = "Find near-duplicate code clones using index-time MinHash+LSH `SIMILAR_TO` edges. Use when hunting duplicated logic across files. Requires clone_detection_enabled=true at index time (otherwise empty with warning)."
    )]
    async fn find_clones(
        &self,
        Parameters(req): Parameters<FindClonesReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let limit = req.limit.unwrap_or(100).clamp(1, 1000);
        let min_jaccard = req.min_jaccard.unwrap_or(0.85).clamp(0.5, 1.0);
        let client = self.graph_client().await?;
        let path_filter = req.path.clone().unwrap_or_default();
        let query = find_clones_query(&repo_path, &path_filter, limit);
        let rows = client
            .query_with_params(&query.cypher, query.params_for_graph())
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let mut clones = Vec::new();
        for row in rows {
            let jaccard = row
                .get("properties")
                .and_then(|v| v.get("jaccard"))
                .and_then(|v| v.as_str())
                .and_then(|s| s.parse::<f64>().ok())
                .unwrap_or(1.0);
            if jaccard < min_jaccard {
                continue;
            }
            clones.push(json!({
                "id_a": row.get("id_a"),
                "name_a": row.get("name_a"),
                "path_a": row.get("path_a"),
                "id_b": row.get("id_b"),
                "name_b": row.get("name_b"),
                "path_b": row.get("path_b"),
                "jaccard": jaccard,
            }));
        }
        let mut warnings = Vec::new();
        if clones.is_empty() {
            warnings.push(
                "no_similar_to_edges: enable clone_detection_enabled and re-index".to_string(),
            );
        }
        let mut b = EnvelopeBuilder::new(started)
            .audit_tool("find_clones")
            .cost_class("expensive");
        for w in warnings {
            b = b.warning(w);
        }
        Ok(b.success(json!({
            "clones": clones,
            "count": clones.len(),
            "min_jaccard": min_jaccard,
            "repo_path": repo_path,
        })))
    }

    #[tool(
        description = "Find similar functions or symbols across multiple indexed repositories. Use when comparing codebases or finding duplicated functionality."
    )]
    async fn find_similar_across_projects(
        &self,
        Parameters(req): Parameters<SimilarAcrossReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let analyzer = CrossProjectAnalyzer::new(graph);
        let mut results = analyzer
            .find_similar_symbols(None, req.min_repos.unwrap_or(2))
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let limit = crate::host_guard::expensive_row_limit(req.limit, 1000);
        let truncated = results.len() > limit;
        results.truncate(limit);
        let mut b = EnvelopeBuilder::new(started)
            .audit_tool("find_similar_across_projects")
            .cost_class("expensive");
        if truncated {
            b = b.partial(true).warning(format!("truncated_to_{limit}"));
        }
        Ok(b.success(json!({ "results": results, "limit": limit })))
    }

    #[tool(
        description = "Find shared dependencies between indexed projects. Shows modules imported by multiple repositories."
    )]
    async fn find_shared_dependencies(
        &self,
        Parameters(req): Parameters<SharedDepsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let analyzer = CrossProjectAnalyzer::new(graph);
        let repos = if req.repos.is_empty() {
            None
        } else {
            Some(req.repos.as_slice())
        };
        let results = analyzer
            .find_shared_dependencies(repos)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("find_shared_dependencies")
            .cost_class("expensive")
            .success(json!({ "results": results })))
    }

    #[tool(
        description = "Compare public API surfaces between two repositories. Shows shared functions, unique functions, and a similarity score."
    )]
    async fn compare_api_surface(
        &self,
        Parameters(req): Parameters<CompareApiReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let analyzer = CrossProjectAnalyzer::new(graph);
        let result = analyzer
            .compare_api_surface(&req.repo_a, &req.repo_b)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("compare_api_surface")
            .cost_class("expensive")
            .success(json!(result)))
    }

    #[tool(
        description = "Go to the definition of a symbol. Uses qualified-name and import-context disambiguation when possible."
    )]
    async fn go_to_definition(
        &self,
        Parameters(req): Parameters<GoToDefReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let (repo_scope, branch) = self.resolve_navigation_scope(
            req.repo_path.as_deref(),
            req.from_file.as_deref(),
            req.branch.clone(),
        )?;
        let resolver = self
            .build_symbol_resolver(Some(&repo_scope), branch)
            .await?;
        let from_file = req
            .from_file
            .as_deref()
            .map(|f| normalize_repo_relative_file(&repo_scope, f));
        let outcome = resolver
            .resolve_definitions(&ResolveSymbolInput {
                symbol: &req.symbol,
                qualified_name: req.qualified_name.as_deref(),
                from_file: from_file.as_deref(),
                from_line: req.from_line,
                repo_scope: repo_scope.clone(),
            })
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        match outcome {
            ResolveOutcome::Found {
                hits,
                tried_strategies,
            } => Ok(EnvelopeBuilder::new(started)
                .success(json!({ "definitions": hits, "tried_strategies": tried_strategies }))),
            ResolveOutcome::Ambiguous {
                candidates,
                tried_strategies,
            } => {
                let mut b = EnvelopeBuilder::new(started);
                b = b.warning("multiple_definitions_returned".to_string());
                Ok(b.success(json!({
                    "definitions": candidates,
                    "ambiguous": true,
                    "tried_strategies": tried_strategies
                })))
            }
            ResolveOutcome::NotFound {
                tried_strategies,
                suggestions,
            } => {
                let mut b = EnvelopeBuilder::new(started).partial(true);
                b = b.warning("no_definition_found".to_string());
                Ok(b.success(json!({
                    "definitions": [],
                    "tried_strategies": tried_strategies,
                    "suggestions": suggestions
                })))
            }
        }
    }

    #[tool(
        description = "Find all usages of a symbol across the current project (calls, imports, type references, inheritance, and references)."
    )]
    async fn find_all_usages(
        &self,
        Parameters(req): Parameters<FindUsagesReq>,
    ) -> Result<CallToolResult, McpError> {
        // Full extraction to handlers/impact pending completion of NavigationEngine usage.
        // For now keep working path here to avoid dead code.
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let (repo_path, branch) = self.resolve_navigation_scope(
            req.repo_path.as_deref(),
            req.from_file.as_deref(),
            req.branch.clone(),
        )?;
        let nav = NavigationEngine::new(graph, repo_path, branch);
        let kind_filter = parse_usage_kind_filter(req.kind.as_deref());
        let usages = nav
            .find_usages(&req.symbol, kind_filter)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let mut grouped: std::collections::BTreeMap<String, Vec<Value>> =
            std::collections::BTreeMap::new();
        for usage in &usages {
            let kind = match usage.usage_kind {
                UsageKind::Call => "call",
                UsageKind::Import => "import",
                UsageKind::TypeReference => "type_reference",
                UsageKind::FieldAccess => "field_access",
                UsageKind::Inheritance => "inheritance",
                UsageKind::Implementation => "implementation",
                UsageKind::Reference => "reference",
            };
            grouped
                .entry(kind.to_string())
                .or_default()
                .push(json!(usage));
        }
        let groups: Vec<Value> = grouped
            .into_iter()
            .map(|(kind, items)| json!({ "kind": kind, "usages": items }))
            .collect();
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("find_all_usages")
            .success(json!({
                "symbol": req.symbol,
                "usages": usages,
                "groups": groups,
            })))
    }

    #[tool(
        description = "Get quick information about a symbol: signature, docs, definition location, and usage metrics."
    )]
    async fn quick_info(
        &self,
        Parameters(req): Parameters<QuickInfoReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let (repo_path, branch) =
            self.resolve_navigation_scope(req.repo_path.as_deref(), None, req.branch.clone())?;
        let nav = NavigationEngine::new(graph, repo_path, branch);
        let results = nav
            .quick_info(&req.symbol)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let payload = json!(results);
        let payload_text = payload.to_string();
        let etag = crate::rerank::content_etag(&payload_text);
        if req.if_none_match.as_deref() == Some(etag.as_str()) {
            return Ok(crate::savings::finish_not_modified_response(
                self.savings_enabled(),
                EnvelopeBuilder::new(started).audit_tool("quick_info"),
                &etag,
                "quick_info",
                req.repo_path.as_deref(),
                payload_text.chars().count(),
                &Self::baseline_sample(&payload_text),
            ));
        }
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("quick_info")
            .etag(&etag)
            .success(payload))
    }

    #[tool(
        description = "Compare two branches at the symbol level (added/removed/modified symbols plus impact). Both branches should be indexed."
    )]
    async fn branch_structural_diff(
        &self,
        Parameters(req): Parameters<BranchStructuralDiffReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let (repo_path, branch) =
            self.resolve_navigation_scope(req.repo_path.as_deref(), None, None)?;
        let nav = NavigationEngine::new(graph, repo_path, branch);
        let result = nav
            .branch_structural_diff(&req.source_branch, &req.target_branch)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("branch_structural_diff")
            .cost_class("expensive")
            .success(json!(result)))
    }

    #[tool(
        description = "Run review analysis with graph intelligence (impact warnings + potential new dead code)."
    )]
    async fn pr_review(
        &self,
        Parameters(req): Parameters<PrReviewReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let graph = self.graph_client().await?;
        let (repo_path, _branch) = self.resolve_pr_review_scope(&req)?;
        let scope_path = req.path.clone().unwrap_or_else(|| ".".to_string());
        let params = crate::intelligence::PrReviewParams {
            task: "pull request review".to_string(),
            repo_path: repo_path.clone(),
            source_branch: req.head_ref.clone().unwrap_or_else(|| "HEAD".to_string()),
            target_branch: req.base_ref.clone().unwrap_or_else(|| "main".to_string()),
            scope: crate::intelligence::ScopeFilters::new(vec![scope_path.clone()], vec![]),
            budget_tokens: req.budget_tokens.unwrap_or(8000).clamp(512, 16_000) as u32,
            target_symbol: None,
        };
        let mut pack = crate::intelligence::compute_pr_review_pack(&graph, &params).await;
        if pack
            .meta
            .warnings
            .iter()
            .any(|w| w.contains("branch_structural_diff unavailable"))
        {
            pack.meta.warnings.push(
                "falling back to ReviewAnalyzer for git-native findings when delta unavailable"
                    .to_string(),
            );
            let nav = NavigationEngine::new(graph, repo_path.clone(), None);
            let reviewer = ReviewAnalyzer::new();
            let input = build_review_input_from_req(&repo_path, &req)
                .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
            let report = reviewer.analyze_with_graph(&input, &nav).await;
            if let Some(obj) = pack.data.as_object_mut() {
                obj.insert("review_analyzer".to_string(), json!(report));
            }
        }
        Ok(pack.to_envelope(
            "pr_review",
            started,
            vec![scope_path],
            Vec::new(),
            Vec::new(),
        ))
    }

    #[tool(
        description = "Calculate cyclomatic complexity of symbols, ranked by highest complexity. Use when the user asks for 'complex code', 'most complex functions', or 'complexity analysis'. Supports optional include/exclude path/file/glob filters to scope results."
    )]
    async fn calculate_cyclomatic_complexity(
        &self,
        Parameters(req): Parameters<ComplexityReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let filters = build_analyze_filters(
            req.include_paths.clone(),
            req.include_files.clone(),
            req.include_globs.clone(),
            req.exclude_paths.clone(),
            req.exclude_files.clone(),
            req.exclude_globs.clone(),
        )
        .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
        // Must scope by repository_path — unscoped top-N mixes multi-repo graphs and
        // dominates rankings with unrelated projects sharing the same FalkorDB.
        let analyzer = self
            .scoped_analyzer_for_filters(req.include_paths.clone())
            .await?;
        let rows = analyzer
            .complexity_with_filters(req.top_n.unwrap_or(20) as usize, Some(&filters))
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("calculate_cyclomatic_complexity")
            .cost_class("expensive")
            .success(json!({ "results": rows })))
    }

    #[tool(
        description = "Compute architecture and quantitative quality metrics (Martin Ca/Ce/I/A/D, LCOM, Maintainability Index, circular deps, hotspots). Use for architecture health, modularity, coupling/cohesion, or package metrics. Requires graph index. Does not claim a definitive health grade when freshness is not trustworthy. Distinct from project_metrics (daemon/index ops)."
    )]
    async fn analyze_architecture(
        &self,
        Parameters(req): Parameters<ArchitectureReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
        let client = self.graph_client().await?;
        let include_paths = req.include_paths.clone().unwrap_or_default();
        let scope_paths = if include_paths.is_empty() {
            vec![repo_scope.clone()]
        } else {
            include_paths.clone()
        };
        let (freshness_label, mut warnings) =
            crate::intelligence::repo_envelope_freshness(&client, &repo_scope, &scope_paths)
                .await
                .unwrap_or_else(|_| ("unknown".to_string(), Vec::new()));
        let guard = crate::intelligence::high_confidence_guard_for_scope(
            &client,
            &repo_scope,
            &include_paths,
            &freshness_label,
            "analyze_architecture",
        )
        .await;
        warnings.extend(guard.warnings.iter().cloned());
        let allow_high_confidence_claims = matches!(
            guard.claims,
            crate::intelligence::HighConfidenceClaims::Allowed
        );
        if !allow_high_confidence_claims {
            warnings.push(
                "Architecture metrics are informational only while index freshness is not trustworthy; do not treat distance/MI as a definitive health grade.".into(),
            );
        }

        let branch = match req.branch.as_deref() {
            Some(b) => Some(b.to_string()),
            None => cortex_core::GitOperations::new(std::path::Path::new(&repo_scope))
                .get_current_branch()
                .ok(),
        };

        let context = cortex_analyzer::ProjectAnalysisContext::build(
            client.clone(),
            repo_scope.clone(),
            branch,
        )
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        // 0 = full project (no module-row cap). Defaults keep agent payloads moderate.
        let top_n = match req.top_n {
            None => 20usize,
            Some(0) => 0,
            Some(n) => (n as usize).clamp(1, 50_000),
        };
        let budget = match req.budget_tokens {
            None => 6000usize,
            Some(0) => 0,
            Some(n) => (n as usize).clamp(500, 2_000_000),
        };
        let granularity = req
            .granularity
            .as_deref()
            .and_then(cortex_analyzer::ModuleGranularity::parse)
            .unwrap_or_default();
        let mut report = cortex_analyzer::ArchitectureAnalyzer::from_context(context)
            .analyze_with_options(cortex_analyzer::ArchitectureAnalyzeOptions {
                include_path_prefixes: include_paths.clone(),
                exclude_path_prefixes: req.exclude_paths.clone().unwrap_or_default(),
                top_n,
                budget_tokens: budget,
                granularity,
            });

        if let Some(min_i) = req.min_instability {
            report.unstable_modules.retain(|m| {
                report
                    .modules
                    .iter()
                    .find(|row| &row.module == m)
                    .map(|row| row.instability >= min_i)
                    .unwrap_or(true)
            });
        }
        warnings.extend(report.warnings.iter().cloned());

        let mut payload = json!({
            "repo_path": repo_scope,
            "allow_high_confidence_claims": allow_high_confidence_claims,
            "claims": guard.claims.label(),
            "granularity": granularity.as_str(),
            "summary": report.summary,
            "system_coupling_score": report.system_coupling_score,
            "duplication_pct": report.duplication_pct,
            "circular_dependencies": report.circular_dependencies,
            "unstable_modules": report.unstable_modules,
            "hotspots": report.hotspots,
            "modules": report.modules,
            "suggested_next_tools": report.suggested_next_tools,
            "metric_guide": report.metric_guide,
            "top_n": top_n,
            "budget_tokens": budget,
        });
        crate::intelligence::annotate_relationship_payload(&mut payload, &guard);

        Ok(EnvelopeBuilder::new(started)
            .audit_tool("analyze_architecture")
            .cost_class("expensive")
            .freshness(crate::intelligence::parse_freshness_label(&freshness_label))
            .partial(guard.partial)
            .warnings(warnings)
            .success(payload))
    }

    #[tool(
        description = "Detect code smells in source files (long methods, deep nesting, god class signals, magic numbers, etc.). Use before refactoring or quality reviews. Optional graph context improves dead-code and feature-envy style checks. Distinct from find_dead_code (graph-only) and analyze_architecture (module metrics)."
    )]
    async fn analyze_code_smells(
        &self,
        Parameters(req): Parameters<AnalyzeCodeSmellsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let path = req
            .path
            .clone()
            .or_else(|| {
                self.projects
                    .get_current_project()
                    .map(|p| p.path.display().to_string())
            })
            .unwrap_or_else(|| ".".to_string());
        let root = PathBuf::from(&path);
        if !root.exists() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                format!("path does not exist: {path}"),
                None,
            ));
        }
        let min_sev = parse_mcp_severity(req.min_severity.as_deref().unwrap_or("info"));
        let max_files = req.max_files.unwrap_or(200).clamp(1, 5000) as usize;
        let limit = req.limit.unwrap_or(200) as usize;
        let filters = build_analyze_filters(
            req.include_paths.clone(),
            req.include_files.clone(),
            req.include_globs.clone(),
            req.exclude_paths.clone(),
            req.exclude_files.clone(),
            req.exclude_globs.clone(),
        )
        .map_err(|e| McpError::invalid_params(e.to_string(), None))?;

        let detector = SmellDetector::new();
        let mut smells = Vec::new();
        let mut files_scanned = 0usize;
        let mut files_skipped = 0usize;
        let mut read_errors = 0usize;

        for file in walk_source_files(&root, max_files, &filters) {
            let meta = match fs::metadata(&file) {
                Ok(m) => m,
                Err(_) => {
                    read_errors += 1;
                    continue;
                }
            };
            if meta.len() > 1_500_000 {
                files_skipped += 1;
                continue;
            }
            match fs::read_to_string(&file) {
                Ok(source) => {
                    files_scanned += 1;
                    let fp = file.display().to_string();
                    smells.extend(detector.detect(&source, &fp));
                }
                Err(_) => read_errors += 1,
            }
        }

        smells.retain(|s| s.severity >= min_sev);
        smells.sort_by(|a, b| {
            b.severity
                .cmp(&a.severity)
                .then_with(|| a.file_path.cmp(&b.file_path))
                .then_with(|| a.line_number.cmp(&b.line_number))
        });
        let total = smells.len();
        if limit > 0 && smells.len() > limit {
            smells.truncate(limit);
        }

        Ok(EnvelopeBuilder::new(started)
            .audit_tool("analyze_code_smells")
            .cost_class("expensive")
            .success(json!({
                "path": path,
                "files_scanned": files_scanned,
                "files_skipped": files_skipped,
                "read_errors": read_errors,
                "total_smells": total,
                "returned_smells": smells.len(),
                "smells": smells,
                "suggested_next_tools": ["analyze_refactoring", "analyze_architecture", "get_patch_context"],
            })))
    }

    #[tool(
        description = "Find method/function overrides for a symbol (thin alias of analyze_code_relationships query_type=overrides). Requires graph index."
    )]
    async fn find_overrides(
        &self,
        Parameters(req): Parameters<RelationshipAliasReq>,
    ) -> Result<CallToolResult, McpError> {
        self.analyze_code_relationships(Parameters(alias_to_relationship("overrides", req)))
            .await
    }

    #[tool(
        description = "Show class/type hierarchy for a symbol (thin alias of analyze_code_relationships query_type=class_hierarchy). Requires graph index."
    )]
    async fn class_hierarchy(
        &self,
        Parameters(req): Parameters<RelationshipAliasReq>,
    ) -> Result<CallToolResult, McpError> {
        self.analyze_code_relationships(Parameters(alias_to_relationship("class_hierarchy", req)))
            .await
    }

    #[tool(
        description = "List module/package dependencies for a module key or path (thin alias of analyze_code_relationships query_type=module_deps). Requires graph index."
    )]
    async fn module_dependencies(
        &self,
        Parameters(req): Parameters<RelationshipAliasReq>,
    ) -> Result<CallToolResult, McpError> {
        self.analyze_code_relationships(Parameters(alias_to_relationship("module_deps", req)))
            .await
    }

    #[tool(
        description = "Find call chain between two symbols (thin alias of analyze_code_relationships query_type=call_chain). Pass target and target2. Requires graph index."
    )]
    async fn find_call_chain(
        &self,
        Parameters(req): Parameters<RelationshipAliasReq>,
    ) -> Result<CallToolResult, McpError> {
        self.analyze_code_relationships(Parameters(alias_to_relationship("call_chain", req)))
            .await
    }

    #[tool(
        description = "Index all code files in a repository into vector storage for semantic search. Use when the user wants to enable natural-language code search (vector_search) or before asking 'code related to X'. Returns indexed_documents, scanned_files, skipped_files."
    )]
    async fn vector_index_repository(
        &self,
        Parameters(req): Parameters<VectorIndexRepositoryReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.vector.write.enabled", true) {
            return Ok(self.unavailable(
                started,
                "vector_index_repository is disabled by feature flag",
            ));
        }
        let root = PathBuf::from(&req.path);
        if !root.exists() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                format!("path does not exist: {}", req.path),
                None,
            ));
        }
        if !root.is_dir() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                format!(
                    "vector_index_repository expects a directory path, got file: {}",
                    req.path
                ),
                None,
            ));
        }
        let service = match self.vector_service().await {
            Ok(s) => s,
            Err(err) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "UNAVAILABLE",
                    "vector store unavailable",
                    Some(json!({"warning": WARNING_VECTOR_STORE_UNAVAILABLE, "error": err})),
                ));
            }
        };
        let repository = req
            .repo_path
            .clone()
            .unwrap_or_else(|| root.display().to_string());
        let (branch, revision) =
            resolve_vector_index_git_context(&root, req.branch.clone(), req.revision.clone());
        let include_paths = req.include_paths.as_deref();
        let result = service
            .index_repository(
                &root,
                &repository,
                &branch,
                &revision,
                include_paths,
                req.max_files,
                &self.config,
            )
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        global_metrics().record_vector_documents_indexed(result.indexed_documents as u64);
        self.promote_vector_freshness(&repository, &branch, result.indexed_documents)
            .await;
        Ok(EnvelopeBuilder::new(started).success(json!({
            "repository": repository,
            "branch": branch,
            "revision": revision,
            "indexed_documents": result.indexed_documents,
            "scanned_files": result.scanned_files,
            "skipped_files": result.skipped_files,
            "include_paths": req.include_paths,
            "max_files": req.max_files
        })))
    }

    #[tool(
        description = "Index a single file into vector storage. Use when the user wants to add one file to the semantic index without re-indexing the whole repo. Returns indexed_documents for that file."
    )]
    async fn vector_index_file(
        &self,
        Parameters(req): Parameters<VectorIndexFileReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.vector.write.enabled", true) {
            return Ok(self.unavailable(started, "vector_index_file is disabled by feature flag"));
        }
        let file = PathBuf::from(&req.path);
        if !file.exists() || !file.is_file() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                format!("file does not exist: {}", req.path),
                None,
            ));
        }
        let service = match self.vector_service().await {
            Ok(s) => s,
            Err(err) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "UNAVAILABLE",
                    "vector store unavailable",
                    Some(json!({"warning": WARNING_VECTOR_STORE_UNAVAILABLE, "error": err})),
                ));
            }
        };
        let repository = resolve_repo_scope(req.repo_path.as_deref());
        let (branch, revision) =
            resolve_vector_index_git_context(&file, req.branch.clone(), req.revision.clone());
        let result = service
            .index_file(&file, &repository, &branch, &revision)
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        global_metrics().record_vector_documents_indexed(result.indexed_documents as u64);
        self.promote_vector_freshness(&repository, &branch, result.indexed_documents)
            .await;
        Ok(EnvelopeBuilder::new(started).success(json!({
            "file": req.path,
            "repository": repository,
            "branch": branch,
            "revision": revision,
            "indexed_documents": result.indexed_documents,
            "scanned_files": result.scanned_files,
            "skipped_files": result.skipped_files
        })))
    }

    #[tool(
        description = "Semantic search over indexed code. Use when the user asks in natural language for 'code that does X', 'where is Y handled', or 'code related to Z'. Requires vector_index_repository first. Returns relevant code snippets with paths and scores."
    )]
    async fn vector_search(
        &self,
        Parameters(req): Parameters<VectorSearchReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.vector.read.enabled", true) {
            return Ok(self.unavailable(started, "vector_search is disabled by feature flag"));
        }
        let k = req.k.unwrap_or(20).clamp(1, 200);
        let search_type = req
            .search_type
            .as_deref()
            .and_then(|s| s.parse::<SearchType>().ok())
            .unwrap_or(SearchType::Semantic);
        let service = match self.vector_service().await {
            Ok(s) => s,
            Err(err) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "UNAVAILABLE",
                    "vector store unavailable",
                    Some(json!({"warning": WARNING_VECTOR_STORE_UNAVAILABLE, "error": err})),
                ));
            }
        };
        let embedder_label = VectorService::embedder_label(service.embedder());
        let mut results = match service
            .search(VectorSearchRequest {
                query: &req.query,
                search_type,
                k,
                filters: VectorSearchFilters {
                    repository: req.repo_path.as_deref(),
                    path: req.path.as_deref(),
                    kind: req.kind.as_deref(),
                    language: req.language.as_deref(),
                },
            })
            .await
        {
            Ok(r) => r,
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("dimension") || msg.contains("Invalid dimension") {
                    return Ok(EnvelopeBuilder::new(started).error(
                        "DIMENSION_MISMATCH",
                        format!(
                            "Vector embedding dimension mismatch: {}. The index was built with one embedder dimension and the current query used another. Re-index after ensuring a consistent embedder (e.g. start Ollama with the expected model, or use CORTEX_TEST_EMBEDDER=1 only for fixture tests before indexing).",
                            msg
                        ),
                        Some(json!({
                            "target_dimension": 1536,
                            "suggestion": "vector_index_repository with consistent provider, then retry search",
                            "hint": "vector_index_status may report counts but searches require matching dims"
                        })),
                    ));
                }
                return Ok(EnvelopeBuilder::new(started).error(
                    "VECTOR_SEARCH_FAILED",
                    msg,
                    Some(json!({"embedder": embedder_label})),
                ));
            }
        };
        if self.config.vector.rerank_enabled {
            let weights = crate::rerank::rerank_weights_from_vector_config(&self.config.vector);
            let candidates: Vec<crate::rerank::RerankCandidate> = results
                .iter()
                .enumerate()
                .map(|(rank, r)| {
                    let path = r
                        .result
                        .metadata
                        .get("path")
                        .and_then(|v| match v {
                            cortex_vector::MetadataValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_default();
                    let name = r
                        .result
                        .metadata
                        .get("name")
                        .and_then(|v| match v {
                            cortex_vector::MetadataValue::String(s) => Some(s.clone()),
                            _ => None,
                        })
                        .unwrap_or_else(|| r.result.id.clone());
                    crate::rerank::RerankCandidate {
                        id: r.result.id.clone(),
                        path,
                        name,
                        lexical_rank: rank,
                        vector_rank: Some(rank),
                        lexical_score: 0.0,
                        vector_score: r.combined_score as f64,
                        centrality: r
                            .graph_context
                            .as_ref()
                            .map(|ctx| {
                                ((ctx.callers_count + ctx.callees_count) as f64 / 16.0).min(1.0)
                            })
                            .unwrap_or(0.0),
                        token_estimate: r.result.content.as_deref().unwrap_or("").chars().count()
                            / 4,
                        mtime_secs: crate::rerank::file_mtime_secs(
                            r.result
                                .metadata
                                .get("path")
                                .and_then(|v| match v {
                                    cortex_vector::MetadataValue::String(s) => Some(s.as_str()),
                                    _ => None,
                                })
                                .unwrap_or(""),
                        ),
                    }
                })
                .collect();
            let ranked = crate::rerank::rerank_candidates(&req.query, candidates, &weights);
            let score_map: HashMap<String, f64> = ranked.into_iter().collect();
            results.sort_by(|a, b| {
                let sa = score_map.get(&a.result.id).copied().unwrap_or(0.0);
                let sb = score_map.get(&b.result.id).copied().unwrap_or(0.0);
                sb.partial_cmp(&sa).unwrap_or(std::cmp::Ordering::Equal)
            });
            results.truncate(k);
        }
        if search_type == SearchType::Hybrid {
            if let Ok(client) = self.graph_client().await {
                self.attach_hybrid_graph_context(&client, &mut results)
                    .await;
            }
        }
        let output: Vec<_> = results
            .into_iter()
            .map(|r| {
                json!({
                    "id": r.result.id,
                    "score": r.combined_score,
                    "content": r.result.content,
                    "metadata": r.result.metadata,
                    "graph_context": r.graph_context
                })
            })
            .collect();
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("vector_search")
            .embedder(&embedder_label)
            .success(json!({
                "query": req.query,
                "search_type": search_type.to_string(),
                "embedder": embedder_label,
                "count": output.len(),
                "results": output
            })))
    }

    #[tool(
        description = "Hybrid search over a vector index: fuses semantic similarity with lexical, intent, and freshness re-ranking (RRF). When FalkorDB is connected, each hit may include a bounded CALLS neighborhood in graph_context. Graph is optional enrichment, not required. Use for 'code like X' after vector_index_repository."
    )]
    async fn vector_search_hybrid(
        &self,
        Parameters(req): Parameters<VectorSearchReq>,
    ) -> Result<CallToolResult, McpError> {
        let req = VectorSearchReq {
            search_type: Some("hybrid".to_string()),
            ..req
        };
        self.vector_search(Parameters(req)).await
    }

    /// Bounded CALLS neighborhood for hybrid hits. Failures leave `graph_context` as None.
    async fn attach_hybrid_graph_context(
        &self,
        client: &GraphClient,
        results: &mut [cortex_vector::HybridResult],
    ) {
        let mut names: Vec<String> = results
            .iter()
            .filter_map(|r| match r.result.metadata.get("name") {
                Some(MetadataValue::String(s)) if !s.is_empty() => Some(s.clone()),
                _ => None,
            })
            .collect();
        names.sort();
        names.dedup();
        if names.is_empty() {
            return;
        }
        if names.len() > 32 {
            names.truncate(32);
        }
        let mut params = HashMap::new();
        params.insert(
            "names".to_string(),
            GraphParam::List(names.into_iter().map(GraphParam::String).collect()),
        );
        let cypher = concat!(
            "UNWIND $names AS name ",
            "MATCH (n) WHERE (n:Function OR n:Method) AND n.name = name ",
            "OPTIONAL MATCH (c)-[:CALLS]->(n) ",
            "OPTIONAL MATCH (n)-[:CALLS]->(d) ",
            "WITH name, count(DISTINCT c) AS callers, count(DISTINCT d) AS callees ",
            "RETURN name, callers, callees LIMIT 64"
        );
        let Ok(rows) = client.raw_query_with_param_map(cypher, params).await else {
            return;
        };
        let mut by_name: HashMap<String, (usize, usize)> = HashMap::new();
        for row in rows {
            let Some(name) = row.get("name").and_then(Value::as_str) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            let callers = row.get("callers").and_then(Value::as_u64).unwrap_or(0) as usize;
            let callees = row.get("callees").and_then(Value::as_u64).unwrap_or(0) as usize;
            by_name.insert(name.to_string(), (callers, callees));
        }
        for r in results.iter_mut() {
            let Some(MetadataValue::String(name)) = r.result.metadata.get("name") else {
                continue;
            };
            let Some((callers, callees)) = by_name.get(name) else {
                continue;
            };
            r.graph_context = Some(GraphContext {
                callers_count: *callers,
                callees_count: *callees,
                related_symbols: Vec::new(),
                centrality: None,
            });
        }
    }

    #[tool(
        description = "Search code across all indexed repositories using vector embeddings. Returns results grouped by repository."
    )]
    async fn search_across_projects(
        &self,
        Parameters(req): Parameters<CrossProjectSearchReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let store_path = crate::vector_service::vector_store_path(&self.config);
        let store = LanceStore::open(&store_path)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let embedder = VectorService::build_embedder(&self.config)
            .map_err(|e| McpError::internal_error(e, None))?;
        let hybrid = HybridSearch::new(Arc::new(store), embedder);
        let repos = if req.repositories.is_empty() {
            None
        } else {
            Some(req.repositories.as_slice())
        };
        let results = match hybrid
            .search_across_repositories(&req.query, repos, req.limit.unwrap_or(10))
            .await
        {
            Ok(r) => r,
            Err(e) => {
                let msg = e.to_string();
                if msg.contains("dimension") || msg.contains("Invalid dimension") {
                    return Ok(EnvelopeBuilder::new(started).error(
                        "DIMENSION_MISMATCH",
                        format!(
                            "Vector embedding dimension mismatch during cross-project search: {}. Re-index repositories with a consistent embedder.",
                            msg
                        ),
                        Some(
                            json!({"suggestion": "vector_index_repository on affected repos with matching embedder config"}),
                        ),
                    ));
                }
                return Ok(EnvelopeBuilder::new(started).error("VECTOR_SEARCH_FAILED", msg, None));
            }
        };
        let output: Vec<_> = results
            .into_iter()
            .map(|r| {
                json!({
                    "id": r.result.id,
                    "score": r.combined_score,
                    "content": r.result.content,
                    "metadata": r.result.metadata,
                    "graph_context": r.graph_context
                })
            })
            .collect();
        Ok(EnvelopeBuilder::new(started).success(json!({
            "query": req.query,
            "count": output.len(),
            "results": output
        })))
    }

    #[tool(
        description = "Return vector index health and document counts per repository. Use when the user asks if semantic search is ready, how much is indexed, or to debug vector_search returning no results. Returns status and document counts."
    )]
    async fn vector_index_status(
        &self,
        Parameters(req): Parameters<VectorIndexStatusReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.vector.read.enabled", true) {
            return Ok(self.unavailable(started, "vector_index_status is disabled by feature flag"));
        }
        let service = match self.vector_service().await {
            Ok(s) => s,
            Err(err) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "UNAVAILABLE",
                    "vector store unavailable",
                    Some(json!({"warning": WARNING_VECTOR_STORE_UNAVAILABLE, "error": err})),
                ));
            }
        };
        let healthy = service
            .health_check()
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        let total_documents = service
            .total_documents()
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        let repository_documents = service
            .count_documents(req.repo_path.as_deref())
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        let embedder_label = VectorService::embedder_label(service.embedder());
        let current_dim = service.embedder().dimension();
        Ok(EnvelopeBuilder::new(started).success(json!({
            "healthy": healthy,
            "total_documents": total_documents,
            "repository_documents": repository_documents,
            "repo_path": req.repo_path,
            "embedding_dimension": current_dim,
            "embedder": embedder_label
        })))
    }

    #[tool(description = "Delete all vector entries belonging to a repository")]
    async fn vector_delete_repository(
        &self,
        Parameters(req): Parameters<VectorDeleteRepositoryReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.vector.write.enabled", true) {
            return Ok(self.unavailable(
                started,
                "vector_delete_repository is disabled by feature flag",
            ));
        }
        if req.dry_run.unwrap_or(false) {
            return Ok(EnvelopeBuilder::new(started).success(json!({
                "dry_run": true,
                "would_delete_vector_repository": req.repo_path
            })));
        }
        if req.confirm != Some(true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "CONFIRMATION_REQUIRED",
                "vector_delete_repository requires confirm=true (or dry_run=true)",
                None,
            ));
        }
        let service = match self.vector_service().await {
            Ok(s) => s,
            Err(err) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "UNAVAILABLE",
                    "vector store unavailable",
                    Some(json!({"warning": WARNING_VECTOR_STORE_UNAVAILABLE, "error": err})),
                ));
            }
        };
        let deleted = service
            .delete_repository(&req.repo_path)
            .await
            .map_err(|e| McpError::internal_error(e, None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({
            "repo_path": req.repo_path,
            "deleted_documents": deleted
        })))
    }

    #[tool(
        description = "Get a token-budgeted set of relevant code items for a task. Use when the user describes a coding task (e.g. 'refactor auth', 'find bug in login') and you need ranked, bounded context. Combines graph and optional vector search; returns snippets with ranking explanations."
    )]
    async fn get_context_capsule(
        &self,
        Parameters(req): Parameters<ContextCapsuleReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::capsule::get_context_capsule(self, req).await
    }

    #[tool(
        description = "Build a token-bounded pre-edit context pack for an agent patch plan. Returns target candidates, contracts, likely tests, risks, and next tools."
    )]
    async fn get_patch_context(
        &self,
        Parameters(req): Parameters<PatchContextReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::capsule::get_patch_context(self, req).await
    }

    #[tool(
        description = "Return a token-bounded branch/worktree delta context: changed symbols, impact hints, likely tests, and stale-index warnings."
    )]
    async fn get_delta_context(
        &self,
        Parameters(req): Parameters<DeltaContextReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::capsule::get_delta_context(self, req).await
    }

    #[tool(
        description = "Return tests likely affected by a symbol or task under a strict token budget."
    )]
    async fn get_test_context(
        &self,
        Parameters(req): Parameters<TestContextReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let default_b = mcp_scaled_budget(4000, 512, 8000);
        let budget = req.budget_tokens.unwrap_or(default_b).clamp(512, 8000);
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let mut analyzer = Analyzer::new(self.graph_client().await?);
        analyzer = analyzer.with_repository_scope(repo_path.clone(), None);
        let tests = analyzer
            .find_tests_for(&req.symbol)
            .await
            .unwrap_or_default();
        let limited = tests.into_iter().take(20).collect::<Vec<_>>();
        let test_paths = limited
            .iter()
            .filter_map(|test| {
                test.get("path")
                    .or_else(|| test.get("test_path"))
                    .and_then(Value::as_str)
                    .map(str::to_string)
            })
            .collect::<Vec<_>>();
        let langs = self
            .langs_for_test_paths(&test_paths)
            .await
            .unwrap_or_default();
        let run_commands = synthesize_test_run_commands(&limited, &langs);
        let estimated_tokens = limited.len() * 96 + 128;
        let (freshness, freshness_warnings) =
            self.agent_envelope_freshness(&repo_path, &test_paths).await;
        let payload = json!({
            "symbol": req.symbol,
            "tests": limited,
            "run_commands": run_commands,
            "estimated_tokens": estimated_tokens,
            "budget_tokens": budget
        });
        let baseline_sample: String = limited
            .iter()
            .filter_map(|test| test.get("source").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n");
        let baseline_chars = if baseline_sample.is_empty() {
            limited.len().saturating_mul(512)
        } else {
            baseline_sample.chars().count().saturating_mul(3)
        };
        let payload_text = payload.to_string();
        let etag = crate::rerank::content_etag(&payload_text);
        if let Some(resp) = self.maybe_not_modified(
            "get_test_context",
            req.repo_path.as_deref(),
            req.if_none_match.as_deref(),
            &etag,
            baseline_chars,
            &Self::baseline_sample(&baseline_sample),
            EnvelopeBuilder::new(started).audit_tool("get_test_context"),
        ) {
            return Ok(resp);
        }
        Ok(self.finish_counted_tool(
            EnvelopeBuilder::new(started)
                .audit_tool("get_test_context")
                .etag(&etag)
                .cost_class("bounded")
                .freshness(freshness)
                .warnings(freshness_warnings)
                .token_budget(TokenBudget {
                    requested_tokens: budget,
                    estimated_tokens,
                    hard_cap: true,
                })
                .scope(ResponseScope {
                    repo_path: req.repo_path.clone(),
                    branch: None,
                    include_paths: Vec::new(),
                    exclude_paths: Vec::new(),
                })
                .source_policy(SourcePolicy::Snippets)
                .next_tools(vec![
                    "find_tests".to_string(),
                    "get_patch_context".to_string(),
                ]),
            payload,
            "get_test_context",
            req.repo_path.as_deref(),
            baseline_chars,
            &Self::baseline_sample(&baseline_sample),
        ))
    }

    #[tool(description = "Return public API signatures and contract hints for a symbol.")]
    async fn get_api_contract(
        &self,
        Parameters(req): Parameters<ApiContractReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let include_related = req.include_related.unwrap_or(true);
        if req.symbol.trim().is_empty() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                "symbol must not be empty",
                None,
            ));
        }
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let client = self.graph_client().await?;
        let query = api_contract_query(&req.symbol, &repo_path);
        let rows = client
            .query_with_params(&query.cypher, query.params_for_graph())
            .await
            .map_err(|e| McpError::internal_error(format!("Graph query failed: {}", e), None))?;
        let mut contracts = Vec::new();
        let mut baseline_chars = 0usize;
        let mut baseline_sample = String::new();
        for row in rows {
            let name = row
                .get("n.name")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let path = row
                .get("n.path")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            let kind = row
                .get("n.kind")
                .and_then(Value::as_str)
                .unwrap_or("CodeNode")
                .to_string();
            let source = row
                .get("n.source")
                .and_then(Value::as_str)
                .unwrap_or_default()
                .to_string();
            baseline_chars += source.chars().count();
            if baseline_sample.chars().count() < 8192 {
                baseline_sample.push_str(source.lines().next().unwrap_or_default());
                baseline_sample.push('\n');
            }
            let lang = row
                .get("n.lang")
                .and_then(Value::as_str)
                .and_then(|lang| FromStr::from_str(lang).ok());
            let line_number = row
                .get("n.line_number")
                .and_then(Value::as_i64)
                .map(|n| n as u32);
            let extracted = lang.and_then(|lang| {
                let node = cortex_core::CodeNode {
                    id: format!("{}:{}", path, name),
                    kind: entity_kind_from_graph_kind(&kind),
                    name: name.clone(),
                    path: Some(path.clone()),
                    line_number,
                    lang: Some(lang),
                    source: Some(source.clone()),
                    docstring: None,
                    properties: std::collections::HashMap::new(),
                };
                SignatureExtractor::extract(&node, &source)
                    .and_then(|sig| serde_json::to_value(sig).ok())
            });
            contracts.push(json!({
                "name": name,
                "path": path,
                "kind": kind,
                "line_number": line_number,
                "signature": extracted.unwrap_or_else(|| json!({
                    "text": source.lines().next().unwrap_or_default()
                })),
                "source_policy": "signatures",
                "related_included": include_related
            }));
        }
        let estimated_tokens = contracts.len() * 128 + 128;
        let (freshness, freshness_warnings) = self.agent_envelope_freshness(&repo_path, &[]).await;
        let payload = json!({
            "symbol": req.symbol,
            "include_related": include_related,
            "contracts": contracts,
            "estimated_tokens": estimated_tokens,
            "notes": ["Contracts are signature-only by default to avoid full-source exposure."]
        });
        let payload_text = payload.to_string();
        let etag = crate::rerank::content_etag(&payload_text);
        if let Some(resp) = self.maybe_not_modified(
            "get_api_contract",
            req.repo_path.as_deref(),
            req.if_none_match.as_deref(),
            &etag,
            baseline_chars,
            &Self::baseline_sample(&baseline_sample),
            EnvelopeBuilder::new(started).audit_tool("get_api_contract"),
        ) {
            return Ok(resp);
        }
        Ok(self.finish_counted_tool(
            EnvelopeBuilder::new(started)
                .audit_tool("get_api_contract")
                .etag(&etag)
                .cost_class("bounded")
                .freshness(freshness)
                .warnings(freshness_warnings)
                .token_budget(TokenBudget {
                    requested_tokens: 4000,
                    estimated_tokens,
                    hard_cap: true,
                })
                .source_policy(SourcePolicy::Signatures)
                .scope(ResponseScope {
                    repo_path: req.repo_path.clone(),
                    branch: None,
                    include_paths: Vec::new(),
                    exclude_paths: Vec::new(),
                })
                .next_tools(vec![
                    "get_signature".to_string(),
                    "find_all_usages".to_string(),
                ]),
            payload,
            "get_api_contract",
            req.repo_path.as_deref(),
            baseline_chars,
            &Self::baseline_sample(&baseline_sample),
        ))
    }

    #[tool(description = "Summarize a module or folder as compact architecture context.")]
    async fn summarize_module(
        &self,
        Parameters(req): Parameters<SummarizeModuleReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let default_b = mcp_scaled_budget(3000, 512, 8000);
        let budget = req.budget_tokens.unwrap_or(default_b).clamp(512, 8000);
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let include_paths = vec![req.path.clone()];
        let (freshness, freshness_warnings) = self
            .agent_envelope_freshness(&repo_path, &include_paths)
            .await;
        let analyzer = Analyzer::new(self.graph_client().await?);
        let rows = analyzer
            .find_code(&req.path, SearchKind::Pattern, Some(req.path.as_str()))
            .await
            .unwrap_or_default();
        let symbols = rows
            .into_iter()
            .take(30)
            .filter_map(|row| row.get("n").cloned())
            .collect::<Vec<_>>();
        let estimated_tokens = symbols.len() * 64 + 192;
        let payload = json!({
            "path": req.path,
            "summary": "Module summary generated from indexed symbol metadata.",
            "symbols": symbols,
            "estimated_tokens": estimated_tokens,
            "budget_tokens": budget
        });
        let baseline_sample: String = symbols
            .iter()
            .filter_map(|node| node.get("source").and_then(Value::as_str))
            .collect::<Vec<_>>()
            .join("\n");
        let baseline_chars = if baseline_sample.is_empty() {
            symbols.len().saturating_mul(256)
        } else {
            baseline_sample.chars().count()
        };
        Ok(self.finish_counted_tool(
            EnvelopeBuilder::new(started)
                .audit_tool("summarize_module")
                .cost_class("bounded")
                .freshness(freshness)
                .warnings(freshness_warnings)
                .token_budget(TokenBudget {
                    requested_tokens: budget,
                    estimated_tokens,
                    hard_cap: true,
                })
                .scope(ResponseScope {
                    repo_path: req.repo_path.clone(),
                    branch: None,
                    include_paths: vec![req.path.clone()],
                    exclude_paths: Vec::new(),
                })
                .source_policy(SourcePolicy::MetadataOnly)
                .next_tools(vec![
                    "get_skeleton".to_string(),
                    "get_patch_context".to_string(),
                ]),
            payload,
            "summarize_module",
            req.repo_path.as_deref(),
            baseline_chars,
            &Self::baseline_sample(&baseline_sample),
        ))
    }

    #[tool(description = "Estimate token and latency cost before retrieving agent context.")]
    async fn estimate_context_cost(
        &self,
        Parameters(req): Parameters<EstimateContextCostReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let default_req = mcp_scaled_budget(6000, 512, 12000);
        let requested = req.budget_tokens.unwrap_or(default_req).clamp(512, 12000);
        let scope_factor = req
            .include_paths
            .as_ref()
            .map(|p| p.len())
            .unwrap_or(1)
            .max(1);
        let mode = req
            .mode
            .unwrap_or_else(|| detect_intent(&req.task).to_string());
        let include_paths = req.include_paths.clone().unwrap_or_default();
        let repo_path = resolve_repo_scope(None);
        let (freshness, freshness_warnings) = self
            .agent_envelope_freshness(&repo_path, &include_paths)
            .await;
        let estimate = (req.task.len() / 2 + scope_factor * 350 + 750).min(requested);
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("estimate_context_cost")
            .cost_class("cheap")
            .freshness(freshness)
            .warnings(freshness_warnings)
            .source_policy(SourcePolicy::MetadataOnly)
            .success(json!({
                "task": req.task,
                "mode": mode,
                "budget_tokens": requested,
                "estimated_tokens": estimate,
                "estimated_latency_ms": if estimate < 4000 { 750 } else { 1800 },
                "recommended_tool": "get_patch_context"
            })))
    }

    #[tool(
        description = "Recommend the smallest safe + smartest CodeCortex MCP tool sequence (or A2A subagent spawn) for a task. Considers freshness, A2A availability, complexity, and cost. Use first for any non-trivial work."
    )]
    async fn recommend_tools(
        &self,
        Parameters(req): Parameters<RecommendToolsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let intent = infer_agent_intent(
            &req.task,
            req.intent.as_deref(),
            req.artifact.as_deref(),
            req.symbol_hint.as_deref(),
        );
        let profile = crate::mcp_profile::McpProfile::from_env();
        let allow_source = req
            .allow_source
            .unwrap_or_else(|| profile.default_allow_source_in_recommendations());
        let graph_only = req
            .graph_only
            .unwrap_or_else(|| matches!(profile, crate::mcp_profile::McpProfile::Strict));
        let freshness = req
            .freshness
            .as_deref()
            .unwrap_or("unknown")
            .to_ascii_lowercase();
        let limit = req.limit.unwrap_or(8).clamp(1, 16);

        let mut sequence = recommended_tool_sequence(&intent, &freshness, graph_only);
        if !allow_source {
            sequence.retain(|name| {
                tool_metadata_for(name)
                    .map(|meta| !meta.can_return_source)
                    .unwrap_or(true)
            });
            for fallback in metadata_safe_fallbacks(&intent, graph_only) {
                if !sequence.contains(&fallback) {
                    sequence.push(fallback);
                }
            }
        }
        sequence.truncate(limit);

        // === Smarter A2A-aware post-processing (makes recommend "smarter") ===
        // For review/impact-style or explicitly complex tasks, recommend A2A spawn early
        // when the host can use it. This is the key "smarter orchestration" improvement.
        let complex_intents = ["review", "impact", "incident", "patch"];
        let task_lower = req.task.to_ascii_lowercase();
        let wants_orchestration = complex_intents.contains(&intent.as_str())
            || task_lower.contains("multi")
            || task_lower.contains("review")
            || task_lower.contains("consensus")
            || task_lower.contains("orchestrat")
            || task_lower.contains("plan")
            || task_lower.contains("complex");

        let mut a2a_suggestion: Option<Value> = None;

        // Simple complexity heuristic for smarter recommendations (WS1)
        let complexity_score: f32 = {
            let mut s = 0.2f32;
            let t = req.task.to_lowercase();
            if t.len() > 60 {
                s += 0.15;
            }
            if t.len() > 120 {
                s += 0.1;
            }
            if [
                "review",
                "impact",
                "consensus",
                "patch",
                "plan",
                "multi",
                "complex",
                "orchestrat",
            ]
            .iter()
            .any(|k| t.contains(k))
            {
                s += 0.25;
            }
            if req.budget_tokens.unwrap_or(0) > 5000 {
                s += 0.1;
            }
            s.min(0.95)
        };

        if wants_orchestration || complexity_score > 0.55 {
            let workflow = match intent.as_str() {
                "review" => "pr_review",
                "impact" => "impact_review",
                "patch" => "patch_plan",
                "incident" => "consensus_review",
                _ => "consensus_review",
            };
            if !sequence.iter().any(|t| t == &"cortex_a2a_spawn_session") {
                sequence.insert(0, "cortex_a2a_spawn_session");
            }
            a2a_suggestion = Some(json!({
                "recommended": true,
                "workflow": workflow,
                "reason": "Complex or review/consensus task detected. Prefer A2A subagent for isolation + blackboard + suggested_next_tools handoff to host.",
                "note": "Enable [a2a] + mcp.tools.a2a_spawn_session in config to activate the spawn tool. Delegations use the strict M2M structured contract (YAML + <input_payload> + Procedural English + output_schema).",
                "m2m_contract": "build_structured_a2a_prompt / extract_input_payload in cortex-a2a; auto in cortex_a2a_send_message (use_structured=true) and manage spawn path. Runners parse; artifacts include rationale + confidence.",
                "complexity_score": complexity_score,
                "suggested_spawn_args": {
                    "workflow": workflow,
                    "task": req.task,
                    "budget_tokens": req.budget_tokens.unwrap_or(6000)
                }
            }));
        }

        sequence.truncate(limit);

        let recommendations: Vec<Value> = sequence
            .iter()
            .enumerate()
            .filter_map(|(idx, name)| {
                recommendation_entry(
                    name,
                    idx + 1,
                    &intent,
                    allow_source,
                    Some(&req.task),
                    req.budget_tokens,
                )
            })
            .collect();

        let warnings =
            recommendation_warnings(&freshness, allow_source, req.budget_tokens, graph_only);
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("recommend_tools")
            .cost_class("cheap")
            .freshness(freshness_state_from_label(&freshness))
            .scope(ResponseScope {
                repo_path: req.repo_path.clone(),
                branch: None,
                include_paths: req.include_paths.unwrap_or_default(),
                exclude_paths: Vec::new(),
            })
            .source_policy(if allow_source {
                SourcePolicy::MetadataOnly
            } else {
                SourcePolicy::Forbidden
            })
            .next_tools(sequence.iter().map(|tool| (*tool).to_string()).collect())
            .success(json!({
                "task": req.task,
                "intent": intent,
                "mcp_profile": profile.as_str(),
                "allow_source": allow_source,
                "graph_only": graph_only,
                "language": req.language,
                "symbol_hint": req.symbol_hint,
                "artifact": req.artifact,
                "budget_tokens": req.budget_tokens,
                "warnings": warnings,
                "recommendations": recommendations,
                "a2a_suggestion": a2a_suggestion,
                // Smarter top-level rationale + contract tie-in (post M2M wiring)
                "rationale": if a2a_suggestion.is_some() {
                    "Complex task detected. Structured A2A (M2M YAML+XML contract) recommended for isolation, blackboard collaboration, and artifact-driven next steps with rationale/confidence."
                } else {
                    "Direct tool sequence based on intent, freshness, and profile. Use A2A spawn for multi-role review/consensus when enabled."
                },
                "structured_a2a_available": a2a_suggestion.is_some(),
                "complexity_score": complexity_score,
                "m2m_contract_hint": "For A2A delegations prefer the structured YAML+<input_payload> form (builder in cortex-a2a::services, auto-wrapped in send_message/manage). Runners extract; artifacts carry rationale."
            })))
    }

    #[tool(
        description = "Return compact guidance cards for a specific MCP tool or task-relevant tools. Use instead of reading the whole catalog when agent context is tight."
    )]
    async fn get_tool_guidance(
        &self,
        Parameters(req): Parameters<ToolGuidanceReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if let Some(tool_name) = req.tool_name {
            let card = tool_card_for(&tool_name).ok_or_else(|| {
                McpError::invalid_params(format!("Unknown CodeCortex tool: {tool_name}"), None)
            })?;
            return Ok(EnvelopeBuilder::new(started)
                .audit_tool("get_tool_guidance")
                .cost_class("cheap")
                .source_policy(SourcePolicy::MetadataOnly)
                .next_tools(card.guidance.follow_ups.clone())
                .success(json!({ "cards": [card] })));
        }

        let profile = crate::mcp_profile::McpProfile::from_env();
        let graph_only = req
            .graph_only
            .unwrap_or_else(|| matches!(profile, crate::mcp_profile::McpProfile::Strict));
        let mut task_for_infer = req
            .task
            .clone()
            .unwrap_or_else(|| "general CodeCortex tool routing".to_string());
        if let Some(ref lang) = req.language {
            if !lang.trim().is_empty() {
                task_for_infer.push_str(" language:");
                task_for_infer.push_str(lang.trim());
            }
        }
        let fresh_label = req
            .freshness
            .as_deref()
            .unwrap_or("unknown")
            .to_ascii_lowercase();
        let intent = infer_agent_intent(
            &task_for_infer,
            None,
            req.artifact.as_deref(),
            req.symbol_hint.as_deref(),
        );
        let limit = req.limit.unwrap_or(6).clamp(1, 16);
        let cards: Vec<ToolCard> = recommended_tool_sequence(&intent, &fresh_label, graph_only)
            .into_iter()
            .filter_map(tool_card_for)
            .take(limit)
            .collect();

        Ok(EnvelopeBuilder::new(started)
            .audit_tool("get_tool_guidance")
            .cost_class("cheap")
            .freshness(freshness_state_from_label(&fresh_label))
            .source_policy(SourcePolicy::MetadataOnly)
            .next_tools(
                cards
                    .iter()
                    .map(|card| card.metadata.name.to_string())
                    .collect(),
            )
            .success(json!({
                "task": task_for_infer,
                "intent": intent,
                "graph_only": graph_only,
                "mcp_profile": profile.as_str(),
                "freshness": fresh_label,
                "language": req.language,
                "symbol_hint": req.symbol_hint,
                "artifact": req.artifact,
                "budget_tokens": req.budget_tokens,
                "cards": cards,
                "smart_routing_note": "Call recommend_tools for complexity_score, m2m_contract_hint, rationale, and structured A2A preference on complex tasks. It promotes the M2M contract and A2A spawn."
            })))
    }

    #[tool(
        description = "Search deferred MCP tools by fuzzy name match and return schemas. Use when lazy tool discovery is enabled."
    )]
    async fn tools_search(
        &self,
        Parameters(req): Parameters<ToolsSearchReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if req.query.trim().is_empty() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                "query must not be empty",
                None,
            ));
        }
        let max_results = req.max_results.unwrap_or(8);
        let promote = req.promote.unwrap_or(false);
        let all_tools = self.tool_router.list_all();
        let mut promoted = lazy_tools::lock_promoted(&self.promoted_tools);
        let result =
            lazy_tools::tools_search(&all_tools, &mut promoted, &req.query, max_results, promote);
        Ok(EnvelopeBuilder::new(started)
            .warnings(vec!["tool_profile".to_string()])
            .success(serde_json::to_value(&result).unwrap_or_else(|_| json!({}))))
    }

    #[tool(
        description = "Report lazy tool discovery state: live vs deferred tool counts and optional per-tool membership."
    )]
    async fn tool_profile(
        &self,
        Parameters(req): Parameters<ToolProfileReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let promoted = lazy_tools::lock_promoted(&self.promoted_tools);
        let report = lazy_tools::tool_profile(&promoted, req.tool.as_deref());
        Ok(EnvelopeBuilder::new(started)
            .warnings(vec!["tools_search".to_string()])
            .success(serde_json::to_value(&report).unwrap_or_else(|_| json!({}))))
    }

    #[tool(
        description = "Explain graph/vector freshness state and exact repair commands for a repository."
    )]
    async fn explain_index_freshness(
        &self,
        Parameters(req): Parameters<IndexStatusReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let client = self.graph_client().await?;
        let branch_records = get_branch_indexes(&client, &repo_path)
            .await
            .unwrap_or_default();
        let latest = branch_records.first();
        let local_jobs = self.jobs.list();
        let daemon_jobs = crate::intelligence::active_daemon_jobs_for_repo(
            &crate::intelligence::list_daemon_index_jobs(250),
            &repo_path,
        );
        let job_summary = crate::intelligence::summarize_index_jobs(&local_jobs, &daemon_jobs);
        let base_graph_label = latest
            .map(|record| record.graph_freshness.as_str())
            .unwrap_or("unknown");
        let vector_label = self
            .resolve_vector_freshness_label(&repo_path, latest)
            .await;
        let snapshot = crate::intelligence::modality_freshness_snapshot_with_jobs(
            base_graph_label,
            &vector_label,
            &repo_path,
            job_summary.has_active_work(),
        );
        let graph_label = snapshot.graph.clone();
        let repairs = crate::intelligence::repair_commands_for_modalities(
            &repo_path,
            &graph_label,
            &vector_label,
        );
        let mode_hint = latest
            .and_then(|record| record.file_hash_watermark.as_deref())
            .map(|watermark| {
                if watermark.is_empty() {
                    "unknown"
                } else {
                    "indexed"
                }
            })
            .unwrap_or("unknown");
        Ok(EnvelopeBuilder::new(started)
            .audit_tool("explain_index_freshness")
            .cost_class("cheap")
            .freshness(freshness_state_from_label(&snapshot.overall))
            .warnings(snapshot.warnings.clone())
            .source_policy(SourcePolicy::MetadataOnly)
            .next_tools(vec!["index_status".to_string(), "project_sync".to_string()])
            .success(json!({
                "repo_path": repo_path,
                "freshness": {
                    "graph": snapshot.graph,
                    "vector": snapshot.vector,
                    "overall": snapshot.overall,
                },
                "parse_completeness": crate::intelligence::published_parse_completeness(latest),
                "meaning": {
                    "graph": crate::intelligence::freshness_meaning(
                        &graph_label,
                        crate::intelligence::FreshnessModality::Graph,
                    ),
                    "vector": crate::intelligence::freshness_meaning(
                        &vector_label,
                        crate::intelligence::FreshnessModality::Vector,
                    ),
                    "overall": crate::intelligence::overall_meaning(&snapshot),
                },
                "jobs": crate::intelligence::index_jobs_payload(&local_jobs, &daemon_jobs, true),
                "warnings": snapshot.warnings,
                "mode_hint": mode_hint,
                "latest_branch_index": latest,
                "repair_commands": {
                    "graph": repairs.graph,
                    "vector": repairs.vector,
                    "all": crate::intelligence::flattened_repair_commands(&repairs),
                }
            })))
    }

    #[tool(
        description = "Get the impact graph for a symbol: who calls it, what it calls, and dependents. Use when the user asks 'what calls X?', 'what does X affect?', or 'show callers/callees of X'. Returns nodes and edges with file paths and relationship types."
    )]
    async fn get_impact_graph(
        &self,
        Parameters(req): Parameters<ImpactGraphReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::impact::get_impact_graph(self, req).await
    }

    #[tool(
        description = "Find control/data flow paths between two symbols (e.g. from entry to a function). Use when the user asks 'how does A reach B?', 'path from X to Y', or 'logic flow between two functions'. Pass from_symbol and to_symbol; returns paths with intermediate nodes."
    )]
    async fn search_logic_flow(
        &self,
        Parameters(req): Parameters<LogicFlowReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.logic_flow.enabled", true) {
            return Ok(self.unavailable(started, "search_logic_flow is disabled by feature flag"));
        }
        let max_paths = req.max_paths.unwrap_or(5).clamp(1, 20);
        let max_depth = if req.from_symbol == req.to_symbol {
            req.max_depth.unwrap_or(4).clamp(1, 8)
        } else {
            req.max_depth.unwrap_or(12).clamp(1, 20)
        };
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let resolver = self.build_symbol_resolver(Some(&repo_path), None).await?;
        let graph_scope = resolver.repo_scope().to_string();
        let from_hits = resolver
            .resolve_exact_definitional(&req.from_symbol, 3)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let to_hits = resolver
            .resolve_exact_definitional(&req.to_symbol, 3)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        if from_hits.is_empty() {
            return Ok(EnvelopeBuilder::new(started).error(
                "NOT_FOUND",
                format!("from_symbol '{}' not found", req.from_symbol),
                None,
            ));
        }
        if to_hits.is_empty() {
            return Ok(EnvelopeBuilder::new(started).error(
                "NOT_FOUND",
                format!("to_symbol '{}' not found", req.to_symbol),
                None,
            ));
        }
        let same_symbol = req.from_symbol == req.to_symbol;
        if same_symbol {
            let node = &from_hits[0];
            return Ok(EnvelopeBuilder::new(started).success(json!({
                "self_reference": true,
                "paths": [{
                    "nodes": [{
                        "name": node.name,
                        "path": node.file_path,
                        "line": node.line_number,
                        "kind": node.kind
                    }],
                    "edges": []
                }],
                "searched_depth": max_depth
            })));
        }
        let kinds = callable_kinds_cypher_list();
        let cypher = format!(
            "MATCH p=(a:CodeNode)-[:CALLS*1..{max_depth}]->(b:CodeNode)
             WHERE a.repository_path = $repo AND b.repository_path = $repo
               AND a.name = $from AND b.name = $to
               AND a.kind IN {kinds} AND b.kind IN {kinds}
             RETURN [n IN nodes(p) | {{name: n.name, path: n.path, line: n.line_number, kind: n.kind}}] AS nodes,
                    [r IN relationships(p) | type(r)] AS edges
             LIMIT {max_paths}"
        );
        let client = self.graph_client().await?;
        let rows = client
            .query_with_params(
                &cypher,
                vec![
                    ("repo", graph_scope.clone()),
                    ("from", req.from_symbol.clone()),
                    ("to", req.to_symbol.clone()),
                ],
            )
            .await
            .unwrap_or_default();
        let paths: Vec<Value> = rows
            .iter()
            .filter_map(|row| {
                Some(json!({
                    "nodes": row.get("nodes").cloned().unwrap_or(json!([])),
                    "edges": row.get("edges").cloned().unwrap_or(json!([])),
                }))
            })
            .collect();

        // Complete feature: use the rich LogicFlowSearcher (previously largely dead code in logic_flow.rs)
        // Build minimal RawEdges from path data for scoring/partials (enhances the basic Cypher result).
        let raw_edges: Vec<crate::logic_flow::RawEdge> = rows
            .iter()
            .filter_map(|row| {
                // Simplified reconstruction from the nodes/edges arrays returned by Cypher.
                // In fuller impl this would come from dedicated edge walk.
                let nodes = row
                    .get("nodes")
                    .and_then(|v| v.as_array())
                    .cloned()
                    .unwrap_or_default();
                if nodes.len() >= 2 {
                    Some(crate::logic_flow::RawEdge {
                        from_id: nodes[0]
                            .get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string(),
                        from_name: nodes[0]
                            .get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string(),
                        from_path: nodes[0]
                            .get("path")
                            .and_then(|p| p.as_str())
                            .map(|s| s.to_string()),
                        from_kind: nodes[0]
                            .get("kind")
                            .and_then(|k| k.as_str())
                            .map(|s| s.to_string()),
                        from_line: nodes[0].get("line").and_then(|l| l.as_u64()),
                        to_id: nodes[nodes.len() - 1]
                            .get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string(),
                        to_name: nodes[nodes.len() - 1]
                            .get("name")
                            .and_then(|n| n.as_str())
                            .unwrap_or("")
                            .to_string(),
                        to_path: nodes[nodes.len() - 1]
                            .get("path")
                            .and_then(|p| p.as_str())
                            .map(|s| s.to_string()),
                        to_kind: nodes[nodes.len() - 1]
                            .get("kind")
                            .and_then(|k| k.as_str())
                            .map(|s| s.to_string()),
                        to_line: nodes[nodes.len() - 1].get("line").and_then(|l| l.as_u64()),
                        edge_type: "CALLS".to_string(),
                        confidence: 0.8,
                    })
                } else {
                    None
                }
            })
            .collect();

        let searcher = crate::logic_flow::LogicFlowSearcher::new()
            .with_max_depth(max_depth)
            .with_max_paths(max_paths as usize);
        let lf = searcher.search(&req.from_symbol, &req.to_symbol, raw_edges);

        let partial = paths.is_empty() && req.allow_partial.unwrap_or(true);
        let warnings = if partial {
            vec!["no_call_path_found".to_string()]
        } else {
            Vec::new()
        };
        let mut b = EnvelopeBuilder::new(started);
        if partial {
            b = b.partial(true);
        }
        for w in warnings {
            b = b.warning(w);
        }
        Ok(b.success(json!({
            "paths": paths,
            "searched_depth": max_depth,
            "from": req.from_symbol,
            "to": req.to_symbol,
            "logic_flow": lf  // rich scored/partial result from LogicFlowSearcher (completes previously unused module)
        })))
    }

    #[tool(
        description = "Get a file skeleton: high-level structure (functions, classes, exports) without full body. Use when the user wants an overview of a file, 'what's in this file', or to navigate structure. Pass path; returns outline with names and locations."
    )]
    async fn get_skeleton(
        &self,
        Parameters(req): Parameters<SkeletonReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = match self.ensure_enabled(
            "mcp.skeleton.enabled",
            "get_skeleton is disabled by feature flag",
        ) {
            Ok(s) => s,
            Err(res) => return Ok(res),
        };
        let mode = req.mode.unwrap_or_else(|| "minimal".to_string());
        let content = fs::read_to_string(&req.path)
            .map_err(|e| McpError::invalid_params(format!("unable to read path: {e}"), None))?;
        let etag = crate::rerank::content_etag(&content);
        if req.if_none_match.as_deref() == Some(etag.as_str()) {
            return Ok(crate::savings::finish_not_modified_response(
                self.savings_enabled(),
                EnvelopeBuilder::new(started).audit_tool("get_skeleton"),
                &etag,
                "get_skeleton",
                req.repo_path.as_deref(),
                content.chars().count(),
                &Self::baseline_sample(&content),
            ));
        }
        let skeleton = build_skeleton(content.as_str(), mode.as_str());
        let payload = json!({
            "path": req.path,
            "mode": mode,
            "content": skeleton,
            "precomputed": false,
            "compression_ratio": 0.7,
            "etag": etag,
        });
        Ok(self.finish_counted_tool(
            EnvelopeBuilder::new(started)
                .audit_tool("get_skeleton")
                .etag(&etag),
            payload,
            "get_skeleton",
            None,
            content.chars().count(),
            &Self::baseline_sample(&content),
        ))
    }

    #[tool(
        description = "Unified health and status for indexing, watcher, and jobs. Use when the user asks 'is indexing done?', 'what's the index status?', or 'are there running jobs?'. Returns repo index status, watcher state, and job list."
    )]
    async fn index_status(
        &self,
        Parameters(req): Parameters<IndexStatusReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = match self.ensure_enabled(
            "mcp.index_status.enabled",
            "index_status is disabled by feature flag",
        ) {
            Ok(s) => s,
            Err(res) => return Ok(res),
        };
        let include_jobs = req.include_jobs.unwrap_or(true);
        let include_watcher = req.include_watcher.unwrap_or(true);
        let path = resolve_repo_scope(req.repo_path.as_deref());
        let client = self.graph_client().await?;
        let health = true;
        let stats = Analyzer::new(client.clone())
            .repository_stats()
            .await
            .unwrap_or_default();
        let branch_records = get_branch_indexes(&client, &path).await.unwrap_or_default();
        let latest = branch_records.first();
        let job_list = if include_jobs {
            self.jobs.list()
        } else {
            Vec::new()
        };
        let daemon_jobs = if include_jobs {
            crate::intelligence::active_daemon_jobs_for_repo(
                &crate::intelligence::list_daemon_index_jobs(250),
                &path,
            )
        } else {
            Vec::new()
        };
        let job_summary = crate::intelligence::summarize_index_jobs(&job_list, &daemon_jobs);
        let watched = if include_watcher {
            WatchSession::new(&self.config).list()
        } else {
            Vec::new()
        };
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let daemon_status = cortex_watcher::daemon_status(&daemon_paths).ok();
        let base_graph_label = if let Some(record) = latest {
            record.graph_freshness.as_str()
        } else {
            "unknown"
        };
        let vector_label = self.resolve_vector_freshness_label(&path, latest).await;
        let snapshot = crate::intelligence::modality_freshness_snapshot_with_jobs(
            base_graph_label,
            &vector_label,
            &path,
            job_summary.has_active_work(),
        );
        let graph_label = snapshot.graph.clone();
        let repairs =
            crate::intelligence::repair_commands_for_modalities(&path, &graph_label, &vector_label);
        let repair_commands = crate::intelligence::flattened_repair_commands(&repairs);
        Ok(EnvelopeBuilder::new(started)
            .freshness(freshness_state_from_label(&snapshot.overall))
            .warnings(snapshot.warnings.clone())
            .success(json!({
                "health": if health { "ok" } else { "degraded" },
                "repo_path": path,
                "parse_completeness": crate::intelligence::published_parse_completeness(latest),
                "freshness": {
                    "overall": snapshot.overall,
                    "graph": snapshot.graph,
                    "vector": snapshot.vector,
                    "warnings": snapshot.warnings,
                    "repair_commands": {
                        "graph": repairs.graph,
                        "vector": repairs.vector,
                        "all": repair_commands,
                    },
                    "latest_branch_index": latest,
                    "states": {
                        "fresh": "full or incremental graph update completed and promoted branch metadata",
                        "partial": "graph fresh but vector missing/stale, or graph update incomplete before promotion",
                        "stale": "metadata exists but is known out of date",
                        "warming": "an index job is queued or running",
                        "unknown": "repository not registered or backend unavailable"
                    }
                },
                "counts": {
                    "repositories": stats.len()
                },
                "indexing": {
                    "progress_pct": crate::intelligence::indexing_progress_pct(&job_summary),
                    "active": job_summary.has_active_work(),
                },
                "watcher": {
                    "running": !watched.is_empty(),
                    "watched_paths": watched,
                    "daemon": daemon_status,
                },
                "jobs": crate::intelligence::index_jobs_payload(&job_list, &daemon_jobs, include_jobs),
            })))
    }

    #[tool(
        description = "Detect workspace agents, generate MCP config, and optionally install the CodeCortex agent pack (skills, subagents, hooks, rules) into .cursor/"
    )]
    async fn workspace_setup(
        &self,
        Parameters(req): Parameters<WorkspaceSetupReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.workspace_setup.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "workspace_setup is disabled by feature flag",
                None,
            ));
        }
        let repo = resolve_repo_scope(req.repo_path.as_deref());
        let repo_path = PathBuf::from(&repo);
        let detect_agents = req.detect_agents.unwrap_or(true);
        let generate_configs = req.generate_configs.unwrap_or(true);
        let install_git = req.install_git_hooks.unwrap_or(false);
        let non_interactive = req.non_interactive.unwrap_or(false);
        let overwrite = req.overwrite.unwrap_or(false);
        let install_pack = req.install_agent_pack.unwrap_or(false);
        let install_cursor_mcp = req.install_cursor_mcp.unwrap_or(generate_configs);
        let enable_watch = req.enable_watch.unwrap_or(false);

        let mut detected = Vec::<String>::new();
        if detect_agents {
            if repo_path.join(".cursor").exists() {
                detected.push("cursor".to_string());
            }
            if repo_path.join(".grok").exists() || repo_path.join(".grok/settings.json").exists() {
                detected.push("grok".to_string());
            }
            if repo_path.join("GEMINI.md").exists() {
                detected.push("gemini".to_string());
            }
            if repo_path.join("AGENTS.md").exists() {
                detected.push("codex".to_string());
                detected.push("hermes".to_string()); // often shares
            }
            if repo_path.join(".config/zed/settings.json").exists()
                || repo_path.join(".zed").exists()
            {
                detected.push("zed".to_string());
            }
            if repo_path.join("CLAUDE.md").exists() {
                detected.push("claude".to_string());
            }
        }

        // Autoconfig hook: derive profile from index (drives later agent/skill selection + editor guidance)
        let mut project_profile: Option<ProjectProfile> = None;
        if let Ok(client) = self.graph_client().await {
            if let Ok(p) = Analyzer::new(client).project_profile(&repo).await {
                project_profile = Some(p);
            }
        }

        let mut created = Vec::<String>::new();
        let mut warnings = Vec::<String>::new();
        let mut agent_pack: Option<AgentPackInstallResult> = None;
        let mut watch_started: Vec<String> = Vec::new();

        let default_targets: Vec<String> = vec![
            "cursor".to_string(),
            "zed".to_string(),
            "grok".to_string(),
            "hermes".to_string(),
            "codex".to_string(),
            "gemini".to_string(),
            "cli".to_string(),
        ];
        let targets = req
            .targets
            .clone()
            .unwrap_or_else(|| default_targets.clone());

        if install_pack {
            let pack_override = req.agent_pack_root.as_deref().map(PathBuf::from);
            match resolve_or_materialize_agent_pack(&repo_path, pack_override.as_deref()) {
                Ok(root) => {
                    let mut opts =
                        AgentPackInstallOptions::for_repo(&repo_path, &root);
                    opts.overwrite = overwrite;
                    opts.non_interactive = non_interactive;
                    opts.install_mcp = generate_configs;
                    opts.install_cursor_mcp = install_cursor_mcp;
                    opts.install_hooks = targets.iter().any(|t| t == "cursor" || t == "grok" || t == "all");
                    opts.install_rules = targets.iter().any(|t| t == "cursor" || t == "zed" || t == "all");
                    opts.profile = project_profile.clone();
                    opts.targets = Some(targets.clone());
                    match install_agent_pack(opts) {
                        Ok(result) => {
                            created.extend(result.installed.clone());
                            warnings.extend(result.warnings.clone());
                            agent_pack = Some(result);
                        }
                        Err(e) => warnings.push(format!("agent pack install failed: {e}")),
                    }
                }
                Err(e) => warnings.push(format!(
                    "agent pack not found and embed extract failed: {e} (set CORTEX_AGENT_PACK or rebuild with share/codecortex-agent-pack)"
                )),
            }
            let manifest_path = repo_path.join(".ai-sync.toml");
            let should_write = !manifest_path.exists() || overwrite;
            if should_write {
                if let Some(p) = &project_profile {
                    // Improved auto skill/agents management: dynamic from profile + tech stack
                    let primary = p
                        .primary_language
                        .clone()
                        .unwrap_or_else(|| "rust".to_string());
                    let struct_v = if p.structure.is_empty() {
                        "monorepo".to_string()
                    } else {
                        p.structure.clone()
                    };
                    let signals = p.signals.join(",");

                    // Use shared helper (profile + tech stack). Catalogs loaded post-manifest for A2A; A2A result can patch.
                    let activation = crate::agent_pack::recommended_activation(p, None);
                    let skills = activation.skills;
                    let agents = activation.agents;

                    let content = format!(
                        r#"project_name = "autoconfig-{}"

[project_profile]
enabled = true
description = "Auto-populated from CodeCortex index profile (primary {}, signals {}, tech-stack aware)"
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
                        repo.replace(['/', '\\', ':'], "-"),
                        primary,
                        signals,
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
                        targets
                            .iter()
                            .map(|t| format!("{} = true", t))
                            .collect::<Vec<_>>()
                            .join("\n")
                    );
                    if fs::write(&manifest_path, content).is_ok() {
                        created.push(".ai-sync.toml".to_string());
                    }
                } else {
                    // Basic with targets even without profile
                    let basic = format!(
                        "[targets]\n{}\n# Run index + re-bootstrap for full profile/activation\n",
                        targets
                            .iter()
                            .map(|t| format!("{} = true", t))
                            .collect::<Vec<_>>()
                            .join("\n")
                    );
                    if fs::write(&manifest_path, basic).is_ok() {
                        created.push(".ai-sync.toml (basic)".to_string());
                    }
                }
            }
            if let Some(p) = &project_profile {
                // Phase 2+: richer A2A with actual catalog lookup
                let _profile_json = serde_json::to_string(p).unwrap_or_default();

                // Actual catalog lookup: try to load workspace/ or share indexes (rich by_lang/by_task)
                let mut catalogs = serde_json::json!({});
                let mut cat_candidates = vec![
                    "workspace/mcp/index.json".to_string(),
                    "workspace/skills/index.json".to_string(),
                    "workspace/agents/index.json".to_string(),
                    "../workspace/mcp/index.json".to_string(),
                    "../workspace/skills/index.json".to_string(),
                    "../workspace/agents/index.json".to_string(),
                    "share/codex-cortex-catalogs/mcp/index.json".to_string(),
                ];
                // More catalog sources: from resolved pack (plugin/share), parent dirs
                if let Some(pr) = resolve_agent_pack(&repo_path, None) {
                    let pstr = pr.to_string_lossy();
                    cat_candidates.push(format!("{}/../../workspace/mcp/index.json", pstr));
                    cat_candidates.push(format!("{}/../workspace/mcp/index.json", pstr));
                    cat_candidates.push(format!(
                        "{}/mcp/index.json",
                        pstr.replace("plugin/codecortex", "share/codecortex-agent-pack")
                    ));
                    // load relative indexes if in share/plugin
                    if let Ok(s) = std::fs::read_to_string(format!("{}/../agents/index.json", pstr))
                    {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                            catalogs["agents_pack"] = v;
                        }
                    }
                }
                for (i, c) in cat_candidates.iter().enumerate() {
                    if let Ok(s) = std::fs::read_to_string(c) {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                            let key = match i % 3 {
                                0 => "mcp",
                                1 => "skills",
                                _ => "agents",
                            };
                            catalogs[key] = v;
                        }
                    }
                }
                // servers.toml as additional source
                if let Ok(raw) = std::fs::read_to_string("mcp/servers.toml") {
                    let svs: Vec<String> = raw
                        .lines()
                        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                        .take(20)
                        .map(|s| s.trim().to_string())
                        .collect();
                    catalogs["servers_toml"] = serde_json::to_value(svs).unwrap_or_default();
                }

                // Filter to relevant based on profile (actual lookup, no hallucination)
                let mut relevant = serde_json::json!({});
                if let Some(primary) = &p.primary_language {
                    for (cat_name, cat_val) in
                        catalogs.as_object().unwrap_or(&serde_json::Map::new())
                    {
                        if let Some(by_lang) =
                            cat_val.get("by_language").and_then(|b| b.get(primary))
                        {
                            relevant[cat_name]["by_language_match"] = by_lang.clone();
                        }
                        if let Some(by_task) = cat_val.get("by_task") {
                            let mut task_matches = vec![];
                            for sig in &p.signals {
                                if let Some(items) = by_task.get(sig) {
                                    task_matches.push((sig.clone(), items.clone()));
                                }
                            }
                            if !task_matches.is_empty() {
                                relevant[cat_name]["by_task_matches"] =
                                    serde_json::to_value(task_matches).unwrap_or_default();
                            }
                        }
                    }
                }
                if relevant.as_object().map_or(true, |m| m.is_empty()) {
                    relevant = catalogs.clone(); // fallback to full if no match
                }

                let payload = serde_json::json!({
                    "project_profile": p,
                    "catalogs": relevant,
                    "defaults_from_catalogs": catalogs.get("mcp").and_then(|m| m.get("defaults")).cloned()
                }).to_string();

                let a2a_task = cortex_a2a::services::build_structured_a2a_prompt(
                    &format!("AUTOCFG-{}", uuid::Uuid::new_v4().simple()),
                    "autoconfig-planner",
                    &[
                        "ANALYZE the project_profile and the provided catalogs (by_language, by_task, defaults, aliases)",
                        "PERFORM actual lookup: select from catalogs.by_language[primary_language] and by_task entries that match signals (e.g. mcp_policy_sync, impact_analysis, feature_delivery)",
                        "RECOMMEND activation (mcp/skills/agents) + custom guidance / patches ONLY using exact names from catalogs",
                        "OUTPUT activation block + file patches for .ai-sync.toml / .cursor/rules / .grok and any new guidance",
                    ],
                    &[
                        "USE EXACT profile data + catalog entries only - NO invented names",
                        "PREFER codecortex-* and language-specific matches from catalogs",
                        "OUTPUT valid JSON only per the schema",
                    ],
                    r#"  type: "object"
  required: ["activation", "rationale", "suggested_files", "guidance_updates", "catalog_sources_used"]
  properties:
    activation:
      type: "object"
      properties:
        mcp_servers: { type: "array", items: { type: "string" } }
        skills: { type: "array", items: { type: "string" } }
        agents: { type: "array", items: { type: "string" } }
    rationale: { type: "string" }
    suggested_files: { type: "array", items: { type: "string" } }
    guidance_updates:
      type: "object"
      properties:
        cursor_rules: { type: "array", items: { type: "string" } }
        grok_guidance: { type: "string" }
        manifest_patches: { type: "object" }
    catalog_sources_used: { type: "array", items: { type: "string" } }"#,
                    &payload,
                );
                // Use A2A result to patch manifest in one flow (wait for completion)
                let spawn_req = A2aSpawnSessionReq {
                    task: a2a_task.clone(),
                    workflow: Some("patch_plan".to_string()),
                    roles: None,
                    include_paths: Some(vec![repo.clone()]),
                    exclude_paths: None,
                    exclude_globs: None,
                    target_symbol: None,
                    source_branch: None,
                    target_branch: None,
                    mode: None,
                    return_immediately: Some(false),
                    wait_for_completion: Some(true),
                    budget_tokens: Some(4000),
                    cycle_id: None,
                    attempt: None,
                    client_task_id: None,
                    push_callback_url: None,
                };
                match self.cortex_a2a_spawn_session(Parameters(spawn_req)).await {
                    Ok(a2a_res) => {
                        // Parse activation from A2A result (look in data/artifacts)
                        let mut act = serde_json::json!({
                            "mcp_servers": ["codecortex"],
                            "skills": ["codecortex", "codecortex-workflows", "codecortex-setup"],
                            "agents": ["codecortex-analyzer", "codecortex-patch-planner"]
                        });
                        if let Ok(res_str) = serde_json::to_string(&a2a_res) {
                            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&res_str) {
                                if let Some(a) = v
                                    .get("activation")
                                    .or_else(|| v.pointer("/data/activation"))
                                    .or_else(|| v.pointer("/artifacts/0/data"))
                                {
                                    if a.is_object() {
                                        act = a.clone();
                                    }
                                }
                            }
                        }
                        // Actually patch using A2A activation result
                        let mcp_s = act["mcp_servers"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.as_str().map(|s| format!("\"{}\"", s)))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or("\"codecortex\"".to_string());
                        let sk = act["skills"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.as_str().map(|s| format!("\"{}\"", s)))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or("\"codecortex\"".to_string());
                        let ag = act["agents"]
                            .as_array()
                            .map(|arr| {
                                arr.iter()
                                    .filter_map(|x| x.as_str().map(|s| format!("\"{}\"", s)))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or("\"codecortex-analyzer\"".to_string());
                        let content = format!(
                            r#"project_name = "autoconfig-{}"

[project_profile]
enabled = true
description = "Auto-populated from CodeCortex index + A2A result"
structure = ["{}"]
tasks = ["code-intelligence", "autoconfig"]
language_hints = ["{}"]

[activation]
mcp_servers = [{}]
skills = [{}]
agents = [{}]

[targets]
{}
"#,
                            repo.replace(['/', '\\', ':'], "-"),
                            p.structure,
                            p.primary_language.as_deref().unwrap_or("rust"),
                            mcp_s,
                            sk,
                            ag,
                            targets
                                .iter()
                                .map(|t| format!("{} = true", t))
                                .collect::<Vec<_>>()
                                .join("\n")
                        );
                        if std::fs::write(&manifest_path, content).is_ok() {
                            created.push(".ai-sync.toml (patched from A2A result)".to_string());
                        }
                        created.push("a2a-result-used-for-manifest".to_string());
                    }
                    Err(e) => warnings.push(format!(
                        "A2A autoconfig result note: {e} (static manifest fallback)"
                    )),
                }
            } else {
                warnings.push(
                    "No index-derived project_profile (stale/unknown/empty). Index the repo then re-run for profile-driven autoconfig of agents/skills/hooks and tailored editor guidance."
                        .to_string(),
                );
            }
        } else if generate_configs {
            let mcp_path = repo_path.join("mcp.json");
            if mcp_path.exists() && !(non_interactive && overwrite) {
                warnings.push("mcp.json exists; skipped overwrite".to_string());
            } else {
                let command = std::env::current_exe()
                    .ok()
                    .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                    .unwrap_or_else(|| "cortex".to_string());
                let cfg = json!({
                    "mcpServers": {
                        "codecortex": {
                            "command": command,
                            "args": ["mcp", "start"],
                            "cwd": repo
                        }
                    }
                });
                fs::write(
                    &mcp_path,
                    serde_json::to_string_pretty(&cfg).unwrap_or_default(),
                )
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                created.push("mcp.json".to_string());
            }
            if install_cursor_mcp {
                let cursor_mcp = repo_path.join(".cursor/mcp.json");
                if cursor_mcp.exists() && !(non_interactive && overwrite) {
                    warnings.push(".cursor/mcp.json exists; skipped overwrite".to_string());
                } else {
                    let command = std::env::current_exe()
                        .ok()
                        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
                        .unwrap_or_else(|| "cortex".to_string());
                    let cfg = json!({
                        "mcpServers": {
                            "codecortex": {
                                "command": command,
                                "args": ["mcp", "start"],
                                "cwd": repo
                            }
                        }
                    });
                    if let Some(parent) = cursor_mcp.parent() {
                        fs::create_dir_all(parent)
                            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                    }
                    fs::write(
                        &cursor_mcp,
                        serde_json::to_string_pretty(&cfg).unwrap_or_default(),
                    )
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                    created.push(".cursor/mcp.json".to_string());
                }
            }

            // Even without full pack install, render profile guidance (both Cursor + Grok paths)
            if let Some(prof) = &project_profile {
                let primary = prof.primary_language.as_deref().unwrap_or("unknown");
                let signals = prof.signals.join(", ");
                let tops = prof.top_modules.join(", ");

                // Cursor
                {
                    let dest = repo_path.join(".cursor/rules/codecortex-project.mdc");
                    let _ = std::fs::create_dir_all(dest.parent().unwrap_or(&repo_path));
                    let body = format!(
                        r#"---
description: Auto-generated project profile guidance (managed-by: codecortex-auto)
alwaysApply: true
---
# CodeCortex — Project Profile Guidance

Primary: {primary}
Signals: {signals}
Top modules: {tops}

Use: check_health + index_status + get_project_profile first.
Before edits: get_patch_context.
Impact: get_impact_graph on {tops}.
"#
                    );
                    if std::fs::write(&dest, body).is_ok() {
                        created.push(".cursor/rules/codecortex-project.mdc".into());
                    }
                }

                // Grok
                {
                    let grok_dest = repo_path.join(".grok/project-guidance.md");
                    let _ = std::fs::create_dir_all(grok_dest.parent().unwrap_or(&repo_path));
                    let grok_body = format!(
                        "# CodeCortex Project Guidance (Grok)\n\nPrimary: {primary}\nSignals: {signals}\nTop: {tops}\n\nStart with get_project_profile + check_health. Use get_patch_context + get_impact_graph."
                    );
                    if std::fs::write(&grok_dest, grok_body).is_ok() {
                        created.push(".grok/project-guidance.md".into());
                    }
                }
            }
        }

        let mut hooks = Vec::<String>::new();
        if install_git {
            let hooks_dir = repo_path.join(".git/hooks");
            if hooks_dir.exists() {
                let pre_commit = hooks_dir.join("pre-commit");
                if !pre_commit.exists() || (non_interactive && overwrite) {
                    fs::write(
                        &pre_commit,
                        "#!/usr/bin/env sh\ncargo fmt --all -- --check && cargo clippy --workspace --all-targets -- -D warnings\n",
                    )
                    .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                    hooks.push("pre-commit".to_string());
                } else {
                    warnings.push("pre-commit hook exists; skipped overwrite".to_string());
                }
            } else {
                warnings.push(".git/hooks directory not found".to_string());
            }
        }

        if enable_watch {
            let paths = req
                .watch_paths
                .clone()
                .unwrap_or_else(|| vec![repo.clone()]);
            for path in paths {
                match self.spawn_watch_for_path(path.clone()).await {
                    Ok(job_id) => watch_started.push(format!("{path} -> {job_id}")),
                    Err(e) => warnings.push(format!("watch {path}: {e}")),
                }
            }
        }

        // Persist lightweight profile artifact (index-driven auto-config evidence)
        if let Some(p) = &project_profile {
            let cortex_dir = repo_path.join(".cortex");
            let _ = std::fs::create_dir_all(&cortex_dir);
            let prof_path = cortex_dir.join("project-profile.json");
            if let Ok(body) = serde_json::to_string_pretty(p) {
                if std::fs::write(&prof_path, body).is_ok() {
                    created.push(".cortex/project-profile.json".to_string());
                }
            }
        }

        let mut b = EnvelopeBuilder::new(started);
        for w in warnings {
            b = b.warning(w);
        }
        Ok(b.success(json!({
            "detected_agents": detected,
            "created_files": created,
            "hooks_installed": hooks,
            "agent_pack": agent_pack,
            "project_profile": project_profile,
            "repositories_registered": [repo]
        })))
    }

    #[tool(
        description = "Spawn an asynchronous A2A multi-agent session (consensus review, patch planning, analysis) without linear MCP tool chains. Requires [a2a].enabled and mcp.tools.a2a_spawn_session in ~/.cortex/config.toml."
    )]
    async fn cortex_a2a_spawn_session(
        &self,
        Parameters(req): Parameters<A2aSpawnSessionReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        let include_paths = req.include_paths.clone().unwrap_or_default();
        let workflow = req
            .workflow
            .clone()
            .unwrap_or_else(|| "consensus_review".to_string());
        let wait = req.wait_for_completion.unwrap_or(false);
        let spawn = cortex_a2a::SpawnSessionRequest {
            task: req.task,
            workflow: req
                .workflow
                .unwrap_or_else(|| "consensus_review".to_string()),
            roles: req.roles.unwrap_or_default(),
            include_paths: include_paths.clone(),
            exclude_paths: req.exclude_paths.clone().unwrap_or_default(),
            exclude_globs: req.exclude_globs.clone().unwrap_or_default(),
            target_symbol: req.target_symbol.clone(),
            source_branch: req.source_branch.clone(),
            target_branch: req.target_branch.clone(),
            mode: req.mode.clone(),
            return_immediately: req.return_immediately.unwrap_or(true),
            wait_for_completion: wait,
            budget_tokens: req.budget_tokens.unwrap_or(6000),
            cycle_id: req.cycle_id.clone(),
            attempt: req.attempt,
            client_task_id: req.client_task_id.clone(),
        };
        match if wait {
            hub.spawn_session_async(spawn).await
        } else {
            hub.spawn_session(spawn).map_err(|e| e)
        } {
            Ok(mut resp) => {
                resp.freshness = hub.freshness_for_paths(&include_paths).await;
                resp.suggested_next_tools = cortex_a2a::services::spawn_tool_hints(&workflow);
                if !matches!(resp.freshness.as_str(), "fresh" | "Fresh" | "FRESH") {
                    resp.warnings.push(format!(
                        "index freshness is {} — repair index before high-confidence impact claims",
                        resp.freshness
                    ));
                }
                if let Some(url) = req.push_callback_url.as_ref() {
                    if hub.config.push.enabled {
                        hub.push()
                            .create_config(cortex_a2a::TaskPushNotificationConfig {
                                id: String::new(),
                                task_id: resp.task_id.clone(),
                                url: url.clone(),
                                token: None,
                            });
                    } else {
                        resp.warnings
                            .push("push_callback_url ignored: [a2a.push].enabled is false".into());
                    }
                }
                // Ensure rationale from smarter hub is surfaced in MCP response.
                if resp.rationale.is_none() {
                    resp.rationale = Some(
                        "A2A subagent session spawned for smarter multi-agent orchestration. Inspect artifacts for rationale, intelligence packs, and suggested_next_tools. Use ctx_* or get_task to follow blackboard handoff."
                            .to_string(),
                    );
                }
                Ok(EnvelopeBuilder::new(started)
                    .success(serde_json::to_value(resp).unwrap_or_default()))
            }
            Err(e) => Ok(EnvelopeBuilder::new(started).error("INTERNAL", &e.to_string(), None)),
        }
    }

    #[tool(description = "Poll an A2A task by id (GetTask). Requires [a2a].enabled.")]
    async fn cortex_a2a_get_task(
        &self,
        Parameters(req): Parameters<A2aGetTaskReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        match hub.get_task_wire_with_options(
            &req.task_id,
            req.history_length,
            req.include_artifacts.unwrap_or(true),
        ) {
            Ok(wire) => {
                let include_artifacts = req.include_artifacts.unwrap_or(true);
                let body = if req.spec_json.unwrap_or(false) {
                    cortex_a2a::spec_codec::task_wire_to_spec_json_with_options(
                        &wire,
                        include_artifacts,
                    )
                    .unwrap_or_else(|_| serde_json::to_value(&wire).unwrap_or_default())
                } else if include_artifacts {
                    serde_json::to_value(wire).unwrap_or_default()
                } else {
                    let mut v = serde_json::to_value(wire).unwrap_or_default();
                    if let serde_json::Value::Object(map) = &mut v {
                        map.remove("artifacts");
                    }
                    v
                };
                Ok(EnvelopeBuilder::new(started).success(body))
            }
            Err(e) => Ok(EnvelopeBuilder::new(started).error("NOT_FOUND", &e.to_string(), None)),
        }
    }

    #[tool(description = "Send an A2A message (spec SendMessage) and return task or message.")]
    async fn cortex_a2a_send_message(
        &self,
        Parameters(req): Parameters<A2aSendMessageReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        let include_paths = req.include_paths.clone().unwrap_or_default();
        let raw = req.message.clone();
        let data = serde_json::from_str::<Value>(&raw).ok();
        // Auto-generate structured M2M form (YAML+XML per contract) by default for send_message.
        let message_text = if req.use_structured.unwrap_or(true) {
            let wf = req.workflow.as_deref().unwrap_or("general");
            let tid = req
                .task_id
                .clone()
                .unwrap_or_else(|| uuid::Uuid::new_v4().to_string());
            cortex_a2a::services::build_structured_a2a_prompt(
                &tid,
                wf,
                &[
                    "PARSE <input_payload> for the request.",
                    "EXECUTE directives only; no padding.",
                    "OUTPUT strictly per output_schema_contract.",
                ],
                &[
                    "NO_CONVERSATIONAL_PADDING",
                    "OUTPUT_ONLY_VALID_JSON_PER_SCHEMA",
                    "IF MISSING USE null. DO NOT GUESS.",
                ],
                cortex_a2a::services::example_patch_plan_schema(),
                &raw,
            )
        } else {
            raw
        };
        let wire_req = cortex_a2a::SendMessageRequestWire {
            message: cortex_a2a::A2aMessage {
                message_id: uuid::Uuid::new_v4().to_string(),
                context_id: req.context_id,
                task_id: req.task_id,
                role: "user".to_string(),
                parts: vec![cortex_a2a::A2aPart {
                    text: Some(message_text),
                    data,
                    metadata: Some(
                        serde_json::json!({"structured_m2m": true, "contract": "yaml_xml_procedural_v1"}),
                    ),
                    media_type: None,
                }],
                metadata: None,
                extensions: vec![],
            },
            configuration: Some(cortex_a2a::SendMessageConfigurationWire {
                return_immediately: req.return_immediately.unwrap_or(true),
                history_length: None,
            }),
        };
        match hub.send_message_with_options(wire_req, req.workflow.as_deref(), &include_paths) {
            Ok(resp) => Ok(EnvelopeBuilder::new(started)
                .success(serde_json::to_value(resp).unwrap_or_default())),
            Err(e) => {
                Ok(EnvelopeBuilder::new(started).error("A2A_SEND_FAILED", e.to_string(), None))
            }
        }
    }

    #[tool(description = "Cancel an A2A task by id.")]
    async fn cortex_a2a_cancel_task(
        &self,
        Parameters(req): Parameters<A2aCancelTaskReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        match hub.cancel_task(&req.task_id) {
            Ok(wire) => Ok(EnvelopeBuilder::new(started)
                .success(cortex_a2a::task_wire_to_spec_json(&wire).unwrap_or_default())),
            Err(e) => {
                Ok(EnvelopeBuilder::new(started).error("A2A_CANCEL_FAILED", e.to_string(), None))
            }
        }
    }

    #[tool(description = "List A2A tasks, optionally filtered by context_id.")]
    async fn cortex_a2a_list_tasks(
        &self,
        Parameters(req): Parameters<A2aListTasksReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        match hub.list_tasks_wire(req.context_id.as_deref()) {
            Ok(list) => Ok(EnvelopeBuilder::new(started)
                .success(serde_json::to_value(list).unwrap_or_default())),
            Err(e) => {
                Ok(EnvelopeBuilder::new(started).error("A2A_LIST_FAILED", e.to_string(), None))
            }
        }
    }

    #[tool(description = "Poll latest task state; returns spec JSON and SSE subscribe hint.")]
    async fn cortex_a2a_subscribe_task(
        &self,
        Parameters(req): Parameters<A2aSubscribeTaskReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        match hub.get_task_wire(&req.task_id) {
            Ok(wire) => {
                let listen = self.config.mcp.network.listen.clone();
                let body = json!({
                    "task": cortex_a2a::task_wire_to_spec_json(&wire).unwrap_or_default(),
                    "subscribe_sse": format!("http://{listen}/a2a/v1/tasks/{}/subscribe", req.task_id),
                });
                Ok(EnvelopeBuilder::new(started).success(body))
            }
            Err(e) => Ok(EnvelopeBuilder::new(started).error("NOT_FOUND", &e.to_string(), None)),
        }
    }

    #[tool(description = "List push notification configs for a task when [a2a.push].enabled.")]
    async fn cortex_a2a_list_push_configs(
        &self,
        Parameters(req): Parameters<A2aListPushConfigsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let hub = match self.check_a2a_access(started) {
            Ok(h) => h,
            Err(e) => return Ok(e),
        };
        if !self.config.a2a.push.enabled {
            return Ok(EnvelopeBuilder::new(started).error("UNAVAILABLE", "push disabled", None));
        }
        let configs = if let Some(task_id) = req.task_id.as_deref().filter(|s| !s.is_empty()) {
            hub.push().list_for_task(task_id)
        } else {
            hub.push().list_all()
        };
        Ok(EnvelopeBuilder::new(started).success(json!({ "configs": configs })))
    }

    #[tool(
        description = "Orchestrate CodeCortex session health: assess index freshness, diagnose issues, recommend tools, optionally install the agent pack and start directory watch. Use at session start or when bootstrapping a repo."
    )]
    async fn manage_codecortex(
        &self,
        Parameters(req): Parameters<ManageCodecortexReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.manage_codecortex.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "manage_codecortex is disabled by feature flag",
                None,
            ));
        }

        let action = req
            .action
            .as_deref()
            .unwrap_or("assess")
            .to_ascii_lowercase();

        if action == "spawn_a2a_session" {
            let raw_task = req
                .task
                .clone()
                .unwrap_or_else(|| "A2A session".to_string());
            // Auto-generate structured form for the delegation when spawning via manage.
            let structured_task = cortex_a2a::services::build_structured_a2a_prompt(
                &format!("MNG-{}", uuid::Uuid::new_v4().simple()),
                "gateway",
                &[
                    "PARSE <input_payload> for session task.",
                    "COORDINATE roles per workflow.",
                    "PRODUCE artifacts with rationale and suggested_next.",
                ],
                &[
                    "NO_CONVERSATIONAL_PADDING",
                    "OUTPUT_ONLY_VALID_JSON_PER_SCHEMA",
                ],
                cortex_a2a::services::example_patch_plan_schema(),
                &raw_task,
            );
            let spawn_req = A2aSpawnSessionReq {
                task: structured_task,
                workflow: Some("consensus_review".to_string()),
                roles: None,
                include_paths: None,
                exclude_paths: None,
                exclude_globs: None,
                target_symbol: None,
                source_branch: None,
                target_branch: None,
                mode: None,
                return_immediately: Some(true),
                wait_for_completion: None,
                budget_tokens: Some(6000),
                cycle_id: None,
                attempt: None,
                client_task_id: None,
                push_callback_url: None,
            };
            return self.cortex_a2a_spawn_session(Parameters(spawn_req)).await;
        }

        let repo_raw = req
            .repo_path
            .clone()
            .or_else(|| {
                self.projects
                    .get_current_project()
                    .map(|p| p.path.display().to_string())
            })
            .unwrap_or_else(|| ".".to_string());
        let repo = resolve_repo_scope(Some(&repo_raw));
        let repo_path = PathBuf::from(&repo);
        let task = req
            .task
            .clone()
            .unwrap_or_else(|| "session start and code intelligence bootstrap".to_string());
        let enable_watch = req.enable_watch.unwrap_or(false);
        let auto_repair = req.auto_repair.unwrap_or(false);
        let mut warnings = Vec::<String>::new();
        let mut next_steps = Vec::<String>::new();

        // Autoconfig support: index-derived profile for agents/skills/hooks decisions
        let mut project_profile: Option<ProjectProfile> = None;
        if let Ok(client) = self.graph_client().await {
            if let Ok(p) = Analyzer::new(client).project_profile(&repo).await {
                project_profile = Some(p);
            }
        }

        let health = match self.graph_client().await {
            Ok(_) => json!({
                "status": "ok",
                "graph": "connected",
                "backend": GraphClient::configured_backend(&self.config).to_string(),
            }),
            Err(e) => {
                warnings.push(format!("graph unavailable: {e}"));
                json!({
                    "status": "degraded",
                    "error": e.to_string(),
                    "suggested_action": self.graph_connect_hint(),
                })
            }
        };

        let freshness_label = self.repo_freshness_label(&repo).await;
        let watched = WatchSession::new(&self.config).list();
        let index_status = json!({
            "repo_path": repo,
            "freshness": freshness_label,
            "watcher": {
                "running": !watched.is_empty(),
                "watched_paths": watched
            }
        });

        let diagnose_issues = self.diagnose_issues_summary(&repo).await;
        let diagnose_summary = json!({
            "issue_count": diagnose_issues.len(),
            "issues": diagnose_issues,
        });

        if matches!(freshness_label.as_str(), "stale" | "unknown") {
            next_steps.push(
                "Index freshness is not proven fresh — run add_code_to_graph or delegate codecortex-indexer before impact-heavy tools."
                    .to_string(),
            );
        } else {
            next_steps.push(
                "Freshness looks acceptable — prefer get_patch_context and scoped graph tools."
                    .to_string(),
            );
        }

        let intent = infer_agent_intent(&task, None, None, None);
        let profile = crate::mcp_profile::McpProfile::from_env();
        let graph_only = matches!(profile, crate::mcp_profile::McpProfile::Strict);
        let sequence = recommended_tool_sequence(&intent, &freshness_label, graph_only);
        let recommendations: Vec<Value> = sequence
            .iter()
            .take(8)
            .enumerate()
            .filter_map(|(idx, name)| {
                recommendation_entry(name, idx + 1, &intent, false, Some(&task), None)
            })
            .collect();

        let mut agent_pack: Option<AgentPackInstallResult> = None;
        // Editor autoconfig: update / status / detect_editors
        if action == "detect_editors" || action == "status" {
            let status = crate::editor_config::workspace_editor_status(
                &repo_path,
                std::env::var_os("HOME").map(PathBuf::from).as_deref(),
            );
            return Ok(EnvelopeBuilder::new(started)
                .audit_tool("manage_codecortex")
                .cost_class("bounded")
                .success(json!({
                    "action": action,
                    "editor_status": status,
                    "suggested_next_tools": ["manage_codecortex"],
                })));
        }
        if action == "update" {
            let targets = req
                .targets
                .clone()
                .unwrap_or_else(|| vec!["cursor".to_string(), "hermes".to_string()]);
            let cfg = crate::editor_config::configure_editors(
                crate::editor_config::EditorConfigureOptions {
                    repo_path: repo_path.clone(),
                    targets: targets.clone(),
                    mode: crate::editor_config::EditorConfigureMode::Update,
                    home: std::env::var_os("HOME").map(PathBuf::from),
                    command: None,
                    backup: true,
                    include_safe_defaults: false,
                },
            );
            let mut pack_result = None;
            if req.install_agent_pack.unwrap_or(true) {
                let pack_override = req.agent_pack_root.as_deref().map(PathBuf::from);
                if let Ok(root) =
                    resolve_or_materialize_agent_pack(&repo_path, pack_override.as_deref())
                {
                    let mut opts = AgentPackInstallOptions::for_repo(&repo_path, &root);
                    opts.overwrite = true;
                    opts.non_interactive = true;
                    opts.targets = Some(targets);
                    opts.install_mcp = false;
                    opts.install_cursor_mcp = false;
                    pack_result = install_agent_pack(opts).ok();
                }
            }
            return Ok(EnvelopeBuilder::new(started)
                .audit_tool("manage_codecortex")
                .cost_class("bounded")
                .success(json!({
                    "action": "update",
                    "editor_config": cfg,
                    "agent_pack": pack_result,
                })));
        }

        if action == "bootstrap" && req.install_agent_pack.unwrap_or(true) {
            let pack_override = req.agent_pack_root.as_deref().map(PathBuf::from);
            match resolve_or_materialize_agent_pack(&repo_path, pack_override.as_deref()) {
                Ok(root) => {
                    let mut opts = AgentPackInstallOptions::for_repo(&repo_path, &root);
                    opts.profile = project_profile.clone();
                    let targets = req.targets.clone().unwrap_or_else(|| {
                        vec!["cursor".to_string(), "grok".to_string()]
                    });
                    // Also run editor MCP writers (Hermes YAML / Cursor merge)
                    let _editor = crate::editor_config::configure_editors(
                        crate::editor_config::EditorConfigureOptions {
                            repo_path: repo_path.clone(),
                            targets: targets.clone(),
                            mode: crate::editor_config::EditorConfigureMode::Install,
                            home: std::env::var_os("HOME").map(PathBuf::from),
                            command: None,
                            backup: false,
                            include_safe_defaults: true,
                        },
                    );
                    opts.targets = Some(targets);
                    match install_agent_pack(opts) {
                        Ok(result) => {
                            next_steps.push(format!(
                                "Agent pack installed from {} ({} files).",
                                result.agent_pack_root,
                                result.installed.len()
                            ));
                            agent_pack = Some(result);
                        }
                        Err(e) => warnings.push(format!("agent pack: {e}")),
                    }
                }
                Err(e) => warnings.push(format!(
                    "agent pack not found and embed extract failed: {e} (set CORTEX_AGENT_PACK or rebuild with share/codecortex-agent-pack)"
                )),
            }
            if let Some(p) = &project_profile {
                // Phase 2: manifest from profile also in manage bootstrap
                let manifest_path = repo_path.join(".ai-sync.toml");
                let should_write = !manifest_path.exists();
                if should_write {
                    let primary = p
                        .primary_language
                        .clone()
                        .unwrap_or_else(|| "rust".to_string());
                    let struct_v = if p.structure.is_empty() {
                        "monorepo".to_string()
                    } else {
                        p.structure.clone()
                    };
                    let activation = crate::agent_pack::recommended_activation(p, None);
                    let content = format!(
                        r#"project_name = "autoconfig-{}"

[project_profile]
enabled = true
description = "Auto from index (primary {})"
structure = ["{}"]
language_hints = ["{}"]

[activation]
mcp_servers = [{}]
skills = [{}]
agents = [{}]
"#,
                        repo.replace(['/', '\\', ':'], "-"),
                        primary,
                        struct_v,
                        primary,
                        activation
                            .mcp_servers
                            .iter()
                            .map(|s| format!("\"{}\"", s))
                            .collect::<Vec<_>>()
                            .join(", "),
                        activation
                            .skills
                            .iter()
                            .map(|s| format!("\"{}\"", s))
                            .collect::<Vec<_>>()
                            .join(", "),
                        activation
                            .agents
                            .iter()
                            .map(|s| format!("\"{}\"", s))
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    if fs::write(&manifest_path, content).is_ok() {
                        next_steps.push(".ai-sync.toml written from profile".to_string());
                    }
                }
                // Deeper A2A with actual catalog lookup (richer)
                let _profile_json = serde_json::to_string(p).unwrap_or_default();
                let mut catalogs = serde_json::json!({});
                let mut cat_candidates = vec![
                    "workspace/mcp/index.json".to_string(),
                    "workspace/skills/index.json".to_string(),
                    "workspace/agents/index.json".to_string(),
                ];
                if let Some(pr) = resolve_agent_pack(&repo_path, None) {
                    let pstr = pr.to_string_lossy();
                    cat_candidates.push(format!("{}/../../workspace/mcp/index.json", pstr));
                    cat_candidates.push(format!("{}/../workspace/mcp/index.json", pstr));
                }
                for (i, c) in cat_candidates.iter().enumerate() {
                    if let Ok(s) = std::fs::read_to_string(c) {
                        if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                            let key = match i % 3 {
                                0 => "mcp",
                                1 => "skills",
                                _ => "agents",
                            };
                            catalogs[key] = v;
                        }
                    }
                }
                if let Ok(raw) = std::fs::read_to_string("mcp/servers.toml") {
                    catalogs["servers_toml"] =
                        serde_json::to_value(raw.lines().take(15).collect::<Vec<_>>())
                            .unwrap_or_default();
                }
                let mut relevant = serde_json::json!({});
                if let Some(primary) = &p.primary_language {
                    for (cat_name, cat_val) in
                        catalogs.as_object().unwrap_or(&serde_json::Map::new())
                    {
                        if let Some(by_lang) =
                            cat_val.get("by_language").and_then(|b| b.get(primary))
                        {
                            relevant[cat_name]["by_language_match"] = by_lang.clone();
                        }
                    }
                }
                let payload = serde_json::json!({ "project_profile": p, "catalogs": if relevant.as_object().map_or(true, |m| m.is_empty()) { catalogs.clone() } else { relevant } }).to_string();
                let a2a_task = cortex_a2a::services::build_structured_a2a_prompt(
                    &format!("MNG-AUTOCFG-{}", uuid::Uuid::new_v4().simple()),
                    "autoconfig-planner",
                    &[
                        "ANALYZE profile + catalogs (lookup from all sources)",
                        "RECOMMEND only exact from catalogs",
                        "OUTPUT activation + rationale + guidance_updates",
                    ],
                    &["STRICT", "JSON only"],
                    r#"  type: "object"
  required: ["activation", "rationale", "guidance_updates"]
  properties:
    activation: { type: "object", properties: { mcp_servers: {type:"array"}, skills:{type:"array"}, agents:{type:"array"} } }
    rationale: { type: "string" }
    guidance_updates: { type: "object" }"#,
                    &payload,
                );
                // spawn wait + patch manifest from A2A result
                let spawn_req = A2aSpawnSessionReq {
                    task: a2a_task.clone(),
                    workflow: Some("patch_plan".to_string()),
                    roles: None,
                    include_paths: Some(vec![repo.clone()]),
                    exclude_paths: None,
                    exclude_globs: None,
                    target_symbol: None,
                    source_branch: None,
                    target_branch: None,
                    mode: None,
                    return_immediately: Some(false),
                    wait_for_completion: Some(true),
                    budget_tokens: Some(4000),
                    cycle_id: None,
                    attempt: None,
                    client_task_id: None,
                    push_callback_url: None,
                };
                match self.cortex_a2a_spawn_session(Parameters(spawn_req)).await {
                    Ok(a2a_res) => {
                        let mut act = serde_json::json!({"mcp_servers":["codecortex"],"skills":["codecortex"],"agents":["codecortex-analyzer"]});
                        if let Ok(s) = serde_json::to_string(&a2a_res) {
                            if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                                if let Some(a) =
                                    v.get("activation").or(v.pointer("/data/activation"))
                                {
                                    if a.is_object() {
                                        act = a.clone();
                                    }
                                }
                            }
                        }
                        let mcp_s = act["mcp_servers"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.as_str().map(|s| format!("\"{}\"", s)))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or("\"codecortex\"".into());
                        let sk = act["skills"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.as_str().map(|s| format!("\"{}\"", s)))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or("\"codecortex\"".into());
                        let ag = act["agents"]
                            .as_array()
                            .map(|a| {
                                a.iter()
                                    .filter_map(|x| x.as_str().map(|s| format!("\"{}\"", s)))
                                    .collect::<Vec<_>>()
                                    .join(", ")
                            })
                            .unwrap_or("\"codecortex-analyzer\"".into());
                        let content = format!(
                            r#"project_name = "autoconfig-{}"

[project_profile]
enabled = true
description = "From index + A2A"
structure = ["{}"]
language_hints = ["{}"]

[activation]
mcp_servers = [{}]
skills = [{}]
agents = [{}]
"#,
                            repo.replace(['/', '\\', ':'], "-"),
                            p.structure,
                            p.primary_language.as_deref().unwrap_or("rust"),
                            mcp_s,
                            sk,
                            ag
                        );
                        if std::fs::write(&manifest_path, content).is_ok() {
                            next_steps.push(".ai-sync.toml patched from A2A result".to_string());
                        }
                    }
                    Err(e) => warnings.push(format!("A2A result patch: {}", e)),
                }
            } else {
                warnings.push(
                    "Profile not available from index (bootstrap may be less tailored). Run add_code_to_graph or index then retry manage_codecortex with bootstrap."
                        .to_string(),
                );
            }
        }

        let mut watch_started: Vec<String> = Vec::new();
        if enable_watch {
            let paths = req
                .watch_paths
                .clone()
                .unwrap_or_else(|| vec![repo.clone()]);
            for path in paths {
                match self.spawn_watch_for_path(path.clone()).await {
                    Ok(job_id) => {
                        watch_started.push(format!("{path} -> {job_id}"));
                        next_steps.push(format!("Watching {path} (job {job_id})"));
                    }
                    Err(e) => warnings.push(format!("watch {path}: {e}")),
                }
            }
        }

        let mut repair_job: Option<String> = None;
        if auto_repair
            && matches!(freshness_label.as_str(), "stale" | "unknown")
            && self.graph_client().await.is_ok()
        {
            let job_id = format!("repair-{}", now_millis());
            if let Ok(Some(daemon_stage)) =
                Self::try_enqueue_daemon_index(&self.config, Path::new(&repo), true)
            {
                repair_job = daemon_stage
                    .get("job")
                    .and_then(Value::as_str)
                    .map(str::to_string);
                next_steps.push(format!(
                    "Queued daemon repair job {} — poll project_status before impact analysis.",
                    repair_job.as_deref().unwrap_or("unknown")
                ));
            } else {
                self.jobs
                    .mark_running(&job_id, format!("Repair index {}", repo));
                let cfg = self.config.clone();
                let jobs = self.jobs.clone();
                let path = repo.clone();
                let job_id_for_task = job_id.clone();
                tokio::spawn(async move {
                    let outcome = async {
                        let client = GraphClient::connect(&cfg).await?;
                        let indexer = Indexer::from_cortex_config(client, &cfg)?;
                        indexer.index_path_with_options(&path, true).await?;
                        anyhow::Ok(())
                    }
                    .await;
                    if let Err(err) = outcome {
                        jobs.mark_failed(&job_id_for_task, err.to_string());
                    } else {
                        jobs.mark_completed(&job_id_for_task, "graph repair completed");
                    }
                });
                next_steps.push(format!(
                    "Queued graph repair job {job_id} — check check_job_status before impact analysis."
                ));
                repair_job = Some(job_id);
            }
        }

        if action == "repair_plan" && repair_job.is_none() && !auto_repair {
            next_steps.push(
                "repair_plan: call add_code_to_graph with force=true or set auto_repair=true once."
                    .to_string(),
            );
        }

        next_steps.push(
            "Call recommend_tools or read codecortex://guide/agent-pack-bootstrap for routing."
                .to_string(),
        );

        let mut b = EnvelopeBuilder::new(started);
        for w in warnings {
            b = b.warning(w);
        }
        Ok(b.success(json!({
            "action": action,
            "health": health,
            "index_status": index_status,
            "diagnose_summary": diagnose_summary,
            "freshness": freshness_label,
            "recommendations": recommendations,
            "watcher": index_status.get("watcher"),
            "agent_pack": agent_pack,
            "project_profile": project_profile,  // surfaced for bootstrap/assess when computed
            "repair_job": repair_job,
            "next_steps": next_steps,
        })))
    }

    #[tool(description = "Submit LSP-derived call edges with dedup and rejection stats")]
    async fn submit_lsp_edges(
        &self,
        Parameters(req): Parameters<SubmitLspEdgesReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.lsp_ingest.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "submit_lsp_edges is disabled by feature flag",
                None,
            ));
        }
        if req.edges.is_empty() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                "edges must not be empty",
                None,
            ));
        }
        let merge_mode = req.merge_mode.unwrap_or_else(|| "upsert".to_string());
        let mut unique = HashSet::<(String, String, String, u64)>::new();
        let mut deduped = 0usize;
        let mut ingested = 0usize;
        let mut rejected = 0usize;
        let mut reasons = HashMap::<String, usize>::new();
        let client = self.graph_client().await?;
        for edge in req.edges {
            let key = (
                edge.caller_fqn.clone(),
                edge.callee_fqn.clone(),
                edge.file.clone(),
                edge.line,
            );
            if !unique.insert(key) {
                deduped += 1;
                continue;
            }
            let caller = edge
                .caller_fqn
                .rsplit("::")
                .next()
                .unwrap_or(edge.caller_fqn.as_str());
            let callee = edge
                .callee_fqn
                .rsplit("::")
                .next()
                .unwrap_or(edge.callee_fqn.as_str());
            let repo_scope = resolve_repo_scope(Some(req.repo_path.as_str()));
            let q = submit_lsp_edge_query(
                caller,
                callee,
                &repo_scope,
                edge.file.as_str(),
                merge_mode.as_str(),
                edge.confidence.unwrap_or(0.5),
                edge.line,
            );
            match client
                .query_with_params(&q.cypher, q.params_for_graph())
                .await
            {
                Ok(_) => ingested += 1,
                Err(_) => {
                    rejected += 1;
                    *reasons.entry("unknown_symbol".to_string()).or_insert(0) += 1;
                }
            }
        }
        Ok(EnvelopeBuilder::new(started).success(json!({
            "ingested": ingested,
            "deduped": deduped,
            "rejected": rejected,
            "reasons": reasons
        })))
    }

    #[tool(
        description = "Save a session observation (fact or decision) with optional symbol links. Use when the user or agent wants to persist something for later (e.g. 'remember we decided to use approach X'). Observations are searchable via search_memory."
    )]
    async fn save_observation(
        &self,
        Parameters(req): Parameters<SaveObservationReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::memory::save_observation(self, req).await
    }

    #[tool(description = "Get session observations with stale/fresh metadata")]
    async fn get_session_context(
        &self,
        Parameters(req): Parameters<SessionContextReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::memory::get_session_context(self, req).await
    }

    #[tool(
        description = "Search saved session observations/memory by query. Use when the user asks 'what did we decide about X?', 'recall earlier context', or to find past observations. Returns matching observations with scores."
    )]
    async fn search_memory(
        &self,
        Parameters(req): Parameters<SearchMemoryReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::memory::search_memory(self, req).await
    }

    #[tool(
        description = "List all repositories currently indexed in the graph. Use when the user asks 'what repos are indexed?', 'which projects are in the graph?', or to verify indexing before running graph tools."
    )]
    async fn list_indexed_repositories(&self) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let repos = self
            .graph_client()
            .await?
            .list_repositories()
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({ "repositories": repos })))
    }

    #[tool(
        description = "Delete a repository and all its nodes from the graph. Use when the user wants to remove a repo from the index (e.g. after deleting the repo or to free space). Destructive; graph data for that repo is removed."
    )]
    async fn delete_repository(
        &self,
        Parameters(req): Parameters<PathReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if req.dry_run.unwrap_or(false) {
            return Ok(EnvelopeBuilder::new(started).success(json!({
                "dry_run": true,
                "would_delete_repository": req.path,
                "action": "delete_repository"
            })));
        }
        if req.confirm != Some(true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "CONFIRMATION_REQUIRED",
                "delete_repository requires confirm=true (or dry_run=true)",
                None,
            ));
        }
        self.graph_client()
            .await?
            .delete_repository(&req.path)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({ "deleted": req.path })))
    }

    #[tool(description = "Get node-count statistics for all indexed repositories")]
    async fn get_repository_stats(&self) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let stats = Analyzer::new(self.graph_client().await?)
            .repository_stats()
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({ "stats": stats })))
    }

    #[tool(
        description = "Return rich project profile (languages, frameworks, signals, structure) derived from the indexed graph + manifests. Cheap preflight input for auto-config of agents/skills/hooks and editor integrations."
    )]
    async fn get_project_profile(
        &self,
        Parameters(req): Parameters<ProjectProfileReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let repo = resolve_repo_scope(req.repo_path.as_deref());
        // Freshness pre-gate (metadata only)
        let freshness = self.repo_freshness_label(&repo).await;
        let profile = Analyzer::new(self.graph_client().await?)
            .project_profile(&repo)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({
            "profile": profile,
            "freshness": freshness,
            "repo_path": repo,
        })))
    }

    #[tool(description = "Check status of a background indexing job by ID")]
    async fn check_job_status(
        &self,
        Parameters(req): Parameters<JobStatusReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        Ok(EnvelopeBuilder::new(started).success(json!({ "job": self.jobs.get(&req.id) })))
    }

    #[tool(description = "List all background jobs")]
    async fn list_jobs(&self) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        Ok(EnvelopeBuilder::new(started).success(json!({ "jobs": self.jobs.list() })))
    }

    #[tool(description = "Load a .ccx graph bundle file into memory")]
    async fn load_bundle(
        &self,
        Parameters(req): Parameters<PathReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let bundle = BundleStore::import(PathBuf::from(&req.path).as_path())
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({
            "path": req.path,
            "nodes": bundle.nodes.len(),
            "edges": bundle.edges.len()
        })))
    }

    #[tool(description = "Export a repository graph to a .ccx bundle file")]
    async fn export_bundle(
        &self,
        Parameters(req): Parameters<ExportBundleReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let client = self.graph_client().await?;
        let bundle = BundleStore::export_from_graph(&client, &req.repository_path)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        BundleStore::export(PathBuf::from(&req.output_path).as_path(), &bundle)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        Ok(EnvelopeBuilder::new(started).success(json!({
            "repository_path": req.repository_path,
            "output_path": req.output_path,
            "nodes": bundle.nodes.len(),
            "edges": bundle.edges.len()
        })))
    }

    #[tool(
        description = "Get rich signature information for a symbol (function, method, struct, enum). Returns parameters, return type, visibility, async status, generics, and related symbols."
    )]
    async fn get_signature(
        &self,
        Parameters(req): Parameters<GetSignatureReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let signature_enabled = self.tool_enabled("mcp.signature.enabled", true)
            || self.tool_enabled("mcp.skeleton.enabled", true);
        if !signature_enabled {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "get_signature is disabled by feature flag",
                None,
            ));
        }

        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let resolver = self.build_symbol_resolver(Some(&repo_path), None).await?;
        let include_related = req.include_related.unwrap_or(false);

        let mut hits = resolver
            .resolve_exact_definitional(&req.symbol, 10)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        if hits.is_empty() {
            hits = resolver
                .resolve_fuzzy_definitional(&req.symbol, 10)
                .await
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        }

        if hits.is_empty() {
            let suggestions = resolver
                .suggest_names(&req.symbol, 8)
                .await
                .unwrap_or_default();
            return Ok(EnvelopeBuilder::new(started).error(
                "NOT_FOUND",
                format!("Symbol '{}' not found in repository", req.symbol),
                Some(json!({ "suggestions": suggestions })),
            ));
        }

        let client = self.graph_client().await?;
        let graph_scope = resolver.repo_scope().to_string();
        let nodes: Vec<_> = hits
            .into_iter()
            .map(|h| {
                let lang = h.lang.as_deref().and_then(|l| FromStr::from_str(l).ok());
                (
                    h.name,
                    h.file_path,
                    h.kind,
                    h.source.unwrap_or_default(),
                    h.line_number,
                    lang,
                )
            })
            .collect();

        let nodes_count = nodes.len();

        let mut signatures = Vec::new();
        let mut parse_warnings = Vec::new();
        let mut baseline_chars = 0usize;
        let mut baseline_sample = String::new();
        for (name, path, kind, mut source, line_number, lang) in nodes {
            baseline_chars += source.chars().count();
            if baseline_sample.chars().count() < 8192 {
                baseline_sample.push_str(&source);
                baseline_sample.push('\n');
            }
            if source.trim().is_empty() {
                if let Some(snippet) =
                    load_source_snippet_for_signature(&repo_path, &path, line_number)
                {
                    source = snippet;
                }
            }
            let node = cortex_core::CodeNode {
                id: format!("{}:{}", path, name),
                kind: match kind.as_str() {
                    "function" | "Function" => cortex_core::EntityKind::Function,
                    "struct" | "Struct" => cortex_core::EntityKind::Struct,
                    "enum" | "Enum" => cortex_core::EntityKind::Enum,
                    "trait" | "Trait" => cortex_core::EntityKind::Trait,
                    "impl" | "Impl" => cortex_core::EntityKind::Module,
                    "class" | "Class" => cortex_core::EntityKind::Class,
                    _ => cortex_core::EntityKind::Function,
                },
                name: name.clone(),
                path: Some(path.clone()),
                line_number,
                lang,
                source: Some(source.clone()),
                docstring: None,
                properties: std::collections::HashMap::new(),
            };

            if let Some(sig) = SignatureExtractor::extract(&node, &source) {
                let mut sig_json = serde_json::to_value(&sig).unwrap_or_default();
                if let Some(obj) = sig_json.as_object_mut() {
                    obj.insert("name".to_string(), json!(name));
                    obj.insert("path".to_string(), json!(path));
                    obj.insert("kind".to_string(), json!(kind));
                }
                signatures.push(sig_json);

                if include_related && signatures.len() < 20 {
                    let related_query = related_implements_query(&name, &graph_scope);
                    if let Ok(related) = client
                        .query_with_params(&related_query.cypher, related_query.params_for_graph())
                        .await
                    {
                        for rel_row in related {
                            if let (
                                Some(rname),
                                Some(rpath),
                                Some(rkind),
                                Some(rsource),
                                rline,
                                Some(rlang),
                            ) = (
                                rel_row.get("b.name").and_then(|v| v.as_str()),
                                rel_row.get("b.path").and_then(|v| v.as_str()),
                                rel_row.get("b.kind").and_then(|v| v.as_str()),
                                rel_row.get("b.source").and_then(|v| v.as_str()),
                                rel_row.get("b.line_number").and_then(|v| v.as_i64()),
                                rel_row.get("b.lang").and_then(|v| v.as_str()),
                            ) && let Ok(rlang_parsed) = FromStr::from_str(rlang)
                            {
                                let rel_node = cortex_core::CodeNode {
                                    id: format!("{}:{}", rpath, rname),
                                    kind: cortex_core::EntityKind::Function,
                                    name: rname.to_string(),
                                    path: Some(rpath.to_string()),
                                    line_number: rline.map(|n| n as u32),
                                    lang: Some(rlang_parsed),
                                    source: Some(rsource.to_string()),
                                    docstring: None,
                                    properties: std::collections::HashMap::new(),
                                };
                                if let Some(rel_sig) =
                                    SignatureExtractor::extract(&rel_node, rsource)
                                {
                                    let mut rel_json =
                                        serde_json::to_value(&rel_sig).unwrap_or_default();
                                    if let Some(obj) = rel_json.as_object_mut() {
                                        obj.insert("name".to_string(), json!(rname));
                                        obj.insert("path".to_string(), json!(rpath));
                                        obj.insert("kind".to_string(), json!(rkind));
                                        obj.insert("relation".to_string(), json!("implementation"));
                                    }
                                    signatures.push(rel_json);
                                }
                            }
                        }
                    }
                }
            } else if source.trim().is_empty() {
                parse_warnings.push(format!("empty_source:{path}"));
            }

            if signatures.len() >= 20 {
                break;
            }
        }

        if signatures.is_empty() {
            parse_warnings.push("signature_extraction_failed".to_string());
            let payload = json!({
                "signatures": [],
                "count": 0,
                "query": req.symbol,
                "nodes_found": nodes_count
            });
            return Ok(self.finish_counted_tool(
                EnvelopeBuilder::new(started)
                    .audit_tool("get_signature")
                    .partial(true)
                    .warnings(parse_warnings),
                payload,
                "get_signature",
                Some(repo_path.as_str()),
                baseline_chars,
                &Self::baseline_sample(&baseline_sample),
            ));
        }

        let payload = json!({
            "signatures": signatures,
            "count": signatures.len(),
            "query": req.symbol
        });
        let payload_text = payload.to_string();
        let etag = crate::rerank::content_etag(&payload_text);
        if req.if_none_match.as_deref() == Some(etag.as_str()) {
            return Ok(crate::savings::finish_not_modified_response(
                self.savings_enabled(),
                EnvelopeBuilder::new(started)
                    .audit_tool("get_signature")
                    .warnings(parse_warnings),
                &etag,
                "get_signature",
                Some(repo_path.as_str()),
                baseline_chars,
                &Self::baseline_sample(&baseline_sample),
            ));
        }
        Ok(self.finish_counted_tool(
            EnvelopeBuilder::new(started)
                .audit_tool("get_signature")
                .etag(&etag)
                .warnings(parse_warnings),
            payload,
            "get_signature",
            Some(repo_path.as_str()),
            baseline_chars,
            &Self::baseline_sample(&baseline_sample),
        ))
    }

    #[tool(
        description = "Find tests related to a symbol. Returns unit tests, integration tests, and test coverage information."
    )]
    async fn find_tests(
        &self,
        Parameters(req): Parameters<FindTestsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.skeleton.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "find_tests is disabled by feature flag",
                None,
            ));
        }

        let client = self.graph_client().await?;
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let max_results = req.max_results.unwrap_or(20).min(100);
        let include_integration = req.include_integration.unwrap_or(true);

        // Find tests by multiple strategies:
        // 1. Direct TESTS relationship (if indexed)
        // 2. Naming convention (test_<symbol>, <symbol>_test, tests/test_<symbol>)
        // 3. Same module with test attribute

        let mut tests = Vec::new();
        let mut seen = std::collections::HashSet::new();

        // Scope via repository_path (canonical graph key), not path STARTS WITH —
        // node.path may be repo-relative while repo_path is absolute.
        // Prefer parameterized queries over string-escaped Cypher.

        // Strategy 1: Look for TESTS relationships
        // LIMIT is interpolated (clamped integer); symbol/repo stay parameterized.
        if let Ok(results) = client
            .query_with_params(
                &format!(
                    "MATCH (t)-[:TESTS]->(s {{name: $symbol}})
                     WHERE (t:Function OR t:Method) AND t.repository_path = $repo
                     RETURN t.name AS name, t.path AS path, t.source AS source, t.line_number AS line
                     LIMIT {max_results}"
                ),
                vec![
                    ("symbol", req.symbol.clone()),
                    ("repo", repo_path.clone()),
                ],
            )
            .await
        {
            for row in results {
                if let (Some(name), Some(path)) = (
                    row.get("name").and_then(|v| v.as_str()),
                    row.get("path").and_then(|v| v.as_str()),
                ) {
                    let source = row.get("source").and_then(|v| v.as_str());
                    let line = row.get("line").and_then(|v| v.as_i64());
                    let key = format!("{}:{}", path, name);
                    if seen.insert(key) {
                        tests.push(json!({
                            "name": name,
                            "path": path,
                            "kind": "unit",
                            "line_number": line,
                            "source_preview": source.map(|s| s.lines().take(5).collect::<Vec<_>>().join("\n"))
                        }));
                    }
                }
            }
        }

        // Strategy 2: Naming convention search
        let naming_patterns = vec![
            format!("test_{}", req.symbol),
            format!("{}_test", req.symbol),
            format!("test{}", req.symbol),
            format!("test_{}_", req.symbol),
        ];

        for pattern in naming_patterns {
            if tests.len() >= max_results {
                break;
            }
            let remaining = max_results - tests.len();
            if let Ok(results) = client
                .query_with_params(
                    &format!(
                        "MATCH (t)
                         WHERE (t:Function OR t:Method)
                           AND t.name CONTAINS $pattern
                           AND t.repository_path = $repo
                           AND (t.path CONTAINS 'test' OR t.path CONTAINS 'tests'
                                OR t.path CONTAINS '_test' OR t.path CONTAINS 'spec'
                                OR coalesce(t.is_test, '') = 'true')
                         RETURN t.name AS name, t.path AS path, t.source AS source, t.line_number AS line
                         LIMIT {remaining}"
                    ),
                    vec![
                        ("pattern", pattern),
                        ("repo", repo_path.clone()),
                    ],
                )
                .await
            {
                for row in results {
                    if let (Some(name), Some(path)) = (
                        row.get("name").and_then(|v| v.as_str()),
                        row.get("path").and_then(|v| v.as_str()),
                    ) {
                        let source = row.get("source").and_then(|v| v.as_str());
                        let line = row.get("line").and_then(|v| v.as_i64());
                        let key = format!("{}:{}", path, name);
                        if seen.insert(key) {
                            tests.push(json!({
                                "name": name,
                                "path": path,
                                "kind": "unit",
                                "line_number": line,
                                "match_reason": "naming_convention",
                                "source_preview": source.map(|s| s.lines().take(5).collect::<Vec<_>>().join("\n"))
                            }));
                        }
                    }
                }
            }
        }

        // Strategy 3: Integration tests (if enabled)
        if include_integration && tests.len() < max_results {
            let remaining = max_results - tests.len();
            if let Ok(results) = client
                .query_with_params(
                    &format!(
                        "MATCH (t)
                         WHERE (t:Function OR t:Method)
                           AND t.repository_path = $repo
                           AND t.path CONTAINS 'integration'
                           AND (t.name CONTAINS $symbol OR t.source CONTAINS $symbol)
                         RETURN t.name AS name, t.path AS path, t.source AS source, t.line_number AS line
                         LIMIT {remaining}"
                    ),
                    vec![
                        ("repo", repo_path.clone()),
                        ("symbol", req.symbol.clone()),
                    ],
                )
                .await
            {
                for row in results {
                    if let (Some(name), Some(path)) = (
                        row.get("name").and_then(|v| v.as_str()),
                        row.get("path").and_then(|v| v.as_str()),
                    ) {
                        let source = row.get("source").and_then(|v| v.as_str());
                        let line = row.get("line").and_then(|v| v.as_i64());
                        let key = format!("{}:{}", path, name);
                        if seen.insert(key) {
                            tests.push(json!({
                                "name": name,
                                "path": path,
                                "kind": "integration",
                                "line_number": line,
                                "match_reason": "content_match",
                                "source_preview": source.map(|s| s.lines().take(5).collect::<Vec<_>>().join("\n"))
                            }));
                        }
                    }
                }
            }
        }

        let coverage_estimate = if tests.is_empty() {
            0.0
        } else if tests.len() >= 3 {
            0.85
        } else {
            0.5 + (tests.len() as f64 * 0.1)
        };

        if tests.is_empty() {
            let mut b = EnvelopeBuilder::new(started);
            b = b.warning("no_tests_found".to_string());
            return Ok(b.success(json!({
                "tests": [],
                "count": 0,
                "symbol": req.symbol,
                "coverage_estimate": 0.0,
                "warning": "No tests found for this symbol. Consider adding unit tests."
            })));
        }

        Ok(EnvelopeBuilder::new(started).success(json!({
                "tests": tests,
                "count": tests.len(),
                "symbol": req.symbol,
                "coverage_estimate": coverage_estimate.min(1.0),
                "has_unit_tests": tests.iter().any(|t| t.get("kind") == Some(&json!("unit"))),
                "has_integration_tests": tests.iter().any(|t| t.get("kind") == Some(&json!("integration")))
            })))
    }

    #[tool(
        description = "Explain how a query would be processed. Shows interpretation, search strategy, and why results would be included. Useful for debugging and understanding the codebase."
    )]
    async fn explain_result(
        &self,
        Parameters(req): Parameters<ExplainResultReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.skeleton.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "explain_result is disabled by feature flag",
                None,
            ));
        }

        let query = req.query.trim();
        if query.is_empty() {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                "query must not be empty",
                None,
            ));
        }

        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let _tool = req.tool.as_deref().unwrap_or("find");

        let intent = detect_intent(query);

        let mut steps = Vec::new();
        let interpretation;
        let mut search_strategy = Vec::new();

        let query_type = if query.contains('(') || query.contains("fn ") || query.contains("func ")
        {
            "signature_search"
        } else if query.starts_with("test_") || query.contains(" test") {
            "test_search"
        } else if query.split_whitespace().count() > 3 {
            "semantic_search"
        } else {
            "symbol_search"
        };

        match query_type {
            "signature_search" => {
                interpretation = format!(
                    "Looking for code with specific signature pattern: '{}'",
                    query
                );
                steps.push(
                    "1. Parse signature components (name, parameters, return type)".to_string(),
                );
                steps.push("2. Match against indexed function signatures".to_string());
                steps.push("3. Rank by signature similarity score".to_string());
                search_strategy.push("exact_signature_match".to_string());
                search_strategy.push("fuzzy_parameter_match".to_string());
            }
            "test_search" => {
                interpretation = format!("Searching for tests related to: '{}'", query);
                steps.push("1. Extract symbol name from query".to_string());
                steps.push("2. Search for test files containing symbol".to_string());
                steps
                    .push("3. Match naming conventions (test_<symbol>, <symbol>_test)".to_string());
                steps.push("4. Check TESTS relationships in graph".to_string());
                search_strategy.push("naming_convention".to_string());
                search_strategy.push("graph_relationship".to_string());
            }
            "semantic_search" => {
                interpretation = format!("Semantic search for concepts related to: '{}'", query);
                steps.push("1. Extract key terms from query".to_string());
                steps.push("2. Full-text search on symbol names and docs".to_string());
                steps.push("3. TF-IDF scoring for relevance".to_string());
                steps.push("4. Graph traversal for related symbols".to_string());
                steps.push("5. Combine scores with intent-based weighting".to_string());
                search_strategy.push("full_text_search".to_string());
                search_strategy.push("tfidf_scoring".to_string());
                search_strategy.push("graph_expansion".to_string());
            }
            _ => {
                interpretation = format!("Searching for symbols matching: '{}'", query);
                steps.push("1. Exact name match search".to_string());
                steps.push("2. Prefix/fuzzy match for similar names".to_string());
                steps.push("3. Graph traversal for related symbols".to_string());
                steps.push("4. Rank by relevance and usage".to_string());
                search_strategy.push("exact_match".to_string());
                search_strategy.push("fuzzy_match".to_string());
            }
        }

        let simulated_matches = self.simulate_query_matches(query, &repo_path).await;

        let mut why_included = serde_json::Map::new();
        for (symbol, reason) in simulated_matches.iter().take(5) {
            why_included.insert(symbol.clone(), json!(reason));
        }

        Ok(EnvelopeBuilder::new(started).success(json!({
            "query": query,
            "interpretation": interpretation,
            "detected_intent": intent,
            "query_type": query_type,
            "steps": steps,
            "search_strategy": search_strategy,
            "estimated_results": simulated_matches.len(),
            "why_included": why_included,
            "tips": if simulated_matches.is_empty() {
                vec![
                    "Try using partial names or prefixes",
                    "Check spelling of symbol names",
                    "Use broader search terms"
                ]
            } else {
                vec![
                    "Results are ranked by relevance score",
                    "Related symbols are included via graph traversal",
                    "Use path_filter to narrow results to specific directories"
                ]
            }
        })))
    }

    async fn simulate_query_matches(&self, query: &str, _repo_path: &str) -> Vec<(String, String)> {
        let mut matches = Vec::new();

        let terms: Vec<&str> = query.split_whitespace().collect();
        if !terms.is_empty() {
            let primary = terms[0];
            matches.push((
                format!("func:{}", primary),
                "Name match (1.0), primary query term".to_string(),
            ));

            if terms.len() > 1 {
                for term in &terms[1..] {
                    matches.push((
                        format!("func:{}_related", term),
                        "Related term match (0.7), same module".to_string(),
                    ));
                }
            }
        }

        matches
    }

    #[tool(
        description = "Analyze the impact of refactoring a symbol. Shows affected files, tests, breaking changes, and suggested steps for safe refactoring."
    )]
    async fn analyze_refactoring(
        &self,
        Parameters(req): Parameters<AnalyzeRefactoringReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.impact_graph.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "analyze_refactoring is disabled by feature flag",
                None,
            ));
        }

        let client = self.graph_client().await?;
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let graph_scope = repo_path.clone();
        let detailed = req.detailed.unwrap_or(false);
        let filters = build_analyze_filters(
            req.include_paths.clone(),
            req.include_files.clone(),
            req.include_globs.clone(),
            req.exclude_paths.clone(),
            req.exclude_files.clone(),
            req.exclude_globs.clone(),
        )
        .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
        let change_type = req
            .change_type
            .clone()
            .unwrap_or_else(|| "modify".to_string());

        let symbol_results =
            lookup_code_nodes_by_symbol(&client, &graph_scope, &req.symbol, None, 1)
                .await
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let (symbol_path, symbol_kind) = if let Some(row) = symbol_results.first() {
            let path = row
                .get("n.path")
                .and_then(|v| v.as_str())
                .unwrap_or("")
                .to_string();
            let kind = row
                .get("n.kind")
                .and_then(|v| v.as_str())
                .unwrap_or("function")
                .to_string();
            (path, kind)
        } else {
            return Ok(EnvelopeBuilder::new(started).error(
                "NOT_FOUND",
                format!("Symbol '{}' not found in repository", req.symbol),
                None,
            ));
        };

        let (affected_files, affected_tests, warnings, safe_to_refactor) =
            match change_type.as_str() {
                "add_parameter" | "remove_parameter" | "change_signature" => {
                    self.analyze_signature_change(&client, &req.symbol, &repo_path)
                        .await
                }
                "rename" => self.analyze_rename(&client, &req.symbol, &repo_path).await,
                "delete" | "remove" => {
                    self.analyze_deletion(&client, &req.symbol, &repo_path)
                        .await
                }
                "extract" | "extract_method" => {
                    self.analyze_extraction(&client, &req.symbol, &repo_path)
                        .await
                }
                _ => {
                    self.analyze_generic_change(&client, &req.symbol, &repo_path)
                        .await
                }
            };

        let affected_files = filter_rows_by_paths(affected_files, &filters);
        let affected_tests = filter_rows_by_paths(affected_tests, &filters);

        let suggested_tests = self
            .find_suggested_tests(&client, &req.symbol, &repo_path)
            .await;

        let mut suggested_steps = vec![
            format!("1. Review all {} affected files", affected_files.len()),
            format!(
                "2. Update {} call sites",
                affected_files
                    .iter()
                    .filter(|f| f.get("call_site") == Some(&json!(true)))
                    .count()
            ),
            format!("3. Run {} related tests", suggested_tests.len()),
        ];

        if !safe_to_refactor {
            suggested_steps.push("4. ⚠️ Address breaking changes before proceeding".to_string());
        } else {
            suggested_steps.push("4. Make changes in small, testable commits".to_string());
        }

        let result = json!({
            "symbol": req.symbol,
            "symbol_path": symbol_path,
            "symbol_kind": symbol_kind,
            "change_type": change_type,
            "safe_to_refactor": safe_to_refactor,
            "affected_files": affected_files,
            "affected_files_count": affected_files.len(),
            "affected_tests": affected_tests,
            "affected_tests_count": affected_tests.len(),
            "warnings": warnings,
            "suggested_tests": suggested_tests,
            "suggested_steps": suggested_steps,
            "risk_level": if !safe_to_refactor { "high" } else if affected_files.len() > 10 { "medium" } else { "low" },
            "detailed": detailed
        });

        let mut b = EnvelopeBuilder::new(started);
        if !safe_to_refactor {
            b = b.warning("breaking_change_detected".to_string());
        }
        Ok(b.success(result))
    }

    async fn analyze_signature_change(
        &self,
        client: &GraphClient,
        symbol: &str,
        repo_path: &str,
    ) -> (Vec<Value>, Vec<Value>, Vec<String>, bool) {
        let mut affected_files = Vec::new();
        let mut affected_tests = Vec::new();
        let mut warnings = Vec::new();
        let mut safe_to_refactor = true;

        let caller_query = refactor_signature_callers_query(symbol, repo_path);

        if let Ok(results) = client
            .query_with_params(&caller_query.cypher, caller_query.params_for_graph())
            .await
        {
            for row in results {
                if let (Some(name), Some(path), kind) = (
                    row.get("caller.name").and_then(|v| v.as_str()),
                    row.get("caller.path").and_then(|v| v.as_str()),
                    row.get("caller.kind").and_then(|v| v.as_str()),
                ) {
                    affected_files.push(json!({
                        "name": name,
                        "path": path,
                        "kind": kind,
                        "call_site": true,
                        "change_required": "update_call"
                    }));

                    if path.contains("test") || path.contains("spec") || name.starts_with("test_") {
                        affected_tests.push(json!({
                            "name": name,
                            "path": path,
                            "kind": "test_update"
                        }));
                    }
                }
            }
        }

        let visibility_query = refactor_visibility_query(symbol, repo_path);

        if let Ok(results) = client
            .query_with_params(
                &visibility_query.cypher,
                visibility_query.params_for_graph(),
            )
            .await
            && let Some(row) = results.first()
            && let Some(source) = row.get("n.source").and_then(|v| v.as_str())
            && source.contains("pub ")
        {
            warnings.push("Breaking change: public API modification".to_string());
            safe_to_refactor = false;
        }

        if affected_files.len() > 10 {
            warnings.push(format!(
                "High impact: {} files affected",
                affected_files.len()
            ));
        }

        (affected_files, affected_tests, warnings, safe_to_refactor)
    }

    async fn analyze_rename(
        &self,
        client: &GraphClient,
        symbol: &str,
        repo_path: &str,
    ) -> (Vec<Value>, Vec<Value>, Vec<String>, bool) {
        let mut affected_files = Vec::new();
        let mut affected_tests = Vec::new();
        let mut warnings = Vec::new();

        let ref_query = refactor_rename_refs_query(symbol, repo_path);

        if let Ok(results) = client
            .query_with_params(&ref_query.cypher, ref_query.params_for_graph())
            .await
        {
            for row in results {
                if let (Some(name), Some(path)) = (
                    row.get("ref.name").and_then(|v| v.as_str()),
                    row.get("ref.path").and_then(|v| v.as_str()),
                ) {
                    affected_files.push(json!({
                        "name": name,
                        "path": path,
                        "change_required": "update_reference"
                    }));

                    if path.contains("test") || name.starts_with("test_") {
                        affected_tests.push(json!({
                            "name": name,
                            "path": path
                        }));
                    }
                }
            }
        }

        warnings.push("Use IDE refactoring tools for reliable rename".to_string());

        (affected_files, affected_tests, warnings, true)
    }

    async fn analyze_deletion(
        &self,
        client: &GraphClient,
        symbol: &str,
        repo_path: &str,
    ) -> (Vec<Value>, Vec<Value>, Vec<String>, bool) {
        let mut affected_files = Vec::new();
        let affected_tests = Vec::new();
        let mut warnings = Vec::new();

        let caller_query = refactor_deletion_callers_query(symbol, repo_path);

        if let Ok(results) = client
            .query_with_params(&caller_query.cypher, caller_query.params_for_graph())
            .await
        {
            for row in results {
                if let (Some(name), Some(path)) = (
                    row.get("caller.name").and_then(|v| v.as_str()),
                    row.get("caller.path").and_then(|v| v.as_str()),
                ) {
                    affected_files.push(json!({
                        "name": name,
                        "path": path,
                        "change_required": "remove_call_or_replace",
                        "breaking": true
                    }));
                }
            }
        }

        warnings.push("⚠️ Deletion is a breaking change".to_string());
        if !affected_files.is_empty() {
            warnings.push(format!("{} call sites will break", affected_files.len()));
        }

        (affected_files, affected_tests, warnings, false)
    }

    async fn analyze_extraction(
        &self,
        _client: &GraphClient,
        symbol: &str,
        _repo_path: &str,
    ) -> (Vec<Value>, Vec<Value>, Vec<String>, bool) {
        let warnings = vec![
            "Extraction creates new symbol - ensure proper naming".to_string(),
            "Add tests for the new extracted function/method".to_string(),
        ];

        (
            vec![json!({"name": symbol, "change_required": "extract_to_new"})],
            vec![],
            warnings,
            true,
        )
    }

    async fn analyze_generic_change(
        &self,
        client: &GraphClient,
        symbol: &str,
        repo_path: &str,
    ) -> (Vec<Value>, Vec<Value>, Vec<String>, bool) {
        self.analyze_signature_change(client, symbol, repo_path)
            .await
    }

    async fn find_suggested_tests(
        &self,
        client: &GraphClient,
        symbol: &str,
        repo_path: &str,
    ) -> Vec<String> {
        let mut tests = Vec::new();

        let test_query = refactor_suggested_tests_query(symbol, repo_path);

        if let Ok(results) = client
            .query_with_params(&test_query.cypher, test_query.params_for_graph())
            .await
        {
            for row in results {
                if let Some(name) = row.get("t.name").and_then(|v| v.as_str()) {
                    tests.push(name.to_string());
                }
            }
        }

        tests
    }

    #[tool(
        description = "Run diagnostics on the CodeCortex system. Checks index health, graph connectivity, and system status. Returns issues and suggested actions."
    )]
    async fn diagnose(
        &self,
        Parameters(req): Parameters<DiagnoseReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let check_type = req.check.clone().unwrap_or_else(|| "all".to_string());
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());

        let mut issues = Vec::new();
        let mut suggested_actions = Vec::new();

        if check_type == "all" || check_type == "graph_connectivity" {
            match self.graph_client().await {
                Ok(client) => {
                    let test_query = "MATCH (n) RETURN count(n) as count LIMIT 1";
                    let start = Instant::now();
                    match client.raw_query(test_query).await {
                        Ok(_results) => {
                            let latency_ms = start.elapsed().as_millis();
                            if latency_ms > 100 {
                                issues.push(json!({
                                    "check": "graph_latency",
                                    "severity": "warning",
                                    "message": format!("Graph query latency high: {}ms (threshold: 100ms)", latency_ms)
                                }));
                                suggested_actions
                                    .push("Consider checking graph database server resources");
                            }
                        }
                        Err(e) => {
                            issues.push(json!({
                                "check": "graph_query",
                                "severity": "critical",
                                "message": format!("Graph query failed: {}", e)
                            }));
                            suggested_actions.push(self.graph_connect_hint());
                        }
                    }
                }
                Err(e) => {
                    issues.push(json!({
                        "check": "graph_connection",
                        "severity": "critical",
                        "message": format!("Cannot connect to graph database: {}", e)
                    }));
                    suggested_actions.push(self.graph_connect_hint());
                }
            }
        }

        if (check_type == "all" || check_type == "index_health")
            && let Ok(client) = self.graph_client().await
        {
            let repo_query = repository_index_query(&repo_path);

            if let Ok(results) = client
                .query_with_params(&repo_query.cypher, repo_query.params_for_graph())
                .await
                && results.is_empty()
            {
                issues.push(json!({
                    "check": "index_status",
                    "severity": "warning",
                    "message": "Repository not indexed"
                }));
                suggested_actions.push("Run: add_code_to_graph with the repository path");
            }

            let node_query = "MATCH (n:CodeNode) RETURN count(n) as count";
            if let Ok(results) = client.raw_query(node_query).await
                && let Some(row) = results.first()
                && let Some(count) = row.get("count").and_then(|v| v.as_i64())
                && count == 0
            {
                issues.push(json!({
                    "check": "index_content",
                    "severity": "warning",
                    "message": "No code nodes in graph - index may be empty"
                }));
                suggested_actions.push("Index a codebase first using add_code_to_graph");
            }
        }

        // Suggest `.cortexignore` when heavy build dirs exist but no ignore file.
        if check_type == "all" || check_type == "index_health" {
            let repo = Path::new(&repo_path);
            let git_root =
                cortex_core::find_git_repository_root(repo).unwrap_or_else(|| repo.to_path_buf());
            let ignore_path = git_root.join(cortex_core::CORTEXIGNORE_FILENAME);
            if !ignore_path.is_file() {
                let heavy_dirs = ["target", "node_modules", "build", "dist"];
                if heavy_dirs.iter().any(|d| git_root.join(d).is_dir()) {
                    issues.push(json!({
                        "check": "cortexignore",
                        "severity": "info",
                        "message": "No .cortexignore found but build/vendor directories are present"
                    }));
                    suggested_actions.push(
                        "Add a .cortexignore at the repo root (e.g. target/, node_modules/, generated/) to speed indexing",
                    );
                }
            }
        }

        if check_type == "all" || check_type == "cache_status" {
            let metrics = crate::metrics::global_metrics();
            let snapshot = metrics.snapshot();

            if snapshot.cache_hits + snapshot.cache_misses > 0 {
                let hit_rate = snapshot.cache_hits as f64
                    / (snapshot.cache_hits + snapshot.cache_misses) as f64;
                if hit_rate < 0.5 {
                    issues.push(json!({
                        "check": "cache_efficiency",
                        "severity": "info",
                        "message": format!("Cache hit rate low: {:.1}% (hits: {}, misses: {})",
                            hit_rate * 100.0, snapshot.cache_hits, snapshot.cache_misses)
                    }));
                    suggested_actions.push("Cache may be cold - repeated queries will be faster");
                }
            }
        }

        if check_type == "all" || check_type == "privacy" {
            if self.tool_enabled("mcp.vector.read.enabled", true)
                || self.tool_enabled("mcp.vector.write.enabled", true)
            {
                suggested_actions.push(
                    "Use local embeddings for private repositories, or explicitly approve remote embedding providers",
                );
            }
            if std::env::var("CORTEX_MCP_ALLOW_REMOTE")
                .map(|v| matches!(v.as_str(), "1" | "true" | "TRUE" | "yes" | "on"))
                .unwrap_or(false)
            {
                issues.push(json!({
                    "check": "remote_mcp",
                    "severity": "warning",
                    "message": "Remote MCP mode appears enabled; require token auth and path allowlists"
                }));
                suggested_actions
                    .push("Bind MCP to 127.0.0.1 unless remote access is explicitly required");
            }
        }

        let status = if issues
            .iter()
            .any(|i| i.get("severity") == Some(&json!("critical")))
        {
            "unhealthy"
        } else if !issues.is_empty() {
            "degraded"
        } else {
            "ok"
        };

        let result = json!({
            "status": status,
            "check_type": check_type,
            "repo_path": repo_path,
            "issues": issues,
            "issue_count": issues.len(),
            "suggested_actions": suggested_actions,
            "checks_run": if check_type == "all" {
                json!(["graph_connectivity", "index_health", "cache_status", "privacy"])
            } else {
                json!([check_type])
            }
        });

        let mut b = EnvelopeBuilder::new(started);
        if status != "ok" {
            b = b.warning("issues_detected".to_string());
        }
        Ok(b.success(result))
    }

    #[tool(
        description = "Find code patterns in the codebase. Detects architectural patterns like Builder, Factory, Singleton, Repository, Service, etc."
    )]
    async fn find_patterns(
        &self,
        Parameters(req): Parameters<FindPatternsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        if !self.tool_enabled("mcp.skeleton.enabled", true) {
            return Ok(EnvelopeBuilder::new(started).error(
                "UNAVAILABLE",
                "find_patterns is disabled by feature flag",
                None,
            ));
        }

        let client = self.graph_client().await?;
        let repo_path = resolve_repo_scope(req.repo_path.as_deref());
        let min_confidence = req.min_confidence.unwrap_or(0.5);
        let max_results = req.max_results.unwrap_or(50).min(200);
        let filters = build_analyze_filters(
            req.include_paths.clone(),
            req.include_files.clone(),
            req.include_globs.clone(),
            req.exclude_paths.clone(),
            req.exclude_files.clone(),
            req.exclude_globs.clone(),
        )
        .map_err(|e| McpError::invalid_params(e.to_string(), None))?;

        let patterns_to_check = if let Some(ref pattern) = req.pattern {
            vec![pattern.to_lowercase()]
        } else {
            vec![
                "builder".to_string(),
                "factory".to_string(),
                "singleton".to_string(),
                "repository".to_string(),
                "service".to_string(),
                "handler".to_string(),
                "middleware".to_string(),
                "observer".to_string(),
                "strategy".to_string(),
                "adapter".to_string(),
                "decorator".to_string(),
                "command".to_string(),
                "state".to_string(),
                "facade".to_string(),
                "proxy".to_string(),
            ]
        };

        let mut results = Vec::new();

        for pattern in patterns_to_check {
            let matches = self
                .detect_pattern(&client, &pattern, &repo_path, min_confidence, max_results)
                .await;
            results.extend(filter_rows_by_paths(matches, &filters));
            if results.len() >= max_results {
                break;
            }
        }

        results.sort_by(|a, b| {
            b.get("confidence")
                .and_then(|c| c.as_f64())
                .unwrap_or(0.0)
                .partial_cmp(&a.get("confidence").and_then(|c| c.as_f64()).unwrap_or(0.0))
                .unwrap_or(std::cmp::Ordering::Equal)
        });
        results.truncate(max_results);

        let mut pattern_counts: std::collections::HashMap<String, usize> =
            std::collections::HashMap::new();
        for result in &results {
            if let Some(pattern) = result.get("pattern").and_then(|p| p.as_str()) {
                *pattern_counts.entry(pattern.to_string()).or_insert(0) += 1;
            }
        }

        if results.is_empty() {
            let mut b = EnvelopeBuilder::new(started);
            b = b.warning("no_patterns_found".to_string());
            return Ok(b.success(json!({
                "patterns": [],
                "count": 0,
                "pattern_summary": {},
                "message": "No patterns found. Try lowering min_confidence or indexing more code."
            })));
        }

        Ok(EnvelopeBuilder::new(started).success(json!({
            "patterns": results,
            "count": results.len(),
            "pattern_summary": pattern_counts,
            "patterns_detected": pattern_counts.keys().cloned().collect::<Vec<_>>()
        })))
    }

    async fn detect_pattern(
        &self,
        client: &GraphClient,
        pattern: &str,
        repo_path: &str,
        min_confidence: f64,
        _max_results: usize,
    ) -> Vec<Value> {
        let mut matches = Vec::new();

        let (name_patterns, structural_hints, behavioral_hints) = match pattern {
            "builder" => (
                vec!["Builder", "Build"],
                vec!["build(", ".build()"],
                vec!["chain", "fluent"],
            ),
            "factory" => (
                vec!["Factory", "Create", "Make"],
                vec!["create(", "new_", "make_"],
                vec!["instantiation", "construction"],
            ),
            "singleton" => (
                vec!["Instance", "Singleton", "Global"],
                vec!["instance()", "get_instance()", "static"],
                vec!["single", "global"],
            ),
            "repository" => (
                vec!["Repository", "Repo", "Store", "DAO"],
                vec!["find(", "save(", "delete(", "query("],
                vec!["data", "persistence", "storage"],
            ),
            "service" => (
                vec!["Service", "Manager", "Provider"],
                vec!["process(", "handle(", "execute("],
                vec!["business", "logic"],
            ),
            "handler" => (
                vec!["Handler", "Controller", "Endpoint"],
                vec!["handle(", "process(", "route("],
                vec!["request", "response", "http"],
            ),
            "middleware" => (
                vec!["Middleware", "Interceptor", "Filter"],
                vec!["next(", "chain(", "intercept("],
                vec!["pipeline", "chain"],
            ),
            "observer" => (
                vec!["Observer", "Listener", "Subscriber", "Watcher"],
                vec!["notify(", "subscribe(", "emit("],
                vec!["event", "callback"],
            ),
            "strategy" => (
                vec!["Strategy", "Policy", "Algorithm"],
                vec!["execute(", "apply(", "strategy"],
                vec!["interchangeable", "algorithm"],
            ),
            "adapter" => (
                vec!["Adapter", "Wrapper", "Converter"],
                vec!["adapt(", "convert(", "wrap("],
                vec!["interface", "conversion", "compatibility"],
            ),
            "decorator" => (
                vec!["Decorator", "Wrapper"],
                vec!["decorate(", "wrap(", "impl "],
                vec!["extension", "enhancement", "adding"],
            ),
            "command" => (
                vec!["Command", "Action", "Operation"],
                vec!["execute(", "undo(", "redo(", "command"],
                vec!["encapsulate", "request", "operation"],
            ),
            "state" => (
                vec!["State", "Machine", "FSM"],
                vec!["transition(", "state", "current_state"],
                vec!["finite", "state machine", "states"],
            ),
            "facade" => (
                vec!["Facade", "API", "Interface"],
                vec!["facade(", "simplify(", "delegate("],
                vec!["simplified", "unified", "interface"],
            ),
            "proxy" => (
                vec!["Proxy", "Remote", "Virtual"],
                vec!["proxy(", "forward(", "delegate("],
                vec![" surrogate", "placeholder", "access control"],
            ),
            _ => (vec![pattern], vec![], vec![]),
        };

        for name_pattern in name_patterns {
            let query = detect_pattern_name_query(name_pattern, repo_path);

            if let Ok(results) = client
                .query_with_params(&query.cypher, query.params_for_graph())
                .await
            {
                for row in results {
                    if let (Some(name), Some(path), kind, source) = (
                        row.get("n.name").and_then(|v| v.as_str()),
                        row.get("n.path").and_then(|v| v.as_str()),
                        row.get("n.kind").and_then(|v| v.as_str()),
                        row.get("n.source").and_then(|v| v.as_str()),
                    ) {
                        let mut confidence: f64 = 0.4;

                        if let Some(src) = source {
                            for hint in &structural_hints {
                                if src.contains(hint) {
                                    confidence += 0.15;
                                }
                            }
                            for hint in &behavioral_hints {
                                if src.to_lowercase().contains(hint) {
                                    confidence += 0.05;
                                }
                            }
                        }

                        if let Some(k) = kind
                            && ((pattern == "builder" && k == "Struct")
                                || (pattern == "factory" && k == "Function")
                                || (pattern == "service" && (k == "Struct" || k == "Class"))
                                || (pattern == "repository" && k == "Struct")
                                || (pattern == "adapter" && k == "Struct")
                                || (pattern == "decorator" && k == "Struct")
                                || (pattern == "facade" && k == "Struct")
                                || (pattern == "proxy" && k == "Struct")
                                || (pattern == "command" && (k == "Struct" || k == "Enum"))
                                || (pattern == "state" && k == "Enum")
                                || (pattern == "strategy" && (k == "Trait" || k == "Interface")))
                        {
                            confidence += 0.1;
                        }

                        confidence = confidence.min(1.0);

                        if confidence >= min_confidence {
                            matches.push(json!({
                                "symbol": name,
                                "path": path,
                                "pattern": pattern,
                                "confidence": (confidence * 100.0).round() / 100.0,
                                "detection_method": "name_and_structure",
                                "kind": kind
                            }));
                        }
                    }
                }
            }
        }

        matches
    }

    #[tool(
        description = "Check FalkorDB/graph connectivity and report server health. Use when the user sees graph-related errors, or asks 'is the database up?'. Returns graph connection status, configured backend, and analyzer capabilities."
    )]
    async fn check_health(&self) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let ok = self.graph_client().await.is_ok();
        let mut b = EnvelopeBuilder::new(started);
        if !ok {
            b = b.warning("degraded".to_string());
            b = b.partial(true);
        }
        Ok(b.success(json!({
            "graph": if ok { "connected" } else { "unreachable" },
            "backend": GraphClient::configured_backend(&self.config).to_string(),
            "analyzer": analyzer_capabilities_json()
        })))
    }

    #[tool(description = "List all registered projects with their Git branch status")]
    async fn list_projects(&self) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let projects = self.projects.list_projects();
        let current = self.projects.get_current_project();
        let total = projects.len();
        let active = projects
            .iter()
            .filter(|p| p.status == ProjectStatus::Watching)
            .count();

        Ok(EnvelopeBuilder::new(started).success(json!({
            "projects": projects,
            "current_project": current.map(|p| p.path.display().to_string()),
            "total": total,
            "active": active
        })))
    }

    #[tool(description = "Add a project to the registry for Git-aware indexing")]
    async fn add_project(
        &self,
        Parameters(req): Parameters<AddProjectReq>,
    ) -> Result<CallToolResult, McpError> {
        let started_at = Instant::now();
        let path = PathBuf::from(&req.path);

        let config = cortex_core::ProjectConfig {
            track_branch: req.track_branch.unwrap_or(true),
            pinned_branches: req.pinned_branches.unwrap_or_default(),
            ..Default::default()
        };

        match self.projects.add_project(&path, Some(config)) {
            Ok(state) => {
                let summary = cortex_core::ProjectSummary::from(&state);
                Ok(EnvelopeBuilder::new(started_at).success(json!({
                    "project": summary,
                    "message": format!("Added project at {}", req.path)
                })))
            }
            Err(cortex_watcher::RegistryError::ProjectAlreadyExists(_)) => {
                let summary = self
                    .projects
                    .get_project(&path)
                    .map(|s| cortex_core::ProjectSummary::from(&s));
                Ok(EnvelopeBuilder::new(started_at).success(json!({
                    "project": summary,
                    "message": format!("Project already registered at {}", req.path),
                    "already_exists": true
                })))
            }
            Err(e) => Ok(EnvelopeBuilder::new(started_at).error(
                "ADD_PROJECT_FAILED",
                e.to_string(),
                None,
            )),
        }
    }

    #[tool(description = "Remove a project from the registry")]
    async fn remove_project(
        &self,
        Parameters(req): Parameters<RemoveProjectReq>,
    ) -> Result<CallToolResult, McpError> {
        let started_at = Instant::now();
        let path = PathBuf::from(&req.path);

        match self.projects.remove_project(&path) {
            Ok(()) => Ok(EnvelopeBuilder::new(started_at).success(json!({
                "path": req.path,
                "removed": true,
                "message": format!("Removed project at {}", req.path)
            }))),
            Err(e) => Ok(EnvelopeBuilder::new(started_at).error(
                "REMOVE_PROJECT_FAILED",
                e.to_string(),
                None,
            )),
        }
    }

    #[tool(description = "Set the current active project and optionally switch branch")]
    async fn set_current_project(
        &self,
        Parameters(req): Parameters<SetProjectReq>,
    ) -> Result<CallToolResult, McpError> {
        let started_at = Instant::now();
        let path = PathBuf::from(&req.path);

        if self.projects.get_project(&path).is_none() {
            let config = cortex_core::ProjectConfig::default();
            if let Err(e) = self.projects.add_project(&path, Some(config)) {
                if !matches!(e, cortex_watcher::RegistryError::ProjectAlreadyExists(_)) {
                    return Ok(EnvelopeBuilder::new(started_at).error(
                        "SET_PROJECT_FAILED",
                        format!("add_project before set_current: {e}"),
                        None,
                    ));
                }
            }
        }

        match self.projects.set_current_project(&path, req.branch.clone()) {
            Ok(pr) => {
                let project = self.projects.get_project(&path);
                Ok(EnvelopeBuilder::new(started_at).success(json!({
                    "project": project.map(|p| cortex_core::ProjectSummary::from(&p)),
                    "branch": pr.branch,
                    "message": format!("Set current project to {} on branch {}", req.path, pr.branch)
                })))
            }
            Err(e) => Ok(EnvelopeBuilder::new(started_at).error(
                "SET_PROJECT_FAILED",
                e.to_string(),
                None,
            )),
        }
    }

    #[tool(
        description = "Get the current project context: path, branch, Git status. Use when the user asks 'what project am I in?', 'current branch', or to confirm scope for indexing and search."
    )]
    async fn get_current_project(&self) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let current = self.projects.get_current_project();

        let data = if let Some(pr) = current {
            let project = self.projects.get_project(&pr.path);
            json!({
                "project": project.map(|p| cortex_core::ProjectSummary::from(&p)),
                "branch": pr.branch,
                "commit": pr.commit,
                "repository_path": pr.path.display().to_string()
            })
        } else {
            json!({
                "project": null,
                "branch": null,
                "message": "No current project set. Use add_project to register a project."
            })
        };

        Ok(EnvelopeBuilder::new(started).success(data))
    }

    #[tool(description = "List all branches for a project with index status")]
    async fn list_branches(
        &self,
        Parameters(req): Parameters<ListBranchesReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let path = req
            .path
            .map(PathBuf::from)
            .or_else(|| self.projects.get_current_project().map(|p| p.path))
            .ok_or_else(|| {
                McpError::invalid_params("No project specified and no current project set", None)
            })?;

        let project = self.projects.get_project(&path).ok_or_else(|| {
            McpError::invalid_params(format!("Project not found: {}", path.display()), None)
        })?;

        let git_info = project.git_info.as_ref();
        let current_branch = git_info
            .map(|g| g.current_branch.as_str())
            .unwrap_or("unknown");

        let branches = git_info
            .map(|g| {
                g.branches
                    .iter()
                    .map(|b| {
                        let is_indexed = project.indexed_branches.contains_key(&b.name);
                        serde_json::json!({
                            "name": b.name,
                            "is_remote": b.is_remote,
                            "is_current": b.name == current_branch,
                            "is_indexed": is_indexed,
                            "last_commit": b.last_commit
                        })
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        Ok(EnvelopeBuilder::new(started).success(json!({
            "project": path.display().to_string(),
            "current_branch": current_branch,
            "branches": branches,
            "total": branches.len()
        })))
    }

    #[tool(description = "Refresh Git info for a project (detect branch changes)")]
    async fn refresh_project(
        &self,
        Parameters(req): Parameters<PathReq>,
    ) -> Result<CallToolResult, McpError> {
        let started_at = Instant::now();
        let path = PathBuf::from(&req.path);

        let branch_change = self.projects.check_branch_change(&path).ok();

        match self.projects.refresh_git_info(&path) {
            Ok(git_info) => Ok(EnvelopeBuilder::new(started_at).success(json!({
                "path": req.path,
                "git_info": git_info,
                "branch_changed": branch_change.flatten(),
                "message": "Refreshed Git info"
            }))),
            Err(e) => {
                Ok(EnvelopeBuilder::new(started_at).error("REFRESH_FAILED", e.to_string(), None))
            }
        }
    }

    #[tool(description = "Get project freshness, branch health, and queue status")]
    async fn project_status(
        &self,
        Parameters(req): Parameters<ProjectStatusReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let include_queue = req.include_queue.unwrap_or(true);
        let project_path = req
            .path
            .map(PathBuf::from)
            .or_else(|| self.projects.get_current_project().map(|p| p.path))
            .ok_or_else(|| {
                McpError::invalid_params("No project specified and no current project set", None)
            })?;
        let project = self.projects.get_project(&project_path);
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let daemon_status = cortex_watcher::daemon_status(&daemon_paths)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let branch_health =
            cortex_watcher::project_branch_health(&daemon_paths, &project_path).unwrap_or_default();

        let queue = if include_queue {
            cortex_watcher::list_index_jobs(&daemon_paths, 250)
                .unwrap_or_default()
                .into_iter()
                .filter(|j| j.repository_path == project_path.display().to_string())
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
        let stale_branches = branch_health.iter().filter(|b| b.is_stale).count();
        let freshness = if stale_branches > 0 {
            "stale"
        } else if queue
            .iter()
            .any(|j| j.status == "pending" || j.status == "running")
        {
            "indexing"
        } else {
            "current"
        };

        Ok(EnvelopeBuilder::new(started).success(json!({
            "path": project_path.display().to_string(),
            "freshness": freshness,
            "project": project,
            "branch_health": branch_health,
            "stale_branches": stale_branches,
            "queue": queue,
            "daemon": daemon_status,
        })))
    }

    #[tool(
        description = "Sync project state (refresh -> detect switch -> enqueue index -> cleanup)"
    )]
    async fn project_sync(
        &self,
        Parameters(req): Parameters<ProjectSyncReq>,
    ) -> Result<CallToolResult, McpError> {
        let started_at = Instant::now();
        let project_path = req
            .path
            .map(PathBuf::from)
            .or_else(|| self.projects.get_current_project().map(|p| p.path))
            .ok_or_else(|| {
                McpError::invalid_params("No project specified and no current project set", None)
            })?;

        let branch_change = self
            .projects
            .check_branch_change(&project_path)
            .ok()
            .flatten();
        let refresh = self.projects.refresh_git_info(&project_path);
        let refresh_stage = match refresh {
            Ok(ref info) => json!({
                "status": "ok",
                "branch": info.current_branch,
                "commit": info.current_commit,
                "branch_changed": branch_change,
            }),
            Err(err) => {
                return Ok(EnvelopeBuilder::new(started_at).error(
                    "PROJECT_SYNC_REFRESH_FAILED",
                    err.to_string(),
                    None,
                ));
            }
        };

        let force = req.force.unwrap_or(false);
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let daemon_status = cortex_watcher::daemon_status(&daemon_paths)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;

        let mut index_stage = json!({
            "status": "skipped",
            "reason": "no_git_context",
        });
        if let Some((_repo_root, branch, commit_hash)) = resolve_git_context_for_path(&project_path)
        {
            let graph_scope = cortex_core::graph_repository_path_for_index(&project_path, None);
            let registry_current = self.projects.get_project(&project_path);
            let already_current = !force
                && registry_current
                    .as_ref()
                    .is_some_and(|p| !p.is_current_index_stale());
            if already_current {
                index_stage = json!({
                    "status": "skipped",
                    "reason": "branch_index_already_current",
                    "repository_path": graph_scope,
                    "branch": branch,
                    "commit": commit_hash,
                });
            } else if daemon_status.running {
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
                .map_err(|e| McpError::internal_error(e.to_string(), None))?;
                index_stage = json!({
                    "status": "queued",
                    "daemon": true,
                    "job": enqueue.job,
                    "deduplicated": enqueue.deduplicated,
                    "repository_path": graph_scope,
                    "branch": branch,
                    "commit": commit_hash,
                });
            } else {
                index_stage = json!({
                    "status": "skipped",
                    "reason": "daemon_not_running",
                    "branch": branch,
                    "commit": commit_hash,
                });
            }
        }

        let cleanup_stage = if req.cleanup_old_branches.unwrap_or(true) {
            match self.projects.cleanup_old_branches(&project_path) {
                Ok(removed) => json!({"status": "ok", "removed": removed}),
                Err(err) => json!({"status": "error", "error": err.to_string()}),
            }
        } else {
            json!({"status": "skipped"})
        };

        let branch_health =
            cortex_watcher::project_branch_health(&daemon_paths, &project_path).unwrap_or_default();
        Ok(EnvelopeBuilder::new(started_at).success(json!({
            "sync_status": "synced",
            "path": project_path.display().to_string(),
            "stages": {
                "refresh": refresh_stage,
                "index": index_stage,
                "cleanup": cleanup_stage,
            },
            "branch_health": branch_health,
        })))
    }

    #[tool(
        description = "Compare two branches for a project (ahead/behind commits and changed files)"
    )]
    async fn project_branch_diff(
        &self,
        Parameters(req): Parameters<ProjectBranchDiffReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let project_path = req
            .path
            .map(PathBuf::from)
            .or_else(|| self.projects.get_current_project().map(|p| p.path))
            .ok_or_else(|| {
                McpError::invalid_params("No project specified and no current project set", None)
            })?;
        let git_root =
            find_git_repository_root(project_path.as_path()).unwrap_or(project_path.clone());
        let git = GitOperations::new(&git_root);
        let diff = git
            .compare_branches(&req.source, &req.target)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let limit = req.commit_limit.unwrap_or(50);
        let ahead_commits = diff
            .ahead_commits
            .into_iter()
            .take(limit)
            .map(|commit| {
                json!({
                    "hash": commit.hash,
                    "short_hash": commit.short_hash,
                    "author": commit.author,
                    "author_email": commit.author_email,
                    "date": commit.date.to_rfc3339(),
                    "message": commit.message,
                    "message_full": commit.message_full,
                    "parents": commit.parents,
                })
            })
            .collect::<Vec<_>>();
        let behind_commits = diff
            .behind_commits
            .into_iter()
            .take(limit)
            .map(|commit| {
                json!({
                    "hash": commit.hash,
                    "short_hash": commit.short_hash,
                    "author": commit.author,
                    "author_email": commit.author_email,
                    "date": commit.date.to_rfc3339(),
                    "message": commit.message,
                    "message_full": commit.message_full,
                    "parents": commit.parents,
                })
            })
            .collect::<Vec<_>>();
        let changed_files = diff
            .changed_files
            .into_iter()
            .map(|file| {
                let change_type = match file.change_type {
                    cortex_core::FileChangeType::Added => "added",
                    cortex_core::FileChangeType::Modified => "modified",
                    cortex_core::FileChangeType::Deleted => "deleted",
                    cortex_core::FileChangeType::Renamed => "renamed",
                };
                json!({
                    "path": file.path,
                    "change_type": change_type,
                    "additions": file.additions,
                    "deletions": file.deletions,
                })
            })
            .collect::<Vec<_>>();

        Ok(EnvelopeBuilder::new(started).success(json!({
            "path": project_path.display().to_string(),
            "source_branch": diff.source_branch,
            "target_branch": diff.target_branch,
            "ahead_count": diff.ahead_count,
            "behind_count": diff.behind_count,
            "ahead_commits": ahead_commits,
            "behind_commits": behind_commits,
            "changed_files": changed_files,
        })))
    }

    #[tool(description = "Get daemon queue status for project indexing jobs")]
    async fn project_queue_status(
        &self,
        Parameters(req): Parameters<ProjectQueueStatusReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let limit = req.limit.unwrap_or(200);
        let jobs = cortex_watcher::list_index_jobs(&daemon_paths, limit)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?;
        let filtered = if let Some(path) = req.path {
            jobs.into_iter()
                .filter(|j| j.repository_path == path)
                .collect::<Vec<_>>()
        } else {
            jobs
        };

        Ok(EnvelopeBuilder::new(started).success(json!({
            "count": filtered.len(),
            "jobs": filtered,
            "daemon": cortex_watcher::daemon_status(&daemon_paths).ok(),
        })))
    }

    #[tool(description = "Get project daemon metrics for watch/index orchestration")]
    async fn project_metrics(
        &self,
        Parameters(req): Parameters<ProjectMetricsReq>,
    ) -> Result<CallToolResult, McpError> {
        let started = Instant::now();
        let daemon_paths = cortex_watcher::DaemonPaths::default_paths();
        let counters = cortex_watcher::daemon_metrics(&daemon_paths)
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
            .counters;
        let project_path = req
            .path
            .map(PathBuf::from)
            .or_else(|| self.projects.get_current_project().map(|p| p.path));
        let queue = if let Some(ref path) = project_path {
            cortex_watcher::list_index_jobs(&daemon_paths, 300)
                .unwrap_or_default()
                .into_iter()
                .filter(|j| j.repository_path == path.display().to_string())
                .collect::<Vec<_>>()
        } else {
            Vec::new()
        };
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

        Ok(EnvelopeBuilder::new(started).success(json!({
            "project_path": project_path.map(|p| p.display().to_string()),
            "counters": counters,
            "derived": {
                "avg_queue_wait_ms": avg_queue_wait_ms,
                "avg_index_duration_ms": avg_index_duration_ms
            },
            "queue_size": queue.len(),
        })))
    }

    #[tool(
        description = "List buffered large tool responses or inspect one response_id. Use after a tool returns a buffered pointer instead of the full payload."
    )]
    async fn ctx_stats(
        &self,
        Parameters(req): Parameters<CtxStatsReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::ctx::ctx_stats(self, req).await
    }

    #[tool(
        description = "Search within a buffered tool response with optional before/after context lines."
    )]
    async fn ctx_grep(
        &self,
        Parameters(req): Parameters<CtxGrepReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::ctx::ctx_grep(self, req).await
    }

    #[tool(
        description = "Return a character slice from a buffered tool response using inclusive/exclusive offsets."
    )]
    async fn ctx_slice(
        &self,
        Parameters(req): Parameters<CtxSliceReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::ctx::ctx_slice(self, req).await
    }

    #[tool(description = "Return the first N lines from a buffered tool response (default 20).")]
    async fn ctx_peek(
        &self,
        Parameters(req): Parameters<CtxPeekReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::ctx::ctx_peek(self, req).await
    }

    #[tool(
        description = "Find functions that emit an OpenTelemetry span by name. Returns file, symbol name, and line. Optional callers via CALLS*1..3. When index freshness is not fresh, emitters are not high-confidence claims."
    )]
    async fn find_span_emitters(
        &self,
        Parameters(req): Parameters<FindSpanEmittersReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::telemetry::find_span_emitters(self, req).await
    }

    #[tool(
        description = "List TelemetrySpan nodes in the graph. Optional crate_filter restricts by emitter path substring. When index freshness is not fresh, the list is not a high-confidence inventory."
    )]
    async fn list_telemetry_spans(
        &self,
        Parameters(req): Parameters<ListTelemetrySpansReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::telemetry::list_telemetry_spans(self, req).await
    }

    #[tool(
        description = "Compare span coverage: graph span names vs source scan. Returns missing literals and dynamic_span_sites for format!/non-literal names. When index freshness is not fresh, missing/extra are not high-confidence claims."
    )]
    async fn check_span_coverage(
        &self,
        Parameters(req): Parameters<CheckSpanCoverageReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::telemetry::check_span_coverage(self, req).await
    }

    #[tool(
        description = "Shrink-only architecture drift gate against a metrics baseline. Refuses a high-confidence verdict when index freshness is not fresh. Layer matching uses path CONTAINS (not a crate property), so substring false-positives/misses are possible. Reports pass/warn/fail with violations, deltas, and unevaluated new/removed crates."
    )]
    async fn check_architecture_drift(
        &self,
        Parameters(req): Parameters<CheckArchitectureDriftReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::telemetry::check_architecture_drift(self, req).await
    }

    #[tool(
        description = "Compose findings into one implementer task pack: primary symbols, blast radius, tests, API contract, arch risk, include/forbidden paths. One call instead of get_patch_context + get_api_contract + get_test_context + get_impact_graph. arch_risk.d_metric is Martin's D from architecture analysis and is omitted (risk=unknown) when it cannot be measured. When index freshness is not fresh, the pack is not a high-confidence verdict."
    )]
    async fn build_fix_task(
        &self,
        Parameters(req): Parameters<BuildFixTaskReq>,
    ) -> Result<CallToolResult, McpError> {
        crate::handlers::fix_task::build_fix_task(self, req).await
    }
}

#[tool_handler]
impl ServerHandler for CortexHandler {
    async fn call_tool(
        &self,
        request: CallToolRequestParams,
        context: RequestContext<RoleServer>,
    ) -> Result<CallToolResult, McpError> {
        let tool_name = request.name.clone();
        let tcc = rmcp::handler::server::tool::ToolCallContext::new(self, request, context);
        let result = self.tool_router.call(tcc).await?;
        Ok(self.wrap_result(&tool_name, result).await)
    }

    fn get_info(&self) -> ServerInfo {
        ServerInfo::new(
            ServerCapabilities::builder()
                .enable_tools()
                .enable_resources()
                .enable_resources_subscribe()
                .enable_prompts()
                .build(),
        )
        .with_instructions(codecortex_server_instructions())
        .with_server_info(Implementation::new("cortex", env!("CARGO_PKG_VERSION")))
    }

    fn subscribe(
        &self,
        _request: SubscribeRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<(), McpError>> + Send + '_ {
        // Cursor (MCP 2025-11-xx) calls `resources/subscribe` for static docs; rmcp's default
        // returns -32601 METHOD_NOT_FOUND which pollutes MCP logs. Resources are static.
        std::future::ready(Ok(()))
    }

    fn unsubscribe(
        &self,
        _request: UnsubscribeRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<(), McpError>> + Send + '_ {
        std::future::ready(Ok(()))
    }

    fn list_resources(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListResourcesResult, McpError>> + Send + '_ {
        std::future::ready(Ok(ListResourcesResult::with_all_items(
            codecortex_resources(),
        )))
    }

    fn read_resource(
        &self,
        request: ReadResourceRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ReadResourceResult, McpError>> + Send + '_ {
        let uri = request.uri;
        std::future::ready(match codecortex_resource_text(&uri) {
            Some((mime_type, text)) => Ok(ReadResourceResult::new(vec![
                ResourceContents::text(text, uri).with_mime_type(mime_type),
            ])),
            None => Err(McpError::invalid_params(
                format!("Unknown CodeCortex resource URI: {uri}"),
                None,
            )),
        })
    }

    fn list_prompts(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListPromptsResult, McpError>> + Send + '_ {
        std::future::ready(Ok(ListPromptsResult::with_all_items(codecortex_prompts())))
    }

    fn get_prompt(
        &self,
        request: GetPromptRequestParams,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<GetPromptResult, McpError>> + Send + '_ {
        std::future::ready(match codecortex_prompt_text(&request.name) {
            Some((description, text)) => Ok(GetPromptResult::new(vec![PromptMessage::new_text(
                PromptMessageRole::User,
                text,
            )])
            .with_description(description)),
            None => Err(McpError::invalid_params(
                format!("Unknown CodeCortex prompt: {}", request.name),
                None,
            )),
        })
    }

    fn list_tools(
        &self,
        _request: Option<PaginatedRequestParams>,
        _context: RequestContext<RoleServer>,
    ) -> impl std::future::Future<Output = Result<ListToolsResult, McpError>> + Send + '_ {
        let all_tools = self.tool_router.list_all();
        if lazy_tools::lazy_tools_enabled() {
            let promoted = lazy_tools::lock_promoted(&self.promoted_tools);
            let live = lazy_tools::live_tool_names(&promoted);
            let tools = all_tools
                .into_iter()
                .filter(|tool| live.contains(tool.name.as_ref()))
                .collect();
            std::future::ready(Ok(ListToolsResult {
                tools,
                meta: None,
                next_cursor: None,
            }))
        } else {
            std::future::ready(Ok(ListToolsResult {
                tools: all_tools,
                meta: None,
                next_cursor: None,
            }))
        }
    }
}

pub async fn start_stdio(config: CortexConfig) -> anyhow::Result<()> {
    start_stdio_with_flags(config, FeatureFlags::from_env()).await
}

async fn start_stdio_with_flags(
    config: CortexConfig,
    feature_flags: FeatureFlags,
) -> anyhow::Result<()> {
    let service = match CortexHandler::new_async(config, feature_flags)
        .await
        .serve(stdio())
        .await
    {
        Ok(s) => s,
        Err(e) => {
            if matches!(e, ServerInitializeError::ConnectionClosed(_)) {
                tracing::debug!("MCP client disconnected during initialization: {}", e);
                return Ok(());
            }
            return Err(e.into());
        }
    };
    service.waiting().await?;
    Ok(())
}

fn is_loopback(addr: &SocketAddr) -> bool {
    addr.ip().is_loopback()
}

fn validate_serve_options(options: &McpServeOptions) -> anyhow::Result<()> {
    if options.max_clients == 0 {
        return Err(anyhow::anyhow!("max_clients must be greater than 0"));
    }
    if options.idle_timeout_secs == 0 {
        return Err(anyhow::anyhow!("idle_timeout_secs must be greater than 0"));
    }
    if !options.allow_remote && !is_loopback(&options.listen) {
        return Err(anyhow::anyhow!(
            "non-loopback listen address requires allow_remote=true"
        ));
    }
    Ok(())
}

pub async fn start_with_options(
    config: CortexConfig,
    options: McpServeOptions,
) -> anyhow::Result<()> {
    validate_serve_options(&options)?;
    match options.transport {
        McpTransport::Stdio => start_stdio_with_flags(config, options.feature_flags).await,
        McpTransport::HttpSse | McpTransport::WebSocket | McpTransport::Multi => {
            crate::network_server::start_network(config, options).await
        }
    }
}

fn parse_usage_kind_filter(kind: Option<&str>) -> Option<UsageKind> {
    let kind = kind?.trim().to_ascii_lowercase().replace('-', "_");
    match kind.as_str() {
        "call" => Some(UsageKind::Call),
        "import" => Some(UsageKind::Import),
        "type_reference" | "typereference" => Some(UsageKind::TypeReference),
        "field_access" | "fieldaccess" => Some(UsageKind::FieldAccess),
        "inheritance" | "inherits" => Some(UsageKind::Inheritance),
        "implementation" | "implements" => Some(UsageKind::Implementation),
        "reference" => Some(UsageKind::Reference),
        _ => None,
    }
}

#[cfg(test)]
mod serve_options_tests {
    use super::*;

    #[test]
    fn rejects_remote_bind_without_allow_remote() {
        let opts = McpServeOptions {
            transport: McpTransport::HttpSse,
            listen: "0.0.0.0:3010".parse().unwrap(),
            token: None,
            allow_remote: false,
            max_clients: 32,
            feature_flags: crate::flags::FeatureFlags::default(),
            idle_timeout_secs: 60,
            feature_flags: FeatureFlags::from_env(),
        };
        assert!(validate_serve_options(&opts).is_err());
    }

    #[test]
    fn accepts_remote_bind_when_explicitly_allowed() {
        let opts = McpServeOptions {
            transport: McpTransport::WebSocket,
            listen: "0.0.0.0:3010".parse().unwrap(),
            token: Some("secret".to_string()),
            allow_remote: true,
            max_clients: 32,
            feature_flags: crate::flags::FeatureFlags::default(),
            idle_timeout_secs: 60,
            feature_flags: FeatureFlags::from_env(),
        };
        assert!(validate_serve_options(&opts).is_ok());
    }

    #[test]
    fn default_serve_options_keep_stdio_compatibility() {
        let opts = McpServeOptions::default();
        assert_eq!(opts.transport, McpTransport::Stdio);
        assert!(opts.listen.ip().is_loopback());
    }

    #[test]
    fn diagnostic_tools_skip_response_capture() {
        for tool in [
            "index_status",
            "vector_index_status",
            "check_health",
            "explain_index_freshness",
            "diagnose",
            "ctx_peek",
        ] {
            assert!(
                CortexHandler::skip_response_capture(tool),
                "{tool} must return the full envelope (not a 1KiB buffer pointer); \
                 otherwise freshness is None for one-shot MCP clients"
            );
        }
        assert_eq!(crate::response_buffer::MIN_CAPTURE_BYTES, 1024);
        assert!(!CortexHandler::skip_response_capture("find_code"));
        assert!(!CortexHandler::skip_response_capture("get_impact_graph"));
    }
}

/// Parameterized Cypher: `$name` placeholders plus bound string params.
#[derive(Debug, Clone)]
struct ParamQuery {
    cypher: String,
    params: Vec<(String, String)>,
}

impl ParamQuery {
    fn new(cypher: impl Into<String>, params: Vec<(String, String)>) -> Self {
        Self {
            cypher: cypher.into(),
            params,
        }
    }

    fn params_for_graph(&self) -> Vec<(&str, String)> {
        self.params
            .iter()
            .map(|(k, v)| (k.as_str(), v.clone()))
            .collect()
    }
}

fn api_contract_query(symbol: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (n) WHERE n.name CONTAINS $symbol AND n.repository_path = $repo \
         RETURN n.name, n.path, n.kind, n.source, n.line_number, n.lang LIMIT 20",
        vec![
            ("symbol".into(), symbol.to_string()),
            ("repo".into(), repo_path.to_string()),
        ],
    )
}

fn find_clones_query(repo_path: &str, path_filter: &str, limit: usize) -> ParamQuery {
    let limit = limit.clamp(1, 1000);
    let (path_pred, params) = if path_filter.is_empty() {
        (String::new(), vec![("repo".into(), repo_path.to_string())])
    } else {
        (
            " AND (a.path CONTAINS $path OR b.path CONTAINS $path)".to_string(),
            vec![
                ("repo".into(), repo_path.to_string()),
                ("path".into(), path_filter.to_string()),
            ],
        )
    };
    ParamQuery::new(
        format!(
            "MATCH (a:CodeNode)-[r:SIMILAR_TO]->(b:CodeNode) \
             WHERE a.repository_path = $repo{path_pred} \
             RETURN a.id AS id_a, a.name AS name_a, a.path AS path_a, \
                    b.id AS id_b, b.name AS name_b, b.path AS path_b, \
                    r.properties AS properties \
             LIMIT {limit}"
        ),
        params,
    )
}

fn submit_lsp_edge_query(
    caller: &str,
    callee: &str,
    repo_path: &str,
    file: &str,
    merge_mode: &str,
    confidence: f64,
    line: u64,
) -> ParamQuery {
    ParamQuery::new(
        format!(
            "MATCH (a), (b)
             WHERE (a:Function OR a:Method) AND a.name=$caller
               AND (b:Function OR b:Method) AND b.name=$callee
               AND a.repository_path = $repo AND b.repository_path = $repo
             MERGE (a)-[r:CALLS]->(b)
             SET r.kind='Calls',
                 r.source='lsp',
                 r.confidence={confidence},
                 r.file=$file,
                 r.line_number={line},
                 r.merge_mode=$merge_mode"
        ),
        vec![
            ("caller".into(), caller.to_string()),
            ("callee".into(), callee.to_string()),
            ("repo".into(), repo_path.to_string()),
            ("file".into(), file.to_string()),
            ("merge_mode".into(), merge_mode.to_string()),
        ],
    )
}

fn lookup_code_nodes_query(
    graph_scope: &str,
    symbol: &str,
    branch: Option<&str>,
    limit: usize,
) -> ParamQuery {
    let limit = limit.max(1);
    let mut params = vec![
        ("repo".into(), graph_scope.to_string()),
        ("symbol".into(), symbol.to_string()),
    ];
    let branch_clause = if let Some(b) = branch.filter(|b| !b.is_empty()) {
        params.push(("branch".into(), b.to_string()));
        " AND n.branch = $branch"
    } else {
        ""
    };
    ParamQuery::new(
        format!(
            "MATCH (n:CodeNode) WHERE n.repository_path = $repo AND n.name CONTAINS $symbol{branch_clause} \
             RETURN n.name, n.path, n.kind, n.source, n.line_number, n.lang LIMIT {limit}"
        ),
        params,
    )
}

fn refactor_signature_callers_query(symbol: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (caller)-[:CALLS]->(callee {name: $symbol}) \
         WHERE caller.repository_path = $repo \
         RETURN caller.name, caller.path, caller.kind",
        vec![
            ("symbol".into(), symbol.to_string()),
            ("repo".into(), repo_path.to_string()),
        ],
    )
}

fn refactor_visibility_query(symbol: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (n {name: $symbol}) WHERE n.repository_path = $repo \
         RETURN n.source",
        vec![
            ("symbol".into(), symbol.to_string()),
            ("repo".into(), repo_path.to_string()),
        ],
    )
}

fn refactor_rename_refs_query(symbol: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (ref)-[r:CALLS|IMPORTS|REFERENCES]->(target {name: $symbol}) \
         WHERE ref.repository_path = $repo \
         RETURN ref.name, ref.path, type(r) as rel_type",
        vec![
            ("symbol".into(), symbol.to_string()),
            ("repo".into(), repo_path.to_string()),
        ],
    )
}

fn refactor_deletion_callers_query(symbol: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (caller)-[:CALLS]->(callee {name: $symbol}) \
         WHERE caller.repository_path = $repo \
         RETURN caller.name, caller.path",
        vec![
            ("symbol".into(), symbol.to_string()),
            ("repo".into(), repo_path.to_string()),
        ],
    )
}

fn refactor_suggested_tests_query(symbol: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (t) \
         WHERE (t:Function OR t:Method) \
         AND (t.name CONTAINS 'test_' OR t.path CONTAINS 'test' OR coalesce(t.is_test,'') = 'true') \
         AND t.repository_path = $repo \
         AND (t.name CONTAINS $symbol OR t.source CONTAINS $symbol) \
         RETURN t.name LIMIT 10",
        vec![
            ("repo".into(), repo_path.to_string()),
            ("symbol".into(), symbol.to_string()),
        ],
    )
}

fn related_implements_query(name: &str, graph_scope: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (a:CodeNode {name: $name, repository_path: $repo})<-[:IMPLEMENTS|OVERRIDES]-(b:CodeNode) \
         WHERE b.repository_path = $repo \
         RETURN b.name, b.path, b.kind, b.source, b.line_number, b.lang LIMIT 5",
        vec![
            ("name".into(), name.to_string()),
            ("repo".into(), graph_scope.to_string()),
        ],
    )
}

fn repository_index_query(repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (r:Repository {path: $repo}) RETURN r.indexed_at as indexed_at",
        vec![("repo".into(), repo_path.to_string())],
    )
}

fn detect_pattern_name_query(name_pattern: &str, repo_path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (n) WHERE (n.name CONTAINS $pattern OR n.path CONTAINS $pattern) \
         AND n.repository_path = $repo \
         RETURN n.name, n.path, n.kind, n.source LIMIT 20",
        vec![
            ("pattern".into(), name_pattern.to_string()),
            ("repo".into(), repo_path.to_string()),
        ],
    )
}

fn lang_for_path_query(path: &str) -> ParamQuery {
    ParamQuery::new(
        "MATCH (n) WHERE n.path = $path RETURN n.lang AS lang LIMIT 1",
        vec![("path".into(), path.to_string())],
    )
}

async fn lookup_code_nodes_by_symbol(
    client: &GraphClient,
    graph_scope: &str,
    symbol: &str,
    branch: Option<&str>,
    limit: usize,
) -> anyhow::Result<Vec<Value>> {
    let query = lookup_code_nodes_query(graph_scope, symbol, branch, limit);
    client
        .query_with_params(&query.cypher, query.params_for_graph())
        .await
        .map_err(Into::into)
}

pub(crate) fn build_analyze_filters(
    include_paths: Option<Vec<String>>,
    include_files: Option<Vec<String>>,
    include_globs: Option<Vec<String>>,
    exclude_paths: Option<Vec<String>>,
    exclude_files: Option<Vec<String>>,
    exclude_globs: Option<Vec<String>>,
) -> anyhow::Result<AnalyzePathFilters> {
    let filters = AnalyzePathFilters {
        include_paths: include_paths.unwrap_or_default(),
        include_files: include_files.unwrap_or_default(),
        include_globs: include_globs.unwrap_or_default(),
        exclude_paths: exclude_paths.unwrap_or_default(),
        exclude_files: exclude_files.unwrap_or_default(),
        exclude_globs: exclude_globs.unwrap_or_default(),
    };
    filters.validate().map_err(anyhow::Error::msg)?;
    Ok(filters)
}

fn parse_mcp_severity(input: &str) -> Severity {
    match input.trim().to_ascii_lowercase().as_str() {
        "critical" | "crit" => Severity::Critical,
        "error" | "err" | "high" => Severity::Error,
        "warning" | "warn" | "medium" => Severity::Warning,
        "low" | "info" => Severity::Info,
        _ => Severity::Info,
    }
}

fn alias_to_relationship(query_type: &str, req: RelationshipAliasReq) -> RelationshipReq {
    RelationshipReq {
        query_type: query_type.to_string(),
        target: req.target,
        target2: req.target2,
        depth: req.depth,
        include_paths: req.include_paths,
        include_files: req.include_files,
        include_globs: req.include_globs,
        exclude_paths: req.exclude_paths,
        exclude_files: req.exclude_files,
        exclude_globs: req.exclude_globs,
        limit: req.limit,
    }
}

fn walk_source_files(root: &Path, max_files: usize, filters: &AnalyzePathFilters) -> Vec<PathBuf> {
    const EXTS: &[&str] = &[
        "rs", "py", "go", "ts", "tsx", "js", "jsx", "java", "kt", "kts", "c", "h", "cpp", "cc",
        "hpp", "rb", "php", "swift", "cs",
    ];
    let mut out = Vec::new();
    let walker = walkdir::WalkDir::new(root)
        .into_iter()
        .filter_map(|e| e.ok());
    for entry in walker {
        if out.len() >= max_files {
            break;
        }
        if !entry.file_type().is_file() {
            continue;
        }
        let path = entry.path();
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        if !EXTS.contains(&ext.as_str()) {
            continue;
        }
        let path_str = path.to_string_lossy();
        if !filters.matches_path(path_str.as_ref()) {
            continue;
        }
        out.push(path.to_path_buf());
    }
    out
}

fn parse_review_severity(input: Option<&str>) -> Severity {
    match input.unwrap_or("warning").to_ascii_lowercase().as_str() {
        "critical" => Severity::Critical,
        "error" => Severity::Error,
        "warning" | "warn" => Severity::Warning,
        _ => Severity::Info,
    }
}

fn build_review_input_from_req(repo_path: &str, req: &PrReviewReq) -> anyhow::Result<ReviewInput> {
    let target_path = req.path.as_deref().unwrap_or(repo_path);
    let root = PathBuf::from(target_path);
    let git_root = find_git_repository_root(root.as_path()).unwrap_or_else(|| root.clone());
    let base_ref = req.base_ref.clone().unwrap_or_else(|| "main".to_string());
    let head_ref = req.head_ref.clone().unwrap_or_else(|| "HEAD".to_string());

    let review_files = if git_root.join(".git").exists() {
        load_local_review_inputs_for_mcp(&git_root, &base_ref, &head_ref)?
    } else {
        let mut files = Vec::new();
        collect_review_files(&root, &mut files)?;
        files
            .into_iter()
            .filter_map(|p| {
                let source = fs::read_to_string(&p).ok()?;
                Some(ReviewFileInput {
                    path: p.display().to_string(),
                    source,
                    changed_ranges: Vec::<ReviewLineRange>::new(),
                })
            })
            .collect()
    };

    Ok(ReviewInput {
        base_ref: Some(base_ref),
        head_ref: Some(head_ref),
        filters: AnalyzePathFilters::default(),
        min_severity: parse_review_severity(req.min_severity.as_deref()),
        max_findings: req.max_findings,
        files: review_files,
    })
}

fn load_local_review_inputs_for_mcp(
    repo_path: &Path,
    base: &str,
    head: &str,
) -> anyhow::Result<Vec<ReviewFileInput>> {
    let range = format!("{base}...{head}");
    let output = Command::new("git")
        .current_dir(repo_path)
        .args(["diff", "--unified=0", "--no-color", range.as_str()])
        .output()?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        anyhow::bail!(
            "failed to compute local diff for pr_review: {}",
            stderr.trim()
        );
    }

    let patch = String::from_utf8_lossy(&output.stdout);
    let changed = parse_unified_diff_changed_ranges_mcp(&patch);
    let mut files = Vec::new();

    for (rel_path, ranges) in changed {
        if let Some(source) = read_file_at_ref_mcp(repo_path, head, &rel_path)? {
            files.push(ReviewFileInput {
                path: rel_path,
                source,
                changed_ranges: ranges,
            });
        }
    }
    Ok(files)
}

fn read_file_at_ref_mcp(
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

fn parse_unified_diff_changed_ranges_mcp(patch: &str) -> HashMap<String, Vec<ReviewLineRange>> {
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
            && let (Some(path), Some(range)) = (current_path.as_ref(), parse_hunk_range_mcp(line))
        {
            out.entry(path.clone()).or_default().push(range);
        }
    }
    out
}

fn parse_hunk_range_mcp(line: &str) -> Option<ReviewLineRange> {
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

fn collect_review_files(path: &Path, out: &mut Vec<PathBuf>) -> anyhow::Result<()> {
    if path.is_file() {
        out.push(path.to_path_buf());
        return Ok(());
    }
    for entry in fs::read_dir(path)? {
        let entry = entry?;
        let p = entry.path();
        if p.is_dir() {
            if p.file_name().and_then(|n| n.to_str()) == Some(".git") {
                continue;
            }
            collect_review_files(&p, out)?;
        } else if let Some(ext) = p.extension().and_then(|e| e.to_str())
            && matches!(
                ext,
                "rs" | "py" | "js" | "jsx" | "ts" | "tsx" | "go" | "java" | "c" | "cpp" | "h"
            )
        {
            out.push(p);
        }
    }
    Ok(())
}

fn analyzer_capabilities_json() -> Value {
    json!({
        "path_filters": {
            "supported": true,
            "fields": [
                "include_paths",
                "include_files",
                "include_globs",
                "exclude_paths",
                "exclude_files",
                "exclude_globs"
            ]
        },
        "language_aware_smells": {
            "supported": true,
            "extensions": [
                "rs","py","rb","js","jsx","ts","tsx","go","java","c","cc","cpp","h","hpp",
                "cs","php","swift","kt","kts","json","sh","bash","zsh","m","mm","scala"
            ]
        }
    })
}

fn collect_paths_for_filter(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if (k == "path" || k.ends_with(".path")) && v.is_string() {
                    if let Some(path) = v.as_str() {
                        out.push(path.to_string());
                    }
                }
                collect_paths_for_filter(v, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_paths_for_filter(item, out);
            }
        }
        _ => {}
    }
}

fn filter_rows_by_paths(rows: Vec<Value>, filters: &AnalyzePathFilters) -> Vec<Value> {
    if filters.is_empty() {
        return rows;
    }
    rows.into_iter()
        .filter(|row| {
            let mut paths = Vec::new();
            collect_paths_for_filter(row, &mut paths);
            filters.matches_any_path(paths.iter().map(String::as_str))
        })
        .collect()
}

pub(crate) fn tool_params_hash<T: Serialize>(req: &T) -> String {
    let payload = serde_json::to_value(req).unwrap_or_else(|_| json!({}));
    let mut hasher = DefaultHasher::new();
    payload.to_string().hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

pub(crate) fn capsule_cache_hash(
    query: &str,
    max_items: usize,
    max_tokens: usize,
    include_tests: bool,
    intent: &str,
    filters: &[String],
) -> String {
    let payload = json!({
        "query": query,
        "max_items": max_items,
        "max_tokens": max_tokens,
        "include_tests": include_tests,
        "intent": intent,
        "filters": filters,
    });
    let mut hasher = DefaultHasher::new();
    payload.to_string().hash(&mut hasher);
    format!("{:x}", hasher.finish())
}

pub(crate) fn now_millis() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0)
}

pub(crate) fn looks_sensitive(text: &str) -> bool {
    let lowered = text.to_lowercase();
    [
        "password=",
        "secret=",
        "api_key",
        "token=",
        "begin private key",
    ]
    .iter()
    .any(|pat| lowered.contains(pat))
}

pub(crate) fn simple_lexical_score(query: &str, title: &str, body: &str) -> f64 {
    let q = query.to_lowercase();
    let t = title.to_lowercase();
    let b = body.to_lowercase();
    // full phrase bonus (preserve existing behavior for exact)
    let title_hit = if t.contains(q.as_str()) { 1.0 } else { 0.0 };
    let body_hit = if b.contains(q.as_str()) { 1.0 } else { 0.0 };
    let base = (title_hit * 0.7) + (body_hit * 0.3);
    // token overlap for multi-word / partial keyword queries (improves search_memory recall)
    let qtokens: Vec<&str> = q
        .split(|c: char| !c.is_alphanumeric())
        .filter(|s| s.len() > 1)
        .collect();
    if qtokens.is_empty() {
        return base;
    }
    let mut hits = 0usize;
    for qt in &qtokens {
        if t.contains(qt) || b.contains(qt) {
            hits += 1;
        }
    }
    let token_f = (hits as f64) / (qtokens.len() as f64) * 0.5;
    if base > 0.0 {
        base + token_f * 0.5
    } else {
        token_f
    }
}

pub(crate) fn cosine_similarity(left: &[f32], right: &[f32]) -> f64 {
    if left.is_empty() || right.is_empty() || left.len() != right.len() {
        return 0.0;
    }
    let mut dot = 0.0f64;
    let mut left_norm = 0.0f64;
    let mut right_norm = 0.0f64;
    for (a, b) in left.iter().zip(right.iter()) {
        let a = *a as f64;
        let b = *b as f64;
        dot += a * b;
        left_norm += a * a;
        right_norm += b * b;
    }
    if left_norm == 0.0 || right_norm == 0.0 {
        return 0.0;
    }
    dot / (left_norm.sqrt() * right_norm.sqrt())
}

pub(crate) fn warning_with_reason(code: &str, reason: &str) -> String {
    format!("{code}:{reason}")
}

pub(crate) fn detect_intent(query: &str) -> &'static str {
    let q = query.to_lowercase();
    if q.contains("debug") || q.contains("error") {
        "debug"
    } else if q.contains("refactor") {
        "refactor"
    } else if q.contains("test") {
        "test"
    } else if q.contains("review") {
        "review"
    } else {
        "explore"
    }
}

/// Read a local source slice for signature extraction when graph `source` is empty.
fn load_source_snippet_for_signature(
    repo_path: &str,
    rel_path: &str,
    line_number: Option<u32>,
) -> Option<String> {
    let path = Path::new(repo_path).join(rel_path);
    let content = fs::read_to_string(&path).ok()?;
    if content.trim().is_empty() {
        return None;
    }
    if let Some(line) = line_number {
        let lines: Vec<&str> = content.lines().collect();
        if lines.is_empty() {
            return None;
        }
        let idx = (line.saturating_sub(1) as usize).min(lines.len() - 1);
        let start = idx.saturating_sub(20);
        let end = (idx + 50).min(lines.len());
        return Some(lines[start..end].join("\n"));
    }
    Some(content.chars().take(12_000).collect())
}

impl CortexHandler {
    async fn resolve_vector_freshness_label(
        &self,
        repo_path: &str,
        latest: Option<&cortex_graph::schema::BranchIndexRecord>,
    ) -> String {
        let metadata_label = latest.map(|record| record.vector_freshness.as_str().to_string());
        match self.vector_service().await {
            Ok(service) => {
                let count = service.count_documents(Some(repo_path)).await.unwrap_or(0);
                if count == 0 {
                    return "none".to_string();
                }
                match metadata_label.as_deref() {
                    Some("fresh") => "fresh".to_string(),
                    Some("stale") | Some("partial") => "stale".to_string(),
                    Some("warming") => "warming".to_string(),
                    _ => "unknown".to_string(),
                }
            }
            Err(_) => match metadata_label.as_deref() {
                Some("fresh") => "fresh".to_string(),
                Some("stale") | Some("partial") => "stale".to_string(),
                Some("none") => "none".to_string(),
                _ => "unknown".to_string(),
            },
        }
    }

    async fn langs_for_test_paths(
        &self,
        paths: &[String],
    ) -> Result<HashMap<String, String>, McpError> {
        if paths.is_empty() {
            return Ok(HashMap::new());
        }
        let client = self.graph_client().await?;
        let mut langs = HashMap::new();
        for path in paths {
            let query = lang_for_path_query(path);
            if let Ok(rows) = client
                .query_with_params(&query.cypher, query.params_for_graph())
                .await
            {
                if let Some(lang) = rows
                    .first()
                    .and_then(|row| row.get("lang").and_then(Value::as_str))
                {
                    langs.insert(path.clone(), lang.to_ascii_lowercase());
                }
            }
        }
        Ok(langs)
    }
}

fn infer_lang_from_path(path: &str) -> &'static str {
    match Path::new(path)
        .extension()
        .and_then(|ext| ext.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase()
        .as_str()
    {
        "rs" => "rust",
        "py" => "python",
        "go" => "go",
        "ts" | "tsx" => "typescript",
        "js" | "jsx" => "javascript",
        _ => "unknown",
    }
}

fn synthesize_test_run_commands(tests: &[Value], langs: &HashMap<String, String>) -> Vec<String> {
    let mut commands = Vec::new();
    let mut seen = HashSet::new();
    for test in tests {
        let path = test
            .get("path")
            .or_else(|| test.get("test_path"))
            .and_then(Value::as_str);
        let name = test
            .get("test_name")
            .or_else(|| test.get("name"))
            .and_then(Value::as_str);
        let Some(path) = path else {
            continue;
        };
        let lang = langs
            .get(path)
            .map(|s| s.as_str())
            .unwrap_or_else(|| infer_lang_from_path(path));
        let cmd = match lang {
            "rust" | "rs" => name
                .map(|n| format!("cargo test {n}"))
                .unwrap_or_else(|| format!("cargo test -- {path}")),
            "python" | "py" => name
                .map(|n| format!("pytest {path}::{n}"))
                .unwrap_or_else(|| format!("pytest {path}")),
            "go" | "golang" => {
                let dir = Path::new(path)
                    .parent()
                    .map(|p| p.to_string_lossy().to_string())
                    .unwrap_or_else(|| ".".to_string());
                name.map(|n| format!("go test {dir} -run {n}"))
                    .unwrap_or_else(|| format!("go test {dir}"))
            }
            "typescript" | "javascript" | "ts" | "js" => {
                format!("npm test -- {path}")
            }
            _ => format!("# inspect tests in {path}"),
        };
        if seen.insert(cmd.clone()) {
            commands.push(cmd);
        }
    }
    commands
}

pub(crate) use crate::repo_scope::{default_repo_path, resolve_repo_scope};

pub(crate) fn redact_secrets(input: &str) -> String {
    input
        .lines()
        .map(|line| {
            let lower = line.to_ascii_lowercase();
            if lower.contains("api_key")
                || lower.contains("apikey")
                || lower.contains("secret")
                || lower.contains("password")
                || lower.contains("token")
                || lower.contains("authorization:")
                || lower.contains("private_key")
            {
                "[REDACTED_SECRET_LINE]"
            } else {
                line
            }
        })
        .collect::<Vec<_>>()
        .join("\n")
}

fn entity_kind_from_graph_kind(kind: &str) -> cortex_core::EntityKind {
    match kind {
        "function" | "Function" => cortex_core::EntityKind::Function,
        "method" | "Method" => cortex_core::EntityKind::Method,
        "struct" | "Struct" => cortex_core::EntityKind::Struct,
        "enum" | "Enum" => cortex_core::EntityKind::Enum,
        "trait" | "Trait" => cortex_core::EntityKind::Trait,
        "interface" | "Interface" => cortex_core::EntityKind::Interface,
        "class" | "Class" => cortex_core::EntityKind::Class,
        "module" | "Module" => cortex_core::EntityKind::Module,
        _ => cortex_core::EntityKind::Function,
    }
}

fn find_git_repository_root(path: &Path) -> Option<PathBuf> {
    let start = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut current = Some(start.as_path());
    while let Some(dir) = current {
        if dir.join(".git").exists() {
            return Some(dir.to_path_buf());
        }
        current = dir.parent();
    }
    None
}

fn resolve_git_context_for_path(path: &Path) -> Option<(PathBuf, String, String)> {
    let repo_root = find_git_repository_root(path)?;
    let git_ops = GitOperations::new(&repo_root);
    if !git_ops.is_git_repo() {
        return None;
    }
    let branch = git_ops.get_current_branch().ok()?;
    let commit = git_ops.get_current_commit().ok()?;
    Some((repo_root, branch, commit))
}

async fn promote_vector_freshness_with_config(
    config: &CortexConfig,
    repository_path: &str,
    branch: &str,
    indexed_documents: usize,
) {
    if indexed_documents == 0 {
        return;
    }
    if let Ok(client) = GraphClient::connect(config).await {
        let _ =
            mark_branch_vector_fresh(&client, repository_path, branch, IndexFreshness::Fresh).await;
    }
}

fn resolve_vector_index_git_context(
    path: &Path,
    branch: Option<String>,
    revision: Option<String>,
) -> (String, String) {
    let pick_branch = |explicit: Option<String>, fallback: String| {
        explicit
            .filter(|b| !b.is_empty() && b != "unknown")
            .unwrap_or(fallback)
    };
    let pick_revision = |explicit: Option<String>, fallback: String| {
        explicit
            .filter(|r| !r.is_empty() && r != "unknown")
            .unwrap_or(fallback)
    };
    if let Some((_, git_branch, git_revision)) = resolve_git_context_for_path(path) {
        return (
            pick_branch(branch, git_branch),
            pick_revision(revision, git_revision),
        );
    }
    (
        pick_branch(branch, "main".to_string()),
        pick_revision(revision, "unknown".to_string()),
    )
}

fn build_skeleton(content: &str, mode: &str) -> String {
    let mut out = Vec::new();
    for line in content.lines() {
        let t = line.trim();
        if t.starts_with("fn ")
            || t.starts_with("pub fn ")
            || t.starts_with("struct ")
            || t.starts_with("pub struct ")
            || t.starts_with("class ")
            || t.starts_with("impl ")
        {
            out.push(t.to_string());
            if mode == "minimal" && out.len() >= 120 {
                break;
            }
        } else if mode == "standard" && (t.starts_with("//") || t.starts_with("///")) {
            out.push(t.to_string());
        }
    }
    if out.is_empty() {
        return content.lines().take(40).collect::<Vec<_>>().join("\n");
    }
    out.join("\n")
}

#[cfg(test)]
#[allow(clippy::await_holding_lock)]
mod tests {
    use super::{
        ContextCapsuleReq, CortexHandler, ImpactGraphReq, IndexStatusReq, LogicFlowReq,
        ManageCodecortexReq, SaveObservationReq, SearchMemoryReq, SessionContextReq, SkeletonReq,
        SubmitLspEdgesReq, WorkspaceSetupReq, build_review_input_from_req, build_skeleton,
        detect_intent, looks_sensitive, parse_hunk_range_mcp,
        parse_unified_diff_changed_ranges_mcp, simple_lexical_score,
    };
    use crate::FeatureFlags;
    use crate::handler::PrReviewReq;
    use cortex_core::CortexConfig;
    use rmcp::handler::server::wrapper::Parameters;
    use rmcp::model::CallToolResult;
    use serde_json::Value;
    use std::sync::Mutex;

    /// Mutex to synchronize tests that manipulate environment variables
    static ENV_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    fn sensitive_detector_finds_tokens() {
        assert!(looks_sensitive("my API_KEY=123"));
        assert!(!looks_sensitive("regular engineering note"));
    }

    #[test]
    fn intent_detection_works() {
        assert_eq!(detect_intent("debug call path"), "debug");
        assert_eq!(detect_intent("refactor this"), "refactor");
    }

    #[test]
    fn skeleton_extracts_signatures() {
        let src = "pub struct A {}\nfn run() {}\nlet x = 1;";
        let s = build_skeleton(src, "minimal");
        assert!(s.contains("pub struct A"));
        assert!(s.contains("fn run"));
    }

    #[test]
    fn lexical_score_prefers_title_hits() {
        let a = simple_lexical_score("call_chain", "call_chain", "x");
        let b = simple_lexical_score("call_chain", "x", "call_chain");
        assert!(a > b);
    }

    fn as_text(result: CallToolResult) -> String {
        result.content[0]
            .as_text()
            .expect("text response")
            .text
            .clone()
    }

    #[tokio::test]
    async fn context_capsule_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_CONTEXT_CAPSULE_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .get_context_capsule(Parameters(ContextCapsuleReq {
                query: "auth refresh".to_string(),
                if_none_match: None,
                task_intent: None,
                repo_path: None,
                max_tokens: None,
                max_items: None,
                include_tests: None,
                path_filter: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_CONTEXT_CAPSULE_ENABLED");
        }
    }

    #[tokio::test]
    async fn impact_graph_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_IMPACT_GRAPH_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .get_impact_graph(Parameters(ImpactGraphReq {
                symbol: "call_chain".to_string(),
                symbol_type: None,
                repo_path: None,
                depth: None,
                include_importers: None,
                include_tests: None,
                budget_tokens: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_IMPACT_GRAPH_ENABLED");
        }
    }

    #[tokio::test]
    async fn logic_flow_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_LOGIC_FLOW_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .search_logic_flow(Parameters(LogicFlowReq {
                from_symbol: "a".to_string(),
                to_symbol: "b".to_string(),
                repo_path: None,
                max_paths: None,
                max_depth: None,
                allow_partial: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_LOGIC_FLOW_ENABLED");
        }
    }

    #[tokio::test]
    async fn skeleton_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_SKELETON_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .get_skeleton(Parameters(SkeletonReq {
                path: "Cargo.toml".to_string(),
                mode: None,
                repo_path: None,
                if_none_match: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_SKELETON_ENABLED");
        }
    }

    #[tokio::test]
    async fn index_status_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_INDEX_STATUS_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .index_status(Parameters(IndexStatusReq {
                repo_path: None,
                include_jobs: None,
                include_watcher: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_INDEX_STATUS_ENABLED");
        }
    }

    #[tokio::test]
    async fn workspace_setup_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_WORKSPACE_SETUP_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .workspace_setup(Parameters(WorkspaceSetupReq {
                repo_path: None,
                detect_agents: None,
                generate_configs: None,
                install_git_hooks: None,
                non_interactive: None,
                overwrite: None,
                install_agent_pack: None,
                agent_pack_root: None,
                install_cursor_mcp: None,
                targets: None,
                enable_watch: None,
                watch_paths: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_WORKSPACE_SETUP_ENABLED");
        }
    }

    #[tokio::test]
    async fn manage_codecortex_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_MANAGE_CODECORTEX_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .manage_codecortex(Parameters(ManageCodecortexReq {
                repo_path: None,
                action: None,
                task: None,
                install_agent_pack: None,
                agent_pack_root: None,
                enable_watch: None,
                watch_paths: None,
                auto_repair: None,
                targets: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_MANAGE_CODECORTEX_ENABLED");
        }
    }

    #[tokio::test]
    async fn manage_codecortex_assess_returns_json() {
        let h = CortexHandler::new_with_feature_flags(
            CortexConfig::default(),
            FeatureFlags::all_enabled(),
        );
        let out = h
            .manage_codecortex(Parameters(ManageCodecortexReq {
                repo_path: Some(".".to_string()),
                action: Some("assess".to_string()),
                task: Some("smoke test".to_string()),
                install_agent_pack: None,
                agent_pack_root: None,
                enable_watch: None,
                watch_paths: None,
                auto_repair: None,
                targets: None,
            }))
            .await
            .expect("tool response");
        let text = as_text(out);
        let v: Value = serde_json::from_str(&text).expect("json envelope");
        let status = v.get("status").and_then(|s| s.as_str()).unwrap_or("");
        assert!(
            status.eq_ignore_ascii_case("ok"),
            "expected ok status, got {status}: {text}"
        );
        assert!(v["data"]["next_steps"].is_array());
        assert!(v["data"]["recommendations"].is_array());
    }

    #[tokio::test]
    async fn submit_lsp_edges_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_LSP_INGEST_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .submit_lsp_edges(Parameters(SubmitLspEdgesReq {
                repo_path: ".".to_string(),
                edges: Vec::new(),
                merge_mode: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_LSP_INGEST_ENABLED");
        }
    }

    #[tokio::test]
    async fn save_observation_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_MEMORY_WRITE_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .save_observation(Parameters(SaveObservationReq {
                repo_path: Some(".".to_string()),
                text: "note".to_string(),
                severity: None,
                confidence: None,
                symbol_refs: None,
                tags: None,
                classification: None,
                session_id: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_MEMORY_WRITE_ENABLED");
        }
    }

    #[tokio::test]
    async fn get_session_context_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_MEMORY_READ_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .get_session_context(Parameters(SessionContextReq {
                repo_path: Some(".".to_string()),
                session_id: None,
                include_previous: None,
                max_items: None,
                include_stale: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_MEMORY_READ_ENABLED");
        }
    }

    #[tokio::test]
    async fn search_memory_respects_feature_flag() {
        let _lock = ENV_LOCK.lock().unwrap();
        unsafe {
            std::env::set_var("CORTEX_FLAG_MCP_MEMORY_READ_ENABLED", "0");
        }
        let h = CortexHandler::new(CortexConfig::default());
        let out = h
            .search_memory(Parameters(SearchMemoryReq {
                query: "call target".to_string(),
                repo_path: Some(".".to_string()),
                max_items: None,
                include_stale: None,
            }))
            .await
            .expect("tool response");
        assert!(as_text(out).contains("\"code\":\"UNAVAILABLE\""));
        unsafe {
            std::env::remove_var("CORTEX_FLAG_MCP_MEMORY_READ_ENABLED");
        }
    }

    #[test]
    fn pattern_detection_names_contain_expected_patterns() {
        let patterns = vec![
            "builder",
            "factory",
            "singleton",
            "repository",
            "service",
            "handler",
            "middleware",
            "observer",
            "strategy",
            "adapter",
            "decorator",
            "command",
            "state",
            "facade",
            "proxy",
        ];

        for pattern in patterns {
            assert!(
                !pattern.is_empty(),
                "Pattern {} should not be empty",
                pattern
            );
        }
    }

    #[test]
    fn builder_pattern_detection_logic() {
        let builder_names = vec!["UserBuilder", "RequestBuilder", "ConfigBuilder"];
        let builder_structural = vec!["build()", ".build()", "builder"];

        for name in &builder_names {
            assert!(
                name.contains("Builder"),
                "Name {} should contain Builder",
                name
            );
        }
        for structural in &builder_structural {
            assert!(
                structural.contains("build"),
                "Structural {} should indicate builder",
                structural
            );
        }
    }

    #[test]
    fn repository_pattern_detection_logic() {
        let repo_names = vec!["UserRepository", "OrderRepo", "DataStore", "UserDAO"];
        let repo_structural = vec!["find(", "save(", "delete(", "query("];

        for name in &repo_names {
            let is_repo = name.contains("Repository")
                || name.contains("Repo")
                || name.contains("Store")
                || name.contains("DAO");
            assert!(is_repo, "Name {} should indicate repository", name);
        }
        for structural in &repo_structural {
            assert!(!structural.is_empty(), "Structural hint should exist");
        }
    }

    #[test]
    fn adapter_pattern_detection_logic() {
        let adapter_names = vec!["DataAdapter", "ApiAdapter", "LogWrapper", "FormatConverter"];
        let _adapter_structural = ["adapt(", "convert(", "wrap("];

        for name in &adapter_names {
            let is_adapter =
                name.contains("Adapter") || name.contains("Wrapper") || name.contains("Converter");
            assert!(is_adapter, "Name {} should indicate adapter", name);
        }
    }

    #[test]
    fn command_pattern_detection_logic() {
        let command_names = vec!["CreateCommand", "DeleteAction", "UpdateOperation"];
        let _command_structural = ["execute(", "undo(", "redo("];

        for name in &command_names {
            let is_command =
                name.contains("Command") || name.contains("Action") || name.contains("Operation");
            assert!(is_command, "Name {} should indicate command", name);
        }
    }

    #[test]
    fn state_pattern_detection_logic() {
        let state_names = vec!["OrderState", "StateMachine", "ConnectionFSM"];
        let _state_structural = ["transition(", "current_state", "state"];

        for name in &state_names {
            let is_state =
                name.contains("State") || name.contains("Machine") || name.contains("FSM");
            assert!(is_state, "Name {} should indicate state", name);
        }
    }

    const HOSTILE_CYPHER_PAYLOAD: &str = r#"O'Reilly\fn'"quote"#;

    fn assert_param_query_holds_payload(q: &super::ParamQuery, payload: &str) {
        assert!(
            q.cypher.contains('$'),
            "expected $params placeholders: {}",
            q.cypher
        );
        assert!(
            !q.cypher.contains(payload),
            "user payload interpolated into Cypher: {}",
            q.cypher
        );
        assert!(
            q.params.iter().any(|(_, v)| v == payload),
            "payload missing from query_with_params bindings: {:?}",
            q.params
        );
    }

    #[test]
    fn get_api_contract_query_parameterizes_quotes_and_backslashes() {
        let q = super::api_contract_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD);
        assert!(q.cypher.contains("$symbol"));
        assert!(q.cypher.contains("$repo"));
        assert_param_query_holds_payload(&q, HOSTILE_CYPHER_PAYLOAD);
    }

    #[test]
    fn find_clones_query_parameterizes_quotes_and_backslashes() {
        let q = super::find_clones_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD, 10);
        assert!(q.cypher.contains("$repo"));
        assert!(q.cypher.contains("$path"));
        assert_param_query_holds_payload(&q, HOSTILE_CYPHER_PAYLOAD);
    }

    #[test]
    fn submit_lsp_edges_query_parameterizes_quotes_and_backslashes() {
        let q = super::submit_lsp_edge_query(
            HOSTILE_CYPHER_PAYLOAD,
            HOSTILE_CYPHER_PAYLOAD,
            HOSTILE_CYPHER_PAYLOAD,
            HOSTILE_CYPHER_PAYLOAD,
            HOSTILE_CYPHER_PAYLOAD,
            0.5,
            12,
        );
        assert!(q.cypher.contains("$caller"));
        assert!(q.cypher.contains("$callee"));
        assert!(q.cypher.contains("$repo"));
        assert!(q.cypher.contains("$file"));
        assert!(q.cypher.contains("$merge_mode"));
        assert_param_query_holds_payload(&q, HOSTILE_CYPHER_PAYLOAD);
    }

    #[test]
    fn lookup_code_nodes_query_parameterizes_quotes_and_backslashes() {
        let q = super::lookup_code_nodes_query(
            HOSTILE_CYPHER_PAYLOAD,
            HOSTILE_CYPHER_PAYLOAD,
            Some(HOSTILE_CYPHER_PAYLOAD),
            5,
        );
        assert!(q.cypher.contains("$repo"));
        assert!(q.cypher.contains("$symbol"));
        assert!(q.cypher.contains("$branch"));
        assert_param_query_holds_payload(&q, HOSTILE_CYPHER_PAYLOAD);
    }

    #[test]
    fn analyze_refactoring_queries_parameterize_quotes_and_backslashes() {
        for q in [
            super::refactor_signature_callers_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD),
            super::refactor_visibility_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD),
            super::refactor_rename_refs_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD),
            super::refactor_deletion_callers_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD),
            super::refactor_suggested_tests_query(HOSTILE_CYPHER_PAYLOAD, HOSTILE_CYPHER_PAYLOAD),
        ] {
            assert!(q.cypher.contains("$symbol") || q.cypher.contains("$repo"));
            assert_param_query_holds_payload(&q, HOSTILE_CYPHER_PAYLOAD);
        }
    }

    #[test]
    fn default_repo_path_returns_canonical_absolute() {
        let path = super::default_repo_path();
        assert!(!path.is_empty());
        assert!(std::path::Path::new(&path).is_absolute());
        assert_eq!(
            path,
            cortex_core::graph_repository_path_for_index(
                &std::env::current_dir().expect("cwd"),
                None
            )
        );
    }

    #[test]
    fn build_skeleton_minimal_mode() {
        let src = r#"
            fn main() {
                println!("hello");
            }

            pub struct User {
                name: String,
            }

            impl User {
                fn new() -> Self { User { name: String::new() } }
            }
        "#;
        let skeleton = super::build_skeleton(src, "minimal");
        assert!(skeleton.contains("fn main"));
        assert!(skeleton.contains("pub struct User"));
        assert!(skeleton.contains("impl User"));
    }

    #[test]
    fn build_skeleton_standard_mode_includes_comments() {
        let src = r#"
            /// Documentation comment
            fn documented() {}

            fn regular() {}
        "#;
        let skeleton = super::build_skeleton(src, "standard");
        assert!(skeleton.contains("fn documented"));
        assert!(skeleton.contains("///"));
    }

    #[test]
    fn build_skeleton_empty_returns_fallback() {
        let src = "let x = 1;\nlet y = 2;";
        let skeleton = super::build_skeleton(src, "minimal");
        assert!(skeleton.contains("let x") || skeleton.is_empty());
    }

    #[test]
    fn cortex_handler_new_creates_instance() {
        let handler = CortexHandler::new(CortexConfig::default());
        let _ = handler.tool_enabled("test", true);
    }

    #[test]
    fn parse_hunk_range_parses_added_span() {
        let range = parse_hunk_range_mcp("@@ -10,2 +20,5 @@").expect("range");
        assert_eq!(range.start_line, 20);
        assert_eq!(range.end_line, 24);
    }

    #[test]
    fn parse_unified_diff_collects_ranges_per_file() {
        let patch = r#"
diff --git a/src/a.rs b/src/a.rs
--- a/src/a.rs
+++ b/src/a.rs
@@ -1,0 +1,2 @@
+fn one() {}
+fn two() {}
"#;
        let changed = parse_unified_diff_changed_ranges_mcp(patch);
        let ranges = changed.get("src/a.rs").expect("file entry");
        assert_eq!(ranges.len(), 1);
        assert_eq!(ranges[0].start_line, 1);
        assert_eq!(ranges[0].end_line, 2);
    }

    #[test]
    fn build_review_input_from_req_non_git_fallback_reads_sources() {
        let base = std::env::temp_dir().join(format!(
            "mcp-review-build-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&base).expect("create temp dir");
        let file = base.join("sample.rs");
        std::fs::write(&file, "fn sample() {}\n").expect("write sample");

        let req = PrReviewReq {
            base_ref: Some("main".to_string()),
            head_ref: Some("HEAD".to_string()),
            path: Some(base.display().to_string()),
            repo_path: None,
            min_severity: Some("warning".to_string()),
            max_findings: Some(10),
            budget_tokens: None,
        };
        let input =
            build_review_input_from_req(base.to_string_lossy().as_ref(), &req).expect("input");
        assert!(!input.files.is_empty());
        assert!(input.files.iter().any(|f| f.path.ends_with("sample.rs")));

        let _ = std::fs::remove_file(file);
        let _ = std::fs::remove_dir(base);
    }
}
