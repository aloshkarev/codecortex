use cortex_mcp::{
    PrivacyRisk, TokenPolicy, ToolCostClass, output_token_hint, tool_cards, tool_metadata,
    tool_metadata_for, tool_names,
};
use std::collections::{BTreeSet, HashSet};

const EXPECTED_TOOL_COUNT: usize = 96;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum CoverageKind {
    HealthOrMetadata,
    RequiresRepoPath,
    RequiresIndexedGraph,
    RequiresVectorStore,
    ProjectManagement,
    WatchOrJobs,
    Memory,
    BundleOrLsp,
    AdvancedQuery,
}

#[derive(Debug, Clone, Copy)]
struct CoverageProfile {
    tool: &'static str,
    kind: CoverageKind,
}

const FULL_SURFACE_PROFILES: &[CoverageProfile] = &[
    CoverageProfile {
        tool: "add_code_to_graph",
        kind: CoverageKind::RequiresRepoPath,
    },
    CoverageProfile {
        tool: "list_indexed_repositories",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "delete_repository",
        kind: CoverageKind::RequiresRepoPath,
    },
    CoverageProfile {
        tool: "get_repository_stats",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "get_project_profile",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "vector_index_repository",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "vector_index_file",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "vector_search",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "vector_search_hybrid",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "vector_index_status",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "vector_delete_repository",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "search_across_projects",
        kind: CoverageKind::RequiresVectorStore,
    },
    CoverageProfile {
        tool: "find_code",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "get_skeleton",
        kind: CoverageKind::RequiresRepoPath,
    },
    CoverageProfile {
        tool: "get_signature",
        kind: CoverageKind::RequiresRepoPath,
    },
    CoverageProfile {
        tool: "analyze_code_relationships",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_dead_code",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_clones",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "go_to_definition",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_all_usages",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "quick_info",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "branch_structural_diff",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "pr_review",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_similar_across_projects",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_shared_dependencies",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "compare_api_surface",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "calculate_cyclomatic_complexity",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "analyze_architecture",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "analyze_code_smells",
        kind: CoverageKind::RequiresRepoPath,
    },
    CoverageProfile {
        tool: "find_overrides",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "class_hierarchy",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "module_dependencies",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_call_chain",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "analyze_refactoring",
        kind: CoverageKind::RequiresRepoPath,
    },
    CoverageProfile {
        tool: "find_patterns",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_tests",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "find_span_emitters",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "list_telemetry_spans",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "check_span_coverage",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "check_architecture_drift",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "build_fix_task",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "get_context_capsule",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "get_patch_context",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "get_delta_context",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "get_test_context",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "get_api_contract",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "summarize_module",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "estimate_context_cost",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "recommend_tools",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "tools_search",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "tool_profile",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "get_tool_guidance",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "explain_index_freshness",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "get_impact_graph",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "search_logic_flow",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "check_health",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "index_status",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "diagnose",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "explain_result",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_stats",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_grep",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_slice",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_peek",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "list_projects",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "add_project",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "remove_project",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "set_current_project",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "get_current_project",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "list_branches",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "refresh_project",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "project_status",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "project_sync",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "project_branch_diff",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "project_queue_status",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "project_metrics",
        kind: CoverageKind::ProjectManagement,
    },
    CoverageProfile {
        tool: "watch_directory",
        kind: CoverageKind::WatchOrJobs,
    },
    CoverageProfile {
        tool: "unwatch_directory",
        kind: CoverageKind::WatchOrJobs,
    },
    CoverageProfile {
        tool: "list_watched_paths",
        kind: CoverageKind::WatchOrJobs,
    },
    CoverageProfile {
        tool: "check_job_status",
        kind: CoverageKind::WatchOrJobs,
    },
    CoverageProfile {
        tool: "list_jobs",
        kind: CoverageKind::WatchOrJobs,
    },
    CoverageProfile {
        tool: "save_observation",
        kind: CoverageKind::Memory,
    },
    CoverageProfile {
        tool: "get_session_context",
        kind: CoverageKind::Memory,
    },
    CoverageProfile {
        tool: "search_memory",
        kind: CoverageKind::Memory,
    },
    CoverageProfile {
        tool: "load_bundle",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "export_bundle",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "submit_lsp_edges",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "workspace_setup",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "manage_codecortex",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "cortex_a2a_spawn_session",
        kind: CoverageKind::RequiresIndexedGraph,
    },
    CoverageProfile {
        tool: "cortex_a2a_get_task",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "cortex_a2a_send_message",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "cortex_a2a_cancel_task",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "cortex_a2a_list_tasks",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "cortex_a2a_subscribe_task",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "cortex_a2a_list_push_configs",
        kind: CoverageKind::BundleOrLsp,
    },
    CoverageProfile {
        tool: "execute_cypher_query",
        kind: CoverageKind::AdvancedQuery,
    },
    CoverageProfile {
        tool: "ctx_stats",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_grep",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_slice",
        kind: CoverageKind::HealthOrMetadata,
    },
    CoverageProfile {
        tool: "ctx_peek",
        kind: CoverageKind::HealthOrMetadata,
    },
];

