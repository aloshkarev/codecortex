//! Capsule / high-level context tools cluster extracted to shrink handler.rs.
//! Includes get_context_capsule and related context tools.

use crate::cache::L1Cache;
use crate::capsule::{ContextCapsuleBuilder, GraphSearchResult};
use crate::contracts::{
    EnvelopeBuilder, OmittedItem, ResponseScope, SourcePolicy, TokenBudget,
    WARNING_FALLBACK_TO_LEXICAL, WARNING_VECTOR_STORE_UNAVAILABLE,
};
use crate::handler::{
    capsule_cache_hash, detect_intent, label_from_freshness_state, mcp_scaled_budget,
    redact_secrets, resolve_repo_scope, simple_lexical_score, warning_with_reason,
};
use crate::metrics::global_metrics;
use crate::requests::ContextCapsuleReq;
use crate::rerank;
use crate::vector_service::VectorSearchFilters;
use crate::vector_service::VectorSearchRequest;
use cortex_analyzer::Analyzer;
use cortex_core::SearchKind;
use cortex_vector::SearchType;
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::time::Instant;

use crate::handler::CortexHandler;

pub(crate) async fn get_context_capsule(
    h: &CortexHandler,
    req: ContextCapsuleReq,
) -> Result<CallToolResult, McpError> {
    let started = match h.ensure_enabled(
        "mcp.context_capsule.enabled",
        "get_context_capsule is disabled by feature flag",
    ) {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    if req.query.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "query must not be empty",
            None,
        ));
    }
    let max_items = req.max_items.unwrap_or(40).min(100);
    let default_cap = mcp_scaled_budget(6000, 256, 12000);
    let max_tokens = req.max_tokens.unwrap_or(default_cap).clamp(256, 12000);
    let include_tests = req.include_tests.unwrap_or(false);
    let intent = req
        .task_intent
        .clone()
        .unwrap_or_else(|| detect_intent(req.query.as_str()).to_string());
    let filters = req.path_filter.clone().unwrap_or_default();
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let cache_revision = h.repo_cache_revision(&repo_scope).await;

    let mut items = Vec::<Value>::new();
    let mut token_estimate = 0usize;
    let mut warnings = Vec::<String>::new();

    if h.tool_enabled("cache", true) {
        let cache = h.tool_cache().await;
        let key = L1Cache::make_key(
            "get_context_capsule",
            &repo_scope,
            &capsule_cache_hash(
                &req.query,
                max_items,
                max_tokens,
                include_tests,
                &intent,
                &filters,
            ),
        );
        if let (Some(mut cached), _) = cache.get::<Value>(&key, &cache_revision) {
            let (freshness, mut freshness_warnings) = h
                .refresh_cached_envelope_freshness(&repo_scope, &filters, &mut cached)
                .await;
            warnings.append(&mut freshness_warnings);
            let baseline_sample: String = cached
                .get("capsule_items")
                .and_then(Value::as_array)
                .map(|items| {
                    items
                        .iter()
                        .filter_map(|item| item.get("snippet").and_then(Value::as_str))
                        .collect::<Vec<_>>()
                        .join("\n")
                })
                .unwrap_or_default();
            let baseline_chars = baseline_sample.chars().count().saturating_mul(8);
            let cached_text = cached.to_string();
            let etag = rerank::content_etag(&cached_text);
            if req.if_none_match.as_deref() == Some(etag.as_str()) {
                return Ok(crate::savings::finish_not_modified_response(
                    h.savings_enabled(),
                    EnvelopeBuilder::new(started)
                        .audit_tool("get_context_capsule")
                        .freshness(freshness)
                        .warnings(warnings.clone()),
                    &etag,
                    "get_context_capsule",
                    Some(&repo_scope),
                    baseline_chars,
                    &CortexHandler::baseline_sample(&baseline_sample),
                ));
            }
            return Ok(h.finish_counted_tool(
                EnvelopeBuilder::new(started)
                    .audit_tool("get_context_capsule")
                    .etag(&etag)
                    .freshness(freshness)
                    .warnings(warnings.clone()),
                cached,
                "get_context_capsule",
                Some(&repo_scope),
                baseline_chars,
                &CortexHandler::baseline_sample(&baseline_sample),
            ));
        }
    }

    // Vector-first candidate retrieval for better NL relevance.
    if h.tool_enabled("mcp.vector.read.enabled", true) {
        match h.vector_service().await {
            Ok(service) => {
                match service
                    .search(VectorSearchRequest {
                        query: req.query.as_str(),
                        search_type: SearchType::Hybrid,
                        k: max_items * 2,
                        filters: VectorSearchFilters {
                            repository: req.repo_path.as_deref(),
                            ..Default::default()
                        },
                    })
                    .await
                {
                    Ok(vector_results) => {
                        for result in vector_results {
                            if items.len() >= max_items || token_estimate >= max_tokens {
                                break;
                            }
                            let metadata = &result.result.metadata;
                            let path = metadata
                                .get("path")
                                .and_then(|v| match v {
                                    cortex_vector::MetadataValue::String(s) => Some(s.as_str()),
                                    _ => None,
                                })
                                .unwrap_or_default();
                            if !include_tests && path.contains("/test") {
                                continue;
                            }
                            if !filters.is_empty() && !filters.iter().any(|f| path.contains(f)) {
                                continue;
                            }
                            let name = metadata
                                .get("name")
                                .and_then(|v| match v {
                                    cortex_vector::MetadataValue::String(s) => Some(s.as_str()),
                                    _ => None,
                                })
                                .unwrap_or_default()
                                .to_string();
                            let kind = metadata
                                .get("kind")
                                .and_then(|v| match v {
                                    cortex_vector::MetadataValue::String(s) => Some(s.as_str()),
                                    _ => None,
                                })
                                .unwrap_or("CodeNode")
                                .to_string();
                            let snippet = result
                                .result
                                .content
                                .clone()
                                .unwrap_or_default()
                                .chars()
                                .take(320)
                                .collect::<String>();
                            let snippet = redact_secrets(&snippet);
                            let lex = simple_lexical_score(&req.query, &name, &snippet);
                            let vector_score = result.combined_score as f64;
                            let graph_score = result
                                .graph_context
                                .as_ref()
                                .map(|ctx| {
                                    ((ctx.callers_count + ctx.callees_count) as f64 / 20.0).min(1.0)
                                })
                                .unwrap_or(0.0);
                            let score = (vector_score * 0.65) + (lex * 0.25) + (graph_score * 0.10);
                            token_estimate += snippet.len() / 4 + 32;
                            items.push(json!({
                                "id": result.result.id,
                                "kind": kind,
                                "path": path,
                                "name": name,
                                "snippet": snippet,
                                "score": score,
                                "why": {
                                    "vector": vector_score,
                                    "graph": graph_score,
                                    "lexical": lex
                                }
                            }));
                        }
                    }
                    Err(err) => {
                        global_metrics().record_vector_fallback();
                        warnings.push(warning_with_reason(WARNING_FALLBACK_TO_LEXICAL, &err));
                    }
                }
            }
            Err(err) => {
                global_metrics().record_vector_fallback();
                warnings.push(warning_with_reason(
                    WARNING_VECTOR_STORE_UNAVAILABLE,
                    &err.to_string(),
                ));
            }
        }
    } else {
        warnings.push("vector_read_disabled".to_string());
    }

    let rows = if items.len() >= max_items || token_estimate >= max_tokens {
        Vec::new()
    } else {
        let analyzer = Analyzer::new(h.graph_client().await?);
        analyzer
            .find_code(&req.query, SearchKind::Pattern, None)
            .await
            .map_err(|e| McpError::internal_error(e.to_string(), None))?
    };

    for row in rows {
        if items.len() >= max_items || token_estimate >= max_tokens {
            break;
        }
        let Some(node) = row.get("n") else {
            continue;
        };
        let path = node
            .get("path")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if !include_tests && path.contains("/test") {
            continue;
        }
        if !filters.is_empty() && !filters.iter().any(|f| path.contains(f)) {
            continue;
        }
        let name = node
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        let kind = node
            .get("kind")
            .and_then(Value::as_str)
            .unwrap_or("CodeNode")
            .to_string();
        let snippet = node
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .chars()
            .take(320)
            .collect::<String>();
        let snippet = redact_secrets(&snippet);
        let lex = simple_lexical_score(&req.query, &name, &snippet);
        let tfidf = (snippet.len().min(200) as f64) / 200.0;
        let centrality = 0.1;
        let score = (lex * 0.5) + (tfidf * 0.4) + (centrality * 0.1);
        token_estimate += snippet.len() / 4 + 32;
        items.push(json!({
            "id": node.get("id").cloned().unwrap_or(Value::Null),
            "kind": kind,
            "path": path,
            "name": name,
            "snippet": snippet,
            "score": score,
            "why": {
                "vector": 0.0,
                "graph": centrality,
                "lexical": lex,
                "tfidf": tfidf
            }
        }));
    }
    let partial = token_estimate >= max_tokens || items.len() >= max_items;
    if items.is_empty() {
        warnings.push("fallback_relaxed_no_results".to_string());
    }

    let graph_results: Vec<GraphSearchResult> = items
        .iter()
        .filter_map(|item| {
            Some(GraphSearchResult {
                id: item.get("id").and_then(|v| v.as_str())?.to_string(),
                kind: item
                    .get("kind")
                    .and_then(|v| v.as_str())
                    .unwrap_or("CodeNode")
                    .to_string(),
                path: item.get("path").and_then(|v| v.as_str())?.to_string(),
                name: item.get("name").and_then(|v| v.as_str())?.to_string(),
                source: item
                    .get("snippet")
                    .and_then(|v| v.as_str())
                    .map(str::to_string),
                line_number: item.get("line_number").and_then(|v| v.as_u64()),
            })
        })
        .collect();

    let mut capsule_config = crate::capsule::CapsuleConfig::default();
    capsule_config.use_bm25 = true;
    capsule_config.rerank_enabled = h.config().vector.rerank_enabled;
    capsule_config.rerank_weights = rerank::rerank_weights_from_vector_config(&h.config().vector);
    let mut capsule_builder = ContextCapsuleBuilder::with_config(capsule_config)
        .with_max_items(max_items)
        .with_max_tokens(max_tokens)
        .with_include_tests(include_tests)
        .with_intent(&intent);
    let capsule_result = capsule_builder.build(&req.query, graph_results, Some(&intent), &filters);
    warnings.extend(capsule_result.warnings.clone());
    token_estimate = capsule_result.token_estimate;
    let capsule_items: Vec<Value> = capsule_result
        .capsule_items
        .iter()
        .map(|item| {
            json!({
                "id": item.id,
                "kind": item.kind,
                "path": item.path,
                "name": item.name,
                "snippet": item.snippet,
                "score": item.score,
                "why": {
                    "vector": 0.0,
                    "graph": item.why.centrality,
                    "lexical": item.why.fts,
                    "tfidf": item.why.tfidf,
                    "proximity": item.why.proximity,
                },
                "line_number": item.line_number,
            })
        })
        .collect();

    let omitted = if partial || capsule_result.fallback_relaxed {
        vec![OmittedItem {
            reason: "token_or_item_budget_exceeded".to_string(),
            path: None,
            symbol: None,
            estimated_tokens: Some(token_estimate),
        }]
    } else {
        Vec::new()
    };
    let (freshness, mut freshness_warnings) =
        h.agent_envelope_freshness(&repo_scope, &filters).await;
    warnings.append(&mut freshness_warnings);
    let freshness_label = label_from_freshness_state(&freshness);
    let payload = json!({
        "intent_detected": capsule_result.intent_detected,
        "capsule_items": capsule_items,
        "token_estimate": token_estimate,
        "token_budget": max_tokens,
        "threshold_used": capsule_result.threshold_used,
        "fallback_relaxed": capsule_result.fallback_relaxed || !warnings.is_empty(),
        "freshness": freshness_label,
        "source_policy": "snippets"
    });
    if h.tool_enabled("cache", true) {
        let cache = h.tool_cache().await;
        let key = L1Cache::make_key(
            "get_context_capsule",
            &repo_scope,
            &capsule_cache_hash(
                &req.query,
                max_items,
                max_tokens,
                include_tests,
                &intent,
                &filters,
            ),
        );
        cache.put(&key, payload.clone(), cache_revision);
    }
    let baseline_sample: String = capsule_items
        .iter()
        .filter_map(|item| item.get("snippet").and_then(Value::as_str))
        .collect::<Vec<_>>()
        .join("\n");
    let baseline_chars = baseline_sample.chars().count().saturating_mul(8);
    let payload_text = payload.to_string();
    let etag = rerank::content_etag(&payload_text);
    if req.if_none_match.as_deref() == Some(etag.as_str()) {
        return Ok(crate::savings::finish_not_modified_response(
            h.savings_enabled(),
            EnvelopeBuilder::new(started)
                .audit_tool("get_context_capsule")
                .partial(partial)
                .warnings(warnings.clone()),
            &etag,
            "get_context_capsule",
            req.repo_path.as_deref().or(Some(repo_scope.as_str())),
            baseline_chars,
            &CortexHandler::baseline_sample(&baseline_sample),
        ));
    }
    Ok(h.finish_counted_tool(
        EnvelopeBuilder::new(started)
            .audit_tool("get_context_capsule")
            .etag(&etag)
            .partial(partial)
            .warnings(warnings.clone())
            .cost_class("bounded")
            .freshness(freshness)
            .token_budget(TokenBudget {
                requested_tokens: max_tokens,
                estimated_tokens: token_estimate,
                hard_cap: true,
            })
            .scope(ResponseScope {
                repo_path: req.repo_path.clone(),
                branch: None,
                include_paths: filters.clone(),
                exclude_paths: Vec::new(),
            })
            .source_policy(SourcePolicy::Snippets)
            .omitted(omitted)
            .next_tools(vec![
                "get_signature".to_string(),
                "get_skeleton".to_string(),
                "get_test_context".to_string(),
            ]),
        payload,
        "get_context_capsule",
        req.repo_path.as_deref().or(Some(repo_scope.as_str())),
        baseline_chars,
        &CortexHandler::baseline_sample(&baseline_sample),
    ))
}

