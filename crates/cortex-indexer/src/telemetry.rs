//! Configurable telemetry extractors applied at index time.
//!
//! Patterns live in the indexed repository (`.cortex/span-extractors.toml`).
//! This crate must not hard-code product prefixes such as `wmg.`.

use cortex_core::{CodeEdge, CodeNode, EdgeKind, EntityKind, IndexedFile, Language};
use cortex_parser::{CallName, extract_call_name_args};
use regex::Regex;
use serde::Deserialize;
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::str::FromStr;

/// Kind of telemetry entity produced by an extractor.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum ExtractorKind {
    #[default]
    Span,
    Metric,
}

/// One extractor row from `.cortex/span-extractors.toml`.
#[derive(Debug, Clone)]
pub struct ExtractorSpec {
    pub language: Language,
    pub kind: ExtractorKind,
    pub callees: Vec<String>,
    pub name_arg_index: usize,
    pub name_pattern: Option<Regex>,
}

/// Loaded extractors for a repository (empty when the config file is absent).
#[derive(Debug, Clone, Default)]
pub struct TelemetryExtractors {
    specs: Vec<ExtractorSpec>,
}

#[derive(Debug, Deserialize, Default)]
struct ExtractorsFile {
    #[serde(default)]
    extractor: Vec<ExtractorToml>,
    #[serde(default)]
    metric_extractor: Vec<ExtractorToml>,
}

#[derive(Debug, Deserialize, Default)]
struct ExtractorToml {
    language: String,
    #[serde(default)]
    kind: Option<String>,
    #[serde(default)]
    callee: Vec<String>,
    #[serde(default)]
    name_arg_index: usize,
    #[serde(default)]
    name_pattern: Option<String>,
}

/// A span/metric name that could not be extracted statically.
#[derive(Debug, Clone, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct DynamicSpanSite {
    pub file: String,
    pub line: u32,
    pub callee: String,
    pub enclosing_function: Option<String>,
    pub reason: String,
    pub kind: String,
}

/// Result of applying extractors to one file (or scanning a tree).
#[derive(Debug, Clone, Default)]
pub struct TelemetryScan {
    pub span_names: Vec<String>,
    pub metric_names: Vec<String>,
    pub dynamic_sites: Vec<DynamicSpanSite>,
}

impl TelemetryExtractors {
    /// Load `.cortex/span-extractors.toml` from `repo_root` if present.
    pub fn load_from_repo(repo_root: &Path) -> Result<Self, String> {
        let path = repo_root.join(".cortex").join("span-extractors.toml");
        if !path.is_file() {
            return Ok(Self::default());
        }
        let text = std::fs::read_to_string(&path)
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        Self::from_toml_str(&text)
    }

    pub fn from_toml_str(text: &str) -> Result<Self, String> {
        let parsed: ExtractorsFile =
            toml::from_str(text).map_err(|e| format!("span-extractors.toml: {e}"))?;
        let mut specs = Vec::new();
        for row in parsed.extractor {
            specs.push(spec_from_toml(row, ExtractorKind::Span)?);
        }
        for row in parsed.metric_extractor {
            specs.push(spec_from_toml(row, ExtractorKind::Metric)?);
        }
        Ok(Self { specs })
    }

    pub fn is_empty(&self) -> bool {
        self.specs.is_empty()
    }

    pub fn specs(&self) -> &[ExtractorSpec] {
        &self.specs
    }

    /// Scan source and return static names plus dynamic sites (no graph mutation).
    pub fn scan_source(&self, source: &str, path: &Path, language: Language) -> TelemetryScan {
        let mut scan = TelemetryScan::default();
        let file = path.display().to_string();
        for spec in &self.specs {
            if spec.language != language {
                continue;
            }
            let callees: Vec<&str> = spec.callees.iter().map(String::as_str).collect();
            let sites =
                extract_call_name_args(source, path, language, &callees, spec.name_arg_index);
            let kind_label = match spec.kind {
                ExtractorKind::Span => "span",
                ExtractorKind::Metric => "metric",
            };
            for site in sites {
                match site.name {
                    CallName::Literal(name) => {
                        if let Some(re) = &spec.name_pattern
                            && !re.is_match(&name)
                        {
                            continue;
                        }
                        match spec.kind {
                            ExtractorKind::Span => scan.span_names.push(name),
                            ExtractorKind::Metric => scan.metric_names.push(name),
                        }
                    }
                    CallName::Dynamic { reason } => {
                        scan.dynamic_sites.push(DynamicSpanSite {
                            file: file.clone(),
                            line: site.line,
                            callee: site.callee,
                            enclosing_function: site.enclosing_function,
                            reason,
                            kind: kind_label.to_string(),
                        });
                    }
                }
            }
        }
        scan.span_names.sort();
        scan.span_names.dedup();
        scan.metric_names.sort();
        scan.metric_names.dedup();
        scan
    }

