use anyhow::{Result, anyhow};
use clap::Parser;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::io::{self, BufRead, Write};
use sync_core::activation::Catalogs;
use sync_core::config::{load_project_manifest, save_project_manifest};
use sync_core::path_util::expand_global_root;
use sync_core::workflow::{SyncContext, run_apply};

#[derive(Debug, Deserialize, Serialize)]
struct JsonRpcRequest {
    jsonrpc: String,
    id: Option<Value>,
    method: String,
    params: Option<Value>,
}

#[derive(Debug, Deserialize, Serialize)]
struct JsonRpcResponse {
    jsonrpc: String,
    id: Value,
    #[serde(skip_serializing_if = "Option::is_none")]
    result: Option<Value>,
    #[serde(skip_serializing_if = "Option::is_none")]
    error: Option<Value>,
}

#[derive(Debug, Parser)]
#[command(name = "sync-mcp", about = "MCP server for AI Config Sync")]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: std::path::PathBuf,
    #[arg(long, default_value = "~/.ai-workspace")]
    global_root: String,
}

#[tokio::main]
async fn main() -> Result<()> {
    let cli = Cli::parse();
    let global_root = expand_global_root(&cli.global_root);
    let ctx = SyncContext::new(cli.project_root, global_root);

    let stdin = io::stdin();
    let mut reader = stdin.lock();

    loop {
        let mut line = String::new();
        if reader.read_line(&mut line)? == 0 {
            break; // EOF
        }

        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }

        if trimmed.starts_with("Content-Length:") {
            let parts: Vec<&str> = trimmed.splitn(2, ':').collect();
            if parts.len() == 2
                && let Ok(len) = parts[1].trim().parse::<usize>()
            {
                // Read until empty line
                loop {
                    let mut header_line = String::new();
                    reader.read_line(&mut header_line)?;
                    if header_line.trim().is_empty() {
                        break;
                    }
                }

                let mut body = vec![0; len];
                use std::io::Read;
                reader.read_exact(&mut body)?;
                if let Ok(body_str) = String::from_utf8(body)
                    && let Ok(req) = serde_json::from_str::<JsonRpcRequest>(&body_str)
                {
                    let response = handle_request(req, &ctx).await;
                    let response_json = serde_json::to_string(&response)?;
                    print!(
                        "Content-Length: {}\r\n\r\n{}",
                        response_json.len(),
                        response_json
                    );
                    io::stdout().flush()?;
                }
            }
        } else if trimmed.starts_with('{') {
            // Fallback for simple JSON line
            if let Ok(req) = serde_json::from_str::<JsonRpcRequest>(trimmed) {
                let response = handle_request(req, &ctx).await;
                let response_json = serde_json::to_string(&response)?;
                println!("{}", response_json);
                io::stdout().flush()?;
            }
        }
    }

    Ok(())
}

