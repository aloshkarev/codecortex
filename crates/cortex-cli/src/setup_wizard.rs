//! Comprehensive setup wizard for CodeCortex
//!
//! This module provides an interactive setup wizard that guides users through:
//! - Dependency checking (Docker, Rust)
//! - Port conflict detection and resolution
//! - FalkorDB setup (Docker or existing URI)
//! - Vector store configuration
//! - LLM provider configuration
//! - Verification and testing

use anyhow::{Context, Result};
use cortex_core::CortexConfig;
use dialoguer::{Confirm, Input, Select};
use owo_colors::OwoColorize;
use std::net::{TcpStream, ToSocketAddrs};
use std::path::PathBuf;
use std::process::Command;
use toml_edit::{DocumentMut, Item, Value};

/// Check if a port is available (not in use)
fn is_port_available(host: &str, port: u16) -> bool {
    let addr = format!("{}:{}", host, port);
    addr.to_socket_addrs()
        .map(|mut addrs| {
            addrs.all(|addr| {
                TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(1)).is_err()
            })
        })
        .unwrap_or(true)
}

/// Find an available port starting from the given port
fn find_available_port(host: &str, start_port: u16, max_attempts: u16) -> Option<u16> {
    for port in start_port..start_port + max_attempts {
        if is_port_available(host, port) {
            return Some(port);
        }
    }
    None
}

