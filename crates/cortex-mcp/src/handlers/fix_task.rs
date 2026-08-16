//! `build_fix_task`: compose span→symbol, impact, tests, and API contract into one pack.

use crate::contracts::EnvelopeBuilder;
use crate::handler::{CortexHandler, resolve_repo_scope};
use crate::intelligence::{
    ImpactGraphParams, PatchContextParams, ScopeFilters, annotate_relationship_payload,
    compute_api_contract, compute_impact_graph, compute_patch_context, compute_test_context,
    high_confidence_guard_for_scope, parse_freshness_label, repo_envelope_freshness,
};
use crate::requests::BuildFixTaskReq;
use cortex_analyzer::{
    Analyzer, ArchitectureAnalyzeOptions, ArchitectureAnalyzer, FixTaskInputs, ModuleGranularity,
    ProjectAnalysisContext, SpanEmitter, assemble_fix_task, crate_name_from_path,
    d_metric_for_module,
};
use cortex_graph::GraphClient;
use rmcp::ErrorData as McpError;
use rmcp::model::CallToolResult;
use serde_json::{Value, json};
use std::fs;
use std::path::Path;
use std::time::Instant;

#[derive(Debug, Default, PartialEq, Eq)]
struct ParsedBlast {
    direct: usize,
    transitive: usize,
    crates: Vec<String>,
    warnings: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ParsedTests {
    names: Vec<String>,
    warnings: Vec<String>,
}

#[derive(Debug, Default, PartialEq, Eq)]
struct ParsedSignature {
    signature: String,
    public: bool,
    warnings: Vec<String>,
}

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

fn blast_from_impact(payload: &Value) -> ParsedBlast {
    let Some(obj) = payload.as_object() else {
        return ParsedBlast {
            warnings: vec![
                "impact payload is not an object; blast radius was not measured".to_string(),
            ],
            ..ParsedBlast::default()
        };
    };
    let summary = obj.get("summary").and_then(Value::as_object);
    let direct = summary
        .and_then(|s| s.get("direct_callers"))
        .and_then(Value::as_u64);
    let transitive = summary
        .and_then(|s| s.get("transitive_callers"))
        .and_then(Value::as_u64);
    let mut warnings = Vec::new();
    if direct.is_none() || transitive.is_none() {
        warnings.push(
            "impact payload missing summary.direct_callers/transitive_callers; blast radius was not measured"
                .to_string(),
        );
    }
    let mut crates = Vec::new();
    for key in ["direct_callers", "transitive_callers"] {
        if let Some(arr) = obj.get(key).and_then(Value::as_array) {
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
    ParsedBlast {
        direct: direct.unwrap_or(0) as usize,
        transitive: transitive.unwrap_or(0) as usize,
        crates,
        warnings,
    }
}

fn tests_from_value(value: &Value) -> ParsedTests {
    let arr = match value {
        Value::Array(a) => a.clone(),
        other => match other.get("tests").and_then(Value::as_array) {
            Some(a) => a.clone(),
            None => {
                return ParsedTests {
                    warnings: vec![
                        "test context payload is not an array or {tests:[...]}; existing tests were not measured"
                            .to_string(),
                    ],
                    ..ParsedTests::default()
                };
            }
        },
    };
    let names: Vec<String> = arr
        .iter()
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
        .collect();
    let mut warnings = Vec::new();
    if names.is_empty() && !arr.is_empty() {
        warnings.push(
            "test context rows lacked test_name/name; existing tests were not measured".to_string(),
        );
    }
    ParsedTests { names, warnings }
}

fn signature_from_contract(value: &Value, fallback: &str) -> ParsedSignature {
    let Some(arr) = value.as_array() else {
        return ParsedSignature {
            signature: fallback.to_string(),
            public: false,
            warnings: vec![
                "api contract payload is not an array; signature was not measured".to_string(),
            ],
        };
    };
    let first = arr.first();
    let sig = first.and_then(|c| {
        c.get("signature_hint")
            .or_else(|| c.get("signature"))
            .and_then(Value::as_str)
    });
    let mut warnings = Vec::new();
    if sig.is_none() {
        warnings.push(
            "api contract rows lacked signature_hint/signature; signature was not measured"
                .to_string(),
        );
    }
    let signature = sig.unwrap_or(fallback).to_string();
    let public = signature.contains("pub ") || signature.starts_with("pub");
    ParsedSignature {
        signature,
        public,
        warnings,
    }
}

async fn measure_arch_d_metric(
    client: &GraphClient,
    repo_scope: &str,
    crate_layer: Option<&str>,
    include_hint: &[String],
    freshness: &str,
) -> (Option<String>, Option<f64>, Vec<String>) {
    let layer = crate_layer
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string);
    let mut warnings = Vec::new();
    if !freshness.eq_ignore_ascii_case("fresh") {
        warnings.push(format!(
            "arch_risk.d_metric not measured: index freshness is {freshness}"
        ));
        return (layer, None, warnings);
    }
    let Some(crate_name) = layer.clone() else {
        warnings.push(
            "arch_risk.d_metric not measured: no crate_layer from primary symbol".to_string(),
        );
        return (None, None, warnings);
    };
    let branch = cortex_core::GitOperations::new(Path::new(repo_scope))
        .get_current_branch()
        .ok();
    let context =
        match ProjectAnalysisContext::build(client.clone(), repo_scope.to_string(), branch).await {
            Ok(ctx) => ctx,
            Err(e) => {
                warnings.push(format!(
                    "arch_risk.d_metric not measured: architecture context failed: {e}"
                ));
                return (Some(crate_name), None, warnings);
            }
        };
    let include_paths = if include_hint.is_empty() {
        vec![format!("crates/{crate_name}")]
    } else {
        include_hint.to_vec()
    };
    let report = ArchitectureAnalyzer::from_context(context).analyze_with_options(
        ArchitectureAnalyzeOptions {
            include_path_prefixes: include_paths,
            exclude_path_prefixes: Vec::new(),
            top_n: 20,
            budget_tokens: 800,
            granularity: ModuleGranularity::Crate,
        },
    );
    warnings.extend(report.warnings.iter().cloned());
    match d_metric_for_module(&report.modules, &crate_name) {
        Some(distance) => (Some(crate_name), Some(distance), warnings),
        None => {
            warnings.push(format!(
                "arch_risk.d_metric not measured: no architecture row for crate {crate_name}"
            ));
            (Some(crate_name), None, warnings)
        }
    }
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
        let blast = blast_from_impact(&impact_payload);
        warnings.extend(blast.warnings.iter().cloned());
        direct = blast.direct;
        transitive = blast.transitive;
        affected = blast.crates;

        let tests_json = compute_test_context(&analyzer, &primary_name, 8).await;
        let parsed_tests = tests_from_value(&tests_json);
        warnings.extend(parsed_tests.warnings.iter().cloned());
        existing_tests = parsed_tests.names;

        let contracts = compute_api_contract(&analyzer, &primary_name, 3).await;
        let parsed_sig = signature_from_contract(&contracts, &primary_name);
        warnings.extend(parsed_sig.warnings.iter().cloned());
        api_signature = Some(parsed_sig.signature);
        api_public = parsed_sig.public;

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

    let crate_layer = emitters
        .first()
        .map(|e| crate_name_from_path(&e.file))
        .filter(|s| !s.is_empty());
    let (crate_layer, d_metric, arch_warnings) = measure_arch_d_metric(
        &client,
        &repo_scope,
        crate_layer.as_deref(),
        &include_hint,
        &freshness_label,
    )
    .await;
    warnings.extend(arch_warnings);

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
        crate_layer,
        d_metric,
        freshness: freshness_label.clone(),
        known_crates: known,
    };
    let pack = assemble_fix_task(inputs, budget);
    warnings.extend(pack.warnings.iter().cloned());
    let mut payload = serde_json::to_value(&pack).unwrap_or(json!({}));
    let guard = high_confidence_guard_for_scope(
        &client,
        &repo_scope,
        &include_hint,
        &freshness_label,
        "build_fix_task",
    )
    .await;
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
    use serde_json::json;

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

    fn realistic_impact_payload() -> Value {
        json!({
            "root": {"name": "handle_create_session", "symbol_type": "function"},
            "direct_callers": [
                {"caller": {"name": "ingress", "path": "crates/session-cp/src/ingress.rs"}}
            ],
            "transitive_callers": [
                {"caller": {"name": "retry", "path": "crates/session-up/src/retry.rs"}}
            ],
            "importers": [],
            "summary": {
                "direct_callers": 3,
                "transitive_callers": 11,
                "importers": 0,
                "dependents": 3,
                "blast_radius": "medium",
                "depth_used": 2,
                "budget_tokens": 500
            }
        })
    }

    #[test]
    fn blast_from_impact_reads_summary_and_caller_paths() {
        let parsed = blast_from_impact(&realistic_impact_payload());
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert_eq!(parsed.direct, 3);
        assert_eq!(parsed.transitive, 11);
        assert_eq!(parsed.crates, vec!["session-cp", "session-up"]);
    }

    #[test]
    fn blast_from_impact_unexpected_shape_warns_instead_of_silent_zero() {
        let parsed = blast_from_impact(&json!({"unexpected": true}));
        assert!(!parsed.warnings.is_empty(), "missing summary must warn");
        assert!(
            parsed.warnings.iter().any(|w| w.contains("not measured")),
            "{:?}",
            parsed.warnings
        );
        assert_eq!(parsed.direct, 0);
        assert_eq!(parsed.transitive, 0);
        assert!(parsed.crates.is_empty());
    }

    #[test]
    fn tests_from_value_reads_find_tests_for_rows() {
        let payload = json!([
            {
                "test_name": "create_ok",
                "path": "crates/session-cp/src/orchestrator.rs",
                "line": 90
            }
        ]);
        let parsed = tests_from_value(&payload);
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert_eq!(
            parsed.names,
            vec!["crates/session-cp/src/orchestrator.rs::create_ok"]
        );
    }

    #[test]
    fn tests_from_value_unexpected_shape_warns_instead_of_empty_success() {
        let parsed = tests_from_value(&json!({"foo": 1}));
        assert!(!parsed.warnings.is_empty());
        assert!(parsed.names.is_empty());
        assert!(
            parsed.warnings.iter().any(|w| w.contains("not measured")),
            "{:?}",
            parsed.warnings
        );
    }

    #[test]
    fn signature_from_contract_reads_signature_hint() {
        let payload = json!([{
            "symbol": "handle_create_session",
            "path": "crates/session-cp/src/orchestrator.rs",
            "signature_hint": "pub async fn handle_create_session(...)",
            "kind": "Function"
        }]);
        let parsed = signature_from_contract(&payload, "handle_create_session");
        assert!(parsed.warnings.is_empty(), "{:?}", parsed.warnings);
        assert_eq!(parsed.signature, "pub async fn handle_create_session(...)");
        assert!(parsed.public);
    }

    #[test]
    fn signature_from_contract_unexpected_shape_warns() {
        let parsed = signature_from_contract(&json!({"unexpected": true}), "fallback");
        assert!(!parsed.warnings.is_empty());
        assert_eq!(parsed.signature, "fallback");
        assert!(!parsed.public);
        assert!(
            parsed.warnings.iter().any(|w| w.contains("not measured")),
            "{:?}",
            parsed.warnings
        );
    }

    #[test]
    fn discover_workspace_crates_lists_directories() {
        let dir = tempfile::tempdir().unwrap();
        fs::create_dir_all(dir.path().join("crates/alpha")).unwrap();
        fs::create_dir_all(dir.path().join("crates/beta")).unwrap();
        fs::write(dir.path().join("crates/README"), "not a crate").unwrap();
        let names = discover_workspace_crates(dir.path());
        assert_eq!(names, vec!["alpha".to_string(), "beta".to_string()]);
    }
}
