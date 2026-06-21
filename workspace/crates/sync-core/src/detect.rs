use std::collections::BTreeSet;
use std::path::Path;

use crate::config::{Language, ProjectManifest};

pub fn detect_languages(project_root: &Path, manifest: &ProjectManifest) -> Vec<Language> {
    detect_languages_with_index(project_root, manifest, &[])
}

/// Enhanced for Phase 2 bridge: accepts additional languages detected from CodeCortex index (ProjectProfile).
/// Merges FS manifest detection with index-provided langs and manifest hints for autoconfig.
pub fn detect_languages_with_index(
    project_root: &Path,
    manifest: &ProjectManifest,
    index_langs: &[String],
) -> Vec<Language> {
    let mut langs: BTreeSet<&'static str> = BTreeSet::new();
    if project_root.join("Cargo.toml").exists() {
        langs.insert("rust");
    }
    if project_root.join("go.mod").exists() {
        langs.insert("go");
    }
    if project_root.join("pyproject.toml").exists()
        || project_root.join("requirements.txt").exists()
        || project_root.join("setup.py").exists()
    {
        langs.insert("python");
    }
    if project_root.join("CMakeLists.txt").exists()
        || project_root.join("compile_commands.json").exists()
    {
        langs.insert("cpp");
    }
    if project_root.join("package.json").exists() || project_root.join("tsconfig.json").exists() {
        langs.insert("typescript");
    }
    if project_root.join("Makefile").exists()
        || project_root.join("CMakeLists.txt").exists()
        || project_root.join("compile_commands.json").exists()
    {
        langs.insert("c");
    }

    // Phase 2: merge from indexed project profile (e.g. via CodeCortex ProjectProfile)
    for l in index_langs {
        let key = l.to_lowercase();
        if ["rust","go","python","cpp","c","typescript","javascript"].contains(&key.as_str()) {
            langs.insert(Box::leak(key.into_boxed_str()));
        }
    }

    for override_lang in &manifest.language_overrides {
        match override_lang {
            Language::C => {
                langs.insert("c");
            }
            Language::Rust => {
                langs.insert("rust");
            }
            Language::Cpp => {
                langs.insert("cpp");
            }
            Language::Go => {
                langs.insert("go");
            }
            Language::Python => {
                langs.insert("python");
            }
            Language::Typescript => {
                langs.insert("typescript");
            }
        }
    }
    for hinted_lang in &manifest.project_profile.language_hints {
        match hinted_lang {
            Language::C => {
                langs.insert("c");
            }
            Language::Rust => {
                langs.insert("rust");
            }
            Language::Cpp => {
                langs.insert("cpp");
            }
            Language::Go => {
                langs.insert("go");
            }
            Language::Python => {
                langs.insert("python");
            }
            Language::Typescript => {
                langs.insert("typescript");
            }
        }
    }

    langs
        .into_iter()
        .map(|name| match name {
            "c" => Language::C,
            "rust" => Language::Rust,
            "cpp" => Language::Cpp,
            "go" => Language::Go,
            "python" => Language::Python,
            _ => Language::Typescript,
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use std::fs;

    use tempfile::TempDir;

    use crate::config::ProjectManifest;

    use super::detect_languages;

    #[test]
    fn detects_rust_from_manifest() {
        let temp = TempDir::new().expect("temp dir");
        fs::write(
            temp.path().join("Cargo.toml"),
            "[package]\nname='x'\nversion='0.1.0'\n",
        )
        .expect("write");
        let manifest = ProjectManifest::default();
        let langs = detect_languages(temp.path(), &manifest);
        assert_eq!(langs.len(), 1);
    }
}
