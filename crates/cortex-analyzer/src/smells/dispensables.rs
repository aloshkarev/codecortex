//! Dispensable code smells detection
//!
//! A dispensable is something pointless and unneeded whose absence
//! would make the code cleaner, more efficient, and easier to understand.
//!
//! Includes:
//! - Comments
//! - Duplicate Code
//! - Data Class
//! - Dead Code
//! - Lazy Class
//! - Speculative Generality

use super::language::{
    SourceLanguage, extract_function_name as shared_extract_function_name,
    is_comment_line as shared_is_comment_line, is_function_signature,
};
use crate::context::ProjectAnalysisContext;
use crate::{CodeSmell, Severity, SmellConfig, SmellType};
use crate::{DuplicationConfig, DuplicationDetector};
use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::Arc;

/// Detect excessive comments - code that needs comments to be understood
pub fn detect_comments(source: &str, file_path: &str, config: &SmellConfig) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let lang = SourceLanguage::from_file_path(file_path);

    let _total_lines = lines.len();
    let mut comment_lines = 0;
    let mut code_lines = 0;
    let mut todo_count = 0;
    let mut fixme_count = 0;
    let mut commented_out_code_lines = 0;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if is_comment_line(trimmed, lang) {
            comment_lines += 1;

            if trimmed.contains("TODO") || trimmed.contains("todo!") {
                todo_count += 1;
            }
            if trimmed.contains("FIXME") {
                fixme_count += 1;
            }

            if looks_like_code(trimmed) {
                commented_out_code_lines += 1;
                if commented_out_code_lines >= config.min_commented_code_lines {
                    smells.push(CodeSmell {
                        smell_type: SmellType::Comments,
                        severity: Severity::Warning,
                        file_path: file_path.to_string(),
                        line_number: (i + 1) as u32,
                        symbol_name: "commented_code".to_string(),
                        message: "Commented-out code detected - remove or restore it".to_string(),
                        metric_value: Some(commented_out_code_lines),
                        threshold: Some(config.min_commented_code_lines),
                        suggestion: Some("Remove commented-out code or restore it if needed. Version control remembers history.".to_string()),
                    });
                }
            }
        } else if !trimmed.is_empty() {
            code_lines += 1;
        }
    }

    if code_lines > 0 {
        let comment_ratio = comment_lines as f64 / code_lines as f64;

        if comment_ratio > config.max_comment_ratio {
            smells.push(CodeSmell {
                smell_type: SmellType::Comments,
                severity: if comment_ratio > 0.5 {
                    Severity::Warning
                } else {
                    Severity::Info
                },
                file_path: file_path.to_string(),
                line_number: 1,
                symbol_name: file_path.to_string(),
                message: format!(
                    "High comment-to-code ratio ({:.0}%) - code may need simplification",
                    comment_ratio * 100.0
                ),
                metric_value: Some((comment_ratio * 100.0) as usize),
                threshold: Some((config.max_comment_ratio * 100.0) as usize),
                suggestion: Some(
                    "Refactor code to be self-documenting. Use Extract Method with descriptive names."
                        .to_string(),
                ),
            });
        }
    }

    let total_todos = todo_count + fixme_count;
    if total_todos >= config.max_todos {
        smells.push(CodeSmell {
            smell_type: SmellType::Comments,
            severity: Severity::Info,
            file_path: file_path.to_string(),
            line_number: 1,
            symbol_name: "todos".to_string(),
            message: format!("{} TODO/FIXME comments accumulated", total_todos),
            metric_value: Some(total_todos),
            threshold: Some(config.max_todos),
            suggestion: Some(
                "Address accumulated TODO/FIXME comments or convert to tracked issues".to_string(),
            ),
        });
    }

    smells
}

/// Detect duplicate code - similar code in multiple places
pub fn detect_duplicate_code(
    source: &str,
    file_path: &str,
    config: &SmellConfig,
) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let lang = SourceLanguage::from_file_path(file_path);

    let functions = extract_functions_with_tokens(&lines, lang);

    let func_names: Vec<&String> = functions.keys().collect();
    for i in 0..func_names.len() {
        for j in (i + 1)..func_names.len() {
            let func1 = &functions[func_names[i]];
            let func2 = &functions[func_names[j]];

            let similarity = calculate_token_similarity(&func1.tokens, &func2.tokens);

            if similarity >= config.min_duplicate_similarity {
                let common_tokens =
                    (similarity * func1.tokens.len().min(func2.tokens.len()) as f64) as usize;

                if common_tokens >= config.min_duplicate_tokens {
                    smells.push(CodeSmell {
                        smell_type: SmellType::DuplicateCode,
                        severity: if similarity > 0.9 {
                            Severity::Error
                        } else {
                            Severity::Warning
                        },
                        file_path: file_path.to_string(),
                        line_number: func1.line_number.min(func2.line_number),
                        symbol_name: format!("{} / {}", func_names[i], func_names[j]),
                        message: format!(
                            "Functions '{}' and '{}' have {:.0}% code similarity",
                            func_names[i],
                            func_names[j],
                            similarity * 100.0
                        ),
                        metric_value: Some((similarity * 100.0) as usize),
                        threshold: Some((config.min_duplicate_similarity * 100.0) as usize),
                        suggestion: Some(
                            "Extract common code into a shared function using Extract Method"
                                .to_string(),
                        ),
                    });
                }
            }
        }
    }

    let duplicate_blocks = find_duplicate_blocks(&lines, config.min_duplicate_lines, lang);

    for block in duplicate_blocks {
        smells.push(CodeSmell {
            smell_type: SmellType::DuplicateCode,
            severity: Severity::Warning,
            file_path: file_path.to_string(),
            line_number: block.line_number,
            symbol_name: format!("block_{}", block.line_number),
            message: format!(
                "Code block appears {} times (lines {} each)",
                block.occurrences, block.length
            ),
            metric_value: Some(block.occurrences),
            threshold: Some(2),
            suggestion: Some(
                "Extract duplicate code block into a reusable function or component".to_string(),
            ),
        });
    }

    smells
}

