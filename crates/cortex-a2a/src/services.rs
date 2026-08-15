//! Optional MCP/graph services injected by `cortex-mcp` to avoid circular deps.

use crate::envelope::A2aEnvelope;
use crate::payload::RiskLevel;
use anyhow::Result;
use async_trait::async_trait;
use serde_json::{Value, json};
use std::sync::Arc;

/// Scoped request context for graph-backed intelligence (MCP + A2A parity).
#[derive(Debug, Clone)]
pub struct IntelligenceRequest {
    pub task: String,
    pub include_paths: Vec<String>,
    pub exclude_paths: Vec<String>,
    pub target_symbol: Option<String>,
    pub source_branch: Option<String>,
    pub target_branch: Option<String>,
    pub mode: Option<String>,
    pub budget_tokens: u32,
    pub repo_path: Option<String>,
    pub target_path: Option<String>,
    pub workflow: Option<String>,
}

impl IntelligenceRequest {
    pub fn from_role_context(ctx: &crate::runtime::RoleContext) -> Self {
        Self {
            task: ctx.task.clone(),
            include_paths: ctx.include_paths.clone(),
            exclude_paths: ctx.exclude_paths.clone(),
            target_symbol: ctx.target_symbol.clone(),
            source_branch: ctx.source_branch.clone(),
            target_branch: ctx.target_branch.clone(),
            mode: ctx.mode.clone(),
            budget_tokens: ctx.budget_tokens,
            repo_path: ctx.repo_root.as_ref().map(|p| p.display().to_string()),
            target_path: Some(ctx.target_path()),
            workflow: None,
        }
    }

    pub fn with_workflow(mut self, workflow: impl Into<String>) -> Self {
        self.workflow = Some(workflow.into());
        self
    }

    pub fn target_path_or_default(&self) -> String {
        self.target_path
            .clone()
            .or_else(|| self.include_paths.first().cloned())
            .unwrap_or_else(|| "src/lib.rs".to_string())
    }
}

/// MCP tools a host agent should call after spawning a workflow session.
pub fn spawn_tool_hints(workflow: &str) -> Vec<String> {
    match workflow {
        "consensus_review" => vec![
            "get_patch_context".to_string(),
            "get_impact_graph".to_string(),
            "get_delta_context".to_string(),
        ],
        "patch_plan" => vec![
            "get_patch_context".to_string(),
            "get_api_contract".to_string(),
            "get_test_context".to_string(),
        ],
        "impact_review" => vec![
            "get_impact_graph".to_string(),
            "find_all_usages".to_string(),
            "analyze_code_relationships".to_string(),
        ],
        "pr_review" => vec![
            "get_delta_context".to_string(),
            "pr_review".to_string(),
            "get_impact_graph".to_string(),
        ],
        "closed_loop_sdd" => vec![
            "build_fix_task".to_string(),
            "index_status".to_string(),
            "check_health".to_string(),
        ],
        _ => vec!["get_patch_context".to_string()],
    }
}

/// Patch planning context returned to A2A workflows.
#[derive(Debug, Clone)]
pub struct PatchContextCapsule {
    pub capsule_uri: String,
    pub summary: String,
    pub include_paths: Vec<String>,
    pub freshness: String,
    pub warnings: Vec<String>,
    pub suggested_next_tools: Vec<String>,
    pub data_json: Option<Value>,
}

/// Impact analysis summary for consensus review.
#[derive(Debug, Clone)]
pub struct ImpactSummary {
    pub target: String,
    pub risk_level: RiskLevel,
    pub summary: String,
    pub has_cycle_risk: bool,
    pub freshness: String,
    pub warnings: Vec<String>,
    pub suggested_next_tools: Vec<String>,
    pub data_json: Option<Value>,
}

/// Validation outcome from `cargo check` or similar.
#[derive(Debug, Clone)]
pub struct ValidationSummary {
    pub passed: bool,
    pub summary: String,
}

