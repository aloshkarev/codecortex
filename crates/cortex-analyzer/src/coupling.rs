//! Coupling and cohesion analysis for measuring code quality.
//!
//! This module provides:
//! - **Coupling Analysis**: Measure dependencies between modules
//! - **Cohesion Metrics**: Measure how well module elements belong together
//! - **Dependency Graph**: Build and analyze dependency relationships

use crate::context::ProjectAnalysisContext;
use crate::symbol_resolve::normalize_repo_relative_file;
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, HashSet};

/// Coupling type between modules
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CouplingType {
    /// No direct coupling
    None,
    /// Data coupling - sharing data through parameters
    Data,
    /// Stamp coupling - sharing composite data structures
    Stamp,
    /// Control coupling - one module controls another's logic
    Control,
    /// External coupling - sharing external format/device
    External,
    /// Common coupling - sharing global data
    Common,
    /// Content coupling - one module accesses another's internals
    Content,
}

impl std::fmt::Display for CouplingType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CouplingType::None => write!(f, "none"),
            CouplingType::Data => write!(f, "data"),
            CouplingType::Stamp => write!(f, "stamp"),
            CouplingType::Control => write!(f, "control"),
            CouplingType::External => write!(f, "external"),
            CouplingType::Common => write!(f, "common"),
            CouplingType::Content => write!(f, "content"),
        }
    }
}

/// Coupling relationship between two modules
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouplingRelation {
    /// Source module
    pub from: String,
    /// Target module
    pub to: String,
    /// Type of coupling
    pub coupling_type: CouplingType,
    /// Strength of coupling (0.0 - 1.0)
    pub strength: f64,
    /// Number of dependencies
    pub dependency_count: usize,
}

/// Coupling analysis result for a module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CouplingMetrics {
    /// Module name
    pub module: String,
    /// Afferent coupling (incoming dependencies)
    pub ca: usize,
    /// Efferent coupling (outgoing dependencies)
    pub ce: usize,
    /// Instability index (ce / (ca + ce))
    pub instability: f64,
    /// Abstractness (abstract elements / total elements)
    pub abstractness: f64,
    /// Distance from main sequence (|abstractness + instability - 1|)
    pub distance: f64,
    /// Coupling relations
    pub relations: Vec<CouplingRelation>,
}

/// Cohesion type within a module
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CohesionType {
    /// Coincidental - no meaningful relationship
    Coincidental,
    /// Logical - logically related but not functionally
    Logical,
    /// Temporal - executed together in time
    Temporal,
    /// Procedural - part of same algorithm
    Procedural,
    /// Communicational - operate on same data
    Communicational,
    /// Sequential - output of one is input of another
    Sequential,
    /// Functional - all elements contribute to single task
    Functional,
}

impl std::fmt::Display for CohesionType {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            CohesionType::Coincidental => write!(f, "coincidental"),
            CohesionType::Logical => write!(f, "logical"),
            CohesionType::Temporal => write!(f, "temporal"),
            CohesionType::Procedural => write!(f, "procedural"),
            CohesionType::Communicational => write!(f, "communicational"),
            CohesionType::Sequential => write!(f, "sequential"),
            CohesionType::Functional => write!(f, "functional"),
        }
    }
}

/// Cohesion metrics for a module
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CohesionMetrics {
    /// Module name
    pub module: String,
    /// Lack of Cohesion of Methods (LCOM) - lower is better
    pub lcom: f64,
    /// Cohesion type classification
    pub cohesion_type: CohesionType,
    /// Number of methods
    pub method_count: usize,
    /// Number of fields
    pub field_count: usize,
    /// Methods that share fields
    pub shared_field_methods: usize,
    /// Cohesion score (0.0 - 1.0, higher is better)
    pub cohesion_score: f64,
}

