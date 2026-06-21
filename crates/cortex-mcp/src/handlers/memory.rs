//! Memory tools: save_observation, get_session_context, search_memory.
//! Extracted to reduce handler.rs god object size.
//!
//! Includes supporting ObservationRecord and conversion helpers (used also by legacy migration).

use crate::contracts::{
    EnvelopeBuilder, WARNING_EMBEDDER_TIMEOUT, WARNING_FALLBACK_TO_LEXICAL,
    WARNING_VECTOR_STORE_UNAVAILABLE,
};
use crate::handler::{cosine_similarity, default_repo_path, now_millis, simple_lexical_score};
use crate::memory::{Classification, MemoryStore, Observation, Severity as MemorySeverity};
use crate::requests::{SaveObservationReq, SearchMemoryReq, SessionContextReq};
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::time::Instant;

#[derive(Debug, Clone, Serialize, Deserialize, schemars::JsonSchema)]
pub(crate) struct ObservationRecord {
    pub observation_id: String,
    pub repo_id: String,
    pub session_id: String,
    pub created_at: u128,
    pub created_by: String,
    pub text: String,
    pub symbol_refs: Vec<String>,
    pub confidence: f64,
    pub stale: bool,
    pub classification: String,
    pub severity: String,
    pub tags: Vec<String>,
    pub source_revision: String,
    #[serde(default)]
    pub embedding: Option<Vec<f32>>,
}

pub(crate) fn observation_from_record(rec: &ObservationRecord) -> Observation {
    Observation {
        observation_id: rec.observation_id.clone(),
        repo_id: rec.repo_id.clone(),
        session_id: rec.session_id.clone(),
        created_at: rec.created_at as i64,
        last_accessed: rec.created_at as i64,
        access_count: 0,
        created_by: rec.created_by.clone(),
        text: rec.text.clone(),
        symbol_refs: rec.symbol_refs.clone(),
        confidence: rec.confidence,
        importance: 1.0,
        stale: rec.stale,
        classification: rec
            .classification
            .parse()
            .unwrap_or(Classification::Internal),
        severity: rec.severity.parse().unwrap_or(MemorySeverity::Info),
        tags: rec.tags.clone(),
        source_revision: rec.source_revision.clone(),
        linked_to: Vec::new(),
        source_file: None,
    }
}

pub(crate) fn record_from_observation(obs: &Observation) -> ObservationRecord {
    ObservationRecord {
        observation_id: obs.observation_id.clone(),
        repo_id: obs.repo_id.clone(),
        session_id: obs.session_id.clone(),
        created_at: obs.created_at.max(0) as u128,
        created_by: obs.created_by.clone(),
        text: obs.text.clone(),
        symbol_refs: obs.symbol_refs.clone(),
        confidence: obs.confidence,
        stale: obs.stale,
        classification: obs.classification.to_string(),
        severity: obs.severity.to_string(),
        tags: obs.tags.clone(),
        source_revision: obs.source_revision.clone(),
        embedding: None,
    }
}

fn audit_log_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("CORTEX_MEMORY_AUDIT_PATH") {
        return std::path::PathBuf::from(p);
    }
    cortex_core::CortexConfig::config_path()
        .parent()
        .map(|p| p.join("memory-audit.log"))
        .unwrap_or_else(|| std::path::PathBuf::from(".cortex-memory-audit.log"))
}

pub(crate) fn append_audit_event(action: &str, target_id: &str) -> anyhow::Result<()> {
    let path = audit_log_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let line = serde_json::json!({
        "actor": "mcp",
        "action": action,
        "timestamp_ms": now_millis(),
        "target_id": target_id
    })
    .to_string();
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)?;
    writeln!(f, "{line}")?;
    Ok(())
}

pub(crate) fn warning_with_reason(code: &str, reason: &str) -> String {
    format!("{code}:{reason}")
}

