//! Live end-to-end matrix for **all** `cortex analyze` tools against the
//! already-indexed codecortex monorepo in FalkorDB.
//!
//! Run (requires FalkorDB + indexed project + built binary):
//! ```bash
//! cargo build -p cortex-cli
//! CORTEX_LIVE_ANALYZE=1 cargo test -p cortex-cli --test analyze_codecortex_live -- --nocapture --test-threads=1
//! ```

use serde_json::Value;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Instant;

fn live_enabled() -> bool {
    matches!(
        std::env::var("CORTEX_LIVE_ANALYZE")
            .or_else(|_| std::env::var("CORTEX_LIVE_ARCHITECTURE"))
            .ok()
            .as_deref(),
        Some("1") | Some("true") | Some("yes")
    )
}

fn project_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("codecortex root")
}

fn cortex_bin(root: &Path) -> PathBuf {
    // Prefer newest mtime — a stale release binary silently fails matrix assertions.
    let candidates = [
        root.join("target/debug/cortex-cli"),
        root.join("target/release/cortex-cli"),
    ];
    let mut best: Option<(PathBuf, std::time::SystemTime)> = None;
    for c in &candidates {
        if let Ok(meta) = std::fs::metadata(c) {
            if let Ok(modified) = meta.modified() {
                if best.as_ref().map(|(_, t)| modified > *t).unwrap_or(true) {
                    best = Some((c.clone(), modified));
                }
            }
        }
    }
    best.map(|(p, _)| p).unwrap_or_else(|| {
        panic!("build cortex-cli first: cargo build -p cortex-cli");
    })
}

fn run_json(bin: &Path, root: &Path, args: &[&str]) -> (i32, Value, u128) {
    let mut last_err = String::new();
    let t0 = Instant::now();
    // One retry: FalkorDB can briefly fail under concurrent agent load.
    for attempt in 0..2 {
        let mut cmd = Command::new(bin);
        cmd.current_dir(root)
            .args(args)
            .arg("--project")
            .arg(root)
            .arg("--format")
            .arg("json");
        let out = cmd.output().expect("spawn cortex-cli");
        let code = out.status.code().unwrap_or(-1);
        let stdout = String::from_utf8_lossy(&out.stdout);
        let stderr = String::from_utf8_lossy(&out.stderr);
        if code == 0 {
            if let Ok(v) = serde_json::from_str(stdout.trim()) {
                return (code, v, t0.elapsed().as_millis());
            }
        }
        last_err = format!(
            "attempt={attempt} exit={code} stdout={} stderr={}",
            stdout.chars().take(300).collect::<String>(),
            stderr.chars().take(400).collect::<String>()
        );
        std::thread::sleep(std::time::Duration::from_millis(200));
    }
    panic!("analyze failed after retry for {args:?}: {last_err}");
}

fn count_rows(v: &Value) -> usize {
    if let Some(a) = v.as_array() {
        return a.len();
    }
    if let Some(obj) = v.as_object() {
        for k in [
            "results",
            "modules",
            "smells",
            "recommendations",
            "findings",
            "shared_functions",
        ] {
            if let Some(a) = obj.get(k).and_then(|x| x.as_array()) {
                return a.len();
            }
        }
    }
    0
}

