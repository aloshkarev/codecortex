use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;

use serde::Deserialize;

use crate::config::{Language, ProjectManifest, ProvisionStrategy};
use crate::error::{Result, SyncError, io_error};
use crate::path_util::expand_home;

#[derive(Debug, Clone, Default)]
pub struct ResolvedActivation {
    pub effective_manifest: ProjectManifest,
    pub unknown_mcp_servers: Vec<String>,
    pub unknown_skills: Vec<String>,
    pub unknown_agents: Vec<String>,
}

pub fn list_profile_names(global_root: &Path) -> Result<Vec<String>> {
    let dir = global_root.join("templates/profiles");
    if !dir.exists() {
        return Ok(Vec::new());
    }
    let mut out = Vec::new();
    for entry in fs::read_dir(&dir).map_err(|e| io_error(dir.clone(), e))? {
        let entry = entry.map_err(|e| io_error(dir.clone(), e))?;
        let path = entry.path();
        if path.extension().and_then(|x| x.to_str()) != Some("toml") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|x| x.to_str()) {
            out.push(stem.to_string());
        }
    }
    out.sort();
    Ok(out)
}

pub fn resolve_activation(
    global_root: &Path,
    base_manifest: &ProjectManifest,
    cli_profiles: &[String],
) -> Result<ResolvedActivation> {
    let mut effective = ProjectManifest::default();
    let mut selected_profiles = base_manifest.profiles.selected.clone();
    selected_profiles.extend(cli_profiles.iter().cloned());
    selected_profiles = dedup_preserving_order(&selected_profiles);

    for profile in selected_profiles {
        let profile_manifest = load_profile_manifest(global_root, &profile)?;
        merge_profile_defaults(&mut effective, &profile_manifest);
    }
    merge_project_overrides(&mut effective, base_manifest);

    dedup_manifest_lists(&mut effective);
    apply_profile_recommendations(global_root, &mut effective)?;
    dedup_manifest_lists(&mut effective);
    let catalogs = Catalogs::discover(global_root)?;

    let mut result = ResolvedActivation {
        effective_manifest: effective,
        unknown_mcp_servers: Vec::new(),
        unknown_skills: Vec::new(),
        unknown_agents: Vec::new(),
    };

    result.unknown_mcp_servers = unknown_entries(
        &result.effective_manifest.activation.mcp_servers,
        &catalogs.mcp_servers,
    );
    result.unknown_skills = unknown_entries(
        &result.effective_manifest.activation.skills,
        &catalogs.skills,
    );
    result.unknown_agents = unknown_entries(
        &result.effective_manifest.activation.agents,
        &catalogs.agents,
    );
    Ok(result)
}

fn load_profile_manifest(global_root: &Path, profile: &str) -> Result<ProjectManifest> {
    let path = if profile.contains('/') || profile.ends_with(".toml") {
        expand_home(profile)
    } else {
        global_root
            .join("templates/profiles")
            .join(format!("{profile}.toml"))
    };
    let raw = fs::read_to_string(&path).map_err(|e| io_error(path.clone(), e))?;
    toml::from_str(&raw).map_err(|source| SyncError::Toml { path, source })
}

fn merge_profile_defaults(base: &mut ProjectManifest, profile: &ProjectManifest) {
    for lang in &profile.language_overrides {
        base.language_overrides.push(*lang);
    }
    for lang in &profile.project_profile.language_hints {
        base.project_profile.language_hints.push(*lang);
    }
    for item in &profile.project_profile.structure {
        base.project_profile.structure.push(item.clone());
    }
    for item in &profile.project_profile.tasks {
        base.project_profile.tasks.push(item.clone());
    }
    if !base.project_profile.enabled && profile.project_profile.enabled {
        base.project_profile.enabled = true;
    }
    if base.project_profile.description.is_none() && profile.project_profile.description.is_some() {
        base.project_profile.description = profile.project_profile.description.clone();
    }
    if !base.memory_bank.enabled && profile.memory_bank.enabled {
        base.memory_bank.enabled = true;
    }
    if base.memory_bank.path == crate::config::MemoryBankConfig::default().path
        && profile.memory_bank.path != crate::config::MemoryBankConfig::default().path
    {
        base.memory_bank.path = profile.memory_bank.path.clone();
    }
    if base.memory_bank.preserve_overrides && !profile.memory_bank.preserve_overrides {
        base.memory_bank.preserve_overrides = false;
    }

    for server in &profile.activation.mcp_servers {
        base.activation.mcp_servers.push(server.clone());
    }
    for skill in &profile.activation.skills {
        base.activation.skills.push(skill.clone());
    }
    for agent in &profile.activation.agents {
        base.activation.agents.push(agent.clone());
    }

    base.targets.cursor = base.targets.cursor || profile.targets.cursor;
    base.targets.zed = base.targets.zed || profile.targets.zed;
    base.targets.cli = base.targets.cli || profile.targets.cli;
    base.targets.codex = base.targets.codex || profile.targets.codex;
    base.targets.grok = base.targets.grok || profile.targets.grok;
    base.targets.hermes = base.targets.hermes || profile.targets.hermes;
    base.targets.gemini = base.targets.gemini || profile.targets.gemini;

    if base.provisioning.strategy == ProvisionStrategy::Hybrid
        && profile.provisioning.strategy != ProvisionStrategy::Hybrid
    {
        base.provisioning.strategy = profile.provisioning.strategy;
    }

    if base.project_name.is_none() && profile.project_name.is_some() {
        base.project_name = profile.project_name.clone();
    }
}