pub(crate) async fn save_observation(
    h: &crate::handler::CortexHandler,
    req: SaveObservationReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    if !h.tool_enabled("mcp.memory.write.enabled", true) {
        return Ok(EnvelopeBuilder::new(started).error(
            "UNAVAILABLE",
            "save_observation is disabled by feature flag",
            None,
        ));
    }
    let repo_path = req.repo_path.clone().unwrap_or_else(default_repo_path);
    if req.text.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "text must not be empty",
            None,
        ));
    }
    if req.text.len() > 8 * 1024 {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "text too large; max 8KB",
            None,
        ));
    }
    if crate::handler::looks_sensitive(req.text.as_str()) {
        return Ok(EnvelopeBuilder::new(started).error(
            "SENSITIVE_CONTENT_DETECTED",
            "observation appears to contain sensitive content",
            None,
        ));
    }
    let store = h.memory_store().await?;
    let session_id = req
        .session_id
        .unwrap_or_else(|| "default-session".to_string());
    if store
        .is_rate_limited(session_id.as_str())
        .map_err(|e| McpError::internal_error(e.to_string(), None))?
    {
        return Ok(EnvelopeBuilder::new(started).error(
            "RATE_LIMITED",
            "too many writes in short period",
            None,
        ));
    }
    let linked_symbols = req.symbol_refs.clone().unwrap_or_default();
    let mut warnings = Vec::new();
    let embedding = if h.tool_enabled("mcp.vector.write.enabled", true) {
        match h.vector_service().await {
            Ok(service) => match service.embed_query(req.text.as_str()).await {
                Ok(embedding) => {
                    crate::metrics::global_metrics().record_embeddings_generated(1);
                    Some(embedding)
                }
                Err(err) => {
                    crate::metrics::global_metrics().record_vector_fallback();
                    warnings.push(warning_with_reason(WARNING_EMBEDDER_TIMEOUT, &err));
                    None
                }
            },
            Err(err) => {
                crate::metrics::global_metrics().record_vector_fallback();
                warnings.push(warning_with_reason(
                    WARNING_VECTOR_STORE_UNAVAILABLE,
                    &err.to_string(),
                ));
                None
            }
        }
    } else {
        warnings.push("vector_write_disabled".to_string());
        None
    };
    let obs_id = format!("obs-{}", now_millis());
    let rec = ObservationRecord {
        observation_id: obs_id.clone(),
        repo_id: repo_path.clone(),
        session_id,
        created_at: now_millis(),
        created_by: "mcp".to_string(),
        text: req.text,
        symbol_refs: linked_symbols.clone(),
        confidence: req.confidence.unwrap_or(0.8).clamp(0.0, 1.0),
        stale: false,
        classification: req.classification.unwrap_or_else(|| "internal".to_string()),
        severity: req.severity.unwrap_or_else(|| "info".to_string()),
        tags: req.tags.unwrap_or_default(),
        source_revision: "unknown".to_string(),
        embedding,
    };
    store
        .save(&observation_from_record(&rec))
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    append_audit_event("save_observation", obs_id.as_str())
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let mut b = EnvelopeBuilder::new(started);
    for w in warnings {
        b = b.warning(w);
    }
    Ok(b.success(json!({
        "observation_id": obs_id,
        "linked_symbols": linked_symbols.len(),
        "stale": false
    })))
}

pub(crate) async fn get_session_context(
    h: &crate::handler::CortexHandler,
    req: SessionContextReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    if !h.tool_enabled("mcp.memory.read.enabled", true) {
        return Ok(EnvelopeBuilder::new(started).error(
            "UNAVAILABLE",
            "get_session_context is disabled by feature flag",
            None,
        ));
    }
    let repo_path = req.repo_path.clone().unwrap_or_else(default_repo_path);
    let store = h.memory_store().await?;
    let include_previous = req.include_previous.unwrap_or(3);
    let max_items = req.max_items.unwrap_or(100).min(200);
    let include_stale = req.include_stale.unwrap_or(false);
    let session_id = req
        .session_id
        .clone()
        .unwrap_or_else(|| "default-session".to_string());
    let mut items: Vec<ObservationRecord> = store
        .search(
            repo_path.as_str(),
            None,
            None,
            include_stale,
            max_items.saturating_mul(4).max(max_items),
        )
        .map_err(|e| McpError::internal_error(e.to_string(), None))?
        .into_iter()
        .filter(|o| o.session_id == session_id || include_previous > 0)
        .map(|o| record_from_observation(&o))
        .collect();
    items.sort_by(|a, b| b.created_at.cmp(&a.created_at));
    items.truncate(max_items);
    Ok(EnvelopeBuilder::new(started).success(json!({ "items": items })))
}