thread_local! {
    static PROJECT_DUP_CACHE: RefCell<Option<(usize, Arc<Vec<crate::DuplicateBlock>>)>> =
        const { RefCell::new(None) };
}

fn cached_project_duplicates(
    context: &ProjectAnalysisContext,
    config: &SmellConfig,
) -> Arc<Vec<crate::DuplicateBlock>> {
    let key = context.symbols() as *const _ as usize;
    PROJECT_DUP_CACHE.with(|slot| {
        let hit = slot
            .borrow()
            .as_ref()
            .and_then(|(cached_key, blocks)| (*cached_key == key).then(|| Arc::clone(blocks)));
        if let Some(blocks) = hit {
            return blocks;
        }
        let detector = DuplicationDetector::with_config(DuplicationConfig {
            min_lines: config.min_duplicate_lines.max(2),
            min_tokens: config.min_duplicate_tokens.max(10),
            similarity_threshold: config.min_duplicate_similarity,
            ignore_whitespace: true,
            normalize_identifiers: true,
        });
        let blocks = Arc::new(detector.detect_project_wide(context));
        *slot.borrow_mut() = Some((key, Arc::clone(&blocks)));
        blocks
    })
}

/// Detect duplicate code with project-wide context.
///
/// Project-wide LSH/scan is cached per `ProjectSymbolIndex` so a directory scan
/// that calls this once per file does not re-read the whole repo for each file.
pub fn detect_duplicate_code_with_context(
    source: &str,
    file_path: &str,
    config: &SmellConfig,
    context: &ProjectAnalysisContext,
) -> Vec<CodeSmell> {
    let mut smells = detect_duplicate_code(source, file_path, config);

    let duplicates = cached_project_duplicates(context, config);
    let mut seen = HashSet::new();
    for dup in duplicates.iter() {
        let (line_number, other_file) = if dup.location1.file_path == file_path {
            (
                dup.location1.start_line as u32,
                dup.location2.file_path.clone(),
            )
        } else if dup.location2.file_path == file_path {
            (
                dup.location2.start_line as u32,
                dup.location1.file_path.clone(),
            )
        } else {
            continue;
        };

        let key = format!("{}:{}:{}", file_path, line_number, other_file);
        if !seen.insert(key) {
            continue;
        }

        smells.push(CodeSmell {
            smell_type: SmellType::DuplicateCode,
            severity: if dup.similarity >= 0.9 {
                Severity::Error
            } else {
                Severity::Warning
            },
            file_path: file_path.to_string(),
            line_number,
            symbol_name: format!("duplicate_with:{}", other_file),
            message: format!(
                "Project-wide duplicate code detected with '{}' ({:.0}% similarity)",
                other_file,
                dup.similarity * 100.0
            ),
            metric_value: Some((dup.similarity * 100.0) as usize),
            threshold: Some((config.min_duplicate_similarity * 100.0) as usize),
            suggestion: Some(
                "Extract shared logic into reusable abstractions across files".to_string(),
            ),
        });
    }

    smells
}

/// Detect data classes - classes with only data, no behavior
pub fn detect_data_classes(source: &str, file_path: &str, config: &SmellConfig) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    let classes = extract_class_info(&lines);

    for (class_name, class_info) in &classes {
        let method_count = class_info.methods.len();
        let field_count = class_info.fields.len();

        if field_count == 0 {
            continue;
        }

        let business_methods: Vec<_> = class_info
            .methods
            .iter()
            .filter(|m| !is_getter_or_setter(m))
            .collect();

        if method_count > 0 && business_methods.len() <= config.max_data_class_methods {
            let getter_setter_ratio =
                (method_count - business_methods.len()) as f64 / method_count as f64;

            if getter_setter_ratio > 0.8 || (method_count <= 2 && field_count >= 3) {
                smells.push(CodeSmell {
                    smell_type: SmellType::DataClass,
                    severity: Severity::Info,
                    file_path: file_path.to_string(),
                    line_number: class_info.line_number,
                    symbol_name: class_name.clone(),
                    message: format!(
                        "Class '{}' appears to be a data class ({} fields, {} getters/setters, {} business methods)",
                        class_name, field_count, method_count - business_methods.len(), business_methods.len()
                    ),
                    metric_value: Some(business_methods.len()),
                    threshold: Some(config.max_data_class_methods),
                    suggestion: Some(
                        "Move related behavior into the class using Move Method, or accept it as a data transfer object"
                            .to_string(),
                    ),
                });
            }
        }
    }

    smells
}