fn dedup_manifest_lists(manifest: &mut ProjectManifest) {
    let mut langs = Vec::new();
    manifest.language_overrides.retain(|lang| {
        if langs.contains(lang) {
            false
        } else {
            langs.push(*lang);
            true
        }
    });
    manifest.activation.mcp_servers = dedup_vec(&manifest.activation.mcp_servers);
    manifest.activation.skills = dedup_vec(&manifest.activation.skills);
    manifest.activation.agents = dedup_vec(&manifest.activation.agents);
    manifest.project_profile.structure = dedup_vec(&manifest.project_profile.structure);
    manifest.project_profile.tasks = dedup_vec(&manifest.project_profile.tasks);
}

fn dedup_vec(items: &[String]) -> Vec<String> {
    let mut set = BTreeSet::new();
    for item in items {
        set.insert(item.clone());
    }
    set.into_iter().collect()
}

fn unknown_entries(items: &[String], catalog: &BTreeSet<String>) -> Vec<String> {
    let mut out = Vec::new();
    for item in items {
        if !catalog.contains(item) {
            out.push(item.clone());
        }
    }
    out
}

fn merge_project_overrides(base: &mut ProjectManifest, project: &ProjectManifest) {
    for lang in &project.language_overrides {
        base.language_overrides.push(*lang);
    }
    for server in &project.activation.mcp_servers {
        base.activation.mcp_servers.push(server.clone());
    }
    for skill in &project.activation.skills {
        base.activation.skills.push(skill.clone());
    }
    for agent in &project.activation.agents {
        base.activation.agents.push(agent.clone());
    }
    base.targets = project.targets.clone();
    base.provisioning = project.provisioning.clone();
    base.project_profile = project.project_profile.clone();
    base.memory_bank = project.memory_bank.clone();
    base.profiles = project.profiles.clone();
    if project.project_name.is_some() {
        base.project_name = project.project_name.clone();
    }
}

fn apply_profile_recommendations(global_root: &Path, manifest: &mut ProjectManifest) -> Result<()> {
    normalize_with_aliases(
        &mut manifest.activation.mcp_servers,
        &load_recommendation_catalog(&global_root.join("mcp/index.json"))?.aliases,
    );
    normalize_with_aliases(
        &mut manifest.activation.skills,
        &load_recommendation_catalog(&global_root.join("skills/index.json"))?.aliases,
    );
    normalize_with_aliases(
        &mut manifest.activation.agents,
        &load_recommendation_catalog(&global_root.join("agents/index.json"))?.aliases,
    );
    if !manifest.project_profile.enabled {
        return Ok(());
    }

    let mcp_catalog = load_recommendation_catalog(&global_root.join("mcp/index.json"))?;
    let skill_catalog = load_recommendation_catalog(&global_root.join("skills/index.json"))?;
    let agent_catalog = load_recommendation_catalog(&global_root.join("agents/index.json"))?;
    let mut langs = manifest.language_overrides.clone();
    langs.extend(manifest.project_profile.language_hints.iter().copied());
    langs.sort_by_key(language_rank);
    langs.dedup();

    apply_catalog_recommendations(
        &mut manifest.activation.mcp_servers,
        &mcp_catalog,
        &langs,
        &manifest.project_profile.tasks,
    );
    apply_catalog_recommendations(
        &mut manifest.activation.skills,
        &skill_catalog,
        &langs,
        &manifest.project_profile.tasks,
    );
    apply_catalog_recommendations(
        &mut manifest.activation.agents,
        &agent_catalog,
        &langs,
        &manifest.project_profile.tasks,
    );
    Ok(())
}

#[derive(Debug, Default, Deserialize)]
struct RecommendationCatalog {
    #[serde(default)]
    defaults: Vec<String>,
    #[serde(default)]
    by_language: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    by_task: BTreeMap<String, Vec<String>>,
    #[serde(default)]
    aliases: BTreeMap<String, String>,
}

fn load_recommendation_catalog(path: &Path) -> Result<RecommendationCatalog> {
    if !path.exists() {
        return Ok(RecommendationCatalog::default());
    }
    let raw = fs::read_to_string(path).map_err(|e| io_error(path.to_path_buf(), e))?;
    serde_json::from_str(&raw).map_err(|source| SyncError::Json {
        path: path.to_path_buf(),
        source,
    })
}