async fn handle_request(req: JsonRpcRequest, ctx: &SyncContext) -> JsonRpcResponse {
    let id = req.id.clone().unwrap_or(Value::Null);

    match req.method.as_str() {
        "initialize" => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "protocolVersion": "2024-11-05",
                "capabilities": {
                    "tools": {}
                },
                "serverInfo": {
                    "name": "sync-mcp",
                    "version": "0.1.0"
                }
            })),
            error: None,
        },
        "tools/list" => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: Some(json!({
                "tools": [
                    {
                        "name": "list_available_assets",
                        "description": "Discover available AI skills, agents, and MCP servers in the global catalog. Use this to find capabilities before attempting to activate them.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {}
                        }
                    },
                    {
                        "name": "activate_workspace_asset",
                        "description": "Modify .ai-sync.toml to add a specific skill, agent, or MCP server to the project activation list. Does not apply the changes to the filesystem.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "asset_type": {
                                    "type": "string",
                                    "enum": ["skill", "agent", "mcp"]
                                },
                                "asset_id": {
                                    "type": "string"
                                }
                            },
                            "required": ["asset_type", "asset_id"]
                        }
                    },
                    {
                        "name": "install_instruction_package",
                        "description": "Install or update a repository rule package via InstructionKit. Use this to fetch external governance or language rules.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {
                                "package_name": {
                                    "type": "string"
                                },
                                "source_url": {
                                    "type": "string",
                                    "description": "Source URL with prefix git+ or registry+ (e.g., git+https://github.com/org/rules#main)"
                                },
                                "version": {
                                    "type": "string",
                                    "description": "Optional version string"
                                }
                            },
                            "required": ["package_name", "source_url"]
                        }
                    },
                    {
                        "name": "sync_plan_and_apply",
                        "description": "Renders templates, builds a sync plan, and applies changes to the filesystem (e.g., updates .cursor/rules, mcp.json). MUST be called after activating assets.",
                        "inputSchema": {
                            "type": "object",
                            "properties": {}
                        }
                    }
                ]
            })),
            error: None,
        },
        "tools/call" => match handle_tool_call(req.params, ctx).await {
            Ok(res) => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: Some(res),
                error: None,
            },
            Err(e) => JsonRpcResponse {
                jsonrpc: "2.0".to_string(),
                id,
                result: None,
                error: Some(json!({
                    "code": -32603,
                    "message": e.to_string()
                })),
            },
        },
        _ => JsonRpcResponse {
            jsonrpc: "2.0".to_string(),
            id,
            result: None,
            error: Some(json!({
                "code": -32601,
                "message": "Method not found"
            })),
        },
    }
}