/// API contract hints for analyzer roles.
#[derive(Debug, Clone)]
pub struct ApiContractSummary {
    pub symbol: String,
    pub contracts_json: Value,
}

/// Test context for validator / patch workflows.
#[derive(Debug, Clone)]
pub struct TestContextSummary {
    pub symbol: String,
    pub tests_json: Value,
}

/// Branch delta context for PR workflows.
#[derive(Debug, Clone)]
pub struct DeltaContextSummary {
    pub source_branch: String,
    pub target_branch: String,
    pub delta_json: Value,
}

/// Structured PR review pack for hub workflows.
#[derive(Debug, Clone)]
pub struct PrReviewSummary {
    pub capsule_uri: String,
    pub impact_summary: String,
    pub risk_level: String,
    pub delta_json: Value,
    pub status_hint: String,
    pub freshness: String,
    pub warnings: Vec<String>,
    pub suggested_next_tools: Vec<String>,
    pub data_json: Option<Value>,
}

/// Context capsule for NL discovery workflows.
#[derive(Debug, Clone)]
pub struct ContextCapsuleSummary {
    pub query: String,
    pub item_count: usize,
    pub freshness: String,
    pub warnings: Vec<String>,
    pub suggested_next_tools: Vec<String>,
    pub data_json: Value,
}

/// Index freshness label for spawn responses.
#[derive(Debug, Clone)]
pub struct IndexFreshnessLabel {
    pub label: String,
}

/// Facade implemented by `cortex-mcp` for real role runners.
#[async_trait]
pub trait A2aServices: Send + Sync {
    async fn index_freshness_for_paths(&self, paths: &[String]) -> Result<IndexFreshnessLabel>;

    async fn get_patch_context(&self, req: &IntelligenceRequest) -> Result<PatchContextCapsule>;

    async fn analyze_impact(&self, req: &IntelligenceRequest) -> Result<ImpactSummary>;

    async fn validate_build(&self, repo_root: Option<&str>) -> Result<ValidationSummary>;

    async fn get_api_contract(
        &self,
        symbol: &str,
        budget_tokens: u32,
    ) -> Result<ApiContractSummary>;

    async fn get_test_context(
        &self,
        symbol: &str,
        budget_tokens: u32,
    ) -> Result<TestContextSummary>;

    async fn get_delta_context(&self, req: &IntelligenceRequest) -> Result<DeltaContextSummary>;

    async fn get_pr_review_summary(&self, req: &IntelligenceRequest) -> Result<PrReviewSummary>;

    async fn get_context_capsule(
        &self,
        req: &IntelligenceRequest,
        query: &str,
    ) -> Result<ContextCapsuleSummary>;

    async fn publish_graph_mutation(
        &self,
        session_id: &str,
        conversation_id: &str,
        affected_files: Vec<String>,
    ) -> Result<()>;
}

pub type SharedA2aServices = Arc<dyn A2aServices>;

/// No-op services for tests and stdio-only hubs.
///
/// Returns `unknown` freshness and stub impact summaries so runners can detect
/// degraded mode via [`is_impact_stub`]. Real graph-backed intelligence is
/// provided by `cortex-mcp::McpA2aServices`.
pub struct NullA2aServices;

#[async_trait]
impl A2aServices for NullA2aServices {
    async fn index_freshness_for_paths(&self, _paths: &[String]) -> Result<IndexFreshnessLabel> {
        Ok(IndexFreshnessLabel {
            label: "unknown".to_string(),
        })
    }

    async fn get_patch_context(&self, req: &IntelligenceRequest) -> Result<PatchContextCapsule> {
        Ok(PatchContextCapsule {
            capsule_uri: format!("codecortex://session/in-memory/{}", uuid::Uuid::new_v4()),
            summary: req.task.clone(),
            include_paths: req.include_paths.clone(),
            freshness: "unknown".to_string(),
            warnings: Vec::new(),
            suggested_next_tools: spawn_tool_hints(req.workflow.as_deref().unwrap_or("patch_plan")),
            data_json: None,
        })
    }

