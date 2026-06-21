use std::path::{Path, PathBuf};
use std::process::Command;
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{Result, anyhow};
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};
use sync_core::activation::list_profile_names;
use sync_core::config::ProjectManifest;
use sync_core::path_util::expand_global_root;
use sync_core::planner::PlanScope;
use sync_core::provision::{apply_plan, diff_plan, doctor};
use sync_core::workflow::{SyncContext, prepare_plan_with_profiles_and_scopes};

#[derive(Debug, Parser)]
#[command(
    name = "agentsync",
    version,
    about = "Sync MCP and agent-facing configs"
)]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    #[arg(long, default_value = "~/.ai-workspace")]
    global_root: String,
    #[arg(long = "profile")]
    profile: Vec<String>,
    #[arg(long)]
    list_profiles: bool,
    #[arg(
        long,
        default_value_t = true,
        help = "Ensure required MCP entries are present before apply/sync"
    )]
    ensure_mcp: bool,
    #[arg(
        long,
        default_value_t = true,
        help = "Attempt MCP auto-setup when required tools are missing"
    )]
    auto_install_mcp: bool,
    #[arg(long, value_enum, default_value_t = IndexProvider::Codecortex, help = "Preferred code index MCP provider")]
    index_provider: IndexProvider,
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Plan,
    Diff,
    Apply,
    Sync,
    Doctor,
    Mcp {
        #[command(subcommand)]
        command: McpCommands,
    },
    Completions {
        #[arg(value_enum)]
        shell: CompletionShell,
    },
}

#[derive(Debug, Clone, Copy, ValueEnum)]
enum CompletionShell {
    Bash,
    Zsh,
    Fish,
}

#[derive(Debug, Clone, Copy, ValueEnum)]
pub enum IndexProvider {
    Codecortex,
    Sdl,
}

#[derive(Debug, Subcommand)]
enum McpCommands {
    Ensure,
    Doctor,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let global_root = expand_global_root(&cli.global_root);
    let ctx = SyncContext::new(cli.project_root, global_root.clone());

    if cli.list_profiles {
        for profile in list_profile_names(&global_root)? {
            println!("{profile}");
        }
        return Ok(());
    }

    let Some(command) = cli.command else {
        anyhow::bail!("missing command. Use --help for usage");
    };

    match command {
        Commands::Plan => {
            let (manifest, plan) = prepare_plan_with_profiles_and_scopes(
                &ctx,
                &cli.profile,
                &[PlanScope::Mcp, PlanScope::AgentDocs, PlanScope::MemoryBank],
            )?;
            print_effective_manifest(&manifest);
            for op in plan.operations {
                println!("PLAN {}", op.destination.display());
            }
        }
        Commands::Diff => {
            let (manifest, plan) = prepare_plan_with_profiles_and_scopes(
                &ctx,
                &cli.profile,
                &[PlanScope::Mcp, PlanScope::AgentDocs, PlanScope::MemoryBank],
            )?;
            print_effective_manifest(&manifest);
            for line in diff_plan(ctx.fs.as_ref(), &plan)? {
                println!("{line}");
            }
        }
        Commands::Apply => {
            let (manifest, plan) = prepare_plan_with_profiles_and_scopes(
                &ctx,
                &cli.profile,
                &[PlanScope::Mcp, PlanScope::AgentDocs, PlanScope::MemoryBank],
            )?;
            print_effective_manifest(&manifest);
            if cli.ensure_mcp {
                ensure_required_mcp(&global_root, cli.index_provider, cli.auto_install_mcp)?;
            }
            let state = apply_plan(ctx.fs.as_ref(), &plan)?;
            let mcp_count = state
                .operations
                .iter()
                .filter(|op| op.destination.ends_with("mcp.json"))
                .count();
            println!("Applied {mcp_count} MCP operations");
        }
        Commands::Sync => {
            let (manifest, plan) = prepare_plan_with_profiles_and_scopes(
                &ctx,
                &cli.profile,
                &[PlanScope::Mcp, PlanScope::AgentDocs, PlanScope::MemoryBank],
            )?;
            print_effective_manifest(&manifest);
            if cli.ensure_mcp {
                ensure_required_mcp(&global_root, cli.index_provider, cli.auto_install_mcp)?;
            }
            let state = apply_plan(ctx.fs.as_ref(), &plan)?;
            println!("Applied {} operations", state.operations.len());
            for line in doctor(ctx.fs.as_ref(), &plan)? {
                println!("{line}");
            }
        }
        Commands::Doctor => {
            let (manifest, plan) = prepare_plan_with_profiles_and_scopes(
                &ctx,
                &cli.profile,
                &[PlanScope::Mcp, PlanScope::AgentDocs, PlanScope::MemoryBank],
            )?;
            print_effective_manifest(&manifest);
            for line in doctor(ctx.fs.as_ref(), &plan)? {
                println!("{line}");
            }
        }
        Commands::Mcp { command } => match command {
            McpCommands::Ensure => {
                ensure_required_mcp(&global_root, cli.index_provider, cli.auto_install_mcp)?;
                println!("MCP ensure complete");
            }
            McpCommands::Doctor => {
                for line in mcp_doctor(&global_root, cli.index_provider) {
                    println!("{line}");
                }
            }
        },
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            print_completions(shell, &mut cmd);
        }
    }
    Ok(())
}