    /// Recursively scan source files under `root` (skips `target/` and hidden dirs).
    pub fn scan_tree(&self, root: &Path) -> TelemetryScan {
        let mut combined = TelemetryScan::default();
        if self.is_empty() {
            return combined;
        }
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let Ok(entries) = std::fs::read_dir(&dir) else {
                continue;
            };
            for entry in entries.flatten() {
                let path = entry.path();
                let name = entry.file_name();
                let name = name.to_string_lossy();
                if name.starts_with('.') || name == "target" || name == "node_modules" {
                    continue;
                }
                if path.is_dir() {
                    stack.push(path);
                    continue;
                }
                let Some(language) = Language::from_path(&path) else {
                    continue;
                };
                if !self.specs.iter().any(|s| s.language == language) {
                    continue;
                }
                let Ok(source) = std::fs::read_to_string(&path) else {
                    continue;
                };
                let scan = self.scan_source(&source, &path, language);
                combined.span_names.extend(scan.span_names);
                combined.metric_names.extend(scan.metric_names);
                combined.dynamic_sites.extend(scan.dynamic_sites);
            }
        }
        combined.span_names.sort();
        combined.span_names.dedup();
        combined.metric_names.sort();
        combined.metric_names.dedup();
        combined
    }

    /// Attach TelemetrySpan/TelemetryMetric nodes and EMITS_* edges to a parsed file.
    pub fn apply_to_file(&self, file: &mut IndexedFile, source: &str, repository_path: &str) {
        if self.is_empty() {
            return;
        }
        let path = PathBuf::from(&file.path);
        let mut seen_nodes = std::collections::HashSet::new();
        for spec in &self.specs {
            if spec.language != file.language {
                continue;
            }
            let callees: Vec<&str> = spec.callees.iter().map(String::as_str).collect();
            let sites =
                extract_call_name_args(source, &path, file.language, &callees, spec.name_arg_index);
            for site in sites {
                let CallName::Literal(name) = site.name else {
                    continue;
                };
                if let Some(re) = &spec.name_pattern
                    && !re.is_match(&name)
                {
                    continue;
                }
                let (kind, edge_kind, id_prefix) = match spec.kind {
                    ExtractorKind::Span => (
                        EntityKind::TelemetrySpan,
                        EdgeKind::EmitsSpan,
                        "TelemetrySpan",
                    ),
                    ExtractorKind::Metric => (
                        EntityKind::TelemetryMetric,
                        EdgeKind::EmitsMetric,
                        "TelemetryMetric",
                    ),
                };
                let node_id = format!("{id_prefix}:{repository_path}:{name}");
                if seen_nodes.insert(node_id.clone()) {
                    let (domain, operation) = split_telemetry_name(&name);
                    let mut properties = HashMap::new();
                    if let Some(d) = domain {
                        properties.insert("domain".to_string(), d);
                    }
                    if let Some(op) = operation {
                        properties.insert("operation".to_string(), op);
                    }
                    file.nodes.push(CodeNode {
                        id: node_id.clone(),
                        kind,
                        name: name.clone(),
                        path: None,
                        line_number: None,
                        lang: Some(file.language),
                        source: None,
                        docstring: None,
                        properties,
                    });
                }
                if let Some(from_id) = resolve_emitter(
                    &file.nodes,
                    &site.enclosing_function,
                    site.enclosing_function_line,
                ) {
                    let edge = CodeEdge {
                        from: from_id,
                        to: node_id,
                        kind: edge_kind,
                        properties: {
                            let mut p = HashMap::new();
                            p.insert("line".to_string(), site.line.to_string());
                            p
                        },
                    };
                    if !file
                        .edges
                        .iter()
                        .any(|e| e.from == edge.from && e.to == edge.to && e.kind == edge.kind)
                    {
                        file.edges.push(edge);
                    }
                }
            }
        }
    }
}

