//! Agent pack resolution and installation for Cursor / Claude Code workspaces.
//!
//! Copies or symlinks skills, subagents, hooks, rules, and MCP JSON from a packaged
//! layout (`plugin/codecortex`) into a target repository.

use cortex_core::ProjectProfile;
use serde::Serialize;
use serde_json::json;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const BACKUP_SUFFIX: &str = ".bak.codecortex";
const PACK_RELATIVE: &str = "plugin/codecortex";
const SHARE_RELATIVE: &str = "share/codecortex-agent-pack";

/// Result of installing the agent pack into a repository.
#[derive(Debug, Clone, Serialize)]
pub struct AgentPackInstallResult {
    pub agent_pack_root: String,
    pub installed: Vec<String>,
    pub skipped: Vec<String>,
    pub backed_up: Vec<String>,
    pub warnings: Vec<String>,
}

/// Options controlling agent pack installation.
#[derive(Debug, Clone)]
pub struct AgentPackInstallOptions {
    pub repo_path: PathBuf,
    pub pack_root: PathBuf,
    pub overwrite: bool,
    pub non_interactive: bool,
    pub install_skills: bool,
    pub install_agents: bool,
    pub install_hooks: bool,
    pub install_rules: bool,
    pub install_mcp: bool,
    pub install_cursor_mcp: bool,
    pub mcp_command: String,
    /// Optional profile from index used to customize selection/guidance (future: selective copy).
    pub profile: Option<ProjectProfile>,
    /// Target platforms (e.g. ["cursor", "grok"]). Used to decide which guidance files to render.
    pub targets: Option<Vec<String>>,
}

impl AgentPackInstallOptions {
    pub fn for_repo(repo_path: impl AsRef<Path>, pack_root: impl AsRef<Path>) -> Self {
        Self {
            repo_path: repo_path.as_ref().to_path_buf(),
            pack_root: pack_root.as_ref().to_path_buf(),
            overwrite: false,
            non_interactive: false,
            install_skills: true,
            install_agents: true,
            install_hooks: true,
            install_rules: true,
            install_mcp: true,
            install_cursor_mcp: true,
            mcp_command: default_mcp_command(),
            profile: None,
            targets: None,
        }
    }
}

/// Resolve the agent pack root directory.
pub fn resolve_agent_pack(repo_path: &Path, override_root: Option<&Path>) -> Option<PathBuf> {
    if let Some(root) = override_root {
        let p = root.to_path_buf();
        if pack_layout_valid(&p) {
            return Some(p);
        }
        return None;
    }

    if let Ok(env) = std::env::var("CORTEX_AGENT_PACK") {
        let p = PathBuf::from(env);
        if pack_layout_valid(&p) {
            return Some(p);
        }
    }

    if let Some(found) = find_pack_walking_up(repo_path) {
        return Some(found);
    }

    if let Ok(exe) = std::env::current_exe() {
        if let Some(parent) = exe.parent() {
            let share = parent.join(SHARE_RELATIVE);
            if pack_layout_valid(&share) {
                return Some(share);
            }
        }
    }

    None
}

fn find_pack_walking_up(start: &Path) -> Option<PathBuf> {
    let mut cur = start.to_path_buf();
    loop {
        let candidate = cur.join(PACK_RELATIVE);
        if pack_layout_valid(&candidate) {
            return Some(candidate);
        }
        if !cur.pop() {
            break;
        }
    }
    None
}

fn pack_layout_valid(root: &Path) -> bool {
    root.join("skills").is_dir() && root.join("cursor").is_dir()
}

fn default_mcp_command() -> String {
    std::env::current_exe()
        .ok()
        .and_then(|p| p.file_name().map(|n| n.to_string_lossy().into_owned()))
        .unwrap_or_else(|| "cortex".to_string())
}

fn find_git_root(path: &Path) -> Option<PathBuf> {
    let start = path.canonicalize().unwrap_or_else(|_| path.to_path_buf());
    let mut cur = start;
    loop {
        if cur.join(".git").exists() {
            return Some(cur);
        }
        if !cur.pop() {
            break;
        }
    }
    None
}

