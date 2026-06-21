use std::path::{Path, PathBuf};

use crate::config::ProvisionStrategy;
use crate::render::RenderedTargets;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlanScope {
    Rules,
    Mcp,
    AgentDocs,
    SkillAssets,
    AgentAssets,
    MemoryBank,
    All,
}

#[derive(Debug, Clone)]
pub struct PlannedOperation {
    pub destination: PathBuf,
    pub preferred_source: Option<PathBuf>,
    pub content: Option<String>,
    pub strategy: ProvisionStrategy,
}

#[derive(Debug, Clone, Default)]
pub struct SyncPlan {
    pub operations: Vec<PlannedOperation>,
}

pub fn build_plan(
    project_root: &Path,
    global_root: &Path,
    strategy: ProvisionStrategy,
    rendered: &RenderedTargets,
) -> SyncPlan {
    build_plan_with_scopes(
        project_root,
        global_root,
        strategy,
        rendered,
        &[PlanScope::All],
    )
}

pub fn build_plan_with_scopes(
    project_root: &Path,
    global_root: &Path,
    strategy: ProvisionStrategy,
    rendered: &RenderedTargets,
    scopes: &[PlanScope],
) -> SyncPlan {
    let mut plan = SyncPlan::default();

    if scope_enabled(scopes, PlanScope::Rules) {
        for (name, content) in &rendered.cursor_rules {
            let rule_name = name.trim_end_matches(".mdc");
            let global_src = global_root.join(format!("instructions/global/{rule_name}.md"));
            let lang_src = global_root.join(format!("instructions/lang/{rule_name}.md"));
            let src = if global_src.exists() {
                global_src
            } else {
                lang_src
            };
            plan.operations.push(PlannedOperation {
                destination: project_root.join(".cursor/rules").join(name),
                preferred_source: Some(src),
                content: Some(content.clone()),
                strategy,
            });
        }
    }

    if scope_enabled(scopes, PlanScope::Mcp)
        && let Some(mcp) = &rendered.cursor_mcp_json
    {
        plan.operations.push(PlannedOperation {
            destination: project_root.join(".cursor/mcp.json"),
            preferred_source: None,
            content: Some(mcp.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }
    if scope_enabled(scopes, PlanScope::Rules)
        && let Some(rules) = &rendered.zed_rules
    {
        plan.operations.push(PlannedOperation {
            destination: project_root.join(".rules"),
            preferred_source: None,
            content: Some(rules.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }
    if scope_enabled(scopes, PlanScope::AgentDocs)
        && let Some(claude) = &rendered.claude_md
    {
        plan.operations.push(PlannedOperation {
            destination: project_root.join("CLAUDE.md"),
            preferred_source: None,
            content: Some(claude.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }
    if scope_enabled(scopes, PlanScope::AgentDocs)
        && let Some(gemini) = &rendered.gemini_md
    {
        plan.operations.push(PlannedOperation {
            destination: project_root.join("GEMINI.md"),
            preferred_source: None,
            content: Some(gemini.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }
    if scope_enabled(scopes, PlanScope::AgentDocs)
        && let Some(codex) = &rendered.codex_md
    {
        plan.operations.push(PlannedOperation {
            destination: project_root.join("AGENTS.md"),
            preferred_source: None,
            content: Some(codex.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }
    // grok: dedicated .grok/ guidance (Grok Build/CLI auto-discovers)
    if scope_enabled(scopes, PlanScope::AgentDocs)
        && let Some(g) = &rendered.grok_md
    {
        let grok_dir = project_root.join(".grok");
        plan.operations.push(PlannedOperation {
            destination: grok_dir.join("project-guidance.md"),
            preferred_source: None,
            content: Some(g.clone()),
            strategy: ProvisionStrategy::Copy,
        });
        // Also ensure root AGENTS.md for broad discovery (may be overwritten by codex if also selected; last wins or user merges)
        plan.operations.push(PlannedOperation {
            destination: project_root.join("AGENTS.md"),
            preferred_source: None,
            content: Some(g.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }
    if scope_enabled(scopes, PlanScope::AgentDocs)
        && let Some(h) = &rendered.hermes_md
    {
        plan.operations.push(PlannedOperation {
            destination: project_root.join("AGENTS.md"),
            preferred_source: None,
            content: Some(h.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }

    if scope_enabled(scopes, PlanScope::SkillAssets) {
        for (skill_id, skill_content) in &rendered.skill_assets {
            plan.operations.push(PlannedOperation {
                destination: project_root
                    .join(".ai-sync/skills")
                    .join(skill_id)
                    .join("SKILL.md"),
                preferred_source: Some(global_root.join("skills").join(skill_id).join("SKILL.md")),
                content: Some(skill_content.clone()),
                strategy,
            });
        }
    }
    if scope_enabled(scopes, PlanScope::AgentAssets) {
        for (agent_id, agent_content) in &rendered.agent_assets {
            plan.operations.push(PlannedOperation {
                destination: project_root
                    .join(".ai-sync/agents")
                    .join(format!("{agent_id}.md")),
                preferred_source: Some(global_root.join("agents").join(format!("{agent_id}.md"))),
                content: Some(agent_content.clone()),
                strategy,
            });
        }
    }
    if scope_enabled(scopes, PlanScope::MemoryBank)
        && let Some(memory_bank) = &rendered.memory_bank_mdc
    {
        let destination = rendered
            .memory_bank_path
            .as_ref()
            .map(|path| project_root.join(path))
            .unwrap_or_else(|| project_root.join(".cursor/rules/init_memory_bank.mdc"));
        plan.operations.push(PlannedOperation {
            destination,
            preferred_source: None,
            content: Some(memory_bank.clone()),
            strategy: ProvisionStrategy::Copy,
        });
    }

    plan
}

fn scope_enabled(scopes: &[PlanScope], scope: PlanScope) -> bool {
    scopes.contains(&PlanScope::All) || scopes.contains(&scope)
}