fn spec_from_toml(
    row: ExtractorToml,
    default_kind: ExtractorKind,
) -> Result<ExtractorSpec, String> {
    let language = Language::from_str(&row.language)
        .map_err(|_| format!("unknown extractor language {:?}", row.language))?;
    let kind = match row.kind.as_deref() {
        Some("metric") => ExtractorKind::Metric,
        Some("span") | None => default_kind,
        Some(other) => {
            return Err(format!("unknown extractor kind {other:?}"));
        }
    };
    let name_pattern = match row.name_pattern {
        Some(pat) if !pat.is_empty() => {
            Some(Regex::new(&pat).map_err(|e| format!("invalid name_pattern {pat:?}: {e}"))?)
        }
        _ => None,
    };
    Ok(ExtractorSpec {
        language,
        kind,
        callees: row.callee,
        name_arg_index: row.name_arg_index,
        name_pattern,
    })
}

/// Split `prefix.domain.operation…` into (domain, operation).
pub fn split_telemetry_name(name: &str) -> (Option<String>, Option<String>) {
    let parts: Vec<&str> = name.split('.').collect();
    match parts.as_slice() {
        [] | [_] => (None, None),
        [_, domain] => (Some((*domain).to_string()), None),
        [_, domain, rest @ ..] => (Some((*domain).to_string()), Some(rest.join("."))),
    }
}

fn resolve_emitter(
    nodes: &[CodeNode],
    enclosing_function: &Option<String>,
    enclosing_line: Option<u32>,
) -> Option<String> {
    let name = enclosing_function.as_deref()?;
    let mut best: Option<&CodeNode> = None;
    for node in nodes {
        if !matches!(node.kind, EntityKind::Function | EntityKind::Method) {
            continue;
        }
        if node.name != name {
            continue;
        }
        if let (Some(want), Some(have)) = (enclosing_line, node.line_number)
            && want == have
        {
            return Some(node.id.clone());
        }
        best = Some(node);
    }
    best.map(|n| n.id.clone())
}

/// Compare graph span names with a source scan.
pub fn span_coverage_report(spans_in_graph: &[String], scan: &TelemetryScan) -> SpanCoverageReport {
    let graph: std::collections::BTreeSet<&str> =
        spans_in_graph.iter().map(String::as_str).collect();
    let source: std::collections::BTreeSet<&str> =
        scan.span_names.iter().map(String::as_str).collect();
    let missing: Vec<String> = source
        .difference(&graph)
        .map(|s| (*s).to_string())
        .collect();
    let extra: Vec<String> = graph
        .difference(&source)
        .map(|s| (*s).to_string())
        .collect();
    SpanCoverageReport {
        spans_in_graph: spans_in_graph.to_vec(),
        spans_in_source: scan.span_names.clone(),
        missing,
        extra,
        dynamic_span_sites: scan.dynamic_sites.clone(),
    }
}

