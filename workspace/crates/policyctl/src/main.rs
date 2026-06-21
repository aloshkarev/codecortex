use std::path::PathBuf;

use anyhow::{Result, anyhow};
use clap::{Parser, Subcommand};
use serde_json::json;
use sync_core::workflow::{SyncContext, run_diff};

#[derive(Debug, Parser)]
#[command(name = "policyctl", version, about = "Policy-as-code validation")]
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
    Validate,
    Diff,
    Report {
        #[arg(long, help = "Print report as JSON")]
        json: bool,
    },
    Enforce,
}

#[derive(Debug)]
struct ValidationReport {
    passed: bool,
    errors: Vec<String>,
    warnings: Vec<String>,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    let ctx = SyncContext::new(cli.project_root.clone(), expand_home(&cli.global_root));

    match cli.command {
        Commands::Validate => {
            let report = validate(&cli.project_root, &ctx.global_root)?;
            print_report(&report, false)?;
            if !report.passed {
                return Err(anyhow!("policy validation failed"));
            }
        }
        Commands::Diff => {
            for line in run_diff(&ctx)? {
                println!("{line}");
            }
        }
        Commands::Report { json } => {
            let report = validate(&cli.project_root, &ctx.global_root)?;
            print_report(&report, json)?;
        }
        Commands::Enforce => {
            let report = validate(&cli.project_root, &ctx.global_root)?;
            print_report(&report, false)?;
            if !report.passed {
                return Err(anyhow!("policy enforcement failed"));
            }
            let drift = run_diff(&ctx)?;
            if !drift.is_empty() {
                for line in drift {
                    println!("DRIFT {line}");
                }
                return Err(anyhow!("policy enforcement detected drift"));
            }
            println!("Policy enforcement passed with no drift");
        }
    }
    Ok(())
}

fn validate(
    project_root: &std::path::Path,
    global_root: &std::path::Path,
) -> Result<ValidationReport> {
    let mut errors = Vec::new();
    let mut warnings = Vec::new();

    for path in [
        global_root.join("mcp/servers.toml"),
        global_root.join("mcp/policies.toml"),
        global_root.join("instructions/global/security.md"),
        global_root.join("skills/README.md"),
    ] {
        if !path.exists() {
            errors.push(format!("missing required file {}", path.display()));
        }
    }

    let servers_path = global_root.join("mcp/servers.toml");
    if servers_path.exists() {
        let raw = std::fs::read_to_string(&servers_path)?;
        let parsed: toml::Value = toml::from_str(&raw)?;
        if parsed.get("codecortex").is_none() {
            errors.push("required MCP server `codecortex` is not configured".to_string());
        }
    }

    let project_manifest = project_root.join(".ai-sync.toml");
    if !project_manifest.exists() {
        warnings.push("project manifest `.ai-sync.toml` is missing".to_string());
    }

    Ok(ValidationReport {
        passed: errors.is_empty(),
        errors,
        warnings,
    })
}

fn print_report(report: &ValidationReport, as_json: bool) -> Result<()> {
    if as_json {
        let value = json!({
            "passed": report.passed,
            "errors": report.errors,
            "warnings": report.warnings
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(());
    }

    if report.passed {
        println!("PASS policy validation");
    } else {
        println!("FAIL policy validation");
    }
    for e in &report.errors {
        println!("ERROR {e}");
    }
    for w in &report.warnings {
        println!("WARN  {w}");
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