pub(crate) async fn search_memory(
    h: &crate::handler::CortexHandler,
    req: SearchMemoryReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    if !h.tool_enabled("mcp.memory.read.enabled", true) {
        return Ok(EnvelopeBuilder::new(started).error(
            "UNAVAILABLE",
            "search_memory is disabled by feature flag",
            None,
        ));
    }
    let repo_path = req.repo_path.clone().unwrap_or_else(default_repo_path);
    if req.query.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "query must not be empty",
            None,
        ));
    }
    let store = h.memory_store().await?;
    let max_items = req.max_items.unwrap_or(20).min(100);
    let include_stale = req.include_stale.unwrap_or(false);
    let mut results = Vec::<Value>::new();
    let mut warnings = Vec::new();
    let query_embedding = if h.tool_enabled("mcp.vector.read.enabled", true) {
        match h.vector_service().await {
            Ok(service) => match service.embed_query(req.query.as_str()).await {
                Ok(embedding) => {
                    crate::metrics::global_metrics().record_embeddings_generated(1);
                    Some(embedding)
                }
                Err(err) => {
                    crate::metrics::global_metrics().record_vector_fallback();
                    warnings.push(warning_with_reason(WARNING_FALLBACK_TO_LEXICAL, &err));
                    None
                }
            },
            Err(err) => {
                crate::metrics::global_metrics().record_vector_fallback();
                warnings.push(warning_with_reason(
                    WARNING_VECTOR_STORE_UNAVAILABLE,
                    &err.to_string(),
                ));
                None
            }
        }
    } else {
        warnings.push("vector_read_disabled".to_string());
        None
    };
    let candidates = store
        .search(
            repo_path.as_str(),
            None,
            None,
            include_stale,
            max_items.saturating_mul(8).max(200),
        )
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    for obs in candidates {
        let rec = record_from_observation(&obs);
        if rec.stale && !include_stale {
            continue;
        }
        let bm25 = simple_lexical_score(req.query.as_str(), rec.text.as_str(), rec.text.as_str());
        let tfidf = ((rec.text.len().min(180)) as f64) / 180.0;
        let recency = 1.0;
        let graph_proximity = if rec.symbol_refs.is_empty() { 0.0 } else { 0.2 };
        let staleness_penalty = if rec.stale { -0.2 } else { 0.0 };
        let semantic = match (&query_embedding, &rec.embedding) {
            (Some(query), Some(obs_vec)) => cosine_similarity(query, obs_vec),
            _ => 0.0,
        };
        let score = (semantic * 1.2) + bm25 + tfidf + recency + graph_proximity + staleness_penalty;
        if score > 0.01 || bm25 > 0.0 || semantic > 0.05 {
            results.push(json!({
                "id": rec.observation_id,
                "text": rec.text,
                "score": score,
                "classification": rec.classification,
                "stale": rec.stale,
                "why": {
                    "semantic": semantic,
                    "bm25": bm25,
                    "tfidf": tfidf,
                    "recency": recency,
                    "graph_proximity": graph_proximity,
                    "staleness_penalty": staleness_penalty
                }
            }));
        }
    }
    results.sort_by(|a, b| {
        let left = b.get("score").and_then(Value::as_f64).unwrap_or(0.0);
        let right = a.get("score").and_then(Value::as_f64).unwrap_or(0.0);
        left.partial_cmp(&right)
            .unwrap_or(std::cmp::Ordering::Equal)
    });
    let partial = results.is_empty();
    if partial {
        warnings.push("memory_empty".to_string());
    }
    results.truncate(max_items);
    let mut b = EnvelopeBuilder::new(started);
    if partial {
        b = b.partial(true);
    }
    for w in warnings {
        b = b.warning(w);
    }
    Ok(b.success(json!({ "results": results })))
}

// --- legacy json memory migration support (moved here with the record types) ---

#[derive(Debug, Default, Serialize, Deserialize)]
struct MemoryDb {
    observations: Vec<ObservationRecord>,
}

fn legacy_memory_json_path() -> std::path::PathBuf {
    if let Ok(p) = std::env::var("CORTEX_MEMORY_JSON_PATH") {
        return std::path::PathBuf::from(p);
    }
    cortex_core::CortexConfig::config_path()
        .parent()
        .map(|p| p.join("memory.json"))
        .unwrap_or_else(|| std::path::PathBuf::from(".cortex-memory.json"))
}

pub(crate) fn migrate_json_memory_db(store: &MemoryStore) -> anyhow::Result<()> {
    let json_path = legacy_memory_json_path();
    if !json_path.exists() {
        return Ok(());
    }
    let marker = json_path.with_extension("json.migrated");
    if marker.exists() {
        return Ok(());
    }
    let raw = std::fs::read_to_string(&json_path)?;
    let db: MemoryDb = serde_json::from_str(&raw).unwrap_or_default();
    for rec in db.observations {
        store.save(&observation_from_record(&rec))?;
    }
    std::fs::write(marker, b"migrated")?;
    Ok(())
}
