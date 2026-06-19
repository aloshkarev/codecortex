//! Path scope filters for analysis queries (include/exclude paths, files, globs).

use crate::{CortexError, Result};
use globset::Glob;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AnalyzePathFilters {
    pub include_paths: Vec<String>,
    pub include_files: Vec<String>,
    pub include_globs: Vec<String>,
    pub exclude_paths: Vec<String>,
    pub exclude_files: Vec<String>,
    pub exclude_globs: Vec<String>,
}

impl AnalyzePathFilters {
    pub fn is_empty(&self) -> bool {
        self.include_paths.is_empty()
            && self.include_files.is_empty()
            && self.include_globs.is_empty()
            && self.exclude_paths.is_empty()
            && self.exclude_files.is_empty()
            && self.exclude_globs.is_empty()
    }

    pub fn has_includes(&self) -> bool {
        !(self.include_paths.is_empty()
            && self.include_files.is_empty()
            && self.include_globs.is_empty())
    }

    pub fn validate(&self) -> Result<()> {
        for pattern in self.include_globs.iter().chain(self.exclude_globs.iter()) {
            Glob::new(pattern).map_err(|e| {
                CortexError::InvalidArgument(format!("invalid glob pattern '{}': {}", pattern, e))
            })?;
        }
        Ok(())
    }

    pub fn matches_path(&self, candidate: &str) -> bool {
        if self.is_empty() {
            return true;
        }

        let candidate = normalize_path(candidate);
        let include_match = if self.has_includes() {
            self.include_paths
                .iter()
                .any(|p| path_prefix_match(candidate.as_str(), p.as_str()))
                || self
                    .include_files
                    .iter()
                    .any(|f| file_match(candidate.as_str(), f.as_str()))
                || self
                    .include_globs
                    .iter()
                    .any(|g| glob_match(candidate.as_str(), g.as_str()))
        } else {
            true
        };

        if !include_match {
            return false;
        }

        let excluded = self
            .exclude_paths
            .iter()
            .any(|p| path_prefix_match(candidate.as_str(), p.as_str()))
            || self
                .exclude_files
                .iter()
                .any(|f| file_match(candidate.as_str(), f.as_str()))
            || self
                .exclude_globs
                .iter()
                .any(|g| glob_match(candidate.as_str(), g.as_str()));

        !excluded
    }

    pub fn is_excluded_path(&self, candidate: &str) -> bool {
        let candidate = normalize_path(candidate);
        self.exclude_paths
            .iter()
            .any(|p| path_prefix_match(candidate.as_str(), p.as_str()))
            || self
                .exclude_files
                .iter()
                .any(|f| file_match(candidate.as_str(), f.as_str()))
            || self
                .exclude_globs
                .iter()
                .any(|g| glob_match(candidate.as_str(), g.as_str()))
    }

    pub fn matches_any_path<'a, I>(&self, paths: I) -> bool
    where
        I: IntoIterator<Item = &'a str>,
    {
        if self.is_empty() {
            return true;
        }
        let mut saw_any_path = false;
        let mut saw_include = false;
        for path in paths {
            saw_any_path = true;
            let normalized_path = normalize_path(path);
            if !self.exclude_paths.is_empty()
                && self
                    .exclude_paths
                    .iter()
                    .any(|p| path_prefix_match(normalized_path.as_str(), p.as_str()))
            {
                return false;
            }
            if !self.exclude_files.is_empty()
                && self
                    .exclude_files
                    .iter()
                    .any(|f| file_match(normalized_path.as_str(), f.as_str()))
            {
                return false;
            }
            if !self.exclude_globs.is_empty()
                && self
                    .exclude_globs
                    .iter()
                    .any(|g| glob_match(normalized_path.as_str(), g.as_str()))
            {
                return false;
            }

            if !self.has_includes() || self.matches_path(normalized_path.as_str()) {
                saw_include = true;
            }
        }

        if self.has_includes() && !saw_any_path {
            return false;
        }
        if self.has_includes() {
            saw_include
        } else {
            true
        }
    }
}

