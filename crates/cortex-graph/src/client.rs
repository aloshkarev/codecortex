//! Graph Database Client (FalkorDB-only).

use crate::backend::{BackendKind, detect_backend_from_config};
use crate::call_resolve::{self, CallSite, CalleeCandidate};
use crate::edge_profile::EdgeWriteProfile;
use crate::falkordb::FalkorDbClient;
use crate::falkordb_params::GraphParam;
use crate::schema;
use anyhow::Context;
use cortex_core::{CodeEdge, CodeNode, CortexConfig, CortexError, EntityKind, Repository, Result};
use serde_json::Value;
use std::collections::HashMap;
use std::hash::{Hash, Hasher};
use std::path::Path;
use std::sync::Arc;
use std::time::Instant;
use tokio::task::JoinSet;
use tracing::{debug, info, instrument, warn};

/// Internal FalkorDB driver (single client or write pool).
enum GraphDriver {
    FalkorDB(FalkorDbClient),
    FalkorDBPool(Arc<Vec<FalkorDbClient>>),
}

fn falkordb_primary(d: &GraphDriver) -> Option<&FalkorDbClient> {
    match d {
        GraphDriver::FalkorDB(c) => Some(c),
        GraphDriver::FalkorDBPool(v) => v.first(),
    }
}

fn falkordb_clients(d: &GraphDriver) -> Option<&[FalkorDbClient]> {
    match d {
        GraphDriver::FalkorDB(c) => Some(std::slice::from_ref(c)),
        GraphDriver::FalkorDBPool(v) => {
            if v.is_empty() {
                None
            } else {
                Some(v.as_ref())
            }
        }
    }
}

fn write_pool_len(d: &GraphDriver) -> usize {
    match d {
        GraphDriver::FalkorDBPool(v) => v.len().max(1),
        GraphDriver::FalkorDB(_) => 1,
    }
}

fn shard_index(id: &str, shards: usize) -> usize {
    use std::collections::hash_map::DefaultHasher;
    let mut h = DefaultHasher::new();
    id.hash(&mut h);
    (h.finish() as usize) % shards.max(1)
}

const FALKORDB_NODE_UNWIND_FULL: &str = "UNWIND $batch AS item
 MERGE (n:CodeNode {id: item.id})
 SET n:{label},
     n.kind = item.kind,
     n.name = item.name,
     n.path = item.path,
     n.line_number = item.line_number,
     n.lang = item.lang,
     n.source = item.source,
     n.docstring = item.docstring,
     n.cyclomatic_complexity = item.cyclomatic_complexity,
     n.qualified_name = item.qualified_name,
     n.visibility = item.visibility,
     n.properties = item.properties,
     n.branch = item.branch,
     n.repository_path = item.repository_path,
     n.is_test = item.is_test,
     n.parent_type = item.parent_type,
     n.signature = item.signature,
     n.is_async = item.is_async,
     n.is_method = item.is_method,
     n.is_prototype = item.is_prototype,
     n.is_definition = item.is_definition,
     n.annotations = item.annotations,
     n.mod_file = item.mod_file,
     n.canonical_id = item.canonical_id,
     n.is_virtual = item.is_virtual,
     n.is_pure_virtual = item.is_pure_virtual,
     n.is_override = item.is_override,
     n.is_final = item.is_final,
     n.clang_usr = item.clang_usr,
     n.parse_backend = item.parse_backend,
     n.is_static = item.is_static,
     n.linkage = item.linkage,
     n.parse_has_error = item.parse_has_error,
     n.domain = item.domain,
     n.operation = item.operation";

const FALKORDB_NODE_UNWIND_SLIM: &str = "UNWIND $batch AS item
 MERGE (n:CodeNode {id: item.id})
 SET n:{label},
     n.kind = item.kind,
     n.name = item.name,
     n.path = item.path,
     n.line_number = item.line_number,
     n.lang = item.lang,
     n.cyclomatic_complexity = item.cyclomatic_complexity,
     n.qualified_name = item.qualified_name,
     n.visibility = item.visibility,
     n.branch = item.branch,
     n.repository_path = item.repository_path,
     n.is_test = item.is_test,
     n.parent_type = item.parent_type,
     n.signature = item.signature,
     n.is_async = item.is_async,
     n.is_method = item.is_method,
     n.is_prototype = item.is_prototype,
     n.is_definition = item.is_definition,
     n.annotations = item.annotations,
     n.mod_file = item.mod_file,
     n.canonical_id = item.canonical_id,
     n.is_virtual = item.is_virtual,
     n.is_pure_virtual = item.is_pure_virtual,
     n.is_override = item.is_override,
     n.is_final = item.is_final,
     n.clang_usr = item.clang_usr,
     n.parse_backend = item.parse_backend,
     n.is_static = item.is_static,
     n.linkage = item.linkage,
     n.parse_has_error = item.parse_has_error,
     n.domain = item.domain,
     n.operation = item.operation";

async fn falkordb_execute_node_unwind_batch(
    client: &FalkorDbClient,
    label: &'static str,
    group: &[&CodeNode],
    include_source: bool,
) -> Result<()> {
    let template = if include_source {
        FALKORDB_NODE_UNWIND_FULL
    } else {
        FALKORDB_NODE_UNWIND_SLIM
    };
    let cypher = template.replace("{label}", label);
    let batch = if include_source {
        build_node_batch_param(group)
    } else {
        build_falkordb_node_batch_param_slim(group)
    };
    let mut params = HashMap::new();
    params.insert("batch".to_string(), batch);
    client.execute_with_raw_params(&cypher, params).await
}

async fn falkordb_bulk_upsert_nodes(
    clients: &[FalkorDbClient],
    nodes: &[CodeNode],
    include_source: bool,
) -> Result<()> {
    let k = clients.len().max(1);
    let mut by_label: HashMap<&'static str, Vec<&CodeNode>> = HashMap::new();
    for node in nodes {
        by_label
            .entry(node.kind.cypher_label())
            .or_default()
            .push(node);
    }

    for (label, group) in by_label {
        if k == 1 {
            falkordb_execute_node_unwind_batch(&clients[0], label, &group, include_source).await?;
            continue;
        }

        let mut buckets: Vec<Vec<CodeNode>> = (0..k).map(|_| Vec::new()).collect();
        for node in group {
            let idx = shard_index(&node.id, k);
            buckets[idx].push((*node).clone());
        }

        let mut set = JoinSet::new();
        for (i, bucket) in buckets.into_iter().enumerate() {
            if bucket.is_empty() {
                continue;
            }
            let client = clients[i].clone();
            set.spawn(async move {
                let refs: Vec<&CodeNode> = bucket.iter().collect();
                falkordb_execute_node_unwind_batch(&client, label, &refs, include_source).await
            });
        }
        while let Some(joined) = set.join_next().await {
            joined
                .map_err(|e| CortexError::Database(format!("falkordb node upsert join: {e}")))??;
        }
    }
    Ok(())
}

/// All Cypher relationship types used in bulk edge upserts (one FOREACH branch each).
const FALKOR_EDGE_REL_TYPES: &[&str] = &[
    "CONTAINS",
    "CALLS",
    "IMPORTS",
    "INHERITS",
    "IMPLEMENTS",
    "HAS_PARAMETER",
    "DEFINED_IN",
    "REFERENCES",
    "USES",
    "THROWS",
    "RETURNS",
    "HAS_FIELD",
    "HAS_METHOD",
    "HAS_PROPERTY",
    "DOCUMENTS",
    "ANNOTATES",
    "MEMBER_OF",
    "TYPE_REFERENCE",
    "FIELD_ACCESS",
    "SIMILAR_TO",
    "OVERRIDES",
    "CONTROL_FLOW",
    "EMITS_SPAN",
    "EMITS_METRIC",
];

/// Result of a bulk edge upsert: how many edges were submitted vs matched both endpoints.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct BulkEdgeResult {
    /// Edges submitted in this bulk call.
    pub attempted: u64,
    /// Rows that matched both endpoints (and thus ran MERGE FOREACH branches).
    ///
    /// When `applied < attempted`, some edge endpoints were missing (MATCH filtered them out)
    /// or the relationship type was outside the supported set.
    pub applied: u64,
    /// `GRAPH.QUERY` executions issued for this call (pool shards count as separate executions).
    pub bolt_executions: u64,
}

fn falkordb_mixed_rel_edge_cypher() -> &'static str {
    use std::sync::OnceLock;
    static CY: OnceLock<String> = OnceLock::new();
    CY.get_or_init(|| {
        let mut s = String::from(
            "UNWIND $batch AS item\n\
             MATCH (from:CodeNode {id: item.from}), (to:CodeNode {id: item.to})\n",
        );
        for rt in FALKOR_EDGE_REL_TYPES {
            s.push_str(&format!(
                "FOREACH (_ IN CASE item.rel WHEN '{rt}' THEN [1] ELSE [] END |\n\
                   MERGE (from)-[r:{rt}]->(to) SET r.kind = item.kind, r.properties = item.properties, \
r.callee_name = item.callee_name, r.symbol_name = item.symbol_name, \
r.callee_qualifier = item.callee_qualifier, r.callee_import = item.callee_import, \
r.callee_kind = item.callee_kind)\n"
            ));
        }
        s.push_str("RETURN count(*) AS applied");
        s
    })
}

/// Metrics for call-target resolution (unique fan-out only).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ResolveCallTargetsResult {
    /// Call edges rewritten from CallTarget → Function (exactly one match after filters).
    pub resolved: usize,
    /// CallTargets left in place because multiple Function nodes matched the name.
    pub ambiguous: usize,
    /// CallTargets left in place because no Function matched the name in-repo.
    pub unresolved: usize,
}

async fn falkordb_execute_mixed_rel_edge_batch(
    client: &FalkorDbClient,
    group: &[&CodeEdge],
) -> Result<u64> {
    if group.is_empty() {
        return Ok(0);
    }
    let mut params = HashMap::new();
    params.insert("batch".to_string(), build_edge_batch_param(group));
    let rows = client
        .raw_query_with_params(falkordb_mixed_rel_edge_cypher(), Some(params))
        .await?;
    let applied = rows
        .first()
        .and_then(|r| r.get("applied"))
        .and_then(|v| v.as_u64())
        .unwrap_or(0);
    Ok(applied)
}