fn same_git_repo(a: &Path, b: &Path) -> bool {
    match (find_git_root(a), find_git_root(b)) {
        (Some(ga), Some(gb)) => ga == gb,
        _ => false,
    }
}

fn should_replace(existing: &Path, overwrite: bool, non_interactive: bool) -> bool {
    if !existing.exists() {
        return true;
    }
    overwrite && non_interactive
}

fn backup_file(path: &Path, backed_up: &mut Vec<String>) -> io::Result<()> {
    if path.exists() {
        let backup = PathBuf::from(format!("{}{}", path.display(), BACKUP_SUFFIX));
        fs::copy(path, &backup)?;
        backed_up.push(backup.display().to_string());
    }
    Ok(())
}

fn install_entry(
    src: &Path,
    dest: &Path,
    use_symlink: bool,
    overwrite: bool,
    non_interactive: bool,
    installed: &mut Vec<String>,
    skipped: &mut Vec<String>,
    backed_up: &mut Vec<String>,
    _warnings: &mut Vec<String>,
) -> io::Result<()> {
    if dest.exists() {
        if should_replace(dest, overwrite, non_interactive) {
            if dest.is_dir() {
                fs::remove_dir_all(dest)?;
            } else {
                backup_file(dest, backed_up)?;
                fs::remove_file(dest)?;
            }
        } else {
            skipped.push(dest.display().to_string());
            return Ok(());
        }
    }

    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent)?;
    }

    if use_symlink {
        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(src, dest)?;
        }
        #[cfg(not(unix))]
        {
            if src.is_dir() {
                copy_dir_all(src, dest)?;
            } else {
                fs::copy(src, dest)?;
            }
        }
    } else if src.is_dir() {
        copy_dir_all(src, dest)?;
    } else {
        fs::copy(src, dest)?;
    }

    installed.push(dest.display().to_string());
    Ok(())
}

fn copy_dir_all(src: &Path, dst: &Path) -> io::Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let ty = entry.file_type()?;
        let from = entry.path();
        let to = dst.join(entry.file_name());
        if ty.is_dir() {
            copy_dir_all(&from, &to)?;
        } else {
            fs::copy(&from, &to)?;
        }
    }
    Ok(())
}

fn install_skills_dir(
    opts: &AgentPackInstallOptions,
    use_symlink: bool,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let skills_src = opts.pack_root.join("skills");
    if !skills_src.is_dir() {
        result
            .warnings
            .push(format!("missing skills dir: {}", skills_src.display()));
        return Ok(());
    }
    let skills_dest = opts.repo_path.join(".cursor/skills");
    fs::create_dir_all(&skills_dest)?;

    for entry in fs::read_dir(&skills_src)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let src = entry.path();
        let dest = skills_dest.join(name);
        if let Err(e) = install_entry(
            &src,
            &dest,
            use_symlink,
            opts.overwrite,
            opts.non_interactive,
            &mut result.installed,
            &mut result.skipped,
            &mut result.backed_up,
            &mut result.warnings,
        ) {
            result
                .warnings
                .push(format!("skill {}: {e}", src.display()));
        }
    }
    Ok(())
}

fn install_agents_dir(
    opts: &AgentPackInstallOptions,
    use_symlink: bool,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let agents_src = opts.pack_root.join("agents");
    if !agents_src.is_dir() {
        result
            .warnings
            .push(format!("missing agents dir: {}", agents_src.display()));
        return Ok(());
    }
    let agents_dest = opts.repo_path.join(".cursor/agents");
    fs::create_dir_all(&agents_dest)?;

    for entry in fs::read_dir(&agents_src)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        if path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let dest = agents_dest.join(entry.file_name());
        if dest.exists() && !should_replace(&dest, opts.overwrite, opts.non_interactive) {
            result.skipped.push(dest.display().to_string());
            continue;
        }
        if dest.exists() {
            backup_file(&dest, &mut result.backed_up)?;
            fs::remove_file(&dest)?;
        }
        if use_symlink {
            #[cfg(unix)]
            {
                std::os::unix::fs::symlink(&path, &dest)?;
            }
            #[cfg(not(unix))]
            {
                fs::copy(&path, &dest)?;
            }
        } else {
            fs::copy(&path, &dest)?;
        }
        result.installed.push(dest.display().to_string());
    }
    Ok(())
}