/// Detect dead code - unreachable or unused code
pub fn detect_dead_code_with_context(
    source: &str,
    file_path: &str,
    _config: &SmellConfig,
    context: &ProjectAnalysisContext,
) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let lang = SourceLanguage::from_file_path(file_path);

    let defined_functions = extract_defined_functions(&lines, lang);
    let called_functions = extract_all_function_calls(&lines, lang);

    for (func_name, line_number) in &defined_functions {
        if is_entry_point(func_name) {
            continue;
        }

        let called_in_same_file = called_functions.contains(func_name);
        let called_in_project = context.symbols().has_callers(func_name);

        if !called_in_same_file && !called_in_project {
            smells.push(CodeSmell {
                smell_type: SmellType::DeadCode,
                severity: Severity::Warning,
                file_path: file_path.to_string(),
                line_number: *line_number,
                symbol_name: func_name.clone(),
                message: format!("Function '{}' has no callers in the project", func_name),
                metric_value: Some(0),
                threshold: Some(1),
                suggestion: Some(
                    "Remove unused function or document why it's intentionally unused".to_string(),
                ),
            });
        }
    }

    smells.extend(detect_unreachable_and_unused_variables(
        &lines, file_path, lang,
    ));
    smells
}

/// Detect dead code - unreachable or unused code
pub fn detect_dead_code(source: &str, file_path: &str, _config: &SmellConfig) -> Vec<CodeSmell> {
    let lines: Vec<&str> = source.lines().collect();
    let lang = SourceLanguage::from_file_path(file_path);

    let defined_functions = extract_defined_functions(&lines, lang);
    let called_functions = extract_all_function_calls(&lines, lang);
    let mut smells = Vec::new();

    for (func_name, line_number) in &defined_functions {
        if !called_functions.contains(func_name) && !is_entry_point(func_name) {
            smells.push(CodeSmell {
                smell_type: SmellType::DeadCode,
                severity: Severity::Warning,
                file_path: file_path.to_string(),
                line_number: *line_number,
                symbol_name: func_name.clone(),
                message: format!("Function '{}' is defined but never called", func_name),
                metric_value: Some(0),
                threshold: Some(1),
                suggestion: Some(
                    "Remove unused function or document why it's intentionally unused".to_string(),
                ),
            });
        }
    }

    smells.extend(detect_unreachable_and_unused_variables(
        &lines, file_path, lang,
    ));

    smells
}

fn detect_unreachable_and_unused_variables(
    lines: &[&str],
    file_path: &str,
    lang: SourceLanguage,
) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if i > 0 {
            let prev_line = lines[i - 1].trim();
            if is_exit_statement(prev_line)
                && !is_comment_line(trimmed, lang)
                && !trimmed.is_empty()
                && trimmed != "}"
                && trimmed != "{"
            {
                smells.push(CodeSmell {
                    smell_type: SmellType::DeadCode,
                    severity: Severity::Warning,
                    file_path: file_path.to_string(),
                    line_number: (i + 1) as u32,
                    symbol_name: "unreachable".to_string(),
                    message: "Potentially unreachable code after exit statement".to_string(),
                    metric_value: Some(1),
                    threshold: Some(0),
                    suggestion: Some("Remove unreachable code or fix the control flow".to_string()),
                });
            }
        }

        if let Some(var_name) = extract_variable_definition(trimmed)
            && !is_variable_used(lines, &var_name, i + 1)
        {
            smells.push(CodeSmell {
                smell_type: SmellType::DeadCode,
                severity: Severity::Info,
                file_path: file_path.to_string(),
                line_number: (i + 1) as u32,
                symbol_name: var_name.clone(),
                message: format!("Variable '{}' is defined but never used", var_name),
                metric_value: Some(0),
                threshold: Some(1),
                suggestion: Some("Remove unused variable or use it".to_string()),
            });
        }
    }
    smells
}

