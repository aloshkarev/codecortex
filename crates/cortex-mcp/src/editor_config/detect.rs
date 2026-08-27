//! Multi-evidence editor detection with confidence scores.

use serde::Serialize;
use std::path::{Path, PathBuf};

/// One detected editor host with evidence and recommended actions.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct DetectedEditor {
    /// Stable id: cursor | hermes | grok | codex | zed | claude | gemini
    pub id: String,
    /// 0.0–1.0 confidence from stacked evidence
    pub confidence: f32,
    /// Project-local marker paths that contributed
    pub project_markers: Vec<PathBuf>,
    /// User-level config paths that contributed
    pub user_config_paths: Vec<PathBuf>,
    /// Suggested actions (install_mcp, update_mcp, install_skills, …)
    pub recommended_actions: Vec<String>,
}

/// Detect editors for `repo` using the process HOME.
pub fn detect_editors(repo: &Path) -> Vec<DetectedEditor> {
    let home = dirs_home();
    detect_editors_with_home(repo, home.as_deref())
}

/// Detect editors with an explicit home (tests inject temp HOME).
pub fn detect_editors_with_home(repo: &Path, home: Option<&Path>) -> Vec<DetectedEditor> {
    let mut out = Vec::new();

    if let Some(e) = detect_cursor(repo, home) {
        out.push(e);
    }
    if let Some(e) = detect_hermes(repo, home) {
        out.push(e);
    }
    if let Some(e) = detect_grok(repo, home) {
        out.push(e);
    }
    if let Some(e) = detect_codex(repo, home) {
        out.push(e);
    }
    if let Some(e) = detect_zed(repo, home) {
        out.push(e);
    }
    if let Some(e) = detect_claude(repo, home) {
        out.push(e);
    }
    if let Some(e) = detect_gemini(repo, home) {
        out.push(e);
    }

    out.sort_by(|a, b| {
        b.confidence
            .partial_cmp(&a.confidence)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.id.cmp(&b.id))
    });
    out
}

fn dirs_home() -> Option<PathBuf> {
    std::env::var_os("HOME")
        .or_else(|| std::env::var_os("USERPROFILE"))
        .map(PathBuf::from)
}

fn push_marker(markers: &mut Vec<PathBuf>, path: PathBuf) {
    if path.exists() {
        markers.push(path);
    }
}

fn confidence_from_counts(
    project_n: usize,
    user_n: usize,
    env_boost: bool,
    path_boost: bool,
) -> f32 {
    let mut c = 0.0f32;
    c += (project_n as f32 * 0.35).min(0.7);
    c += (user_n as f32 * 0.4).min(0.8);
    if env_boost {
        c += 0.25;
    }
    if path_boost {
        c += 0.2;
    }
    c.min(1.0)
}

fn on_path(bin: &str) -> bool {
    std::env::var_os("PATH")
        .map(|p| {
            std::env::split_paths(&p).any(|dir| {
                let candidate = dir.join(bin);
                candidate.is_file()
            })
        })
        .unwrap_or(false)
}

fn detect_cursor(repo: &Path, home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    let mut user = Vec::new();
    push_marker(&mut project, repo.join(".cursor"));
    push_marker(&mut project, repo.join(".cursor/mcp.json"));
    push_marker(&mut project, repo.join(".cursor/rules"));
    if let Some(h) = home {
        push_marker(&mut user, h.join(".cursor"));
        push_marker(&mut user, h.join(".cursor/mcp.json"));
    }
    if project.is_empty() && user.is_empty() {
        return None;
    }
    let conf = confidence_from_counts(project.len(), user.len(), false, false);
    let mut actions = vec![
        "install_mcp".into(),
        "install_skills".into(),
        "install_rules".into(),
    ];
    if project.iter().any(|p| p.ends_with("mcp.json"))
        || user.iter().any(|p| p.ends_with("mcp.json"))
    {
        actions.push("update_mcp".into());
    }
    Some(DetectedEditor {
        id: "cursor".into(),
        confidence: conf.max(0.35),
        project_markers: project,
        user_config_paths: user,
        recommended_actions: actions,
    })
}

