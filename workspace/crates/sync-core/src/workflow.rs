use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::activation::{ResolvedActivation, resolve_activation};
use crate::config::{
    ApplyState, ProjectManifest, load_project_manifest, save_project_manifest, save_state,
};
use crate::detect::detect_languages;
use crate::error::{Result, SyncError};
use crate::fs::{FileSystem, RealFileSystem};
use crate::planner::{PlanScope, SyncPlan, build_plan, build_plan_with_scopes};
use crate::provision::{apply_plan, diff_plan, doctor, rollback};
use crate::render::{TargetInclusion, render_targets};

#[derive(Clone)]
pub struct SyncContext {
    pub project_root: PathBuf,
    pub global_root: PathBuf,
    pub fs: Arc<dyn FileSystem>,
}

impl std::fmt::Debug for SyncContext {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("SyncContext")
            .field("project_root", &self.project_root)
            .field("global_root", &self.global_root)
            .finish()
    }
}

impl SyncContext {
    pub fn new(project_root: impl Into<PathBuf>, global_root: impl Into<PathBuf>) -> Self {
        Self {
            project_root: project_root.into(),
            global_root: global_root.into(),
            fs: Arc::new(RealFileSystem),
        }
    }

    pub fn with_fs(mut self, fs: Arc<dyn FileSystem>) -> Self {
        self.fs = fs;
        self
    }
}

pub fn init_manifest(project_root: &Path, project_name: Option<String>) -> Result<()> {
    let manifest = ProjectManifest {
        project_name,
        ..ProjectManifest::default()
    };
    save_project_manifest(project_root, &manifest)
}

pub fn prepare_plan(ctx: &SyncContext) -> Result<(ProjectManifest, SyncPlan)> {
    prepare_plan_with_profiles(ctx, &[])
}

pub fn prepare_plan_with_profiles(
    ctx: &SyncContext,
    cli_profiles: &[String],
) -> Result<(ProjectManifest, SyncPlan)> {
    prepare_plan_with_profiles_and_scopes(ctx, cli_profiles, &[PlanScope::All])
}

pub fn prepare_plan_with_profiles_and_scopes(
    ctx: &SyncContext,
    cli_profiles: &[String],
    scopes: &[PlanScope],
) -> Result<(ProjectManifest, SyncPlan)> {
    let manifest = load_project_manifest(&ctx.project_root)?;
    let ResolvedActivation {
        effective_manifest,
        unknown_mcp_servers,
        unknown_skills,
        unknown_agents,
    } = resolve_activation(&ctx.global_root, &manifest, cli_profiles)?;
    if !unknown_mcp_servers.is_empty() || !unknown_skills.is_empty() || !unknown_agents.is_empty() {
        return Err(SyncError::InvalidConfig(format!(
            "unknown activation ids: mcp={unknown_mcp_servers:?}, skills={unknown_skills:?}, agents={unknown_agents:?}"
        )));
    }
    // Phase 2: can pass index_langs from CodeCortex ProjectProfile here for autoconfig bridge
    let langs = detect_languages(&ctx.project_root, &effective_manifest);
    let rendered = render_targets(
        ctx.fs.as_ref(),
        &ctx.project_root,
        &ctx.global_root,
        &effective_manifest,
        &langs,
        TargetInclusion {
            cursor: effective_manifest.targets.cursor,
            zed: effective_manifest.targets.zed,
            cli: effective_manifest.targets.cli,
            codex: effective_manifest.targets.codex,
            grok: effective_manifest.targets.grok,
            hermes: effective_manifest.targets.hermes,
            gemini: effective_manifest.targets.gemini,
        },
    )?;
    let plan = if scopes.contains(&PlanScope::All) {
        build_plan(
            &ctx.project_root,
            &ctx.global_root,
            effective_manifest.provisioning.strategy,
            &rendered,
        )
    } else {
        build_plan_with_scopes(
            &ctx.project_root,
            &ctx.global_root,
            effective_manifest.provisioning.strategy,
            &rendered,
            scopes,
        )
    };
    Ok((effective_manifest, plan))
}

pub fn run_apply(ctx: &SyncContext) -> Result<ApplyState> {
    let (_, plan) = prepare_plan(ctx)?;
    let state = apply_plan(ctx.fs.as_ref(), &plan)?;
    save_state(&ctx.project_root, &state)?;
    Ok(state)
}

pub fn run_apply_with_profiles(ctx: &SyncContext, cli_profiles: &[String]) -> Result<ApplyState> {
    let (_, plan) = prepare_plan_with_profiles(ctx, cli_profiles)?;
    let state = apply_plan(ctx.fs.as_ref(), &plan)?;
    save_state(&ctx.project_root, &state)?;
    Ok(state)
}

pub fn run_diff(ctx: &SyncContext) -> Result<Vec<String>> {
    let (_, plan) = prepare_plan(ctx)?;
    diff_plan(ctx.fs.as_ref(), &plan)
}

pub fn run_diff_with_profiles(ctx: &SyncContext, cli_profiles: &[String]) -> Result<Vec<String>> {
    let (_, plan) = prepare_plan_with_profiles(ctx, cli_profiles)?;
    diff_plan(ctx.fs.as_ref(), &plan)
}

pub fn run_doctor(ctx: &SyncContext) -> Result<Vec<String>> {
    let (_, plan) = prepare_plan(ctx)?;
    doctor(ctx.fs.as_ref(), &plan)
}

pub fn run_doctor_with_profiles(ctx: &SyncContext, cli_profiles: &[String]) -> Result<Vec<String>> {
    let (_, plan) = prepare_plan_with_profiles(ctx, cli_profiles)?;
    doctor(ctx.fs.as_ref(), &plan)
}

pub fn run_rollback(ctx: &SyncContext) -> Result<()> {
    let state = crate::config::load_state(&ctx.project_root)?;
    rollback(ctx.fs.as_ref(), &ctx.project_root, &state)
}
