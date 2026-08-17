//! Impact / graph analysis tools cluster.
//! Extracted from handler.rs to reduce god object size.

use crate::cache::L1Cache;
use crate::contracts::EnvelopeBuilder;
use crate::handler::{resolve_repo_scope, tool_params_hash};
use crate::host_guard::{expensive_row_limit, relationship_query_needs_scope};
use crate::intelligence::{
    self, ImpactGraphParams, annotate_relationship_payload, apply_high_confidence_freshness_guard,
    high_confidence_guard_for_scope, parse_completeness_scope_kind, parse_freshness_label,
    repo_envelope_freshness,
};
use crate::requests::ImpactGraphReq;
use cortex_analyzer::Analyzer;
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::time::Instant;

use crate::handler::CortexHandler;

pub(crate) async fn get_impact_graph(
    h: &CortexHandler,
    req: ImpactGraphReq,
) -> Result<CallToolResult, McpError> {
    let started = match h.ensure_enabled(
        "mcp.impact_graph.enabled",
        "get_impact_graph is disabled by feature flag",
    ) {
        Ok(s) => s,
        Err(res) => return Ok(res),
    };
    if req.symbol.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "symbol must not be empty",
            None,
        ));
    }
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let cache_revision = h.repo_cache_revision(&repo_scope).await;
    let include_paths = vec![repo_scope.clone()];
    if h.tool_enabled("cache", true) {
        let cache = h.tool_cache().await;
        let key = L1Cache::make_key("get_impact_graph", &repo_scope, &tool_params_hash(&req));
        if let (Some(mut cached), _) = cache.get::<Value>(&key, &cache_revision) {
            // Re-apply stale guard on cache hits (revision may lag worktree edits).
            let client = h.graph_client().await?;
            let (freshness_label, mut warnings) =
                repo_envelope_freshness(&client, &repo_scope, &include_paths)
                    .await
                    .unwrap_or_else(|_| ("unknown".to_string(), Vec::new()));
            let guard = high_confidence_guard_for_scope(
                &client,
                &repo_scope,
                &include_paths,
                &freshness_label,
                "get_impact_graph",
            )
            .await;
            intelligence::annotate_impact_payload(&mut cached, &guard);
            warnings.extend(guard.warnings.iter().cloned());
            let builder = EnvelopeBuilder::new(started)
                .freshness(parse_freshness_label(&freshness_label))
                .partial(guard.partial)
                .warnings(warnings);
            return Ok(builder.success(cached));
        }
    }
    let depth = req.depth.unwrap_or(4).clamp(1, 8) as usize;
    let analyzer = Analyzer::new(h.graph_client().await?);
    let client = h.graph_client().await?;
    let budget = req.budget_tokens.unwrap_or(8000) as u32;
    let params = ImpactGraphParams {
        symbol: req.symbol.clone(),
        depth,
        include_importers: req.include_importers.unwrap_or(true),
        budget_tokens: budget,
        symbol_type: req
            .symbol_type
            .clone()
            .unwrap_or_else(|| "auto".to_string()),
    };
    let pack = intelligence::build_impact_pack(
        &client,
        &analyzer,
        &repo_scope,
        &include_paths,
        &params,
        None,
    )
    .await;
    let payload = pack.data.clone();
    if h.tool_enabled("cache", true) {
        let cache = h.tool_cache().await;
        let key = L1Cache::make_key("get_impact_graph", &repo_scope, &tool_params_hash(&req));
        cache.put(&key, payload, cache_revision);
    }
    Ok(pack.to_envelope(
        "get_impact_graph",
        started,
        include_paths,
        Vec::new(),
        Vec::new(),
    ))
}