/// Check if a command exists
fn command_exists(cmd: &str) -> bool {
    Command::new("which")
        .arg(cmd)
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Check if Docker is running
fn docker_is_running() -> bool {
    Command::new("docker")
        .args(["info"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Start FalkorDB Docker container (Redis protocol on port 6379).
fn start_falkordb_docker(port: u16) -> Result<()> {
    println!("{}", "Starting FalkorDB container...".cyan());

    let exists = Command::new("docker")
        .args(["ps", "-a", "-q", "-f", "name=codecortex-falkordb"])
        .output()
        .map(|o| !String::from_utf8_lossy(&o.stdout).trim().is_empty())
        .unwrap_or(false);

    if exists {
        println!("{}", "Found existing container, starting it...".yellow());
        Command::new("docker")
            .args(["start", "codecortex-falkordb"])
            .status()
            .context("Failed to start existing FalkorDB container")?;
    } else {
        Command::new("docker")
            .args([
                "run",
                "-d",
                "--name",
                "codecortex-falkordb",
                "-p",
                &format!("{}:6379", port),
                "falkordb/falkordb:latest",
            ])
            .status()
            .context("Failed to start FalkorDB container")?;
    }

    println!("{} FalkorDB started on port {}", "✓".green(), port);
    Ok(())
}

fn ollama_socket_addrs(base_url: &str) -> Option<Vec<std::net::SocketAddr>> {
    let target = base_url
        .trim()
        .strip_prefix("http://")
        .or_else(|| base_url.trim().strip_prefix("https://"))
        .unwrap_or(base_url.trim())
        .trim_end_matches('/');

    target.to_socket_addrs().ok().map(|addrs| addrs.collect())
}

/// Perform a *full smart TOML merge* of wizard-collected settings into the
/// provided (or default ~/.cortex/config.toml) file using toml_edit.
///
/// Only overlays fields the wizard actually manages (falkordb, vector, llm,
/// indexing_profile, [mcp.tools], [a2a]). Preserves:
/// - All user comments and formatting
/// - Extra keys/sections the user added manually
/// - Values in sections wizard did not touch
///
/// `target_path`: if None uses CortexConfig::config_path(). This makes the
/// merge reusable for unit tests and future `cortex config apply` etc.
fn smart_merge_wizard_config(
    config: &CortexConfig,
    enable_a2a: bool,
    target_path: Option<PathBuf>,
) -> Result<()> {
    let cfg_path = target_path.unwrap_or_else(CortexConfig::config_path);
    let mut doc: DocumentMut = if cfg_path.exists() {
        let content = std::fs::read_to_string(&cfg_path).unwrap_or_default();
        content
            .parse::<DocumentMut>()
            .unwrap_or_else(|_| DocumentMut::new())
    } else {
        DocumentMut::new()
    };

    // Top-level scalars the wizard manages (try to preserve surrounding comments/structure)
    if let Some(item) = doc.get_mut("falkordb_uri") {
        *item = Item::Value(Value::from(config.falkordb_uri.clone()));
    } else {
        doc["falkordb_uri"] = Item::Value(Value::from(config.falkordb_uri.clone()));
    }
    if !config.falkordb_password.is_empty() {
        if let Some(item) = doc.get_mut("falkordb_password") {
            *item = Item::Value(Value::from(config.falkordb_password.clone()));
        } else {
            doc["falkordb_password"] = Item::Value(Value::from(config.falkordb_password.clone()));
        }
    }
    if let Some(item) = doc.get_mut("falkordb_graph") {
        *item = Item::Value(Value::from(config.falkordb_graph.clone()));
    } else {
        doc["falkordb_graph"] = Item::Value(Value::from(config.falkordb_graph.clone()));
    }
    if let Some(item) = doc.get_mut("indexing_profile") {
        *item = Item::Value(Value::from(config.indexing_profile.clone()));
    } else {
        doc["indexing_profile"] = Item::Value(Value::from(config.indexing_profile.clone()));
    }

    // [vector] table (use same pattern as rest of file)
    {
        let v_item = doc
            .entry("vector")
            .or_insert(Item::Table(toml_edit::Table::new()));
        if let Some(v) = v_item.as_table_mut() {
            v.insert(
                "store_type",
                Item::Value(Value::from(config.vector.store_type.clone())),
            );
            v.insert(
                "store_path",
                Item::Value(Value::from(
                    config.vector.store_path.to_string_lossy().to_string(),
                )),
            );
            v.insert(
                "embedding_dim",
                Item::Value(Value::from(config.vector.embedding_dim as i64)),
            );
            if config.vector.store_type == "qdrant" {
                v.insert(
                    "qdrant_uri",
                    Item::Value(Value::from(config.vector.qdrant_uri.clone())),
                );
            }
            v.insert(
                "hybrid_fusion",
                Item::Value(Value::from(config.vector.hybrid_fusion.clone())),
            );
            v.insert(
                "rerank_enabled",
                Item::Value(Value::from(config.vector.rerank_enabled)),
            );
            v.insert(
                "embedding_fallback",
                Item::Value(Value::from(config.vector.embedding_fallback.clone())),
            );
        }
    }

    // [llm] table
    {
        let l_item = doc
            .entry("llm")
            .or_insert(Item::Table(toml_edit::Table::new()));
        if let Some(l) = l_item.as_table_mut() {
            l.insert(
                "provider",
                Item::Value(Value::from(config.llm.provider.clone())),
            );
            if let Some(ref key) = config.llm.openai_api_key {
                if !key.is_empty() {
                    l.insert("openai_api_key", Item::Value(Value::from(key.clone())));
                }
            }
            l.insert(
                "openai_embedding_model",
                Item::Value(Value::from(config.llm.openai_embedding_model.clone())),
            );
            l.insert(
                "ollama_base_url",
                Item::Value(Value::from(config.llm.ollama_base_url.clone())),
            );
            l.insert(
                "ollama_embedding_model",
                Item::Value(Value::from(config.llm.ollama_embedding_model.clone())),
            );
        }
    }

    // A2A + MCP tools (when chosen) - matching original merge style
    if enable_a2a || config.a2a.enabled {
        let a2a_item = doc
            .entry("a2a")
            .or_insert(Item::Table(toml_edit::Table::new()));
        if let Some(table) = a2a_item.as_table_mut() {
            if !table.contains_key("enabled") {
                table.insert("enabled", Item::Value(Value::from(true)));
            }
        }

        // mcp.tools
        let mcp_item = doc
            .entry("mcp")
            .or_insert(Item::Table(toml_edit::Table::new()));
        if let Some(mcp) = mcp_item.as_table_mut() {
            let tools_item = mcp
                .entry("tools")
                .or_insert(Item::Table(toml_edit::Table::new()));
            if let Some(tools) = tools_item.as_table_mut() {
                if !tools.contains_key("a2a_spawn_session") {
                    tools.insert("a2a_spawn_session", Item::Value(Value::from(true)));
                }
            }
        }

        // a2a.server + blackboard
        if let Some(a2a) = doc.get_mut("a2a").and_then(|i| i.as_table_mut()) {
            let server = a2a
                .entry("server")
                .or_insert(Item::Table(toml_edit::Table::new()));
            if let Some(s) = server.as_table_mut() {
                if !s.contains_key("http_enabled") {
                    s.insert("http_enabled", Item::Value(Value::from(true)));
                }
            }
            if !a2a.contains_key("blackboard") {
                let bb = a2a
                    .entry("blackboard")
                    .or_insert(Item::Table(toml_edit::Table::new()));
                if let Some(b) = bb.as_table_mut() {
                    if !b.contains_key("enabled") {
                        b.insert("enabled", Item::Value(Value::from(true)));
                    }
                }
            }
        }
    }

    CortexConfig::ensure_parent_dir()?;
    std::fs::write(&cfg_path, doc.to_string())?;
    println!(
        "{} Full smart TOML merge written to {}",
        "✓".green(),
        cfg_path.display()
    );
    Ok(())
}

/// Check if Ollama is running by checking the configured base URL
fn ollama_is_running(base_url: &str) -> bool {
    ollama_socket_addrs(base_url).is_some_and(|addrs| {
        addrs.into_iter().any(|addr| {
            TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(2)).is_ok()
        })
    })
}

/// Pull Ollama embedding model
fn pull_ollama_model(model: &str) -> Result<()> {
    println!("{} Pulling Ollama model: {}", "→".cyan(), model);

    // Use ollama CLI to pull the model
    let status = Command::new("ollama")
        .args(["pull", model])
        .status()
        .context("Failed to run ollama pull")?;

    if status.success() {
        println!("{} Model {} pulled successfully", "✓".green(), model);
        Ok(())
    } else {
        anyhow::bail!("Failed to pull model with ollama CLI")
    }
}

/// Test FalkorDB TCP reachability from URI host:port.
fn test_falkordb_connection(uri: &str) -> Result<bool> {
    println!("{} Testing FalkorDB connection...", "→".cyan());

    let authority = uri
        .trim()
        .strip_prefix("falkor://")
        .or_else(|| uri.trim().strip_prefix("redis://"))
        .or_else(|| uri.trim().strip_prefix("rediss://"))
        .unwrap_or(uri.trim())
        .split(['/', '?', '#'])
        .next()
        .unwrap_or("")
        .rsplit('@')
        .next()
        .unwrap_or("");

    let host_port = if authority.contains(':') {
        authority.to_string()
    } else {
        format!("{authority}:6379")
    };

    if let Ok(addrs) = host_port.to_socket_addrs() {
        for addr in addrs {
            if TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5)).is_ok() {
                println!("{} Port is reachable", "✓".green());
                return Ok(true);
            }
        }
    }

    println!("{} Could not connect to FalkorDB", "✗".red());
    Ok(false)
}

/// Format dependency status
fn format_status(installed: bool, running: bool, optional: bool) -> String {
    if running {
        "✓ installed and running".green().to_string()
    } else if installed {
        "⚠ installed but not running".yellow().to_string()
    } else if optional {
        "✗ not installed (optional)".dimmed().to_string()
    } else {
        "✗ not installed".red().to_string()
    }
}

/// Main setup wizard
pub fn run_setup_wizard(config: &mut CortexConfig) -> Result<()> {
    println!(
        "{}",
        "╔═══════════════════════════════════════════════════════════════╗".cyan()
    );
    println!(
        "{}",
        "║         CodeCortex Setup Wizard                               ║".cyan()
    );
    println!(
        "{}",
        "╚═══════════════════════════════════════════════════════════════╝".cyan()
    );
    println!();

    // Step 1: Check dependencies
    println!("{}", "Step 1: Checking Dependencies".cyan().bold());
    println!();

    let has_docker = command_exists("docker");
    let docker_running = has_docker && docker_is_running();
    let has_ollama = command_exists("ollama");
    let ollama_running = has_ollama && ollama_is_running(&config.llm.ollama_base_url);

    println!(
        "  Docker: {}",
        format_status(has_docker, docker_running, false)
    );
    println!(
        "  Ollama: {}",
        format_status(has_ollama, ollama_running, true)
    );

    println!();

    // Step 2: Configure graph backend
    println!("{}", "Step 2: Configure Graph Database".cyan().bold());
    println!();

    let graph_options = if docker_running {
        vec![
            "FalkorDB via Docker (recommended)",
            "Connect to existing FalkorDB URI",
            "Skip (configure manually later)",
        ]
    } else {
        vec![
            "Connect to existing FalkorDB URI",
            "Skip (configure manually later)",
        ]
    };

    let graph_choice = Select::new()
        .with_prompt("How do you want to run the graph database?")
        .items(&graph_options)
        .default(0)
        .interact()?;

    let choice_label = graph_options[graph_choice];
    match choice_label {
        "FalkorDB via Docker (recommended)" => {
            let default_port = 6379u16;
            let port = if !is_port_available("127.0.0.1", default_port) {
                println!("  {} Port 6379 is in use", "⚠".yellow());
                find_available_port("127.0.0.1", 6380, 10).unwrap_or(default_port)
            } else {
                default_port
            };
            start_falkordb_docker(port)?;
            config.falkordb_uri = format!("falkor://127.0.0.1:{}", port);
            config.falkordb_password.clear();
            config.falkordb_graph = "codecortex".to_string();
        }
        "Connect to existing FalkorDB URI" => {
            let uri: String = Input::new()
                .with_prompt("FalkorDB URI (falkor://, redis://, or rediss://)")
                .default("falkor://127.0.0.1:6379".to_string())
                .interact_text()?;
            let password: String = Input::new()
                .with_prompt("Redis password (empty if none)")
                .allow_empty(true)
                .interact_text()?;
            let graph: String = Input::new()
                .with_prompt("Graph name")
                .default(config.falkordb_graph.clone())
                .interact_text()?;
            config.falkordb_uri = uri;
            config.falkordb_password = password;
            config.falkordb_graph = graph;
        }
        _ => {
            println!("  Skipping database configuration");
        }
    }

    if !config.falkordb_uri.is_empty() {
        let _ = test_falkordb_connection(&config.falkordb_uri);
    }

    println!();

    // Step 3: Configure Vector Store
    println!("{}", "Step 3: Configure Vector Store".cyan().bold());
    println!();

    let vector_options = vec![
        "LanceDB (embedded, recommended)",
        "JSON (simple, for development)",
        "Qdrant (cloud/self-hosted, for production)",
        "Disable vector search",
    ];

    let vector_choice = Select::new()
        .with_prompt("Select vector store")
        .items(&vector_options)
        .default(0)
        .interact()?;

    match vector_choice {
        0 => {
            config.vector.store_type = "lancedb".to_string();
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            let default_path = PathBuf::from(&home).join(".cortex/vectors");

            let path: String = Input::new()
                .with_prompt("Vector store path")
                .default(default_path.to_string_lossy().to_string())
                .interact_text()?;

            config.vector.store_path = PathBuf::from(path);
            println!(
                "{} LanceDB configured at {}",
                "✓".green(),
                config.vector.store_path.display()
            );
        }
        1 => {
            config.vector.store_type = "json".to_string();
            let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
            let default_path = PathBuf::from(&home).join(".cortex/vectors");

            let path: String = Input::new()
                .with_prompt("Vector store path")
                .default(default_path.to_string_lossy().to_string())
                .interact_text()?;

            config.vector.store_path = PathBuf::from(path);
            println!(
                "{} Vector store configured at {}",
                "✓".green(),
                config.vector.store_path.display()
            );
        }
        2 => {
            config.vector.store_type = "qdrant".to_string();
            let uri: String = Input::new()
                .with_prompt("Qdrant URI")
                .default(config.vector.qdrant_uri.clone())
                .interact_text()?;

            let api_key: String = Input::new()
                .with_prompt("Qdrant API Key (leave empty if not required)")
                .allow_empty(true)
                .interact_text()?;

            config.vector.qdrant_uri = uri;
            config.vector.qdrant_api_key = if api_key.is_empty() {
                None
            } else {
                Some(api_key)
            };
            println!("{} Qdrant configured", "✓".green());
        }
        _ => {
            config.vector.store_type = "none".to_string();
            println!("{} Vector search disabled", "⚠".yellow());
        }
    }

    println!();

    // Step 4: Configure LLM Provider
    println!(
        "{}",
        "Step 4: Configure LLM/Embedding Provider".cyan().bold()
    );
    println!();

    let llm_options = vec![
        "Ollama (local, free, recommended)",
        "OpenAI (cloud, requires API key)",
        "Disable LLM features",
    ];

    let llm_choice = Select::new()
        .with_prompt("Select embedding provider")
        .items(&llm_options)
        .default(0)
        .interact()?;

    match llm_choice {
        0 => {
            config.llm.provider = "ollama".to_string();

            let base_url: String = Input::new()
                .with_prompt("Ollama base URL")
                .default(config.llm.ollama_base_url.clone())
                .interact_text()?;

            config.llm.ollama_base_url = base_url.clone();

            // Check if Ollama is running
            if ollama_is_running(&base_url) {
                println!("{} Ollama is running", "✓".green());

                let model: String = Input::new()
                    .with_prompt("Embedding model")
                    .default(config.llm.ollama_embedding_model.clone())
                    .interact_text()?;

                config.llm.ollama_embedding_model = model.clone();

                // Offer to pull the model
                let pull_model = Confirm::new()
                    .with_prompt(&format!("Pull model '{}' if not present?", model))
                    .default(true)
                    .interact()?;

                if pull_model {
                    let _ = pull_ollama_model(&model);
                }
            } else {
                println!("{} Ollama is not running at {}", "⚠".yellow(), base_url);
                println!("  Start Ollama with: ollama serve");

                let continue_anyway = Confirm::new()
                    .with_prompt("Continue anyway?")
                    .default(true)
                    .interact()?;

                if !continue_anyway {
                    config.llm.provider = "none".to_string();
                }
            }
        }
        1 => {
            config.llm.provider = "openai".to_string();

            println!("  Get your API key from: https://platform.openai.com/api-keys");

            let api_key: String = Input::new().with_prompt("OpenAI API Key").interact_text()?;

            config.llm.openai_api_key = Some(api_key);

            let model: String = Input::new()
                .with_prompt("Embedding model")
                .default(config.llm.openai_embedding_model.clone())
                .interact_text()?;

            config.llm.openai_embedding_model = model;
            config.vector.embedding_dim = 1536; // OpenAI dimension

            println!("{} OpenAI configured", "✓".green());
        }
        _ => {
            config.llm.provider = "none".to_string();
            println!("{} LLM features disabled", "⚠".yellow());
        }
    }

    println!();

    // Step 5: Generate configuration files (core config merge happens after A2A decision in Step 6)
    println!("{}", "Step 5: Generate Configuration Files".cyan().bold());
    println!();

    // Generate docker-compose.yml if using Docker
    if docker_running
        && Confirm::new()
            .with_prompt("Generate docker-compose.yml?")
            .default(true)
            .interact()?
    {
        let port: u16 = config
            .falkordb_uri
            .rsplit(':')
            .next()
            .and_then(|s| s.parse().ok())
            .unwrap_or(6379);

        let compose = format!(
            r#"services:
  falkordb:
    image: falkordb/falkordb:latest
    container_name: codecortex-falkordb
    ports:
      - "{}:6379"

"#,
            port
        );

        std::fs::write("docker-compose.yml", compose)?;
        println!("{} docker-compose.yml created", "✓".green());
    }

    // Generate MCP config
    if Confirm::new()
        .with_prompt("Generate mcp.json for Cursor/VSCode?")
        .default(true)
        .interact()?
    {
        let command = std::env::current_exe()
            .ok()
            .and_then(|p| p.into_os_string().into_string().ok())
            .unwrap_or_else(|| "cortex".to_string());

        let cwd = std::env::current_dir()
            .map(|p| p.display().to_string())
            .unwrap_or_else(|_| ".".to_string());

        let mcp = serde_json::json!({
            "mcpServers": {
                "codecortex": {
                    "command": command,
                    "args": ["mcp", "start"],
                    "cwd": cwd
                }
            }
        });

        std::fs::write("mcp.json", serde_json::to_string_pretty(&mcp)?)?;
        println!("{} mcp.json created", "✓".green());
    }

    // Step 6: Editor / Host Integration and A2A Subagents (improved wizard integration)
    println!();
    println!(
        "{}",
        "Step 6: Editor/Host Integration & A2A Subagents"
            .cyan()
            .bold()
    );
    println!();

    let editor_options = vec![
        "Cursor (full hooks, rules, subagents)",
        "Zed (context_servers + instructions)",
        "Gemini CLI",
        "Hermes / agent runtimes",
        "Codex CLI / OpenAI codex",
        "Claude Code / generic",
        "Grok / Grok Build / Grok CLI (auto plugins, hooks, skills, MCP)",
        "None / configure later",
    ];

    let editor_choice = Select::new()
        .with_prompt("Primary AI coding environment?")
        .items(&editor_options)
        .default(0)
        .interact()?;

    let _editor_label = editor_options[editor_choice];

    // Compute Grok index so we don't break if the list order changes later
    let grok_index = editor_options
        .iter()
        .position(|s| s.contains("Grok"))
        .unwrap_or(5);

    // Proactively create the editor's expected directory so later writes
    // (like the A2A notes sidecar) never fail with "No such file or directory".
    match editor_choice {
        0 => {
            let _ = std::fs::create_dir_all(".cursor");
        }
        i if i == grok_index => {
            let _ = std::fs::create_dir_all(".grok");
        }
        _ => {}
    }

    // Extra safety: if Grok was chosen, make absolutely sure the directory exists
    // right now, before we ask any further questions that might lead to writes inside it.
    if editor_choice == grok_index {
        if let Err(e) = std::fs::create_dir_all(".grok") {
            eprintln!("Warning: could not create .grok directory: {e}");
        }
    }

    let enable_a2a = if editor_choice < grok_index + 1 {
        Confirm::new()
            .with_prompt("Enable A2A subagents (analyzer, patch-planner, pr-reviewer etc.)?")
            .default(true)
            .interact()?
    } else {
        false
    };

    // Mutate config so it gets saved with A2A enabled
    config.a2a.enabled = enable_a2a;

    if enable_a2a {
        println!(
            "{} A2A subagents enabled in memory; smart merge at end of wizard will write it.",
            "→".cyan()
        );

        // Generate editor-specific with A2A using the same logic as mcp config
        let mcp_snippet = match editor_choice {
            0 => serde_json::json!({
                "mcpServers": { "codecortex": { "command": "cortex", "args": ["mcp", "start"] } },
                "a2a_guidance": "Use cortex_a2a_spawn_session for consensus etc. Structured M2M contract (YAML+XML builder) auto-used in delegations; responses include rationale. See docs/A2A.md"
            }),
            1 => serde_json::json!({
                "context_servers": { "codecortex": { "source": "custom", "command": "cortex", "args": ["mcp", "start"] } },
                "a2a_guidance": "Add A2A notes. Use structured M2M (builder auto in spawn/send); artifacts have rationale/confidence."
            }),
            i if i == grok_index => serde_json::json!({
                "mcpServers": { "codecortex": { "command": "cortex", "args": ["mcp", "start"] } },
                "a2a_guidance": "Grok auto-discovers AGENTS.md + .grok/ plugins/hooks/skills/MCP. Enable A2A, use spawn_session. Run grok install from plugin/codecortex/grok/ for import."
            }),
            _ => serde_json::json!({
                "mcpServers": { "codecortex": { "command": "cortex", "args": ["mcp", "start"] } },
                "a2a_guidance": "Enable in config + use cortex_a2a_*. Structured M2M contract wired (rationale in artifacts, runners parse YAML)."
            }),
        };

        let filename = match editor_choice {
            0 => ".cursor/mcp-with-a2a.json",
            1 => "zed-context-with-a2a.json",
            i if i == grok_index => ".grok/mcp-with-a2a.json",
            _ => "mcp-with-a2a.json",
        };

        if Confirm::new()
            .with_prompt(&format!("Write {} with A2A notes?", filename))
            .default(true)
            .interact()?
        {
            // Guarantee parent directory exists (robust against any path like ".grok/..." or ".cursor/...")
            if let Some(parent) = std::path::Path::new(filename).parent() {
                if !parent.as_os_str().is_empty() {
                    std::fs::create_dir_all(parent)
                        .with_context(|| format!("creating directory for {}", filename))?;
                }
            }
            let content = serde_json::to_string_pretty(&mcp_snippet)
                .with_context(|| format!("serializing A2A notes for {}", filename))?;
            std::fs::write(filename, content).with_context(|| format!("writing {}", filename))?;
            println!("{} {} written", "✓".green(), filename);

            // For Grok, also ensure a usable MCP config exists in the conventional location
            // (non-destructive; install.sh does the full pack import).
            if editor_choice == grok_index {
                let _ = std::fs::create_dir_all(".grok");
                let basic_mcp = serde_json::json!({
                    "mcpServers": {
                        "codecortex": { "command": "cortex", "args": ["mcp", "start"] }
                    }
                });
                if !std::path::Path::new(".grok/settings.json").exists() {
                    let _ = std::fs::write(
                        ".grok/settings.json",
                        serde_json::to_string_pretty(&basic_mcp)?,
                    );
                    println!("{} .grok/settings.json (basic) written", "✓".green());
                }
                if !std::path::Path::new(".grok/mcp.json").exists() {
                    let _ =
                        std::fs::write(".grok/mcp.json", serde_json::to_string_pretty(&basic_mcp)?);
                    println!("{} .grok/mcp.json written", "✓".green());
                }
            }
        }
    }

    if editor_choice == 0 {
        println!(
            "{} For full Cursor experience (including subagents): run the Cursor plugin install from plugin/codecortex/cursor/install.sh or share pack.",
            "Tip:".yellow()
        );
    }
    if editor_choice == grok_index {
        println!(
            "{} For full Grok experience (hooks, skills, agents, plugins): run plugin/codecortex/grok/install.sh [--symlink] from project root. Grok Build auto-picks AGENTS.md + .grok/ contents + MCP.",
            "Tip:".yellow()
        );
        // For Grok we also ensure .grok/ exists early so follow-on tools (and the mcp-with-a2a file) have a home.
        let _ = std::fs::create_dir_all(".grok");
    }

    // Phase 3: Profile-driven autoconfig (agents/skills/hooks/rules + manifest from index)
    println!();
    println!(
        "{}",
        "Step 7: Profile-Driven Autoconfig (optional)".cyan().bold()
    );
    println!(
        "Use the indexed project profile to auto-generate .ai-sync.toml, activate matching agents/skills, and render editor guidance (.cursor/.grok)."
    );

    if Confirm::new()
        .with_prompt("Run profile-driven bootstrap now (cortex workspace bootstrap with agent pack + manifest for chosen editor)?")
        .default(true)
        .interact()?
    {
        // Use broad targets for full automation across all supported editors
        let t = "cursor,zed,grok,hermes,codex,gemini,claude";
        println!("Running: cortex workspace bootstrap --targets {} ...", t);
        let status = std::process::Command::new("cortex")
            .args(["workspace", "bootstrap", "--targets", t])
            .status();
        match status {
            Ok(s) if s.success() => println!("{} Autoconfig bootstrap for {} completed (or partial).", "✓".green(), t),
            _ => {
                println!("{} 'cortex' not in PATH yet or bootstrap skipped. After install, run manually:", "ℹ".yellow());
                println!("  cortex workspace bootstrap --targets {}", t);
                println!("  # or via MCP: manage_codecortex(action=bootstrap, install_agent_pack=true, targets=[\"{}\"])", t);
            }
        }
        println!("This uses get_project_profile + renders profile-specific guidance and .ai-sync.toml.");
    }

    // Full smart TOML merge (core wizard choices + A2A) using toml_edit.
    // This preserves user comments, custom keys, and sections not touched by wizard.
    if Confirm::new()
        .with_prompt("Write wizard choices (FalkorDB / vector / LLM / A2A) via smart merge into ~/.cortex/config.toml ?")
        .default(true)
        .interact()?
    {
        if let Err(e) = smart_merge_wizard_config(config, enable_a2a, None) {
            println!("{} Smart merge failed ({}); falling back to direct save", "⚠".yellow(), e);
            let _ = config.save();
        }
    }

    // Generate .env file
    if Confirm::new()
        .with_prompt("Generate .env file with configuration?")
        .default(true)
        .interact()?
    {
        let mut env_content = format!(
            r#"# CodeCortex Configuration
# Generated by setup wizard

# Graph Database (FalkorDB)
CORTEX_FALKORDB_URI={}
CORTEX_FALKORDB_PASSWORD={}

# Vector Store
"#,
            config.falkordb_uri, config.falkordb_password
        );

        if config.vector.store_type == "lancedb" || config.vector.store_type == "json" {
            env_content.push_str(&format!(
                "# Vector store path: {}\n",
                config.vector.store_path.display()
            ));
        } else if config.vector.store_type == "qdrant" {
            env_content.push_str(&format!("# Qdrant URI: {}\n", config.vector.qdrant_uri));
        }

        if config.llm.provider == "openai" {
            if let Some(ref key) = config.llm.openai_api_key {
                env_content.push_str(&format!("\n# OpenAI\nOPENAI_API_KEY={}\n", key));
            }
        }

        std::fs::write(".env.cortex", env_content)?;
        println!("{} .env.cortex created", "✓".green());
    }

    println!();

    // Summary
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!("{}", "Setup Complete!".green().bold());
    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();
    println!("Configuration Summary:");
    println!("  Database:     {}", config.falkordb_uri);
    println!("  Vector Store: {}", config.vector.store_type);
    println!("  LLM Provider: {}", config.llm.provider);
    println!();
    println!("Next Steps:");
    println!("  1. Run 'cortex doctor' to verify your setup");
    println!("  2. Run 'cortex index /path/to/code' to index a repository (enables profile)");
    println!(
        "  3. Run 'cortex workspace bootstrap' (or MCP manage_codecortex bootstrap + install_agent_pack) for profile-driven agents/skills/hooks + .ai-sync.toml"
    );
    println!("  4. Run 'cortex mcp start' to start the MCP server");
    println!(
        "  5. Use get_project_profile before impact work; bootstrap again after big index changes."
    );
    println!();

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ollama_socket_addrs_parses_http_url() {
        let addrs = ollama_socket_addrs("http://127.0.0.1:11434").unwrap();
        assert!(!addrs.is_empty());
        assert!(addrs.iter().any(|addr| addr.port() == 11434));
    }

    #[test]
    fn ollama_socket_addrs_parses_bare_host_port() {
        let addrs = ollama_socket_addrs("localhost:11434").unwrap();
        assert!(!addrs.is_empty());
        assert!(addrs.iter().any(|addr| addr.port() == 11434));
    }

    #[test]
    fn ollama_socket_addrs_rejects_invalid_url() {
        assert!(ollama_socket_addrs("http:///missing-host").is_none());
    }

    #[test]
    fn smart_merge_wizard_config_overlays_wizard_fields_preserves_comments_and_extras() {
        // Manual unique temp file (no extra dev-dep required)
        let unique = format!(
            "/tmp/cortex-test-merge-{}-config.toml",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        let tmp_path = PathBuf::from(&unique);
        let _ = std::fs::remove_file(&tmp_path);

        // Seed an existing config with comments + user extras + some pre-existing values
        let initial = r#"# User header comment - must survive
falkordb_uri = "falkor://old:6379"
# custom user note
indexing_profile = "conservative"

[vector]
store_type = "lancedb"
# user comment inside table
store_path = "/old/vectors"

[extra]
user_key = "keep-me"
"#;
        std::fs::write(&tmp_path, initial).expect("write seed");

        // Simulate wizard collected config (partial overrides)
        let mut cfg = CortexConfig::default();
        cfg.falkordb_uri = "falkor://127.0.0.1:6379".to_string();
        cfg.falkordb_password = "s3cret".to_string();
        cfg.vector.store_type = "json".to_string();
        cfg.vector.store_path = PathBuf::from("/tmp/test-vecs");
        cfg.vector.embedding_dim = 768;
        cfg.llm.provider = "ollama".to_string();
        cfg.indexing_profile = "highspeed".to_string();
        // a2a not enabled in struct, but we pass flag

        // Run merge targeting our temp (A2A enabled)
        let res = smart_merge_wizard_config(&cfg, true, Some(tmp_path.clone()));
        assert!(res.is_ok(), "merge should succeed: {:?}", res.err());

        let merged = std::fs::read_to_string(&tmp_path).unwrap();

        // Overlays happened (core wizard values)
        assert!(merged.contains("falkordb_uri = \"falkor://127.0.0.1:6379\""));
        assert!(merged.contains("store_type = \"json\""));
        assert!(merged.contains("embedding_dim = 768"));
        assert!(
            merged.contains("a2a_spawn_session = true")
                || merged.contains("a2a_spawn_session=true")
        );

        // Top-level comment + unrelated user section preserved (key "smart" property)
        assert!(merged.contains("# User header comment - must survive"));
        assert!(merged.contains("[extra]"));
        assert!(merged.contains("user_key = \"keep-me\""));

        // Cleanup
        let _ = std::fs::remove_file(&tmp_path);
    }
}