async fn falkordb_bulk_upsert_edges(
    clients: &[FalkorDbClient],
    edges: &[CodeEdge],
    mut profile: Option<&mut EdgeWriteProfile>,
) -> Result<BulkEdgeResult> {
    let attempted = edges.len() as u64;
    if edges.is_empty() {
        return Ok(BulkEdgeResult::default());
    }
    let k = clients.len().max(1);
    let t_rel = Instant::now();
    let (bolt_executions, applied) = if k == 1 {
        let refs: Vec<&CodeEdge> = edges.iter().collect();
        let applied = falkordb_execute_mixed_rel_edge_batch(&clients[0], &refs).await?;
        (1, applied)
    } else {
        let mut buckets: Vec<Vec<CodeEdge>> = (0..k).map(|_| Vec::new()).collect();
        for e in edges {
            let idx = shard_index(&e.from, k);
            buckets[idx].push(e.clone());
        }
        let mut set = JoinSet::new();
        let mut parallel_queries: u64 = 0;
        for (i, bucket) in buckets.into_iter().enumerate() {
            if bucket.is_empty() {
                continue;
            }
            parallel_queries += 1;
            let client = clients[i].clone();
            set.spawn(async move {
                let refs: Vec<&CodeEdge> = bucket.iter().collect();
                falkordb_execute_mixed_rel_edge_batch(&client, &refs).await
            });
        }
        let mut applied = 0u64;
        while let Some(joined) = set.join_next().await {
            applied += joined
                .map_err(|e| CortexError::Database(format!("falkordb edge upsert join: {e}")))??;
        }
        (parallel_queries, applied)
    };
    if let Some(p) = profile.as_mut() {
        p.record("mixed_rel", bolt_executions, t_rel.elapsed());
    }
    let result = BulkEdgeResult {
        attempted,
        applied,
        bolt_executions,
    };
    if result.applied < result.attempted {
        let skipped = result.attempted - result.applied;
        // Sample a few missing endpoints (one shard) so logs are actionable.
        let sample = sample_missing_edge_endpoints(clients, edges, 5).await;
        if sample.is_empty() {
            warn!(
                attempted = result.attempted,
                applied = result.applied,
                skipped,
                "bulk_upsert_edges: fewer edges applied than attempted (missing endpoints or unsupported rel type)"
            );
        } else {
            warn!(
                attempted = result.attempted,
                applied = result.applied,
                skipped,
                sample = ?sample,
                "bulk_upsert_edges: fewer edges applied than attempted (missing endpoints or unsupported rel type)"
            );
        }
    }
    Ok(result)
}

/// Return up to `limit` (from,to,miss_from,miss_to) tuples for edges whose endpoints are absent.
async fn sample_missing_edge_endpoints(
    clients: &[FalkorDbClient],
    edges: &[CodeEdge],
    limit: usize,
) -> Vec<String> {
    if edges.is_empty() || limit == 0 || clients.is_empty() {
        return Vec::new();
    }
    let sample: Vec<&CodeEdge> = edges.iter().take(limit.saturating_mul(8).max(32)).collect();
    let mut params = HashMap::new();
    params.insert("batch".to_string(), build_edge_batch_param(&sample));
    let cypher = format!(
        "UNWIND $batch AS item
         OPTIONAL MATCH (from:CodeNode {{id: item.from}})
         OPTIONAL MATCH (to:CodeNode {{id: item.to}})
         WITH item.from AS f, item.to AS t, from IS NULL AS mf, to IS NULL AS mt
         WHERE mf OR mt
         RETURN f, t, mf, mt
         LIMIT {limit}"
    );
    let Ok(rows) = clients[0]
        .raw_query_with_params(&cypher, Some(params))
        .await
    else {
        return Vec::new();
    };
    rows.into_iter()
        .map(|row| {
            let f = row.get("f").and_then(|v| v.as_str()).unwrap_or("?");
            let t = row.get("t").and_then(|v| v.as_str()).unwrap_or("?");
            let mf = row.get("mf").and_then(|v| v.as_bool()).unwrap_or(false);
            let mt = row.get("mt").and_then(|v| v.as_bool()).unwrap_or(false);
            format!("{f} -> {t} (miss_from={mf}, miss_to={mt})")
        })
        .collect()
}

/// FalkorDB graph database client.
#[derive(Clone)]
pub struct GraphClient {
    driver: Arc<GraphDriver>,
    /// FalkorDB bulk node upserts include `source` / `docstring` / JSON `properties` when true.
    falkordb_bulk_include_source: bool,
}

impl GraphClient {
    /// Backend selected from [`CortexConfig`] (always FalkorDB in Phase 1).
    pub fn configured_backend(config: &CortexConfig) -> BackendKind {
        detect_backend_from_config(config)
    }

    /// Connect to FalkorDB.
    #[instrument(skip(config), fields(uri = %config.falkordb_uri))]
    pub async fn connect(config: &CortexConfig) -> Result<Self> {
        info!(uri = %config.falkordb_uri, "Connecting to FalkorDB");

        let pool_n = config.falkordb_write_pool_size.max(1);
        let driver = if pool_n == 1 {
            let client = FalkorDbClient::connect(config).await?;
            Arc::new(GraphDriver::FalkorDB(client))
        } else {
            info!(pool_size = pool_n, "Opening FalkorDB writer pool");
            let mut clients = Vec::with_capacity(pool_n);
            for _ in 0..pool_n {
                clients.push(FalkorDbClient::connect(config).await?);
            }
            Arc::new(GraphDriver::FalkorDBPool(Arc::new(clients)))
        };

        let client = Self {
            driver,
            falkordb_bulk_include_source: config.falkordb_bulk_index_include_source,
        };
        schema::ensure_constraints(&client).await?;
        schema::warn_if_falkordb_codenode_id_index_missing(&client).await?;
        info!("Successfully connected to FalkorDB");
        Ok(client)
    }

    /// Get the backend type (always FalkorDB).
    pub fn backend(&self) -> BackendKind {
        BackendKind::FalkorDB
    }

    /// Reset FalkorDB `GRAPH.QUERY` micro-profile counters.
    pub fn reset_falkordb_profile(&self) {
        FalkorDbClient::reset_profile();
    }

    /// FalkorDB write-path micro-metrics for the current run (`CORTEX_FALKORDB_PROFILE=1`).
    pub fn falkordb_profile_snapshot(
        &self,
        reset_after: bool,
    ) -> Option<crate::falkordb_profile::FalkorDbProfileSnapshot> {
        Some(FalkorDbClient::profile_snapshot(reset_after))
    }

    /// Get the inner FalkorDB client.
    pub fn inner_falkordb(&self) -> Option<&FalkorDbClient> {
        falkordb_primary(self.driver.as_ref())
    }

    /// Lightweight connectivity check (`RETURN 1`).
    pub async fn health_check(&self) -> Result<bool> {
        self.raw_query("RETURN 1 AS ok").await?;
        Ok(true)
    }

    /// Execute a Cypher query without returning results.
    #[instrument(skip(self), fields(cypher_len = cypher.len()))]
    pub async fn run(&self, cypher: &str) -> Result<()> {
        debug!(cypher = %cypher, "Executing cypher query");
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        client.run(cypher).await
    }

    /// Execute a Cypher query and return results as JSON.
    #[instrument(skip(self), fields(cypher_len = cypher.len()))]
    pub async fn raw_query(&self, cypher: &str) -> Result<Vec<Value>> {
        debug!(cypher = %cypher, "Executing raw query");
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        let rows = client.raw_query(cypher).await?;
        debug!(row_count = rows.len(), "Raw query completed");
        Ok(rows)
    }

    /// Execute a parameterized query with a single string parameter.
    pub async fn query_with_param(
        &self,
        cypher: &str,
        param_name: &str,
        param_value: &str,
    ) -> Result<Vec<Value>> {
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        client
            .query_with_param(cypher, param_name, param_value)
            .await
    }

    /// Execute a parameterized query with multiple string parameters.
    pub async fn query_with_params(
        &self,
        cypher: &str,
        params: Vec<(&str, String)>,
    ) -> Result<Vec<Value>> {
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        client.query_with_params(cypher, params).await
    }

    /// Parameterized query with arbitrary [`GraphParam`] values (lists, maps).
    pub async fn raw_query_with_param_map(
        &self,
        cypher: &str,
        params: HashMap<String, GraphParam>,
    ) -> Result<Vec<Value>> {
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        client.raw_query_with_params(cypher, Some(params)).await
    }

    /// Execute write with arbitrary parameters.
    pub async fn execute_with_raw_param_map(
        &self,
        cypher: &str,
        params: HashMap<String, GraphParam>,
    ) -> Result<()> {
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        client.execute_with_raw_params(cypher, params).await
    }

