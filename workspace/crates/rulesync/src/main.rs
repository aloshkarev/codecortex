use std::path::PathBuf;
use std::process::Command;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};
use sync_core::activation::list_profile_names;
use sync_core::config::{ProjectManifest, save_project_manifest};
use sync_core::path_util::{expand_global_root, expand_home};
use sync_core::workflow::{
    SyncContext, init_manifest, prepare_plan_with_profiles, run_apply_with_profiles,
    run_diff_with_profiles, run_doctor_with_profiles, run_rollback,
};

#[derive(Debug, Parser)]
#[command(
    name = "rulesync",
    version,
    about = "Sync AI instruction files across tools"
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
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Init {
        #[arg(long)]
        project_name: Option<String>,
        #[arg(long, help = "Load manifest from profile template path")]
        profile: Option<PathBuf>,
        #[arg(long, value_enum, default_value_t = IndexProvider::Auto)]
        index_provider: IndexProvider,
        #[arg(long, default_value_t = true)]
        ensure_mcp: bool,
        #[arg(long, default_value_t = true)]
        auto_install_mcp: bool,
        #[arg(long, default_value_t = true)]
        create_index: bool,
    },
    Plan,
    Apply,
    Diff,
    Doctor,
    Rollback,
    Bootstrap {
        #[arg(long)]
        project_name: Option<String>,
        #[arg(
            long,
            help = "Profile name from templates/profiles/<name>.toml or absolute path"
        )]
        profile: Option<String>,
        #[arg(long, value_enum, default_value_t = IndexProvider::Auto)]
        index_provider: IndexProvider,
        #[arg(long, default_value_t = true)]
        ensure_mcp: bool,
        #[arg(long, default_value_t = true)]
        auto_install_mcp: bool,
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
enum IndexProvider {
    Auto,
    Codecortex,
    Sdl,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let global_root = expand_global_root(&cli.global_root);
    let ctx = SyncContext::new(cli.project_root, global_root);

    if cli.list_profiles {
        for profile in list_profile_names(&ctx.global_root)? {
            println!("{profile}");
        }
        return Ok(());
    }

    let Some(command) = cli.command else {
        anyhow::bail!("missing command. Use --help for usage");
    };

    match command {
        Commands::Init {
            project_name,
            profile,
            index_provider,
            ensure_mcp,
            auto_install_mcp,
            create_index,
        } => {
            if let Some(profile_path) = profile {
                let manifest = load_manifest_from_path(&profile_path)?;
                save_project_manifest(&ctx.project_root, &manifest)?;
            } else {
                init_manifest(&ctx.project_root, project_name)?;
            }
            println!(
                "Initialized {}",
                ctx.project_root.join(".ai-sync.toml").display()
            );
            if ensure_mcp {
                ensure_mcp_config(&ctx.global_root, index_provider, auto_install_mcp)?;
            }
            if create_index {
                match run_code_index(&ctx.project_root, index_provider) {
                    Ok(provider_used) => {
                        println!("Code index generated using `{provider_used}`");
                    }
                    Err(err) => {
                        println!("WARN code index creation skipped: {err}");
                    }
                }
            }
        }
        Commands::Plan => {
            let (manifest, plan) = prepare_plan_with_profiles(&ctx, &cli.profile)?;
            print_effective_manifest(&manifest);
            for op in plan.operations {
                println!("PLAN {}", op.destination.display());
            }
        }
        Commands::Apply => {
            let (manifest, _) = prepare_plan_with_profiles(&ctx, &cli.profile)?;
            print_effective_manifest(&manifest);
            let state = run_apply_with_profiles(&ctx, &cli.profile)?;
            println!("Applied {} operations", state.operations.len());
        }
        Commands::Diff => {
            let (manifest, _) = prepare_plan_with_profiles(&ctx, &cli.profile)?;
            print_effective_manifest(&manifest);
            for line in run_diff_with_profiles(&ctx, &cli.profile)? {
                println!("{line}");
            }
        }
        Commands::Doctor => {
            let (manifest, _) = prepare_plan_with_profiles(&ctx, &cli.profile)?;
            print_effective_manifest(&manifest);
            for line in run_doctor_with_profiles(&ctx, &cli.profile)? {
                println!("{line}");
            }
        }
        Commands::Rollback => {
            run_rollback(&ctx)?;
            println!("Rollback complete");
        }
        Commands::Bootstrap {
            project_name,
            profile,
            index_provider,
            ensure_mcp,
            auto_install_mcp,
        } => {
            if let Some(profile_name_or_path) = profile {
                let manifest = load_profile_manifest(&ctx.global_root, &profile_name_or_path)?;
                save_project_manifest(&ctx.project_root, &manifest)?;
                println!("Initialized manifest from profile `{profile_name_or_path}`");
            } else {
                init_manifest(&ctx.project_root, project_name)?;
                println!("Initialized manifest");
            }
            let (manifest, _) = prepare_plan_with_profiles(&ctx, &cli.profile)?;
            print_effective_manifest(&manifest);
            let state = run_apply_with_profiles(&ctx, &cli.profile)?;
            println!("Applied {} operations", state.operations.len());
            for line in run_doctor_with_profiles(&ctx, &cli.profile)? {
                println!("{line}");
            }
            if ensure_mcp {
                ensure_mcp_config(&ctx.global_root, index_provider, auto_install_mcp)?;
            }
            match run_code_index(&ctx.project_root, index_provider) {
                Ok(provider_used) => {
                    println!("Code index generated using `{provider_used}`");
                }
                Err(err) => {
                    println!("WARN code index creation skipped: {err}");
                }
            }
        }
        Commands::Completions { shell } => {
            let mut cmd = Cli::command();
            print_completions(shell, &mut cmd);
        }
    }
    Ok(())
}