// Capsule siblings extraction continued.

pub(crate) async fn get_patch_context(
    h: &CortexHandler,
    req: crate::requests::PatchContextReq,
) -> Result<CallToolResult, McpError> {
    let started = match h.ensure_enabled(
        "mcp.patch_context.enabled",
        "get_patch_context is disabled by feature flag",
    ) {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    if req.task.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "task must not be empty",
            None,
        ));
    }
    let repo_scope = resolve_repo_scope(
        req.include_paths
            .as_ref()
            .and_then(|v| v.first())
            .map(String::as_str),
    );
    let client = match h.graph_client().await {
        Ok(c) => c,
        Err(_) => {
            return Ok(EnvelopeBuilder::new(started).error(
                "GRAPH_UNREACHABLE",
                "Graph database unreachable for patch context. Repair index first.",
                Some(json!({"suggestion": ["check_health", "index_status"]})),
            ));
        }
    };
    let analyzer = cortex_analyzer::Analyzer::new(client.clone());
    let budget = req.budget_tokens.unwrap_or(8000) as u32;
    let scope = crate::intelligence::ScopeFilters {
        include_paths: req.include_paths.clone().unwrap_or_default(),
        exclude_paths: req.exclude_paths.clone().unwrap_or_default(),
        ..Default::default()
    };
    let params = crate::intelligence::PatchContextParams {
        task: req.task.clone(),
        mode: req.mode.clone(),
        budget_tokens: budget,
        scope,
    };
    let pack =
        crate::intelligence::build_patch_pack(&client, &analyzer, &repo_scope, &params, None).await;
    Ok(pack.to_envelope(
        "get_patch_context",
        started,
        req.include_paths.clone().unwrap_or_default(),
        req.exclude_paths.clone().unwrap_or_default(),
        vec![],
    ))
}

