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

/// Resolve the agent pack root directory (on-disk only; does not extract).
///
/// Order:
/// 1. explicit `override_root`
/// 2. `CORTEX_AGENT_PACK`
/// 3. walk parents for `plugin/codecortex`
/// 4. `exe_dir/share/codecortex-agent-pack`
/// 5. XDG cache when valid and matching this binary's embedded pack hash
///
/// For bootstrap/install, prefer [`resolve_or_materialize_agent_pack`] so a
/// binary-only install can extract the compile-time embedded pack.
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
            // Also try $out/share/codecortex-agent-pack (Nix-style: bin/../share/...)
            if let Some(prefix) = parent.parent() {
                let nix_share = prefix.join(SHARE_RELATIVE);
                if pack_layout_valid(&nix_share) {
                    return Some(nix_share);
                }
            }
        }
    }

    let cache = crate::embedded_pack::default_cache_dir();
    if crate::embedded_pack::cache_matches_binary(&cache) && pack_layout_valid(&cache) {
        return Some(cache);
    }

    None
}

/// Classify how a resolved pack path was found (best-effort for status CLI).
pub fn classify_pack_source(path: &Path) -> crate::embedded_pack::PackSource {
    use crate::embedded_pack::PackSource;
    if let Ok(env) = std::env::var("CORTEX_AGENT_PACK") {
        if Path::new(&env) == path {
            return PackSource::Env;
        }
    }
    let path_str = path.to_string_lossy();
    if path_str.contains("plugin/codecortex") {
        return PackSource::Plugin;
    }
    if path_str.contains("share/codecortex-agent-pack") {
        return PackSource::Share;
    }
    let cache = crate::embedded_pack::default_cache_dir();
    if path == cache || path.starts_with(&cache) {
        return PackSource::Cache;
    }
    PackSource::Override
}

/// Resolve on-disk pack, or extract the compile-time embedded pack to the
/// XDG cache when no disk pack is available.
pub fn resolve_or_materialize_agent_pack(
    repo_path: &Path,
    override_root: Option<&Path>,
) -> Result<PathBuf, String> {
    if let Some(p) = resolve_agent_pack(repo_path, override_root) {
        return Ok(p);
    }
    materialize_agent_pack()
}