fn install_hooks(
    opts: &AgentPackInstallOptions,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let cursor_pack = opts.pack_root.join("cursor");
    let hooks_src = cursor_pack.join("hooks");
    let hooks_json_src = cursor_pack.join("hooks.json");
    if !hooks_src.is_dir() {
        result
            .warnings
            .push("missing cursor/hooks directory".to_string());
        return Ok(());
    }

    let hooks_dest = opts.repo_path.join(".cursor/hooks");
    fs::create_dir_all(&hooks_dest)?;

    for entry in fs::read_dir(&hooks_src)? {
        let entry = entry?;
        let path = entry.path();
        if path.is_file() {
            let dest = hooks_dest.join(entry.file_name());
            if dest.exists() && !should_replace(&dest, opts.overwrite, opts.non_interactive) {
                result.skipped.push(dest.display().to_string());
            } else {
                if dest.exists() {
                    backup_file(&dest, &mut result.backed_up)?;
                }
                fs::copy(&path, &dest)?;
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    let mut perms = fs::metadata(&dest)?.permissions();
                    perms.set_mode(0o755);
                    fs::set_permissions(&dest, perms)?;
                }
                result.installed.push(dest.display().to_string());
            }
        }
    }

    if hooks_json_src.is_file() {
        let dest = opts.repo_path.join(".cursor/hooks.json");
        if dest.exists() {
            if should_replace(&dest, opts.overwrite, opts.non_interactive) {
                backup_file(&dest, &mut result.backed_up)?;
                fs::copy(&hooks_json_src, &dest)?;
                result.installed.push(dest.display().to_string());
            } else {
                result.skipped.push(dest.display().to_string());
            }
        } else {
            fs::copy(&hooks_json_src, &dest)?;
            result.installed.push(dest.display().to_string());
        }
    }
    Ok(())
}

fn install_rules(
    opts: &AgentPackInstallOptions,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let rules_src = opts.pack_root.join("cursor/rules");
    if !rules_src.is_dir() {
        result
            .warnings
            .push("missing cursor/rules directory".to_string());
        return Ok(());
    }
    let rules_dest = opts.repo_path.join(".cursor/rules");
    fs::create_dir_all(&rules_dest)?;

    for entry in fs::read_dir(&rules_src)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let dest = rules_dest.join(entry.file_name());
        if dest.exists() && !should_replace(&dest, opts.overwrite, opts.non_interactive) {
            result.skipped.push(dest.display().to_string());
            continue;
        }
        if dest.exists() {
            backup_file(&dest, &mut result.backed_up)?;
        }
        fs::copy(&path, &dest)?;
        result.installed.push(dest.display().to_string());
    }
    Ok(())
}

fn mcp_config(repo_cwd: &str, command: &str) -> serde_json::Value {
    json!({
        "mcpServers": {
            "codecortex": {
                "command": command,
                "args": ["mcp", "start"],
                "cwd": repo_cwd
            }
        }
    })
}

