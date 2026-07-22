//! Workspace editor install/status report.

use serde::Serialize;
use std::fs;
use std::path::{Path, PathBuf};

use super::CODECORTEX_SERVER_NAME;
use super::detect::{DetectedEditor, detect_editors_with_home};
use super::hermes::hermes_config_path;

#[derive(Debug, Clone, Serialize)]
pub struct EditorInstallStatus {
    pub id: String,
    pub detected: bool,
    pub confidence: f32,
    pub mcp_configured: bool,
    pub mcp_path: Option<String>,
    pub mcp_command: Option<String>,
    pub rules_present: bool,
    pub skills_present: bool,
    pub hooks_present: bool,
    pub notes: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct WorkspaceEditorStatus {
    pub repo_path: String,
    pub detected: Vec<DetectedEditor>,
    pub editors: Vec<EditorInstallStatus>,
    pub recommended_targets: Vec<String>,
}

pub fn workspace_editor_status(repo: &Path, home: Option<&Path>) -> WorkspaceEditorStatus {
    let detected = detect_editors_with_home(repo, home);
    let mut editors = Vec::new();

    editors.push(status_cursor(repo, &detected));
    editors.push(status_hermes(repo, home, &detected));
    editors.push(status_grok(repo, &detected));
    editors.push(status_codex(repo, home, &detected));
    editors.push(status_zed(repo, &detected));
    editors.push(status_claude(repo, &detected));
    editors.push(status_gemini(repo, &detected));

    let recommended_targets: Vec<String> = detected
        .iter()
        .filter(|d| d.confidence >= 0.4)
        .map(|d| d.id.clone())
        .collect();

    WorkspaceEditorStatus {
        repo_path: repo.display().to_string(),
        detected,
        editors,
        recommended_targets,
    }
}

fn find_detected<'a>(detected: &'a [DetectedEditor], id: &str) -> Option<&'a DetectedEditor> {
    detected.iter().find(|d| d.id == id)
}

fn status_cursor(repo: &Path, detected: &[DetectedEditor]) -> EditorInstallStatus {
    let d = find_detected(detected, "cursor");
    let mcp = repo.join(".cursor/mcp.json");
    let (mcp_configured, mcp_command) = read_json_mcp_command(&mcp);
    EditorInstallStatus {
        id: "cursor".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if mcp.exists() {
            Some(mcp.display().to_string())
        } else {
            None
        },
        mcp_command,
        rules_present: dir_has_codecortex(repo.join(".cursor/rules")),
        skills_present: repo.join(".cursor/skills").is_dir()
            || repo.join(".ai-sync/skills").is_dir(),
        hooks_present: repo.join(".cursor/hooks").is_dir()
            || repo.join(".cursor/hooks.json").is_file(),
        notes: vec![],
    }
}

fn status_hermes(
    repo: &Path,
    home: Option<&Path>,
    detected: &[DetectedEditor],
) -> EditorInstallStatus {
    let d = find_detected(detected, "hermes");
    let path = hermes_config_path(home, None);
    let (mcp_configured, mcp_command) = read_yaml_mcp_command(&path);
    let mut notes = Vec::new();
    if path.exists() && !mcp_configured {
        notes.push("Hermes config exists but mcp_servers.codecortex missing".into());
    }
    if repo.join("AGENTS.md").is_file() {
        notes.push("AGENTS.md present (shared guidance)".into());
    }
    EditorInstallStatus {
        id: "hermes".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if path.exists() {
            Some(path.display().to_string())
        } else {
            None
        },
        mcp_command,
        rules_present: false,
        skills_present: repo.join(".ai-sync/skills/codecortex-hermes").is_dir()
            || repo.join(".ai-sync/skills").is_dir(),
        hooks_present: false,
        notes,
    }
}

fn status_grok(repo: &Path, detected: &[DetectedEditor]) -> EditorInstallStatus {
    let d = find_detected(detected, "grok");
    let mcp = repo.join(".grok/mcp.json");
    let (mcp_configured, mcp_command) = read_json_mcp_command(&mcp);
    EditorInstallStatus {
        id: "grok".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if mcp.exists() {
            Some(mcp.display().to_string())
        } else {
            None
        },
        mcp_command,
        rules_present: false,
        skills_present: repo.join(".grok/skills").is_dir(),
        hooks_present: repo.join(".grok/hooks").is_dir(),
        notes: vec![],
    }
}

