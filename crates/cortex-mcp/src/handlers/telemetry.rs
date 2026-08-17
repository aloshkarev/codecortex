//! Telemetry graph tools and architecture drift gate.

use crate::contracts::EnvelopeBuilder;
use crate::handler::{CortexHandler, resolve_repo_scope};
use crate::intelligence::{
    HighConfidenceImpactGuard, annotate_relationship_payload,
    apply_high_confidence_freshness_guard, load_scoped_parse_completeness, parse_freshness_label,
    repo_envelope_freshness,
};
use crate::requests::{
    CheckArchitectureDriftReq, CheckSpanCoverageReq, FindSpanEmittersReq, ListTelemetrySpansReq,
};
use cortex_analyzer::{
    Analyzer, ArchitectureAnalyzeOptions, ArchitectureAnalyzer, ArchitectureBaseline,
    ModuleGranularity, ProjectAnalysisContext, compare_architecture_drift,
    crates_from_changed_paths, layer_constraint_query, layer_hits_from_rows,
    snapshots_from_modules,
};
use cortex_core::count_tokens;
use cortex_graph::GraphClient;
use cortex_indexer::{TelemetryExtractors, span_coverage_report};
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};
use std::time::Instant;

fn emitter_limit(budget_tokens: Option<u64>) -> usize {
    match budget_tokens {
        Some(0) => 200,
        Some(n) => ((n as usize) / 40).clamp(5, 200),
        None => 50,
    }
}

/// Stamp telemetry payloads with the same freshness guard as architecture drift.
///
/// Automatic CI/orchestrator callers of `check_span_coverage` will not consult
/// `index_status` themselves; a stale graph must not present `missing[]` /
/// `extra[]` as high-confidence coverage. Handlers must call this helper so
/// `telemetry_handlers_call_the_product_freshness_helper` fails if the guard
/// is dropped.
fn apply_telemetry_freshness(
    tool: &str,
    freshness_label: &str,
    payload: &mut Value,
    completeness: &cortex_core::ParseCompleteness,
) -> HighConfidenceImpactGuard {
    let guard = apply_high_confidence_freshness_guard(freshness_label, tool, completeness);
    annotate_relationship_payload(payload, &guard);
    guard
}

async fn repo_freshness(client: &GraphClient, repo_scope: &str) -> (String, Vec<String>) {
    repo_envelope_freshness(client, repo_scope, &[repo_scope.to_string()])
        .await
        .unwrap_or_else(|_| ("unknown".to_string(), Vec::new()))
}

fn telemetry_envelope(
    started: Instant,
    tool: &str,
    freshness_label: &str,
    guard: &HighConfidenceImpactGuard,
    mut warnings: Vec<String>,
    payload: Value,
) -> CallToolResult {
    warnings.extend(guard.warnings.iter().cloned());
    EnvelopeBuilder::new(started)
        .audit_tool(tool)
        .cost_class("bounded")
        .freshness(parse_freshness_label(freshness_label))
        .partial(guard.partial)
        .warnings(warnings)
        .success(payload)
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
    let (freshness_label, warnings) = repo_freshness(&client, &repo_scope).await;
    let completeness = load_scoped_parse_completeness(&client, &repo_scope, &[]).await;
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
    let mut payload = json!({
        "span_name": req.span_name,
        "emitters": emitters,
        "count": emitters.len(),
    });
    let guard = apply_telemetry_freshness(
        "find_span_emitters",
        &freshness_label,
        &mut payload,
        &completeness,
    );
    Ok(telemetry_envelope(
        started,
        "find_span_emitters",
        &freshness_label,
        &guard,
        warnings,
        payload,
    ))
}