/// Coupling and cohesion analyzer
#[derive(Debug, Default)]
pub struct CouplingAnalyzer {
    /// Dependency graph: module -> set of dependencies
    dependencies: HashMap<String, HashSet<String>>,
    /// Reverse dependency graph: module -> set of dependents
    dependents: HashMap<String, HashSet<String>>,
    /// Method-to-field access map for cohesion analysis
    method_field_access: HashMap<String, HashSet<String>>,
    /// Per-module total type count (class/struct/trait/interface/enum)
    type_counts: HashMap<String, usize>,
    /// Per-module abstract type count (trait/interface/abstract)
    abstract_type_counts: HashMap<String, usize>,
}

impl CouplingAnalyzer {
    /// Create a new coupling analyzer
    pub fn new() -> Self {
        Self::default()
    }

    /// Add a dependency relationship
    pub fn add_dependency(&mut self, from: &str, to: &str) {
        self.dependencies
            .entry(from.to_string())
            .or_default()
            .insert(to.to_string());

        self.dependents
            .entry(to.to_string())
            .or_default()
            .insert(from.to_string());
    }

    /// Add method-to-field access for cohesion analysis
    pub fn add_field_access(&mut self, method: &str, field: &str) {
        self.method_field_access
            .entry(method.to_string())
            .or_default()
            .insert(field.to_string());
    }

    /// Register a type definition into a module for abstractness (A).
    pub fn add_type(&mut self, module: &str, kind: &str) {
        *self.type_counts.entry(module.to_string()).or_default() += 1;
        if is_abstract_kind(kind) {
            *self
                .abstract_type_counts
                .entry(module.to_string())
                .or_default() += 1;
        }
    }

    /// Build a coupling analyzer from project-wide graph-derived context.
    pub fn from_context(context: &ProjectAnalysisContext) -> Self {
        let mut analyzer = Self::new();

        for (module, deps) in &context.symbols().module_dependencies {
            for dep in deps {
                analyzer.add_dependency(module, dep);
            }
        }

        // Real FIELD_ACCESS edges loaded into the symbol index (not invented from callees).
        for (method, fields) in &context.symbols().field_accesses {
            for field in fields {
                analyzer.add_field_access(method, field);
            }
        }

        for type_def in &context.symbols().type_definitions {
            let module = extract_module_from_path(&type_def.file_path);
            analyzer.add_type(&module, &type_def.kind);
        }

        analyzer
    }

    /// Return `(total_types, abstract_types)` registered for a module.
    pub fn type_counts_for(&self, module: &str) -> (usize, usize) {
        (
            self.type_counts.get(module).copied().unwrap_or(0),
            self.abstract_type_counts.get(module).copied().unwrap_or(0),
        )
    }

    /// Afferent/efferent counts restricted to modules in `allowed` (path-scoped coupling).
    pub fn internal_coupling(&self, module: &str, allowed: &HashSet<String>) -> (usize, usize) {
        let ca = self
            .dependents
            .get(module)
            .map(|s| s.iter().filter(|d| allowed.contains(*d)).count())
            .unwrap_or(0);
        let ce = self
            .dependencies
            .get(module)
            .map(|s| s.iter().filter(|d| allowed.contains(*d)).count())
            .unwrap_or(0);
        (ca, ce)
    }

    /// Mean instability over an explicit module set (path-scoped system score).
    pub fn system_coupling_score_for(&self, modules: &HashSet<String>) -> f64 {
        if modules.is_empty() {
            return 0.0;
        }
        let total: f64 = modules
            .iter()
            .map(|m| self.analyze_coupling(m).instability)
            .sum();
        total / modules.len() as f64
    }

    /// All modules that appear in dependencies, dependents, or type counts.
    pub fn known_modules(&self) -> HashSet<String> {
        let mut set = HashSet::new();
        set.extend(self.dependencies.keys().cloned());
        set.extend(self.dependents.keys().cloned());
        set.extend(self.type_counts.keys().cloned());
        set
    }

