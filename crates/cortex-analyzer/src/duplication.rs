//! Code duplication detection for identifying repeated code blocks.
//!
//! This module provides:
//! - **Duplicate Block Detection**: Find similar code blocks
//! - **Token-based Comparison**: Language-agnostic comparison
//! - **Similarity Scoring**: Measure code similarity

use crate::context::ProjectAnalysisContext;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};
use std::path::Path;
use std::sync::{Arc, Mutex, OnceLock};

type ProjectDupCacheKey = (usize, usize, usize, u64, bool, bool);

fn project_wide_dup_cache() -> &'static Mutex<HashMap<ProjectDupCacheKey, Arc<Vec<DuplicateBlock>>>>
{
    static CACHE: OnceLock<Mutex<HashMap<ProjectDupCacheKey, Arc<Vec<DuplicateBlock>>>>> =
        OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn duplication_config_key(config: &DuplicationConfig) -> (usize, usize, u64, bool, bool) {
    (
        config.min_lines,
        config.min_tokens,
        config.similarity_threshold.to_bits(),
        config.ignore_whitespace,
        config.normalize_identifiers,
    )
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum SourceLanguage {
    Python,
    Ruby,
    Php,
    Shell,
    Json,
    Unknown,
}

impl SourceLanguage {
    fn from_file_path(path: &str) -> Self {
        let ext = Path::new(path)
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.to_ascii_lowercase());
        match ext.as_deref() {
            Some("py") => Self::Python,
            Some("rb") => Self::Ruby,
            Some("php") => Self::Php,
            Some("sh") | Some("bash") | Some("zsh") => Self::Shell,
            Some("json") => Self::Json,
            _ => Self::Unknown,
        }
    }
}

fn is_comment_line(trimmed: &str, lang: SourceLanguage) -> bool {
    if trimmed.starts_with("//")
        || trimmed.starts_with("/*")
        || trimmed.starts_with('*')
        || trimmed.starts_with("<!--")
    {
        return true;
    }
    matches!(
        lang,
        SourceLanguage::Python | SourceLanguage::Ruby | SourceLanguage::Php | SourceLanguage::Shell
    ) && trimmed.starts_with('#')
}

/// A detected code duplicate
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicateBlock {
    /// First occurrence location
    pub location1: CodeLocation,
    /// Second occurrence location
    pub location2: CodeLocation,
    /// Similarity score (0.0 - 1.0)
    pub similarity: f64,
    /// Number of duplicated lines
    pub line_count: usize,
    /// The duplicated code snippet
    pub snippet: String,
}

/// Location of code in a file
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CodeLocation {
    /// File path
    pub file_path: String,
    /// Start line (1-indexed)
    pub start_line: usize,
    /// End line (1-indexed)
    pub end_line: usize,
}

/// Configuration for duplication detection
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuplicationConfig {
    /// Minimum lines to consider as duplicate
    pub min_lines: usize,
    /// Minimum tokens to consider as duplicate
    pub min_tokens: usize,
    /// Similarity threshold (0.0 - 1.0)
    pub similarity_threshold: f64,
    /// Whether to ignore whitespace differences
    pub ignore_whitespace: bool,
    /// Whether to normalize identifiers
    pub normalize_identifiers: bool,
}

impl Default for DuplicationConfig {
    fn default() -> Self {
        Self {
            min_lines: 6,
            min_tokens: 50,
            similarity_threshold: 0.8,
            ignore_whitespace: true,
            normalize_identifiers: true,
        }
    }
}

/// Duplication detector
#[derive(Debug, Clone)]
pub struct DuplicationDetector {
    config: DuplicationConfig,
}

impl DuplicationDetector {
    /// Create a new detector with default configuration
    pub fn new() -> Self {
        Self {
            config: DuplicationConfig::default(),
        }
    }

    /// Create a detector with custom configuration
    pub fn with_config(config: DuplicationConfig) -> Self {
        Self { config }
    }

    /// Find duplicate code blocks in source files
    pub fn find_duplicates(&self, sources: &[(String, String)]) -> Vec<DuplicateBlock> {
        let mut duplicates = Vec::new();
        let mut all_blocks: Vec<(String, usize, usize, Vec<String>)> = Vec::new();

        for (file_path, source) in sources {
            let lang = SourceLanguage::from_file_path(file_path);
            let blocks = self.extract_blocks(source, lang);
            for (start, end, tokens) in blocks {
                all_blocks.push((file_path.clone(), start, end, tokens));
            }
        }

        for i in 0..all_blocks.len() {
            for j in (i + 1)..all_blocks.len() {
                let (file1, start1, end1, tokens1) = &all_blocks[i];
                let (file2, start2, end2, tokens2) = &all_blocks[j];

                let similarity = self.calculate_similarity(tokens1, tokens2);

                if similarity >= self.config.similarity_threshold {
                    let line_count = end1 - start1 + 1;
                    let snippet = tokens1.join(" ");

                    duplicates.push(DuplicateBlock {
                        location1: CodeLocation {
                            file_path: file1.clone(),
                            start_line: *start1,
                            end_line: *end1,
                        },
                        location2: CodeLocation {
                            file_path: file2.clone(),
                            start_line: *start2,
                            end_line: *end2,
                        },
                        similarity,
                        line_count,
                        snippet: if snippet.len() > 200 {
                            format!("{}...", &snippet[..200])
                        } else {
                            snippet
                        },
                    });
                }
            }
        }

        duplicates.sort_by(|a, b| {
            b.similarity
                .partial_cmp(&a.similarity)
                .unwrap_or(std::cmp::Ordering::Equal)
        });

        duplicates
    }

    /// Find duplicates within a single source file
    pub fn find_duplicates_in_file(&self, source: &str, file_path: &str) -> Vec<DuplicateBlock> {
        let lang = SourceLanguage::from_file_path(file_path);
        let blocks = self.extract_blocks(source, lang);
        let mut duplicates = Vec::new();

        for i in 0..blocks.len() {
            for j in (i + 1)..blocks.len() {
                let (start1, end1, tokens1) = &blocks[i];
                let (start2, end2, tokens2) = &blocks[j];

                let similarity = self.calculate_similarity(tokens1, tokens2);

                if similarity >= self.config.similarity_threshold {
                    let line_count = end1 - start1 + 1;
                    let snippet = tokens1.join(" ");

                    duplicates.push(DuplicateBlock {
                        location1: CodeLocation {
                            file_path: file_path.to_string(),
                            start_line: *start1,
                            end_line: *end1,
                        },
                        location2: CodeLocation {
                            file_path: file_path.to_string(),
                            start_line: *start2,
                            end_line: *end2,
                        },
                        similarity,
                        line_count,
                        snippet: if snippet.len() > 200 {
                            format!("{}...", &snippet[..200])
                        } else {
                            snippet
                        },
                    });
                }
            }
        }

        duplicates
    }

    /// Extract code blocks from source code
    fn extract_blocks(
        &self,
        source: &str,
        lang: SourceLanguage,
    ) -> Vec<(usize, usize, Vec<String>)> {
        let lines: Vec<&str> = source.lines().collect();
        let mut blocks = Vec::new();

        for window_size in self.config.min_lines..=lines.len().min(100) {
            for start in 0..=(lines.len() - window_size) {
                let end = start + window_size;
                let block_lines = &lines[start..end];

                if self.is_significant_block(block_lines, lang) {
                    let tokens = self.tokenize_block(block_lines, lang);
                    if tokens.len() >= self.config.min_tokens {
                        blocks.push((start + 1, end, tokens)); // 1-indexed
                    }
                }
            }
        }

        blocks
    }

    /// Check if a block contains significant code
    fn is_significant_block(&self, lines: &[&str], lang: SourceLanguage) -> bool {
        let mut code_line_count = 0;

        for line in lines {
            let trimmed = line.trim();

            if trimmed.is_empty() {
                continue;
            }

            if is_comment_line(trimmed, lang) {
                continue;
            }

            code_line_count += 1;
        }

        code_line_count >= self.config.min_lines / 2
    }

    /// Tokenize a code block for comparison
    fn tokenize_block(&self, lines: &[&str], lang: SourceLanguage) -> Vec<String> {
        let mut tokens = Vec::new();

        for line in lines {
            let trimmed = if self.config.ignore_whitespace {
                line.trim()
            } else {
                line
            };

            if trimmed.is_empty() {
                continue;
            }

            for token in self.tokenize_line(trimmed, lang) {
                let normalized = if self.config.normalize_identifiers {
                    self.normalize_token(&token)
                } else {
                    token
                };
                tokens.push(normalized);
            }
        }

        tokens
    }

    /// Tokenize a single line
    fn tokenize_line(&self, line: &str, lang: SourceLanguage) -> Vec<String> {
        let mut tokens = Vec::new();
        let mut current_token = String::new();

        for c in line.chars() {
            if matches!(
                lang,
                SourceLanguage::Python | SourceLanguage::Ruby | SourceLanguage::Php
            ) && c == '#'
            {
                break;
            }
            if c.is_whitespace() {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
            } else if c.is_alphanumeric() || c == '_' {
                current_token.push(c);
            } else {
                if !current_token.is_empty() {
                    tokens.push(current_token.clone());
                    current_token.clear();
                }
                tokens.push(c.to_string());
            }
        }

        if !current_token.is_empty() {
            tokens.push(current_token);
        }

        tokens
    }

    /// Normalize a token (replace identifiers with placeholders)
    fn normalize_token(&self, token: &str) -> String {
        if token
            .chars()
            .next()
            .is_some_and(|c| c.is_alphabetic() || c == '_')
        {
            let keywords = [
                "fn", "let", "const", "if", "else", "for", "while", "loop", "match", "return",
                "struct", "enum", "impl", "trait", "pub", "mod", "use", "def", "class", "import",
                "from", "as", "try", "except", "with", "function", "var", "const", "let", "async",
                "await", "new", "this", "fun", "val", "end",
            ];

            if keywords.contains(&token) {
                token.to_string()
            } else {
                // Replace identifiers with a placeholder
                "_ID_".to_string()
            }
        } else if token.chars().all(|c| c.is_numeric() || c == '.') {
            // Replace numbers with placeholder
            "_NUM_".to_string()
        } else {
            token.to_string()
        }
    }

    /// Calculate similarity between two token sequences
    fn calculate_similarity(&self, tokens1: &[String], tokens2: &[String]) -> f64 {
        if tokens1.is_empty() || tokens2.is_empty() {
            return 0.0;
        }

        let set1: HashSet<&str> = tokens1.iter().map(|s| s.as_str()).collect();
        let set2: HashSet<&str> = tokens2.iter().map(|s| s.as_str()).collect();

        let intersection = set1.intersection(&set2).count();
        let union = set1.union(&set2).count();

        if union == 0 {
            0.0
        } else {
            intersection as f64 / union as f64
        }
    }

    /// Calculate code duplication percentage
    pub fn duplication_percentage(&self, duplicates: &[DuplicateBlock], total_lines: usize) -> f64 {
        if total_lines == 0 {
            return 0.0;
        }

        let mut duplicated_lines: HashSet<(String, usize)> = HashSet::new();
        for d in duplicates {
            for line in d.location1.start_line..=d.location1.end_line {
                duplicated_lines.insert((d.location1.file_path.clone(), line));
            }
            for line in d.location2.start_line..=d.location2.end_line {
                duplicated_lines.insert((d.location2.file_path.clone(), line));
            }
        }
        (duplicated_lines.len() as f64 / total_lines as f64) * 100.0
    }

    /// Find exact duplicate lines
    pub fn find_duplicate_lines(
        &self,
        sources: &[(String, String)],
    ) -> Vec<(String, Vec<CodeLocation>)> {
        let mut line_occurrences: HashMap<String, Vec<CodeLocation>> = HashMap::new();

        for (file_path, source) in sources {
            let lang = SourceLanguage::from_file_path(file_path);
            for (i, line) in source.lines().enumerate() {
                let normalized = if self.config.ignore_whitespace {
                    line.trim().to_string()
                } else {
                    line.to_string()
                };

                if normalized.is_empty() || is_comment_line(normalized.as_str(), lang) {
                    continue;
                }

                line_occurrences
                    .entry(normalized)
                    .or_default()
                    .push(CodeLocation {
                        file_path: file_path.clone(),
                        start_line: i + 1,
                        end_line: i + 1,
                    });
            }
        }

        line_occurrences
            .into_iter()
            .filter(|(_, locations)| locations.len() > 1)
            .collect()
    }

    /// Detect duplicates across all source files known by project context.
    ///
    /// Results are cached per `(symbol-index identity, DuplicationConfig)` so callers that
    /// invoke this once per file (smell scan) do not re-read the whole project each time.
    pub fn detect_project_wide(&self, context: &ProjectAnalysisContext) -> Vec<DuplicateBlock> {
        let (cfg_lines, cfg_tokens, cfg_sim, cfg_ws, cfg_norm) =
            duplication_config_key(&self.config);
        let cache_key = (
            Arc::as_ptr(context.symbols_arc()) as usize,
            cfg_lines,
            cfg_tokens,
            cfg_sim,
            cfg_ws,
            cfg_norm,
        );
        if let Ok(cache) = project_wide_dup_cache().lock()
            && let Some(hit) = cache.get(&cache_key)
        {
            return hit.as_ref().clone();
        }
        let computed = Arc::new(self.detect_project_wide_uncached(context));
        if let Ok(mut cache) = project_wide_dup_cache().lock() {
            cache.insert(cache_key, computed.clone());
        }
        computed.as_ref().clone()
    }

    fn detect_project_wide_uncached(
        &self,
        context: &ProjectAnalysisContext,
    ) -> Vec<DuplicateBlock> {
        let mut file_paths: HashSet<String> = HashSet::new();
        for locations in context.symbols().definitions.values() {
            for location in locations {
                if !location.file_path.is_empty() {
                    file_paths.insert(location.file_path.clone());
                }
            }
        }

        let mut sources = Vec::new();
        for file_path in file_paths {
            if let Ok(content) = std::fs::read_to_string(&file_path) {
                sources.push((file_path, content));
            }
        }

        if sources.len() > 15 {
            let lsh = self.detect_project_wide_lsh(&sources);
            if !lsh.is_empty() {
                return lsh;
            }
        }

        let mut duplicates = self.find_duplicates(&sources);
        if duplicates.is_empty() {
            for (line, locations) in self.find_duplicate_lines(&sources) {
                if locations.len() < 2 {
                    continue;
                }
                for i in 0..locations.len() {
                    for j in (i + 1)..locations.len() {
                        if locations[i].file_path == locations[j].file_path {
                            continue;
                        }
                        duplicates.push(DuplicateBlock {
                            location1: locations[i].clone(),
                            location2: locations[j].clone(),
                            similarity: 1.0,
                            line_count: 1,
                            snippet: line.clone(),
                        });
                    }
                }
            }
        }
        duplicates.sort_by(|a, b| {
            a.location1
                .file_path
                .cmp(&b.location1.file_path)
                .then_with(|| a.location1.start_line.cmp(&b.location1.start_line))
                .then_with(|| a.location2.file_path.cmp(&b.location2.file_path))
                .then_with(|| a.location2.start_line.cmp(&b.location2.start_line))
        });
        duplicates.dedup_by(|a, b| {
            a.location1.file_path == b.location1.file_path
                && a.location1.start_line == b.location1.start_line
                && a.location1.end_line == b.location1.end_line
                && a.location2.file_path == b.location2.file_path
                && a.location2.start_line == b.location2.start_line
                && a.location2.end_line == b.location2.end_line
        });
        duplicates
    }

    /// MinHash+LSH clone detection for larger repos (delegates to [`crate::clones`]).
    fn detect_project_wide_lsh(&self, sources: &[(String, String)]) -> Vec<DuplicateBlock> {
        use crate::clones::{FunctionBody, find_clone_pairs, tokenize_body};

        let min_tokens = self.config.min_tokens.max(50);
        let mut bodies = Vec::new();
        for (path, content) in sources {
            let tokens = tokenize_body(content);
            if tokens.len() < min_tokens {
                continue;
            }
            bodies.push(FunctionBody {
                id: format!("{path}:body"),
                path: path.clone(),
                tokens,
            });
        }
        let pairs = find_clone_pairs(
            &bodies,
            min_tokens,
            self.config.similarity_threshold.max(0.85),
        );
        pairs
            .into_iter()
            .map(|pair| DuplicateBlock {
                location1: CodeLocation {
                    file_path: pair.path_a,
                    start_line: 1,
                    end_line: 1,
                },
                location2: CodeLocation {
                    file_path: pair.path_b,
                    start_line: 1,
                    end_line: 1,
                },
                similarity: pair.jaccard,
                line_count: min_tokens,
                snippet: String::new(),
            })
            .collect()
    }
}

impl Default for DuplicationDetector {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProjectSymbolIndex, SymbolLocation};
    use std::collections::HashMap;

    #[test]
    fn duplication_detector_new() {
        let detector = DuplicationDetector::new();
        assert_eq!(detector.config.min_lines, 6);
        assert_eq!(detector.config.similarity_threshold, 0.8);
    }

    #[test]
    fn duplication_detector_with_config() {
        let config = DuplicationConfig {
            min_lines: 10,
            similarity_threshold: 0.9,
            ..Default::default()
        };
        let detector = DuplicationDetector::with_config(config);
        assert_eq!(detector.config.min_lines, 10);
    }

    #[test]
    fn find_duplicates_in_file_empty() {
        let detector = DuplicationDetector::new();
        let source = "fn main() {}";
        let duplicates = detector.find_duplicates_in_file(source, "test.rs");
        assert!(duplicates.is_empty());
    }

    #[test]
    fn find_duplicates_no_match() {
        let detector = DuplicationDetector::new();
        let source = r#"
fn function_one() {
    println!("One");
}

fn function_two() {
    println!("Two");
}
"#;
        let duplicates = detector.find_duplicates_in_file(source, "test.rs");
        assert!(duplicates.is_empty() || duplicates.iter().all(|d| d.similarity < 0.9));
    }

    #[test]
    fn tokenize_line() {
        let detector = DuplicationDetector::new();
        let tokens = detector.tokenize_line("fn main() {", SourceLanguage::Unknown);
        assert!(tokens.contains(&"fn".to_string()));
        assert!(tokens.contains(&"main".to_string()));
    }

    #[test]
    fn normalize_token_identifier() {
        let detector = DuplicationDetector::new();
        assert_eq!(detector.normalize_token("my_variable"), "_ID_");
        assert_eq!(detector.normalize_token("fn"), "fn"); // keyword
    }

    #[test]
    fn normalize_token_number() {
        let detector = DuplicationDetector::new();
        assert_eq!(detector.normalize_token("42"), "_NUM_");
        assert_eq!(detector.normalize_token("3.14"), "_NUM_");
    }

    #[test]
    fn calculate_similarity_identical() {
        let detector = DuplicationDetector::new();
        let tokens1 = vec!["fn".to_string(), "main".to_string(), "(".to_string()];
        let tokens2 = vec!["fn".to_string(), "main".to_string(), "(".to_string()];
        let similarity = detector.calculate_similarity(&tokens1, &tokens2);
        assert!((similarity - 1.0).abs() < 0.001);
    }

    #[test]
    fn calculate_similarity_different() {
        let detector = DuplicationDetector::new();
        let tokens1 = vec!["fn".to_string(), "main".to_string()];
        let tokens2 = vec!["struct".to_string(), "User".to_string()];
        let similarity = detector.calculate_similarity(&tokens1, &tokens2);
        assert_eq!(similarity, 0.0);
    }

    #[test]
    fn calculate_similarity_partial() {
        let detector = DuplicationDetector::new();
        let tokens1 = vec!["fn".to_string(), "main".to_string(), "(".to_string()];
        let tokens2 = vec!["fn".to_string(), "main".to_string()];
        let similarity = detector.calculate_similarity(&tokens1, &tokens2);
        assert!(similarity > 0.5 && similarity < 1.0);
    }

    #[test]
    fn duplication_percentage() {
        let detector = DuplicationDetector::new();
        let duplicates = vec![DuplicateBlock {
            location1: CodeLocation {
                file_path: "a.rs".to_string(),
                start_line: 1,
                end_line: 10,
            },
            location2: CodeLocation {
                file_path: "b.rs".to_string(),
                start_line: 1,
                end_line: 10,
            },
            similarity: 0.9,
            line_count: 10,
            snippet: "...".to_string(),
        }];
        // Unique lines: a.rs 1-10 (10) + b.rs 1-10 (10) = 20 lines
        let percentage = detector.duplication_percentage(&duplicates, 100);
        assert!((percentage - 20.0).abs() < 0.001);
    }

    #[test]
    fn test_duplication_percentage_no_overcount() {
        let detector = DuplicationDetector::new();
        // Overlapping blocks: lines 1-10 and 5-15 in same file - lines 5-10 are double-counted
        // without deduplication. With HashSet: location1 contributes 1-10, location2 contributes
        // 5-15. Unique (file, line) pairs: 1-15 = 15 lines per location. Both blocks share
        // the same file for overlapping region. Actually each block has location1 and location2.
        // Block 1: loc1 (a.rs, 1-10), loc2 (a.rs, 5-15)
        // Unique lines from both: 1-15 = 15 lines
        let duplicates = vec![DuplicateBlock {
            location1: CodeLocation {
                file_path: "a.rs".to_string(),
                start_line: 1,
                end_line: 10,
            },
            location2: CodeLocation {
                file_path: "a.rs".to_string(),
                start_line: 5,
                end_line: 15,
            },
            similarity: 0.9,
            line_count: 10,
            snippet: "...".to_string(),
        }];
        let percentage = detector.duplication_percentage(&duplicates, 100);
        // Unique lines: 1-15 = 15 lines, so 15%
        assert!((percentage - 15.0).abs() < 0.001);
        assert!(percentage <= 100.0);
    }

    #[test]
    fn find_duplicate_lines() {
        let detector = DuplicationDetector::new();
        let sources = vec![
            (
                "a.rs".to_string(),
                "fn main() {}\nfn helper() {}".to_string(),
            ),
            (
                "b.rs".to_string(),
                "fn main() {}\nfn other() {}".to_string(),
            ),
        ];
        let duplicates = detector.find_duplicate_lines(&sources);
        assert!(!duplicates.is_empty());
    }

    #[test]
    fn is_significant_block() {
        let detector = DuplicationDetector::new();
        let lines = vec!["fn main() {", "    println!(\"Hi\");", "}"];
        assert!(detector.is_significant_block(&lines, SourceLanguage::Unknown));
    }

    #[test]
    fn is_significant_block_comments_only() {
        let detector = DuplicationDetector::new();
        let lines = vec!["// comment", "// another comment"];
        assert!(!detector.is_significant_block(&lines, SourceLanguage::Unknown));
    }

    #[test]
    fn is_significant_block_hash_comment_only_for_python_style_languages() {
        let detector = DuplicationDetector::new();
        let lines = vec!["# comment", "# another comment"];
        assert!(!detector.is_significant_block(&lines, SourceLanguage::Python));
        assert!(is_comment_line("# comment", SourceLanguage::Python));
        assert!(!is_comment_line("# comment", SourceLanguage::Unknown));
    }

    #[test]
    fn code_location_serialization() {
        let loc = CodeLocation {
            file_path: "test.rs".to_string(),
            start_line: 10,
            end_line: 20,
        };
        let json = serde_json::to_string(&loc).unwrap();
        assert!(json.contains("test.rs"));
        assert!(json.contains("10"));
    }

    #[test]
    fn duplicate_block_serialization() {
        let block = DuplicateBlock {
            location1: CodeLocation {
                file_path: "a.rs".to_string(),
                start_line: 1,
                end_line: 10,
            },
            location2: CodeLocation {
                file_path: "b.rs".to_string(),
                start_line: 5,
                end_line: 15,
            },
            similarity: 0.95,
            line_count: 10,
            snippet: "fn example()".to_string(),
        };
        let json = serde_json::to_string(&block).unwrap();
        assert!(json.contains("0.95"));
        assert!(json.contains("example"));
    }

    #[test]
    fn duplication_config_default() {
        let config = DuplicationConfig::default();
        assert_eq!(config.min_lines, 6);
        assert_eq!(config.min_tokens, 50);
        assert!((config.similarity_threshold - 0.8).abs() < 0.001);
        assert!(config.ignore_whitespace);
        assert!(config.normalize_identifiers);
    }

    #[test]
    fn detect_project_wide_uses_context_files() {
        let base = std::env::temp_dir().join(format!(
            "dup-project-wide-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&base).expect("create temp dir");

        let file_a = base.join("a.rs");
        let file_b = base.join("b.rs");
        let shared = r#"
fn same_logic(x: i32) -> i32 {
    let y = x + 1;
    let z = y * 2;
    z - 3
}
"#;
        std::fs::write(&file_a, shared).expect("write file a");
        std::fs::write(&file_b, shared).expect("write file b");

        let mut definitions: HashMap<String, Vec<SymbolLocation>> = HashMap::new();
        definitions.insert(
            "same_logic_a".to_string(),
            vec![SymbolLocation {
                file_path: file_a.display().to_string(),
                line_number: 1,
                kind: "FUNCTION".to_string(),
            }],
        );
        definitions.insert(
            "same_logic_b".to_string(),
            vec![SymbolLocation {
                file_path: file_b.display().to_string(),
                line_number: 1,
                kind: "FUNCTION".to_string(),
            }],
        );

        let context = crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            definitions,
            ..Default::default()
        });
        let detector = DuplicationDetector::with_config(DuplicationConfig {
            min_lines: 2,
            min_tokens: 4,
            similarity_threshold: 0.8,
            ignore_whitespace: true,
            normalize_identifiers: false,
        });
        let duplicates = detector.detect_project_wide(&context);
        assert!(
            !duplicates.is_empty(),
            "expected cross-file duplicates from context file set"
        );

        let _ = std::fs::remove_file(&file_a);
        let _ = std::fs::remove_file(&file_b);
        let _ = std::fs::remove_dir(&base);
    }

    #[test]
    fn detect_project_wide_second_call_reuses_cache_without_rereading_files() {
        let base = std::env::temp_dir().join(format!(
            "dup-project-wide-cache-{}",
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&base).expect("create temp dir");

        let file_a = base.join("a.rs");
        let file_b = base.join("b.rs");
        let shared = r#"
fn same_logic(x: i32) -> i32 {
    let y = x + 1;
    let z = y * 2;
    z - 3
}
"#;
        std::fs::write(&file_a, shared).expect("write file a");
        std::fs::write(&file_b, shared).expect("write file b");

        let mut definitions: HashMap<String, Vec<SymbolLocation>> = HashMap::new();
        definitions.insert(
            "same_logic_a".to_string(),
            vec![SymbolLocation {
                file_path: file_a.display().to_string(),
                line_number: 1,
                kind: "FUNCTION".to_string(),
            }],
        );
        definitions.insert(
            "same_logic_b".to_string(),
            vec![SymbolLocation {
                file_path: file_b.display().to_string(),
                line_number: 1,
                kind: "FUNCTION".to_string(),
            }],
        );

        let context = crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            definitions,
            ..Default::default()
        });
        let detector = DuplicationDetector::with_config(DuplicationConfig {
            min_lines: 2,
            min_tokens: 4,
            similarity_threshold: 0.8,
            ignore_whitespace: true,
            normalize_identifiers: false,
        });
        let first = detector.detect_project_wide(&context);
        assert!(
            !first.is_empty(),
            "expected cross-file duplicates before deleting sources"
        );

        std::fs::remove_file(&file_a).expect("remove file a");
        std::fs::remove_file(&file_b).expect("remove file b");
        let _ = std::fs::remove_dir(&base);

        let cached = detector.detect_project_wide(&context);
        assert_eq!(
            cached.len(),
            first.len(),
            "second call must reuse cache after sources are deleted"
        );
    }
}