async fn handle_tool_call(params: Option<Value>, ctx: &SyncContext) -> Result<Value> {
    let params = params.ok_or_else(|| anyhow!("missing params"))?;
    let name = params
        .get("name")
        .and_then(Value::as_str)
        .ok_or_else(|| anyhow!("missing tool name"))?;
    let empty_map = json!({});
    let arguments = params.get("arguments").unwrap_or(&empty_map);

    match name {
        "list_available_assets" => {
            let catalogs = Catalogs::discover(&ctx.global_root)?;
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": serde_json::to_string_pretty(&json!({
                            "mcp_servers": catalogs.mcp_servers,
                            "skills": catalogs.skills,
                            "agents": catalogs.agents,
                        }))?
                    }
                ]
            }))
        }
        "list_active_assets" => {
            let manifest = load_project_manifest(&ctx.project_root)?;
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": serde_json::to_string_pretty(&json!({
                            "mcp_servers": manifest.activation.mcp_servers,
                            "skills": manifest.activation.skills,
                            "agents": manifest.activation.agents,
                        }))?
                    }
                ]
            }))
        }
        "activate_workspace_asset" => {
            let asset_type = arguments
                .get("asset_type")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("missing asset_type"))?;
            let asset_id = arguments
                .get("asset_id")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("missing asset_id"))?;

            let mut manifest = load_project_manifest(&ctx.project_root)?;
            match asset_type {
                "skill" => {
                    if !manifest.activation.skills.contains(&asset_id.to_string()) {
                        manifest.activation.skills.push(asset_id.to_string());
                    }
                }
                "agent" => {
                    if !manifest.activation.agents.contains(&asset_id.to_string()) {
                        manifest.activation.agents.push(asset_id.to_string());
                    }
                }
                "mcp" => {
                    if !manifest
                        .activation
                        .mcp_servers
                        .contains(&asset_id.to_string())
                    {
                        manifest.activation.mcp_servers.push(asset_id.to_string());
                    }
                }
                _ => return Err(anyhow!("invalid asset_type: {}", asset_type)),
            }
            save_project_manifest(&ctx.project_root, &manifest)?;
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": format!("Successfully activated {} {}", asset_type, asset_id)
                    }
                ]
            }))
        }
        "sync_plan_and_apply" => {
            let state = run_apply(ctx)?;
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": format!("Successfully applied {} operations", state.operations.len())
                    }
                ]
            }))
        }
        "run_health_and_drift_checks" => {
            use sync_core::workflow::{run_diff, run_doctor};
            let doctor_results = run_doctor(ctx)?;
            let diff_results = run_diff(ctx)?;
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": serde_json::to_string_pretty(&json!({
                            "health_checks": doctor_results,
                            "drift_entries": diff_results,
                        }))?
                    }
                ]
            }))
        }
        "get_sync_best_practices" => {
            let guide = r#"
# AI Config Sync: Best Practices for AI Agents

## Core Workflow
1. **Discover**: Use `list_available_assets` to see what skills, agents, and MCP servers are available in the global catalog.
2. **Activate**: Use `activate_workspace_asset` to enable a capability for the current project. This only updates `.ai-sync.toml`.
3. **Sync**: Use `sync_plan_and_apply` to render templates and provision the filesystem. MUST be called after activation.
4. **Verify**: Use `run_health_and_drift_checks` to ensure the environment is healthy and no manual drift has occurred.
5. **Hooks**: Use `run_hooks(hook_type: "pre-edit")` before broad changes, and `run_hooks(hook_type: "stop")` before concluding a task.

## Task-Specific Guidance
- **New Language Support**: If you notice a project is using a new language (e.g., Go), check `list_available_assets` for language-specific rules and activate them.
- **Workflow Automation**: Use `activate_workspace_asset` for agents like `devops-optimizer` or `feature-forge` to help with specific development phases.
- **Rule Management**: Use `install_instruction_package` to bring in external rule bundles (e.g., from an organization's git repo).

## Automation Strategy
- Always run `sync_plan_and_apply` after any change to activation or packages.
- If `run_health_and_drift_checks` reports drift, use `sync_plan_and_apply` to fix it (re-align with source of truth).
- Never hand-edit managed files (like `.cursor/mcp.json` or `.cursorrules`); always use the MCP tools to update the source of truth (`.ai-sync.toml`) and sync.
            "#;
            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": guide.trim()
                    }
                ]
            }))
        }
        "run_hooks" => {
            let hook_type = arguments
                .get("hook_type")
                .and_then(Value::as_str)
                .ok_or_else(|| anyhow!("missing hook_type"))?;
            let summary = arguments
                .get("summary")
                .and_then(Value::as_str)
                .unwrap_or("");

            let mut results = Vec::new();
            match hook_type {
                "pre-edit" => {
                    results.push(run_hook("./scripts/hooks/core-protection.sh", &[])?);
                    results.push(run_hook("./scripts/hooks/trait-investigation.sh", &[])?);
                    results.push(run_hook("./scripts/hooks/policy-gatekeeper.sh", &[])?);
                }
                "post-edit" => {
                    // post-edit can be added here if needed
                    results.push("Post-edit hooks passed (no-op)".to_string());
                }
                "stop" => {
                    results.push(run_hook("./scripts/hooks/cargo-check.sh", &[])?);
                    results.push(run_hook("./scripts/hooks/build-notify.sh", &[summary])?);
                }
                _ => return Err(anyhow!("invalid hook_type: {}", hook_type)),
            }

            Ok(json!({
                "content": [
                    {
                        "type": "text",
                        "text": results.join("\n")
                    }
                ]
            }))
        }
        _ => Err(anyhow!("Tool not found: {}", name)),
    }
}

fn run_hook(script: &str, args: &[&str]) -> Result<String> {
    use std::process::Command;
    let output = Command::new(script).args(args).output()?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    let stderr = String::from_utf8_lossy(&output.stderr).to_string();

    if output.status.success() {
        Ok(stdout)
    } else {
        Err(anyhow!(
            "Hook failed: {}\nSTDOUT: {}\nSTDERR: {}",
            script,
            stdout,
            stderr
        ))
    }
}
