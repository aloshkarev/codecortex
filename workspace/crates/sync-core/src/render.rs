use std::collections::BTreeMap;
use std::path::Path;

use handlebars::Handlebars;
use serde::Deserialize;
use serde_json::{Value, json};

use crate::config::{Language, ProjectManifest};
use crate::error::{Result, SyncError};
use crate::fs::FileSystem;

#[derive(Debug, Clone, Default)]
pub struct RenderedTargets {
    pub cursor_rules: BTreeMap<String, String>,
    pub cursor_mcp_json: Option<String>,
    pub zed_rules: Option<String>,
    pub claude_md: Option<String>,
    pub gemini_md: Option<String>,
    pub codex_md: Option<String>,
    pub grok_md: Option<String>,
    pub hermes_md: Option<String>,
    pub skill_assets: BTreeMap<String, String>,
    pub agent_assets: BTreeMap<String, String>,
    pub memory_bank_mdc: Option<String>,
    pub memory_bank_path: Option<String>,
}

#[derive(Debug, Clone, Copy)]
pub struct TargetInclusion {
    pub cursor: bool,
    pub zed: bool,
    pub cli: bool,
    pub codex: bool,
    pub grok: bool,
    pub hermes: bool,
    pub gemini: bool,
}

pub fn load_rule_sources(
    fs: &dyn FileSystem,
    global_root: &Path,
    langs: &[Language],
) -> Result<Vec<(String, String)>> {
    let mut sources = Vec::new();
    let global_dir = global_root.join("instructions/global");
    if fs.exists(&global_dir) {
        let mut files = fs.read_dir(&global_dir)?;
        files.sort();
        for path in files {
            if path.extension().and_then(|e| e.to_str()) != Some("md") {
                continue;
            }
            let stem = path.file_stem().and_then(|s| s.to_str()).ok_or_else(|| {
                SyncError::InvalidConfig(format!("invalid global rule name: {path:?}"))
            })?;
            let body = fs.read_to_string(&path)?;
            sources.push((stem.to_string(), body));
        }
    }

    for lang in langs {
        let name = match lang {
            Language::C => "c",
            Language::Rust => "rust",
            Language::Cpp => "cpp",
            Language::Go => "go",
            Language::Python => "python",
            Language::Typescript => "typescript",
        };
        let path = global_root.join(format!("instructions/lang/{name}.md"));
        if fs.exists(&path) {
            let body = fs.read_to_string(&path)?;
            sources.push((name.to_string(), body));
        }
    }
    Ok(sources)
}

pub fn render_targets(
    fs: &dyn FileSystem,
    project_root: &Path,
    global_root: &Path,
    manifest: &ProjectManifest,
    langs: &[Language],
    include: TargetInclusion,
) -> Result<RenderedTargets> {
    let mut rendered = RenderedTargets::default();
    let sources = load_rule_sources(fs, global_root, langs)?;

    if include.cursor {
        for (name, content) in &sources {
            rendered.cursor_rules.insert(
                format!("{name}.mdc"),
                format!(
                    "<!-- managed-by: rulesync -->\n# {}\n\n{}",
                    name.to_uppercase(),
                    content
                ),
            );
        }
        rendered.cursor_mcp_json = Some(render_mcp(
            fs,
            project_root,
            global_root,
            &manifest.activation.mcp_servers,
        )?);
        if manifest.memory_bank.enabled {
            rendered.memory_bank_mdc = Some(render_memory_bank(fs, project_root, manifest, langs)?);
            rendered.memory_bank_path = Some(manifest.memory_bank.path.clone());
        }
    }

    if include.zed {
        rendered.zed_rules = Some(render_rules_file("Zed", &sources));
    }
    if include.cli {
        rendered.claude_md = Some(render_agent_file("Claude", &sources));
        rendered.gemini_md = Some(render_agent_file("Gemini", &sources));
    }
    if include.codex {
        rendered.codex_md = Some(render_agent_file("Codex", &sources));
    }
    if include.grok {
        rendered.grok_md = Some(render_agent_file("Grok", &sources));
    }
    if include.hermes {
        rendered.hermes_md = Some(render_agent_file("Hermes", &sources));
    }
    if include.gemini {
        rendered.gemini_md = Some(render_agent_file("Gemini", &sources));
    }
    rendered.skill_assets = load_skill_assets(fs, global_root, &manifest.activation.skills)?;
    rendered.agent_assets = load_agent_assets(fs, global_root, &manifest.activation.agents)?;
    Ok(rendered)
}

