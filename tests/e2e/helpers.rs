//! E2E Test Helper Utilities
//!
//! Provides isolated workspace management, temporary directory setup, fixture file generation,
//! and standard assertion utilities for E2E testing across all 11 CodeCortex crates.

use cortex_core::{FreshnessReport, IndexFreshness, Language};
use std::fs;
use std::path::{Path, PathBuf};
use tempfile::{TempDir, tempdir};

/// Isolated test workspace managing temporary files and environment settings.
pub struct TestWorkspace {
    temp_dir: TempDir,
    root_path: PathBuf,
}

impl TestWorkspace {
    /// Creates a new isolated test workspace.
    pub fn new() -> Self {
        let temp_dir = tempdir().expect("Failed to create temporary directory for test workspace");
        let root_path = temp_dir.path().to_path_buf();
        Self {
            temp_dir,
            root_path,
        }
    }

    /// Returns the absolute path to the workspace root.
    pub fn path(&self) -> &Path {
        &self.root_path
    }

    /// Creates a sub-directory inside the workspace.
    pub fn create_dir(&self, rel_path: impl AsRef<Path>) -> PathBuf {
        let full_path = self.root_path.join(rel_path);
        fs::create_dir_all(&full_path).expect("Failed to create directory in test workspace");
        full_path
    }

    /// Writes content to a file at the given relative path within the workspace.
    pub fn write_file(&self, rel_path: impl AsRef<Path>, content: &str) -> PathBuf {
        let full_path = self.root_path.join(rel_path);
        if let Some(parent) = full_path.parent() {
            fs::create_dir_all(parent).expect("Failed to create parent directories");
        }
        fs::write(&full_path, content).expect("Failed to write test file");
        full_path
    }

    /// Reads content from a file at the given relative path.
    pub fn read_file(&self, rel_path: impl AsRef<Path>) -> String {
        let full_path = self.root_path.join(rel_path);
        fs::read_to_string(&full_path).expect("Failed to read file from workspace")
    }

    /// Populates the workspace with a sample multi-language project fixture.
    pub fn populate_sample_project(&self) {
        // Rust sample file
        self.write_file(
            "src/main.rs",
            r#"fn main() {
    println!("Hello CodeCortex!");
}

fn add(a: i32, b: i32) -> i32 {
    if a > 0 {
        a + b
    } else {
        b
    }
}
"#,
        );

        // Python sample file
        self.write_file(
            "src/utils.py",
            r#"def calculate_sum(a, b):
    if a is None or b is None:
        return 0
    return a + b

class Helper:
    def __init__(self, name):
        self.name = name
"#,
        );

        // Go sample file
        self.write_file(
            "src/service.go",
            r#"package main

import "fmt"

func Greet(name string) string {
    return fmt.Sprintf("Hello %s", name)
}
"#,
        );

        // TypeScript sample file
        self.write_file(
            "src/index.ts",
            r#"export interface User {
    id: string;
    name: string;
}

export function getUserName(user: User): string {
    return user.name ?? "Anonymous";
}
"#,
        );

        // Cortexignore sample file
        self.write_file(".cortexignore", "target/\n*.log\nnode_modules/\n");
    }
}

impl Default for TestWorkspace {
    fn default() -> Self {
        Self::new()
    }
}

/// Asserts that graph and vector freshness match the expected state symmetrically.
pub fn assert_freshness_symmetry(report: &FreshnessReport, expected: IndexFreshness) {
    assert_eq!(
        report.graph_freshness, expected,
        "Graph freshness asymmetry! Expected {:?}, got {:?}",
        expected, report.graph_freshness
    );
    assert_eq!(
        report.vector_freshness, expected,
        "Vector freshness asymmetry! Expected {:?}, got {:?}",
        expected, report.vector_freshness
    );
}

/// Helper function to detect standard supported file extensions.
pub fn extension_for_language(lang: Language) -> &'static str {
    match lang {
        Language::Rust => "rs",
        Language::Python => "py",
        Language::Go => "go",
        Language::TypeScript => "ts",
        Language::JavaScript => "js",
        Language::C => "c",
        Language::Cpp => "cpp",
        Language::Java => "java",
        Language::Php => "php",
        Language::Ruby => "rb",
        Language::Kotlin => "kt",
        Language::Swift => "swift",
        Language::Json => "json",
        Language::Bash => "sh",
    }
}