#[test]
fn live_codecortex_all_analyze_tools_matrix() {
    if !live_enabled() {
        eprintln!("skip: set CORTEX_LIVE_ANALYZE=1");
        return;
    }
    let root = project_root();
    let bin = cortex_bin(&root);
    let root_s = root.to_string_lossy().to_string();

    // Gold symbols verified against live CALLS/IMPLEMENTS/MEMBER_OF inventory.
    let cases: Vec<(&str, Vec<&str>, Box<dyn Fn(&Value) -> bool>)> = vec![
        (
            "dead-code",
            vec!["analyze", "dead-code"],
            Box::new(|v| count_rows(v) > 0),
        ),
        (
            "complexity",
            vec!["analyze", "complexity", "--top", "15"],
            Box::new(|v| count_rows(v) > 0),
        ),
        (
            "callers",
            vec!["analyze", "callers", "find_code"],
            Box::new(|v| count_rows(v) >= 5),
        ),
        (
            "callees",
            vec!["analyze", "callees", "get_context_capsule"],
            Box::new(|v| count_rows(v) >= 10),
        ),
        (
            "callees-overloaded-new",
            vec!["analyze", "callees", "new"],
            Box::new(|v| {
                let n = count_rows(v);
                n < 50
            }),
        ),
        (
            "chain",
            // Short direct CALLS edge — avoids flaky long shortestPath timeouts under load.
            vec![
                "analyze",
                "chain",
                "run_daemon",
                "write_pid",
                "--depth",
                "3",
            ],
            Box::new(|v| count_rows(v) >= 1),
        ),
        (
            "hierarchy",
            vec!["analyze", "hierarchy", "AnalyzerRunner"],
            Box::new(|v| count_rows(v) >= 1),
        ),
        (
            "deps",
            vec!["analyze", "deps", "cortex-analyzer"],
            Box::new(|v| count_rows(v) >= 1),
        ),
        (
            "overrides",
            vec!["analyze", "overrides", "new"],
            Box::new(|v| count_rows(v) >= 1),
        ),
        (
            "smells",
            vec![
                "analyze",
                "smells",
                "crates/cortex-analyzer",
                "--max-files",
                "20",
                "--limit",
                "30",
            ],
            Box::new(|v| v.get("files_scanned").and_then(|x| x.as_u64()).unwrap_or(0) >= 1),
        ),
        (
            "refactoring",
            vec![
                "analyze",
                "refactoring",
                "crates/cortex-analyzer",
                "--max-files",
                "20",
                "--limit",
                "30",
            ],
            Box::new(|v| {
                v.get("files_scanned").and_then(|x| x.as_u64()).unwrap_or(0) >= 1
                    || count_rows(v) > 0
            }),
        ),
        (
            "architecture-full",
            vec![
                "analyze",
                "architecture",
                ".",
                "--top-n",
                "0",
                "--budget-tokens",
                "0",
            ],
            Box::new(|v| {
                v.pointer("/summary/module_count")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0)
                    >= 20
            }),
        ),
        (
            "architecture-crate",
            vec![
                "analyze",
                "architecture",
                "crates/cortex-analyzer",
                "--top-n",
                "0",
                "--budget-tokens",
                "0",
            ],
            Box::new(|v| {
                v.pointer("/summary/module_count")
                    .and_then(|x| x.as_u64())
                    .unwrap_or(0)
                    >= 2
            }),
        ),
        (
            "branch-diff",
            vec![
                "analyze",
                "branch-diff",
                "main",
                "main",
                "--path",
                root_s.as_str(),
                "--commit-limit",
                "5",
            ],
            Box::new(|_| true), // same-ref is valid empty delta
        ),
        (
            "review",
            vec![
                "analyze",
                "review",
                "--base",
                "HEAD~3",
                "--head",
                "HEAD",
                "--path",
                root_s.as_str(),
                "--max-findings",
                "20",
            ],
            Box::new(|_| true),
        ),
        (
            "similar",
            vec!["analyze", "similar", "parse", "--min-repos", "1"],
            Box::new(|v| count_rows(v) >= 1),
        ),
        (
            "shared-deps",
            vec!["analyze", "shared-deps"],
            Box::new(|v| {
                // Empty is OK with single-repo / no IMPORTS; must be well-formed.
                v.is_array() || v.get("results").is_some() || v.get("empty_reason").is_some()
            }),
        ),
    ];

    let mut failures = Vec::new();
    for (name, args, check) in cases {
        let (code, v, ms) = run_json(&bin, &root, &args);
        let rows = count_rows(&v);
        let ok = code == 0 && check(&v);
        eprintln!("{name}: exit={code} ms={ms} rows={rows} ok={ok}");
        if !ok {
            failures.push(format!(
                "{name}: exit={code} rows={rows} sample={}",
                v.to_string().chars().take(200).collect::<String>()
            ));
        }
        assert!(
            ms < 120_000,
            "{name} took {ms}ms (>120s); smells must stay scoped (--max-files 20)"
        );
    }

    assert!(
        failures.is_empty(),
        "analyze live matrix failures:\n{}",
        failures.join("\n")
    );
}