fn render_rules_file(tool: &str, sources: &[(String, String)]) -> String {
    let hb = Handlebars::new();
    let template = "# managed-by: rulesync\n# {{tool}} rules\n\n{{#each sources as |s|}}## {{s.0}}\n\n{{s.1}}\n\n{{/each}}";
    hb.render_template(template, &json!({"tool": tool, "sources": sources}))
        .unwrap_or_else(|_| render_rules_file_fallback(tool, sources))
}

fn render_rules_file_fallback(tool: &str, sources: &[(String, String)]) -> String {
    let mut out = format!("# managed-by: rulesync\n# {tool} rules\n\n");
    for (name, body) in sources {
        out.push_str(&format!("## {name}\n\n{body}\n\n"));
    }
    out
}

fn render_agent_file(tool: &str, sources: &[(String, String)]) -> String {
    let hb = Handlebars::new();
    let template = "<!-- managed-by: rulesync -->\n# {{tool}} Instructions\n\n{{#each sources as |s|}}## {{s.0}}\n\n{{s.1}}\n\n{{/each}}";
    hb.render_template(template, &json!({"tool": tool, "sources": sources}))
        .unwrap_or_else(|_| render_agent_file_fallback(tool, sources))
}

fn render_agent_file_fallback(tool: &str, sources: &[(String, String)]) -> String {
    let mut out = format!("<!-- managed-by: rulesync -->\n# {tool} Instructions\n\n");
    for (name, body) in sources {
        out.push_str(&format!("## {name}\n\n{body}\n\n"));
    }
    out
}

fn render_mcp(
    fs: &dyn FileSystem,
    project_root: &Path,
    global_root: &Path,
    selected_servers: &[String],
) -> Result<String> {
    let policy = load_mcp_policy(fs, global_root)?;
    let servers_toml = global_root.join("mcp/servers.toml");
    let mut managed_servers: Value = json!({});
    if fs.exists(&servers_toml) {
        let raw = fs.read_to_string(&servers_toml)?;
        let parsed: toml::Value = toml::from_str(&raw).map_err(|source| SyncError::Toml {
            path: servers_toml,
            source,
        })?;
        managed_servers = serde_json::to_value(parsed)
            .map_err(|e| SyncError::InvalidConfig(format!("MCP conversion error: {e}")))?;
    }
    validate_required_mcp_servers(&managed_servers, &policy)?;
    managed_servers = filter_managed_servers(managed_servers, selected_servers);

    let existing_mcp = project_root.join(".cursor/mcp.json");
    let existing = if fs.exists(&existing_mcp) {
        let raw = fs.read_to_string(&existing_mcp)?;
        serde_json::from_str(&raw).map_err(|source| SyncError::Json {
            path: existing_mcp,
            source,
        })?
    } else {
        json!({})
    };

    let mcp = merge_mcp_json(existing, managed_servers, &policy.merge.managed_by);
    serde_json::to_string_pretty(&mcp)
        .map_err(|e| SyncError::InvalidConfig(format!("MCP serialization error: {e}")))
}

fn merge_mcp_json(existing: Value, managed_servers: Value, managed_by: &str) -> Value {
    let existing_obj = existing.as_object().cloned().unwrap_or_default();
    let managed_obj = managed_servers.as_object().cloned().unwrap_or_default();

    let mut merged_root = serde_json::Map::new();
    for (k, v) in existing_obj {
        if k != "servers" && k != "managedBy" && k != "managedServers" {
            merged_root.insert(k, v);
        }
    }

    let mut existing_servers = existing
        .get("servers")
        .and_then(Value::as_object)
        .cloned()
        .unwrap_or_default();
    let mut managed_server_names: Vec<String> = Vec::new();
    for (name, managed_value) in managed_obj {
        managed_server_names.push(name.clone());
        let merged_server = match (existing_servers.get(&name), managed_value) {
            (Some(Value::Object(old_obj)), Value::Object(new_obj)) => {
                let mut merged_obj = old_obj.clone();
                for (k, v) in new_obj {
                    merged_obj.insert(k, v);
                }
                Value::Object(merged_obj)
            }
            (_, replacement) => replacement,
        };
        existing_servers.insert(name, merged_server);
    }
    managed_server_names.sort();

    merged_root.insert(
        "managedBy".to_string(),
        Value::String(managed_by.to_string()),
    );
    merged_root.insert(
        "managedServers".to_string(),
        Value::Array(
            managed_server_names
                .into_iter()
                .map(Value::String)
                .collect(),
        ),
    );
    merged_root.insert("servers".to_string(), Value::Object(existing_servers));

    Value::Object(merged_root)
}