/// Detect lazy classes - classes that don't do enough
pub fn detect_lazy_classes(source: &str, file_path: &str, config: &SmellConfig) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    let lines: Vec<&str> = source.lines().collect();

    let classes = extract_class_info(&lines);

    for (class_name, class_info) in &classes {
        let method_count = class_info.methods.len();
        let field_count = class_info.fields.len();
        let line_count = class_info.end_line - class_info.line_number + 1;

        if method_count <= config.max_lazy_methods
            && field_count <= config.max_lazy_fields
            && method_count >= 1
            && line_count >= 5
        {
            smells.push(CodeSmell {
                smell_type: SmellType::LazyClass,
                severity: Severity::Info,
                file_path: file_path.to_string(),
                line_number: class_info.line_number,
                symbol_name: class_name.clone(),
                message: format!(
                    "Class '{}' doesn't do enough ({} methods, {} fields, {} lines)",
                    class_name, method_count, field_count, line_count
                ),
                metric_value: Some(method_count),
                threshold: Some(config.max_lazy_methods),
                suggestion: Some(
                    "Consider collapsing this class into its caller using Inline Class".to_string(),
                ),
            });
        }
    }

    smells
}

/// Detect speculative generality - unused abstractions
pub fn detect_speculative_generality(
    source: &str,
    file_path: &str,
    _config: &SmellConfig,
) -> Vec<CodeSmell> {
    let mut smells = Vec::new();
    let lines: Vec<&str> = source.lines().collect();
    let lang = SourceLanguage::from_file_path(file_path);

    let abstract_types = find_abstract_types(&lines);

    for (abstract_name, info) in &abstract_types {
        if info.implementations == 1 {
            smells.push(CodeSmell {
                smell_type: SmellType::SpeculativeGenerality,
                severity: Severity::Info,
                file_path: file_path.to_string(),
                line_number: info.line_number,
                symbol_name: abstract_name.clone(),
                message: format!(
                    "Abstract type '{}' has only one implementation - YAGNI violation",
                    abstract_name
                ),
                metric_value: Some(info.implementations),
                threshold: Some(2),
                suggestion: Some(
                    "Remove abstraction until it's actually needed. Don't speculate on future needs."
                        .to_string(),
                ),
            });
        }
    }

    let generic_types = find_generic_types(&lines, lang);

    for (type_name, info) in &generic_types {
        if info.unused_params > 0 {
            smells.push(CodeSmell {
                smell_type: SmellType::SpeculativeGenerality,
                severity: Severity::Info,
                file_path: file_path.to_string(),
                line_number: info.line_number,
                symbol_name: type_name.clone(),
                message: format!(
                    "Type '{}' has {} unused generic parameters",
                    type_name, info.unused_params
                ),
                metric_value: Some(info.unused_params),
                threshold: Some(1),
                suggestion: Some(
                    "Remove unused type parameters. Only add complexity when needed.".to_string(),
                ),
            });
        }
    }

    let defined_functions = extract_defined_functions(&lines, lang);
    let call_counts = count_function_calls(&lines, lang);

    for (func_name, line_number) in &defined_functions {
        let calls = call_counts.get(func_name).unwrap_or(&0);
        if *calls == 1 && !is_entry_point(func_name) && !is_overridden_method(&lines, func_name) {
            smells.push(CodeSmell {
                smell_type: SmellType::SpeculativeGenerality,
                severity: Severity::Info,
                file_path: file_path.to_string(),
                line_number: *line_number,
                symbol_name: func_name.clone(),
                message: format!("Function '{}' is only called once - may be over-abstraction", func_name),
                metric_value: Some(*calls),
                threshold: Some(2),
                suggestion: Some(
                    "Consider inlining this function using Inline Method unless it improves readability"
                        .to_string(),
                ),
            });
        }
    }

    smells
}

struct FunctionInfo {
    line_number: u32,
    tokens: Vec<String>,
}

struct ClassInfo {
    line_number: u32,
    end_line: u32,
    methods: Vec<String>,
    fields: Vec<String>,
}

struct BlockInfo {
    line_number: u32,
    length: usize,
    occurrences: usize,
}

struct AbstractTypeInfo {
    line_number: u32,
    implementations: usize,
}

struct GenericTypeInfo {
    line_number: u32,
    unused_params: usize,
}

fn is_comment_line(trimmed: &str, lang: SourceLanguage) -> bool {
    shared_is_comment_line(trimmed, lang)
}

fn looks_like_code(trimmed: &str) -> bool {
    let code = trimmed
        .trim_start_matches("//")
        .trim_start_matches("#")
        .trim_start_matches("*")
        .trim();

    if code.is_empty() {
        return false;
    }

    code.contains("fn ")
        || code.contains("def ")
        || code.contains("function ")
        || code.contains("let ")
        || code.contains("const ")
        || code.contains("var ")
        || code.contains("if ")
        || code.contains("for ")
        || code.contains("while ")
        || code.contains("return ")
        || code.ends_with(';')
        || code.ends_with('{')
        || code.ends_with('}')
}

