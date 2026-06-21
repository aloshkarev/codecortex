use std::path::PathBuf;
use std::process::Command;

use anyhow::{Result, anyhow};
use clap::{Parser, Subcommand};
use serde_json::json;

#[derive(Debug, Parser)]
#[command(
    name = "auditctl",
    version,
    about = "Audit trail and governance snapshots"
)]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Trail {
        #[arg(long, default_value_t = 20)]
        limit: usize,
        #[arg(long)]
        json: bool,
    },
    WhoChanged {
        path: PathBuf,
        #[arg(long, default_value_t = 20)]
        limit: usize,
    },
    Snapshot,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Trail { limit, json } => {
            let out = run_git(
                &cli.project_root,
                &[
                    "log",
                    "--pretty=format:%h|%an|%ad|%s",
                    "--date=iso",
                    &format!("-n{limit}"),
                ],
            )?;
            if json {
                let rows: Vec<_> = out
                    .lines()
                    .map(|line| {
                        let parts: Vec<_> = line.split('|').collect();
                        json!({
                            "commit": parts.first().copied().unwrap_or(""),
                            "author": parts.get(1).copied().unwrap_or(""),
                            "date": parts.get(2).copied().unwrap_or(""),
                            "subject": parts.get(3).copied().unwrap_or("")
                        })
                    })
                    .collect();
                println!("{}", serde_json::to_string_pretty(&rows)?);
            } else {
                println!("{out}");
            }
        }
        Commands::WhoChanged { path, limit } => {
            let out = run_git(
                &cli.project_root,
                &[
                    "log",
                    "--pretty=format:%h %an %ad %s",
                    "--date=short",
                    &format!("-n{limit}"),
                    "--",
                    &path.display().to_string(),
                ],
            )?;
            println!("{out}");
        }
        Commands::Snapshot => {
            let status = run_git(&cli.project_root, &["status", "--short"])?;
            let head = run_git(&cli.project_root, &["rev-parse", "HEAD"])?;
            let snapshot = json!({
                "head": head.trim(),
                "status": status.lines().collect::<Vec<_>>()
            });
            let out_dir = cli.project_root.join("audit/snapshots");
            std::fs::create_dir_all(&out_dir)?;
            let ts = unix_timestamp();
            let path = out_dir.join(format!("{ts}.json"));
            std::fs::write(&path, serde_json::to_string_pretty(&snapshot)?)?;
            println!("Snapshot written at {}", path.display());
        }
    }
    Ok(())
}

fn run_git(project_root: &std::path::Path, args: &[&str]) -> Result<String> {
    let output = Command::new("git")
        .args(args)
        .current_dir(project_root)
        .output()?;
    if !output.status.success() {
        return Err(anyhow!(
            "git command failed: {}",
            String::from_utf8_lossy(&output.stderr)
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).to_string())
}

fn unix_timestamp() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}