#[derive(Debug, Deserialize)]
struct McpPolicy {
    #[serde(default)]
    merge: McpMergePolicy,
    #[serde(default)]
    healthcheck: McpHealthPolicy,
}

#[derive(Debug, Default, Deserialize)]
struct McpMergePolicy {
    #[serde(default = "default_managed_by")]
    managed_by: String,
}

#[derive(Debug, Default, Deserialize)]
struct McpHealthPolicy {
    #[serde(default)]
    fail_open: bool,
    #[serde(default)]
    required_servers: Vec<String>,
}

impl Default for McpPolicy {
    fn default() -> Self {
        Self {
            merge: McpMergePolicy {
                managed_by: default_managed_by(),
            },
            healthcheck: McpHealthPolicy::default(),
        }
    }
}

fn default_managed_by() -> String {
    "agentsync".to_string()
}

fn load_mcp_policy(fs: &dyn FileSystem, global_root: &Path) -> Result<McpPolicy> {
    let path = global_root.join("mcp/policies.toml");
    if !fs.exists(&path) {
        return Ok(McpPolicy::default());
    }
    let raw = fs.read_to_string(&path)?;
    toml::from_str(&raw).map_err(|source| SyncError::Toml { path, source })
}

fn validate_required_mcp_servers(managed_servers: &Value, policy: &McpPolicy) -> Result<()> {
    if policy.healthcheck.required_servers.is_empty() {
        return Ok(());
    }
    let mut missing = Vec::new();
    for server in &policy.healthcheck.required_servers {
        if managed_servers.get(server).is_none() {
            missing.push(server.clone());
        }
    }
    if !missing.is_empty() && !policy.healthcheck.fail_open {
        return Err(SyncError::InvalidConfig(format!(
            "required MCP servers missing from managed set: {missing:?}"
        )));
    }
    Ok(())
}

fn render_memory_bank(
    fs: &dyn FileSystem,
    project_root: &Path,
    manifest: &ProjectManifest,
    langs: &[Language],
) -> Result<String> {
    let path = project_root.join(&manifest.memory_bank.path);
    let existing = if manifest.memory_bank.preserve_overrides && fs.exists(&path) {
        Some(fs.read_to_string(&path)?)
    } else {
        None
    };
    let preserved = extract_memory_bank_overrides(existing.as_deref()).unwrap_or_else(|| {
        "- Add project-specific heuristics here.\n- Keep notes concise and actionable.\n"
            .to_string()
    });
    let language_list = langs
        .iter()
        .map(|lang| match lang {
            Language::C => "c",
            Language::Rust => "rust",
            Language::Cpp => "cpp",
            Language::Go => "go",
            Language::Python => "python",
            Language::Typescript => "typescript",
        })
        .collect::<Vec<_>>()
        .join(", ");
    let name = manifest
        .project_name
        .clone()
        .unwrap_or_else(|| "unknown-project".to_string());
    let description = manifest
        .project_profile
        .description
        .clone()
        .unwrap_or_else(|| "No project description set in .ai-sync.toml.".to_string());
    let tasks = if manifest.project_profile.tasks.is_empty() {
        "No explicit tasks declared.".to_string()
    } else {
        manifest.project_profile.tasks.join(", ")
    };
    let structure = if manifest.project_profile.structure.is_empty() {
        "No explicit structure tags declared.".to_string()
    } else {
        manifest.project_profile.structure.join(", ")
    };
    Ok(format!(
        "<!-- managed-by: rulesync -->\n# INIT_MEMORY_BANK\n\n## Project Profile\n- name: {name}\n- languages: {language_list}\n- description: {description}\n- structure: {structure}\n- active_tasks: {tasks}\n\n## Activated Assets\n- mcp_servers: {mcp}\n- skills: {skills}\n- agents: {agents}\n\n<!-- memory-bank-overrides:start -->\n{preserved}<!-- memory-bank-overrides:end -->\n",
        mcp = manifest.activation.mcp_servers.join(", "),
        skills = manifest.activation.skills.join(", "),
        agents = manifest.activation.agents.join(", "),
    ))
}