fn print_completions(shell: CompletionShell, cmd: &mut clap::Command) {
    let shell = match shell {
        CompletionShell::Bash => Shell::Bash,
        CompletionShell::Zsh => Shell::Zsh,
        CompletionShell::Fish => Shell::Fish,
    };
    generate(shell, cmd, "agentsync", &mut std::io::stdout());
}

fn ensure_required_mcp(
    global_root: &Path,
    provider: IndexProvider,
    auto_install: bool,
) -> Result<()> {
    let mcp_dir = global_root.join("mcp");
    std::fs::create_dir_all(&mcp_dir)?;
    let path = mcp_dir.join("servers.toml");

    let mut root_table = if path.exists() {
        let raw = std::fs::read_to_string(&path)?;
        match toml::from_str::<toml::Value>(&raw) {
            Ok(toml::Value::Table(t)) => t,
            _ => toml::Table::new(),
        }
    } else {
        toml::Table::new()
    };

    ensure_server(
        &mut root_table,
        "context7",
        "npx",
        vec!["-y", "@upstash/context7-mcp"],
        true,
    );
    ensure_server(
        &mut root_table,
        "docker_mcp",
        "docker",
        vec!["mcp", "gateway", "run"],
        true,
    );
    match provider {
        IndexProvider::Codecortex => {
            ensure_server(
                &mut root_table,
                "codecortex",
                "cortex",
                vec!["mcp", "start"],
                true,
            );
        }
        IndexProvider::Sdl => {
            ensure_server(
                &mut root_table,
                "sdl_mcp",
                "npx",
                vec!["-y", "sdl-mcp"],
                true,
            );
        }
    }

    let value = toml::Value::Table(root_table);
    std::fs::write(&path, toml::to_string_pretty(&value)?)?;

    if auto_install {
        let checks = required_commands(provider);
        for (name, command, args) in checks {
            if !command_available(command) {
                println!("WARN command `{command}` not found; MCP `{name}` may not be usable yet");
                continue;
            }
            match check_command_quiet(command, &args) {
                Ok(true) => {
                    println!("OK MCP dependency check for `{name}`");
                }
                Ok(false) => {
                    println!("WARN MCP dependency check failed for `{name}`");
                }
                Err(e) => {
                    println!("WARN MCP dependency check error for `{name}`: {e}");
                }
            }
        }
    }
    Ok(())
}