fn normalize_path(path: &str) -> String {
    path.replace('\\', "/")
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string()
}

fn path_prefix_match(candidate: &str, filter: &str) -> bool {
    let candidate = normalize_path(candidate);
    let filter = normalize_path(filter);
    if filter.is_empty() {
        return true;
    }
    if candidate == filter || candidate.starts_with(format!("{filter}/").as_str()) {
        return true;
    }
    let seg = format!("/{filter}/");
    candidate.contains(seg.as_str()) || candidate.ends_with(format!("/{filter}").as_str())
}

fn file_match(candidate: &str, file_filter: &str) -> bool {
    let candidate = normalize_path(candidate);
    let file_filter = normalize_path(file_filter);
    if file_filter.is_empty() {
        return false;
    }
    if file_filter.contains('/') {
        candidate == file_filter || candidate.ends_with(format!("/{file_filter}").as_str())
    } else {
        Path::new(candidate.as_str())
            .file_name()
            .and_then(|name| name.to_str())
            .map(|name| name == file_filter)
            .unwrap_or(false)
    }
}

fn glob_match(candidate: &str, pattern: &str) -> bool {
    let candidate = normalize_path(candidate);
    let Ok(glob) = Glob::new(pattern) else {
        return false;
    };
    glob.compile_matcher().is_match(candidate.as_str())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn analyze_path_filters_include_exclude_precedence() {
        let filters = AnalyzePathFilters {
            include_paths: vec!["src".to_string()],
            include_files: Vec::new(),
            include_globs: vec!["**/*.rs".to_string()],
            exclude_paths: vec!["src/generated".to_string()],
            exclude_files: vec!["src/lib.rs".to_string()],
            exclude_globs: vec!["**/*_test.rs".to_string()],
        };

        assert!(filters.matches_path("src/main.rs"));
        assert!(!filters.matches_path("src/generated/schema.rs"));
        assert!(!filters.matches_path("src/lib.rs"));
        assert!(!filters.matches_path("src/auth/user_test.rs"));
        assert!(!filters.matches_path("docs/README.md"));
    }

    #[test]
    fn analyze_path_filters_file_name_match_works() {
        let filters = AnalyzePathFilters {
            include_paths: Vec::new(),
            include_files: vec!["main.rs".to_string()],
            include_globs: Vec::new(),
            exclude_paths: Vec::new(),
            exclude_files: Vec::new(),
            exclude_globs: Vec::new(),
        };
        assert!(filters.matches_path("/tmp/repo/src/main.rs"));
        assert!(!filters.matches_path("/tmp/repo/src/lib.rs"));
    }

    #[test]
    fn analyze_path_filters_validate_glob() {
        let filters = AnalyzePathFilters {
            include_paths: Vec::new(),
            include_files: Vec::new(),
            include_globs: vec!["[".to_string()],
            exclude_paths: Vec::new(),
            exclude_files: Vec::new(),
            exclude_globs: Vec::new(),
        };
        assert!(filters.validate().is_err());
    }

    #[test]
    fn analyze_path_filters_matches_any_path_normalizes_exclusions() {
        let filters = AnalyzePathFilters {
            include_paths: vec!["src".to_string()],
            include_files: Vec::new(),
            include_globs: Vec::new(),
            exclude_paths: vec!["./src/generated/".to_string()],
            exclude_files: vec!["./src\\lib.rs".to_string()],
            exclude_globs: vec!["src/**/ignored_*.rs".to_string()],
        };

        assert!(!filters.matches_any_path(["src\\generated\\schema.rs"].iter().copied()));
        assert!(!filters.matches_any_path([".\\src\\lib.rs"].iter().copied()));
        assert!(!filters.matches_any_path(["./src/mod/ignored_test.rs"].iter().copied()));
        assert!(filters.matches_any_path(["./src/main.rs"].iter().copied()));
    }
}