fn extract_functions_with_tokens(
    lines: &[&str],
    lang: SourceLanguage,
) -> HashMap<String, FunctionInfo> {
    let mut functions: HashMap<String, FunctionInfo> = HashMap::new();
    let mut current_func: Option<String> = None;
    let mut func_tokens: Vec<String> = Vec::new();
    let mut brace_count = 0;
    let mut func_start = 0;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if is_function_definition(trimmed, lang) {
            let func_name = extract_function_name(trimmed);
            current_func = Some(func_name.clone());
            func_tokens = Vec::new();
            brace_count = 0;
            func_start = i;

            functions.insert(
                func_name,
                FunctionInfo {
                    line_number: (i + 1) as u32,
                    tokens: Vec::new(),
                },
            );
        }

        if let Some(ref func_name) = current_func {
            brace_count += trimmed.matches('{').count() as i32;
            brace_count -= trimmed.matches('}').count() as i32;

            let tokens = tokenize_line(trimmed);
            func_tokens.extend(tokens);

            if brace_count == 0 && i > func_start {
                if let Some(info) = functions.get_mut(func_name) {
                    info.tokens = func_tokens.clone();
                }
                current_func = None;
            }
        }
    }

    functions
}

fn tokenize_line(line: &str) -> Vec<String> {
    let cleaned = remove_strings_and_comments(line, SourceLanguage::Unknown);

    cleaned
        .split(|c: char| !c.is_alphanumeric() && c != '_')
        .filter(|s| !s.is_empty() && !is_keyword(s))
        .map(|s| s.to_lowercase())
        .collect()
}

fn remove_strings_and_comments(line: &str, lang: SourceLanguage) -> String {
    let mut result = String::new();
    let mut in_string = false;
    let mut string_char = ' ';
    let mut in_comment = false;
    let chars: Vec<char> = line.chars().collect();

    for i in 0..chars.len() {
        let c = chars[i];

        if in_comment {
            continue;
        }

        if in_string {
            if c == string_char && i > 0 && chars[i - 1] != '\\' {
                in_string = false;
            }
            continue;
        }

        if c == '"' || c == '\'' {
            in_string = true;
            string_char = c;
            continue;
        }

        if c == '/' && i + 1 < chars.len() && chars[i + 1] == '/' {
            in_comment = true;
            continue;
        }
        if matches!(lang, SourceLanguage::Python) && c == '#' {
            in_comment = true;
            continue;
        }

        result.push(c);
    }

    result
}

fn calculate_token_similarity(tokens1: &[String], tokens2: &[String]) -> f64 {
    if tokens1.is_empty() || tokens2.is_empty() {
        return 0.0;
    }

    let set1: HashSet<_> = tokens1.iter().cloned().collect();
    let set2: HashSet<_> = tokens2.iter().cloned().collect();

    let intersection = set1.intersection(&set2).count();
    let union = set1.union(&set2).count();

    if union == 0 {
        return 0.0;
    }

    intersection as f64 / union as f64
}

fn find_duplicate_blocks(lines: &[&str], min_lines: usize, lang: SourceLanguage) -> Vec<BlockInfo> {
    let mut blocks: Vec<BlockInfo> = Vec::new();
    let mut seen_blocks: HashMap<Vec<&str>, usize> = HashMap::new();

    for window_size in min_lines..=(lines.len() / 2).min(20) {
        for i in 0..=(lines.len() - window_size) {
            let block: Vec<&str> = lines[i..i + window_size]
                .iter()
                .map(|l| l.trim())
                .filter(|l| !l.is_empty() && !is_comment_line(l, lang))
                .collect();

            if block.len() >= min_lines {
                if let Some(count) = seen_blocks.get_mut(&block) {
                    *count += 1;
                } else {
                    seen_blocks.insert(block.clone(), 1);
                }
            }
        }
    }

    for (block, count) in seen_blocks {
        if count >= 2 {
            blocks.push(BlockInfo {
                line_number: 1, // Would need to track actual position
                length: block.len(),
                occurrences: count,
            });
        }
    }

    blocks
}

fn extract_class_info(lines: &[&str]) -> HashMap<String, ClassInfo> {
    let mut classes: HashMap<String, ClassInfo> = HashMap::new();
    let mut current_class: Option<String> = None;
    let mut brace_count = 0;
    #[allow(unused_assignments)]
    let mut class_start = 0u32;

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if is_class_definition(trimmed) {
            let class_name = extract_class_name(trimmed);
            current_class = Some(class_name.clone());
            class_start = (i + 1) as u32;
            brace_count = 0;

            classes.insert(
                class_name,
                ClassInfo {
                    line_number: class_start,
                    end_line: class_start,
                    methods: Vec::new(),
                    fields: Vec::new(),
                },
            );
        }

        if let Some(ref class_name) = current_class {
            brace_count += trimmed.matches('{').count() as i32;
            brace_count -= trimmed.matches('}').count() as i32;

            if let Some(info) = classes.get_mut(class_name) {
                info.end_line = (i + 1) as u32;

                if is_method_definition(trimmed) {
                    info.methods.push(extract_method_name(trimmed));
                }

                if is_field_definition(trimmed) {
                    info.fields.push(extract_field_name(trimmed));
                }
            }

            if brace_count == 0 {
                current_class = None;
            }
        }
    }

    classes
}