    /// Delete all code nodes for many file paths in one or few round trips.
    pub async fn delete_file_nodes_batch(
        &self,
        repository_path: &str,
        branch: Option<&str>,
        paths: &[String],
    ) -> Result<usize> {
        if paths.is_empty() {
            return Ok(0);
        }
        const CHUNK: usize = 256;
        let mut attempted = 0usize;
        for chunk in paths.chunks(CHUNK) {
            let list: Vec<GraphParam> = chunk
                .iter()
                .map(|p| GraphParam::String(p.clone()))
                .collect();
            let mut params = HashMap::new();
            params.insert(
                "repository_path".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            params.insert("paths".to_string(), GraphParam::List(list));
            let cypher = if let Some(br) = branch {
                params.insert("branch".to_string(), GraphParam::String(br.to_string()));
                "UNWIND $paths AS path\n             MATCH (n:CodeNode {repository_path: $repository_path, branch: $branch, path: path})\n             DETACH DELETE n"
            } else {
                "UNWIND $paths AS path\n             MATCH (n:CodeNode {repository_path: $repository_path, path: path})\n             WHERE n.branch IS NULL\n             DETACH DELETE n"
            };
            self.execute_with_raw_param_map(cypher, params).await?;
            attempted += chunk.len();
        }
        Ok(attempted)
    }

    /// Remove file tombstones for many paths.
    pub async fn clear_file_tombstones_batch(
        &self,
        repository_path: &str,
        branch: Option<&str>,
        paths: &[String],
    ) -> Result<()> {
        if paths.is_empty() {
            return Ok(());
        }
        const CHUNK: usize = 512;
        for chunk in paths.chunks(CHUNK) {
            let list: Vec<GraphParam> = chunk
                .iter()
                .map(|p| GraphParam::String(p.clone()))
                .collect();
            let mut params = HashMap::new();
            params.insert(
                "repository_path".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            params.insert("paths".to_string(), GraphParam::List(list));
            let cypher = if let Some(br) = branch {
                params.insert("branch".to_string(), GraphParam::String(br.to_string()));
                "UNWIND $paths AS path\n             MATCH (t:FileTombstone {repository_path: $repository_path, branch: $branch, path: path})\n             DELETE t"
            } else {
                "UNWIND $paths AS path\n             MATCH (t:FileTombstone {repository_path: $repository_path, branch: '', path: path})\n             DELETE t"
            };
            self.execute_with_raw_param_map(cypher, params).await?;
        }
        Ok(())
    }

    /// Upsert a repository node.
    pub async fn upsert_repository(&self, repository: &Repository) -> Result<()> {
        let repo_id = format!("repo:{}", repository.path);
        let cypher = "MERGE (r:Repository {path: $path})
             SET r:CodeNode,
                 r.id = $id,
                 r.kind = 'Repository',
                 r.name = $name,
                 r.path = $path,
                 r.watched = toBoolean($watched)"
            .to_string();
        let params = vec![
            ("id", repo_id.clone()),
            ("path", repository.path.clone()),
            ("name", repository.name.clone()),
            ("watched", repository.watched.to_string()),
        ];
        self.query_with_params(&cypher, params).await?;
        Ok(())
    }

    /// Upsert a call target node (optionally scoped to a repository/branch).
    pub async fn upsert_call_target(
        &self,
        id: &str,
        name: &str,
        repository_path: Option<&str>,
        branch: Option<&str>,
    ) -> Result<()> {
        let cypher = "MERGE (n:CallTarget {id: $id})
             SET n:CodeNode, n.kind = 'CallTarget', n.name = $name,
                 n.repository_path = CASE WHEN $repo = '' THEN n.repository_path ELSE $repo END,
                 n.branch = CASE WHEN $branch = '' THEN n.branch ELSE $branch END"
            .to_string();
        let params = vec![
            ("id", id.to_string()),
            ("name", name.to_string()),
            ("repo", repository_path.unwrap_or("").to_string()),
            ("branch", branch.unwrap_or("").to_string()),
        ];
        self.query_with_params(&cypher, params).await?;
        Ok(())
    }

    /// List all repositories.
    pub async fn list_repositories(&self) -> Result<Vec<Repository>> {
        let rows = self
            .raw_query(
                "MATCH (r:Repository)
                 RETURN r.path AS path, r.name AS name, coalesce(r.watched, false) AS watched
                 ORDER BY r.path",
            )
            .await?;

        let mut repos = Vec::new();
        for row in rows {
            let path: String = row
                .get("path")
                .and_then(|v| v.as_str())
                .map(String::from)
                .context("missing path")
                .map_err(|e| {
                    CortexError::Database(format!("failed to decode repository path: {e}"))
                })?;
            let name: String = row
                .get("name")
                .and_then(|v| v.as_str())
                .map(String::from)
                .unwrap_or_default();
            let watched: bool = row
                .get("watched")
                .and_then(|v| v.as_bool())
                .unwrap_or(false);
            repos.push(Repository {
                path,
                name,
                watched,
            });
        }
        Ok(repos)
    }

    /// Delete a repository and all scoped graph nodes for it.
    pub async fn delete_repository(&self, repository_path: &str) -> Result<()> {
        let canonical = cortex_core::index_scope::normalize_root(Path::new(repository_path))
            .display()
            .to_string();
        let paths = if canonical == repository_path {
            vec![repository_path.to_string()]
        } else {
            vec![repository_path.to_string(), canonical]
        };

        for path in &paths {
            let cypher = r#"
                MATCH (n:CodeNode)
                WHERE n.repository_path = $path
                DETACH DELETE n
                "#;
            self.query_with_param(cypher, "path", path).await?;

            let cleanup = r#"
                MATCH (meta)
                WHERE (meta:Repository AND meta.path = $path)
                   OR (meta:BranchIndex AND meta.repository_path = $path)
                   OR (meta:FileTombstone AND meta.repository_path = $path)
                DETACH DELETE meta
                "#;
            self.query_with_param(cleanup, "path", path).await?;
        }
        Ok(())
    }

    /// Upsert a code node.
    pub async fn upsert_node(&self, node: &CodeNode) -> Result<()> {
        let label = node.kind.cypher_label();
        let cyclomatic = node
            .properties
            .get("cyclomatic_complexity")
            .and_then(|v| v.parse::<i64>().ok())
            .unwrap_or(0);

        let branch = node.properties.get("branch").cloned().unwrap_or_default();
        let repository_path = node
            .properties
            .get("repository_path")
            .cloned()
            .unwrap_or_default();
        let qualified_name = node
            .properties
            .get("qualified_name")
            .cloned()
            .unwrap_or_default();
        let visibility = node
            .properties
            .get("visibility")
            .cloned()
            .unwrap_or_default();
        let qprop = |k: &str| node.properties.get(k).cloned().unwrap_or_default();

        let cypher = format!(
            "MERGE (n:CodeNode {{id: $id}})
             SET n:{label},
                 n.kind = $kind, n.name = $name, n.path = $path,
                 n.line_number = toInteger($line_number), n.lang = $lang,
                 n.source = $source, n.docstring = $docstring,
                 n.cyclomatic_complexity = toInteger($cyclomatic_complexity),
                 n.qualified_name = $qualified_name,
                 n.visibility = $visibility,
                 n.properties = $properties,
                 n.branch = $branch,
                 n.repository_path = $repository_path,
                 n.is_test = $is_test,
                 n.parent_type = $parent_type,
                 n.signature = $signature,
                 n.is_async = $is_async,
                 n.is_method = $is_method,
                 n.is_prototype = $is_prototype,
                 n.is_definition = $is_definition,
                 n.annotations = $annotations,
                 n.mod_file = $mod_file,
                 n.canonical_id = $canonical_id"
        );

        let params = vec![
            ("id", node.id.clone()),
            ("kind", node.kind.cypher_label().to_string()),
            ("name", node.name.clone()),
            ("path", node.path.clone().unwrap_or_default()),
            (
                "line_number",
                node.line_number.unwrap_or_default().to_string(),
            ),
            (
                "lang",
                node.lang
                    .map(|l| l.as_str().to_string())
                    .unwrap_or_default(),
            ),
            ("source", node.source.clone().unwrap_or_default()),
            ("docstring", node.docstring.clone().unwrap_or_default()),
            ("cyclomatic_complexity", cyclomatic.to_string()),
            (
                "properties",
                serde_json::to_string(&node.properties).unwrap_or_default(),
            ),
            ("qualified_name", qualified_name),
            ("visibility", visibility),
            ("branch", branch),
            ("repository_path", repository_path),
            ("is_test", qprop("is_test")),
            ("parent_type", qprop("parent_type")),
            (
                "signature",
                qprop("signature").chars().take(512).collect::<String>(),
            ),
            ("is_async", qprop("is_async")),
            ("is_method", qprop("is_method")),
            ("is_prototype", qprop("is_prototype")),
            ("is_definition", qprop("is_definition")),
            ("annotations", qprop("annotations")),
            ("mod_file", qprop("mod_file")),
            ("canonical_id", qprop("canonical_id")),
        ];

        self.query_with_params(&cypher, params).await?;
        Ok(())
    }

    /// Upsert an edge.
    pub async fn upsert_edge(&self, edge: &CodeEdge) -> Result<()> {
        let rel_type = edge.kind.cypher_rel_type();
        let cypher = format!(
            "MATCH (from:CodeNode {{id: $from}}), (to:CodeNode {{id: $to}})
             MERGE (from)-[r:{rel_type}]->(to)
             SET r.kind = $kind, r.properties = $properties,
                 r.callee_name = $callee_name, r.symbol_name = $symbol_name,
                 r.callee_qualifier = $callee_qualifier,
                 r.callee_import = $callee_import, r.callee_kind = $callee_kind"
        );

        let params = vec![
            ("from", edge.from.clone()),
            ("to", edge.to.clone()),
            ("kind", format!("{:?}", edge.kind)),
            (
                "properties",
                serde_json::to_string(&edge.properties).unwrap_or_default(),
            ),
            (
                "callee_name",
                edge.properties
                    .get("callee_name")
                    .cloned()
                    .unwrap_or_default(),
            ),
            (
                "symbol_name",
                edge.properties
                    .get("symbol_name")
                    .cloned()
                    .unwrap_or_default(),
            ),
            (
                "callee_qualifier",
                edge.properties
                    .get("callee_qualifier")
                    .cloned()
                    .unwrap_or_default(),
            ),
            (
                "callee_import",
                edge.properties
                    .get("callee_import")
                    .cloned()
                    .unwrap_or_default(),
            ),
            (
                "callee_kind",
                edge.properties
                    .get("callee_kind")
                    .cloned()
                    .unwrap_or_default(),
            ),
        ];

        self.query_with_params(&cypher, params).await?;
        Ok(())
    }

    /// Bulk-upsert code nodes in fewer database round trips.
    pub async fn bulk_upsert_nodes(&self, nodes: &[CodeNode]) -> Result<()> {
        if nodes.is_empty() {
            return Ok(());
        }
        let clients = falkordb_clients(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without clients".to_string())
        })?;
        falkordb_bulk_upsert_nodes(clients, nodes, self.falkordb_bulk_include_source).await
    }

    /// Bulk-upsert edges in fewer database round trips.
    ///
    /// Returns [`BulkEdgeResult`] with `attempted` / `applied` counts so callers can log
    /// dropped edges (missing endpoints after MATCH).
    pub async fn bulk_upsert_edges(&self, edges: &[CodeEdge]) -> Result<BulkEdgeResult> {
        self.bulk_upsert_edges_profiled(edges, None).await
    }

    /// Like [`Self::bulk_upsert_edges`] but records per-relationship-type timing when `profile` is set.
    pub async fn bulk_upsert_edges_profiled(
        &self,
        edges: &[CodeEdge],
        profile: Option<&mut EdgeWriteProfile>,
    ) -> Result<BulkEdgeResult> {
        if edges.is_empty() {
            return Ok(BulkEdgeResult::default());
        }
        let clients = falkordb_clients(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without clients".to_string())
        })?;
        falkordb_bulk_upsert_edges(clients, edges, profile).await
    }

