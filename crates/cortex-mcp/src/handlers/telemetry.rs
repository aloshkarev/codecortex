//! Telemetry graph tools and architecture drift gate.

use crate::contracts::EnvelopeBuilder;
use crate::handler::{CortexHandler, resolve_repo_scope};
use crate::intelligence::{apply_high_confidence_freshness_guard, repo_envelope_freshness};
use crate::requests::{
    CheckArchitectureDriftReq, CheckSpanCoverageReq, FindSpanEmittersReq, ListTelemetrySpansReq,
};
use cortex_analyzer::{
    Analyzer, ArchitectureAnalyzeOptions, ArchitectureAnalyzer, ArchitectureBaseline,
    ModuleGranularity, ProjectAnalysisContext, compare_architecture_drift, layer_constraint_cypher,
    layer_hits_from_rows, snapshots_from_modules,
};
use cortex_core::count_tokens;
use cortex_indexer::{TelemetryExtractors, span_coverage_report};
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::Instant;

fn emitter_limit(budget_tokens: Option<u64>) -> usize {
    match budget_tokens {
        Some(0) => 200,
        Some(n) => ((n as usize) / 40).clamp(5, 200),
        None => 50,
    }
}

pub(crate) async fn find_span_emitters(
    h: &CortexHandler,
    req: FindSpanEmittersReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    if req.span_name.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "span_name must not be empty",
            None,
        ));
    }
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let client = h.graph_client().await?;
    let analyzer = Analyzer::new(client).with_repository_scope(repo_scope.clone(), None);
    let include_callers = req.include_callers.unwrap_or(false);
    let limit = emitter_limit(req.budget_tokens);
    let mut emitters = analyzer
        .find_span_emitters(&req.span_name, include_callers, limit)
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let budget = req.budget_tokens.unwrap_or(2000) as usize;
    while count_tokens(&serde_json::to_string(&emitters).unwrap_or_default()).0 > budget
        && emitters.len() > 1
    {
        emitters.pop();
    }
    Ok(EnvelopeBuilder::new(started)
        .audit_tool("find_span_emitters")
        .cost_class("bounded")
        .success(json!({
            "span_name": req.span_name,
            "emitters": emitters,
            "count": emitters.len(),
        })))
}

pub(crate) async fn list_telemetry_spans(
    h: &CortexHandler,
    req: ListTelemetrySpansReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let client = h.graph_client().await?;
    let analyzer = Analyzer::new(client).with_repository_scope(repo_scope, None);
    let limit = req.limit.unwrap_or(200).clamp(1, 2000) as usize;
    let spans = analyzer
        .list_telemetry_spans(req.crate_filter.as_deref(), limit)
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    Ok(EnvelopeBuilder::new(started)
        .audit_tool("list_telemetry_spans")
        .cost_class("bounded")
        .success(json!({
            "spans": spans,
            "count": spans.len(),
        })))
}

pub(crate) async fn check_span_coverage(
    h: &CortexHandler,
    req: CheckSpanCoverageReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let extractors =
        TelemetryExtractors::load_from_repo(Path::new(&repo_scope)).unwrap_or_else(|e| {
            tracing::warn!(error = %e, "span-extractors.toml");
            TelemetryExtractors::default()
        });
    let mut warnings = Vec::new();
    if extractors.is_empty() {
        warnings.push("no .cortex/span-extractors.toml found; source scan is empty".to_string());
    }
    let scan = extractors.scan_tree(Path::new(&repo_scope));
    let client = h.graph_client().await?;
    let analyzer = Analyzer::new(client).with_repository_scope(repo_scope, None);
    let graph_names = analyzer
        .list_telemetry_span_names()
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let mut report = span_coverage_report(&graph_names, &scan);
    let budget = req.budget_tokens.unwrap_or(3000) as usize;
    while count_tokens(&serde_json::to_string(&report).unwrap_or_default()).0 > budget
        && report.dynamic_span_sites.len() > 8
    {
        report.dynamic_span_sites.pop();
    }
    let mut b = EnvelopeBuilder::new(started)
        .audit_tool("check_span_coverage")
        .cost_class("bounded");
    for w in warnings {
        b = b.warning(w);
    }
    Ok(b.success(json!(report)))
}