fn is_getter_or_setter(method: &str) -> bool {
    let lower = method.to_lowercase();
    lower.starts_with("get_")
        || lower.starts_with("set_")
        || lower.starts_with("is_")
        || lower.starts_with("has_")
        || lower.starts_with("get")
        || lower.starts_with("set")
        || lower.starts_with("is")
        || lower.starts_with("has")
}

fn extract_defined_functions(lines: &[&str], lang: SourceLanguage) -> HashMap<String, u32> {
    let mut functions: HashMap<String, u32> = HashMap::new();

    for (i, line) in lines.iter().enumerate() {
        if is_function_definition(line.trim(), lang) {
            let name = extract_function_name(line.trim());
            functions.insert(name, (i + 1) as u32);
        }
    }

    functions
}

fn extract_all_function_calls(lines: &[&str], lang: SourceLanguage) -> HashSet<String> {
    let mut calls = HashSet::new();

    for line in lines {
        if is_function_definition(line.trim(), lang) {
            continue;
        }
        let call_names = extract_function_calls(line.trim(), lang);
        calls.extend(call_names);
    }

    calls
}

fn extract_function_calls(line: &str, lang: SourceLanguage) -> Vec<String> {
    let mut calls = Vec::new();
    let cleaned = remove_strings_and_comments(line, lang);
    let chars: Vec<char> = cleaned.chars().collect();
    let mut current_ident = String::new();

    for c in &chars {
        let c = *c;

        if c.is_alphanumeric() || c == '_' {
            current_ident.push(c);
        } else if c == '(' && !current_ident.is_empty() {
            if !is_keyword(&current_ident) {
                calls.push(current_ident.clone());
            }
            current_ident.clear();
        } else {
            current_ident.clear();
        }
    }

    calls
}

fn is_entry_point(func_name: &str) -> bool {
    let entry_points = [
        "main",
        "init",
        "start",
        "run",
        "handle",
        "process",
        "serve",
        "test",
        "tests",
        "setup",
        "teardown",
        "before_each",
        "after_each",
        "before_all",
        "after_all",
    ];
    entry_points.contains(&func_name.to_lowercase().as_str())
}

fn is_exit_statement(line: &str) -> bool {
    let trimmed = line.trim();
    trimmed.starts_with("return ")
        || trimmed == "return"
        || trimmed == "return;"
        || trimmed.starts_with("throw ")
        || trimmed.starts_with("raise ")
        || trimmed == "break"
        || trimmed == "continue"
}

fn extract_variable_definition(line: &str) -> Option<String> {
    let trimmed = line.trim();

    // Rust: let name = ...
    if let Some(rest) = trimmed.strip_prefix("let ") {
        let name = rest.split('=').next()?.trim();
        let name_part = name.split(':').next()?;
        return Some(name_part.trim().to_string());
    }

    // JavaScript: const/let/var name = ...
    if trimmed.starts_with("const ") || trimmed.starts_with("var ") {
        let rest = trimmed.split_whitespace().nth(1)?;
        return Some(rest.trim_end_matches(':').to_string());
    }

    None
}

fn is_variable_used(lines: &[&str], var_name: &str, def_line: usize) -> bool {
    for (i, line) in lines.iter().enumerate() {
        if i == def_line - 1 {
            continue; // Skip definition line
        }

        if line.contains(var_name) && !is_variable_definition(line, var_name) {
            return true;
        }
    }
    false
}

/// Check if line is a variable definition
fn is_variable_definition(line: &str, var_name: &str) -> bool {
    let trimmed = line.trim();
    // Rust: let name = ... or let mut name = ...
    // JavaScript: const name = ... or var name = ... or let name = ...
    // Python: name = ...
    if trimmed.starts_with("let ") || trimmed.starts_with("const ") || trimmed.starts_with("var ") {
        return trimmed
            .split_whitespace()
            .nth(1)
            .is_some_and(|n| n.trim_end_matches(':') == var_name);
    }
    if trimmed.starts_with("let mut ") {
        return trimmed
            .split_whitespace()
            .nth(2)
            .is_some_and(|n| n.trim_end_matches(':') == var_name);
    }
    false
}

fn find_abstract_types(lines: &[&str]) -> HashMap<String, AbstractTypeInfo> {
    let mut types: HashMap<String, AbstractTypeInfo> = HashMap::new();

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.starts_with("trait ") || trimmed.starts_with("pub trait ") {
            let name = extract_trait_name(trimmed);
            types.insert(
                name,
                AbstractTypeInfo {
                    line_number: (i + 1) as u32,
                    implementations: 0,
                },
            );
        }

        if trimmed.contains("abstract class ") {
            let name = extract_class_name(trimmed);
            types.insert(
                name,
                AbstractTypeInfo {
                    line_number: (i + 1) as u32,
                    implementations: 0,
                },
            );
        }

        if trimmed.starts_with("impl ") {
            for (trait_name, info) in types.iter_mut() {
                if trimmed.contains(&format!(" for {}", trait_name))
                    || trimmed.contains(&format!("impl {} ", trait_name))
                {
                    info.implementations += 1;
                }
            }
        }

        if trimmed.contains("extends ") || trimmed.contains("implements ") {
            for (trait_name, info) in types.iter_mut() {
                if trimmed.contains(trait_name) {
                    info.implementations += 1;
                }
            }
        }
    }

    types
}