    /// Bulk-upsert call-target placeholders before edge resolution.
    ///
    /// When `repository_path` / `branch` are set, stamps them on each CallTarget so
    /// multi-repo graphs can filter residual targets without global name collisions.
    pub async fn bulk_upsert_call_targets(
        &self,
        targets: &[(String, String)],
        repository_path: Option<&str>,
        branch: Option<&str>,
    ) -> Result<()> {
        self.bulk_upsert_placeholders(
            targets,
            repository_path,
            branch,
            PlaceholderKind::CallTarget,
        )
        .await
    }

    /// Bulk-upsert Module IMPORTS placeholders with the same repo/branch stamp as CallTargets.
    ///
    /// Missing `repository_path` made `MATCH (m:Module {repository_path:$repo})` miss import
    /// targets on multi-project graphs.
    pub async fn bulk_upsert_modules(
        &self,
        targets: &[(String, String)],
        repository_path: Option<&str>,
        branch: Option<&str>,
    ) -> Result<()> {
        self.bulk_upsert_placeholders(targets, repository_path, branch, PlaceholderKind::Module)
            .await
    }

    async fn bulk_upsert_placeholders(
        &self,
        targets: &[(String, String)],
        repository_path: Option<&str>,
        branch: Option<&str>,
        kind: PlaceholderKind,
    ) -> Result<()> {
        if targets.is_empty() {
            return Ok(());
        }
        let client = falkordb_primary(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without client".to_string())
        })?;
        bulk_upsert_placeholders_unwind(
            client,
            targets,
            repository_path.unwrap_or(""),
            branch.unwrap_or(""),
            kind,
        )
        .await
    }

    /// Load Class/Struct nodes by name for incremental MemberOf hydrate.
    ///
    /// Returns lightweight [`CodeNode`] stubs (id, kind, name, path) suitable for
    /// `member_of_resolve::resolve_cross_file_member_of`. Empty `names` → empty vec.
    pub async fn load_class_struct_by_names(
        &self,
        repository_path: &str,
        branch: Option<&str>,
        names: &[String],
    ) -> Result<Vec<CodeNode>> {
        if names.is_empty() {
            return Ok(Vec::new());
        }
        let branch_filter = if branch.is_some() {
            " AND n.branch = $branch"
        } else {
            ""
        };
        // Cap batch size to keep UNWIND small
        let mut out = Vec::new();
        for chunk in names.chunks(200) {
            let name_list: Vec<GraphParam> = chunk
                .iter()
                .map(|n| GraphParam::String(n.clone()))
                .collect();
            let cypher = format!(
                "UNWIND $names AS want
                 MATCH (n)
                 WHERE n.repository_path = $repo
                   AND (n:Class OR n:Struct OR n:Trait OR n:Enum OR n:TypeAlias)
                   AND n.name = want{branch_filter}
                 RETURN n.id AS id, n.name AS name, n.path AS path,
                        CASE
                          WHEN n:Class THEN 'Class'
                          WHEN n:Trait THEN 'Trait'
                          WHEN n:Enum THEN 'Enum'
                          WHEN n:TypeAlias THEN 'TypeAlias'
                          ELSE 'Struct'
                        END AS kind"
            );
            let mut params = HashMap::new();
            params.insert(
                "repo".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            params.insert("names".to_string(), GraphParam::List(name_list));
            if let Some(br) = branch {
                params.insert("branch".to_string(), GraphParam::String(br.to_string()));
            }
            let rows = match self.query_with_param_map(&cypher, params).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!(error = %e, "load_class_struct_by_names failed");
                    break;
                }
            };
            for row in rows {
                let id = row
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let name = row
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let path = row
                    .get("path")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string());
                let kind = match row.get("kind").and_then(|v| v.as_str()).unwrap_or("Class") {
                    "Struct" => EntityKind::Struct,
                    "Trait" => EntityKind::Trait,
                    "Enum" => EntityKind::Enum,
                    "TypeAlias" => EntityKind::TypeAlias,
                    _ => EntityKind::Class,
                };
                if id.is_empty() || name.is_empty() {
                    continue;
                }
                out.push(CodeNode {
                    id,
                    kind,
                    name,
                    path,
                    line_number: None,
                    lang: None,
                    source: None,
                    docstring: None,
                    properties: HashMap::new(),
                });
            }
        }
        Ok(out)
    }

    /// Resolve call targets to concrete functions with same-file / qualifier / import disambiguation.
    ///
    /// Fan-out is capped: a CallTarget is only rewritten when exactly one Function/Method matches
    /// after preferring same-file path, parent_type, or import. Unique-name fallback is free
    /// functions only; method overloads stay CallTarget.
    pub async fn resolve_call_targets(
        &self,
        repository_path: &str,
        branch: Option<&str>,
        touched_call_target_ids: &[String],
    ) -> Result<ResolveCallTargetsResult> {
        let result = self
            .resolve_call_targets_disambiguated(repository_path, branch)
            .await?;

        if !touched_call_target_ids.is_empty() {
            self.cleanup_orphan_call_targets(touched_call_target_ids)
                .await?;
        }

        if result.ambiguous > 0 || result.unresolved > 0 {
            info!(
                resolved = result.resolved,
                ambiguous = result.ambiguous,
                unresolved = result.unresolved,
                "resolve_call_targets complete"
            );
        }

        Ok(result)
    }

    /// Remove touched [`CallTarget`] nodes with no incoming edges (bounded parallel on write pool).
    async fn cleanup_orphan_call_targets(&self, touched_call_target_ids: &[String]) -> Result<()> {
        let pool_n = write_pool_len(self.driver.as_ref()).max(1);
        let chunks: Vec<(usize, Vec<String>)> = touched_call_target_ids
            .chunks(Self::RESOLVE_CALL_TARGETS_CHUNK)
            .enumerate()
            .map(|(i, c)| (i, c.to_vec()))
            .collect();
        for wave in chunks.chunks(pool_n) {
            let mut join = JoinSet::new();
            for (chunk_idx, chunk_ids) in wave {
                let client = self.clone();
                let shard = chunk_idx % pool_n;
                let list: Vec<GraphParam> = chunk_ids
                    .iter()
                    .map(|id| GraphParam::String(id.clone()))
                    .collect();
                let mut params = HashMap::new();
                params.insert("ids".to_string(), GraphParam::List(list));
                let cypher = "UNWIND $ids AS id
                             MATCH (ct:CallTarget {id: id})
                             WHERE NOT ()-->(ct)
                             DETACH DELETE ct";
                join.spawn(async move {
                    client
                        .query_with_param_map_on_shard(cypher, params, shard)
                        .await
                        .map(|_| ())
                });
            }
            while let Some(res) = join.join_next().await {
                res.map_err(|e| CortexError::Database(format!("orphan cleanup join: {e}")))??;
            }
        }
        Ok(())
    }

    /// Resolve CallTargets only when the callee is unique after filters.
    ///
    /// Strategy (FalkorDB-friendly — no per-name cartesian join over all CALLS edges):
    /// 1. Page-load Function|Method (id, name, path, parent_type, is_prototype).
    /// 2. Prefer definitions over prototypes when collapsing name maps.
    /// 3. Page CALLS→CallTarget; resolve same-file → qualifier → import origin → neighborhood → unique free name.
    /// 4. Rewrite winners with UNWIND id-keyed MERGE batches.
    async fn resolve_call_targets_disambiguated(
        &self,
        repository_path: &str,
        branch: Option<&str>,
    ) -> Result<ResolveCallTargetsResult> {
        const PAGE: usize = 4000;
        const REWRITE_BATCH: usize = 500;

        let branch_filter = if branch.is_some() {
            " AND n.branch = $branch"
        } else {
            ""
        };
        let caller_branch = if branch.is_some() {
            " AND caller.branch = $branch"
        } else {
            ""
        };

        // --- load callees ---
        struct CalleeInfo {
            id: String,
            is_prototype: bool,
            is_impl_file: bool,
        }
        let mut callees: Vec<CalleeInfo> = Vec::new();
        let mut by_path_name: HashMap<(String, String), Vec<String>> = HashMap::new();
        let mut by_name: HashMap<String, Vec<String>> = HashMap::new();
        let mut ids_by_name_path: HashMap<String, Vec<(String, String)>> = HashMap::new();
        let mut parent_type_by_id: HashMap<String, String> = HashMap::new();
        // Resolve ids with C internal linkage (`is_static`) — restricted neighborhood.
        let mut static_ids: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut skip = 0usize;
        loop {
            // Function/Method/Macro: macros (#define / macro_rules!) are first-class
            // call targets when the name is unique (or same-file / neighborhood).
            let cypher = format!(
                "MATCH (n:CodeNode)
                 WHERE n.repository_path = $repo
                   AND (n:Function OR n:Method OR n:Macro){branch_filter}
                 RETURN n.id AS id, n.name AS name, n.path AS path,
                        coalesce(n.parent_type, '') AS parent_type,
                        coalesce(n.is_prototype, '') AS is_prototype,
                        coalesce(n.is_definition, '') AS is_definition,
                        coalesce(n.is_static, '') AS is_static,
                        coalesce(n.canonical_id, n.id) AS resolve_id
                 SKIP {skip} LIMIT {PAGE}"
            );
            let mut params = HashMap::new();
            params.insert(
                "repo".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            if let Some(br) = branch {
                params.insert("branch".to_string(), GraphParam::String(br.to_string()));
            }
            let rows = match self.query_with_param_map(&cypher, params).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!(error = %e, "resolve_call_targets: callee page failed");
                    break;
                }
            };
            let n = rows.len();
            for row in rows {
                let physical_id = row
                    .get("id")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                // Prefer definition id when prototype has canonical_id (resolve lands on def).
                let resolve_id = row
                    .get("resolve_id")
                    .and_then(|v| v.as_str())
                    .filter(|s| !s.is_empty())
                    .unwrap_or(physical_id.as_str())
                    .to_string();
                let name = row
                    .get("name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let path = row
                    .get("path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let parent_type = row
                    .get("parent_type")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let is_proto = row
                    .get("is_prototype")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    == "true";
                let is_def = row
                    .get("is_definition")
                    .and_then(|v| v.as_str())
                    .unwrap_or("")
                    == "true";
                let is_static =
                    row.get("is_static").and_then(|v| v.as_str()).unwrap_or("") == "true";
                if resolve_id.is_empty() || name.is_empty() {
                    continue;
                }
                let path_l = path.to_ascii_lowercase();
                let is_impl_file = path_l.ends_with(".c")
                    || path_l.ends_with(".cc")
                    || path_l.ends_with(".cpp")
                    || path_l.ends_with(".cxx")
                    || path_l.ends_with(".rs");
                // Only treat as prototype for preference when the resolve target is still the
                // prototype node (no canonical_id collapse to a definition).
                let effective_proto = is_proto && resolve_id == physical_id && !is_def;
                // Static / internal linkage: never repo-unique global name resolve.
                // Same-file always; neighborhood only for included *headers*
                // (`static inline` in .h) — never same-dir sibling .c TUs.
                let skip_for_global = effective_proto || is_static;
                if is_static {
                    static_ids.insert(resolve_id.clone());
                }
                if !skip_for_global {
                    by_path_name
                        .entry((path.clone(), name.clone()))
                        .or_default()
                        .push(resolve_id.clone());
                    by_name
                        .entry(name.clone())
                        .or_default()
                        .push(resolve_id.clone());
                    ids_by_name_path
                        .entry(name.clone())
                        .or_default()
                        .push((resolve_id.clone(), path.clone()));
                    if !parent_type.is_empty() {
                        parent_type_by_id.insert(resolve_id.clone(), parent_type.clone());
                    }
                } else {
                    // Prototypes: same-file path+name only.
                    // Statics: same-file + ids_by_name_path for include-header ladder only.
                    by_path_name
                        .entry((path.clone(), name.clone()))
                        .or_default()
                        .push(resolve_id.clone());
                    if is_static && !effective_proto {
                        ids_by_name_path
                            .entry(name.clone())
                            .or_default()
                            .push((resolve_id.clone(), path.clone()));
                    }
                }
                callees.push(CalleeInfo {
                    id: resolve_id,
                    is_prototype: effective_proto,
                    is_impl_file,
                });
            }
            if n < PAGE {
                break;
            }
            skip += n;
        }

        // id -> CalleeInfo for preference picks. Prefer non-prototype when the same
        // resolve_id appears from both a prototype row and a definition row.
        let mut info_by_id: HashMap<String, &CalleeInfo> = HashMap::new();
        for c in &callees {
            match info_by_id.get(&c.id) {
                Some(existing) if !existing.is_prototype => {}
                _ => {
                    info_by_id.insert(c.id.clone(), c);
                }
            }
        }

        let pick_preferred = |ids: &[String]| -> Option<String> {
            let mut uniq = ids.to_vec();
            uniq.sort();
            uniq.dedup();
            if uniq.len() == 1 {
                return uniq.pop();
            }
            // Prefer non-prototype, then impl-file definition
            let non_proto: Vec<_> = uniq
                .iter()
                .filter(|id| info_by_id.get(*id).map(|c| !c.is_prototype).unwrap_or(true))
                .cloned()
                .collect();
            if non_proto.len() == 1 {
                return Some(non_proto[0].clone());
            }
            let impls: Vec<_> = non_proto
                .iter()
                .filter(|id| info_by_id.get(*id).map(|c| c.is_impl_file).unwrap_or(false))
                .cloned()
                .collect();
            if impls.len() == 1 {
                return Some(impls[0].clone());
            }
            None
        };

        let multi_names: std::collections::HashSet<String> = by_name
            .iter()
            .filter_map(|(k, ids)| {
                if pick_preferred(ids).is_none() {
                    Some(k.clone())
                } else {
                    None
                }
            })
            .collect();
        let unique_path_name: HashMap<(String, String), String> = by_path_name
            .into_iter()
            .filter_map(|(k, ids)| pick_preferred(&ids).map(|id| (k, id)))
            .collect();

        // Include neighborhood: File IMPORTS → resolved file path (for locality resolve)
        let mut includes_of: HashMap<String, std::collections::HashSet<String>> = HashMap::new();
        skip = 0;
        loop {
            let cypher = format!(
                "MATCH (f:File)-[:IMPORTS]->(t)
                 WHERE f.repository_path = $repo{branch_filter_f}
                 RETURN f.path AS from_path,
                        coalesce(t.path, replace(t.id, 'file:', '')) AS to_path
                 SKIP {skip} LIMIT {PAGE}",
                branch_filter_f = if branch.is_some() {
                    " AND f.branch = $branch"
                } else {
                    ""
                },
                skip = skip,
                PAGE = PAGE,
            );
            let mut params = HashMap::new();
            params.insert(
                "repo".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            if let Some(br) = branch {
                params.insert("branch".to_string(), GraphParam::String(br.to_string()));
            }
            let rows = match self.query_with_param_map(&cypher, params).await {
                Ok(r) => r,
                Err(_) => break, // IMPORTS optional; skip neighborhood if query fails
            };
            let n = rows.len();
            for row in rows {
                let from_p = row
                    .get("from_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let to_p = row
                    .get("to_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                if from_p.is_empty() || to_p.is_empty() {
                    continue;
                }
                includes_of.entry(from_p).or_default().insert(to_p);
            }
            if n < PAGE {
                break;
            }
            skip += n;
        }

        // Reverse includes: header → sources that include it (expand neighborhood to impl TUs)
        let mut reverse_includes: HashMap<String, std::collections::HashSet<String>> =
            HashMap::new();
        for (from, tos) in &includes_of {
            for to in tos {
                reverse_includes
                    .entry(to.clone())
                    .or_default()
                    .insert(from.clone());
            }
        }

        // Transitive include closure (bounded) so a.c → a.h → b.h reaches TUs of b.h
        const INCLUDE_DEPTH: usize = 4;
        let path_match = |a: &str, b: &str| -> bool { a == b || a.ends_with(b) || b.ends_with(a) };
        let expand_closure = |start: &str| -> std::collections::HashSet<String> {
            let mut seen = std::collections::HashSet::new();
            let mut frontier = vec![start.to_string()];
            for _ in 0..INCLUDE_DEPTH {
                if frontier.is_empty() {
                    break;
                }
                let mut next = Vec::new();
                for f in frontier.drain(..) {
                    if !seen.insert(f.clone()) {
                        continue;
                    }
                    if let Some(tos) = includes_of.get(&f) {
                        for t in tos {
                            if !seen.contains(t) {
                                next.push(t.clone());
                            }
                        }
                    }
                    // Also match by ends_with key variants
                    for (from, tos) in &includes_of {
                        if path_match(from, &f) {
                            for t in tos {
                                if !seen.contains(t) {
                                    next.push(t.clone());
                                }
                            }
                        }
                    }
                }
                frontier = next;
            }
            seen
        };

        let path_is_c_header = |p: &str| -> bool {
            let l = p.to_ascii_lowercase();
            l.ends_with(".h")
                || l.ends_with(".hpp")
                || l.ends_with(".hh")
                || l.ends_with(".hxx")
                || l.ends_with(".inl")
        };
        // External-linkage neighborhood: same path + transitive includes + reverse
        // (impl TUs). Same-directory bare names are intentionally excluded.
        let path_in_neighborhood = |caller_path: &str, callee_path: &str| -> bool {
            if caller_path == callee_path || path_match(caller_path, callee_path) {
                return true;
            }
            let closure = expand_closure(caller_path);
            // Headers / files in transitive include set of caller
            if closure.iter().any(|p| path_match(p, callee_path)) {
                return true;
            }
            // TUs that include any header in that closure (impl files)
            for h in &closure {
                if let Some(impls) = reverse_includes.get(h)
                    && impls.iter().any(|p| path_match(p, callee_path))
                {
                    return true;
                }
                // reverse_includes keys may not match path strings exactly
                for (hk, impls) in &reverse_includes {
                    if path_match(hk, h) && impls.iter().any(|p| path_match(p, callee_path)) {
                        return true;
                    }
                }
            }
            // Same-directory heuristic is intentionally NOT used for free
            // functions: sibling `.c` files often share bare names (`init`,
            // `setup`) without any include relationship — inventing CALLS
            // there destroys graph truth. Include / reverse-include only.
            false
        };
        // Internal linkage: same path, or static/inline body on an *included header* only.
        // Never same-dir sibling .c or reverse-include peer TUs.
        let path_in_static_neighborhood = |caller_path: &str, callee_path: &str| -> bool {
            if caller_path == callee_path || path_match(caller_path, callee_path) {
                return true;
            }
            if !path_is_c_header(callee_path) {
                return false;
            }
            let closure = expand_closure(caller_path);
            closure.iter().any(|p| path_match(p, callee_path))
        };

        // --- page CALLS→CallTarget and decide rewrites ---
        #[derive(Clone)]
        struct Rewrite {
            caller: String,
            ct: String,
            callee: String,
            callee_name: String,
        }
        let mut rewrites: Vec<Rewrite> = Vec::new();
        let mut ambiguous = 0usize;
        let mut unresolved = 0usize;
        skip = 0;
        loop {
            // Embed SKIP/LIMIT literals — FalkorDB is more reliable than $params here.
            let cypher = format!(
                "MATCH (caller:CodeNode)-[old:CALLS]->(ct:CallTarget)
                 WHERE caller.repository_path = $repo{caller_branch}
                 RETURN caller.id AS caller_id, caller.path AS caller_path,
                        ct.id AS ct_id, coalesce(old.callee_name, ct.name) AS callee_name,
                        coalesce(old.callee_qualifier, '') AS callee_qualifier,
                        coalesce(old.callee_import, '') AS callee_import,
                        coalesce(old.callee_kind, '') AS callee_kind
                 SKIP {skip} LIMIT {PAGE}"
            );
            let mut params = HashMap::new();
            params.insert(
                "repo".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            if let Some(br) = branch {
                params.insert("branch".to_string(), GraphParam::String(br.to_string()));
            }
            let rows = match self.query_with_param_map(&cypher, params).await {
                Ok(r) => r,
                Err(e) => {
                    tracing::warn!(error = %e, "resolve_call_targets: edge page failed");
                    break;
                }
            };
            let n = rows.len();
            for row in rows {
                let caller = row
                    .get("caller_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let caller_path = row
                    .get("caller_path")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let ct = row
                    .get("ct_id")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let callee_name = row
                    .get("callee_name")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let callee_qualifier = row
                    .get("callee_qualifier")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let mut callee_import = row
                    .get("callee_import")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                let callee_kind = row
                    .get("callee_kind")
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string();
                if caller.is_empty() || ct.is_empty() || callee_name.is_empty() {
                    unresolved += 1;
                    continue;
                }
                if callee_import.is_empty() {
                    let imported = includes_of
                        .get(&caller_path)
                        .into_iter()
                        .flatten()
                        .chain(
                            includes_of
                                .iter()
                                .filter(|(from, _)| call_resolve::path_match(from, &caller_path))
                                .flat_map(|(_, tos)| tos.iter()),
                        )
                        .map(String::as_str);
                    callee_import =
                        call_resolve::infer_import_from_module_ids(&callee_name, imported);
                }
                // Same-file unique bare names can skip decide_call_target. Qualified
                // calls (`Type::new`) must not be stolen by a unique same-file `new`.
                let decision = if callee_qualifier.is_empty()
                    && let Some(id) =
                        unique_path_name.get(&(caller_path.clone(), callee_name.clone()))
                {
                    call_resolve::ResolveDecision::Resolved(id.clone())
                } else {
                    let named: Vec<CalleeCandidate> = ids_by_name_path
                        .get(&callee_name)
                        .map(|pairs| {
                            pairs
                                .iter()
                                .map(|(id, path)| CalleeCandidate {
                                    id: id.clone(),
                                    path: path.clone(),
                                    parent_type: parent_type_by_id
                                        .get(id)
                                        .cloned()
                                        .unwrap_or_default(),
                                })
                                .collect()
                        })
                        .unwrap_or_default();
                    call_resolve::decide_call_target(
                        &CallSite {
                            caller_path: &caller_path,
                            callee_name: &callee_name,
                            callee_qualifier: &callee_qualifier,
                            callee_import: &callee_import,
                            callee_kind: &callee_kind,
                        },
                        &named,
                        |cand| {
                            if static_ids.contains(&cand.id) {
                                path_in_static_neighborhood(&caller_path, &cand.path)
                            } else {
                                path_in_neighborhood(&caller_path, &cand.path)
                            }
                        },
                        pick_preferred,
                    )
                };
                match decision {
                    call_resolve::ResolveDecision::Resolved(callee) => rewrites.push(Rewrite {
                        caller,
                        ct,
                        callee,
                        callee_name,
                    }),
                    call_resolve::ResolveDecision::Ambiguous => ambiguous += 1,
                    call_resolve::ResolveDecision::Unresolved
                        if multi_names.contains(&callee_name) =>
                    {
                        ambiguous += 1;
                    }
                    call_resolve::ResolveDecision::Unresolved => unresolved += 1,
                }
            }
            if n < PAGE {
                break;
            }
            skip += n;
        }

        // --- apply rewrites in small id-keyed batches ---
        let mut resolved = 0usize;
        for chunk in rewrites.chunks(REWRITE_BATCH) {
            let items: Vec<GraphParam> = chunk
                .iter()
                .map(|rw| {
                    let mut item = HashMap::new();
                    item.insert("caller".to_string(), GraphParam::String(rw.caller.clone()));
                    item.insert("ct".to_string(), GraphParam::String(rw.ct.clone()));
                    item.insert("callee".to_string(), GraphParam::String(rw.callee.clone()));
                    item.insert(
                        "callee_name".to_string(),
                        GraphParam::String(rw.callee_name.clone()),
                    );
                    GraphParam::Map(item)
                })
                .collect();
            let mut params = HashMap::new();
            params.insert("batch".to_string(), GraphParam::List(items));
            let cypher = "UNWIND $batch AS item
                 MATCH (caller:CodeNode {id: item.caller})-[old:CALLS]->(ct:CallTarget {id: item.ct})
                 MATCH (callee:CodeNode {id: item.callee})
                 MERGE (caller)-[r:CALLS]->(callee)
                 SET r.kind = 'Calls',
                     r.properties = old.properties,
                     r.callee_name = coalesce(old.callee_name, item.callee_name),
                     r.callee_qualifier = coalesce(old.callee_qualifier, '')
                 DELETE old
                 RETURN count(*) AS resolved";
            match self.query_with_param_map(cypher, params).await {
                Ok(rows) => resolved += self.sum_named_count(rows, "resolved")?,
                Err(e) => {
                    tracing::warn!(
                        error = %e,
                        batch = chunk.len(),
                        "resolve_call_targets: rewrite batch failed"
                    );
                }
            }
        }

        // Authoritative residual after rewrites.
        let mut classify_params = vec![("repo", repository_path.to_string())];
        if let Some(br) = branch {
            classify_params.push(("branch", br.to_string()));
        }
        let classify = format!(
            "MATCH (caller:CodeNode)-[:CALLS]->(ct:CallTarget)
             WHERE caller.repository_path = $repo{caller_branch}
             RETURN count(*) AS unresolved"
        );
        let residual = match self.query_with_params(&classify, classify_params).await {
            Ok(rows) => self.sum_named_count(rows, "unresolved")?,
            Err(_) => unresolved + ambiguous,
        };

        Ok(ResolveCallTargetsResult {
            resolved,
            ambiguous,
            unresolved: residual,
        })
    }

    async fn query_with_param_map(
        &self,
        cypher: &str,
        params: HashMap<String, GraphParam>,
    ) -> Result<Vec<Value>> {
        let clients = falkordb_clients(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without clients".to_string())
        })?;
        clients[0].raw_query_with_params(cypher, Some(params)).await
    }

    fn sum_named_count(&self, rows: Vec<Value>, field: &str) -> Result<usize> {
        let mut total = 0usize;
        for row in rows {
            if let Some(count) = row.get(field).and_then(|v| v.as_u64()) {
                total += count as usize;
            } else if let Some(count) = row.get(field).and_then(|v| v.as_i64()) {
                total += count.max(0) as usize;
            }
        }
        Ok(total)
    }

    /// Chunk size for parallel orphan CallTarget cleanup.
    pub const RESOLVE_CALL_TARGETS_CHUNK: usize = 256;

    async fn query_with_param_map_on_shard(
        &self,
        cypher: &str,
        params: HashMap<String, GraphParam>,
        pool_shard: usize,
    ) -> Result<Vec<Value>> {
        let clients = falkordb_clients(self.driver.as_ref()).ok_or_else(|| {
            CortexError::Database("internal: falkordb driver without clients".to_string())
        })?;
        let client = &clients[pool_shard % clients.len().max(1)];
        client.raw_query_with_params(cypher, Some(params)).await
    }

    /// Resolve TYPE_REFERENCE placeholders to concrete type nodes.
    ///
    /// Uniqueness gate (never fan-out): same-file unique name, else repo-unique name only.
    pub async fn resolve_type_references(
        &self,
        repository_path: &str,
        branch: Option<&str>,
    ) -> Result<usize> {
        let branch_filter = if branch.is_some() {
            " AND target.branch = $branch AND source.branch = $branch"
        } else {
            ""
        };

        // Prefer same-file unique type; otherwise only resolve when exactly one target name exists.
        let cypher = format!(
            "MATCH (source:CodeNode)-[old:TYPE_REFERENCE]->(ct:CallTarget)
             WHERE source.repository_path = $repo
             WITH source, old, coalesce(old.symbol_name, ct.name) AS symbol_name
             MATCH (target:CodeNode {{name: symbol_name}})
             WHERE target.repository_path = $repo
               AND target.kind IN ['Class', 'Struct', 'Trait', 'Interface', 'Enum', 'TypeAlias']
               {branch_filter}
             WITH source, old, symbol_name, collect(target) AS targets
             WITH source, old, symbol_name, targets,
                  [t IN targets WHERE t.path = source.path] AS same_file
             WITH source, old, symbol_name,
                  CASE
                    WHEN size(same_file) = 1 THEN same_file[0]
                    WHEN size(targets) = 1 THEN targets[0]
                    ELSE null
                  END AS target
             WHERE target IS NOT NULL
             MERGE (source)-[r:TYPE_REFERENCE]->(target)
             SET r.kind = 'TypeReference', r.properties = old.properties, r.symbol_name = symbol_name
             DELETE old
             RETURN count(r) AS resolved"
        );

        let mut params = vec![("repo", repository_path.to_string())];
        if let Some(br) = branch {
            params.push(("branch", br.to_string()));
        }
        let rows = self.query_with_params(&cypher, params).await?;

        let mut resolved = 0usize;
        for row in rows {
            if let Some(count) = row.get("resolved").and_then(|v| v.as_u64()) {
                resolved += count as usize;
            }
        }
        Ok(resolved)
    }

    /// Resolve FIELD_ACCESS placeholders to concrete field-like nodes.
    /// Same uniqueness gate as type references (same-file unique, else repo-unique).
    pub async fn resolve_field_accesses(
        &self,
        repository_path: &str,
        branch: Option<&str>,
    ) -> Result<usize> {
        let branch_filter = if branch.is_some() {
            " AND target.branch = $branch AND source.branch = $branch"
        } else {
            ""
        };

        let cypher = format!(
            "MATCH (source:CodeNode)-[old:FIELD_ACCESS]->(ct:CallTarget)
             WHERE source.repository_path = $repo
             WITH source, old, coalesce(old.symbol_name, ct.name) AS symbol_name
             MATCH (target:CodeNode {{name: symbol_name}})
             WHERE target.repository_path = $repo
               AND target.kind IN ['Field', 'Property', 'Variable', 'Constant', 'Parameter', 'EnumVariant']
               {branch_filter}
             WITH source, old, symbol_name, collect(target) AS targets
             WITH source, old, symbol_name, targets,
                  [t IN targets WHERE t.path = source.path] AS same_file
             WITH source, old, symbol_name,
                  CASE
                    WHEN size(same_file) = 1 THEN same_file[0]
                    WHEN size(targets) = 1 THEN targets[0]
                    ELSE null
                  END AS target
             WHERE target IS NOT NULL
             MERGE (source)-[r:FIELD_ACCESS]->(target)
             SET r.kind = 'FieldAccess', r.properties = old.properties, r.symbol_name = symbol_name
             DELETE old
             RETURN count(r) AS resolved"
        );

        let mut params = vec![("repo", repository_path.to_string())];
        if let Some(br) = branch {
            params.push(("branch", br.to_string()));
        }
        let rows = self.query_with_params(&cypher, params).await?;

        let mut resolved = 0usize;
        for row in rows {
            if let Some(count) = row.get("resolved").and_then(|v| v.as_u64()) {
                resolved += count as usize;
            }
        }
        Ok(resolved)
    }

    /// Resolve INHERITS / IMPLEMENTS edges that still point at CallTarget placeholders
    /// when the parent type name is unique (or same-file unique) in the repo.
    ///
    /// For **IMPLEMENTS**, supports dual-end rewrite (Rust remote `impl Trait for Type`
    /// often has CallTarget on both ends) using `implemented_type` / `implements_trait` props.
    pub async fn resolve_inherit_implements(
        &self,
        repository_path: &str,
        branch: Option<&str>,
    ) -> Result<usize> {
        let branch_filter = if branch.is_some() {
            " AND target.branch = $branch AND child.branch = $branch"
        } else {
            ""
        };
        let mut total = 0usize;

        // INHERITS: rewrite TO CallTarget only (child usually real Class/Struct)
        {
            let cypher = format!(
                "MATCH (child:CodeNode)-[old:INHERITS]->(ct:CallTarget)
                 WHERE child.repository_path = $repo
                 WITH child, old, coalesce(old.symbol_name, ct.name) AS symbol_name
                 MATCH (target:CodeNode {{name: symbol_name}})
                 WHERE target.repository_path = $repo
                   AND target.kind IN ['Class', 'Struct', 'Trait', 'Interface', 'Enum', 'TypeAlias']
                   {branch_filter}
                 WITH child, old, collect(target) AS targets
                 WITH child, old, targets,
                      [t IN targets WHERE t.path = child.path] AS same_file
                 WITH child, old,
                      CASE
                        WHEN size(same_file) = 1 THEN same_file[0]
                        WHEN size(targets) = 1 THEN targets[0]
                        ELSE null
                      END AS target
                 WHERE target IS NOT NULL
                 MERGE (child)-[r:INHERITS]->(target)
                 SET r.kind = old.kind, r.properties = old.properties
                 DELETE old
                 RETURN count(r) AS resolved"
            );
            total += self
                .run_count_query(&cypher, repository_path, branch, "resolve_inherits")
                .await;
        }

        // IMPLEMENTS: dual-end — either endpoint may be CallTarget (Rust multi-file trait impls).
        // Props: implemented_type (from), implements_trait (to).
        {
            let br_from = if branch.is_some() {
                " AND from_n.branch = $branch"
            } else {
                ""
            };
            let br_to = if branch.is_some() {
                " AND to_n.branch = $branch"
            } else {
                ""
            };
            // Pass 1: rewrite TO when target is CallTarget (from may be real or CallTarget)
            let cypher_to = format!(
                "MATCH (src)-[old:IMPLEMENTS]->(ct:CallTarget)
                 WHERE coalesce(src.repository_path, '') = $repo OR src:CallTarget
                 WITH src, old, ct,
                      coalesce(old.implements_trait, old.symbol_name, ct.name) AS trait_name
                 MATCH (to_n:CodeNode {{name: trait_name}})
                 WHERE to_n.repository_path = $repo
                   AND to_n.kind IN ['Trait', 'Interface']
                   {br_to}
                 WITH src, old, collect(to_n) AS targets
                 WITH src, old,
                      CASE WHEN size(targets) = 1 THEN targets[0] ELSE null END AS target
                 WHERE target IS NOT NULL
                 MERGE (src)-[r:IMPLEMENTS]->(target)
                 SET r.kind = 'Implements',
                     r.properties = old.properties,
                     r.implements_trait = coalesce(old.implements_trait, target.name),
                     r.implemented_type = coalesce(old.implemented_type, src.name)
                 DELETE old
                 RETURN count(r) AS resolved"
            );
            total += self
                .run_count_query(&cypher_to, repository_path, branch, "resolve_implements_to")
                .await;

            // Pass 2: rewrite FROM when source is CallTarget (to should be real Trait now)
            let cypher_from = format!(
                "MATCH (ct:CallTarget)-[old:IMPLEMENTS]->(dst)
                 WHERE (dst:Trait OR dst:Interface OR dst:CodeNode)
                   AND (coalesce(dst.repository_path, '') = $repo OR dst:CallTarget)
                 WITH ct, old, dst,
                      coalesce(old.implemented_type, ct.name) AS type_name
                 MATCH (from_n:CodeNode {{name: type_name}})
                 WHERE from_n.repository_path = $repo
                   AND from_n.kind IN ['Class', 'Struct', 'Enum', 'TypeAlias']
                   {br_from}
                 WITH old, dst, collect(from_n) AS sources
                 WITH old, dst,
                      CASE WHEN size(sources) = 1 THEN sources[0] ELSE null END AS source
                 WHERE source IS NOT NULL
                 MERGE (source)-[r:IMPLEMENTS]->(dst)
                 SET r.kind = 'Implements',
                     r.properties = old.properties,
                     r.implemented_type = coalesce(old.implemented_type, source.name),
                     r.implements_trait = coalesce(old.implements_trait, dst.name)
                 DELETE old
                 RETURN count(r) AS resolved"
            );
            total += self
                .run_count_query(
                    &cypher_from,
                    repository_path,
                    branch,
                    "resolve_implements_from",
                )
                .await;
        }
        Ok(total)
    }

    async fn run_count_query(
        &self,
        cypher: &str,
        repository_path: &str,
        branch: Option<&str>,
        phase: &str,
    ) -> usize {
        let mut params = vec![("repo", repository_path.to_string())];
        if let Some(br) = branch {
            params.push(("branch", br.to_string()));
        }
        match self.query_with_params(cypher, params).await {
            Ok(rows) => {
                let mut total = 0usize;
                for row in rows {
                    if let Some(count) = row.get("resolved").and_then(|v| v.as_u64()) {
                        total += count as usize;
                    }
                }
                total
            }
            Err(e) => {
                tracing::warn!(error = %e, phase, "resolve_inherit_implements phase failed");
                0
            }
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum PlaceholderKind {
    CallTarget,
    Module,
}

impl PlaceholderKind {
    fn extra_label(self) -> &'static str {
        match self {
            Self::CallTarget => "CallTarget",
            Self::Module => "Module",
        }
    }

    fn kind_prop(self) -> &'static str {
        self.extra_label()
    }
}

/// Parameterized MERGE for CallTarget/Module placeholders (repo/branch stamp).
fn labeled_placeholder_upsert_cypher(kind: PlaceholderKind) -> String {
    let label = kind.extra_label();
    let kind_prop = kind.kind_prop();
    format!(
        "UNWIND $batch AS item
             MERGE (n:CodeNode:{label} {{id: item.id}})
             SET n.kind = '{kind_prop}', n.name = item.name,
                 n.repository_path = CASE WHEN item.repository_path = '' THEN n.repository_path ELSE item.repository_path END,
                 n.branch = CASE WHEN item.branch = '' THEN n.branch ELSE item.branch END"
    )
}

async fn bulk_upsert_placeholders_unwind(
    client: &FalkorDbClient,
    targets: &[(String, String)],
    repository_path: &str,
    branch: &str,
    kind: PlaceholderKind,
) -> Result<()> {
    let batch = targets
        .iter()
        .map(|(id, name)| {
            let mut item = HashMap::new();
            item.insert("id".to_string(), GraphParam::String(id.clone()));
            item.insert("name".to_string(), GraphParam::String(name.clone()));
            item.insert(
                "repository_path".to_string(),
                GraphParam::String(repository_path.to_string()),
            );
            item.insert("branch".to_string(), GraphParam::String(branch.to_string()));
            GraphParam::Map(item)
        })
        .collect::<Vec<_>>();
    let mut params = HashMap::new();
    params.insert("batch".to_string(), GraphParam::List(batch));
    client
        .execute_with_raw_params(&labeled_placeholder_upsert_cypher(kind), params)
        .await
}

/// Promote allowlisted quality props from `node.properties` into bulk UNWIND maps.
fn insert_quality_props(item: &mut HashMap<String, GraphParam>, node: &CodeNode) {
    const KEYS: &[&str] = &[
        "is_test",
        "parent_type",
        "signature",
        "is_async",
        "is_method",
        "is_prototype",
        "is_definition",
        "annotations",
        "mod_file",
        "canonical_id",
        "is_virtual",
        "is_pure_virtual",
        "is_override",
        "is_final",
        "clang_usr",
        "parse_backend",
        "is_static",
        "linkage",
        "parse_has_error",
        "domain",
        "operation",
    ];
    for key in KEYS {
        let mut val = node.properties.get(*key).cloned().unwrap_or_default();
        if *key == "signature" && val.len() > 512 {
            val = val.chars().take(512).collect();
        }
        item.insert((*key).to_string(), GraphParam::String(val));
    }
}

fn build_node_batch_param(nodes: &[&CodeNode]) -> GraphParam {
    let items = nodes
        .iter()
        .map(|node| {
            let cyclomatic = node
                .properties
                .get("cyclomatic_complexity")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0);
            let branch = node.properties.get("branch").cloned().unwrap_or_default();
            let repository_path = node
                .properties
                .get("repository_path")
                .cloned()
                .unwrap_or_default();
            let qualified_name = node
                .properties
                .get("qualified_name")
                .cloned()
                .unwrap_or_default();
            let visibility = node
                .properties
                .get("visibility")
                .cloned()
                .unwrap_or_default();

            let mut item = HashMap::new();
            item.insert("id".to_string(), GraphParam::String(node.id.clone()));
            item.insert(
                "kind".to_string(),
                // PascalCase label string — must match cypher_label() / bulk filters
                GraphParam::String(node.kind.cypher_label().to_string()),
            );
            item.insert("name".to_string(), GraphParam::String(node.name.clone()));
            item.insert(
                "path".to_string(),
                GraphParam::String(node.path.clone().unwrap_or_default()),
            );
            item.insert(
                "line_number".to_string(),
                GraphParam::Int(node.line_number.unwrap_or_default() as i64),
            );
            item.insert(
                "lang".to_string(),
                GraphParam::String(
                    node.lang
                        .map(|l| l.as_str().to_string())
                        .unwrap_or_default(),
                ),
            );
            item.insert(
                "source".to_string(),
                GraphParam::String(node.source.clone().unwrap_or_default()),
            );
            item.insert(
                "docstring".to_string(),
                GraphParam::String(node.docstring.clone().unwrap_or_default()),
            );
            item.insert(
                "cyclomatic_complexity".to_string(),
                GraphParam::Int(cyclomatic),
            );
            item.insert(
                "properties".to_string(),
                GraphParam::String(serde_json::to_string(&node.properties).unwrap_or_default()),
            );
            item.insert(
                "qualified_name".to_string(),
                GraphParam::String(qualified_name),
            );
            item.insert("visibility".to_string(), GraphParam::String(visibility));
            item.insert("branch".to_string(), GraphParam::String(branch));
            item.insert(
                "repository_path".to_string(),
                GraphParam::String(repository_path),
            );
            insert_quality_props(&mut item, node);
            GraphParam::Map(item)
        })
        .collect();
    GraphParam::List(items)
}

fn build_falkordb_node_batch_param_slim(nodes: &[&CodeNode]) -> GraphParam {
    let items = nodes
        .iter()
        .map(|node| {
            let cyclomatic = node
                .properties
                .get("cyclomatic_complexity")
                .and_then(|v| v.parse::<i64>().ok())
                .unwrap_or(0);
            let branch = node.properties.get("branch").cloned().unwrap_or_default();
            let repository_path = node
                .properties
                .get("repository_path")
                .cloned()
                .unwrap_or_default();
            let qualified_name = node
                .properties
                .get("qualified_name")
                .cloned()
                .unwrap_or_default();
            let visibility = node
                .properties
                .get("visibility")
                .cloned()
                .unwrap_or_default();

            let mut item = HashMap::new();
            item.insert("id".to_string(), GraphParam::String(node.id.clone()));
            item.insert(
                "kind".to_string(),
                GraphParam::String(node.kind.cypher_label().to_string()),
            );
            item.insert("name".to_string(), GraphParam::String(node.name.clone()));
            item.insert(
                "path".to_string(),
                GraphParam::String(node.path.clone().unwrap_or_default()),
            );
            item.insert(
                "line_number".to_string(),
                GraphParam::Int(node.line_number.unwrap_or_default() as i64),
            );
            item.insert(
                "lang".to_string(),
                GraphParam::String(
                    node.lang
                        .map(|l| l.as_str().to_string())
                        .unwrap_or_default(),
                ),
            );
            item.insert(
                "cyclomatic_complexity".to_string(),
                GraphParam::Int(cyclomatic),
            );
            item.insert(
                "qualified_name".to_string(),
                GraphParam::String(qualified_name),
            );
            item.insert("visibility".to_string(), GraphParam::String(visibility));
            item.insert("branch".to_string(), GraphParam::String(branch));
            item.insert(
                "repository_path".to_string(),
                GraphParam::String(repository_path),
            );
            insert_quality_props(&mut item, node);
            GraphParam::Map(item)
        })
        .collect();
    GraphParam::List(items)
}

fn build_edge_batch_param(edges: &[&CodeEdge]) -> GraphParam {
    let items = edges
        .iter()
        .map(|edge| {
            let mut item = HashMap::new();
            item.insert("from".to_string(), GraphParam::String(edge.from.clone()));
            item.insert("to".to_string(), GraphParam::String(edge.to.clone()));
            item.insert(
                "rel".to_string(),
                GraphParam::String(edge.kind.cypher_rel_type().to_string()),
            );
            item.insert(
                "kind".to_string(),
                GraphParam::String(format!("{:?}", edge.kind)),
            );
            item.insert(
                "properties".to_string(),
                GraphParam::String(serde_json::to_string(&edge.properties).unwrap_or_default()),
            );
            item.insert(
                "callee_name".to_string(),
                GraphParam::String(
                    edge.properties
                        .get("callee_name")
                        .cloned()
                        .unwrap_or_default(),
                ),
            );
            item.insert(
                "symbol_name".to_string(),
                GraphParam::String(
                    edge.properties
                        .get("symbol_name")
                        .cloned()
                        .unwrap_or_default(),
                ),
            );
            item.insert(
                "callee_qualifier".to_string(),
                GraphParam::String(
                    edge.properties
                        .get("callee_qualifier")
                        .cloned()
                        .unwrap_or_default(),
                ),
            );
            item.insert(
                "callee_import".to_string(),
                GraphParam::String(
                    edge.properties
                        .get("callee_import")
                        .cloned()
                        .unwrap_or_default(),
                ),
            );
            item.insert(
                "callee_kind".to_string(),
                GraphParam::String(
                    edge.properties
                        .get("callee_kind")
                        .cloned()
                        .unwrap_or_default(),
                ),
            );
            GraphParam::Map(item)
        })
        .collect();
    GraphParam::List(items)
}

#[cfg(test)]
mod falkordb_batch_tests {
    use super::*;
    use cortex_core::{CodeNode, EntityKind};

    #[test]
    fn slim_node_batch_includes_quality_props() {
        let node = CodeNode {
            id: "n1".to_string(),
            kind: EntityKind::Function,
            name: "it_works".to_string(),
            path: Some("lib.rs".to_string()),
            line_number: Some(1),
            lang: None,
            source: None,
            docstring: None,
            properties: HashMap::from([
                ("is_test".to_string(), "true".to_string()),
                ("parent_type".to_string(), "Widget".to_string()),
                ("signature".to_string(), "fn it_works()".to_string()),
            ]),
        };
        let batch = build_falkordb_node_batch_param_slim(&[&node]);
        let GraphParam::List(items) = batch else {
            panic!("expected list");
        };
        let GraphParam::Map(item) = &items[0] else {
            panic!("expected map");
        };
        match item.get("is_test") {
            Some(GraphParam::String(s)) => assert_eq!(s, "true"),
            _ => panic!("is_test missing from slim batch"),
        }
        match item.get("parent_type") {
            Some(GraphParam::String(s)) => assert_eq!(s, "Widget"),
            _ => panic!("parent_type missing"),
        }
        assert!(FALKORDB_NODE_UNWIND_SLIM.contains("n.is_test = item.is_test"));
    }

    #[test]
    fn slim_node_batch_smaller_than_full_with_large_source() {
        let node = CodeNode {
            id: "n1".to_string(),
            kind: EntityKind::Function,
            name: "foo".to_string(),
            path: Some("a.rs".to_string()),
            line_number: Some(1),
            lang: None,
            source: Some("x".repeat(4096)),
            docstring: Some("d".repeat(1024)),
            properties: HashMap::from([
                ("branch".to_string(), "main".to_string()),
                ("repository_path".to_string(), "/repo".to_string()),
            ]),
        };
        let refs = [&node];
        let full =
            crate::falkordb_params::query_param_to_cypher_literal(&build_node_batch_param(&refs));
        let slim = crate::falkordb_params::query_param_to_cypher_literal(
            &build_falkordb_node_batch_param_slim(&refs),
        );
        assert!(
            slim.len() < full.len() / 2,
            "slim={} full={}",
            slim.len(),
            full.len()
        );
        assert!(!slim.contains("xxxx"));
    }

    #[test]
    fn module_placeholder_cypher_stamps_repo_and_branch_like_call_targets() {
        let module = labeled_placeholder_upsert_cypher(PlaceholderKind::Module);
        let call_target = labeled_placeholder_upsert_cypher(PlaceholderKind::CallTarget);
        assert!(module.contains(":Module"));
        assert!(module.contains("n.kind = 'Module'"));
        assert!(module.contains("item.repository_path"));
        assert!(module.contains("item.branch"));
        assert!(
            module.contains(
                "n.repository_path = CASE WHEN item.repository_path = '' THEN n.repository_path ELSE item.repository_path END"
            ),
            "Module stamp must match CallTarget CASE: {module}"
        );
        assert!(call_target.contains(":CallTarget"));
        let module_stamp = module.split("SET n.kind").nth(1).expect("SET n.kind");
        let ct_stamp = call_target.split("SET n.kind").nth(1).expect("SET n.kind");
        assert_eq!(
            module_stamp.replace("Module", "CallTarget"),
            ct_stamp,
            "Module and CallTarget repo/branch SET clauses must match"
        );
    }
}

#[cfg(test)]
mod resolve_chunk_tests {
    use super::GraphClient;

    #[test]
    fn resolve_chunk_splits_at_boundary() {
        let chunk = GraphClient::RESOLVE_CALL_TARGETS_CHUNK;
        let ids: Vec<String> = (0..chunk + 44).map(|i| format!("ct_{i}")).collect();
        let chunks: Vec<_> = ids.chunks(chunk).collect();
        assert_eq!(chunks.len(), 2);
        assert_eq!(chunks[0].len(), chunk);
        assert_eq!(chunks[1].len(), 44);
    }
}
