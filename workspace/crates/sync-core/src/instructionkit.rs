use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

use crate::config::{
    InstructionKitConfig, InstructionKitLock, InstructionPackage, ResolvedPackage,
    load_instructionkit, load_instructionkit_lock, save_instructionkit, save_instructionkit_lock,
    save_instructionkit_lock_json,
};
use crate::error::{Result, SyncError, io_error};
use reqwest::Url;
use sha2::{Digest, Sha256};

pub fn list_packages(project_root: &Path) -> Result<InstructionKitConfig> {
    load_instructionkit(project_root)
}

pub fn add_package(project_root: &Path, pkg: InstructionPackage) -> Result<()> {
    let mut cfg = load_instructionkit(project_root)?;
    if let Some(existing) = cfg.packages.iter_mut().find(|p| p.name == pkg.name) {
        *existing = pkg;
    } else {
        cfg.packages.push(pkg);
    }
    save_instructionkit(project_root, &cfg)
}

pub fn build_lock(project_root: &Path) -> Result<PathBuf> {
    let cfg = load_instructionkit(project_root)?;
    let previous_lock = load_instructionkit_lock(project_root)?;
    let cache_root = project_root.join(".instructionkit/cache");
    fs::create_dir_all(&cache_root).map_err(|e| io_error(cache_root.clone(), e))?;
    let previous_index = previous_lock_index(&previous_lock);

    let mut resolved = Vec::new();
    for pkg in cfg.packages {
        if let Some(existing) = previous_index.get(&lock_key(&pkg))
            && can_reuse_locked_package(project_root, existing, &pkg)?
        {
            resolved.push((*existing).clone());
            continue;
        }
        resolved.push(fetch_and_resolve(project_root, &cache_root, &pkg)?);
    }

    let lock = InstructionKitLock { resolved };
    save_instructionkit_lock(project_root, &lock)
}

pub fn install_package(project_root: &Path, pkg: InstructionPackage) -> Result<PathBuf> {
    add_package(project_root, pkg)?;
    build_lock(project_root)
}

pub fn export_lock_json(project_root: &Path, output: Option<&Path>) -> Result<PathBuf> {
    let lock = load_instructionkit_lock(project_root)?;
    save_instructionkit_lock_json(project_root, &lock, output)
}

fn fetch_and_resolve(
    project_root: &Path,
    cache_root: &Path,
    pkg: &InstructionPackage,
) -> Result<ResolvedPackage> {
    if let Some(source) = pkg.source.strip_prefix("git+") {
        return fetch_git_package(project_root, cache_root, pkg, source);
    }
    if let Some(source) = pkg.source.strip_prefix("registry+") {
        return fetch_registry_package(project_root, cache_root, pkg, source);
    }
    Err(SyncError::InvalidConfig(format!(
        "unsupported package source `{}` for {}. Use git+ or registry+",
        pkg.source, pkg.name
    )))
}

fn fetch_git_package(
    project_root: &Path,
    cache_root: &Path,
    pkg: &InstructionPackage,
    source: &str,
) -> Result<ResolvedPackage> {
    let (url, wanted_ref) = split_git_source(source, pkg.version.as_deref());
    let commit = resolve_git_commit(&url, wanted_ref.as_deref())?;
    let short_commit = &commit[0..std::cmp::min(12, commit.len())];
    let install_dir = cache_root.join(format!("{}-{}", pkg.name, short_commit));

    if install_dir.exists() {
        fs::remove_dir_all(&install_dir).map_err(|e| io_error(install_dir.clone(), e))?;
    }
    run_cmd(
        Command::new("git")
            .arg("clone")
            .arg("--depth")
            .arg("1")
            .arg(&url)
            .arg(&install_dir),
        "git clone",
    )?;
    if let Some(reference) = wanted_ref {
        run_cmd(
            Command::new("git")
                .arg("-C")
                .arg(&install_dir)
                .arg("fetch")
                .arg("--depth")
                .arg("1")
                .arg("origin")
                .arg(reference),
            "git fetch ref",
        )?;
        run_cmd(
            Command::new("git")
                .arg("-C")
                .arg(&install_dir)
                .arg("checkout")
                .arg("FETCH_HEAD"),
            "git checkout ref",
        )?;
    }

    let archive = cmd_output(
        Command::new("git")
            .arg("-C")
            .arg(&install_dir)
            .arg("archive")
            .arg("--format=tar")
            .arg("HEAD"),
        "git archive",
    )?;
    let checksum = sha256_hex(&archive);
    let relative_install = to_relative(project_root, &install_dir);

    Ok(ResolvedPackage {
        name: pkg.name.clone(),
        source: pkg.source.clone(),
        transport: "git".to_string(),
        requested_version: pkg.version.clone(),
        resolved_ref: commit,
        checksum_sha256: checksum,
        installed_path: relative_install.display().to_string(),
    })
}