/// Hermes requires user config / env / PATH — never AGENTS.md alone.
fn detect_hermes(repo: &Path, home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    let mut user = Vec::new();
    push_marker(&mut project, repo.join(".hermes"));
    push_marker(
        &mut project,
        repo.join(".hermes/codecortex-mcp.snippet.yaml"),
    );

    let hermes_env = std::env::var_os("HERMES_CONFIG").is_some()
        || std::env::var_os("HERMES_MCP").is_some()
        || std::env::var_os("HERMES_HOME").is_some();
    if let Ok(cfg) = std::env::var("HERMES_CONFIG") {
        push_marker(&mut user, PathBuf::from(cfg));
    }
    if let Some(h) = home {
        push_marker(&mut user, h.join(".hermes"));
        push_marker(&mut user, h.join(".hermes/config.yaml"));
    }
    let path_hit = on_path("hermes");

    // Require at least one strong signal: user config, env, PATH, or project .hermes/
    if user.is_empty() && !hermes_env && !path_hit && project.is_empty() {
        return None;
    }
    // AGENTS.md alone is intentionally ignored (shared with Codex/Grok).
    let conf = confidence_from_counts(project.len(), user.len(), hermes_env, path_hit);
    if conf < 0.2 && !path_hit && !hermes_env {
        return None;
    }
    Some(DetectedEditor {
        id: "hermes".into(),
        confidence: conf.max(0.4),
        project_markers: project,
        user_config_paths: user,
        recommended_actions: vec![
            "install_mcp".into(),
            "update_mcp".into(),
            "install_skills".into(),
            "merge_agents_md".into(),
        ],
    })
}

fn detect_grok(repo: &Path, home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    let mut user = Vec::new();
    push_marker(&mut project, repo.join(".grok"));
    push_marker(&mut project, repo.join(".grok/settings.json"));
    push_marker(&mut project, repo.join(".grok/mcp.json"));
    if let Some(h) = home {
        push_marker(&mut user, h.join(".grok"));
        push_marker(&mut user, h.join(".grok/settings.json"));
    }
    if project.is_empty() && user.is_empty() {
        return None;
    }
    Some(DetectedEditor {
        id: "grok".into(),
        confidence: confidence_from_counts(project.len(), user.len(), false, false).max(0.35),
        project_markers: project,
        user_config_paths: user,
        recommended_actions: vec!["install_mcp".into(), "install_skills".into()],
    })
}

fn detect_codex(repo: &Path, home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    let mut user = Vec::new();
    push_marker(&mut project, repo.join(".config/codex"));
    push_marker(&mut project, repo.join(".config/codex/mcp.json"));
    // Codex often uses AGENTS.md but that alone is weak
    let agents = repo.join("AGENTS.md");
    let has_agents = agents.is_file();
    if let Some(h) = home {
        push_marker(&mut user, h.join(".codex"));
        push_marker(&mut user, h.join(".config/codex"));
        push_marker(&mut user, h.join(".config/codex/mcp.json"));
    }
    let env_boost =
        std::env::var_os("CODEX_MCP").is_some() || std::env::var_os("CODEX_HOME").is_some();
    if project.is_empty() && user.is_empty() && !env_boost && !has_agents {
        return None;
    }
    if has_agents {
        project.push(agents);
    }
    let mut conf = confidence_from_counts(
        project.len().saturating_sub(if has_agents { 1 } else { 0 }),
        user.len(),
        env_boost,
        false,
    );
    if has_agents && conf < 0.3 {
        conf = 0.3; // weak signal only
    }
    if conf < 0.25 && !env_boost {
        return None;
    }
    Some(DetectedEditor {
        id: "codex".into(),
        confidence: conf,
        project_markers: project,
        user_config_paths: user,
        recommended_actions: vec!["install_mcp".into(), "merge_agents_md".into()],
    })
}