pub(crate) async fn analyze_code_relationships(
    h: &CortexHandler,
    req: crate::requests::RelationshipReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    let a = match h
        .scoped_analyzer_for_filters(req.include_paths.clone())
        .await
    {
        Ok(a) => a,
        Err(_) => {
            return Ok(EnvelopeBuilder::new(started).error(
                "GRAPH_UNREACHABLE",
                "Graph database unreachable for relationship analysis. Repair index first.",
                Some(json!({"suggestion": ["check_health", "index_status"]})),
            ));
        }
    };
    let filters = crate::handler::build_analyze_filters(
        req.include_paths.clone(),
        req.include_files.clone(),
        req.include_globs.clone(),
        req.exclude_paths.clone(),
        req.exclude_files.clone(),
        req.exclude_globs.clone(),
    )
    .map_err(|e| McpError::invalid_params(e.to_string(), None))?;
    let t = req.target.as_deref().unwrap_or_default();
    let t2 = req.target2.as_deref().unwrap_or_default();
    let rows = match req.query_type.as_str() {
        "find_callers" => a.callers_with_filters(t, Some(&filters)).await,
        "find_callees" => a.callees_with_filters(t, Some(&filters)).await,
        "find_all_callers" => a.all_callers_with_filters(t, Some(&filters)).await,
        "find_all_callees" => a.all_callees_with_filters(t, Some(&filters)).await,
        "call_chain" => {
            a.call_chain_with_filters(t, t2, req.depth, Some(&filters))
                .await
        }
        "class_hierarchy" => a.class_hierarchy_with_filters(t, Some(&filters)).await,
        "dead_code" => a.dead_code_with_filters(Some(&filters)).await,
        "overrides" => a.overrides_with_filters(t, Some(&filters)).await,
        "module_deps" => a.module_dependencies_with_filters(t, Some(&filters)).await,
        "variable_scope" => a.variable_scope_with_filters(t, Some(&filters)).await,
        "find_importers" => a.find_importers_with_filters(t, Some(&filters)).await,
        "find_by_decorator" => a.find_by_decorator_with_filters(t, Some(&filters)).await,
        "find_by_argument" => a.find_by_argument_with_filters(t, Some(&filters)).await,
        "find_complexity" => a.find_complexity_with_filters(t, Some(&filters)).await,
        _ => {
            return Err(McpError::invalid_params(
                format!("unknown query_type: {}", req.query_type),
                None,
            ));
        }
    }
    .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let limit = expensive_row_limit(req.limit, 2000);
    let truncated = rows.len() > limit;
    let mut rows = rows;
    rows.truncate(limit);
    let mut warnings = Vec::new();
    if truncated {
        warnings.push(format!("truncated_to_{limit}"));
    }
    if filters.is_empty() && relationship_query_needs_scope(&req.query_type) {
        warnings.push(
            "unscoped_expensive_query: pass include_paths/include_globs to bound graph scan"
                .to_string(),
        );
    }

    let repo_scope = resolve_repo_scope(
        req.include_paths
            .as_ref()
            .and_then(|paths| paths.first())
            .map(String::as_str),
    );
    let scope_paths: Vec<String> = req.include_paths.clone().unwrap_or_default();
    let (freshness_label, mut envelope_warnings) = match h.graph_client().await {
        Ok(client) => repo_envelope_freshness(&client, &repo_scope, &scope_paths)
            .await
            .unwrap_or_else(|_| ("unknown".to_string(), Vec::new())),
        Err(_) => ("unknown".to_string(), Vec::new()),
    };
    warnings.append(&mut envelope_warnings);
    let guard = match h.graph_client().await {
        Ok(client) => {
            high_confidence_guard_for_scope(
                &client,
                &repo_scope,
                &scope_paths,
                &freshness_label,
                "analyze_code_relationships",
            )
            .await
        }
        Err(_) => apply_high_confidence_freshness_guard(
            &freshness_label,
            "analyze_code_relationships",
            &cortex_core::ParseCompleteness::Unknown,
        )
        .with_scope(parse_completeness_scope_kind(&repo_scope, &scope_paths)),
    };
    warnings.extend(guard.warnings.clone());
    let partial = truncated || guard.partial;

    let mut data = json!({ "results": rows, "limit": limit });
    annotate_relationship_payload(&mut data, &guard);

    let mut b = EnvelopeBuilder::new(started)
        .audit_tool("analyze_code_relationships")
        .cost_class("expensive")
        .freshness(parse_freshness_label(&freshness_label));
    if partial {
        b = b.partial(true);
    }
    for w in warnings {
        b = b.warning(w);
    }
    Ok(b.success(data))
}

// Add more like find_dead_code, etc. as needed. For now core impact ones.