fn write_mcp_file(
    path: &Path,
    repo_cwd: &str,
    command: &str,
    overwrite: bool,
    non_interactive: bool,
    installed: &mut Vec<String>,
    skipped: &mut Vec<String>,
    backed_up: &mut Vec<String>,
) -> io::Result<()> {
    if path.exists() {
        if should_replace(path, overwrite, non_interactive) {
            backup_file(path, backed_up)?;
        } else {
            skipped.push(path.display().to_string());
            return Ok(());
        }
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let body = serde_json::to_string_pretty(&mcp_config(repo_cwd, command))?;
    fs::write(path, body)?;
    installed.push(path.display().to_string());
    Ok(())
}

fn render_project_guidance(
    opts: &AgentPackInstallOptions,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let Some(prof) = &opts.profile else {
        return Ok(());
    };

    let repo = prof.repository.as_deref().unwrap_or(".");
    let primary = prof.primary_language.as_deref().unwrap_or("unknown");
    let structure = &prof.structure;
    let signals = if prof.signals.is_empty() {
        "none".to_string()
    } else {
        prof.signals.join(", ")
    };
    let tops = if prof.top_modules.is_empty() {
        "n/a".to_string()
    } else {
        prof.top_modules.join(", ")
    };
    let frameworks = if prof.frameworks.is_empty() {
        "none detected".to_string()
    } else {
        prof.frameworks.join(", ")
    };
    let crate_info = prof
        .crate_count
        .map(|c| format!(" ({} crates)", c))
        .unwrap_or_default();

    // Cursor version (.mdc with frontmatter)
    let do_cursor = opts
        .targets
        .as_ref()
        .map_or(true, |t| t.iter().any(|x| x == "cursor" || x == "all"));
    if do_cursor {
        let dest = opts.repo_path.join(".cursor/rules/codecortex-project.mdc");

        if dest.exists() && !should_replace(&dest, opts.overwrite, opts.non_interactive) {
            result.skipped.push(dest.display().to_string());
        } else {
            if dest.exists() {
                backup_file(&dest, &mut result.backed_up)?;
                let _ = fs::remove_file(&dest);
            }
            if let Some(parent) = dest.parent() {
                fs::create_dir_all(parent)?;
            }

            let body = format!(
                r#"---
description: Auto-generated from CodeCortex index profile for this project (managed-by: codecortex-auto). Re-bootstrap after re-index to refresh.
alwaysApply: true
---
# CodeCortex — Project Profile Guidance ({repo})

**Derived profile (from live graph index):**
- Primary language: {primary}
- Structure: {structure}{crate_info}
- Key frameworks: {frameworks}
- Signals: {signals}
- Top modules/crates: {tops}

## Discover → Act → Verify (tailored for *this* project)
1. **Discover** — `check_health`, `index_status`, `get_project_profile`, `recommend_tools`
2. **Act** — `get_patch_context` before edits; `get_impact_graph` on symbols from {tops}
3. **Verify** — always inspect response `freshness`; re-index if not fresh.

## Recommended tools for this profile
- Impact analysis: `get_impact_graph` (focus top modules)
- Pre-edit: `get_patch_context` + `get_api_contract`
- Branch review: `get_delta_context`
- Multi-step: `cortex_a2a_spawn_session` (with structured M2M)
- Routing: `recommend_tools`

**Guardrails**
- Respect `freshness` (stale/unknown/partial) before blast-radius or safety claims.
- Always pass `include_paths` / `budget_tokens`.
- Scope to the modules listed above.

Generated during `workspace_setup` / `manage_codecortex(bootstrap)`. Re-run `cortex index` then bootstrap for updated guidance.
"#
            );

            fs::write(&dest, body)?;
            result.installed.push(dest.display().to_string());
        }
    }

    // Grok version (plain markdown under .grok/ - Grok auto-discovers .grok/ contents)
    let do_grok = opts
        .targets
        .as_ref()
        .map_or(true, |t| t.iter().any(|x| x == "grok" || x == "all"));
    if do_grok {
        let grok_dest = opts.repo_path.join(".grok/project-guidance.md");

        if grok_dest.exists() && !should_replace(&grok_dest, opts.overwrite, opts.non_interactive) {
            result.skipped.push(grok_dest.display().to_string());
        } else {
            if grok_dest.exists() {
                backup_file(&grok_dest, &mut result.backed_up)?;
                let _ = fs::remove_file(&grok_dest);
            }
            if let Some(parent) = grok_dest.parent() {
                fs::create_dir_all(parent)?;
            }

            let grok_body = format!(
                r#"# CodeCortex Project Guidance for Grok ({repo})

**Auto-generated from index profile (managed-by: codecortex-auto).**

Derived profile:
- Primary: {primary}
- Structure: {structure}{crate_info}
- Frameworks: {frameworks}
- Signals: {signals}
- Top modules: {tops}

## For this project use:
- Preflight: check_health + index_status + get_project_profile
- Edits: get_patch_context (with budget) before any non-trivial change
- Impact: get_impact_graph focused on the top modules above
- Reviews: get_delta_context / branch_structural_diff
- Orchestration: cortex_a2a_spawn_session

**Always:**
- Check response freshness
- Use include_paths scoped to your actual modules
- Prefer recommend_tools when routing is unclear

Re-bootstrap or re-index to refresh this file.
"#
            );

            fs::write(&grok_dest, grok_body)?;
            result.installed.push(grok_dest.display().to_string());
        }
    } // end if do_grok

    Ok(())
}

/// Recommended activation lists (mcp servers, skills, agents) derived from
/// ProjectProfile (langs, signals, frameworks, dep-*) plus optional loaded catalogs
/// (by_language / by_task from workspace/* or pack indexes).
/// Used to keep CLI `cortex workspace bootstrap` and MCP workspace_setup/manage
/// in sync for .ai-sync.toml [activation] population.
#[derive(Debug, Clone, Default, Serialize)]
pub struct RecommendedActivation {
    pub mcp_servers: Vec<String>,
    pub skills: Vec<String>,
    pub agents: Vec<String>,
}

/// Compute recommended activation uniformly.
/// Catalogs optional; when present prefers exact entries from by_language[primary] + by_task[sig].
pub fn recommended_activation(
    profile: &ProjectProfile,
    catalogs: Option<&serde_json::Value>,
) -> RecommendedActivation {
    let mut act = RecommendedActivation {
        mcp_servers: vec!["codecortex".to_string()],
        skills: vec!["codecortex".to_string(), "codecortex-setup".to_string()],
        agents: vec!["codecortex-analyzer".to_string()],
    };

    let primary = profile.primary_language.as_deref().unwrap_or("rust");

    // Resolve catalogs (prefer explicit; else auto-discover from cwd + pack for rich by_language/by_task)
    let cats_owned: serde_json::Value;
    let cats = if let Some(c) = catalogs {
        c
    } else {
        let mut loaded = serde_json::json!({});
        let mut cat_candidates: Vec<String> = vec![
            "workspace/mcp/index.json".to_string(),
            "workspace/skills/index.json".to_string(),
            "workspace/agents/index.json".to_string(),
        ];
        if let Some(pr) = resolve_agent_pack(std::path::Path::new("."), None) {
            let pstr = pr.to_string_lossy().to_string();
            cat_candidates.push(format!(
                "{}/mcp/index.json",
                pstr.replace("plugin/codecortex", "share/codecortex-agent-pack")
            ));
            cat_candidates.push(format!("{}/../workspace/mcp/index.json", pstr));
        }
        for c in &cat_candidates {
            if let Ok(s) = std::fs::read_to_string(c) {
                if let Ok(v) = serde_json::from_str::<serde_json::Value>(&s) {
                    if c.contains("skills") {
                        loaded["skills"] = v;
                    } else if c.contains("agents") {
                        loaded["agents"] = v;
                    } else if c.contains("mcp") {
                        loaded["mcp"] = v;
                    }
                }
            }
        }
        // servers for mcp guidance
        if let Ok(raw) = std::fs::read_to_string("mcp/servers.toml") {
            let svs: Vec<String> = raw
                .lines()
                .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                .take(10)
                .map(|s| s.trim().to_string())
                .collect();
            loaded["servers_toml"] = serde_json::to_value(svs).unwrap_or_default();
        }
        cats_owned = loaded;
        &cats_owned
    };

    // Catalog-driven selection (by_language + by_task matches) for tech-stack aware autoconfig
    // skills
    if let Some(sk) = cats.get("skills").or_else(|| cats.pointer("/skills")) {
        if let Some(by_l) = sk.get("by_language").and_then(|b| b.get(primary)) {
            if let Some(arr) = by_l.as_array() {
                for v in arr.iter() {
                    if let Some(s) = v.as_str() {
                        act.skills.push(s.to_string());
                    }
                }
            }
        }
        if let Some(by_t) = sk.get("by_task") {
            for sig in &profile.signals {
                if let Some(items) = by_t.get(sig) {
                    if let Some(arr) = items.as_array() {
                        for v in arr.iter() {
                            if let Some(s) = v.as_str() {
                                act.skills.push(s.to_string());
                            }
                        }
                    }
                }
            }
        }
        // defaults from catalog
        if let Some(defs) = sk.get("defaults").and_then(|d| d.as_array()) {
            for v in defs.iter() {
                if let Some(s) = v.as_str() {
                    act.skills.push(s.to_string());
                }
            }
        }
    }
    // agents
    if let Some(ag) = cats.get("agents").or_else(|| cats.pointer("/agents")) {
        if let Some(by_l) = ag.get("by_language").and_then(|b| b.get(primary)) {
            if let Some(arr) = by_l.as_array() {
                for v in arr.iter() {
                    if let Some(s) = v.as_str() {
                        act.agents.push(s.to_string());
                    }
                }
            }
        }
        if let Some(by_t) = ag.get("by_task") {
            for sig in &profile.signals {
                if let Some(items) = by_t.get(sig) {
                    if let Some(arr) = items.as_array() {
                        for v in arr.iter() {
                            if let Some(s) = v.as_str() {
                                act.agents.push(s.to_string());
                            }
                        }
                    }
                }
            }
        }
        if let Some(defs) = ag.get("defaults").and_then(|d| d.as_array()) {
            for v in defs.iter() {
                if let Some(s) = v.as_str() {
                    act.agents.push(s.to_string());
                }
            }
        }
    }
    // mcp
    if let Some(mc) = cats.get("mcp").or_else(|| cats.pointer("/mcp")) {
        if let Some(by_l) = mc.get("by_language").and_then(|b| b.get(primary)) {
            if let Some(arr) = by_l.as_array() {
                for v in arr.iter() {
                    if let Some(s) = v.as_str() {
                        act.mcp_servers.push(s.to_string());
                    }
                }
            }
        }
        if let Some(defs) = mc.get("defaults").and_then(|d| d.as_array()) {
            for v in defs.iter() {
                if let Some(s) = v.as_str() {
                    act.mcp_servers.push(s.to_string());
                }
            }
        }
    }

    // Profile signals / tech stack augmentation + safe fallbacks (works without catalogs)
    if primary == "rust" {
        act.skills.push("rust-engineer".to_string());
        act.skills.push("rust-debugger".to_string());
        act.agents.push("rust-code-developer".to_string());
        act.agents.push("rust-code-reviewer".to_string());
    }
    if profile
        .signals
        .iter()
        .any(|s| s.contains("mcp") || s.contains("a2a"))
    {
        act.skills.push("mcp-developer".to_string());
        act.skills.push("codecortex-workflows".to_string());
        act.agents.push("codecortex-indexer".to_string());
        act.agents.push("codecortex-patch-planner".to_string());
        act.agents.push("codecortex-pr-reviewer".to_string());
    }
    if profile
        .frameworks
        .iter()
        .any(|f| f.contains("web") || f.contains("axum") || f.contains("actix"))
        || profile
            .signals
            .iter()
            .any(|s| s.contains("axum") || s.contains("web"))
    {
        act.skills.push("web-developer".to_string());
    }
    for sig in &profile.signals {
        if sig.starts_with("dep-") {
            let d = sig.trim_start_matches("dep-");
            if d.contains("tokio") || d.contains("async") || d.contains("futures") {
                act.skills.push("async-developer".to_string());
            }
            if d.contains("clap") || d.contains("cli") {
                act.skills.push("cli-developer".to_string());
            }
        }
    }

    // dedup, preserve order (small lists)
    act.mcp_servers = dedup_preserve_order(act.mcp_servers);
    act.skills = dedup_preserve_order(act.skills);
    act.agents = dedup_preserve_order(act.agents);

    act
}

fn dedup_preserve_order(items: Vec<String>) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    for x in items {
        if !out.contains(&x) {
            out.push(x);
        }
    }
    out
}