pub(crate) async fn list_telemetry_spans(
    h: &CortexHandler,
    req: ListTelemetrySpansReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let client = h.graph_client().await?;
    let (freshness_label, warnings) = repo_freshness(&client, &repo_scope).await;
    let completeness = load_scoped_parse_completeness(&client, &repo_scope, &[]).await;
    let analyzer = Analyzer::new(client).with_repository_scope(repo_scope, None);
    let limit = req.limit.unwrap_or(200).clamp(1, 2000) as usize;
    let spans = analyzer
        .list_telemetry_spans(req.crate_filter.as_deref(), limit)
        .await
        .map_err(|e| McpError::internal_error(e.to_string(), None))?;
    let mut payload = json!({
        "spans": spans,
        "count": spans.len(),
    });
    let guard = apply_telemetry_freshness(
        "list_telemetry_spans",
        &freshness_label,
        &mut payload,
        &completeness,
    );
    Ok(telemetry_envelope(
        started,
        "list_telemetry_spans",
        &freshness_label,
        &guard,
        warnings,
        payload,
    ))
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
    let (freshness_label, freshness_warnings) = repo_freshness(&client, &repo_scope).await;
    warnings.extend(freshness_warnings);
    let completeness = load_scoped_parse_completeness(&client, &repo_scope, &[]).await;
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
    let mut payload = json!(report);
    let guard = apply_telemetry_freshness(
        "check_span_coverage",
        &freshness_label,
        &mut payload,
        &completeness,
    );
    Ok(telemetry_envelope(
        started,
        "check_span_coverage",
        &freshness_label,
        &guard,
        warnings,
        payload,
    ))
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
    let (freshness_label, mut warnings) = repo_freshness(&client, &repo_scope).await;
    let completeness = load_scoped_parse_completeness(&client, &repo_scope, &[]).await;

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
        let mut report = json!(compare_architecture_drift(
            &baseline,
            &[],
            &[],
            &freshness_label,
            None,
            &completeness,
        ));
        let guard = apply_telemetry_freshness(
            "check_architecture_drift",
            &freshness_label,
            &mut report,
            &completeness,
        );
        warnings.extend(guard.warnings.iter().cloned());
        return Ok(EnvelopeBuilder::new(started)
            .audit_tool("check_architecture_drift")
            .cost_class("expensive")
            .freshness(parse_freshness_label(&freshness_label))
            .partial(true)
            .warnings(warnings)
            .success(report));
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
        let query = match layer_constraint_query(constraint) {
            Ok(q) => q,
            Err(e) => {
                return Ok(EnvelopeBuilder::new(started).error(
                    "INVALID_ARGUMENT",
                    format!("invalid layer constraint: {e}"),
                    None,
                ));
            }
        };
        if let Ok(rows) = client
            .query_with_params(&query.cypher, query.params_for_graph())
            .await
        {
            layer_hits.extend(layer_hits_from_rows(constraint, &rows));
        }
    }

    let drift = compare_architecture_drift(
        &baseline,
        &snapshots,
        &layer_hits,
        "fresh",
        changed.as_deref(),
        &completeness,
    );
    let mut payload = json!(drift);
    let guard = apply_telemetry_freshness(
        "check_architecture_drift",
        &freshness_label,
        &mut payload,
        &completeness,
    );
    warnings.extend(guard.warnings.iter().cloned());
    Ok(EnvelopeBuilder::new(started)
        .audit_tool("check_architecture_drift")
        .cost_class("expensive")
        .freshness(parse_freshness_label(&freshness_label))
        .partial(guard.partial)
        .warnings(warnings)
        .success(payload))
}