fn extract_memory_bank_overrides(content: Option<&str>) -> Option<String> {
    let body = content?;
    let start = body.find("<!-- memory-bank-overrides:start -->")?;
    let end = body.find("<!-- memory-bank-overrides:end -->")?;
    if end <= start {
        return None;
    }
    let chunk = &body[start + "<!-- memory-bank-overrides:start -->".len()..end];
    Some(chunk.to_string())
}

fn filter_managed_servers(servers: Value, selected_servers: &[String]) -> Value {
    if selected_servers.is_empty() {
        return servers;
    }
    let selected = selected_servers
        .iter()
        .cloned()
        .collect::<std::collections::BTreeSet<_>>();
    let mut out = serde_json::Map::new();
    if let Some(table) = servers.as_object() {
        for (name, value) in table {
            if selected.contains(name) {
                out.insert(name.clone(), value.clone());
            }
        }
    }
    Value::Object(out)
}

fn load_skill_assets(
    fs: &dyn FileSystem,
    global_root: &Path,
    selected_skills: &[String],
) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for skill_id in selected_skills {
        let path = global_root.join("skills").join(skill_id).join("SKILL.md");
        if !fs.exists(&path) {
            continue;
        }
        let content = fs.read_to_string(&path)?;
        out.insert(skill_id.clone(), content);
    }
    Ok(out)
}

fn load_agent_assets(
    fs: &dyn FileSystem,
    global_root: &Path,
    selected_agents: &[String],
) -> Result<BTreeMap<String, String>> {
    let mut out = BTreeMap::new();
    for agent_id in selected_agents {
        let path = global_root.join("agents").join(format!("{agent_id}.md"));
        if !fs.exists(&path) {
            continue;
        }
        let content = fs.read_to_string(&path)?;
        out.insert(agent_id.clone(), content);
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::{TargetInclusion, extract_memory_bank_overrides, merge_mcp_json, render_targets};
    use crate::config::ProjectManifest;
    use serde_json::json;

    #[test]
    fn mcp_merge_preserves_user_sections() {
        let existing = json!({
            "workspaceMode": "strict",
            "servers": {
                "customUserServer": { "command": "user" },
                "cursor_ide_browser": { "enabled": false, "note": "keep me" }
            }
        });
        let managed = json!({
            "cursor_ide_browser": { "command": "cursor-ide-browser", "enabled": true },
            "user_dash_api": { "command": "user-dash-api", "enabled": true }
        });

        let merged = merge_mcp_json(existing, managed, "agentsync");
        assert_eq!(merged["workspaceMode"], "strict");
        assert_eq!(merged["servers"]["customUserServer"]["command"], "user");
        assert_eq!(merged["servers"]["cursor_ide_browser"]["enabled"], true);
        assert_eq!(merged["servers"]["cursor_ide_browser"]["note"], "keep me");
        assert_eq!(
            merged["servers"]["user_dash_api"]["command"],
            "user-dash-api"
        );
    }

    #[test]
    fn extracts_override_section_from_memory_bank() {
        let raw = r#"
# INIT_MEMORY_BANK
<!-- memory-bank-overrides:start -->
- Keep this note
<!-- memory-bank-overrides:end -->
"#;
        let chunk = extract_memory_bank_overrides(Some(raw)).expect("override");
        assert!(chunk.contains("Keep this note"));
    }

    #[test]
    fn render_targets_with_mock_fs() {
        use crate::fs::FileSystem;
        use crate::fs::mock::MockFileSystem;
        use std::path::PathBuf;

        let fs = MockFileSystem::new();
        let global_root = PathBuf::from("/global");
        let project_root = PathBuf::from("/project");

        fs.create_dir_all(&global_root.join("instructions/global"))
            .unwrap();
        fs.write(
            &global_root.join("instructions/global/security.md"),
            "Security rules",
        )
        .unwrap();

        let manifest = ProjectManifest::default();
        let include = TargetInclusion {
            cursor: true,
            zed: false,
            cli: false,
            codex: false,
            grok: false,
            hermes: false,
            gemini: false,
        };

        let rendered =
            render_targets(&fs, &project_root, &global_root, &manifest, &[], include).unwrap();

        assert!(rendered.cursor_rules.contains_key("security.mdc"));
        assert!(rendered.cursor_rules["security.mdc"].contains("Security rules"));
    }
}
