use std::path::{Path, PathBuf};

use anyhow::Result;
use clap::{Parser, Subcommand};
use serde_json::json;

#[derive(Debug, Parser)]
#[command(
    name = "impactctl",
    version,
    about = "Impact analysis for symbols and modules"
)]
struct Cli {
    #[arg(long, default_value = ".")]
    project_root: PathBuf,
    #[command(subcommand)]
    command: Commands,
}

#[derive(Debug, Subcommand)]
enum Commands {
    Symbol {
        query: String,
        #[arg(long, default_value_t = 100)]
        max_hits: usize,
        #[arg(long)]
        json: bool,
    },
    Module {
        module_path: String,
        #[arg(long, default_value_t = 100)]
        max_hits: usize,
        #[arg(long)]
        json: bool,
    },
}

#[derive(Debug)]
struct Hit {
    path: String,
    line: usize,
    snippet: String,
}

fn main() -> Result<()> {
    let cli = Cli::parse();
    match cli.command {
        Commands::Symbol {
            query,
            max_hits,
            json,
        } => {
            let hits = search_text(&cli.project_root, &query, max_hits)?;
            print_hits("symbol", &query, &hits, json)?;
        }
        Commands::Module {
            module_path,
            max_hits,
            json,
        } => {
            let hits = search_text(&cli.project_root, &module_path, max_hits)?;
            print_hits("module", &module_path, &hits, json)?;
        }
    }
    Ok(())
}

fn print_hits(kind: &str, query: &str, hits: &[Hit], as_json: bool) -> Result<()> {
    if as_json {
        let value = json!({
            "kind": kind,
            "query": query,
            "hits": hits.iter().map(|h| json!({
                "path": h.path,
                "line": h.line,
                "snippet": h.snippet
            })).collect::<Vec<_>>(),
            "count": hits.len()
        });
        println!("{}", serde_json::to_string_pretty(&value)?);
        return Ok(());
    }

    println!("Impact hits for {kind} `{query}`: {}", hits.len());
    for hit in hits {
        println!("{}:{} | {}", hit.path, hit.line, hit.snippet);
    }
    Ok(())
}

fn search_text(root: &Path, query: &str, max_hits: usize) -> Result<Vec<Hit>> {
    let mut hits = Vec::new();
    visit_dir(root, query, max_hits, &mut hits)?;
    Ok(hits)
}

fn visit_dir(dir: &Path, query: &str, max_hits: usize, hits: &mut Vec<Hit>) -> Result<()> {
    if hits.len() >= max_hits {
        return Ok(());
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = entry.file_name();
        let name = name.to_string_lossy();
        if path.is_dir() {
            if name == ".git" || name == "target" {
                continue;
            }
            visit_dir(&path, query, max_hits, hits)?;
            if hits.len() >= max_hits {
                return Ok(());
            }
            continue;
        }
        if !is_text_candidate(&path) {
            continue;
        }
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        for (idx, line) in content.lines().enumerate() {
            if line.contains(query) {
                hits.push(Hit {
                    path: path.display().to_string(),
                    line: idx + 1,
                    snippet: line.trim().to_string(),
                });
                if hits.len() >= max_hits {
                    return Ok(());
                }
            }
        }
    }
    Ok(())
}

fn is_text_candidate(path: &Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    matches!(
        ext,
        "rs" | "go"
            | "py"
            | "cpp"
            | "h"
            | "hpp"
            | "c"
            | "toml"
            | "md"
            | "json"
            | "yaml"
            | "yml"
            | "txt"
            | "tsx"
            | "ts"
            | "js"
    )
}