fn apply_catalog_recommendations(
    out: &mut Vec<String>,
    catalog: &RecommendationCatalog,
    languages: &[Language],
    tasks: &[String],
) {
    for item in &catalog.defaults {
        out.push(item.clone());
    }
    for language in languages {
        if let Some(items) = catalog.by_language.get(language_key(*language)) {
            out.extend(items.iter().cloned());
        }
    }
    for task in tasks {
        let key = task.trim().to_lowercase();
        if let Some(items) = catalog.by_task.get(&key) {
            out.extend(items.iter().cloned());
        }
    }
    normalize_with_aliases(out, &catalog.aliases);
}

fn normalize_with_aliases(items: &mut [String], aliases: &BTreeMap<String, String>) {
    for item in items.iter_mut() {
        let mut current = item.clone();
        for _ in 0..8 {
            let Some(next) = aliases.get(&current) else {
                break;
            };
            if next == &current {
                break;
            }
            current = next.clone();
        }
        *item = current;
    }
}

fn language_key(lang: Language) -> &'static str {
    match lang {
        Language::C => "c",
        Language::Rust => "rust",
        Language::Cpp => "cpp",
        Language::Go => "go",
        Language::Python => "python",
        Language::Typescript => "typescript",
    }
}

fn language_rank(lang: &Language) -> usize {
    match lang {
        Language::C => 0,
        Language::Rust => 1,
        Language::Cpp => 2,
        Language::Go => 3,
        Language::Python => 4,
        Language::Typescript => 5,
    }
}

fn dedup_preserving_order(items: &[String]) -> Vec<String> {
    let mut seen = BTreeSet::new();
    let mut out = Vec::new();
    for item in items {
        if seen.insert(item.clone()) {
            out.push(item.clone());
        }
    }
    out
}

pub struct Catalogs {
    pub mcp_servers: BTreeSet<String>,
    pub skills: BTreeSet<String>,
    pub agents: BTreeSet<String>,
}

impl Catalogs {
    pub fn discover(global_root: &Path) -> Result<Self> {
        Ok(Self {
            mcp_servers: discover_mcp_servers(global_root)?,
            skills: discover_skill_ids(global_root)?,
            agents: discover_agent_ids(global_root)?,
        })
    }
}

fn discover_mcp_servers(global_root: &Path) -> Result<BTreeSet<String>> {
    let path = global_root.join("mcp/servers.toml");
    if !path.exists() {
        return Ok(BTreeSet::new());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_error(path.clone(), e))?;
    let parsed: toml::Value = toml::from_str(&raw).map_err(|source| SyncError::Toml {
        path: path.clone(),
        source,
    })?;
    let mut out = BTreeSet::new();
    if let Some(table) = parsed.as_table() {
        for key in table.keys() {
            out.insert(key.clone());
        }
    }
    Ok(out)
}

fn discover_skill_ids(global_root: &Path) -> Result<BTreeSet<String>> {
    let root = global_root.join("skills");
    discover_by_file_name(&root, "SKILL.md", true)
}

fn discover_agent_ids(global_root: &Path) -> Result<BTreeSet<String>> {
    let root = global_root.join("agents");
    discover_by_extension(&root, "md")
}

fn discover_by_file_name(
    root: &Path,
    needle: &str,
    use_parent_as_id: bool,
) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    if !root.exists() {
        return Ok(out);
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| io_error(dir.clone(), e))? {
            let entry = entry.map_err(|e| io_error(dir.clone(), e))?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.file_name().and_then(|x| x.to_str()) != Some(needle) {
                continue;
            }
            if use_parent_as_id
                && let Some(parent) = path.parent()
                && let Ok(relative) = parent.strip_prefix(root)
            {
                out.insert(normalize_rel(relative));
            }
        }
    }
    Ok(out)
}

fn discover_by_extension(root: &Path, extension: &str) -> Result<BTreeSet<String>> {
    let mut out = BTreeSet::new();
    if !root.exists() {
        return Ok(out);
    }
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        for entry in fs::read_dir(&dir).map_err(|e| io_error(dir.clone(), e))? {
            let entry = entry.map_err(|e| io_error(dir.clone(), e))?;
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|x| x.to_str()) != Some(extension) {
                continue;
            }
            if let Ok(relative) = path.strip_prefix(root) {
                let mut value = normalize_rel(relative);
                if value.ends_with(".md") {
                    value.truncate(value.len().saturating_sub(3));
                }
                out.insert(value);
            }
        }
    }
    Ok(out)
}

fn normalize_rel(path: &Path) -> String {
    let parts = path
        .components()
        .map(|c| c.as_os_str().to_string_lossy().to_string())
        .collect::<Vec<_>>();
    parts.join("/")
}

pub fn activation_manifest(manifest: &ProjectManifest) -> BTreeMap<&'static str, Vec<String>> {
    let mut out = BTreeMap::new();
    out.insert("mcp_servers", manifest.activation.mcp_servers.clone());
    out.insert("skills", manifest.activation.skills.clone());
    out.insert("agents", manifest.activation.agents.clone());
    out
}