    async fn analyze_impact(&self, req: &IntelligenceRequest) -> Result<ImpactSummary> {
        Ok(ImpactSummary {
            target: req.target_path_or_default(),
            risk_level: RiskLevel::Low,
            summary: "null services: no graph analysis".to_string(),
            has_cycle_risk: false,
            freshness: "unknown".to_string(),
            warnings: Vec::new(),
            suggested_next_tools: spawn_tool_hints("impact_review"),
            data_json: None,
        })
    }

    async fn validate_build(&self, _repo_root: Option<&str>) -> Result<ValidationSummary> {
        Ok(ValidationSummary {
            passed: true,
            summary: "skipped (null services)".to_string(),
        })
    }

    async fn get_api_contract(
        &self,
        symbol: &str,
        _budget_tokens: u32,
    ) -> Result<ApiContractSummary> {
        Ok(ApiContractSummary {
            symbol: symbol.to_string(),
            contracts_json: Value::Array(vec![]),
        })
    }

    async fn get_test_context(
        &self,
        symbol: &str,
        _budget_tokens: u32,
    ) -> Result<TestContextSummary> {
        Ok(TestContextSummary {
            symbol: symbol.to_string(),
            tests_json: Value::Array(vec![]),
        })
    }

    async fn get_delta_context(&self, req: &IntelligenceRequest) -> Result<DeltaContextSummary> {
        Ok(DeltaContextSummary {
            source_branch: req
                .source_branch
                .clone()
                .unwrap_or_else(|| "HEAD".to_string()),
            target_branch: req
                .target_branch
                .clone()
                .unwrap_or_else(|| "main".to_string()),
            delta_json: json!({"warnings": ["null services: no delta context"]}),
        })
    }

    async fn get_pr_review_summary(&self, req: &IntelligenceRequest) -> Result<PrReviewSummary> {
        Ok(PrReviewSummary {
            capsule_uri: format!("codecortex://session/in-memory/{}", uuid::Uuid::new_v4()),
            impact_summary: req.task.clone(),
            risk_level: "low".to_string(),
            delta_json: json!({
                "source_branch": req.source_branch,
                "target_branch": req.target_branch,
                "include_paths": req.include_paths,
            }),
            status_hint: "review".to_string(),
            freshness: "unknown".to_string(),
            warnings: Vec::new(),
            suggested_next_tools: spawn_tool_hints("pr_review"),
            data_json: None,
        })
    }

    async fn get_context_capsule(
        &self,
        req: &IntelligenceRequest,
        query: &str,
    ) -> Result<ContextCapsuleSummary> {
        Ok(ContextCapsuleSummary {
            query: query.to_string(),
            item_count: 0,
            freshness: "unknown".to_string(),
            warnings: vec!["null services: no context capsule".to_string()],
            suggested_next_tools: vec!["get_patch_context".to_string()],
            data_json: json!({"query": query, "task": req.task}),
        })
    }

    async fn publish_graph_mutation(
        &self,
        _session_id: &str,
        _conversation_id: &str,
        _affected_files: Vec<String>,
    ) -> Result<()> {
        Ok(())
    }
}