fn detect_zed(repo: &Path, home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    let mut user = Vec::new();
    push_marker(&mut project, repo.join(".zed"));
    push_marker(&mut project, repo.join("zed-context-servers.json"));
    if let Some(h) = home {
        push_marker(&mut user, h.join(".config/zed"));
        push_marker(&mut user, h.join(".config/zed/settings.json"));
    }
    if project.is_empty() && user.is_empty() {
        return None;
    }
    Some(DetectedEditor {
        id: "zed".into(),
        confidence: confidence_from_counts(project.len(), user.len(), false, false).max(0.35),
        project_markers: project,
        user_config_paths: user,
        recommended_actions: vec!["install_mcp".into()],
    })
}

fn detect_claude(repo: &Path, home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    let mut user = Vec::new();
    push_marker(&mut project, repo.join("CLAUDE.md"));
    push_marker(&mut project, repo.join(".claude"));
    push_marker(&mut project, repo.join(".claude/mcp.json"));
    if let Some(h) = home {
        push_marker(&mut user, h.join(".config/claude"));
        push_marker(&mut user, h.join(".claude"));
    }
    if project.is_empty() && user.is_empty() {
        return None;
    }
    Some(DetectedEditor {
        id: "claude".into(),
        confidence: confidence_from_counts(project.len(), user.len(), false, false).max(0.35),
        project_markers: project,
        user_config_paths: user,
        recommended_actions: vec!["install_mcp".into()],
    })
}

fn detect_gemini(repo: &Path, _home: Option<&Path>) -> Option<DetectedEditor> {
    let mut project = Vec::new();
    push_marker(&mut project, repo.join("GEMINI.md"));
    push_marker(&mut project, repo.join("gemini-mcp.json"));
    push_marker(&mut project, repo.join("GEMINI_MCP.json"));
    if project.is_empty() {
        return None;
    }
    Some(DetectedEditor {
        id: "gemini".into(),
        confidence: confidence_from_counts(project.len(), 0, false, false).max(0.4),
        project_markers: project,
        user_config_paths: vec![],
        recommended_actions: vec!["install_mcp".into()],
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn detects_cursor_from_project_marker() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".cursor")).unwrap();
        let found = detect_editors_with_home(tmp.path(), None);
        let c = found.iter().find(|e| e.id == "cursor").expect("cursor");
        assert!(c.confidence >= 0.35);
        assert!(!c.project_markers.is_empty());
    }

    #[test]
    fn hermes_not_detected_from_agents_md_alone() {
        let tmp = TempDir::new().unwrap();
        fs::write(tmp.path().join("AGENTS.md"), "# agents\n").unwrap();
        // Empty home: no ~/.hermes. Hermes may still appear if `hermes` is on PATH or
        // HERMES_* env is set on the host — but AGENTS.md must never be a project marker.
        let empty_home = TempDir::new().unwrap();
        let found = detect_editors_with_home(tmp.path(), Some(empty_home.path()));
        if let Some(h) = found.iter().find(|e| e.id == "hermes") {
            assert!(
                !h.project_markers.iter().any(|p| p.ends_with("AGENTS.md")),
                "AGENTS.md must not be treated as a Hermes project marker"
            );
            assert!(
                h.user_config_paths.is_empty(),
                "empty home must not contribute Hermes user paths"
            );
        }
    }

    #[test]
    fn detects_hermes_from_home_config() {
        let home = TempDir::new().unwrap();
        let repo = TempDir::new().unwrap();
        fs::create_dir_all(home.path().join(".hermes")).unwrap();
        fs::write(home.path().join(".hermes/config.yaml"), "mcp_servers: {}\n").unwrap();
        let found = detect_editors_with_home(repo.path(), Some(home.path()));
        let h = found.iter().find(|e| e.id == "hermes").expect("hermes");
        assert!(h.confidence >= 0.4);
        assert!(!h.user_config_paths.is_empty());
    }

    #[test]
    fn detects_grok_from_project() {
        let tmp = TempDir::new().unwrap();
        fs::create_dir_all(tmp.path().join(".grok")).unwrap();
        let found = detect_editors_with_home(tmp.path(), None);
        assert!(found.iter().any(|e| e.id == "grok"));
    }
}