/// Install the agent pack into `opts.repo_path`.
pub fn install_agent_pack(opts: AgentPackInstallOptions) -> Result<AgentPackInstallResult, String> {
    if !pack_layout_valid(&opts.pack_root) {
        return Err(format!(
            "invalid agent pack at {}: expected skills/ and cursor/",
            opts.pack_root.display()
        ));
    }

    let repo = opts
        .repo_path
        .canonicalize()
        .map_err(|e| format!("repo_path: {e}"))?;
    let pack = opts
        .pack_root
        .canonicalize()
        .map_err(|e| format!("pack_root: {e}"))?;

    let use_symlink = same_git_repo(&repo, &pack);
    let repo_cwd = repo.display().to_string();

    let mut result = AgentPackInstallResult {
        agent_pack_root: pack.display().to_string(),
        installed: Vec::new(),
        skipped: Vec::new(),
        backed_up: Vec::new(),
        warnings: Vec::new(),
    };

    // Phase 1 conditional based on profile (core always; lang-aware notes + guidance render)
    if let Some(p) = &opts.profile {
        if p.primary_language.as_deref() == Some("rust")
            || p.signals
                .iter()
                .any(|s| s.contains("mcp") || s.contains("a2a"))
        {
            // Prefer full codecortex pack + project overlay for Rust/MCP/A2A projects like this one
        } else {
            result.warnings.push(format!(
                "profile primary={:?} — base pack installed; consider workspace/ lang profiles for additional skills",
                p.primary_language
            ));
        }
    }

    if opts.install_skills {
        install_skills_dir(
            &AgentPackInstallOptions {
                repo_path: repo.clone(),
                pack_root: pack.clone(),
                ..opts.clone()
            },
            use_symlink,
            &mut result,
        )
        .map_err(|e| e.to_string())?;
    }

    if opts.install_agents {
        install_agents_dir(
            &AgentPackInstallOptions {
                repo_path: repo.clone(),
                pack_root: pack.clone(),
                ..opts.clone()
            },
            use_symlink,
            &mut result,
        )
        .map_err(|e| e.to_string())?;
    }

    if opts.install_hooks {
        install_hooks(
            &AgentPackInstallOptions {
                repo_path: repo.clone(),
                pack_root: pack.clone(),
                ..opts.clone()
            },
            &mut result,
        )
        .map_err(|e| e.to_string())?;
    }

    if opts.install_rules {
        install_rules(
            &AgentPackInstallOptions {
                repo_path: repo.clone(),
                pack_root: pack.clone(),
                ..opts.clone()
            },
            &mut result,
        )
        .map_err(|e| e.to_string())?;
    }

    if opts.install_mcp {
        let mcp_path = repo.join("mcp.json");
        write_mcp_file(
            &mcp_path,
            &repo_cwd,
            &opts.mcp_command,
            opts.overwrite,
            opts.non_interactive,
            &mut result.installed,
            &mut result.skipped,
            &mut result.backed_up,
        )
        .map_err(|e| e.to_string())?;
    }

    if opts.install_cursor_mcp {
        let cursor_mcp = repo.join(".cursor/mcp.json");
        write_mcp_file(
            &cursor_mcp,
            &repo_cwd,
            &opts.mcp_command,
            opts.overwrite,
            opts.non_interactive,
            &mut result.installed,
            &mut result.skipped,
            &mut result.backed_up,
        )
        .map_err(|e| e.to_string())?;
    }

    // Phase 1: profile-driven autoconfig — render tailored project guidance rule
    // (conditional on profile presence; always core pack + project-specific overlay)
    if let Err(e) = render_project_guidance(&opts, &mut result) {
        result
            .warnings
            .push(format!("project guidance render: {e}"));
    }

    Ok(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    fn minimal_pack(root: &Path) {
        fs::create_dir_all(root.join("skills/demo")).unwrap();
        fs::write(root.join("skills/demo/SKILL.md"), "---\nname: demo\n---\n").unwrap();
        fs::create_dir_all(root.join("agents")).unwrap();
        fs::write(root.join("agents/codecortex-demo.md"), "# demo").unwrap();
        fs::create_dir_all(root.join("cursor/hooks")).unwrap();
        fs::write(
            root.join("cursor/hooks.json"),
            r#"{"version":1,"hooks":{}}"#,
        )
        .unwrap();
        fs::write(root.join("cursor/hooks/stub.sh"), "#!/bin/sh\n").unwrap();
        fs::create_dir_all(root.join("cursor/rules")).unwrap();
        fs::write(root.join("cursor/rules/codecortex-core.mdc"), "---\n---\n").unwrap();
    }

    #[test]
    fn install_creates_cursor_assets() {
        let pack_dir = TempDir::new().unwrap();
        let repo_dir = TempDir::new().unwrap();
        minimal_pack(pack_dir.path());

        let opts = AgentPackInstallOptions::for_repo(repo_dir.path(), pack_dir.path());
        let result = install_agent_pack(opts).expect("install");
        assert!(
            result
                .installed
                .iter()
                .any(|p| p.contains(".cursor/skills"))
        );
        assert!(repo_dir.path().join(".cursor/hooks.json").exists());
        assert!(repo_dir.path().join(".cursor/mcp.json").exists());
        assert!(repo_dir.path().join("mcp.json").exists());
    }

    #[test]
    fn install_skips_existing_without_overwrite() {
        let pack_dir = TempDir::new().unwrap();
        let repo_dir = TempDir::new().unwrap();
        minimal_pack(pack_dir.path());
        fs::create_dir_all(repo_dir.path().join(".cursor/rules")).unwrap();
        fs::write(
            repo_dir.path().join(".cursor/rules/codecortex-core.mdc"),
            "existing",
        )
        .unwrap();

        let opts = AgentPackInstallOptions::for_repo(repo_dir.path(), pack_dir.path());
        let result = install_agent_pack(opts).expect("install");
        assert!(result.skipped.iter().any(|p| p.contains("codecortex-core")));
        let content =
            fs::read_to_string(repo_dir.path().join(".cursor/rules/codecortex-core.mdc")).unwrap();
        assert_eq!(content, "existing");
    }

    #[test]
    fn resolve_finds_pack_via_env() {
        let pack_dir = TempDir::new().unwrap();
        minimal_pack(pack_dir.path());
        unsafe {
            std::env::set_var("CORTEX_AGENT_PACK", pack_dir.path());
        }
        let repo_dir = TempDir::new().unwrap();
        let resolved = resolve_agent_pack(repo_dir.path(), None);
        unsafe {
            std::env::remove_var("CORTEX_AGENT_PACK");
        }
        assert_eq!(resolved, Some(pack_dir.path().to_path_buf()));
    }

    #[test]
    fn profile_triggers_project_guidance_render() {
        let pack_dir = TempDir::new().unwrap();
        let repo_dir = TempDir::new().unwrap();
        minimal_pack(pack_dir.path());

        let mut opts = AgentPackInstallOptions::for_repo(repo_dir.path(), pack_dir.path());
        opts.profile = Some(cortex_core::ProjectProfile {
            repository: Some("/tmp/test".into()),
            primary_language: Some("rust".into()),
            structure: "monorepo".into(),
            signals: vec!["mcp".into(), "a2a".into()],
            top_modules: vec!["cortex-mcp".into()],
            ..Default::default()
        });

        let result = install_agent_pack(opts).expect("install");
        // Guidance files for both Cursor and Grok should be installed when profile present
        assert!(
            result
                .installed
                .iter()
                .any(|p| p.contains("codecortex-project.mdc"))
        );
        assert!(
            result
                .installed
                .iter()
                .any(|p| p.contains(".grok/project-guidance.md"))
        );

        let cursor_guidance =
            fs::read_to_string(repo_dir.path().join(".cursor/rules/codecortex-project.mdc"))
                .unwrap();
        assert!(cursor_guidance.contains("Primary language: rust"));
        assert!(cursor_guidance.contains("get_impact_graph"));
        assert!(cursor_guidance.contains("managed-by: codecortex-auto"));

        let grok_guidance =
            fs::read_to_string(repo_dir.path().join(".grok/project-guidance.md")).unwrap();
        assert!(grok_guidance.contains("Primary: rust"));
        assert!(grok_guidance.contains("get_patch_context"));
    }
}
