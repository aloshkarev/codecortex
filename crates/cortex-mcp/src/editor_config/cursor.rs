//! Cursor MCP merge/update helpers.

use serde::Serialize;
use serde_json::{Map, Value};
use std::path::{Path, PathBuf};

use super::merge_json::{MergeResult, merge_mcp_servers_json};
use super::{CODECORTEX_SERVER_NAME, cortex_mcp_args, resolve_cortex_command};

#[derive(Debug, Clone)]
pub struct CursorMcpOptions {
    /// Project root (writes `.cursor/mcp.json`)
    pub repo_path: PathBuf,
    pub command: Option<String>,
    pub args: Option<Vec<String>>,
    pub backup: bool,
    /// Optional absolute path override for mcp.json
    pub mcp_json_path: Option<PathBuf>,
}

#[derive(Debug, Clone, Serialize)]
pub struct CursorWriteResult {
    pub merge: MergeResult,
    pub command: String,
    pub args: Vec<String>,
}

pub fn cursor_mcp_path(repo: &Path) -> PathBuf {
    repo.join(".cursor").join("mcp.json")
}

/// Merge CodeCortex into project `.cursor/mcp.json` without wiping other servers.
pub fn merge_cursor_mcp(opts: CursorMcpOptions) -> std::io::Result<CursorWriteResult> {
    let path = opts
        .mcp_json_path
        .clone()
        .unwrap_or_else(|| cursor_mcp_path(&opts.repo_path));
    let command = opts.command.unwrap_or_else(resolve_cortex_command);
    let args = opts.args.unwrap_or_else(cortex_mcp_args);

    let mut servers = Map::new();
    servers.insert(
        CODECORTEX_SERVER_NAME.to_string(),
        serde_json::json!({
            "command": command,
            "args": args,
        }),
    );

    let merge = merge_mcp_servers_json(&path, servers, opts.backup)?;
    Ok(CursorWriteResult {
        merge,
        command,
        args,
    })
}

/// Alias used by update/install paths.
pub fn write_cursor_mcp(opts: CursorMcpOptions) -> std::io::Result<CursorWriteResult> {
    merge_cursor_mcp(opts)
}

/// Build a standalone Cursor-style mcpServers document (for printing).
#[allow(dead_code)]
pub fn cursor_mcp_document(command: &str, args: &[String]) -> Value {
    serde_json::json!({
        "mcpServers": {
            CODECORTEX_SERVER_NAME: {
                "command": command,
                "args": args
            }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;
    use tempfile::TempDir;

    #[test]
    fn cursor_merge_preserves_siblings() {
        let tmp = TempDir::new().unwrap();
        let mcp = tmp.path().join(".cursor/mcp.json");
        fs::create_dir_all(mcp.parent().unwrap()).unwrap();
        fs::write(
            &mcp,
            r#"{"mcpServers":{"sibling":{"command":"x"}}}"#,
        )
        .unwrap();
        let r = merge_cursor_mcp(CursorMcpOptions {
            repo_path: tmp.path().to_path_buf(),
            command: Some("cortex".into()),
            args: Some(vec!["mcp".into(), "start".into()]),
            backup: true,
            mcp_json_path: None,
        })
        .unwrap();
        assert!(!r.merge.unchanged);
        let v: Value = serde_json::from_str(&fs::read_to_string(&mcp).unwrap()).unwrap();
        assert_eq!(v["mcpServers"]["sibling"]["command"], "x");
        assert_eq!(v["mcpServers"]["codecortex"]["command"], "cortex");
    }
}