fn load_profile_manifest(global_root: &std::path::Path, profile: &str) -> Result<ProjectManifest> {
    let path = if profile.contains('/') || profile.ends_with(".toml") {
        expand_home(profile)
    } else {
        global_root
            .join("templates/profiles")
            .join(format!("{profile}.toml"))
    };
    load_manifest_from_path(&path)
}

fn load_manifest_from_path(path: &std::path::Path) -> Result<ProjectManifest> {
    let raw = std::fs::read_to_string(path)?;
    let parsed = toml::from_str::<ProjectManifest>(&raw)?;
    Ok(parsed)
}

fn print_completions(shell: CompletionShell, cmd: &mut clap::Command) {
    let shell = match shell {
        CompletionShell::Bash => Shell::Bash,
        CompletionShell::Zsh => Shell::Zsh,
        CompletionShell::Fish => Shell::Fish,
    };
    generate(shell, cmd, "rulesync", &mut std::io::stdout());
}

fn ensure_mcp_config(
    global_root: &std::path::Path,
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
    );
    ensure_server(
        &mut root_table,
        "docker_mcp",
        "docker",
        vec!["mcp", "gateway", "run"],
    );
    match provider {
        IndexProvider::Auto | IndexProvider::Codecortex => {
            ensure_server(
                &mut root_table,
                "codecortex",
                "cortex",
                vec!["mcp", "start"],
            );
        }
        IndexProvider::Sdl => {
            ensure_server(&mut root_table, "sdl_mcp", "npx", vec!["-y", "sdl-mcp"]);
        }
    }

    std::fs::write(
        &path,
        toml::to_string_pretty(&toml::Value::Table(root_table))?,
    )?;

    if auto_install {
        let mut checks = vec![
            (
                "context7",
                "npx",
                vec!["-y", "@upstash/context7-mcp", "--help"],
            ),
            ("docker_mcp", "docker", vec!["--version"]),
        ];
        match provider {
            IndexProvider::Auto | IndexProvider::Codecortex => {
                checks.push(("codecortex", "cortex", vec!["mcp", "--help"]));
            }
            IndexProvider::Sdl => checks.push(("sdl_mcp", "npx", vec!["-y", "sdl-mcp", "--help"])),
        }
        for (name, cmd, args) in checks {
            let result = Command::new(cmd).args(args).output();
            match result {
                Ok(output) if output.status.success() => println!("OK MCP dependency `{name}`"),
                Ok(_) => println!("WARN MCP dependency `{name}` check failed"),
                Err(e) => println!("WARN MCP dependency `{name}` check error: {e}"),
            }
        }
    }
    Ok(())
}

fn ensure_server(root: &mut toml::Table, name: &str, command: &str, args: Vec<&str>) {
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
                .map(|s| toml::Value::String(s.to_string()))
                .collect(),
        ),
    );
    table.insert("enabled".to_string(), toml::Value::Boolean(true));
    root.insert(name.to_string(), toml::Value::Table(table));
}

fn run_code_index(project_root: &std::path::Path, provider: IndexProvider) -> Result<&'static str> {
    match provider {
        IndexProvider::Auto => {
            if command_works("cortex", &["--help"]) {
                run_index_cmd("cortex", &["index", "--force"], project_root)?;
                return Ok("codecortex");
            }
            if command_works("npx", &["-y", "sdl-mcp", "--help"]) {
                run_index_cmd("npx", &["-y", "sdl-mcp", "index", "--path"], project_root)?;
                return Ok("sdl_mcp");
            }
            anyhow::bail!("no index MCP provider available (expected codecortex or sdl-mcp)");
        }
        IndexProvider::Codecortex => {
            run_index_cmd("cortex", &["index", "--force"], project_root)?;
            Ok("codecortex")
        }
        IndexProvider::Sdl => {
            run_index_cmd("npx", &["-y", "sdl-mcp", "index", "--path"], project_root)?;
            Ok("sdl_mcp")
        }
    }
}

fn run_index_cmd(cmd: &str, args: &[&str], project_root: &std::path::Path) -> Result<()> {
    let mut command = Command::new(cmd);
    for arg in args {
        command.arg(arg);
    }
    command.arg(project_root.display().to_string());
    let status = command.status()?;
    if !status.success() {
        anyhow::bail!("index command failed");
    }
    Ok(())
}

fn command_works(cmd: &str, args: &[&str]) -> bool {
    Command::new(cmd)
        .args(args)
        .output()
        .map(|o| o.status)
        .is_ok_and(|s| s.success())
}

fn print_effective_manifest(manifest: &ProjectManifest) {
    println!(
        "EFFECTIVE activation mcp={:?} skills={:?} agents={:?}",
        manifest.activation.mcp_servers, manifest.activation.skills, manifest.activation.agents
    );
}