fn fetch_registry_package(
    project_root: &Path,
    cache_root: &Path,
    pkg: &InstructionPackage,
    source: &str,
) -> Result<ResolvedPackage> {
    let version = pkg.version.clone().unwrap_or_else(|| "latest".to_string());
    validate_registry_template(source)?;
    let resolved_url = source
        .replace("{name}", &url_safe_component(&pkg.name))
        .replace("{version}", &url_safe_component(&version));
    let parsed_url = Url::parse(&resolved_url).map_err(|_| {
        SyncError::InvalidConfig(format!(
            "resolved registry URL is invalid for package {}: {resolved_url}",
            pkg.name
        ))
    })?;
    if parsed_url.scheme() != "https" && parsed_url.scheme() != "http" {
        return Err(SyncError::InvalidConfig(format!(
            "registry URL must use http/https scheme: {resolved_url}"
        )));
    }

    let response = reqwest::blocking::get(&resolved_url).map_err(|source| SyncError::Http {
        url: resolved_url.clone(),
        source,
    })?;
    let status = response.status();
    if !status.is_success() {
        return Err(SyncError::InvalidConfig(format!(
            "registry fetch for {} failed: {}",
            pkg.name, status
        )));
    }
    let bytes = response.bytes().map_err(|source| SyncError::Http {
        url: resolved_url.clone(),
        source,
    })?;
    let checksum = sha256_hex(&bytes);
    let install_dir = cache_root.join(format!("{}-{}", pkg.name, &checksum[..12]));
    fs::create_dir_all(&install_dir).map_err(|e| io_error(install_dir.clone(), e))?;
    let artifact = install_dir.join("package.bin");
    fs::write(&artifact, &bytes).map_err(|e| io_error(artifact.clone(), e))?;

    // Keep a lightweight manifest for reproducibility/debugging.
    let manifest_path = install_dir.join("fetched-from.txt");
    let manifest_body = format!(
        "name={}\nsource={}\nresolved_url={}\nversion={}\n",
        pkg.name, pkg.source, resolved_url, version
    );
    fs::write(&manifest_path, manifest_body).map_err(|e| io_error(manifest_path, e))?;

    let relative_install = install_dir
        .strip_prefix(project_root)
        .map(PathBuf::from)
        .unwrap_or(install_dir.clone());

    Ok(ResolvedPackage {
        name: pkg.name.clone(),
        source: pkg.source.clone(),
        transport: "registry".to_string(),
        requested_version: pkg.version.clone(),
        resolved_ref: resolved_url,
        checksum_sha256: checksum,
        installed_path: relative_install.display().to_string(),
    })
}

fn split_git_source(source: &str, cli_version: Option<&str>) -> (String, Option<String>) {
    if let Some((url, from_source_ref)) = source.split_once('#') {
        return (url.to_string(), Some(from_source_ref.to_string()));
    }
    (source.to_string(), cli_version.map(ToString::to_string))
}

