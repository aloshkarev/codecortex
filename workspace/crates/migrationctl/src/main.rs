use std::path::PathBuf;

use anyhow::Result;
use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};
use sync_core::workflow::{SyncContext, run_apply, run_diff, run_rollback};

#[derive(Debug, Parser)]
#[command(
    name = "migrationctl",
    version,
    about = "Managed rollout and rollback for rule migrations"
)]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    #[arg(long, default_value = "~/.ai-workspace")]
    global_root: String,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Plan {
        #[arg(long, default_value = "current")]
        migration_id: String,
    },
    Apply {
        #[arg(long, default_value = "current")]
        migration_id: String,
        #[arg(long)]
        canary: Option<String>,
    },
    Rollback,
    Status,
}

#[derive(Debug, Serialize, Deserialize)]
struct MigrationState {
    migration_id: String,
    applied: bool,
    canary: Option<String>,
    operations: usize,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ctx = SyncContext::new(cli.project_root.clone(), expand_home(&cli.global_root));
    let state_path = cli.project_root.join(".ai-sync/migration-state.json");

    match cli.command {
        Commands::Plan { migration_id } => {
            let drift = run_diff(&ctx)?;
            println!("Migration plan `{migration_id}`:");
            if drift.is_empty() {
                println!("  no changes");
            } else {
                for line in drift {
                    println!("  {line}");
                }
            }
        }
        Commands::Apply {
            migration_id,
            canary,
        } => {
            let state = run_apply(&ctx)?;
            let record = MigrationState {
                migration_id,
                applied: true,
                canary,
                operations: state.operations.len(),
            };
            if let Some(parent) = state_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            std::fs::write(&state_path, serde_json::to_string_pretty(&record)?)?;
            println!("Migration applied ({} operations)", record.operations);
        }
        Commands::Rollback => {
            run_rollback(&ctx)?;
            println!("Migration rollback complete");
        }
        Commands::Status => {
            if !state_path.exists() {
                println!("No migration state file");
            } else {
                let raw = std::fs::read_to_string(&state_path)?;
                let parsed: MigrationState = serde_json::from_str(&raw)?;
                println!(
                    "migration_id={} applied={} operations={} canary={}",
                    parsed.migration_id,
                    parsed.applied,
                    parsed.operations,
                    parsed.canary.unwrap_or_else(|| "none".to_string())
                );
            }
        }
    }
    Ok(())
}

fn expand_home(input: &str) -> PathBuf {
    if input == "~" {
        return std::env::var("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|_| PathBuf::from(input));
    }
    if let Some(rest) = input.strip_prefix("~/")
        && let Ok(home) = std::env::var("HOME")
    {
        return PathBuf::from(home).join(rest);
    }
    PathBuf::from(input)
}
