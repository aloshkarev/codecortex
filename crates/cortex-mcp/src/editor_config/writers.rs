//! Dispatch install/update across editor writers.

use serde::Serialize;
use std::path::{Path, PathBuf};

use super::cursor::{CursorMcpOptions, CursorWriteResult, write_cursor_mcp};
use super::detect::{DetectedEditor, detect_editors_with_home};
use super::hermes::{HermesConfigOptions, HermesWriteResult, write_hermes_mcp};
use super::merge_json::{MergeResult, merge_mcp_servers_json};
use super::{CODECORTEX_SERVER_NAME, cortex_mcp_args, resolve_cortex_command};
use serde_json::Map;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorConfigureMode {
    Install,
    Update,
}

#[derive(Debug, Clone)]
pub struct EditorConfigureOptions {
    pub repo_path: PathBuf,
    pub targets: Vec<String>,
    pub mode: EditorConfigureMode,
    pub home: Option<PathBuf>,
    pub command: Option<String>,
    pub backup: bool,
    /// When targets empty: use high-confidence detections + optional defaults
    pub include_safe_defaults: bool,
}

#[derive(Debug, Clone, Serialize, Default)]
pub struct EditorConfigureResult {
    pub mode: String,
    pub targets: Vec<String>,
    pub detected: Vec<DetectedEditor>,
    pub cursor: Option<CursorWriteResult>,
    pub hermes: Option<HermesWriteResult>,
    pub codex: Option<MergeResult>,
    pub grok: Option<MergeResult>,
    pub zed: Option<String>,
    pub claude: Option<MergeResult>,
    pub gemini: Option<MergeResult>,
    pub actions: Vec<String>,
    pub warnings: Vec<String>,
}

/// Resolve effective targets from explicit list and/or detection.
pub fn resolve_targets(
    repo: &Path,
    home: Option<&Path>,
    targets: &[String],
    include_safe_defaults: bool,
) -> (Vec<String>, Vec<DetectedEditor>) {
    let detected = detect_editors_with_home(repo, home);
    let explicit: Vec<String> = targets
        .iter()
        .map(|t| t.to_lowercase().replace([' ', '-'], ""))
        .filter(|t| t != "all" && !t.is_empty())
        .collect();

    let wants_all = targets.is_empty() || targets.iter().any(|t| t.eq_ignore_ascii_case("all"));

    let mut effective = if !explicit.is_empty() && !wants_all {
        explicit
    } else if wants_all {
        let mut t: Vec<String> = detected
            .iter()
            .filter(|d| d.confidence >= 0.4)
            .map(|d| d.id.clone())
            .collect();
        if include_safe_defaults {
            for d in ["cursor", "grok", "codex", "claude", "cli"] {
                if !t.iter().any(|x| x == d) {
                    t.push(d.to_string());
                }
            }
            // Hermes only if detected (or was explicitly in broad list via user)
            // If user passed hermes in original default CLI list, they get it only when detected
            // OR when targets explicitly include hermes without "all-only" detection gate.
        }
        // If original targets included hermes explicitly among defaults, honor when detected only
        if targets.iter().any(|x| x.eq_ignore_ascii_case("hermes"))
            && detected.iter().any(|d| d.id == "hermes")
            && !t.iter().any(|x| x == "hermes")
        {
            t.push("hermes".into());
        }
        if t.is_empty() {
            t.push("cursor".into());
        }
        t
    } else {
        // empty targets, not "all": detections only + optional cursor default
        let mut t: Vec<String> = detected
            .iter()
            .filter(|d| d.confidence >= 0.4)
            .map(|d| d.id.clone())
            .collect();
        if t.is_empty() && include_safe_defaults {
            t.push("cursor".into());
        }
        t
    };

    // Explicit hermes always allowed
    if targets.iter().any(|x| x.eq_ignore_ascii_case("hermes"))
        && !effective.iter().any(|x| x == "hermes")
    {
        effective.push("hermes".into());
    }

    effective.sort();
    effective.dedup();
    (effective, detected)
}