fn ensure_server(
    root: &mut toml::Table,
    name: &str,
    command: &str,
    args: Vec<&str>,
    enabled: bool,
) {
    if root.contains_key(name) {
        return;
    }
    let mut table = toml::Table::new();
    table.insert(
        "command".to_string(),
        toml::Value::String(command.to_string()),
    );
    table.insert(
        "args".to_string(),
        toml::Value::Array(
            args.into_iter()
                .map(|v| toml::Value::String(v.to_string()))
                .collect(),
        ),
    );
    table.insert("enabled".to_string(), toml::Value::Boolean(enabled));
    root.insert(name.to_string(), toml::Value::Table(table));
}

fn required_commands(
    provider: IndexProvider,
) -> Vec<(&'static str, &'static str, Vec<&'static str>)> {
    let mut commands = vec![
        (
            "context7",
            "npx",
            vec!["-y", "@upstash/context7-mcp", "--help"],
        ),
        ("docker_mcp", "docker", vec!["--version"]),
    ];
    match provider {
        IndexProvider::Codecortex => commands.push(("codecortex", "cortex", vec!["mcp", "--help"])),
        IndexProvider::Sdl => commands.push(("sdl_mcp", "npx", vec!["-y", "sdl-mcp", "--help"])),
    }
    commands
}

fn command_available(name: &str) -> bool {
    for probe in [["--version"].as_slice(), ["--help"].as_slice()] {
        if let Ok(Some(status)) = run_command_with_timeout(name, probe, Duration::from_secs(3))
            && status.success()
        {
            return true;
        }
    }
    false
}

fn check_command_quiet(command: &str, args: &[&str]) -> Result<bool> {
    match run_command_with_timeout(command, args, Duration::from_secs(20))? {
        Some(status) => Ok(status.success()),
        None => Err(anyhow!(
            "command `{}` timed out after 20s: {}",
            command,
            args.join(" ")
        )),
    }
}

fn run_command_with_timeout(
    command: &str,
    args: &[&str],
    timeout: Duration,
) -> Result<Option<std::process::ExitStatus>> {
    let mut child = Command::new(command)
        .args(args)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()?;

    let start = Instant::now();
    loop {
        if let Some(status) = child.try_wait()? {
            return Ok(Some(status));
        }
        if start.elapsed() >= timeout {
            let _ = child.kill();
            let _ = child.wait();
            return Ok(None);
        }
        std::thread::sleep(Duration::from_millis(100));
    }
}

fn mcp_doctor(global_root: &Path, provider: IndexProvider) -> Vec<String> {
    let mut out = Vec::new();
    let path = global_root.join("mcp/servers.toml");
    if !path.exists() {
        out.push(format!("missing {}", path.display()));
        return out;
    }
    let raw = match std::fs::read_to_string(&path) {
        Ok(v) => v,
        Err(e) => {
            out.push(format!("cannot read {}: {}", path.display(), e));
            return out;
        }
    };
    let parsed: toml::Value = match toml::from_str(&raw) {
        Ok(v) => v,
        Err(e) => {
            out.push(format!("invalid TOML in {}: {}", path.display(), e));
            return out;
        }
    };
    for key in ["context7", "docker_mcp"] {
        if parsed.get(key).is_some() {
            out.push(format!("ok configured {key}"));
        } else {
            out.push(format!("missing configured {key}"));
        }
    }
    match provider {
        IndexProvider::Codecortex => {
            if parsed.get("codecortex").is_some() {
                out.push("ok configured codecortex".to_string());
            } else {
                out.push("missing configured codecortex".to_string());
            }
        }
        IndexProvider::Sdl => {
            if parsed.get("sdl_mcp").is_some() {
                out.push("ok configured sdl_mcp".to_string());
            } else {
                out.push("missing configured sdl_mcp".to_string());
            }
        }
    }
    out
}

fn print_effective_manifest(manifest: &ProjectManifest) {
    println!(
        "EFFECTIVE activation mcp={:?} skills={:?} agents={:?}",
        manifest.activation.mcp_servers, manifest.activation.skills, manifest.activation.agents
    );
}
