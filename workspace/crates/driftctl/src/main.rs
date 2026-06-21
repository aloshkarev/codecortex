use std::path::PathBuf;

use anyhow::{Result, anyhow};
use clap::{Parser, Subcommand};
use sync_core::workflow::{SyncContext, run_apply, run_diff};

#[derive(Debug, Parser)]
#[command(
    name = "driftctl",
    version,
    about = "Detect and fix configuration drift"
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
    Scan {
        #[arg(long, default_value_t = false)]
        fail_on_drift: bool,
    },
    Fix,
    Stats,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ctx = SyncContext::new(cli.project_root, expand_home(&cli.global_root));
    match cli.command {
        Commands::Scan { fail_on_drift } => {
            let drift = run_diff(&ctx)?;
            if drift.is_empty() {
                println!("No drift detected");
            } else {
                println!("Drift detected: {} entries", drift.len());
                for line in &drift {
                    println!("{line}");
                }
                if fail_on_drift {
                    return Err(anyhow!("drift detected"));
                }
            }
        }
        Commands::Fix => {
            let state = run_apply(&ctx)?;
            println!("Applied {} operations to fix drift", state.operations.len());
        }
        Commands::Stats => {
            let drift = run_diff(&ctx)?;
            let changed = drift.len();
            println!("drift_entries={changed}");
            println!("drift_free={}", changed == 0);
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