    /// Calculate coupling metrics for a module
    pub fn analyze_coupling(&self, module: &str) -> CouplingMetrics {
        let ca = self.dependents.get(module).map(|s| s.len()).unwrap_or(0);
        let ce = self.dependencies.get(module).map(|s| s.len()).unwrap_or(0);

        let total = ca + ce;
        let instability = if total > 0 {
            ce as f64 / total as f64
        } else {
            0.0
        };

        let relations = self.build_coupling_relations(module, ce);

        let type_total = self.type_counts.get(module).copied().unwrap_or(0);
        let abstract_count = self.abstract_type_counts.get(module).copied().unwrap_or(0);
        let abstractness = if type_total > 0 {
            abstract_count as f64 / type_total as f64
        } else {
            0.0
        };
        let distance = (abstractness + instability - 1.0).abs();

        CouplingMetrics {
            module: module.to_string(),
            ca,
            ce,
            instability,
            abstractness,
            distance,
            relations,
        }
    }

    fn build_coupling_relations(&self, module: &str, _ce: usize) -> Vec<CouplingRelation> {
        let mut relations = Vec::new();

        if let Some(deps) = self.dependencies.get(module) {
            for dep in deps {
                relations.push(CouplingRelation {
                    from: module.to_string(),
                    to: dep.clone(),
                    coupling_type: CouplingType::Data, // Simplified
                    strength: 0.5,                     // Simplified
                    dependency_count: 1,
                });
            }
        }

        relations
    }

    /// Calculate cohesion metrics for a module
    pub fn analyze_cohesion(
        &self,
        module: &str,
        methods: &[String],
        fields: &[String],
    ) -> CohesionMetrics {
        let method_count = methods.len();
        let field_count = fields.len();

        // LCOM = P - Q where P = pairs of methods that don't share fields
        // and Q = pairs of methods that share fields
        let mut shared_pairs = 0usize;
        let mut non_shared_pairs = 0usize;

        let method_fields: Vec<HashSet<String>> = methods
            .iter()
            .map(|m| {
                self.method_field_access
                    .get(m)
                    .cloned()
                    .unwrap_or_default()
                    .intersection(&fields.iter().cloned().collect())
                    .cloned()
                    .collect()
            })
            .collect();

        for i in 0..methods.len() {
            for j in (i + 1)..methods.len() {
                let common: HashSet<_> = method_fields[i].intersection(&method_fields[j]).collect();

                if common.is_empty() {
                    non_shared_pairs += 1;
                } else {
                    shared_pairs += 1;
                }
            }
        }

        let total_pairs = shared_pairs + non_shared_pairs;
        let lcom = if total_pairs > 0 {
            non_shared_pairs as f64 / total_pairs as f64
        } else {
            0.0
        };

        let cohesion_type = self.determine_cohesion_type(lcom, method_count, field_count);

        let cohesion_score = 1.0 - lcom;

        CohesionMetrics {
            module: module.to_string(),
            lcom,
            cohesion_type,
            method_count,
            field_count,
            shared_field_methods: shared_pairs,
            cohesion_score,
        }
    }

    pub(crate) fn determine_cohesion_type(
        &self,
        lcom: f64,
        method_count: usize,
        field_count: usize,
    ) -> CohesionType {
        if method_count == 0 || field_count == 0 {
            return CohesionType::Coincidental;
        }

        if lcom < 0.2 {
            CohesionType::Functional
        } else if lcom < 0.4 {
            CohesionType::Sequential
        } else if lcom < 0.5 {
            CohesionType::Communicational
        } else if lcom < 0.6 {
            CohesionType::Temporal
        } else if lcom < 0.75 {
            CohesionType::Procedural
        } else if lcom < 0.9 {
            CohesionType::Logical
        } else {
            CohesionType::Coincidental
        }
    }

    /// Get all modules with high instability (I > 0.7).
    ///
    /// Previously also flagged highly stable modules (I < 0.3); those are not
    /// "unstable" and are surfaced separately via architecture zones (zone of pain).
    pub fn find_unstable_modules(&self) -> Vec<(String, f64)> {
        let mut unstable = Vec::new();

        let all_modules: HashSet<String> = self
            .dependencies
            .keys()
            .chain(self.dependents.keys())
            .cloned()
            .collect();

        for module in all_modules {
            let metrics = self.analyze_coupling(&module);
            if metrics.instability > 0.7 {
                unstable.push((module, metrics.instability));
            }
        }

        unstable.sort_by(|a, b| b.1.partial_cmp(&a.1).unwrap_or(std::cmp::Ordering::Equal));
        unstable
    }

