//! Compile-time embedded CodeCortex agent pack (skills, agents, hooks, rules).
//!
//! On first use the pack is extracted to
//! `$XDG_DATA_HOME/codecortex/agent-pack` (default
//! `~/.local/share/codecortex/agent-pack`) so path-based install can copy
//! hooks and rules into project trees without a source checkout.

use rust_embed::Embed;
use serde::Serialize;
use std::fs;
use std::io::{self, Write};
use std::path::{Path, PathBuf};

/// Relative layout expected by [`crate::agent_pack::pack_layout_valid`].
const MANIFEST_NAME: &str = "MANIFEST.json";

/// Embedded tree from repo `share/codecortex-agent-pack` (synced from plugin).
/// Note: do not use `#[exclude]` without rust-embed feature `include-exclude`.
#[derive(Embed)]
#[folder = "../../share/codecortex-agent-pack/"]
struct EmbeddedAgentPack;

/// How a pack root was obtained.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum PackSource {
    Override,
    Env,
    Plugin,
    Share,
    Cache,
    Embedded,
}

/// Status of the embedded pack and any on-disk cache.
#[derive(Debug, Clone, Serialize)]
pub struct EmbeddedPackStatus {
    pub embedded: bool,
    pub crate_version: String,
    pub content_hash: String,
    pub file_count: usize,
    pub cache_dir: String,
    pub cache_valid: bool,
    pub cache_manifest_version: Option<String>,
    pub cache_manifest_hash: Option<String>,
}

#[derive(Debug, Clone, Serialize, serde::Deserialize)]
struct PackManifest {
    crate_version: String,
    content_hash: String,
    file_count: usize,
}

/// Crate version baked into the binary (matches workspace package version).
pub fn pack_crate_version() -> &'static str {
    env!("CARGO_PKG_VERSION")
}

/// Number of files embedded in the binary.
pub fn embedded_file_count() -> usize {
    EmbeddedAgentPack::iter().count()
}

/// Whether the binary contains the agent pack tree.
pub fn has_embedded_pack() -> bool {
    embedded_file_count() > 0
        && EmbeddedAgentPack::iter().any(|p| p.starts_with("skills/"))
        && EmbeddedAgentPack::iter().any(|p| p.starts_with("cursor/"))
}

/// Deterministic content hash of all embedded paths + bytes (FNV-1a 64-bit hex).
pub fn pack_content_hash() -> String {
    let mut h: u64 = 0xcbf29ce484222325;
    let mut paths: Vec<String> = EmbeddedAgentPack::iter()
        .map(|p| p.to_string())
        .collect();
    paths.sort();
    for path in &paths {
        for b in path.as_bytes() {
            h ^= u64::from(*b);
            h = h.wrapping_mul(0x100000001b3);
        }
        if let Some(file) = EmbeddedAgentPack::get(path.as_str()) {
            for b in file.data.iter() {
                h ^= u64::from(*b);
                h = h.wrapping_mul(0x100000001b3);
            }
        }
    }
    format!("{h:016x}")
}

/// Default extract location: `$XDG_DATA_HOME/codecortex/agent-pack` or
/// `~/.local/share/codecortex/agent-pack`.
pub fn default_cache_dir() -> PathBuf {
    if let Ok(xdg) = std::env::var("XDG_DATA_HOME") {
        if !xdg.is_empty() {
            return PathBuf::from(xdg).join("codecortex/agent-pack");
        }
    }
    if let Some(home) = std::env::var_os("HOME") {
        return PathBuf::from(home).join(".local/share/codecortex/agent-pack");
    }
    PathBuf::from("/tmp/codecortex-agent-pack")
}

fn read_manifest(dir: &Path) -> Option<PackManifest> {
    let raw = fs::read_to_string(dir.join(MANIFEST_NAME)).ok()?;
    serde_json::from_str(&raw).ok()
}

fn write_manifest(dir: &Path, manifest: &PackManifest) -> io::Result<()> {
    let path = dir.join(MANIFEST_NAME);
    let body = serde_json::to_string_pretty(manifest)
        .map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))?;
    let mut f = fs::File::create(path)?;
    f.write_all(body.as_bytes())?;
    f.write_all(b"\n")?;
    Ok(())
}

/// True when cache has skills/ + cursor/ and manifest matches this binary.
pub fn cache_matches_binary(cache_dir: &Path) -> bool {
    if !cache_dir.join("skills").is_dir() || !cache_dir.join("cursor").is_dir() {
        return false;
    }
    let Some(m) = read_manifest(cache_dir) else {
        return false;
    };
    m.content_hash == pack_content_hash() && m.crate_version == pack_crate_version()
}

