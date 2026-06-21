use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};

use serde::{Deserialize, Serialize};

use crate::error::{Result, SyncError, io_error};

pub const PROJECT_MANIFEST_FILE: &str = ".ai-sync.toml";
pub const STATE_FILE: &str = ".ai-sync/state.json";
pub const KIT_FILE: &str = "instructionkit.toml";
pub const KIT_LOCK_FILE: &str = "instructionkit.lock.toml";
pub const KIT_LOCK_JSON_FILE: &str = "instructionkit.lock.json";

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectManifest {
    #[serde(default)]
    pub project_name: Option<String>,
    #[serde(default)]
    pub language_overrides: Vec<Language>,
    #[serde(default)]
    pub profiles: ProfilesConfig,
    #[serde(default)]
    pub activation: ActivationConfig,
    #[serde(default)]
    pub project_profile: ProjectProfileConfig,
    #[serde(default)]
    pub memory_bank: MemoryBankConfig,
    #[serde(default)]
    pub targets: TargetsConfig,
    #[serde(default)]
    pub provisioning: ProvisioningConfig,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
#[serde(rename_all = "lowercase")]
pub enum Language {
    C,
    Rust,
    Cpp,
    Go,
    Python,
    Typescript,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TargetsConfig {
    #[serde(default = "default_true")]
    pub cursor: bool,
    #[serde(default = "default_true")]
    pub zed: bool,
    #[serde(default = "default_true")]
    pub cli: bool,
    #[serde(default)]
    pub codex: bool,
    #[serde(default = "default_true")]
    pub grok: bool,
    #[serde(default)]
    pub hermes: bool,
    #[serde(default)]
    pub gemini: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProfilesConfig {
    #[serde(default)]
    pub selected: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ActivationConfig {
    #[serde(default)]
    pub mcp_servers: Vec<String>,
    #[serde(default)]
    pub skills: Vec<String>,
    #[serde(default)]
    pub agents: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ProjectProfileConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub structure: Vec<String>,
    #[serde(default)]
    pub tasks: Vec<String>,
    #[serde(default)]
    pub language_hints: Vec<Language>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MemoryBankConfig {
    #[serde(default)]
    pub enabled: bool,
    #[serde(default = "default_memory_bank_path")]
    pub path: String,
    #[serde(default = "default_true")]
    pub preserve_overrides: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ProvisioningConfig {
    #[serde(default)]
    pub strategy: ProvisionStrategy,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ProvisionStrategy {
    Symlink,
    Copy,
    #[default]
    Hybrid,
}

impl Default for TargetsConfig {
    fn default() -> Self {
        Self {
            cursor: true,
            zed: true,
            cli: true,
            codex: false,
            grok: true,
            hermes: false,
            gemini: false,
        }
    }
}

impl Default for ProvisioningConfig {
    fn default() -> Self {
        Self {
            strategy: ProvisionStrategy::Hybrid,
        }
    }
}

impl Default for MemoryBankConfig {
    fn default() -> Self {
        Self {
            enabled: false,
            path: default_memory_bank_path(),
            preserve_overrides: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ApplyState {
    pub backups: BTreeMap<String, String>,
    pub operations: Vec<AppliedOperation>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppliedOperation {
    pub destination: String,
    pub mode: AppliedMode,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum AppliedMode {
    Symlink,
    Copy,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstructionKitConfig {
    #[serde(default)]
    pub packages: Vec<InstructionPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstructionPackage {
    pub name: String,
    pub source: String,
    #[serde(default)]
    pub version: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct InstructionKitLock {
    #[serde(default)]
    pub resolved: Vec<ResolvedPackage>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResolvedPackage {
    pub name: String,
    pub source: String,
    pub transport: String,
    #[serde(default)]
    pub requested_version: Option<String>,
    pub resolved_ref: String,
    pub checksum_sha256: String,
    pub installed_path: String,
}

fn default_true() -> bool {
    true
}

fn default_memory_bank_path() -> String {
    ".cursor/rules/init_memory_bank.mdc".to_string()
}

pub fn load_project_manifest(project_root: &Path) -> Result<ProjectManifest> {
    let path = project_root.join(PROJECT_MANIFEST_FILE);
    if !path.exists() {
        return Ok(ProjectManifest::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_error(path.clone(), e))?;
    toml::from_str(&raw).map_err(|source| SyncError::Toml { path, source })
}

pub fn save_project_manifest(project_root: &Path, manifest: &ProjectManifest) -> Result<()> {
    let path = project_root.join(PROJECT_MANIFEST_FILE);
    let body = toml::to_string_pretty(manifest)?;
    fs::write(&path, body).map_err(|e| io_error(path, e))
}

pub fn load_state(project_root: &Path) -> Result<ApplyState> {
    let path = project_root.join(STATE_FILE);
    if !path.exists() {
        return Ok(ApplyState::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_error(path.clone(), e))?;
    serde_json::from_str(&raw).map_err(|source| SyncError::Json { path, source })
}

pub fn save_state(project_root: &Path, state: &ApplyState) -> Result<()> {
    let path = project_root.join(STATE_FILE);
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(parent.to_path_buf(), e))?;
    }
    let raw = serde_json::to_string_pretty(state)
        .map_err(|e| SyncError::InvalidConfig(format!("state serialization error: {e}")))?;
    fs::write(&path, raw).map_err(|e| io_error(path, e))
}

pub fn load_instructionkit(project_root: &Path) -> Result<InstructionKitConfig> {
    let path = project_root.join(KIT_FILE);
    if !path.exists() {
        return Ok(InstructionKitConfig::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_error(path.clone(), e))?;
    toml::from_str(&raw).map_err(|source| SyncError::Toml { path, source })
}

pub fn save_instructionkit(project_root: &Path, cfg: &InstructionKitConfig) -> Result<()> {
    let path = project_root.join(KIT_FILE);
    let body = toml::to_string_pretty(cfg)?;
    fs::write(&path, body).map_err(|e| io_error(path, e))
}

pub fn save_instructionkit_lock(project_root: &Path, lock: &InstructionKitLock) -> Result<PathBuf> {
    let path = project_root.join(KIT_LOCK_FILE);
    let body = toml::to_string_pretty(lock)?;
    fs::write(&path, body).map_err(|e| io_error(path.clone(), e))?;
    Ok(path)
}

pub fn load_instructionkit_lock(project_root: &Path) -> Result<InstructionKitLock> {
    let path = project_root.join(KIT_LOCK_FILE);
    if !path.exists() {
        return Ok(InstructionKitLock::default());
    }
    let raw = fs::read_to_string(&path).map_err(|e| io_error(path.clone(), e))?;
    toml::from_str(&raw).map_err(|source| SyncError::Toml { path, source })
}

pub fn save_instructionkit_lock_json(
    project_root: &Path,
    lock: &InstructionKitLock,
    output: Option<&Path>,
) -> Result<PathBuf> {
    let path = output
        .map(PathBuf::from)
        .unwrap_or_else(|| project_root.join(KIT_LOCK_JSON_FILE));
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| io_error(parent.to_path_buf(), e))?;
    }
    let raw = serde_json::to_string_pretty(lock)
        .map_err(|e| SyncError::InvalidConfig(format!("lock json serialization error: {e}")))?;
    fs::write(&path, raw).map_err(|e| io_error(path.clone(), e))?;
    Ok(path)
}