fn readme_tool_set() -> HashSet<String> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .join("README.md");
    let content = std::fs::read_to_string(root).expect("README.md");
    let mut tools = HashSet::new();
    let mut in_mcp_tool_section = false;
    for line in content.lines() {
        if line.trim_start().starts_with("### MCP Tool Coverage") {
            in_mcp_tool_section = true;
            continue;
        }
        if in_mcp_tool_section && line.trim_start().starts_with("## ") {
            break;
        }
        if !in_mcp_tool_section {
            continue;
        }
        if !line.contains("**") || !line.contains('`') {
            continue;
        }
        if !line.trim_start().starts_with("- **") {
            continue;
        }
        for segment in line.split('`').skip(1).step_by(2) {
            if segment
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
            {
                tools.insert(segment.to_string());
            }
        }
    }
    tools
}

#[test]
fn exported_tool_count_matches_expected_surface() {
    assert_eq!(tool_names().len(), EXPECTED_TOOL_COUNT);
}

#[test]
fn full_surface_profiles_cover_every_exported_tool() {
    let exported: HashSet<&str> = tool_names().iter().copied().collect();
    let profiled: HashSet<&str> = FULL_SURFACE_PROFILES.iter().map(|p| p.tool).collect();

    let missing_profiles: BTreeSet<&str> = exported.difference(&profiled).copied().collect();
    let stale_profiles: BTreeSet<&str> = profiled.difference(&exported).copied().collect();

    assert!(
        missing_profiles.is_empty(),
        "missing coverage profiles for tools: {:?}",
        missing_profiles
    );
    assert!(
        stale_profiles.is_empty(),
        "stale coverage profiles not in exported tool_names(): {:?}",
        stale_profiles
    );
}

#[test]
fn tool_metadata_covers_every_exported_tool() {
    let exported: HashSet<&str> = tool_names().iter().copied().collect();
    let metadata: HashSet<&str> = tool_metadata().iter().map(|m| m.name).collect();

    let missing_metadata: BTreeSet<&str> = exported.difference(&metadata).copied().collect();
    let stale_metadata: BTreeSet<&str> = metadata.difference(&exported).copied().collect();

    assert!(
        missing_metadata.is_empty(),
        "missing metadata for tools: {:?}",
        missing_metadata
    );
    assert!(
        stale_metadata.is_empty(),
        "stale metadata not in exported tool_names(): {:?}",
        stale_metadata
    );
}

#[test]
fn tool_metadata_enforces_budget_and_privacy_contracts() {
    for meta in tool_metadata() {
        assert!(
            !matches!(meta.token_policy, TokenPolicy::UnboundedForbidden),
            "{} must not allow unbounded source/token output",
            meta.name
        );
        if meta.can_return_source {
            assert!(
                !matches!(meta.privacy_risk, PrivacyRisk::Low),
                "{} returns source and must carry medium/high privacy risk",
                meta.name
            );
        }
        if matches!(meta.cost_class, ToolCostClass::Expensive) {
            assert!(
                !matches!(meta.token_policy, TokenPolicy::MetadataOnly),
                "{} is expensive and should report bounded output policy",
                meta.name
            );
        }
    }
}

#[test]
fn check_health_surface_avoids_legacy_backend_names() {
    let path = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("src/handler.rs");
    let text = std::fs::read_to_string(path).expect("handler.rs");
    let check_health_block = text
        .split("async fn check_health")
        .nth(1)
        .and_then(|rest| rest.split("async fn ").next())
        .expect("check_health handler");
    for marker in ["Memgraph", "memgraph", "Grafeo", "grafeo"] {
        assert!(
            !check_health_block.contains(marker),
            "check_health still mentions legacy backend {marker:?}"
        );
    }
    assert!(
        check_health_block.contains("\"graph\": if ok"),
        "check_health should expose graph connectivity under data.graph"
    );
}

#[test]
fn tool_cards_include_agent_routing_guidance() {
    for card in tool_cards() {
        assert!(
            !card.guidance.summary.trim().is_empty(),
            "{} missing summary",
            card.metadata.name
        );
        assert!(
            !card.guidance.use_cases.is_empty(),
            "{} missing use cases",
            card.metadata.name
        );
        assert!(
            !card.guidance.follow_ups.is_empty() || card.metadata.name == "check_health",
            "{} missing follow-up guidance",
            card.metadata.name
        );
    }
}

#[test]
fn readme_mcp_tool_list_matches_exported_tools() {
    let exported: HashSet<String> = tool_names().iter().map(|t| (*t).to_string()).collect();
    let documented = readme_tool_set();

    let missing_in_readme: BTreeSet<String> = exported.difference(&documented).cloned().collect();
    let missing_in_code: BTreeSet<String> = documented.difference(&exported).cloned().collect();

    assert!(
        missing_in_readme.is_empty(),
        "README missing tools present in code: {:?}",
        missing_in_readme
    );
    assert!(
        missing_in_code.is_empty(),
        "README includes tools not present in code: {:?}",
        missing_in_code
    );
}

#[test]
fn coverage_profiles_include_all_categories() {
    let mut categories = BTreeSet::new();
    for profile in FULL_SURFACE_PROFILES {
        categories.insert(profile.kind);
    }
    assert_eq!(
        categories.len(),
        9,
        "all coverage categories should be represented"
    );
}

#[test]
fn output_token_hint_is_sane_for_routing_tools() {
    for name in ["recommend_tools", "get_tool_guidance", "get_patch_context"] {
        let meta = tool_metadata_for(name).expect(name);
        let hint = output_token_hint(meta);
        assert!(
            (200..=20_000).contains(&hint),
            "{name} hint {hint} out of expected band"
        );
    }
}
