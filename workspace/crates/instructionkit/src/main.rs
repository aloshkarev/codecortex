use std::path::PathBuf;

use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand, ValueEnum};
use clap_complete::{Shell, generate};
use sync_core::config::{InstructionPackage, load_instructionkit, load_instructionkit_lock};
use sync_core::instructionkit::{build_lock, export_lock_json, install_package, list_packages};

#[derive(Debug, Parser)]
#[command(
    name = "instructionkit",
    version,
    about = "Manage instruction packages"
)]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    List,
    Install {
        #[arg(long)]
        name: String,
        #[arg(long)]
        source: String,
        #[arg(long)]
        version: Option<String>,
    },
    Lock,
    ExportJson {
        #[arg(long)]
        output: Option<PathBuf>,
    },
    Status,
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

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::List => {
            let cfg = list_packages(&cli.project_root)?;
            if cfg.packages.is_empty() {
                println!("No packages installed");
            }
            for pkg in cfg.packages {
                println!(
                    "{} <- {} ({})",
                    pkg.name,
                    pkg.source,
                    pkg.version.unwrap_or_else(|| "latest".to_string())
                );
            }
        }
        Commands::Install {
            name,
            source,
            version,
        } => {
            let lockfile = install_package(
                &cli.project_root,
                InstructionPackage {
                    name,
                    source,
                    version,
                },
            )?;
            println!(
                "Package installed and lock updated at {}",
                lockfile.display()
            );
        }
        Commands::Lock => {
            let path = build_lock(&cli.project_root)?;
            println!("Lockfile written at {}", path.display());
        }
        Commands::ExportJson { output } => {
            let path = export_lock_json(&cli.project_root, output.as_deref())?;
            println!("Lock JSON exported to {}", path.display());
        }
        Commands::Status => {
            let cfg = load_instructionkit(&cli.project_root)?;
            let lock = load_instructionkit_lock(&cli.project_root)?;
            println!("Configured packages: {}", cfg.packages.len());
            println!("Locked packages: {}", lock.resolved.len());
            for pkg in cfg.packages {
                let locked = lock
                    .resolved
                    .iter()
                    .find(|r| r.name == pkg.name && r.source == pkg.source);
                match locked {
                    Some(entry) => {
                        println!(
                            "OK {} [{}] {}",
                            entry.name, entry.transport, entry.resolved_ref
                        );
                    }
                    None => {
                        println!("MISSING LOCK {} <- {}", pkg.name, pkg.source);
                    }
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

fn print_completions(shell: CompletionShell, cmd: &mut clap::Command) {
    let shell = match shell {
        CompletionShell::Bash => Shell::Bash,
        CompletionShell::Zsh => Shell::Zsh,
        CompletionShell::Fish => Shell::Fish,
    };
    generate(shell, cmd, "instructionkit", &mut std::io::stdout());
}