fn find_generic_types(lines: &[&str], lang: SourceLanguage) -> HashMap<String, GenericTypeInfo> {
    let mut types: HashMap<String, GenericTypeInfo> = HashMap::new();

    for (i, line) in lines.iter().enumerate() {
        let trimmed = line.trim();

        if trimmed.contains('<')
            && trimmed.contains('>')
            && (is_class_definition(trimmed) || is_function_definition(trimmed, lang))
        {
            let name = if is_class_definition(trimmed) {
                extract_class_name(trimmed)
            } else {
                extract_function_name(trimmed)
            };

            let type_params = count_type_parameters(trimmed);

            if type_params > 0 {
                types.insert(
                    name,
                    GenericTypeInfo {
                        line_number: (i + 1) as u32,
                        unused_params: 0, // Would need deeper analysis
                    },
                );
            }
        }
    }

    types
}

fn count_type_parameters(line: &str) -> usize {
    if let Some(start) = line.find('<')
        && let Some(end) = line.rfind('>')
    {
        let params = &line[start + 1..end];
        return params.split(',').filter(|p| !p.trim().is_empty()).count();
    }
    0
}

fn count_function_calls(lines: &[&str], lang: SourceLanguage) -> HashMap<String, usize> {
    let mut counts: HashMap<String, usize> = HashMap::new();

    for line in lines {
        let calls = extract_function_calls(line.trim(), lang);
        for call in calls {
            *counts.entry(call).or_default() += 1;
        }
    }

    counts
}

fn is_overridden_method(_lines: &[&str], _func_name: &str) -> bool {
    false
}

fn is_class_definition(trimmed: &str) -> bool {
    trimmed.starts_with("class ")
        || trimmed.starts_with("struct ")
        || trimmed.starts_with("impl ")
        || trimmed.starts_with("pub class ")
        || trimmed.starts_with("pub struct ")
}

fn is_function_definition(trimmed: &str, lang: SourceLanguage) -> bool {
    is_function_signature(trimmed, lang)
}

fn is_method_definition(trimmed: &str) -> bool {
    is_function_definition(trimmed, SourceLanguage::Unknown)
}

fn is_field_definition(trimmed: &str) -> bool {
    trimmed.contains(':')
        && !trimmed.contains("::")
        && !trimmed.contains('(')
        && !trimmed.contains("fn ")
}

fn extract_class_name(line: &str) -> String {
    for prefix in [
        "impl ",
        "struct ",
        "class ",
        "pub struct ",
        "pub class ",
        "pub trait ",
        "trait ",
        "abstract class ",
    ] {
        if let Some(rest) = line.strip_prefix(prefix) {
            return rest
                .split(|c: char| c.is_whitespace() || c == '{' || c == '<' || c == '(')
                .find(|s| !s.is_empty())
                .unwrap_or("unknown")
                .to_string();
        }
    }
    "unknown".to_string()
}

fn extract_trait_name(line: &str) -> String {
    extract_class_name(line)
}

fn extract_function_name(line: &str) -> String {
    shared_extract_function_name(line)
}

fn extract_method_name(line: &str) -> String {
    extract_function_name(line)
}

fn extract_field_name(line: &str) -> String {
    if let Some(colon_pos) = line.find(':') {
        line[..colon_pos].trim().to_string()
    } else {
        line.split_whitespace()
            .last()
            .unwrap_or("unknown")
            .trim_end_matches(';')
            .to_string()
    }
}