/// Status for CLI/doctor without extracting.
pub fn embedded_pack_status() -> EmbeddedPackStatus {
    let cache = default_cache_dir();
    let manifest = read_manifest(&cache);
    EmbeddedPackStatus {
        embedded: has_embedded_pack(),
        crate_version: pack_crate_version().to_string(),
        content_hash: pack_content_hash(),
        file_count: embedded_file_count(),
        cache_dir: cache.display().to_string(),
        cache_valid: cache_matches_binary(&cache),
        cache_manifest_version: manifest.as_ref().map(|m| m.crate_version.clone()),
        cache_manifest_hash: manifest.as_ref().map(|m| m.content_hash.clone()),
    }
}

/// Extract embedded pack to `dest`. When `force` is false and dest already
/// matches this binary, skip rewrite.
pub fn extract_embedded_pack(dest: &Path, force: bool) -> Result<PathBuf, String> {
    if !has_embedded_pack() {
        return Err(
            "binary has no embedded agent pack (build without share/codecortex-agent-pack?)"
                .to_string(),
        );
    }

    if !force && cache_matches_binary(dest) {
        return Ok(dest.to_path_buf());
    }

    if dest.exists() {
        // Remove previous extract so deleted pack files do not linger.
        fs::remove_dir_all(dest).map_err(|e| format!("clear pack cache {}: {e}", dest.display()))?;
    }
    fs::create_dir_all(dest).map_err(|e| format!("create pack cache {}: {e}", dest.display()))?;

    let mut written = 0usize;
    for path in EmbeddedAgentPack::iter() {
        let rel = path.as_ref();
        // Skip empty directory placeholders if any
        if rel.is_empty() || rel.ends_with('/') {
            continue;
        }
        let Some(file) = EmbeddedAgentPack::get(rel) else {
            continue;
        };
        let out = dest.join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("mkdir {}: {e}", parent.display()))?;
        }
        fs::write(&out, file.data.as_ref())
            .map_err(|e| format!("write {}: {e}", out.display()))?;
        #[cfg(unix)]
        if rel.ends_with(".sh") {
            use std::os::unix::fs::PermissionsExt;
            let mut perms = fs::metadata(&out)
                .map_err(|e| format!("stat {}: {e}", out.display()))?
                .permissions();
            perms.set_mode(0o755);
            fs::set_permissions(&out, perms)
                .map_err(|e| format!("chmod {}: {e}", out.display()))?;
        }
        written += 1;
    }

    if written == 0 {
        return Err("embedded pack extract wrote zero files".to_string());
    }
    if !dest.join("skills").is_dir() || !dest.join("cursor").is_dir() {
        return Err(format!(
            "extracted pack at {} missing skills/ or cursor/",
            dest.display()
        ));
    }

    let manifest = PackManifest {
        crate_version: pack_crate_version().to_string(),
        content_hash: pack_content_hash(),
        file_count: written,
    };
    write_manifest(dest, &manifest).map_err(|e| format!("write manifest: {e}"))?;

    Ok(dest.to_path_buf())
}

/// Ensure default cache exists and matches this binary; extract if needed.
pub fn ensure_extracted_pack() -> Result<PathBuf, String> {
    extract_embedded_pack(&default_cache_dir(), false)
}

/// Force re-extract to default cache (or `dest` when provided).
pub fn extract_pack_force(dest: Option<&Path>) -> Result<PathBuf, String> {
    let path = dest
        .map(Path::to_path_buf)
        .unwrap_or_else(default_cache_dir);
    extract_embedded_pack(&path, true)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn embedded_pack_has_skills_and_cursor() {
        assert!(
            has_embedded_pack(),
            "expected share/codecortex-agent-pack embedded (file_count={})",
            embedded_file_count()
        );
        assert!(embedded_file_count() > 10);
        assert!(!pack_content_hash().is_empty());
    }

    #[test]
    fn extract_and_cache_match() {
        let dir = TempDir::new().expect("tempdir");
        let dest = dir.path().join("pack");
        let out = extract_embedded_pack(&dest, true).expect("extract");
        assert_eq!(out, dest);
        assert!(dest.join("skills").is_dir());
        assert!(dest.join("cursor").is_dir());
        assert!(dest.join("agents").is_dir());
        assert!(dest.join(MANIFEST_NAME).is_file());
        assert!(cache_matches_binary(&dest));

        // Second extract without force is a no-op path
        let again = extract_embedded_pack(&dest, false).expect("re-extract skip");
        assert_eq!(again, dest);
    }

    #[test]
    fn force_reextract_rewrites_manifest() {
        let dir = TempDir::new().expect("tempdir");
        let dest = dir.path().join("pack");
        extract_embedded_pack(&dest, true).expect("extract");
        let m1 = fs::read_to_string(dest.join(MANIFEST_NAME)).unwrap();
        extract_embedded_pack(&dest, true).expect("force");
        let m2 = fs::read_to_string(dest.join(MANIFEST_NAME)).unwrap();
        assert_eq!(m1, m2);
    }
}