fn validate_registry_template(template: &str) -> Result<()> {
    let normalized = template
        .replace("{name}", "name")
        .replace("{version}", "version");
    let parsed = Url::parse(&normalized).map_err(|_| {
        SyncError::InvalidConfig(format!(
            "registry template must be absolute URL (http/https): {template}"
        ))
    })?;
    if parsed.scheme() != "https" && parsed.scheme() != "http" {
        return Err(SyncError::InvalidConfig(format!(
            "registry template must use http/https: {template}"
        )));
    }
    if parsed.host_str().is_none() {
        return Err(SyncError::InvalidConfig(format!(
            "registry template must include host: {template}"
        )));
    }
    let has_name = template.contains("{name}");
    let has_version = template.contains("{version}");
    if !has_name || !has_version {
        return Err(SyncError::InvalidConfig(format!(
            "registry template must contain both {{name}} and {{version}} placeholders: {template}"
        )));
    }
    let mut cursor = template;
    while let Some(start) = cursor.find('{') {
        let right = &cursor[start + 1..];
        let end = right.find('}').ok_or_else(|| {
            SyncError::InvalidConfig(format!(
                "malformed placeholder in registry template: {template}"
            ))
        })?;
        let token = &right[..end];
        if token != "name" && token != "version" {
            return Err(SyncError::InvalidConfig(format!(
                "unsupported placeholder {{{token}}} in registry template: {template}"
            )));
        }
        cursor = &right[end + 1..];
    }
    Ok(())
}

fn url_safe_component(value: &str) -> String {
    let encoded: String = url::form_urlencoded::byte_serialize(value.as_bytes()).collect();
    encoded
}

fn resolve_git_commit(url: &str, reference: Option<&str>) -> Result<String> {
    let target = reference.unwrap_or("HEAD");
    let output = cmd_output(
        Command::new("git").arg("ls-remote").arg(url).arg(target),
        "git ls-remote",
    )?;
    let first_line = output
        .split(|b| *b == b'\n')
        .find(|line| !line.is_empty())
        .ok_or_else(|| {
            SyncError::InvalidConfig(format!("cannot resolve git ref `{target}` for {url}"))
        })?;
    let line = String::from_utf8_lossy(first_line);
    let commit = line
        .split_whitespace()
        .next()
        .ok_or_else(|| SyncError::InvalidConfig(format!("invalid ls-remote output for {url}")))?;
    Ok(commit.to_string())
}

fn previous_lock_index(lock: &InstructionKitLock) -> BTreeMap<String, &ResolvedPackage> {
    let mut map = BTreeMap::new();
    for p in &lock.resolved {
        let key = format!("{}::{}", p.name, p.source);
        map.insert(key, p);
    }
    map
}

fn lock_key(pkg: &InstructionPackage) -> String {
    format!("{}::{}", pkg.name, pkg.source)
}

fn can_reuse_locked_package(
    project_root: &Path,
    existing: &ResolvedPackage,
    pkg: &InstructionPackage,
) -> Result<bool> {
    if existing.requested_version != pkg.version {
        return Ok(false);
    }
    let installed_path = project_root.join(&existing.installed_path);
    if !installed_path.exists() {
        return Ok(false);
    }

    let actual_checksum = match existing.transport.as_str() {
        "registry" => {
            let bin = installed_path.join("package.bin");
            if !bin.exists() {
                return Ok(false);
            }
            let bytes = fs::read(&bin).map_err(|e| io_error(bin, e))?;
            sha256_hex(&bytes)
        }
        "git" => {
            let archive = cmd_output(
                Command::new("git")
                    .arg("-C")
                    .arg(&installed_path)
                    .arg("archive")
                    .arg("--format=tar")
                    .arg("HEAD"),
                "git archive (reuse-check)",
            )?;
            sha256_hex(&archive)
        }
        _ => return Ok(false),
    };
    Ok(actual_checksum == existing.checksum_sha256)
}