pub(crate) async fn get_delta_context(
    h: &CortexHandler,
    req: crate::requests::DeltaContextReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    let client = match h.graph_client().await {
        Ok(c) => c,
        Err(_) => {
            return Ok(EnvelopeBuilder::new(started).error(
                "GRAPH_UNREACHABLE",
                "Graph database unreachable for delta context.",
                None,
            ));
        }
    };
    let repo = resolve_repo_scope(req.repo_path.as_deref());
    let source = req
        .source_branch
        .clone()
        .unwrap_or_else(|| "HEAD".to_string());
    let target = req
        .target_branch
        .clone()
        .unwrap_or_else(|| "main".to_string());
    let delta = crate::intelligence::compute_delta_context(
        &client,
        &repo,
        &source,
        &target,
        req.budget_tokens.unwrap_or(6000) as u32,
        &crate::intelligence::ScopeFilters {
            include_paths: req.include_paths.clone().unwrap_or_default(),
            exclude_paths: req.exclude_paths.clone().unwrap_or_default(),
            ..Default::default()
        },
    )
    .await;
    Ok(EnvelopeBuilder::new(started).success(json!({
        "source_branch": source,
        "target_branch": target,
        "delta": delta
    })))
}

// Add get_test_context, summarize_module, estimate_context_cost, recommend_tools, etc. following same pattern.
// Tools search and guidance can go here or separate "tools" module.
