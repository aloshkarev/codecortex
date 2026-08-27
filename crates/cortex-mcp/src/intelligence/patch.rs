//! Token-bounded patch context (shared by get_patch_context and A2A patch planner).

use super::filters::{ScopeFilters, path_matches_scope};
use super::impact_trust::{
    HighConfidenceClaims, HighConfidenceImpactGuard, annotate_relationship_payload,
};
use super::pack::{IntelligenceMeta, IntelligencePack, parse_freshness_label};
use super::types::{detect_intent, redact_secrets};
use super::{
    freshness::{high_confidence_guard_for_scope, repo_envelope_freshness},
    tool_router,
};
use cortex_analyzer::Analyzer;
use cortex_core::SearchKind;
use cortex_graph::GraphClient;
use serde_json::{Value, json};

#[derive(Debug, Clone)]
pub struct PatchContextParams {
    pub task: String,
    pub mode: Option<String>,
    pub budget_tokens: u32,
    pub scope: ScopeFilters,
}

#[derive(Debug, Clone)]
pub struct PatchContextData {
    pub mode: String,
    pub task: String,
    pub targets: Vec<Value>,
    pub contracts: Vec<Value>,
    pub likely_tests: Vec<Value>,
    pub estimated_tokens: usize,
    pub budget_tokens: u32,
    pub capsule_uri: String,
    pub summary: String,
    pub include_paths: Vec<String>,
}

pub async fn compute_patch_context(
    analyzer: &Analyzer,
    params: &PatchContextParams,
) -> PatchContextData {
    let mode = params
        .mode
        .clone()
        .unwrap_or_else(|| detect_intent(&params.task).to_string());
    let budget = params.budget_tokens;
    let rows = analyzer
        .find_code(&params.task, SearchKind::Pattern, None)
        .await
        .unwrap_or_default();

    let mut targets = Vec::new();
    let mut contracts = Vec::new();
    let mut target_names = Vec::new();
    let mut summary_parts = Vec::new();
    let mut estimated_tokens = 256usize;

    for row in rows.into_iter().take(20) {
        let Some(node) = row.get("n") else {
            continue;
        };
        let path = node.get("path").and_then(Value::as_str).unwrap_or_default();
        if !path_matches_scope(path, &params.scope) {
            continue;
        }
        let source = node
            .get("source")
            .and_then(Value::as_str)
            .unwrap_or_default();
        let excerpt = redact_secrets(&source.lines().take(8).collect::<Vec<_>>().join("\n"));
        estimated_tokens += excerpt.len() / 4 + 48;
        if estimated_tokens > budget as usize {
            break;
        }
        let name = node
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .to_string();
        if !name.is_empty() {
            target_names.push(name.clone());
            summary_parts.push(format!("{name} @ {path}"));
            if contracts.len() < 8 {
                contracts.push(json!({
                    "symbol": name,
                    "path": path,
                    "signature_hint": source.lines().next().unwrap_or_default(),
                    "contract_kind": node.get("kind").cloned().unwrap_or(Value::Null)
                }));
            }
        }
        targets.push(json!({
            "kind": node.get("kind").cloned().unwrap_or(Value::Null),
            "name": node.get("name").cloned().unwrap_or(Value::Null),
            "path": path,
            "line_number": node.get("line_number").cloned().unwrap_or(Value::Null),
            "context_kind": "target",
            "excerpt": excerpt,
            "why": "lexical match for patch task"
        }));
    }

    let mut likely_tests = Vec::new();
    for name in target_names.iter().take(5) {
        for test in analyzer
            .find_tests_for(name)
            .await
            .unwrap_or_default()
            .into_iter()
            .take(3)
        {
            likely_tests.push(test);
        }
    }

    let target_count = targets.len();
    let summary = if summary_parts.is_empty() {
        params.task.clone()
    } else {
        format!("{} ({} graph targets)", params.task, target_count)
    };

    let include_paths = if params.scope.include_paths.is_empty() {
        vec!["src".to_string()]
    } else {
        params.scope.include_paths.clone()
    };

    PatchContextData {
        mode,
        task: params.task.clone(),
        targets,
        contracts,
        likely_tests,
        estimated_tokens,
        budget_tokens: budget,
        capsule_uri: format!(
            "codecortex://session/capsule/{}?budget={budget}",
            uuid::Uuid::new_v4()
        ),
        summary,
        include_paths,
    }
}

pub fn patch_capsule_from_data(data: &PatchContextData) -> (String, String, Vec<String>) {
    (
        data.capsule_uri.clone(),
        data.summary.clone(),
        data.include_paths.clone(),
    )
}

pub fn patch_context_json(data: &PatchContextData) -> Value {
    json!({
        "mode": data.mode,
        "task": data.task,
        "targets": data.targets,
        "contracts": data.contracts,
        "likely_tests": data.likely_tests,
        "risks": ["verify index_status freshness before high-confidence edits"],
        "estimated_tokens": data.estimated_tokens,
        "budget_tokens": data.budget_tokens,
        "capsule_uri": data.capsule_uri,
        "summary": data.summary,
        "include_paths": data.include_paths,
    })
}