    /// Find circular dependencies between modules.
    ///
    /// Uses Tarjan SCCs (O(V+E)). Previous path-enumeration DFS was exponential
    /// on dense call-derived module graphs and hung on real monorepos.
    ///
    /// Each strongly connected component of size ≥ 2 (or a self-loop) is one cycle group.
    pub fn find_circular_dependencies(&self) -> Vec<Vec<String>> {
        let mut nodes: HashSet<String> = self.dependencies.keys().cloned().collect();
        for deps in self.dependencies.values() {
            nodes.extend(deps.iter().cloned());
        }
        // Also include self-loop-only modules listed only as dependents.
        nodes.extend(self.dependents.keys().cloned());

        let mut index = 0usize;
        let mut stack: Vec<String> = Vec::new();
        let mut on_stack: HashSet<String> = HashSet::new();
        let mut indices: HashMap<String, usize> = HashMap::new();
        let mut lowlink: HashMap<String, usize> = HashMap::new();
        let mut sccs: Vec<Vec<String>> = Vec::new();

        fn strongconnect(
            v: &str,
            deps: &HashMap<String, HashSet<String>>,
            index: &mut usize,
            stack: &mut Vec<String>,
            on_stack: &mut HashSet<String>,
            indices: &mut HashMap<String, usize>,
            lowlink: &mut HashMap<String, usize>,
            sccs: &mut Vec<Vec<String>>,
        ) {
            indices.insert(v.to_string(), *index);
            lowlink.insert(v.to_string(), *index);
            *index += 1;
            stack.push(v.to_string());
            on_stack.insert(v.to_string());

            if let Some(neighbors) = deps.get(v) {
                for w in neighbors {
                    if !indices.contains_key(w) {
                        strongconnect(
                            w, deps, index, stack, on_stack, indices, lowlink, sccs,
                        );
                        let lw = *lowlink.get(w).unwrap_or(&usize::MAX);
                        let lv = *lowlink.get(v).unwrap_or(&usize::MAX);
                        lowlink.insert(v.to_string(), lv.min(lw));
                    } else if on_stack.contains(w) {
                        let iw = *indices.get(w).unwrap_or(&usize::MAX);
                        let lv = *lowlink.get(v).unwrap_or(&usize::MAX);
                        lowlink.insert(v.to_string(), lv.min(iw));
                    }
                }
            }

            if lowlink.get(v) == indices.get(v) {
                let mut comp = Vec::new();
                loop {
                    let w = stack.pop().expect("tarjan stack non-empty");
                    on_stack.remove(&w);
                    comp.push(w.clone());
                    if w == v {
                        break;
                    }
                }
                let has_self_loop = deps
                    .get(v)
                    .is_some_and(|ns| ns.contains(v));
                if comp.len() > 1 || has_self_loop {
                    sccs.push(comp);
                }
            }
        }

        let mut ordered: Vec<String> = nodes.into_iter().collect();
        ordered.sort();
        for v in &ordered {
            if !indices.contains_key(v) {
                strongconnect(
                    v,
                    &self.dependencies,
                    &mut index,
                    &mut stack,
                    &mut on_stack,
                    &mut indices,
                    &mut lowlink,
                    &mut sccs,
                );
            }
        }

        sccs.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a[0].cmp(&b[0])));
        sccs
    }

    /// Calculate overall system coupling score
    pub fn system_coupling_score(&self) -> f64 {
        let all_modules: HashSet<String> = self
            .dependencies
            .keys()
            .chain(self.dependents.keys())
            .cloned()
            .collect();

        if all_modules.is_empty() {
            return 0.0;
        }

        let total_instability: f64 = all_modules
            .iter()
            .map(|m| {
                let metrics = self.analyze_coupling(m);
                metrics.instability
            })
            .sum();

        total_instability / all_modules.len() as f64
    }
}

