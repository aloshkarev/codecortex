//! Non-destructive JSON merge for mcpServers / similar maps.

use serde::{Deserialize, Serialize};
use serde_json::{Map, Value};
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

use super::BACKUP_SUFFIX;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct MergeResult {
    pub path: String,
    pub created: bool,
    pub updated: bool,
    pub server_names_merged: Vec<String>,
    pub backed_up: bool,
    pub unchanged: bool,
}

/// Merge `servers` into a JSON document's `mcpServers` object by server name.
/// Existing sibling servers are preserved. Creates parent dirs as needed.
pub fn merge_mcp_servers_json(
    path: &Path,
    servers: Map<String, Value>,
    backup: bool,
) -> io::Result<MergeResult> {
    let created = !path.exists();
    let mut doc: Value = if path.exists() {
        let raw = fs::read_to_string(path)?;
        serde_json::from_str(&raw).unwrap_or_else(|_| serde_json::json!({}))
    } else {
        serde_json::json!({})
    };

    if !doc.is_object() {
        doc = serde_json::json!({});
    }

    let obj = doc.as_object_mut().expect("object");
    let mcp_key = if obj.contains_key("mcpServers") {
        "mcpServers"
    } else if obj.contains_key("mcp_servers") {
        "mcp_servers"
    } else {
        "mcpServers"
    };

    let existing = obj
        .entry(mcp_key.to_string())
        .or_insert_with(|| Value::Object(Map::new()));
    if !existing.is_object() {
        *existing = Value::Object(Map::new());
    }
    let map = existing.as_object_mut().expect("mcp map");

    let mut names = Vec::new();
    let mut changed = false;
    for (name, server) in servers {
        names.push(name.clone());
        match map.get(&name) {
            Some(prev) if prev == &server => {}
            _ => {
                map.insert(name, server);
                changed = true;
            }
        }
    }

    if !created && !changed {
        return Ok(MergeResult {
            path: path.display().to_string(),
            created: false,
            updated: false,
            server_names_merged: names,
            backed_up: false,
            unchanged: true,
        });
    }

    let mut backed_up = false;
    if backup && path.exists() {
        let bak = PathBuf::from(format!("{}{}", path.display(), BACKUP_SUFFIX));
        fs::copy(path, &bak)?;
        backed_up = true;
    }

    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let pretty = serde_json::to_string_pretty(&doc)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    fs::write(path, pretty)?;

    Ok(MergeResult {
        path: path.display().to_string(),
        created,
        updated: !created,
        server_names_merged: names,
        backed_up,
        unchanged: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn merges_without_wiping_other_servers() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("mcp.json");
        fs::write(
            &path,
            r#"{
  "mcpServers": {
    "other": { "command": "other-bin" }
  }
}"#,
        )
        .unwrap();

        let mut servers = Map::new();
        servers.insert(
            "codecortex".into(),
            serde_json::json!({"command": "cortex", "args": ["mcp", "start"]}),
        );
        let r = merge_mcp_servers_json(&path, servers, true).unwrap();
        assert!(r.updated || r.created);
        let raw = fs::read_to_string(&path).unwrap();
        let v: Value = serde_json::from_str(&raw).unwrap();
        assert!(v["mcpServers"]["other"]["command"].as_str() == Some("other-bin"));
        assert!(v["mcpServers"]["codecortex"]["command"].as_str() == Some("cortex"));
    }

    #[test]
    fn second_merge_is_unchanged() {
        let tmp = TempDir::new().unwrap();
        let path = tmp.path().join("mcp.json");
        let mut servers = Map::new();
        servers.insert(
            "codecortex".into(),
            serde_json::json!({"command": "/bin/cortex", "args": ["mcp", "start"]}),
        );
        merge_mcp_servers_json(&path, servers.clone(), false).unwrap();
        let r2 = merge_mcp_servers_json(&path, servers, false).unwrap();
        assert!(r2.unchanged);
    }
}