/// Stamp freshness trust. Stale withholds edit-oriented rows (same policy as
/// `get_impact_graph` blast-radius). Partial/unknown/warming keep rows and disclose.
pub fn apply_patch_freshness_policy(payload: &mut Value, guard: &HighConfidenceImpactGuard) {
    annotate_relationship_payload(payload, guard);
    if guard.claims != HighConfidenceClaims::Refused {
        return;
    }
    let Some(obj) = payload.as_object_mut() else {
        return;
    };
    obj.insert("targets".to_string(), json!([]));
    obj.insert("contracts".to_string(), json!([]));
    obj.insert("likely_tests".to_string(), json!([]));
    let label = obj
        .get("summary")
        .and_then(Value::as_str)
        .unwrap_or("patch context")
        .to_string();
    obj.insert(
        "summary".to_string(),
        json!(format!(
            "high-confidence patch pack refused ({label}); repair index before using targets/contracts"
        )),
    );
    let mut risks = obj
        .get("risks")
        .and_then(Value::as_array)
        .cloned()
        .unwrap_or_default();
    risks.push(json!("high_confidence_claims=refused"));
    obj.insert("risks".to_string(), json!(risks));
}

pub async fn build_patch_pack(
    client: &GraphClient,
    analyzer: &Analyzer,
    repo_path: &str,
    params: &PatchContextParams,
    workflow: Option<&str>,
) -> IntelligencePack {
    let data = compute_patch_context(analyzer, params).await;
    let (freshness_label, envelope_warnings) =
        repo_envelope_freshness(client, repo_path, &params.scope.include_paths)
            .await
            .unwrap_or_else(|_| ("unknown".to_string(), Vec::new()));
    let guard = high_confidence_guard_for_scope(
        client,
        repo_path,
        &params.scope.include_paths,
        &freshness_label,
        "get_patch_context",
    )
    .await;
    let mut warnings = envelope_warnings;
    warnings.extend(guard.warnings.iter().cloned());
    if freshness_label != "fresh" && guard.warnings.is_empty() {
        warnings.push(format!("index freshness is {freshness_label}"));
    }
    if data.estimated_tokens >= params.budget_tokens as usize {
        warnings.push("budget_exhausted_before_all_candidates".to_string());
    }
    let mut json_data = patch_context_json(&data);
    apply_patch_freshness_policy(&mut json_data, &guard);
    let mut pack = IntelligencePack::new(
        json_data,
        IntelligenceMeta {
            freshness: parse_freshness_label(&freshness_label),
            warnings,
            budget_tokens: params.budget_tokens,
            estimated_tokens: data.estimated_tokens,
            partial_response: guard.partial,
            suggested_next_tools: tool_router::next_tools(
                "get_patch_context",
                &IntelligencePack::new(Value::Null, IntelligenceMeta::default()),
                workflow,
                None,
            ),
            ..IntelligenceMeta::default()
        },
    )
    .with_tool("get_patch_context")
    .with_capsule_uri(data.capsule_uri.clone());
    pack.meta.suggested_next_tools =
        tool_router::next_tools("get_patch_context", &pack, workflow, None);
    pack
}

#[cfg(test)]
mod tests {
    use super::{PatchContextData, apply_patch_freshness_policy, patch_context_json};
    use crate::intelligence::apply_high_confidence_freshness_guard;
    use crate::intelligence::combine_graph_vector_labels;
    use cortex_core::ParseCompleteness;
    use serde_json::json;

    #[test]
    fn patch_pack_meta_fresh_graph_unknown_vector_is_partial() {
        let (label, _) = combine_graph_vector_labels("fresh", "unknown", "/repo");
        assert_eq!(label, "partial");
    }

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

    fn sample_payload() -> serde_json::Value {
        patch_context_json(&PatchContextData {
            mode: "feature".into(),
            task: "audit MCP tools".into(),
            targets: vec![json!({"name": "tool_names", "path": "crates/cortex-mcp/src/tools.rs"})],
            contracts: vec![json!({"symbol": "tool_names"})],
            likely_tests: vec![json!({"name": "oracles_cover_all_exported_tools"})],
            estimated_tokens: 400,
            budget_tokens: 4000,
            capsule_uri: "codecortex://session/capsule/test".into(),
            summary: "audit MCP tools (1 graph targets)".into(),
            include_paths: vec!["crates/cortex-mcp".into()],
        })
    }

    #[test]
    fn stale_patch_pack_refuses_and_withholds_edit_rows() {
        let guard =
            apply_high_confidence_freshness_guard("stale", "get_patch_context", &fully_parsed());
        let mut payload = sample_payload();
        apply_patch_freshness_policy(&mut payload, &guard);
        assert_eq!(payload["high_confidence_claims"], "refused");
        assert_eq!(payload["targets"], json!([]));
        assert_eq!(payload["contracts"], json!([]));
        assert_eq!(payload["likely_tests"], json!([]));
        assert_eq!(payload["task"], "audit MCP tools");
        assert!(
            payload["summary"]
                .as_str()
                .unwrap_or("")
                .contains("refused"),
            "summary={:?}",
            payload["summary"]
        );
    }

    #[test]
    fn fresh_patch_pack_keeps_targets() {
        let guard =
            apply_high_confidence_freshness_guard("fresh", "get_patch_context", &fully_parsed());
        let mut payload = sample_payload();
        apply_patch_freshness_policy(&mut payload, &guard);
        assert!(payload.get("high_confidence_claims").is_none());
        assert_eq!(payload["targets"].as_array().map(|a| a.len()), Some(1));
    }

    #[test]
    fn unknown_freshness_limits_without_dropping_rows() {
        let guard =
            apply_high_confidence_freshness_guard("unknown", "get_patch_context", &fully_parsed());
        let mut payload = sample_payload();
        apply_patch_freshness_policy(&mut payload, &guard);
        assert_eq!(payload["high_confidence_claims"], "limited");
        assert_eq!(payload["targets"].as_array().map(|a| a.len()), Some(1));
    }
}
