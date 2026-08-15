//! `build_fix_task`: compose span→symbol, impact, tests, and API contract into one pack.

use crate::contracts::EnvelopeBuilder;
use crate::handler::{CortexHandler, resolve_repo_scope};
use crate::intelligence::{
    ImpactGraphParams, PatchContextParams, ScopeFilters, annotate_relationship_payload,
    apply_high_confidence_freshness_guard, compute_api_contract, compute_impact_graph,
    compute_patch_context, compute_test_context, parse_freshness_label, repo_envelope_freshness,
};
use crate::requests::BuildFixTaskReq;
use cortex_analyzer::{
    Analyzer, FixTaskInputs, SpanEmitter, assemble_fix_task, crate_name_from_path,
};
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::time::Instant;

fn discover_workspace_crates(repo: &Path) -> Vec<String> {
    let crates_dir = repo.join("crates");
    let Ok(entries) = fs::read_dir(&crates_dir) else {
        return Vec::new();
    };
    let mut names: Vec<String> = entries
        .flatten()
        .filter(|e| e.path().is_dir())
        .filter_map(|e| e.file_name().into_string().ok())
        .filter(|n| !n.starts_with('.'))
        .collect();
    names.sort();
    names.dedup();
    names
}

fn blast_from_impact(payload: &Value) -> (usize, usize, Vec<String>) {
    let summary = payload.get("summary").cloned().unwrap_or(json!({}));
    let direct = summary
        .get("direct_callers")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let transitive = summary
        .get("transitive_callers")
        .and_then(Value::as_u64)
        .unwrap_or(0) as usize;
    let mut crates = Vec::new();
    for key in ["direct_callers", "transitive_callers"] {
        if let Some(arr) = payload.get(key).and_then(Value::as_array) {
            for row in arr {
                let path = row
                    .get("caller")
                    .and_then(|c| c.get("path"))
                    .or_else(|| row.get("path"))
                    .and_then(Value::as_str)
                    .unwrap_or("");
                let name = crate_name_from_path(path);
                if !name.is_empty() && !crates.contains(&name) {
                    crates.push(name);
                }
            }
        }
    }
    (direct, transitive, crates)
}

fn tests_from_value(value: &Value) -> Vec<String> {
    let arr = match value {
        Value::Array(a) => a.clone(),
        other => other
            .get("tests")
            .and_then(Value::as_array)
            .cloned()
            .unwrap_or_default(),
    };
    arr.iter()
        .filter_map(|t| {
            t.get("test_name")
                .or_else(|| t.get("name"))
                .and_then(Value::as_str)
                .map(|name| {
                    let path = t.get("path").and_then(Value::as_str).unwrap_or_default();
                    if path.is_empty() {
                        name.to_string()
                    } else {
                        format!("{path}::{name}")
                    }
                })
        })
        .take(8)
        .collect()
}

fn signature_from_contract(value: &Value, fallback: &str) -> (String, bool) {
    let first = value.as_array().and_then(|a| a.first());
    let sig = first
        .and_then(|c| {
            c.get("signature_hint")
                .or_else(|| c.get("signature"))
                .and_then(Value::as_str)
        })
        .unwrap_or(fallback)
        .to_string();
    let public = sig.contains("pub ") || sig.starts_with("pub");
    (sig, public)
}

