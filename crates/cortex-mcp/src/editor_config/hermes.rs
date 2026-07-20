//! Hermes Agent MCP configuration via `~/.hermes/config.yaml` `mcp_servers`.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value as JsonValue};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::{BACKUP_SUFFIX, CODECORTEX_SERVER_NAME, cortex_mcp_args, resolve_cortex_command};

#[derive(Debug, Clone)]
pub struct HermesConfigOptions {
    /// Override config path (else HERMES_CONFIG or ~/.hermes/config.yaml)
    pub config_path: Option<PathBuf>,
    /// HOME for resolving default path (tests)
    pub home: Option<PathBuf>,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub backup: bool,
    /// Also write project snippet under repo/.hermes/
    pub project_snippet: Option<PathBuf>,
    /// Merge CodeCortex section into repo AGENTS.md
    pub agents_md: Option<PathBuf>,
}

impl Default for HermesConfigOptions {
    fn default() -> Self {
        Self {
            config_path: None,
            home: None,
            command: None,
            args: None,
            backup: true,
            project_snippet: None,
            agents_md: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct HermesWriteResult {
    pub config_path: String,
    pub created: bool,
    pub updated: bool,
    pub unchanged: bool,
    pub backed_up: bool,
    pub command: String,
    pub args: Vec<String>,
    pub project_snippet: Option<String>,
    pub agents_md_updated: bool,
    pub warnings: Vec<String>,
}

/// Resolve Hermes config path.
pub fn hermes_config_path(home: Option<&Path>, override_path: Option<&Path>) -> PathBuf {
    if let Some(p) = override_path {
        return p.to_path_buf();
    }
    if let Ok(env) = std::env::var("HERMES_CONFIG") {
        return PathBuf::from(env);
    }
    let base = home
        .map(|h| h.to_path_buf())
        .or_else(|| std::env::var_os("HOME").map(PathBuf::from))
        .or_else(|| std::env::var_os("USERPROFILE").map(PathBuf::from))
        .unwrap_or_else(|| PathBuf::from("."));
    base.join(".hermes").join("config.yaml")
}

/// Upsert `mcp_servers.codecortex` into a YAML document string; returns new YAML + whether changed.
pub fn merge_hermes_mcp_servers(
    existing_yaml: &str,
    command: &str,
    args: &[String],
) -> Result<(String, bool), String> {
    let mut root: JsonValue = if existing_yaml.trim().is_empty() {
        serde_json::json!({})
    } else {
        serde_yml::from_str(existing_yaml).map_err(|e| format!("parse hermes yaml: {e}"))?
    };

    if !root.is_object() {
        root = serde_json::json!({});
    }
    let obj = root.as_object_mut().expect("object");

    let servers = obj
        .entry("mcp_servers".to_string())
        .or_insert_with(|| JsonValue::Object(Map::new()));
    if !servers.is_object() {
        *servers = JsonValue::Object(Map::new());
    }
    let map = servers.as_object_mut().expect("mcp_servers map");

    let entry = serde_json::json!({
        "command": command,
        "args": args,
    });

    let changed = match map.get(CODECORTEX_SERVER_NAME) {
        Some(prev) if prev == &entry => false,
        _ => {
            map.insert(CODECORTEX_SERVER_NAME.to_string(), entry);
            true
        }
    };

    let yaml = serde_yml::to_string(&root).map_err(|e| format!("serialize hermes yaml: {e}"))?;
    Ok((yaml, changed))
}

/// Write Hermes MCP config (user-level yaml) and optional project helpers.
pub fn write_hermes_mcp(opts: HermesConfigOptions) -> io::Result<HermesWriteResult> {
    let path = hermes_config_path(opts.home.as_deref(), opts.config_path.as_deref());
    let command = opts.command.unwrap_or_else(resolve_cortex_command);
    let args = opts.args.unwrap_or_else(cortex_mcp_args);
    let mut warnings = Vec::new();

    let created = !path.exists();
    let existing = if path.exists() {
        fs::read_to_string(&path)?
    } else {
        String::new()
    };

    let (yaml, changed) = merge_hermes_mcp_servers(&existing, &command, &args)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;

    let mut backed_up = false;
    let mut updated = false;
    let unchanged = !created && !changed;

    if !unchanged {
        if opts.backup && path.exists() {
            let bak = PathBuf::from(format!("{}{}", path.display(), BACKUP_SUFFIX));
            fs::copy(&path, &bak)?;
            backed_up = true;
        }
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)?;
        }
        fs::write(&path, &yaml)?;
        updated = !created;
    }

    let mut project_snippet_path = None;
    if let Some(snippet_dir) = &opts.project_snippet {
        let dest = if snippet_dir.is_dir() || !snippet_dir.exists() {
            let d = if snippet_dir.ends_with(".hermes") {
                snippet_dir.clone()
            } else {
                snippet_dir.join(".hermes")
            };
            fs::create_dir_all(&d)?;
            d.join("codecortex-mcp.snippet.yaml")
        } else {
            snippet_dir.clone()
        };
        let mut map = Map::new();
        let mut servers = Map::new();
        servers.insert(
            CODECORTEX_SERVER_NAME.to_string(),
            serde_json::json!({"command": command, "args": args}),
        );
        map.insert("mcp_servers".into(), JsonValue::Object(servers));
        let body = serde_yml::to_string(&JsonValue::Object(map))
            .unwrap_or_else(|_| format!("mcp_servers:\n  {CODECORTEX_SERVER_NAME}: {{}}\n"));
        let snippet = format!(
            "# Project-local Hermes MCP snippet — merge into ~/.hermes/config.yaml\n{body}"
        );
        fs::write(&dest, snippet)?;
        project_snippet_path = Some(dest.display().to_string());
    }

    let mut agents_md_updated = false;
    if let Some(agents) = &opts.agents_md {
        match merge_agents_md_codecortex_section(agents) {
            Ok(true) => agents_md_updated = true,
            Ok(false) => {}
            Err(e) => warnings.push(format!("AGENTS.md: {e}")),
        }
    }

    Ok(HermesWriteResult {
        config_path: path.display().to_string(),
        created,
        updated,
        unchanged,
        backed_up,
        command,
        args,
        project_snippet: project_snippet_path,
        agents_md_updated,
        warnings,
    })
}

const AGENTS_BEGIN: &str = "<!-- codecortex:begin -->";
const AGENTS_END: &str = "<!-- codecortex:end -->";

fn merge_agents_md_codecortex_section(path: &Path) -> io::Result<bool> {
    let section = format!(
        r#"{AGENTS_BEGIN}
## CodeCortex

Use the CodeCortex MCP server (`codecortex`) for graph-aware code intelligence:

1. Prefer `check_health` → `index_status` before impact/architecture claims.
2. Patch work: `get_patch_context` / `get_delta_context` with a token budget.
3. Architecture: `analyze_architecture` (`top_n: 0`, `budget_tokens: 0` = full project).
4. Smells: `analyze_code_smells`. Relationships: `analyze_code_relationships` or `find_overrides` / `class_hierarchy` / `module_dependencies` / `find_call_chain`.
5. Multi-step reviews: `cortex_a2a_spawn_session` when A2A is enabled.

Configure Hermes MCP in `~/.hermes/config.yaml` under `mcp_servers.codecortex`.
Update with: `cortex workspace update --targets hermes`
{AGENTS_END}
"#
    );

    let existing = if path.exists() {
        fs::read_to_string(path)?
    } else {
        String::new()
    };

    let new_content = if let (Some(start), Some(end)) =
        (existing.find(AGENTS_BEGIN), existing.find(AGENTS_END))
    {
        if end >= start {
            let end_pos = end + AGENTS_END.len();
            let mut s = String::new();
            s.push_str(&existing[..start]);
            s.push_str(&section);
            s.push_str(&existing[end_pos..]);
            s
        } else {
            format!("{existing}\n\n{section}")
        }
    } else if existing.contains("## CodeCortex") {
        // Already has manual section; leave alone
        return Ok(false);
    } else if existing.is_empty() {
        format!("# Agent guidance\n\n{section}")
    } else {
        format!("{existing}\n\n{section}")
    };

    if new_content == existing {
        return Ok(false);
    }
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    fs::write(path, new_content)?;
    Ok(true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn upserts_codecortex_preserves_other_servers() {
        let existing = r#"
model: default
mcp_servers:
  other:
    command: foo
    args: ["bar"]
"#;
        let (yaml, changed) =
            merge_hermes_mcp_servers(existing, "/usr/bin/cortex", &["mcp".into(), "start".into()])
                .unwrap();
        assert!(changed);
        assert!(yaml.contains("other"));
        assert!(yaml.contains("codecortex"));
        assert!(yaml.contains("/usr/bin/cortex"));
        // second merge unchanged
        let (_, changed2) =
            merge_hermes_mcp_servers(&yaml, "/usr/bin/cortex", &["mcp".into(), "start".into()])
                .unwrap();
        assert!(!changed2);
    }

    #[test]
    fn write_hermes_mcp_creates_config() {
        let home = TempDir::new().unwrap();
        let repo = TempDir::new().unwrap();
        let r = write_hermes_mcp(HermesConfigOptions {
            home: Some(home.path().to_path_buf()),
            command: Some("/opt/cortex".into()),
            args: Some(vec!["mcp".into(), "start".into()]),
            backup: false,
            project_snippet: Some(repo.path().to_path_buf()),
            agents_md: Some(repo.path().join("AGENTS.md")),
            ..Default::default()
        })
        .unwrap();
        assert!(r.created);
        assert!(Path::new(&r.config_path).exists());
        let raw = fs::read_to_string(&r.config_path).unwrap();
        assert!(raw.contains("mcp_servers"));
        assert!(raw.contains("codecortex"));
        assert!(r.agents_md_updated);
        assert!(repo.path().join("AGENTS.md").exists());
        assert!(
            repo.path()
                .join(".hermes/codecortex-mcp.snippet.yaml")
                .exists()
        );
    }
}