pub(crate) async fn check_architecture_drift(
    h: &CortexHandler,
    req: CheckArchitectureDriftReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    if req.baseline_path.trim().is_empty() {
        return Ok(EnvelopeBuilder::new(started).error(
            "INVALID_ARGUMENT",
            "baseline_path must not be empty",
            None,
        ));
    }
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let client = h.graph_client().await?;
    let (freshness_label, mut warnings) =
        repo_envelope_freshness(&client, &repo_scope, &[repo_scope.clone()])
            .await
            .unwrap_or_else(|_| ("unknown".to_string(), Vec::new()));
    let guard = apply_high_confidence_freshness_guard(&freshness_label, "check_architecture_drift");
    warnings.extend(guard.warnings.iter().cloned());

    let baseline_path = resolve_baseline_path(&repo_scope, &req.baseline_path);
    let baseline = match ArchitectureBaseline::load_path(&baseline_path) {
        Ok(b) => b,
        Err(e) => {
            return Ok(EnvelopeBuilder::new(started).error(
                "INVALID_ARGUMENT",
                format!("failed to load baseline {}: {e}", baseline_path.display()),
                None,
            ));
        }
    };

    if freshness_label != "fresh" {
        let report = compare_architecture_drift(&baseline, &[], &[], &freshness_label, None);
        let mut b = EnvelopeBuilder::new(started)
            .audit_tool("check_architecture_drift")
            .cost_class("expensive")
            .partial(true);
        for w in warnings {
            b = b.warning(w);
        }
        return Ok(b.success(json!(report)));
    }

    let branch = cortex_core::GitOperations::new(Path::new(&repo_scope))
        .get_current_branch()
        .ok();
    let context = ProjectAnalysisContext::build(client.clone(), repo_scope.clone(), branch)
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let report_arch = ArchitectureAnalyzer::from_context(context).analyze_with_options(
        ArchitectureAnalyzeOptions {
            include_path_prefixes: Vec::new(),
            exclude_path_prefixes: Vec::new(),
            top_n: 0,
            budget_tokens: 0,
            granularity: ModuleGranularity::Crate,
        },
    );
    let snapshots = snapshots_from_modules(&report_arch.modules);
    let changed = req
        .changed_paths
        .as_ref()
        .map(|paths| crates_from_changed_paths(paths));

    let mut layer_hits = Vec::new();
    for constraint in &baseline.layer_constraints {
        let cypher = layer_constraint_cypher(constraint);
        if let Ok(rows) = client.raw_query(&cypher).await {
            layer_hits.extend(layer_hits_from_rows(constraint, &rows));
        }
    }

    let drift = compare_architecture_drift(
        &baseline,
        &snapshots,
        &layer_hits,
        "fresh",
        changed.as_deref(),
    );
    let mut b = EnvelopeBuilder::new(started)
        .audit_tool("check_architecture_drift")
        .cost_class("expensive");
    for w in warnings {
        b = b.warning(w);
    }
    Ok(b.success(json!(drift)))
}

fn resolve_baseline_path(repo: &str, baseline: &str) -> PathBuf {
    let p = Path::new(baseline);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        Path::new(repo).join(p)
    }
}

fn crates_from_changed_paths(paths: &[String]) -> Vec<String> {
    let mut out = Vec::new();
    for p in paths {
        let mut parts = p.split(['/', '\\']);
        while let Some(seg) = parts.next() {
            if seg == "crates"
                && let Some(name) = parts.next()
            {
                if !out.iter().any(|c: &String| c == name) {
                    out.push(name.to_string());
                }
                break;
            }
        }
        if out.is_empty() {
            if let Some(name) = Path::new(p).file_name().and_then(|s| s.to_str()) {
                out.push(name.to_string());
            }
        }
    }
    out
}