/// Record an envelope on the blackboard when a writer is available.
pub async fn blackboard_from_envelope(
    writer: Option<&dyn cortex_core::A2aBlackboard>,
    session_id: &str,
    envelope: &A2aEnvelope,
) -> Result<()> {
    let Some(writer) = writer else {
        return Ok(());
    };
    use chrono::Utc;
    use cortex_core::{AgentInsightRecord, insight_id};

    match &envelope.payload {
        crate::payload::A2aPayload::GraphMutationSignal {
            event_type,
            affected_files,
        } => {
            let conversation_id = envelope.conversation_id.to_string();
            for path in affected_files {
                writer
                    .write_mutation_hint(session_id, &conversation_id, path, event_type)
                    .await?;
            }
            return Ok(());
        }
        crate::payload::A2aPayload::FinalResult { data } => {
            let status = data
                .get("status")
                .and_then(|v| v.as_str())
                .unwrap_or("unknown")
                .to_string();
            let role = envelope.sender.as_str().to_string();
            let id = insight_id(session_id, &role, "", &status);
            let insight = AgentInsightRecord {
                id,
                session_id: session_id.to_string(),
                conversation_id: envelope.conversation_id.to_string(),
                role,
                summary: status,
                target_qualified_name: String::new(),
                risk_level: "low".to_string(),
                suggested_action: "final_result".to_string(),
                created_at: Utc::now(),
            };
            writer.write_insight(&insight).await?;
            return Ok(());
        }
        crate::payload::A2aPayload::TaskDelegation {
            task_description,
            context_capsule_uri,
        } => {
            let role = envelope.sender.as_str().to_string();
            let id = insight_id(session_id, &role, context_capsule_uri, task_description);
            let insight = AgentInsightRecord {
                id,
                session_id: session_id.to_string(),
                conversation_id: envelope.conversation_id.to_string(),
                role,
                summary: task_description.clone(),
                target_qualified_name: context_capsule_uri.clone(),
                risk_level: "low".to_string(),
                suggested_action: "task_delegation".to_string(),
                created_at: Utc::now(),
            };
            writer.write_insight(&insight).await?;
            return Ok(());
        }
        crate::payload::A2aPayload::StrategyProposal {
            estimated_complexity,
            required_sub_nodes,
        } => {
            let role = envelope.sender.as_str().to_string();
            let summary = format!(
                "complexity={estimated_complexity} nodes={}",
                required_sub_nodes.join(",")
            );
            let id = insight_id(session_id, &role, "", &summary);
            let insight = AgentInsightRecord {
                id,
                session_id: session_id.to_string(),
                conversation_id: envelope.conversation_id.to_string(),
                role,
                summary,
                target_qualified_name: required_sub_nodes.join(","),
                risk_level: if *estimated_complexity > 5 {
                    "high".to_string()
                } else {
                    "low".to_string()
                },
                suggested_action: "strategy_proposal".to_string(),
                created_at: Utc::now(),
            };
            writer.write_insight(&insight).await?;
            return Ok(());
        }
        _ => {}
    }

    let (summary, target, risk, action, role) = match &envelope.payload {
        crate::payload::A2aPayload::CodeInsight {
            summary,
            target_qualified_name,
            risk_level,
            suggested_action,
        } => (
            summary.clone(),
            target_qualified_name.clone(),
            format!("{:?}", risk_level).to_lowercase(),
            suggested_action.clone(),
            envelope.sender.as_str().to_string(),
        ),
        crate::payload::A2aPayload::Reject { reason } => (
            reason.clone(),
            String::new(),
            "high".to_string(),
            "reject".to_string(),
            envelope.sender.as_str().to_string(),
        ),
        crate::payload::A2aPayload::Accept => (
            "accepted".to_string(),
            String::new(),
            "low".to_string(),
            "accept".to_string(),
            envelope.sender.as_str().to_string(),
        ),
        _ => return Ok(()),
    };

    let id = insight_id(session_id, &role, &target, &summary);
    let insight = AgentInsightRecord {
        id,
        session_id: session_id.to_string(),
        conversation_id: envelope.conversation_id.to_string(),
        role,
        summary,
        target_qualified_name: target,
        risk_level: risk,
        suggested_action: action,
        created_at: Utc::now(),
    };
    writer.write_insight(&insight).await?;
    Ok(())
}

/// Extract final JSON from workflow envelopes.
pub fn final_result_from_events(events: &[A2aEnvelope]) -> Option<Value> {
    events.iter().find_map(|e| {
        if let crate::payload::A2aPayload::FinalResult { data } = &e.payload {
            Some(data.clone())
        } else {
            None
        }
    })
}