/// Coverage payload for `check_span_coverage`.
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct SpanCoverageReport {
    pub spans_in_graph: Vec<String>,
    pub spans_in_source: Vec<String>,
    pub missing: Vec<String>,
    pub extra: Vec<String>,
    pub dynamic_span_sites: Vec<DynamicSpanSite>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use cortex_parser::ParserRegistry;

    fn rust_file(source: &str) -> IndexedFile {
        let path = Path::new("src/lib.rs");
        let registry = ParserRegistry::new();
        let parser = registry
            .parser_for_path_with_source(path, Some(source))
            .expect("rust parser");
        let parsed = parser.parse(source, path).expect("parse");
        IndexedFile {
            path: path.display().to_string(),
            language: Language::Rust,
            content_hash: String::new(),
            nodes: parsed.nodes,
            edges: parsed.edges,
            parse_has_error: parsed.has_error,
        }
    }

    fn extractors() -> TelemetryExtractors {
        TelemetryExtractors::from_toml_str(
            r#"
[[extractor]]
language = "rust"
callee = ["start_span", "start_span_with_parent"]
name_arg_index = 0
name_pattern = "^tel\\.[a-z_]+(\\.[a-z_]+)*$"
"#,
        )
        .unwrap()
    }

    #[test]
    fn name_pattern_rejects_non_matching_literal() {
        let source = r#"
            fn attach() {
                start_span("other.span", &[]);
                start_span("tel.attach", &[]);
            }
        "#;
        let scan = extractors().scan_source(source, Path::new("src/lib.rs"), Language::Rust);
        assert_eq!(scan.span_names, vec!["tel.attach".to_string()]);
    }

    #[test]
    fn apply_emits_span_node_and_edge() {
        let source = r#"
            fn attach() {
                start_span("tel.gtpc.create_session", &[]);
            }
        "#;
        let mut file = rust_file(source);
        extractors().apply_to_file(&mut file, source, "/repo");
        let span = file
            .nodes
            .iter()
            .find(|n| n.kind == EntityKind::TelemetrySpan)
            .expect("span node");
        assert_eq!(span.name, "tel.gtpc.create_session");
        assert_eq!(
            span.properties.get("domain").map(String::as_str),
            Some("gtpc")
        );
        assert_eq!(
            span.properties.get("operation").map(String::as_str),
            Some("create_session")
        );
        assert!(
            file.edges
                .iter()
                .any(|e| e.kind == EdgeKind::EmitsSpan && e.to == span.id),
            "missing EMITS_SPAN edge"
        );
    }

    #[test]
    fn coverage_reports_missing_and_dynamic() {
        let source = r#"
            fn attach(kind: &str) {
                start_span("tel.attach", &[]);
                start_span(&format!("tel.{}", kind), &[]);
            }
        "#;
        let scan = extractors().scan_source(source, Path::new("src/lib.rs"), Language::Rust);
        let report = span_coverage_report(&["tel.other".to_string()], &scan);
        assert_eq!(report.spans_in_source, vec!["tel.attach".to_string()]);
        assert_eq!(report.missing, vec!["tel.attach".to_string()]);
        assert_eq!(report.dynamic_span_sites.len(), 1);
        assert!(
            report.dynamic_span_sites[0].reason.contains("format"),
            "{:?}",
            report.dynamic_span_sites[0].reason
        );
    }

    #[test]
    fn metric_extractor_table_is_separate() {
        let extractors = TelemetryExtractors::from_toml_str(
            r#"
[[metric_extractor]]
language = "rust"
callee = ["add_counter"]
name_arg_index = 0
"#,
        )
        .unwrap();
        let source = r#"
            fn record() {
                add_counter("requests_total", 1);
            }
        "#;
        let scan = extractors.scan_source(source, Path::new("src/lib.rs"), Language::Rust);
        assert_eq!(scan.metric_names, vec!["requests_total".to_string()]);
        assert!(scan.span_names.is_empty());
    }

    #[test]
    fn twag_readonly_span_scan_if_checkout_present() {
        let twag = Path::new("/run/media/alex/artefacts/projects/work/twag");
        if !twag.join("crates/wmg-telemetry/src/span.rs").is_file() {
            return;
        }
        let extractors = TelemetryExtractors::from_toml_str(
            r#"
[[extractor]]
language = "rust"
callee = ["wmg_telemetry::start_span", "wmg_telemetry::start_span_with_parent",
          "start_span", "start_span_with_parent"]
name_arg_index = 0
name_pattern = "^wmg\\.[a-z0-9_]+(\\.[a-z0-9_]+)*$"
"#,
        )
        .expect("twag extractor config");
        let crates = twag.join("crates");
        let scan = extractors.scan_tree(&crates);
        eprintln!(
            "TWAG span validation: extracted={} dynamic_sites={} names={:?}",
            scan.span_names.len(),
            scan.dynamic_sites.len(),
            scan.span_names
        );
        assert!(
            scan.span_names.iter().any(|n| n == "wmg.attach"),
            "expected wmg.attach in {:?}",
            scan.span_names
        );
        assert!(
            !scan.dynamic_sites.is_empty(),
            "TWAG has format!/ident span sites that must be reported"
        );
        // Wrapper call sites (attach_child_span("wmg.gtpc.create_session", …)) are
        // not start_span literals; they are extracted only when the wrapper is listed.
        let with_wrappers = TelemetryExtractors::from_toml_str(
            r#"
[[extractor]]
language = "rust"
callee = ["start_span", "start_span_with_parent", "attach_child_span"]
name_arg_index = 0
name_pattern = "^wmg\\.[a-z0-9_]+(\\.[a-z0-9_]+)*$"
"#,
        )
        .expect("wrapper extractor config");
        let wrapped = with_wrappers.scan_tree(&crates);
        eprintln!(
            "TWAG span validation with attach_child_span: extracted={} dynamic_sites={}",
            wrapped.span_names.len(),
            wrapped.dynamic_sites.len()
        );
        assert!(
            wrapped
                .span_names
                .iter()
                .any(|n| n == "wmg.gtpc.create_session"),
            "expected wmg.gtpc.create_session via attach_child_span in {:?}",
            wrapped.span_names
        );
    }
}