/// Extract the embedded agent pack into the default cache (if needed) and
/// return that path. Errors if the binary has no embed or extract fails.
pub fn materialize_agent_pack() -> Result<PathBuf, String> {
    crate::embedded_pack::ensure_extracted_pack()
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

/// True when `root` has the minimum agent-pack layout (`skills/` + `cursor/`).
pub fn pack_layout_valid(root: &Path) -> bool {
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

    let targets = opts.targets.as_ref().map(|t| t.as_slice()).unwrap_or(&[]);
    let do_all = targets.is_empty() || targets.iter().any(|x| x == "all");
    let do_cursor = do_all || targets.iter().any(|x| x == "cursor");
    let do_grok = do_all || targets.iter().any(|x| x == "grok");

    // Unified location for workspace sync / .ai-sync driven editors
    let ai_dest = opts.repo_path.join(".ai-sync/skills");
    fs::create_dir_all(&ai_dest)?;
    for entry in fs::read_dir(&skills_src)? {
        let entry = entry?;
        if !entry.file_type()?.is_dir() {
            continue;
        }
        let name = entry.file_name();
        let src = entry.path();
        let dest = ai_dest.join(&name);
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
                .push(format!("skill (ai-sync) {}: {e}", src.display()));
        }
    }

    if do_cursor {
        let dest_dir = opts.repo_path.join(".cursor/skills");
        fs::create_dir_all(&dest_dir)?;
        for entry in fs::read_dir(&skills_src)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name();
            let src = entry.path();
            let dest = dest_dir.join(&name);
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
                    .push(format!("skill (cursor) {}: {e}", src.display()));
            }
        }
    }

    if do_grok {
        let dest_dir = opts.repo_path.join(".grok/skills");
        fs::create_dir_all(&dest_dir)?;
        for entry in fs::read_dir(&skills_src)? {
            let entry = entry?;
            if !entry.file_type()?.is_dir() {
                continue;
            }
            let name = entry.file_name();
            let src = entry.path();
            let dest = dest_dir.join(&name);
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
                    .push(format!("skill (grok) {}: {e}", src.display()));
            }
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

    let targets = opts.targets.as_ref().map(|t| t.as_slice()).unwrap_or(&[]);
    let do_all = targets.is_empty() || targets.iter().any(|x| x == "all");
    let do_cursor = do_all || targets.iter().any(|x| x == "cursor");
    let do_grok = do_all || targets.iter().any(|x| x == "grok");

    // Unified .ai-sync/agents
    let ai_agents = opts.repo_path.join(".ai-sync/agents");
    fs::create_dir_all(&ai_agents)?;
    for entry in fs::read_dir(&agents_src)? {
        let entry = entry?;
        let path = entry.path();
        if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
            continue;
        }
        let dest = ai_agents.join(entry.file_name());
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

    if do_cursor {
        let d = opts.repo_path.join(".cursor/agents");
        fs::create_dir_all(&d)?;
        for entry in fs::read_dir(&agents_src)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let dest = d.join(entry.file_name());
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
    }

    if do_grok {
        let d = opts.repo_path.join(".grok/agents");
        fs::create_dir_all(&d)?;
        for entry in fs::read_dir(&agents_src)? {
            let entry = entry?;
            let path = entry.path();
            if !path.is_file() || path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let dest = d.join(entry.file_name());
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
    }

    Ok(())
}

fn install_hooks(
    opts: &AgentPackInstallOptions,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let targets = opts.targets.as_ref().map(|t| t.as_slice()).unwrap_or(&[]);
    let do_all = targets.is_empty() || targets.iter().any(|x| x == "all");
    let do_cursor = do_all || targets.iter().any(|x| x == "cursor");
    let do_grok = do_all || targets.iter().any(|x| x == "grok");

    if do_cursor {
        let cursor_pack = opts.pack_root.join("cursor");
        let hooks_src = cursor_pack.join("hooks");
        let hooks_json_src = cursor_pack.join("hooks.json");
        if hooks_src.is_dir() {
            let hooks_dest = opts.repo_path.join(".cursor/hooks");
            fs::create_dir_all(&hooks_dest)?;
            for entry in fs::read_dir(&hooks_src)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    let dest = hooks_dest.join(entry.file_name());
                    if dest.exists() && !should_replace(&dest, opts.overwrite, opts.non_interactive)
                    {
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
        } else {
            result
                .warnings
                .push("missing cursor/hooks directory".to_string());
        }
    }

    if do_grok {
        let grok_pack = opts.pack_root.join("grok");
        let hooks_src = grok_pack.join("hooks");
        let hooks_json_src = grok_pack.join("hooks.json");
        if hooks_src.is_dir() {
            let hooks_dest = opts.repo_path.join(".grok/hooks");
            fs::create_dir_all(&hooks_dest)?;
            for entry in fs::read_dir(&hooks_src)? {
                let entry = entry?;
                let path = entry.path();
                if path.is_file() {
                    let dest = hooks_dest.join(entry.file_name());
                    if dest.exists() && !should_replace(&dest, opts.overwrite, opts.non_interactive)
                    {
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
                let dest = opts.repo_path.join(".grok/hooks.json");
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
        }
    }
    Ok(())
}

fn install_rules(
    opts: &AgentPackInstallOptions,
    result: &mut AgentPackInstallResult,
) -> io::Result<()> {
    let targets = opts.targets.as_ref().map(|t| t.as_slice()).unwrap_or(&[]);
    let do_all = targets.is_empty() || targets.iter().any(|x| x == "all");
    let do_cursor = do_all || targets.iter().any(|x| x == "cursor");
    let do_zed = do_all || targets.iter().any(|x| x == "zed");

    let rules_src = opts.pack_root.join("cursor/rules");
    if !rules_src.is_dir() {
        result
            .warnings
            .push("missing cursor/rules directory".to_string());
        return Ok(());
    }

    if do_cursor {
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
    }

    if do_zed {
        // Zed can use .rules (markdown or text rules file at project root)
        let zed_rules = opts.repo_path.join(".rules");
        // Concatenate rules or use a combined one; for simplicity, copy a core one or create basic
        let mut content = String::from("# CodeCortex rules for Zed (managed-by: codecortex)\n\n");
        for entry in fs::read_dir(&rules_src)? {
            let entry = entry?;
            let path = entry.path();
            if path.is_file() {
                if let Ok(s) = std::fs::read_to_string(&path) {
                    content.push_str(&format!(
                        "## {}\n\n{}\n\n",
                        entry.file_name().to_string_lossy(),
                        s
                    ));
                }
            }
        }
        if zed_rules.exists() && !should_replace(&zed_rules, opts.overwrite, opts.non_interactive) {
            result.skipped.push(zed_rules.display().to_string());
        } else {
            if zed_rules.exists() {
                backup_file(&zed_rules, &mut result.backed_up)?;
            }
            fs::write(&zed_rules, content)?;
            result.installed.push(zed_rules.display().to_string());
        }
    }

    Ok(())
}

#[allow(dead_code)]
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
    // Always deep-merge mcpServers.codecortex; never wipe sibling servers.
    let _ = (overwrite, non_interactive, repo_cwd);
    let mut servers = serde_json::Map::new();
    servers.insert(
        "codecortex".to_string(),
        json!({
            "command": command,
            "args": ["mcp", "start"],
            "cwd": repo_cwd,
        }),
    );
    match crate::editor_config::merge_mcp_servers_json(path, servers, path.exists()) {
        Ok(m) => {
            if m.backed_up {
                backed_up.push(format!("{}{}", path.display(), BACKUP_SUFFIX));
            }
            if m.unchanged {
                skipped.push(path.display().to_string());
            } else {
                installed.push(path.display().to_string());
            }
        }
        Err(e) => return Err(e),
    }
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

    // Zed: write zed-specific guidance (Zed often uses .rules or user settings; we emit a project guidance file)
    let do_zed = opts
        .targets
        .as_ref()
        .map_or(true, |t| t.iter().any(|x| x == "zed" || x == "all"));
    if do_zed {
        let zed_dest = opts.repo_path.join("ZED_GUIDANCE.md");
        if zed_dest.exists() && !should_replace(&zed_dest, opts.overwrite, opts.non_interactive) {
            result.skipped.push(zed_dest.display().to_string());
        } else {
            if zed_dest.exists() {
                backup_file(&zed_dest, &mut result.backed_up)?;
                let _ = fs::remove_file(&zed_dest);
            }
            let zed_body = format!(
                r#"# CodeCortex + Zed Guidance ({repo})

**Auto-generated from index profile (managed-by: codecortex-auto).**

Profile:
- Primary: {primary}
- Structure: {structure}{crate_info}
- Frameworks: {frameworks}
- Signals: {signals}
- Top modules: {tops}

Zed integration:
- Add codecortex as context_server via `cortex mcp config --for zed --with-a2a`
- Use .rules (from workspace sync) or copy relevant instructions.
- Preflight: check_health + index_status + get_project_profile
- Before edits: get_patch_context
- Always inspect freshness in tool responses.

Re-run bootstrap after index changes.
"#
            );
            fs::write(&zed_dest, zed_body)?;
            result.installed.push(zed_dest.display().to_string());
        }
    }

    // Gemini: GEMINI.md
    let do_gemini = opts
        .targets
        .as_ref()
        .map_or(true, |t| t.iter().any(|x| x == "gemini" || x == "all"));
    if do_gemini {
        let gemini_dest = opts.repo_path.join("GEMINI.md");
        if gemini_dest.exists()
            && !should_replace(&gemini_dest, opts.overwrite, opts.non_interactive)
        {
            result.skipped.push(gemini_dest.display().to_string());
        } else {
            if gemini_dest.exists() {
                backup_file(&gemini_dest, &mut result.backed_up)?;
                let _ = fs::remove_file(&gemini_dest);
            }
            let gemini_body = format!(
                r#"# CodeCortex Project Guidance for Gemini ({repo})

**Auto-generated profile-aware guidance.**

- Primary: {primary} {crate_info}
- Signals: {signals}

Use:
- `cortex mcp config --for gemini --with-a2a`
- Preflight with check_health / index_status
- get_patch_context + get_impact_graph for changes
- A2A spawn for complex reviews

Check freshness on all responses.
"#
            );
            fs::write(&gemini_dest, gemini_body)?;
            result.installed.push(gemini_dest.display().to_string());
        }
    }

    // Claude / generic CLI: CLAUDE.md
    let do_claude = opts.targets.as_ref().map_or(true, |t| {
        t.iter().any(|x| x == "claude" || x == "cli" || x == "all")
    });
    if do_claude {
        let claude_dest = opts.repo_path.join("CLAUDE.md");
        if claude_dest.exists()
            && !should_replace(&claude_dest, opts.overwrite, opts.non_interactive)
        {
            result.skipped.push(claude_dest.display().to_string());
        } else {
            if claude_dest.exists() {
                backup_file(&claude_dest, &mut result.backed_up)?;
                let _ = fs::remove_file(&claude_dest);
            }
            let claude_body = format!(
                r#"# CodeCortex Project Guidance for Claude ({repo})

**Auto-generated profile-aware guidance.**

- Primary: {primary} {crate_info}
- Signals: {signals}

Use:
- `cortex mcp config --for claude --with-a2a`
- Preflight: check_health + index_status + get_project_profile
- Edits: get_patch_context before changes
- Reviews: get_delta_context / pr_review
- A2A for multi-step

Always check freshness.
"#
            );
            fs::write(&claude_dest, claude_body)?;
            result.installed.push(claude_dest.display().to_string());
        }
    }

    // Codex / Hermes: AGENTS.md (shared convention for many agent CLIs)
    let do_codex_hermes = opts.targets.as_ref().map_or(true, |t| {
        t.iter()
            .any(|x| x == "codex" || x == "hermes" || x == "all")
    });
    if do_codex_hermes {
        let agents_dest = opts.repo_path.join("AGENTS.md");
        if agents_dest.exists()
            && !should_replace(&agents_dest, opts.overwrite, opts.non_interactive)
        {
            result.skipped.push(agents_dest.display().to_string());
        } else {
            if agents_dest.exists() {
                backup_file(&agents_dest, &mut result.backed_up)?;
                let _ = fs::remove_file(&agents_dest);
            }
            let agents_body = format!(
                r#"<!-- managed-by: codecortex -->
# CodeCortex for Codex / Hermes / Agents ({repo})

Profile: {primary} {structure}{crate_info}
Signals: {signals}
Top: {tops}

Recommended workflow:
1. check_health + index_status + get_project_profile
2. get_patch_context (budget + scoped paths) before any edit
3. get_impact_graph / analyze_code_relationships for blast radius
4. For reviews: get_delta_context + pr_review or cortex_a2a_spawn_session
5. Use recommend_tools for routing; respect freshness.

Enable A2A in ~/.cortex/config.toml for advanced multi-step.

Generated by cortex workspace bootstrap / manage_codecortex.
"#
            );
            fs::write(&agents_dest, agents_body)?;
            result.installed.push(agents_dest.display().to_string());
        }
    }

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

    let targets = opts.targets.as_ref().map(|t| t.as_slice()).unwrap_or(&[]);
    let do_all = targets.is_empty() || targets.iter().any(|x| x == "all");
    let do_cursor = do_all || targets.iter().any(|x| x == "cursor");
    let do_grok = do_all || targets.iter().any(|x| x == "grok");
    let do_zed = do_all || targets.iter().any(|x| x == "zed");

    if opts.install_hooks && (do_cursor || do_grok) {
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

    if opts.install_rules && (do_cursor || do_zed) {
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

    if do_cursor && opts.install_cursor_mcp {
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

    if do_grok {
        let grok_mcp = repo.join(".grok/mcp.json");
        write_mcp_file(
            &grok_mcp,
            &repo_cwd,
            &opts.mcp_command,
            opts.overwrite,
            opts.non_interactive,
            &mut result.installed,
            &mut result.skipped,
            &mut result.backed_up,
        )
        .map_err(|e| e.to_string())?;
        // also settings for grok if not present
        let grok_settings = repo.join(".grok/settings.json");
        if !grok_settings.exists()
            || should_replace(&grok_settings, opts.overwrite, opts.non_interactive)
        {
            // write basic mcp servers into settings (grok can merge)
            let basic = serde_json::json!({ "mcpServers": { "codecortex": { "command": opts.mcp_command.clone(), "args": ["mcp", "start"] } } });
            if grok_settings.exists() {
                let _ = backup_file(&grok_settings, &mut result.backed_up);
            }
            let s = serde_json::to_string_pretty(&basic).map_err(|e| e.to_string())?;
            fs::write(&grok_settings, s).map_err(|e| e.to_string())?;
            result.installed.push(grok_settings.display().to_string());
        }
    }

    if do_all || targets.iter().any(|x| x == "zed") {
        // Zed uses context_servers; write a ready snippet (user merges into settings.json)
        let zed_snippet = serde_json::json!({
            "context_servers": {
                "codecortex": {
                    "source": "custom",
                    "command": &opts.mcp_command,
                    "args": ["mcp", "start"],
                    "cwd": repo_cwd
                }
            }
        });
        let zed_path = repo.join("zed-context-servers.json");
        if zed_path.exists() && !should_replace(&zed_path, opts.overwrite, opts.non_interactive) {
            result.skipped.push(zed_path.display().to_string());
        } else {
            if zed_path.exists() {
                let _ = backup_file(&zed_path, &mut result.backed_up);
            }
            let s = serde_json::to_string_pretty(&zed_snippet).map_err(|e| e.to_string())?;
            fs::write(&zed_path, s).map_err(|e| e.to_string())?;
            result.installed.push(zed_path.display().to_string());
        }
    }

    if do_all || targets.iter().any(|x| x == "codex" || x == "hermes") {
        let codex_mcp = repo.join(".config/codex/mcp.json");
        if let Some(p) = codex_mcp.parent() {
            let _ = fs::create_dir_all(p);
        }
        write_mcp_file(
            &codex_mcp,
            &repo_cwd,
            &opts.mcp_command,
            opts.overwrite,
            opts.non_interactive,
            &mut result.installed,
            &mut result.skipped,
            &mut result.backed_up,
        )
        .map_err(|e| e.to_string())?;
        // also project mcp
        let proj_mcp = repo.join("mcp.json");
        if !proj_mcp.exists() || should_replace(&proj_mcp, opts.overwrite, opts.non_interactive) {
            write_mcp_file(
                &proj_mcp,
                &repo_cwd,
                &opts.mcp_command,
                opts.overwrite,
                opts.non_interactive,
                &mut result.installed,
                &mut result.skipped,
                &mut result.backed_up,
            )
            .ok();
        }
    }

    if do_all || targets.iter().any(|x| x == "gemini") {
        let gemini_mcp = repo.join("gemini-mcp.json");
        write_mcp_file(
            &gemini_mcp,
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

    if do_all || targets.iter().any(|x| x == "claude" || x == "cli") {
        let claude_mcp = repo.join("claude-mcp.json");
        write_mcp_file(
            &claude_mcp,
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

    if do_all || targets.iter().any(|x| x == "claude" || x == "cli") {
        // Claude often reuses mcpServers style; write project snippet
        let claude_mcp = repo.join("claude-mcp.json");
        write_mcp_file(
            &claude_mcp,
            &repo_cwd,
            &opts.mcp_command,
            opts.overwrite,
            opts.non_interactive,
            &mut result.installed,
            &mut result.skipped,
            &mut result.backed_up,
        )
        .map_err(|e| e.to_string())?;
        // also write to .claude if exists or always a mcp
        let claude_dir = repo.join(".claude");
        if claude_dir.exists() || true {
            // always for project
            let _ = std::fs::create_dir_all(&claude_dir);
            let claude_p = claude_dir.join("mcp.json");
            write_mcp_file(
                &claude_p,
                &repo_cwd,
                &opts.mcp_command,
                opts.overwrite,
                opts.non_interactive,
                &mut result.installed,
                &mut result.skipped,
                &mut result.backed_up,
            )
            .ok();
        }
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