/// How architecture groups files into modules.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ModuleGranularity {
    /// Parent directory of each file (historical default).
    #[default]
    Directory,
    /// Package/crate root (Cargo.toml, package.json, go.mod, …).
    Crate,
    /// One module row per source file.
    File,
}

impl ModuleGranularity {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Directory => "directory",
            Self::Crate => "crate",
            Self::File => "file",
        }
    }

    pub fn parse(s: &str) -> Option<Self> {
        match s.trim().to_ascii_lowercase().as_str() {
            "directory" | "dir" | "folder" => Some(Self::Directory),
            "crate" | "package" | "pkg" => Some(Self::Crate),
            "file" => Some(Self::File),
            _ => None,
        }
    }
}

/// Extract a module key from a file path (parent directory, or `"root"`).
pub fn extract_module_from_path(path: &str) -> String {
    let normalized = path.replace('\\', "/");
    if let Some((prefix, _)) = normalized.rsplit_once('/') {
        if prefix.is_empty() {
            "root".to_string()
        } else {
            prefix.to_string()
        }
    } else {
        "root".to_string()
    }
}

/// Normalize a graph file path to repository-relative form for module keys / filters.
///
/// Graph nodes often store absolute paths; architecture metrics need repo-relative
/// module keys so path filters and reports stay stable.
pub fn repo_relative_path(path: &str, repository_path: &str) -> String {
    normalize_repo_relative_file(repository_path, path)
}

/// Module key from a (possibly absolute) graph path under `repository_path`.
pub fn module_key_from_path(path: &str, repository_path: &str) -> String {
    extract_module_from_path(&repo_relative_path(path, repository_path))
}

/// Module key with configurable granularity (directory / crate / file).
pub fn module_key_with_granularity(
    path: &str,
    repository_path: &str,
    granularity: ModuleGranularity,
    crate_roots: &[String],
) -> String {
    let rel = repo_relative_path(path, repository_path);
    if rel.starts_with("external:") {
        return rel;
    }
    match granularity {
        ModuleGranularity::Directory => extract_module_from_path(&rel),
        ModuleGranularity::File => {
            let t = rel.trim_end_matches('/');
            if t.is_empty() {
                "root".to_string()
            } else {
                t.to_string()
            }
        }
        ModuleGranularity::Crate => {
            let mut best: Option<&str> = None;
            for root in crate_roots {
                if rel == *root || rel.starts_with(&format!("{root}/")) {
                    if best.map(|b| root.len() > b.len()).unwrap_or(true) {
                        best = Some(root.as_str());
                    }
                }
            }
            best.map(str::to_string)
                .unwrap_or_else(|| extract_module_from_path(&rel))
        }
    }
}

/// Discover package/crate roots under `repository_path` (repo-relative paths).
///
/// Looks for Cargo.toml, package.json, go.mod, pyproject.toml, setup.py, CMakeLists.txt.
pub fn discover_crate_roots(repository_path: &str) -> Vec<String> {
    use std::path::{Path, PathBuf};
    let root = Path::new(repository_path);
    if !root.is_dir() {
        return Vec::new();
    }
    let markers = [
        "Cargo.toml",
        "package.json",
        "go.mod",
        "pyproject.toml",
        "setup.py",
        "CMakeLists.txt",
    ];
    let skip_dirs = [
        ".git",
        "target",
        "node_modules",
        ".venv",
        "venv",
        "__pycache__",
        "dist",
        "build",
        ".cortex",
    ];
    let mut roots: Vec<String> = Vec::new();
    let mut stack = vec![root.to_path_buf()];
    while let Some(dir) = stack.pop() {
        let meta = match std::fs::read_dir(&dir) {
            Ok(m) => m,
            Err(_) => continue,
        };
        let mut is_pkg = false;
        let mut children: Vec<PathBuf> = Vec::new();
        for entry in meta.flatten() {
            let name = entry.file_name();
            let name_str = name.to_string_lossy();
            if entry.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                if skip_dirs.iter().any(|s| *s == name_str) {
                    continue;
                }
                children.push(entry.path());
            } else if markers.iter().any(|m| *m == name_str) {
                is_pkg = true;
            }
        }
        if is_pkg {
            if let Ok(rel) = dir.strip_prefix(root) {
                let key = rel.to_string_lossy().replace('\\', "/");
                if key.is_empty() {
                    roots.push(".".to_string());
                } else {
                    roots.push(key);
                }
            }
        }
        // Do not recurse into nested packages' whole trees for discovery of *this*
        // package's children — still walk children to find nested crates (Cargo workspace).
        stack.extend(children);
    }
    roots.sort_by(|a, b| b.len().cmp(&a.len()).then_with(|| a.cmp(b)));
    roots.dedup();
    roots
}

