use std::fs;

use sync_core::workflow::{SyncContext, run_apply, run_diff, run_doctor, run_rollback};
use tempfile::tempdir_in;

#[test]
fn apply_diff_and_rollback_work() {
    let root = std::env::current_dir().expect("cwd");
    let project = tempdir_in(&root).expect("project");
    let global = tempdir_in(&root).expect("global");

    fs::create_dir_all(global.path().join("instructions/global")).expect("mk security dir");
    fs::create_dir_all(global.path().join("instructions/lang")).expect("mk lang dir");
    fs::create_dir_all(global.path().join("mcp")).expect("mk mcp dir");
    fs::create_dir_all(global.path().join("skills/rust-engineer")).expect("mk skills");
    fs::create_dir_all(global.path().join("agents")).expect("mk agents");

    fs::write(
        global.path().join("instructions/global/security.md"),
        "Security baseline\n",
    )
    .expect("security");
    fs::write(
        global.path().join("instructions/lang/rust.md"),
        "Rust baseline\n",
    )
    .expect("rust");
    fs::write(
        global.path().join("mcp/servers.toml"),
        "[test]\ncommand='test'\n",
    )
    .expect("mcp");
    fs::write(
        global.path().join("skills/rust-engineer/SKILL.md"),
        "# Rust Engineer\n",
    )
    .expect("skill");
    fs::write(
        global.path().join("agents/code-reviewer.md"),
        "# Code Reviewer\n",
    )
    .expect("agent");
    fs::write(
        project.path().join("Cargo.toml"),
        "[package]\nname='demo'\nversion='0.1.0'\n",
    )
    .expect("cargo");
    fs::write(
        project.path().join(".ai-sync.toml"),
        "[targets]\ncursor = false\nzed = true\ncli = true\ncodex = true\ngrok = true\nhermes = false\ngemini = true\n\n[activation]\nskills=[\"rust-engineer\"]\nagents=[\"code-reviewer\"]\n",
    )
    .expect("manifest");

    let ctx = SyncContext::new(project.path(), global.path());

    let state = run_apply(&ctx).expect("apply");
    assert!(!state.operations.is_empty());
    assert!(project.path().join("CLAUDE.md").exists());
    assert!(project.path().join("GEMINI.md").exists());
    assert!(project.path().join("AGENTS.md").exists());
    assert!(project.path().join(".rules").exists());
    assert!(
        project
            .path()
            .join(".ai-sync/skills/rust-engineer/SKILL.md")
            .exists()
    );
    assert!(
        project
            .path()
            .join(".ai-sync/agents/code-reviewer.md")
            .exists()
    );

    let diff = run_diff(&ctx).expect("diff");
    assert!(diff.is_empty());

    let doctor = run_doctor(&ctx).expect("doctor");
    assert!(!doctor.is_empty());

    run_rollback(&ctx).expect("rollback");
}

#[test]
fn fails_on_unknown_activation_id() {
    let root = std::env::current_dir().expect("cwd");
    let project = tempdir_in(&root).expect("project");
    let global = tempdir_in(&root).expect("global");
    fs::create_dir_all(global.path().join("instructions/global")).expect("global");
    fs::create_dir_all(global.path().join("mcp")).expect("mcp");
    fs::write(
        global.path().join("instructions/global/base.md"),
        "baseline\n",
    )
    .expect("base");
    fs::write(
        global.path().join("mcp/servers.toml"),
        "[context7]\ncommand='npx'\n",
    )
    .expect("mcp");
    fs::write(
        project.path().join(".ai-sync.toml"),
        "[activation]\nskills=[\"missing-skill\"]\n",
    )
    .expect("manifest");

    let ctx = SyncContext::new(project.path(), global.path());
    let err = run_apply(&ctx).expect_err("should fail");
    let msg = format!("{err}");
    assert!(msg.contains("unknown activation ids"));
}

#[test]
fn profile_recommendations_and_memory_bank_overrides_are_preserved() {
    let root = std::env::current_dir().expect("cwd");
    let project = tempdir_in(&root).expect("project");
    let global = tempdir_in(&root).expect("global");

    fs::create_dir_all(global.path().join("instructions/global")).expect("global");
    fs::create_dir_all(global.path().join("instructions/lang")).expect("lang");
    fs::create_dir_all(global.path().join("mcp")).expect("mcp");
    fs::create_dir_all(global.path().join("skills/code-reviewer")).expect("skill");
    fs::create_dir_all(global.path().join("agents")).expect("agent");

    fs::write(global.path().join("instructions/global/base.md"), "base\n").expect("base");
    fs::write(global.path().join("instructions/lang/rust.md"), "rust\n").expect("rust");
    fs::write(
        global.path().join("mcp/servers.toml"),
        "[context7]\ncommand='npx'\n[docker_mcp]\ncommand='docker'\n[codecortex]\ncommand='cortex'\n",
    )
    .expect("servers");
    fs::write(
        global.path().join("mcp/policies.toml"),
        "[merge]\nmanaged_by='agentsync'\n[healthcheck]\nfail_open=false\nrequired_servers=['context7','docker_mcp','codecortex']\n",
    )
    .expect("policies");
    fs::write(
        global.path().join("mcp/index.json"),
        r#"{"defaults":["context7","docker_mcp","codecortex"]}"#,
    )
    .expect("mcp index");
    fs::write(
        global.path().join("skills/index.json"),
        r#"{"defaults":["code-reviewer"]}"#,
    )
    .expect("skills index");
    fs::write(
        global.path().join("agents/index.json"),
        r#"{"defaults":["code-reviewer"]}"#,
    )
    .expect("agents index");
    fs::write(
        global.path().join("skills/code-reviewer/SKILL.md"),
        "# Code Reviewer\n",
    )
    .expect("skill body");
    fs::write(global.path().join("agents/code-reviewer.md"), "# Agent\n").expect("agent body");
    fs::write(
        project.path().join(".ai-sync.toml"),
        "[project_profile]\nenabled=true\ntasks=['research']\n\n[memory_bank]\nenabled=true\npreserve_overrides=true\n",
    )
    .expect("manifest");
    fs::create_dir_all(project.path().join(".cursor/rules")).expect("rules dir");
    fs::write(
        project.path().join(".cursor/rules/init_memory_bank.mdc"),
        "# INIT_MEMORY_BANK\n<!-- memory-bank-overrides:start -->\n- Keep me\n<!-- memory-bank-overrides:end -->\n",
    )
    .expect("seed memory bank");

    let ctx = SyncContext::new(project.path(), global.path());
    let state = run_apply(&ctx).expect("apply");
    assert!(!state.operations.is_empty());

    let memory_bank = fs::read_to_string(project.path().join(".cursor/rules/init_memory_bank.mdc"))
        .expect("memory bank");
    assert!(memory_bank.contains("Keep me"));
    assert!(memory_bank.contains("context7"));
    assert!(memory_bank.contains("docker_mcp"));
    assert!(memory_bank.contains("codecortex"));
}