fn is_keyword(s: &str) -> bool {
    let keywords = [
        "if",
        "else",
        "for",
        "while",
        "match",
        "switch",
        "fn",
        "def",
        "function",
        "return",
        "let",
        "const",
        "var",
        "struct",
        "class",
        "impl",
        "pub",
        "private",
        "public",
        "async",
        "await",
        "try",
        "catch",
        "throw",
        "new",
        "typeof",
        "instanceof",
        "use",
        "import",
    ];
    keywords.contains(&s.to_lowercase().as_str())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ProjectSymbolIndex;
    use std::collections::{HashMap, HashSet};

    #[test]
    fn test_is_getter_or_setter() {
        assert!(is_getter_or_setter("getName"));
        assert!(is_getter_or_setter("setName"));
        assert!(is_getter_or_setter("isValid"));
        assert!(is_getter_or_setter("hasPermission"));
        assert!(!is_getter_or_setter("processData"));
    }

    #[test]
    fn test_is_entry_point() {
        assert!(is_entry_point("main"));
        assert!(is_entry_point("init"));
        assert!(is_entry_point("test"));
        assert!(!is_entry_point("helper"));
    }

    #[test]
    fn test_is_exit_statement() {
        assert!(is_exit_statement("return"));
        assert!(is_exit_statement("return value;"));
        assert!(is_exit_statement("throw new Error();"));
        assert!(is_exit_statement("break"));
        assert!(!is_exit_statement("let x = 1;"));
    }

    #[test]
    fn test_tokenize_line() {
        let tokens = tokenize_line("let x = calculate(y) + 1;");
        assert!(!tokens.contains(&"let".to_string()));
        assert!(tokens.contains(&"calculate".to_string()));
    }

    #[test]
    fn test_detect_dead_code_no_false_positive_on_closing_brace() {
        let config = SmellConfig::default();
        // Closing brace after return should NOT be flagged as dead code
        let source_with_brace = r#"
fn example() {
    if true {
        return;
    }
    other_code();
}
"#;
        let smells_brace = detect_dead_code(source_with_brace, "test.rs", &config);
        let brace_false_positives: Vec<_> = smells_brace
            .iter()
            .filter(|s| s.message.contains("unreachable") && s.symbol_name == "unreachable")
            .collect();
        assert!(
            brace_false_positives.is_empty(),
            "Closing brace }} should not be reported as unreachable; got: {:?}",
            brace_false_positives
        );

        // Actual unreachable code after return SHOULD be flagged
        let source_unreachable = r#"
fn example() {
    return;
    unreachable_code();
}
"#;
        let smells_unreachable = detect_dead_code(source_unreachable, "test.rs", &config);
        assert!(
            smells_unreachable
                .iter()
                .any(|s| s.message.contains("unreachable")),
            "Actual unreachable code should be flagged"
        );
    }

    #[test]
    fn test_dead_code_with_context_no_false_positive_for_cross_file_call() {
        let config = SmellConfig::default();
        let source = r#"
fn helper() {
    println!("used elsewhere");
}
"#;
        let mut callers: HashMap<String, HashSet<String>> = HashMap::new();
        callers.insert("helper".to_string(), HashSet::from([String::from("main")]));

        let context = crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            callers,
            ..Default::default()
        });

        let smells = detect_dead_code_with_context(source, "src/lib.rs", &config, &context);
        assert!(
            !smells
                .iter()
                .any(|s| s.smell_type == SmellType::DeadCode && s.symbol_name == "helper"),
            "helper should not be reported dead when called from another file"
        );
    }

    #[test]
    fn test_dead_code_with_context_true_dead() {
        let config = SmellConfig::default();
        let source = r#"
def never_used():
    return 42
"#;

        let context =
            crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex::default());
        let smells = detect_dead_code_with_context(source, "src/lib.py", &config, &context);
        assert!(smells.iter().any(|s| {
            s.smell_type == SmellType::DeadCode
                && s.symbol_name == "never_used"
                && s.message.contains("no callers in the project")
        }));
    }

    #[test]
    fn project_wide_duplicate_scan_is_cached_across_files() {
        use crate::context::SymbolLocation;

        let base = std::env::temp_dir().join(format!(
            "dup-cache-{}",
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
        std::fs::write(&file_a, shared).expect("write a");
        std::fs::write(&file_b, shared).expect("write b");

        let mut definitions: HashMap<String, Vec<SymbolLocation>> = HashMap::new();
        definitions.insert(
            "same_logic_a".into(),
            vec![SymbolLocation {
                file_path: file_a.display().to_string(),
                line_number: 1,
                kind: "FUNCTION".into(),
            }],
        );
        definitions.insert(
            "same_logic_b".into(),
            vec![SymbolLocation {
                file_path: file_b.display().to_string(),
                line_number: 1,
                kind: "FUNCTION".into(),
            }],
        );
        let context = crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            definitions,
            ..Default::default()
        });
        let config = SmellConfig {
            min_duplicate_lines: 2,
            min_duplicate_tokens: 4,
            min_duplicate_similarity: 0.8,
            ..SmellConfig::default()
        };

        let first = detect_duplicate_code_with_context(
            shared,
            &file_a.display().to_string(),
            &config,
            &context,
        );
        assert!(
            first
                .iter()
                .any(|s| s.smell_type == SmellType::DuplicateCode),
            "expected project-wide duplicate on first scan, got {first:?}"
        );

        // If the cache works, a second call still reports after sources are gone.
        let _ = std::fs::remove_file(&file_a);
        let _ = std::fs::remove_file(&file_b);
        let second = detect_duplicate_code_with_context(
            shared,
            &file_b.display().to_string(),
            &config,
            &context,
        );
        let _ = std::fs::remove_dir(&base);
        assert!(
            second
                .iter()
                .any(|s| s.smell_type == SmellType::DuplicateCode),
            "second scan must reuse cached project-wide duplicates; got {second:?}"
        );
    }
}