fn run_cmd(cmd: &mut Command, label: &str) -> Result<()> {
    let output = cmd.output().map_err(|e| SyncError::CommandFailed {
        command: label.to_string(),
        message: e.to_string(),
    })?;
    if output.status.success() {
        return Ok(());
    }
    Err(SyncError::CommandFailed {
        command: label.to_string(),
        message: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

fn cmd_output(cmd: &mut Command, label: &str) -> Result<Vec<u8>> {
    let output = cmd.output().map_err(|e| SyncError::CommandFailed {
        command: label.to_string(),
        message: e.to_string(),
    })?;
    if output.status.success() {
        return Ok(output.stdout);
    }
    Err(SyncError::CommandFailed {
        command: label.to_string(),
        message: String::from_utf8_lossy(&output.stderr).to_string(),
    })
}

fn sha256_hex(data: &[u8]) -> String {
    let mut hasher = Sha256::new();
    hasher.update(data);
    format!("{:x}", hasher.finalize())
}

fn to_relative(project_root: &Path, absolute: &Path) -> PathBuf {
    absolute
        .strip_prefix(project_root)
        .map(PathBuf::from)
        .unwrap_or_else(|_| absolute.to_path_buf())
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use crate::config::{InstructionPackage, ResolvedPackage};

    use super::{
        can_reuse_locked_package, sha256_hex, split_git_source, validate_registry_template,
    };

    #[test]
    fn split_git_source_prefers_fragment_ref() {
        let (url, r) = split_git_source("https://example/repo.git#main", Some("ignored"));
        assert_eq!(url, "https://example/repo.git");
        assert_eq!(r.as_deref(), Some("main"));
    }

    #[test]
    fn split_git_source_uses_cli_version_when_no_fragment() {
        let (url, r) = split_git_source("https://example/repo.git", Some("v1.0.0"));
        assert_eq!(url, "https://example/repo.git");
        assert_eq!(r.as_deref(), Some("v1.0.0"));
    }

    #[test]
    fn sha256_hex_is_stable() {
        assert_eq!(
            sha256_hex(b"instructionkit"),
            "73b37e5ae6ceec6fe9389ae08628b8760c5ef4e40b0e891201ea757cb87c0812"
        );
    }

    #[test]
    fn registry_template_validation_accepts_expected_shape() {
        assert!(
            validate_registry_template("https://registry.example/pkg/{name}/{version}.bin").is_ok()
        );
    }

    #[test]
    fn registry_template_validation_rejects_unknown_placeholders() {
        let err = validate_registry_template("https://r.example/{name}/{sha}.bin");
        assert!(err.is_err());
    }

    #[test]
    fn registry_template_validation_rejects_missing_version_placeholder() {
        let err = validate_registry_template("https://r.example/{name}/artifact.bin");
        assert!(err.is_err());
    }

    #[test]
    fn partial_reuse_for_registry_package_when_checksum_matches() {
        let temp = TempDir::new().expect("temp");
        let project = temp.path();
        let install_dir = project.join(".instructionkit/cache/demo-123");
        fs::create_dir_all(&install_dir).expect("mkdir");
        let bytes = b"artifact bytes";
        fs::write(install_dir.join("package.bin"), bytes).expect("write");
        let checksum = sha256_hex(bytes);

        let pkg = InstructionPackage {
            name: "demo".to_string(),
            source: "registry+https://registry.example/{name}/{version}.bin".to_string(),
            version: Some("1.0.0".to_string()),
        };
        let resolved = ResolvedPackage {
            name: "demo".to_string(),
            source: pkg.source.clone(),
            transport: "registry".to_string(),
            requested_version: Some("1.0.0".to_string()),
            resolved_ref: "https://registry.example/demo/1.0.0.bin".to_string(),
            checksum_sha256: checksum,
            installed_path: ".instructionkit/cache/demo-123".to_string(),
        };
        let reusable = can_reuse_locked_package(project, &resolved, &pkg).expect("reuse check");
        assert!(reusable);
    }
}