/// Install or update MCP config for selected editors.
pub fn configure_editors(opts: EditorConfigureOptions) -> EditorConfigureResult {
    let (targets, detected) = resolve_targets(
        &opts.repo_path,
        opts.home.as_deref(),
        &opts.targets,
        opts.include_safe_defaults,
    );
    let command = opts.command.clone().unwrap_or_else(resolve_cortex_command);
    let args = cortex_mcp_args();
    let mode_str = match opts.mode {
        EditorConfigureMode::Install => "install",
        EditorConfigureMode::Update => "update",
    };

    let mut result = EditorConfigureResult {
        mode: mode_str.into(),
        targets: targets.clone(),
        detected,
        ..Default::default()
    };

    for t in &targets {
        match t.as_str() {
            "cursor" => match write_cursor_mcp(CursorMcpOptions {
                repo_path: opts.repo_path.clone(),
                command: Some(command.clone()),
                args: Some(args.clone()),
                backup: opts.backup,
                mcp_json_path: None,
            }) {
                Ok(r) => {
                    result
                        .actions
                        .push(format!("cursor: {}", summarize_merge(&r.merge)));
                    result.cursor = Some(r);
                }
                Err(e) => result.warnings.push(format!("cursor: {e}")),
            },
            "hermes" => {
                let hopts = HermesConfigOptions {
                    home: opts.home.clone(),
                    command: Some(command.clone()),
                    args: Some(args.clone()),
                    backup: opts.backup,
                    project_snippet: Some(opts.repo_path.clone()),
                    agents_md: Some(opts.repo_path.join("AGENTS.md")),
                    ..Default::default()
                };
                match write_hermes_mcp(hopts) {
                    Ok(r) => {
                        result.actions.push(format!(
                            "hermes: {} ({})",
                            r.config_path,
                            if r.unchanged {
                                "unchanged"
                            } else if r.created {
                                "created"
                            } else {
                                "updated"
                            }
                        ));
                        result.hermes = Some(r);
                    }
                    Err(e) => result.warnings.push(format!("hermes: {e}")),
                }
            }
            "codex" => {
                let path = opts.repo_path.join(".config/codex/mcp.json");
                match merge_named_json_server(&path, &command, &args, opts.backup) {
                    Ok(r) => {
                        result
                            .actions
                            .push(format!("codex: {}", summarize_merge(&r)));
                        result.codex = Some(r);
                    }
                    Err(e) => result.warnings.push(format!("codex: {e}")),
                }
            }
            "grok" => {
                let path = opts.repo_path.join(".grok/mcp.json");
                match merge_named_json_server(&path, &command, &args, opts.backup) {
                    Ok(r) => {
                        result
                            .actions
                            .push(format!("grok: {}", summarize_merge(&r)));
                        result.grok = Some(r);
                    }
                    Err(e) => result.warnings.push(format!("grok: {e}")),
                }
            }
            "claude" => {
                let path = opts.repo_path.join(".claude/mcp.json");
                match merge_named_json_server(&path, &command, &args, opts.backup) {
                    Ok(r) => {
                        result
                            .actions
                            .push(format!("claude: {}", summarize_merge(&r)));
                        result.claude = Some(r);
                    }
                    Err(e) => result.warnings.push(format!("claude: {e}")),
                }
                // Also common: .cursor/mcp.json for Claude Desktop adjacent
            }
            "zed" => {
                let path = opts.repo_path.join("zed-context-servers.json");
                let doc = serde_json::json!({
                    "context_servers": {
                        CODECORTEX_SERVER_NAME: {
                            "source": "custom",
                            "command": command,
                            "args": args,
                        }
                    }
                });
                match write_json_doc(&path, &doc, opts.backup) {
                    Ok(()) => {
                        result
                            .actions
                            .push(format!("zed: wrote {}", path.display()));
                        result.zed = Some(path.display().to_string());
                    }
                    Err(e) => result.warnings.push(format!("zed: {e}")),
                }
            }
            "gemini" => {
                let path = opts.repo_path.join("gemini-mcp.json");
                match merge_named_json_server(&path, &command, &args, opts.backup) {
                    Ok(r) => {
                        result
                            .actions
                            .push(format!("gemini: {}", summarize_merge(&r)));
                        result.gemini = Some(r);
                    }
                    Err(e) => result.warnings.push(format!("gemini: {e}")),
                }
            }
            "cli" => {
                result
                    .actions
                    .push("cli: no MCP file (use cortex mcp start)".into());
            }
            other => result
                .warnings
                .push(format!("unknown target skipped: {other}")),
        }
    }

    result
}

fn summarize_merge(m: &MergeResult) -> String {
    if m.unchanged {
        format!("{} unchanged", m.path)
    } else if m.created {
        format!("{} created", m.path)
    } else {
        format!("{} updated", m.path)
    }
}

fn merge_named_json_server(
    path: &Path,
    command: &str,
    args: &[String],
    backup: bool,
) -> std::io::Result<MergeResult> {
    let mut servers = Map::new();
    servers.insert(
        CODECORTEX_SERVER_NAME.to_string(),
        serde_json::json!({"command": command, "args": args}),
    );
    merge_mcp_servers_json(path, servers, backup)
}

fn write_json_doc(path: &Path, doc: &serde_json::Value, backup: bool) -> std::io::Result<()> {
    if backup && path.exists() {
        let bak = PathBuf::from(format!("{}{}", path.display(), super::BACKUP_SUFFIX));
        std::fs::copy(path, bak)?;
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let s = serde_json::to_string_pretty(doc)
        .map_err(|e| std::io::Error::new(std::io::ErrorKind::InvalidData, e))?;
    std::fs::write(path, s)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn update_cursor_and_hermes_idempotent() {
        let home = TempDir::new().unwrap();
        let repo = TempDir::new().unwrap();
        fs::create_dir_all(repo.path().join(".cursor")).unwrap();
        fs::create_dir_all(home.path().join(".hermes")).unwrap();

        let opts = EditorConfigureOptions {
            repo_path: repo.path().to_path_buf(),
            targets: vec!["cursor".into(), "hermes".into()],
            mode: EditorConfigureMode::Update,
            home: Some(home.path().to_path_buf()),
            command: Some("/bin/cortex".into()),
            backup: false,
            include_safe_defaults: false,
        };
        let r1 = configure_editors(opts.clone());
        assert!(r1.cursor.is_some());
        assert!(r1.hermes.is_some());
        let r2 = configure_editors(opts);
        assert!(r2.cursor.as_ref().unwrap().merge.unchanged);
        assert!(r2.hermes.as_ref().unwrap().unchanged);
    }
}