fn status_codex(
    repo: &Path,
    home: Option<&Path>,
    detected: &[DetectedEditor],
) -> EditorInstallStatus {
    let d = find_detected(detected, "codex");
    let project = repo.join(".config/codex/mcp.json");
    let user = home.map(|h| h.join(".config/codex/mcp.json"));
    let path = if project.exists() {
        project
    } else {
        user.unwrap_or(project)
    };
    let (mcp_configured, mcp_command) = read_json_mcp_command(&path);
    EditorInstallStatus {
        id: "codex".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if path.exists() {
            Some(path.display().to_string())
        } else {
            None
        },
        mcp_command,
        rules_present: false,
        skills_present: false,
        hooks_present: false,
        notes: vec![],
    }
}

fn status_zed(repo: &Path, detected: &[DetectedEditor]) -> EditorInstallStatus {
    let d = find_detected(detected, "zed");
    let mcp = repo.join("zed-context-servers.json");
    let mcp_configured = mcp.is_file()
        && fs::read_to_string(&mcp)
            .map(|s| s.contains("codecortex"))
            .unwrap_or(false);
    EditorInstallStatus {
        id: "zed".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if mcp.exists() {
            Some(mcp.display().to_string())
        } else {
            None
        },
        mcp_command: None,
        rules_present: false,
        skills_present: false,
        hooks_present: false,
        notes: vec![],
    }
}

fn status_claude(repo: &Path, detected: &[DetectedEditor]) -> EditorInstallStatus {
    let d = find_detected(detected, "claude");
    let mcp = repo.join(".claude/mcp.json");
    let (mcp_configured, mcp_command) = read_json_mcp_command(&mcp);
    EditorInstallStatus {
        id: "claude".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if mcp.exists() {
            Some(mcp.display().to_string())
        } else {
            None
        },
        mcp_command,
        rules_present: false,
        skills_present: false,
        hooks_present: false,
        notes: vec![],
    }
}

fn status_gemini(repo: &Path, detected: &[DetectedEditor]) -> EditorInstallStatus {
    let d = find_detected(detected, "gemini");
    let mcp = if repo.join("gemini-mcp.json").exists() {
        repo.join("gemini-mcp.json")
    } else {
        repo.join("GEMINI_MCP.json")
    };
    let (mcp_configured, mcp_command) = read_json_mcp_command(&mcp);
    EditorInstallStatus {
        id: "gemini".into(),
        detected: d.is_some(),
        confidence: d.map(|x| x.confidence).unwrap_or(0.0),
        mcp_configured,
        mcp_path: if mcp.exists() {
            Some(mcp.display().to_string())
        } else {
            None
        },
        mcp_command,
        rules_present: false,
        skills_present: false,
        hooks_present: false,
        notes: vec![],
    }
}

fn dir_has_codecortex(dir: PathBuf) -> bool {
    if !dir.is_dir() {
        return false;
    }
    fs::read_dir(dir)
        .map(|rd| {
            rd.filter_map(|e| e.ok())
                .any(|e| e.file_name().to_string_lossy().contains("codecortex"))
        })
        .unwrap_or(false)
}

fn read_json_mcp_command(path: &Path) -> (bool, Option<String>) {
    if !path.is_file() {
        return (false, None);
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return (false, None);
    };
    let Ok(v) = serde_json::from_str::<serde_json::Value>(&raw) else {
        return (false, None);
    };
    let server = v
        .get("mcpServers")
        .or_else(|| v.get("mcp_servers"))
        .and_then(|s| s.get(CODECORTEX_SERVER_NAME));
    match server {
        Some(s) => (
            true,
            s.get("command")
                .and_then(|c| c.as_str())
                .map(|s| s.to_string()),
        ),
        None => (false, None),
    }
}

fn read_yaml_mcp_command(path: &Path) -> (bool, Option<String>) {
    if !path.is_file() {
        return (false, None);
    }
    let Ok(raw) = fs::read_to_string(path) else {
        return (false, None);
    };
    let Ok(v) = serde_yml::from_str::<serde_json::Value>(&raw) else {
        return (false, None);
    };
    let server = v
        .get("mcp_servers")
        .and_then(|s| s.get(CODECORTEX_SERVER_NAME));
    match server {
        Some(s) => (
            true,
            s.get("command")
                .and_then(|c| c.as_str())
                .map(|s| s.to_string()),
        ),
        None => (false, None),
    }
}