pub(crate) async fn build_fix_task(
    h: &CortexHandler,
    req: BuildFixTaskReq,
) -> Result<CallToolResult, McpError> {
    let started = Instant::now();
    let budget = req.budget_tokens.unwrap_or(2000).clamp(256, 6000) as usize;
    let repo_scope = resolve_repo_scope(req.repo_path.as_deref());
    let client = match h.graph_client().await {
        Ok(c) => c,
        Err(_) => {
            return Ok(EnvelopeBuilder::new(started).error(
                "GRAPH_UNREACHABLE",
                "Graph database unreachable for build_fix_task. Repair index first.",
                Some(json!({"suggestion": ["check_health", "index_status"]})),
            ));
        }
    };
    let (freshness_label, mut warnings) = repo_envelope_freshness(
        &client,
        &repo_scope,
        &req.include_paths_hint.clone().unwrap_or_default(),
    )
    .await
    .unwrap_or_else(|_| ("unknown".to_string(), Vec::new()));

    let analyzer = Analyzer::new(client.clone()).with_repository_scope(repo_scope.clone(), None);
    let span_names = req.span_names.clone().unwrap_or_default();
    let mut emitters: Vec<SpanEmitter> = Vec::new();
    for span in &span_names {
        if span.trim().is_empty() {
            continue;
        }
        match analyzer.find_span_emitters(span, true, 8).await {
            Ok(found) => emitters.extend(found),
            Err(e) => warnings.push(format!("find_span_emitters failed: {e}")),
        }
    }

    let include_hint = req.include_paths_hint.clone().unwrap_or_default();
    let primary_name = emitters
        .first()
        .map(|e| e.name.clone())
        .or_else(|| req.broken_at.clone())
        .unwrap_or_default();

    let mut direct = 0usize;
    let mut transitive = 0usize;
    let mut affected = Vec::new();
    let mut api_signature = None;
    let mut api_public = false;
    let mut existing_tests = Vec::new();
    let mut patch_includes = include_hint.clone();

    if !primary_name.is_empty() {
        let impact_budget = (budget as u32 / 4).clamp(256, 1500);
        let (impact_payload, impact_warnings, _) = compute_impact_graph(
            &client,
            &analyzer,
            &ImpactGraphParams {
                symbol: primary_name.clone(),
                depth: 2,
                include_importers: false,
                budget_tokens: impact_budget,
                symbol_type: "function".to_string(),
            },
        )
        .await;
        warnings.extend(impact_warnings);
        let (d, t, crates) = blast_from_impact(&impact_payload);
        direct = d;
        transitive = t;
        affected = crates;

        let tests_json = compute_test_context(&analyzer, &primary_name, 8).await;
        existing_tests = tests_from_value(&tests_json);

        let contracts = compute_api_contract(&analyzer, &primary_name, 3).await;
        let (sig, public) = signature_from_contract(&contracts, &primary_name);
        api_signature = Some(sig);
        api_public = public;

        let patch = compute_patch_context(
            &analyzer,
            &PatchContextParams {
                task: format!(
                    "fix {} at {}",
                    req.chain_stage.as_deref().unwrap_or("defect"),
                    req.broken_at.as_deref().unwrap_or(primary_name.as_str())
                ),
                mode: Some("patch".to_string()),
                budget_tokens: 512,
                scope: ScopeFilters {
                    include_paths: include_hint.clone(),
                    ..Default::default()
                },
            },
        )
        .await;
        for p in patch.include_paths {
            if !patch_includes.contains(&p) {
                patch_includes.push(p);
            }
        }
    }

    let mut known = discover_workspace_crates(Path::new(&repo_scope));
    known.extend(affected.iter().cloned());

    let inputs = FixTaskInputs {
        span_names,
        chain_stage: req.chain_stage,
        broken_at: req.broken_at,
        include_paths_hint: patch_includes,
        emitters,
        direct_callers: direct,
        transitive_callers: transitive,
        affected_crates: affected,
        existing_tests,
        api_signature,
        api_public,
        crate_layer: None,
        d_metric: 0.0,
        freshness: freshness_label.clone(),
        known_crates: known,
    };
    let pack = assemble_fix_task(inputs, budget);
    warnings.extend(pack.warnings.iter().cloned());
    let mut payload = serde_json::to_value(&pack).unwrap_or(json!({}));
    let guard = apply_high_confidence_freshness_guard(&freshness_label, "build_fix_task");
    annotate_relationship_payload(&mut payload, &guard);
    warnings.extend(guard.warnings.iter().cloned());

    Ok(EnvelopeBuilder::new(started)
        .audit_tool("build_fix_task")
        .cost_class("bounded")
        .freshness(parse_freshness_label(&freshness_label))
        .partial(guard.partial || pack.estimated_tokens >= budget)
        .warnings(warnings)
        .success(payload))
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_analyzer::assemble_fix_task;

    #[test]
    fn composed_pack_smaller_than_five_envelopes() {
        let pack = assemble_fix_task(
            FixTaskInputs {
                span_names: vec!["app.x".into()],
                emitters: vec![SpanEmitter {
                    file: "crates/foo/src/lib.rs".into(),
                    name: "run".into(),
                    line: 10,
                    callers: vec!["a".into(), "b".into()],
                }],
                direct_callers: 4,
                transitive_callers: 12,
                affected_crates: vec!["foo".into(), "bar".into()],
                existing_tests: vec!["test_run".into()],
                api_signature: Some("pub fn run()".into()),
                api_public: true,
                freshness: "fresh".into(),
                include_paths_hint: vec!["crates/foo/src/".into()],
                known_crates: vec!["foo".into(), "bar".into(), "telemetry".into()],
                ..FixTaskInputs::default()
            },
            800,
        );
        assert!(pack.estimated_tokens < 5 * 800);
        assert!(!pack.suggested_forbidden_paths.is_empty());
    }
}
