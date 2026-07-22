//! `cortex doctor` — FalkorDB, vector tier, and embedder health checks.

use cortex_analyzer::Analyzer;
use cortex_core::{
    CortexConfig, IndexingProfile, default_write_pool_size, indexing_settings,
    validate_falkordb_uri,
};
use cortex_graph::GraphClient;
use cortex_mcp::tool_names;
use cortex_vector::{JsonStore, LanceStore, VectorStore};
use owo_colors::OwoColorize;
use std::path::PathBuf;

pub async fn run_doctor(config: &CortexConfig) -> anyhow::Result<()> {
    println!(
        "{}",
        "╔═══════════════════════════════════════════════════════════════╗".cyan()
    );
    println!(
        "{}",
        "║              CodeCortex System Health Check                   ║".cyan()
    );
    println!(
        "{}",
        "╚═══════════════════════════════════════════════════════════════╝".cyan()
    );
    println!();

    let mut all_healthy = true;
    let mut warnings: Vec<String> = Vec::new();

    fn check_port_reachable(host: &str, port: u16) -> bool {
        use std::net::{TcpStream, ToSocketAddrs};
        let addr = format!("{}:{}", host, port);
        addr.to_socket_addrs()
            .ok()
            .and_then(|mut addrs| addrs.next())
            .map(|addr| {
                TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(2)).is_ok()
            })
            .unwrap_or(false)
    }

    fn parse_falkordb_uri(uri: &str, default_port: u16) -> Option<(&str, u16)> {
        let trimmed = uri.trim();
        let authority = trimmed
            .strip_prefix("falkor://")
            .or_else(|| trimmed.strip_prefix("falkors://"))
            .or_else(|| trimmed.strip_prefix("redis://"))
            .or_else(|| trimmed.strip_prefix("rediss://"))
            .unwrap_or(trimmed)
            .split(['/', '?', '#'])
            .next()?
            .rsplit('@')
            .next()?;

        if authority.is_empty() {
            return None;
        }

        if let Some(rest) = authority.strip_prefix('[') {
            let end = rest.find(']')?;
            let host = &rest[..end];
            let tail = &rest[end + 1..];
            let port = tail
                .strip_prefix(':')
                .and_then(|p| p.parse::<u16>().ok())
                .unwrap_or(default_port);
            return Some((host, port));
        }

        if let Some((host, port_str)) = authority.rsplit_once(':')
            && !host.contains(':')
            && let Ok(port) = port_str.parse::<u16>()
        {
            return Some((host, port));
        }

        Some((authority, default_port))
    }

    println!("{}", "1. Configuration".cyan().bold());
    println!("   Config file: {}", CortexConfig::config_path().display());
    let profile = config.resolved_indexing_profile();
    let profile_label = match profile {
        IndexingProfile::Highspeed => "highspeed",
        IndexingProfile::Conservative => "conservative",
    };
    let effective = indexing_settings(profile);
    println!(
        "   Indexing profile: {} (CPUs: {}, write pool: {}, parse pipeline: {}, batch: {})",
        profile_label,
        std::thread::available_parallelism()
            .map(|n| n.get())
            .unwrap_or(1),
        config.falkordb_write_pool_size,
        config.indexer_parse_pipeline_depth,
        config.indexer_parse_batch_size,
    );
    if profile == IndexingProfile::Conservative {
        println!(
            "   {} Default is highspeed; set indexing_profile = \"highspeed\" or omit for throughput tuning",
            "ℹ".blue()
        );
    }
    let _ = effective;
    let _ = default_write_pool_size();
    println!(
        "   Perf triage: cortex index-report analyze --file report.json (use CORTEX_INDEX_PROFILE=1 when indexing)"
    );

    match config.validate() {
        Ok(()) => {
            println!("   {}", "✓ Configuration valid".green());
        }
        Err(e) => {
            println!("   {} Configuration error: {}", "✗".red(), e);
            all_healthy = false;
        }
    }

    if config.falkordb_uri.is_empty() {
        println!("   {} FalkorDB URI not configured", "⚠".yellow());
        warnings.push("FalkorDB URI is empty".to_string());
    } else {
        println!("   FalkorDB URI: {}", config.falkordb_uri);
        println!("   FalkorDB graph: {}", config.falkordb_graph);
        if let Err(e) = validate_falkordb_uri(&config.falkordb_uri) {
            println!("   {} Invalid FalkorDB URI: {}", "✗".red(), e);
            all_healthy = false;
        }
    }

    if config.llm.provider == "openai" && config.llm.openai_api_key.is_none() {
        println!(
            "   {} OpenAI provider selected but no API key configured",
            "⚠".yellow()
        );
        warnings.push("OpenAI API key missing".to_string());
    }

    println!();

    println!("{}", "2. Graph Database (FalkorDB)".cyan().bold());
    println!("   Backend: FalkorDB");

    let mut can_connect = false;
    println!("   URI: {}", config.falkordb_uri);

    let default_port = cortex_graph::detect_backend_from_config(config).default_port();
    let (db_host, db_port) = parse_falkordb_uri(&config.falkordb_uri, default_port)
        .unwrap_or(("127.0.0.1", default_port));

    if !check_port_reachable(db_host, db_port) {
        println!(
            "   {} Port {} is not reachable on {}",
            "✗".red(),
            db_port,
            db_host
        );
        println!("   {} Database is not running", "✗".red());
        println!("      Start with: docker start codecortex-falkordb");
        println!(
            "      Or run: docker run -d --name codecortex-falkordb -p 6379:6379 falkordb/falkordb:latest"
        );
        all_healthy = false;
    } else {
        println!("   {} Port {} is open on {}", "✓".green(), db_port, db_host);
        can_connect = true;
    }

    if can_connect {
        match GraphClient::connect(config).await {
            Ok(client) => {
                println!("   {} Connection established", "✓".green());

                match client.list_repositories().await {
                    Ok(repos) => {
                        println!("   {} Indexed repositories: {}", "✓".green(), repos.len());
                    }
                    Err(e) => {
                        println!("   {} Failed to list repositories: {}", "⚠".yellow(), e);
                        warnings.push("Could not list repositories".to_string());
                    }
                }

                match client
                    .raw_query("MATCH (n:CodeNode) RETURN count(n) AS count")
                    .await
                {
                    Ok(rows) => {
                        if let Some(row) = rows.first()
                            && let Some(count) = row.get("count")
                        {
                            println!("   {} Total code nodes: {}", "✓".green(), count);
                        }
                    }
                    Err(e) => {
                        println!("   {} Schema query failed: {}", "⚠".yellow(), e);
                        warnings.push("Schema verification failed".to_string());
                    }
                }

                // Phase 0: surface index-driven project profile (for auto agent/skill config)
                if let Some(repo_scope) = crate::scope::resolved_graph_scope_for_default_project() {
                    match Analyzer::new(client.clone())
                        .project_profile(&repo_scope)
                        .await
                    {
                        Ok(p) => {
                            let langs: Vec<_> = p
                                .languages
                                .iter()
                                .take(3)
                                .map(|(l, c)| format!("{}:{}", l, c))
                                .collect();
                            println!(
                                "   {} Project profile: primary={:?} langs=[{}] signals=[{}] structure={}",
                                "✓".green(),
                                p.primary_language,
                                langs.join(","),
                                p.signals
                                    .iter()
                                    .take(4)
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .join(","),
                                p.structure
                            );
                            println!(
                                "   {} For autoconfig: cortex mcp config --for <editor>; or MCP workspace_setup( install_agent_pack=true ) / manage_codecortex bootstrap. Guidance will be profile-driven for {} signals.",
                                "→".blue(),
                                p.signals
                                    .iter()
                                    .take(2)
                                    .cloned()
                                    .collect::<Vec<_>>()
                                    .join(",")
                            );
                        }
                        Err(_) => {
                            // Non-fatal; profile is best-effort on indexed data
                        }
                    }
                }
            }
            Err(e) => {
                println!("   {} Connection failed: {}", "✗".red(), e);
                println!("      Port is open but FalkorDB protocol handshake failed");
                all_healthy = false;
            }
        }
    }

    println!();

    // 3. Check Vector Store
    println!("{}", "3. Vector Store".cyan().bold());
    println!("   Type: {}", config.vector.store_type);

    match config.vector.store_type.as_str() {
        "lancedb" => {
            println!("   Path: {}", config.vector.store_path.display());

            if config.vector.store_path.exists() {
                println!("   {} Storage directory exists", "✓".green());

                match LanceStore::open(&config.vector.store_path).await {
                    Ok(store) => match store.health_check().await {
                        Ok(true) => {
                            println!("   {} Vector store healthy", "✓".green());
                            if let Ok(count) = store.count().await {
                                println!("   {} Documents stored: {}", "✓".green(), count)
                            }
                        }
                        Ok(false) => {
                            println!("   {} Vector store unhealthy", "⚠".yellow());
                            warnings.push("Vector store health check failed".to_string());
                        }
                        Err(e) => {
                            println!("   {} Health check error: {}", "⚠".yellow(), e);
                            warnings.push("Vector store error".to_string());
                        }
                    },
                    Err(e) => {
                        println!("   {} Failed to open vector store: {}", "⚠".yellow(), e);
                        warnings.push("Could not open vector store".to_string());
                    }
                }
            } else {
                println!(
                    "   {} Storage directory does not exist (will be created on first use)",
                    "⚠".yellow()
                );
                warnings.push("Vector store path does not exist".to_string());

                if let Some(parent) = config.vector.store_path.parent()
                    && parent.exists()
                    && parent
                        .metadata()
                        .map(|m| !m.permissions().readonly())
                        .unwrap_or(false)
                {
                    println!("   {} Parent directory is writable", "✓".green());
                }
            }
        }
        "json" => {
            println!("   Path: {}", config.vector.store_path.display());

            if config.vector.store_path.exists() {
                println!("   {} Storage directory exists", "✓".green());

                match JsonStore::open(&config.vector.store_path).await {
                    Ok(store) => match store.health_check().await {
                        Ok(true) => {
                            println!("   {} Vector store healthy", "✓".green());
                            if let Ok(count) = store.count().await {
                                println!("   {} Documents stored: {}", "✓".green(), count)
                            }
                        }
                        Ok(false) => {
                            println!("   {} Vector store unhealthy", "⚠".yellow());
                            warnings.push("Vector store health check failed".to_string());
                        }
                        Err(e) => {
                            println!("   {} Health check error: {}", "⚠".yellow(), e);
                            warnings.push("Vector store error".to_string());
                        }
                    },
                    Err(e) => {
                        println!("   {} Failed to open vector store: {}", "⚠".yellow(), e);
                        warnings.push("Could not open vector store".to_string());
                    }
                }
            } else {
                println!(
                    "   {} Storage directory does not exist (will be created on first use)",
                    "⚠".yellow()
                );
                warnings.push("Vector store path does not exist".to_string());

                if let Some(parent) = config.vector.store_path.parent()
                    && parent.exists()
                    && parent
                        .metadata()
                        .map(|m| !m.permissions().readonly())
                        .unwrap_or(false)
                {
                    println!("   {} Parent directory is writable", "✓".green());
                }
            }
        }
        "qdrant" => {
            println!("   URI: {}", config.vector.qdrant_uri);
            println!("   {} Qdrant health check not implemented", "⚠".yellow());
            warnings.push("Qdrant health check not available".to_string());
        }
        "none" => {
            println!("   {}", "⚠ Vector search disabled".yellow());
            warnings.push("Vector search is disabled".to_string());
        }
        _ => {
            println!("   {} Unknown vector store type", "⚠".yellow());
            warnings.push("Invalid vector store type".to_string());
        }
    }

    println!("   Embedding dimension: {}", config.vector.embedding_dim);
    println!(
        "   Hybrid fusion: {} | Rerank: {} | Embedder fallback: {}",
        config.vector.hybrid_fusion, config.vector.rerank_enabled, config.vector.embedding_fallback
    );
    if config.clone_detection_enabled {
        println!(
            "   {} Clone detection: enabled (SIMILAR_TO edges at index time)",
            "✓".green()
        );
    } else {
        println!(
            "   {} Clone detection: disabled (set clone_detection_enabled = true)",
            "○".yellow()
        );
    }

    println!();

    // 4. Check LLM/Embedding Provider
    println!("{}", "4. LLM/Embedding Provider".cyan().bold());
    println!("   Provider: {}", config.llm.provider);

    match config.llm.provider.as_str() {
        "ollama" => {
            println!("   Base URL: {}", config.llm.ollama_base_url);
            println!("   Model: {}", config.llm.ollama_embedding_model);

            let authority = config
                .llm
                .ollama_base_url
                .replace("http://", "")
                .replace("https://", "")
                .trim_end_matches('/')
                .to_string();
            let (host, port) = authority
                .rsplit_once(':')
                .and_then(|(h, p)| p.parse::<u16>().ok().map(|port| (h.to_string(), port)))
                .unwrap_or((authority, 11434));
            let default_addr: std::net::SocketAddr = "127.0.0.1:11434"
                .parse()
                .expect("valid default Ollama address");
            let addr: std::net::SocketAddr =
                format!("{}:{}", host, port).parse().unwrap_or(default_addr);

            match std::net::TcpStream::connect_timeout(&addr, std::time::Duration::from_secs(5)) {
                Ok(_) => {
                    println!("   {} Ollama server reachable", "✓".green());
                    println!(
                        "   {} Model '{}' configured",
                        "i".cyan(),
                        config.llm.ollama_embedding_model
                    );
                }
                Err(e) => {
                    println!("   {} Cannot connect to Ollama: {}", "✗".red(), e);
                    println!("      Start Ollama with: ollama serve");
                    warnings.push("Ollama server not running".to_string());
                }
            }
        }
        "openai" => {
            println!("   Model: {}", config.llm.openai_embedding_model);

            match &config.llm.openai_api_key {
                Some(key) if !key.is_empty() => {
                    if key.starts_with("sk-") {
                        println!("   {} API key configured", "✓".green());
                    } else {
                        println!("   {} API key format may be invalid", "⚠".yellow());
                        warnings.push("OpenAI API key format may be invalid".to_string());
                    }
                }
                _ => {
                    println!("   {} API key not configured", "✗".red());
                    warnings.push("OpenAI API key missing".to_string());
                }
            }
        }
        "none" => {
            println!("   {}", "⚠ LLM features disabled".yellow());
            warnings.push("LLM provider not configured".to_string());
        }
        _ => {
            println!("   {} Unknown provider", "⚠".yellow());
            warnings.push("Invalid LLM provider".to_string());
        }
    }

    println!();

    // 5. Check MCP Tools
    println!("{}", "5. MCP Tools".cyan().bold());
    let tools = tool_names();
    println!("   {} Available tools: {}", "✓".green(), tools.len());

    let core_tools = tools
        .iter()
        .filter(|t| {
            t.starts_with("find_") || t.starts_with("analyze_") || **t == "index_repository"
        })
        .count();
    let vector_tools = tools
        .iter()
        .filter(|t| t.contains("semantic") || t.contains("vector"))
        .count();
    let health_tools = tools
        .iter()
        .filter(|t| t.contains("health") || t.contains("status") || t.contains("diagnose"))
        .count();

    println!(
        "   Core tools: {}, Vector tools: {}, Health tools: {}",
        core_tools, vector_tools, health_tools
    );

    // Real execution check for MCP surface (exercises the mcp tools subcommand path)
    let exe = std::env::current_exe().unwrap_or_else(|_| PathBuf::from("cortex-cli"));
    match std::process::Command::new(&exe)
        .args(["mcp", "tools"])
        .output()
    {
        Ok(out) if out.status.success() => {
            let listed = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|l| !l.trim().is_empty())
                .count();
            if listed == tools.len() {
                println!(
                    "   {} `{} mcp tools` reports {} (matches)",
                    "✓".green(),
                    exe.display(),
                    listed
                );
            } else {
                println!(
                    "   {} `{} mcp tools` reports {} (expected {})",
                    "⚠".yellow(),
                    exe.display(),
                    listed,
                    tools.len()
                );
            }
        }
        _ => {
            println!(
                "   {} Could not exec `{} mcp tools` for live surface check",
                "⚠".yellow(),
                exe.display()
            );
        }
    }

    println!();

    println!("{}", "A2A (agent-to-agent)".bold());
    if config.a2a.enabled {
        println!("   {} enabled", "✓".green());
        println!(
            "   M2M structured contract: active (YAML+XML builder, rationale in artifacts, runners parse)"
        );
        let registry = cortex_a2a::RoleManifestRegistry::load(&config.a2a, None);
        for w in registry.warnings() {
            warnings.push(format!("A2A manifest: {w}"));
        }
        if config.a2a.server.http_enabled {
            println!("   HTTP+JSON: {}", config.a2a.server.base_path);
        }
        if config.a2a.server.grpc_enabled {
            println!("   gRPC: {}", config.a2a.server.grpc_listen);
        }
        if config.a2a.push.enabled {
            println!("   Push webhooks: enabled");
        } else {
            println!("   Push webhooks: deferred (set [a2a.push].enabled = true)");
        }
        if config.a2a.blackboard.enabled {
            match GraphClient::connect(config).await {
                Ok(client) => {
                    let writer = cortex_graph::BlackboardWriter::new(
                        client,
                        config.a2a.blackboard_write_batch_size(64),
                    );
                    if let Err(e) = writer.ensure_schema().await {
                        warnings.push(format!("A2A blackboard schema: {e}"));
                    } else {
                        println!("   Blackboard schema: ok");
                    }
                }
                Err(e) => {
                    warnings.push(format!("A2A blackboard needs graph: {e}"));
                }
            }
        }
        for (name, role) in &config.a2a.roles {
            if role.mode == cortex_core::A2aRoleMode::External && role.agent_card_url.is_none() {
                warnings.push(format!(
                    "A2A role {name}: external mode without agent_card_url"
                ));
            }
        }
    } else {
        println!("   {} disabled ([a2a].enabled = false)", "○".yellow());
    }
    println!();

    // Editor / Host A2A readiness
    println!("{}", "Editor / Host Integrations (MCP + A2A)".bold());
    let home = std::env::var("HOME").unwrap_or_else(|_| ".".to_string());
    let home_path = PathBuf::from(&home);

    let mut editor_reports = vec![];
    let mut readiness_flags: Vec<String> = vec![];

    // Cursor (full support)
    let cursor_mcp = home_path.join(".cursor/mcp.json");
    let cursor_rules_dir = home_path.join(".cursor/rules");
    let cursor_agents_dir = home_path.join(".cursor/agents");
    let cursor_has_mcp = cursor_mcp.exists();
    let cursor_has_rules = cursor_rules_dir.exists()
        && std::fs::read_dir(&cursor_rules_dir)
            .map(|mut rd| {
                rd.any(|e| {
                    e.map(|f| f.path().to_string_lossy().contains("codecortex"))
                        .unwrap_or(false)
                })
            })
            .unwrap_or(false);
    let cursor_has_agents = cursor_agents_dir.exists();
    let mut cursor_details = vec![];
    if cursor_has_mcp {
        cursor_details.push("mcp.json".to_string());
        readiness_flags.push("cursor-mcp".into());
    }
    if cursor_has_rules {
        cursor_details.push("rules (codecortex-*.mdc)".to_string());
        readiness_flags.push("cursor-rules".into());
    }
    if cursor_has_agents {
        cursor_details.push("agents/".to_string());
    }
    if config.a2a.enabled {
        cursor_details.push("A2A in config".to_string());
        cursor_details.push("M2M structured contract (rationale/artifacts)".to_string());
    }
    if cursor_has_mcp || cursor_has_rules {
        editor_reports.push(("Cursor", "✓", cursor_details.clone()));
    } else {
        editor_reports.push((
            "Cursor",
            "○",
            vec![
                "no MCP/rules/agents (run cortex mcp config --for cursor --with-a2a or setup)"
                    .to_string(),
            ],
        ));
    }

    // Zed
    let zed_settings = home_path.join(".config/zed/settings.json");
    let zed_snippet = std::path::Path::new("zed-context-servers.json");
    let has_zed = zed_settings.exists() || zed_snippet.exists();
    if has_zed {
        let mut zdet = vec!["settings.json or snippet".to_string()];
        if zed_snippet.exists() {
            zdet.push("context_servers snippet ready".into());
        }
        if config.a2a.enabled {
            zdet.push("A2A ready + M2M contract".into());
        }
        editor_reports.push(("Zed", "✓", zdet));
        readiness_flags.push("zed".into());
    } else {
        editor_reports.push((
            "Zed",
            "○",
            vec!["use `cortex mcp config --for zed --with-a2a -w` (writes zed-context-servers.json for context_servers merge) or `cortex workspace bootstrap --targets zed` (writes guidance + enables .rules via .ai-sync)".to_string()],
        ));
    }

    // Hermes Agent (YAML mcp_servers in ~/.hermes/config.yaml — not Codex JSON)
    let hermes_cfg = std::env::var("HERMES_CONFIG")
        .map(PathBuf::from)
        .unwrap_or_else(|_| home_path.join(".hermes/config.yaml"));
    let hermes_has_codecortex = hermes_cfg.is_file()
        && std::fs::read_to_string(&hermes_cfg)
            .map(|s| s.contains("codecortex") && s.contains("mcp_servers"))
            .unwrap_or(false);
    if hermes_has_codecortex {
        editor_reports.push((
            "Hermes",
            "✓",
            vec![format!("mcp_servers.codecortex in {}", hermes_cfg.display())],
        ));
        readiness_flags.push("hermes-mcp".into());
    } else if hermes_cfg.exists() || home_path.join(".hermes").exists() {
        editor_reports.push((
            "Hermes",
            "○",
            vec![format!(
                "config at {} but codecortex missing — run `cortex mcp config --for hermes -w` or `cortex workspace update --targets hermes`",
                hermes_cfg.display()
            )],
        ));
    } else {
        editor_reports.push((
            "Hermes",
            "○",
            vec![
                "no ~/.hermes/config.yaml — install Hermes Agent then `cortex mcp config --for hermes -w`"
                    .to_string(),
            ],
        ));
    }

    // Codex (JSON mcpServers)
    let codex_mcp = home_path.join(".config/codex/mcp.json");
    if codex_mcp.exists() {
        editor_reports.push((
            "Codex",
            "✓",
            vec!["MCP config present".to_string()],
        ));
        readiness_flags.push("codex-mcp".into());
    } else {
        editor_reports.push((
            "Codex",
            "○",
            vec!["use `cortex mcp config --for codex -w` or `cortex workspace bootstrap --targets codex`".to_string()],
        ));
    }

    // Claude Code / generic
    let claude_cfg = home_path.join(".config/claude/mcp.json");
    if claude_cfg.exists() {
        editor_reports.push(("Claude Code", "✓", vec!["mcp.json present".into()]));
    }

    // Gemini
    let gemini_md = std::path::Path::new("GEMINI.md");
    if gemini_md.exists() {
        editor_reports.push(("Gemini", "✓", vec!["GEMINI.md present".into()]));
        readiness_flags.push("gemini".into());
    } else {
        editor_reports.push(("Gemini", "○", vec!["use `cortex mcp config --for gemini --with-a2a`; bootstrap writes GEMINI.md + guidance".to_string()]));
    }

    // Project AGENTS.md guidance (shared Codex/Grok/Hermes)
    let agents_md = std::path::Path::new("AGENTS.md");
    if agents_md.exists()
        && std::fs::read_to_string(agents_md)
            .map(|s| s.to_lowercase().contains("codecortex"))
            .unwrap_or(false)
    {
        readiness_flags.push("agents-md".into());
    }

    // Grok / Grok Build / Grok CLI (expanded detection)
    let grok_settings = home_path.join(".grok/settings.json");
    let grok_project = std::path::PathBuf::from(".grok");
    let grok_settings_project = grok_project.join("settings.json");
    let grok_agents_root = std::path::PathBuf::from("AGENTS.md");
    let grok_agents_g = grok_project.join("AGENTS.md");
    let grok_plugins = grok_project.join("plugins");
    let grok_hooks_json = grok_project.join("hooks.json");
    let project_grok = std::path::PathBuf::from("project.grok");
    let has_grok = grok_settings.exists()
        || grok_project.exists()
        || grok_settings_project.exists()
        || grok_agents_g.exists()
        || grok_plugins.exists()
        || grok_hooks_json.exists()
        || project_grok.exists()
        || (grok_agents_root.exists() && {
            // quick content check for codecortex mention (common in Grok setups)
            std::fs::read_to_string(&grok_agents_root)
                .map(|s| {
                    s.to_lowercase().contains("codecortex") || s.to_lowercase().contains("grok")
                })
                .unwrap_or(false)
        });
    if has_grok {
        let mut gdet = vec![".grok/ (or project.grok) + auto MCP/plugins/hooks/skills".to_string()];
        if grok_settings.exists() || grok_settings_project.exists() {
            gdet.push("mcpServers".into());
            readiness_flags.push("grok-mcp".into());
        }
        if grok_agents_root.exists() || grok_agents_g.exists() {
            gdet.push("AGENTS.md".into());
        }
        if grok_project.join("skills").exists()
            || grok_project.join("agents").exists()
            || grok_plugins.exists()
            || grok_hooks_json.exists()
        {
            gdet.push("full .grok pack (skills/agents/hooks)".into());
            readiness_flags.push("grok-pack".into());
        }
        editor_reports.push(("Grok (Build/CLI)", "✓", gdet));
    } else {
        editor_reports.push((
            "Grok (Build/CLI)",
            "○",
            vec!["use `cortex mcp config --for grok --with-a2a`; run plugin/codecortex/grok/install.sh or cortex workspace bootstrap (workspace [targets] grok/zed/hermes + AGENTS/.grok/)".to_string()],
        ));
    }

    for (name, icon, details) in editor_reports {
        println!("   {} {}: {}", icon, name, details.join("; "));
    }

    // A2A server + blackboard readiness (deeper)
    println!("   A2A core:");
    if config.a2a.enabled {
        println!("     {} enabled", "✓".green());
        if config.a2a.server.http_enabled || config.a2a.server.grpc_enabled {
            println!(
                "     {} server endpoints: http={} grpc={}",
                "✓".green(),
                config.a2a.server.http_enabled,
                config.a2a.server.grpc_enabled
            );
            readiness_flags.push("a2a-server".into());
        } else {
            println!(
                "     {} server not exposed (enable http/grpc in [a2a.server])",
                "○".yellow()
            );
        }
        if config.a2a.blackboard.enabled {
            println!("     {} blackboard enabled", "✓".green());
            readiness_flags.push("a2a-blackboard".into());
        }
        // roles
        let role_count = config.a2a.roles.len();
        println!("     roles configured: {}", role_count);
        if role_count > 0 {
            readiness_flags.push("a2a-roles".into());
        }
        println!("     structured M2M: builder + rationale in artifacts (wired in hub/runners)");
    } else {
        println!(
            "     {} disabled (set [a2a].enabled = true for subagents)",
            "○".yellow()
        );
    }

    // Plugin / pack presence (disk resolve, XDG cache, or compile-time embed)
    let cwd = std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."));
    let emb = cortex_mcp::embedded_pack_status();
    let resolved = cortex_mcp::resolve_agent_pack(&cwd, None);
    if let Some(ref pack_path) = resolved {
        let source = cortex_mcp::classify_pack_source(pack_path);
        println!(
            "   {} Agent pack ready ({:?}): {}",
            "✓".green(),
            source,
            pack_path.display()
        );
        readiness_flags.push("agent-pack".into());
    } else if emb.embedded {
        println!(
            "   {} Agent pack embedded in binary ({} files, hash {}) — extract via `cortex workspace pack extract` or bootstrap",
            "✓".green(),
            emb.file_count,
            emb.content_hash
        );
        readiness_flags.push("agent-pack-embedded".into());
    } else {
        println!(
            "   {} Agent pack missing (no plugin/share/cache/embed). Rebuild with share/codecortex-agent-pack or set CORTEX_AGENT_PACK.",
            "○".yellow()
        );
    }

    // Overall editor/a2a readiness summary
    let mcp_ready = readiness_flags.iter().any(|f| {
        f.contains("mcp")
            || f == "cursor-mcp"
            || f == "zed"
            || f == "codex-mcp"
            || f == "hermes-mcp"
            || f == "agents-md"
            || f == "grok-mcp"
    });
    let a2a_ready = readiness_flags.iter().any(|f| f.starts_with("a2a"));
    println!();
    println!(
        "   Editor/A2A readiness: MCP={} A2A={} (flags: {})",
        if mcp_ready { "ready" } else { "partial" },
        if a2a_ready { "ready" } else { "off" },
        readiness_flags.join(",")
    );
    if !config.a2a.enabled || !mcp_ready {
        println!(
            "   Tip: `cortex workspace update --targets cursor,hermes` | `cortex mcp config --for hermes -w` | `cortex workspace status` | bootstrap for pack+.ai-sync. Hermes uses ~/.hermes/config.yaml mcp_servers (not Codex JSON)."
        );
    }
    println!();

    // Smartness indicators (post M2M + complexity wiring)
    println!("{}", "Smart routing & M2M contract".bold());
    println!(
        "   recommend_tools: complexity_score + m2m_contract_hint + rationale (always surfaced for complex tasks)"
    );
    println!(
        "   A2A delegations: structured YAML+XML + builder + extract + rationale in artifacts"
    );
    println!(
        "   Tip: call recommend_tools on multi-step/review tasks to get A2A suggestion + complexity"
    );

    println!(
        "{}",
        "═══════════════════════════════════════════════════════════════".cyan()
    );
    println!();

    if all_healthy && warnings.is_empty() {
        println!("{}", "✓ All systems healthy!".green().bold());
    } else if all_healthy {
        println!(
            "{} Systems operational with {} warning(s)",
            "⚠".yellow(),
            warnings.len()
        );
        println!();
        println!("Warnings:");
        for w in &warnings {
            println!("  • {}", w);
        }
    } else {
        println!("{} Some systems are not healthy", "✗".red());
        println!();
        println!("Please fix the issues above before using CodeCortex.");
    }

    println!();
    println!("Next steps:");
    println!("  • Index a repository: cortex index /path/to/code");
    println!("  • Start MCP server: cortex mcp start");
    println!("  • View config: cortex config show");

    Ok(())
}