/// Builds a machine-to-machine A2A prompt following the strict "YAML + XML" + "Procedural English" guidelines.
/// This enforces zero anthropomorphism, strict schemas, boundary demarcation, stateless context, and programmatic error handling.
/// Used by orchestrators (host or gateway) to delegate to sub-agents in a parseable, injection-safe way.
pub fn build_structured_a2a_prompt(
    task_id: &str,
    agent_role: &str,
    execution_directives: &[&str],
    constraints: &[&str],
    output_schema_contract: &str, // Pre-serialized YAML/JSON schema block
    input_payload: &str,
) -> String {
    let directives_block: String = execution_directives
        .iter()
        .map(|d| format!("  - \"{}\"", d))
        .collect::<Vec<_>>()
        .join("\n");

    let constraints_block: String = constraints
        .iter()
        .map(|c| format!("  - \"{}\"", c))
        .collect::<Vec<_>>()
        .join("\n");

    let ts = chrono::Utc::now().format("%Y-%m-%dT%H:%M:%SZ");

    format!(
        r#"---
system_metadata:
  task_id: "{}"
  agent_role: "{}"
  timestamp: "{}"

execution_directives:
{}

constraints:
{}

output_schema_contract:
{}

input_payload: |
  <input_payload>
{}
  </input_payload>
---
"#,
        task_id,
        agent_role,
        ts,
        directives_block,
        constraints_block,
        output_schema_contract,
        input_payload
    )
}

/// Example schema for a triage-like response (adapt per role: analyzer, patch_planner, etc.).
pub fn example_triage_output_schema() -> &'static str {
    r#"  type: "object"
  required: ["task_id", "status", "intent_category", "churn_risk_score", "account_id"]
  properties:
    task_id: { type: "string", const: "TRG-7742-ALPHA" }
    status: { type: "string", enum: ["SUCCESS", "FAILED"] }
    intent_category: { type: "string", enum: ["billing", "technical", "sales", "other"] }
    churn_risk_score: { type: "number" }
    account_id: { type: ["string", "null"] }"#
}

/// Example output schema contract for patch_plan workflow (strict for machine parsing by orchestrator).
pub fn example_patch_plan_schema() -> &'static str {
    r#"  type: "object"
  required: ["task_id", "status", "plan_steps", "risk_level", "suggested_tests", "target_symbols"]
  properties:
    task_id: { type: "string" }
    status: { type: "string", enum: ["SUCCESS", "FAILED"] }
    plan_steps:
      type: "array"
      items:
        type: "object"
        properties:
          step: { type: "integer" }
          action: { type: "string" }
          target: { type: "string" }
    risk_level: { type: "string", enum: ["low", "medium", "high", "critical"] }
    suggested_tests: { type: "array", items: { type: "string" } }
    target_symbols: { type: "array", items: { type: "string" } }"#
}

/// Returns true if the task_description uses the structured M2M YAML+XML form.
pub fn is_structured_a2a_prompt(s: &str) -> bool {
    let t = s.trim_start();
    t.starts_with("---") || t.contains("<input_payload>")
}

/// Extracts the content inside <input_payload>...</input_payload> when present (M2M contract).
/// Falls back to the original description for plain-text or legacy delegations.
/// Runners use this to obtain clean task input while preserving the full YAML for audit.
pub fn extract_input_payload(task_description: &str) -> String {
    if let Some(start) = task_description.find("<input_payload>") {
        let after = &task_description[start + "<input_payload>".len()..];
        if let Some(end_rel) = after.find("</input_payload>") {
            let inner = &after[..end_rel];
            let cleaned = inner.trim();
            if !cleaned.is_empty() {
                return cleaned.to_string();
            }
        }
    }
    // Also support a YAML input_payload: | block at top level (simple heuristic without full parser)
    if task_description.trim_start().starts_with("---")
        && let Some(ipos) = task_description.find("input_payload:")
    {
        let after = &task_description[ipos + "input_payload:".len()..];
        // Look for the next | or content until next top level key or ---
        let lines: Vec<&str> = after.lines().collect();
        let mut collected = Vec::new();
        let mut in_block = false;
        for line in lines {
            let l = line.trim_start();
            if !in_block && (l.starts_with('|') || l.starts_with('>')) {
                in_block = true;
                continue;
            }
            if in_block {
                if l.starts_with("---")
                    || (l.contains(':')
                        && !l.starts_with(' ')
                        && !l.starts_with('\t')
                        && !l.is_empty()
                        && !l.starts_with('-'))
                {
                    break;
                }
                // strip one leading indent
                let stripped = l.strip_prefix("  ").unwrap_or(l);
                collected.push(stripped);
            }
        }
        let joined = collected.join("\n").trim().to_string();
        if !joined.is_empty() && !joined.starts_with("system_metadata") {
            return joined.to_string();
        }
    }
    task_description.to_string()
}