/// True when `module` matches include prefix with path-segment boundary
/// (`crates/foo` matches `crates/foo` and `crates/foo/src`, not `crates/foobar`).
pub fn path_prefix_matches(module: &str, prefix: &str) -> bool {
    let p = prefix
        .replace('\\', "/")
        .trim()
        .trim_start_matches("./")
        .trim_end_matches('/')
        .to_string();
    if p.is_empty() || p == "." {
        return true;
    }
    module == p || module.starts_with(&format!("{p}/"))
}

/// Trait / interface / abstract classifiers count toward abstractness A.
pub fn is_abstract_kind(kind: &str) -> bool {
    let upper = kind.to_ascii_uppercase();
    upper == "TRAIT"
        || upper == "INTERFACE"
        || upper.contains("ABSTRACT")
        || upper == "PROTOCOL"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ProjectSymbolIndex, SymbolLocation};
    use std::collections::HashMap;

    #[test]
    fn coupling_analyzer_new() {
        let analyzer = CouplingAnalyzer::new();
        assert!(analyzer.dependencies.is_empty());
        assert!(analyzer.dependents.is_empty());
    }

    #[test]
    fn add_dependency() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_dependency("module_a", "module_b");

        assert!(analyzer.dependencies.contains_key("module_a"));
        assert!(analyzer.dependents.contains_key("module_b"));
    }

    #[test]
    fn analyze_coupling_empty() {
        let analyzer = CouplingAnalyzer::new();
        let metrics = analyzer.analyze_coupling("nonexistent");

        assert_eq!(metrics.ca, 0);
        assert_eq!(metrics.ce, 0);
        assert_eq!(metrics.instability, 0.0);
    }

    #[test]
    fn analyze_coupling_with_deps() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_dependency("a", "b");
        analyzer.add_dependency("a", "c");
        analyzer.add_dependency("d", "a");

        let metrics = analyzer.analyze_coupling("a");

        assert_eq!(metrics.ca, 1); // d depends on a
        assert_eq!(metrics.ce, 2); // a depends on b and c
        assert!(metrics.instability > 0.5);
    }

    #[test]
    fn cohesion_type_ordering() {
        assert!(matches!(CohesionType::Functional, CohesionType::Functional));
        assert_ne!(CohesionType::Functional, CohesionType::Coincidental);
    }

    #[test]
    fn analyze_cohesion_empty() {
        let analyzer = CouplingAnalyzer::new();
        let metrics = analyzer.analyze_cohesion("MyClass", &[], &[]);

        assert_eq!(metrics.method_count, 0);
        assert_eq!(metrics.field_count, 0);
        assert_eq!(metrics.cohesion_type, CohesionType::Coincidental);
    }

    #[test]
    fn analyze_cohesion_with_methods() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_field_access("get_name", "name");
        analyzer.add_field_access("set_name", "name");
        analyzer.add_field_access("get_age", "age");

        let methods = vec![
            "get_name".to_string(),
            "set_name".to_string(),
            "get_age".to_string(),
        ];
        let fields = vec!["name".to_string(), "age".to_string()];

        let metrics = analyzer.analyze_cohesion("Person", &methods, &fields);

        assert_eq!(metrics.method_count, 3);
        assert_eq!(metrics.field_count, 2);
    }

    #[test]
    fn find_unstable_modules() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_dependency("unstable", "dep1");
        analyzer.add_dependency("unstable", "dep2");
        analyzer.add_dependency("unstable", "dep3");

        let unstable = analyzer.find_unstable_modules();
        assert!(!unstable.is_empty());
    }

    #[test]
    fn find_circular_dependencies_none() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_dependency("a", "b");
        analyzer.add_dependency("b", "c");

        let cycles = analyzer.find_circular_dependencies();
        assert!(cycles.is_empty());
    }

    #[test]
    fn find_circular_dependencies_with_cycle() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_dependency("a", "b");
        analyzer.add_dependency("b", "c");
        analyzer.add_dependency("c", "a");

        let cycles = analyzer.find_circular_dependencies();
        assert!(!cycles.is_empty());
    }

    #[test]
    fn system_coupling_score() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_dependency("a", "b");
        analyzer.add_dependency("c", "d");

        let score = analyzer.system_coupling_score();
        assert!((0.0..=1.0).contains(&score));
    }

    #[test]
    fn coupling_type_display() {
        assert_eq!(CouplingType::None.to_string(), "none");
        assert_eq!(CouplingType::Data.to_string(), "data");
        assert_eq!(CouplingType::Content.to_string(), "content");
    }

    #[test]
    fn cohesion_type_display() {
        assert_eq!(CohesionType::Functional.to_string(), "functional");
        assert_eq!(CohesionType::Coincidental.to_string(), "coincidental");
    }

    #[test]
    fn coupling_metrics_serialization() {
        let metrics = CouplingMetrics {
            module: "test".to_string(),
            ca: 5,
            ce: 3,
            instability: 0.375,
            abstractness: 0.5,
            distance: 0.125,
            relations: vec![],
        };
        let json = serde_json::to_string(&metrics).unwrap();
        assert!(json.contains("test"));
        assert!(json.contains("instability"));
    }

    #[test]
    fn cohesion_metrics_serialization() {
        let metrics = CohesionMetrics {
            module: "MyClass".to_string(),
            lcom: 0.25,
            cohesion_type: CohesionType::Functional,
            method_count: 5,
            field_count: 3,
            shared_field_methods: 8,
            cohesion_score: 0.75,
        };
        let json = serde_json::to_string(&metrics).unwrap();
        assert!(json.contains("MyClass"));
        assert!(json.contains("functional"));
    }

    #[test]
    fn test_temporal_cohesion_reachable() {
        let analyzer = CouplingAnalyzer::new();
        let cohesion_type = analyzer.determine_cohesion_type(0.55, 5, 3);
        assert_eq!(cohesion_type, CohesionType::Temporal);
    }

    #[test]
    fn test_coupling_from_context() {
        let mut module_dependencies: HashMap<String, HashSet<String>> = HashMap::new();
        module_dependencies.insert("src/a".to_string(), HashSet::from([String::from("src/b")]));

        let mut callees: HashMap<String, HashSet<String>> = HashMap::new();
        callees.insert("fa".to_string(), HashSet::from([String::from("fb")]));
        let mut definitions: HashMap<String, Vec<SymbolLocation>> = HashMap::new();
        definitions.insert(
            "fb".to_string(),
            vec![SymbolLocation {
                file_path: "src/b/mod.rs".to_string(),
                line_number: 3,
                kind: "FUNCTION".to_string(),
            }],
        );

        let context = crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            module_dependencies,
            callees,
            definitions,
            ..Default::default()
        });

        let analyzer = CouplingAnalyzer::from_context(&context);
        let metrics = analyzer.analyze_coupling("src/a");
        assert!(metrics.ce >= 1, "expected outgoing dependency from context");
    }

    #[test]
    fn abstractness_traits_only() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_type("src/api", "TRAIT");
        analyzer.add_type("src/api", "INTERFACE");
        let metrics = analyzer.analyze_coupling("src/api");
        assert!((metrics.abstractness - 1.0).abs() < f64::EPSILON);
    }

    #[test]
    fn abstractness_structs_only() {
        let mut analyzer = CouplingAnalyzer::new();
        analyzer.add_type("src/data", "STRUCT");
        analyzer.add_type("src/data", "CLASS");
        analyzer.add_type("src/data", "ENUM");
        let metrics = analyzer.analyze_coupling("src/data");
        assert!((metrics.abstractness - 0.0).abs() < f64::EPSILON);
    }

    #[test]
    fn abstractness_mixed_distance() {
        let mut analyzer = CouplingAnalyzer::new();
        // Ideal stable abstract core: high Ca, low Ce, high A → D≈0
        analyzer.add_dependency("leaf", "core");
        analyzer.add_dependency("other", "core");
        analyzer.add_type("core", "TRAIT");
        analyzer.add_type("core", "TRAIT");
        let core = analyzer.analyze_coupling("core");
        assert_eq!(core.ca, 2);
        assert_eq!(core.ce, 0);
        assert!((core.instability - 0.0).abs() < f64::EPSILON);
        assert!((core.abstractness - 1.0).abs() < f64::EPSILON);
        assert!((core.distance - 0.0).abs() < f64::EPSILON);

        // Zone of pain: concrete + stable (high Ca, low Ce, A=0) → high D
        analyzer.add_dependency("a", "pain");
        analyzer.add_dependency("b", "pain");
        analyzer.add_dependency("c", "pain");
        analyzer.add_type("pain", "STRUCT");
        let pain = analyzer.analyze_coupling("pain");
        assert_eq!(pain.ce, 0);
        assert!(pain.ca >= 3);
        assert!((pain.abstractness - 0.0).abs() < f64::EPSILON);
        assert!((pain.distance - 1.0).abs() < f64::EPSILON);

        // Unstable concrete leaf sits on main sequence (A=0,I=1 → D=0)
        analyzer.add_dependency("leaf", "x");
        analyzer.add_dependency("leaf", "y");
        analyzer.add_type("leaf", "STRUCT");
        let leaf = analyzer.analyze_coupling("leaf");
        assert!(leaf.instability > 0.5);
        assert!((leaf.abstractness - 0.0).abs() < f64::EPSILON);
        assert!(leaf.distance < 0.5);
    }

    #[test]
    fn is_abstract_kind_helpers() {
        assert!(is_abstract_kind("TRAIT"));
        assert!(is_abstract_kind("Interface"));
        assert!(is_abstract_kind("ABSTRACT_CLASS"));
        assert!(is_abstract_kind("Protocol"));
        assert!(!is_abstract_kind("STRUCT"));
        assert!(!is_abstract_kind("CLASS"));
        // PascalCase graph kinds
        assert!(is_abstract_kind("Trait"));
        assert!(!is_abstract_kind("Struct"));
    }

    #[test]
    fn repo_relative_path_strips_prefix() {
        let repo = "/run/media/alex/artefacts/projects/open/codecortex";
        let abs = format!("{repo}/crates/cortex-analyzer/src/lib.rs");
        assert_eq!(
            repo_relative_path(&abs, repo),
            "crates/cortex-analyzer/src/lib.rs"
        );
        assert_eq!(
            module_key_from_path(&abs, repo),
            "crates/cortex-analyzer/src"
        );
    }

    #[test]
    fn from_context_wires_field_accesses() {
        let mut field_accesses: HashMap<String, HashSet<String>> = HashMap::new();
        field_accesses.insert("m1".into(), HashSet::from(["f1".into()]));
        field_accesses.insert("m2".into(), HashSet::from(["f1".into()]));

        let context = crate::ProjectAnalysisContext::from_symbols_for_tests(ProjectSymbolIndex {
            field_accesses,
            ..Default::default()
        });
        let analyzer = CouplingAnalyzer::from_context(&context);
        let methods = vec!["m1".into(), "m2".into()];
        let fields = vec!["f1".into()];
        let metrics = analyzer.analyze_cohesion("mod", &methods, &fields);
        assert_eq!(metrics.shared_field_methods, 1);
        assert!(metrics.lcom < 1.0);
    }
}