fn resolve_baseline_path(repo: &str, baseline: &str) -> PathBuf {
    let p = Path::new(baseline);
    if p.is_absolute() {
        p.to_path_buf()
    } else {
        Path::new(repo).join(p)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::intelligence::HighConfidenceClaims;
    use cortex_analyzer::{CrateSnapshot, DriftRules};
    use cortex_core::ParseCompleteness;

    fn fully_parsed() -> ParseCompleteness {
        ParseCompleteness::Known {
            ratio: 1.0,
            files_ok: 1,
            files_in_scope: 1,
            files_with_error: 0,
            files_unreached: 0,
            by_language: Vec::new(),
        }
    }

    #[test]
    fn stale_span_coverage_is_not_high_confidence() {
        let mut payload = json!({
            "missing": ["wmg.attach"],
            "extra": [],
        });
        let guard = apply_telemetry_freshness(
            "check_span_coverage",
            "stale",
            &mut payload,
            &fully_parsed(),
        );
        assert_eq!(guard.claims, HighConfidenceClaims::Refused);
        assert!(guard.partial);
        assert!(
            guard.warnings.iter().any(|w| w.contains("stale")),
            "{:?}",
            guard.warnings
        );
        assert_eq!(payload["high_confidence_claims"], "refused");
        assert_eq!(payload["missing"][0], "wmg.attach");
        assert_eq!(payload["high_confidence_reason"], json!(["stale_index"]));
    }

    #[test]
    fn stale_find_span_emitters_is_not_high_confidence() {
        let mut payload = json!({"emitters": [], "count": 0});
        let guard =
            apply_telemetry_freshness("find_span_emitters", "stale", &mut payload, &fully_parsed());
        assert_eq!(guard.claims, HighConfidenceClaims::Refused);
        assert_eq!(payload["high_confidence_claims"], "refused");
    }

    #[test]
    fn stale_list_telemetry_spans_is_not_high_confidence() {
        let mut payload = json!({"spans": [], "count": 0});
        let guard = apply_telemetry_freshness(
            "list_telemetry_spans",
            "unknown",
            &mut payload,
            &fully_parsed(),
        );
        assert_eq!(guard.claims, HighConfidenceClaims::Limited);
        assert_eq!(payload["high_confidence_claims"], "limited");
        assert!(guard.warnings.iter().any(|w| w.contains("unknown")));
    }

    #[test]
    fn mcp_stamp_does_not_raise_no_crates_scored_refused() {
        let baseline = ArchitectureBaseline {
            rules: DriftRules::default(),
            crates: Vec::new(),
            layer_constraints: Vec::new(),
        };
        let current = CrateSnapshot {
            crate_name: "wmg-cp".into(),
            ca: 12,
            ce: 8,
            instability: 0.40,
            abstractness: 0.18,
            distance: 0.38,
            mi: Some(73.0),
            cc_max: Some(13),
            cog_max: Some(20),
        };
        let drift = compare_architecture_drift(
            &baseline,
            &[current],
            &[],
            "fresh",
            None,
            &ParseCompleteness::Unknown,
        );
        assert_eq!(drift.high_confidence_claims, "refused");
        assert!(
            drift
                .high_confidence_reason
                .iter()
                .any(|r| r == "no_crates_scored"),
            "{:?}",
            drift.high_confidence_reason
        );

        let mut payload = json!(drift);
        apply_telemetry_freshness(
            "check_architecture_drift",
            "fresh",
            &mut payload,
            &ParseCompleteness::Unknown,
        );
        assert_eq!(
            payload["high_confidence_claims"], "refused",
            "MCP stamp must not raise refused to limited; payload={payload}"
        );
        let reasons = payload["high_confidence_reason"]
            .as_array()
            .cloned()
            .unwrap_or_default();
        assert!(
            reasons.iter().any(|r| r == "no_crates_scored"),
            "no_crates_scored must survive the MCP stamp; reasons={reasons:?}"
        );
    }

    #[test]
    fn fresh_telemetry_keeps_high_confidence() {
        let mut payload = json!({"missing": [], "extra": []});
        let guard = apply_telemetry_freshness(
            "check_span_coverage",
            "fresh",
            &mut payload,
            &fully_parsed(),
        );
        assert_eq!(guard.claims, HighConfidenceClaims::Allowed);
        assert!(!guard.partial);
        assert!(guard.warnings.is_empty());
        assert!(payload.get("high_confidence_claims").is_none());
    }

    const GUARDED_TELEMETRY_HANDLERS: &[&str] = &[
        "find_span_emitters",
        "list_telemetry_spans",
        "check_span_coverage",
        "check_architecture_drift",
    ];

    fn rust_fn_body<'a>(src: &'a str, name: &str) -> Option<&'a str> {
        let needle = format!("fn {name}(");
        let start = src.find(&needle)?;
        let brace = src[start..].find('{')?;
        let body_start = start + brace;
        let mut depth = 0i32;
        for (offset, ch) in src[body_start..].char_indices() {
            match ch {
                '{' => depth += 1,
                '}' => {
                    depth -= 1;
                    if depth == 0 {
                        return Some(&src[body_start..=body_start + offset]);
                    }
                }
                _ => {}
            }
        }
        None
    }

    fn handlers_missing_apply_telemetry_freshness(src: &str) -> Vec<String> {
        GUARDED_TELEMETRY_HANDLERS
            .iter()
            .copied()
            .filter(|name| {
                rust_fn_body(src, name)
                    .is_none_or(|body| !body.contains("apply_telemetry_freshness("))
            })
            .map(str::to_string)
            .collect()
    }

    #[test]
    fn watchdog_detects_handler_that_dropped_the_guard() {
        let src = "\
pub(crate) async fn find_span_emitters() {\n\
    let payload = json!({});\n\
}\n\
pub(crate) async fn list_telemetry_spans() {\n\
    apply_telemetry_freshness(\"list_telemetry_spans\", \"fresh\", &mut p, &c);\n\
}\n\
pub(crate) async fn check_span_coverage() {\n\
    apply_telemetry_freshness(\"check_span_coverage\", \"fresh\", &mut p, &c);\n\
}\n\
pub(crate) async fn check_architecture_drift() {\n\
    apply_telemetry_freshness(\"check_architecture_drift\", \"fresh\", &mut p, &c);\n\
}\n";
        assert_eq!(
            handlers_missing_apply_telemetry_freshness(src),
            vec!["find_span_emitters".to_string()]
        );
    }

    #[test]
    fn telemetry_handlers_call_the_product_freshness_helper() {
        let src = include_str!("telemetry.rs");
        let missing = handlers_missing_apply_telemetry_freshness(src);
        assert!(
            missing.is_empty(),
            "each telemetry handler must call apply_telemetry_freshness so dropping the guard turns this test red; missing: {missing:?}"
        );
    }
}
