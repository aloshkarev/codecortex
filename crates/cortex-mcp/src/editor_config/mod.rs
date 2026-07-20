//! Editor auto-detection and MCP/config writers for Cursor, Hermes, and peers.
//!
//! Shared by `cortex workspace bootstrap|update|status`, `cortex mcp config`, and
//! MCP `manage_codecortex` / `workspace_setup`.

mod cursor;
mod detect;
mod hermes;
mod merge_json;
mod status;
mod writers;

pub use cursor::{CursorMcpOptions, CursorWriteResult, merge_cursor_mcp, write_cursor_mcp};
pub use detect::{DetectedEditor, detect_editors, detect_editors_with_home};
pub use hermes::{
    HermesConfigOptions, HermesWriteResult, hermes_config_path, merge_hermes_mcp_servers,
    write_hermes_mcp,
};
pub use merge_json::{MergeResult, merge_mcp_servers_json};
pub use status::{EditorInstallStatus, WorkspaceEditorStatus, workspace_editor_status};
pub use writers::{
    EditorConfigureMode, EditorConfigureOptions, EditorConfigureResult, configure_editors,
};

/// Prefer absolute path to the running cortex binary; fall back to `cortex` on PATH.
pub fn resolve_cortex_command() -> String {
    if let Ok(exe) = std::env::current_exe() {
        let s = exe.display().to_string();
        if !s.is_empty() {
            return s;
        }
    }
    "cortex".to_string()
}

/// Standard MCP args for CodeCortex stdio server.
pub fn cortex_mcp_args() -> Vec<String> {
    vec!["mcp".to_string(), "start".to_string()]
}

pub const BACKUP_SUFFIX: &str = ".bak.codecortex";
pub const CODECORTEX_SERVER_NAME: &str = "codecortex";
