use cortex_mcp::agent_pack::{AgentPackInstallOptions, install_agent_pack};
use cortex_mcp::editor_config::{merge_hermes_mcp_servers, merge_mcp_servers_json};
use cortex_mcp::embedded_pack::extract_embedded_pack;
use serde_json::{Map, json};
use std::fs;
use tempfile::TempDir;

#[test]
fn test_agent_pack_adversarial_installation() {
    let pack_dir = TempDir::new().unwrap();
    let repo_dir = TempDir::new().unwrap();

    // Create minimal agent pack structure (skills/ and cursor/)
    fs::create_dir_all(pack_dir.path().join("skills/demo")).unwrap();
    fs::write(
        pack_dir.path().join("skills/demo/SKILL.md"),
        "---\nname: demo\n---\nDemo content",
    )
    .unwrap();
    fs::create_dir_all(pack_dir.path().join("cursor")).unwrap();

    let mut opts = AgentPackInstallOptions::for_repo(repo_dir.path(), pack_dir.path());
    opts.overwrite = true;

    let result = install_agent_pack(opts);
    assert!(result.is_ok(), "Agent pack installation should succeed");
    let summary = result.unwrap();
    assert!(!summary.agent_pack_root.is_empty());
}

#[test]
fn test_embedded_pack_force_extraction() {
    let dest = TempDir::new().unwrap();

    let res1 = extract_embedded_pack(dest.path(), true);
    assert!(res1.is_ok(), "First extraction should succeed");

    let res2 = extract_embedded_pack(dest.path(), false);
    assert!(res2.is_ok(), "Skip extraction when exists should succeed");

    let res3 = extract_embedded_pack(dest.path(), true);
    assert!(res3.is_ok(), "Force extraction should succeed");
}

#[test]
fn test_editor_config_merge_adversarial() {
    // Malformed/Empty JSON merge
    let tmp = TempDir::new().unwrap();
    let mcp_path = tmp.path().join(".cursor/mcp.json");

    let mut servers = Map::new();
    servers.insert(
        "codecortex".to_string(),
        json!({ "command": "cortex", "args": ["mcp"] }),
    );

    let merge_res = merge_mcp_servers_json(&mcp_path, servers, false).expect("merge JSON");
    assert!(!merge_res.unchanged);
    assert!(
        merge_res
            .server_names_merged
            .contains(&"codecortex".to_string())
    );

    // Hermes YAML merge with empty/invalid inputs
    let (yaml, changed_yaml) =
        merge_hermes_mcp_servers("", "cortex", &["mcp".to_string()]).expect("merge hermes");
    assert!(changed_yaml);
    assert!(yaml.contains("mcp_servers"));
    assert!(yaml.contains("codecortex"));
}