/// Example schema for analyzer CodeInsight (strict contract).
pub fn example_analyzer_schema() -> &'static str {
    r#"  type: "object"
  required: ["task_id", "status", "summary", "target_qualified_name", "risk_level", "suggested_action"]
  properties:
    task_id: { type: "string" }
    status: { type: "string", enum: ["SUCCESS", "FAILED"] }
    summary: { type: "string" }
    target_qualified_name: { type: "string" }
    risk_level: { type: "string", enum: ["low", "medium", "high", "critical"] }
    suggested_action: { type: "string" }"#
}

/// Example schema for PR reviewer CodeInsight + Accept/Reject (strict).
pub fn example_pr_reviewer_schema() -> &'static str {
    r#"  type: "object"
  required: ["task_id", "status", "summary", "risk_level", "suggested_action", "accept"]
  properties:
    task_id: { type: "string" }
    status: { type: "string", enum: ["SUCCESS", "FAILED"] }
    summary: { type: "string" }
    risk_level: { type: "string", enum: ["low", "medium", "high", "critical"] }
    suggested_action: { type: "string" }
    accept: { type: "boolean" }"#
}

/// Example schema for validator (CodeInsight + Accept/Reject signals).
pub fn example_validator_schema() -> &'static str {
    r#"  type: "object"
  required: ["task_id", "status", "summary", "risk_level", "suggested_action"]
  properties:
    task_id: { type: "string" }
    status: { type: "string", enum: ["SUCCESS", "FAILED"] }
    summary: { type: "string" }
    risk_level: { type: "string", enum: ["low", "medium", "high", "critical"] }
    suggested_action: { type: "string" }"#
}

/// Lightweight schema for indexer signals (GraphMutation / progress).
pub fn example_indexer_schema() -> &'static str {
    r#"  type: "object"
  required: ["task_id", "status", "affected_files", "freshness"]
  properties:
    task_id: { type: "string" }
    status: { type: "string", enum: ["SUCCESS", "FAILED"] }
    affected_files: { type: "array", items: { type: "string" } }
    freshness: { type: "string" }"#
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_build_and_extract_roundtrip() {
        let prompt = build_structured_a2a_prompt(
            "T-1",
            "patch_planner",
            &["PARSE", "PLAN"],
            &["STRICT"],
            example_patch_plan_schema(),
            "task: fix foo\npaths: [\"src/lib.rs\"]",
        );
        assert!(is_structured_a2a_prompt(&prompt));
        let extracted = extract_input_payload(&prompt);
        assert!(extracted.contains("fix foo"));
        assert!(!extracted.contains("system_metadata")); // clean input only
    }

    #[test]
    fn test_extract_fallback_plain() {
        let plain = "just do the thing for symbol bar";
        assert!(!is_structured_a2a_prompt(plain));
        assert_eq!(extract_input_payload(plain), plain);
    }

    #[test]
    fn schemas_are_non_empty() {
        // Verify the role-specific schema contracts have the expected structural content
        // (used by build_structured_a2a_prompt for M2M delegations).
        assert!(example_analyzer_schema().contains("risk_level"));
        assert!(example_analyzer_schema().contains("suggested_action"));
        assert!(example_pr_reviewer_schema().contains("accept"));
        assert!(example_validator_schema().contains("risk_level"));
        assert!(example_indexer_schema().contains("affected_files"));
        assert!(example_analyzer_schema().len() > 20);
    }
}
