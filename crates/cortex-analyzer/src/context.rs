use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use cortex_core::Result;
use cortex_graph::GraphClient;
use serde::{Deserialize, Serialize};

use crate::coupling::{module_key_from_path, repo_relative_path};
use crate::symbol_resolve::type_definition_kind_cypher_predicate;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SymbolLocation {
    pub file_path: String,
    pub line_number: u32,
    pub kind: String,
}

/// Type-level definition used for abstractness / architecture metrics.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TypeDefInfo {
    pub name: String,
    pub file_path: String,
    pub line_number: u32,
    pub kind: String,
}

#[derive(Debug, Clone, Default)]
pub struct ProjectSymbolIndex {
    pub definitions: HashMap<String, Vec<SymbolLocation>>,
    pub callers: HashMap<String, HashSet<String>>,
    pub callees: HashMap<String, HashSet<String>>,
    pub imports: HashMap<String, Vec<String>>,
    pub module_dependents: HashMap<String, HashSet<String>>,
    pub module_dependencies: HashMap<String, HashSet<String>>,
    pub all_functions: HashSet<String>,
    pub all_types: HashSet<String>,
    /// Type definitions with path and kind (for abstractness / architecture metrics).
    pub type_definitions: Vec<TypeDefInfo>,
    /// Method/function name → fields accessed (from FIELD_ACCESS edges) for LCOM.
    pub field_accesses: HashMap<String, HashSet<String>>,
    /// Raw CALLS file path pairs (possibly absolute) for re-keying under crate/file granularity.
    pub call_path_edges: Vec<(String, String)>,
}

impl ProjectSymbolIndex {
    pub fn has_callers(&self, function_name: &str) -> bool {
        self.callers
            .get(function_name)
            .is_some_and(|callers| !callers.is_empty())
    }

    pub fn caller_count(&self, function_name: &str) -> usize {
        self.callers.get(function_name).map_or(0, HashSet::len)
    }

    pub fn is_defined(&self, function_name: &str) -> bool {
        self.all_functions.contains(function_name)
    }

    pub fn importers_of(&self, module_name: &str) -> Vec<&str> {
        self.imports
            .iter()
            .filter(|(_, modules)| modules.iter().any(|m| m == module_name))
            .map(|(path, _)| path.as_str())
            .collect()
    }

    pub fn dependents_of(&self, module_name: &str) -> Option<&HashSet<String>> {
        self.module_dependents.get(module_name)
    }
}

#[derive(Clone)]
pub struct ProjectAnalysisContext {
    graph: Option<GraphClient>,
    repository_path: String,
    branch: Option<String>,
    symbols: Arc<ProjectSymbolIndex>,
}

impl ProjectAnalysisContext {
    pub async fn build(
        graph: GraphClient,
        repository_path: String,
        branch: Option<String>,
    ) -> Result<Self> {
        let symbols =
            Arc::new(Self::load_symbol_index(&graph, &repository_path, branch.as_deref()).await?);
        Ok(Self {
            graph: Some(graph),
            repository_path,
            branch,
            symbols,
        })
    }

    pub fn symbols(&self) -> &ProjectSymbolIndex {
        &self.symbols
    }

    pub fn repository_path(&self) -> &str {
        &self.repository_path
    }

    pub fn branch(&self) -> Option<&str> {
        self.branch.as_deref()
    }

    pub fn graph(&self) -> Option<&GraphClient> {
        self.graph.as_ref()
    }

    #[cfg(test)]
    pub(crate) fn from_symbols_for_tests(symbols: ProjectSymbolIndex) -> Self {
        Self {
            graph: None,
            repository_path: "test-repo".to_string(),
            branch: Some("test".to_string()),
            symbols: Arc::new(symbols),
        }
    }

    #[cfg(test)]
    pub(crate) fn from_symbols_for_tests_with_repo(
        symbols: ProjectSymbolIndex,
        repository_path: impl Into<String>,
        branch: Option<String>,
    ) -> Self {
        Self {
            graph: None,
            repository_path: repository_path.into(),
            branch,
            symbols: Arc::new(symbols),
        }
    }

    async fn load_symbol_index(
        graph: &GraphClient,
        repository_path: &str,
        branch: Option<&str>,
    ) -> Result<ProjectSymbolIndex> {
        let mut index = ProjectSymbolIndex::default();

        let definitions_rows = query_definitions(graph, repository_path, branch).await?;
        for row in definitions_rows {
            let Some(name) = row.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            let raw_path = row
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let file_path = repo_relative_path(raw_path, repository_path);
            let line_number = row
                .get("line")
                .and_then(|v| v.as_u64())
                .map_or(0, |n| n as u32);
            let kind = row
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();

            if !name.is_empty() {
                index.all_functions.insert(name.to_string());
                index
                    .definitions
                    .entry(name.to_string())
                    .or_default()
                    .push(SymbolLocation {
                        file_path,
                        line_number,
                        kind,
                    });
            }
        }

        let type_rows = query_type_definitions(graph, repository_path, branch).await?;
        for row in type_rows {
            let Some(name) = row.get("name").and_then(|v| v.as_str()) else {
                continue;
            };
            if name.is_empty() {
                continue;
            }
            index.all_types.insert(name.to_string());
            let raw_path = row
                .get("path")
                .and_then(|v| v.as_str())
                .unwrap_or_default();
            let file_path = repo_relative_path(raw_path, repository_path);
            let line_number = row
                .get("line")
                .and_then(|v| v.as_u64())
                .map_or(0, |n| n as u32);
            let kind = row
                .get("kind")
                .and_then(|v| v.as_str())
                .unwrap_or_default()
                .to_string();
            index.type_definitions.push(TypeDefInfo {
                name: name.to_string(),
                file_path,
                line_number,
                kind,
            });
        }

        // One CALLS scan: name maps for cohesion + path pairs for module Ca/Ce.
        // (A second full CALLS scan was too expensive on large monorepos.)
        let call_rows = query_calls(graph, repository_path, branch).await?;
        for row in call_rows {
            let Some(caller_name) = row.get("caller_name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(callee_name) = row.get("callee_name").and_then(|v| v.as_str()) else {
                continue;
            };

            index
                .callers
                .entry(callee_name.to_string())
                .or_default()
                .insert(caller_name.to_string());
            index
                .callees
                .entry(caller_name.to_string())
                .or_default()
                .insert(callee_name.to_string());

            // Primary module deps: cross-module CALLS via paths (IMPORTS often empty).
            if let (Some(from_path), Some(to_path)) = (
                row.get("from_path").and_then(|v| v.as_str()),
                row.get("to_path").and_then(|v| v.as_str()),
            ) {
                if !from_path.is_empty() && !to_path.is_empty() && from_path != to_path {
                    index
                        .call_path_edges
                        .push((from_path.to_string(), to_path.to_string()));
                    record_module_dep_from_paths(&mut index, from_path, to_path, repository_path);
                }
            }
        }

        let import_rows = query_imports(graph, repository_path, branch).await?;
        for row in import_rows {
            let Some(file_path) = row.get("file_path").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(module_name) = row.get("module_name").and_then(|v| v.as_str()) else {
                continue;
            };

            let rel_path = repo_relative_path(file_path, repository_path);
            index
                .imports
                .entry(rel_path)
                .or_default()
                .push(module_name.to_string());
        }

        // Secondary: Module-[:IMPORTS]->Module when present.
        let module_rows = query_module_dependencies(graph, repository_path, branch).await?;
        for row in module_rows {
            let Some(from_module) = row.get("from_module").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(to_module) = row.get("to_module").and_then(|v| v.as_str()) else {
                continue;
            };
            if from_module.is_empty() || to_module.is_empty() || from_module == to_module {
                continue;
            }

            index
                .module_dependencies
                .entry(from_module.to_string())
                .or_default()
                .insert(to_module.to_string());
            index
                .module_dependents
                .entry(to_module.to_string())
                .or_default()
                .insert(from_module.to_string());
        }

        let field_rows = query_field_accesses(graph, repository_path, branch).await?;
        for row in field_rows {
            let Some(method_name) = row.get("method_name").and_then(|v| v.as_str()) else {
                continue;
            };
            let Some(field_name) = row.get("field_name").and_then(|v| v.as_str()) else {
                continue;
            };
            if method_name.is_empty() || field_name.is_empty() {
                continue;
            }
            index
                .field_accesses
                .entry(method_name.to_string())
                .or_default()
                .insert(field_name.to_string());
        }

        Ok(index)
    }
}

/// Record a cross-module dependency derived from caller/callee file paths.
///
/// Paths may be absolute graph paths; they are normalized to repo-relative module keys.
pub(crate) fn record_module_dep_from_paths(
    index: &mut ProjectSymbolIndex,
    from_path: &str,
    to_path: &str,
    repository_path: &str,
) {
    if from_path.is_empty() || to_path.is_empty() {
        return;
    }
    let from_mod = module_key_from_path(from_path, repository_path);
    let to_mod = module_key_from_path(to_path, repository_path);
    // Never couple architecture modules via foreign absolute paths.
    if from_mod.starts_with("external:") || to_mod.starts_with("external:") {
        return;
    }
    if from_mod == to_mod {
        return;
    }
    index
        .module_dependencies
        .entry(from_mod.clone())
        .or_default()
        .insert(to_mod.clone());
    index
        .module_dependents
        .entry(to_mod)
        .or_default()
        .insert(from_mod);
}

async fn query_definitions(
    graph: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<Vec<serde_json::Value>> {
    // Function *and* Method — in-class/impl methods are Method after multi-lang extract.
    let cypher_no_branch = "MATCH (f:CodeNode)
         WHERE f.repository_path = $repo
           AND (f:Function OR f:Method)
         RETURN f.name AS name, f.path AS path, f.line_number AS line, coalesce(f.kind, 'Function') AS kind";
    let cypher_with_branch = "MATCH (f:CodeNode)
         WHERE f.repository_path = $repo AND f.branch = $branch
           AND (f:Function OR f:Method)
         RETURN f.name AS name, f.path AS path, f.line_number AS line, coalesce(f.kind, 'Function') AS kind";

    match branch {
        Some(br) => {
            graph
                .query_with_params(
                    cypher_with_branch,
                    vec![
                        ("repo", repository_path.to_string()),
                        ("branch", br.to_string()),
                    ],
                )
                .await
        }
        None => {
            graph
                .query_with_param(cypher_no_branch, "repo", repository_path)
                .await
        }
    }
}

async fn query_type_definitions(
    graph: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<Vec<serde_json::Value>> {
    // Graph stores kind as PascalCase via format!("{:?}", EntityKind); accept dual-case.
    let kind_pred = type_definition_kind_cypher_predicate("t");
    let cypher_no_branch = format!(
        "MATCH (t:CodeNode)
         WHERE t.repository_path = $repo
           AND {kind_pred}
         RETURN t.name AS name, t.path AS path, t.line_number AS line, t.kind AS kind"
    );
    let cypher_with_branch = format!(
        "MATCH (t:CodeNode)
         WHERE t.repository_path = $repo
           AND t.branch = $branch
           AND {kind_pred}
         RETURN t.name AS name, t.path AS path, t.line_number AS line, t.kind AS kind"
    );

    match branch {
        Some(br) => {
            graph
                .query_with_params(
                    &cypher_with_branch,
                    vec![
                        ("repo", repository_path.to_string()),
                        ("branch", br.to_string()),
                    ],
                )
                .await
        }
        None => {
            graph
                .query_with_param(&cypher_no_branch, "repo", repository_path)
                .await
        }
    }
}

async fn query_calls(
    graph: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<Vec<serde_json::Value>> {
    // Function|Method on both ends; require *both* ends in this repository so
    // architecture never follows CALLS into another project's symbols.
    let cypher_no_branch = "MATCH (caller:CodeNode)-[:CALLS]->(callee:CodeNode)
         WHERE caller.repository_path = $repo
           AND callee.repository_path = $repo
           AND (caller:Function OR caller:Method)
           AND (callee:Function OR callee:Method)
         RETURN caller.name AS caller_name, callee.name AS callee_name,
                caller.path AS from_path, callee.path AS to_path";
    let cypher_with_branch = "MATCH (caller:CodeNode)-[:CALLS]->(callee:CodeNode)
         WHERE caller.repository_path = $repo
           AND callee.repository_path = $repo
           AND caller.branch = $branch
           AND callee.branch = $branch
           AND (caller:Function OR caller:Method)
           AND (callee:Function OR callee:Method)
         RETURN caller.name AS caller_name, callee.name AS callee_name,
                caller.path AS from_path, callee.path AS to_path";

    match branch {
        Some(br) => {
            graph
                .query_with_params(
                    cypher_with_branch,
                    vec![
                        ("repo", repository_path.to_string()),
                        ("branch", br.to_string()),
                    ],
                )
                .await
        }
        None => {
            graph
                .query_with_param(cypher_no_branch, "repo", repository_path)
                .await
        }
    }
}

async fn query_imports(
    graph: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<Vec<serde_json::Value>> {
    let cypher_no_branch = "MATCH (f:File)-[:IMPORTS]->(m)
         WHERE f.repository_path = $repo
         RETURN f.path AS file_path, m.name AS module_name";
    let cypher_with_branch = "MATCH (f:File)-[:IMPORTS]->(m)
         WHERE f.repository_path = $repo AND f.branch = $branch
         RETURN f.path AS file_path, m.name AS module_name";

    match branch {
        Some(br) => {
            graph
                .query_with_params(
                    cypher_with_branch,
                    vec![
                        ("repo", repository_path.to_string()),
                        ("branch", br.to_string()),
                    ],
                )
                .await
        }
        None => {
            graph
                .query_with_param(cypher_no_branch, "repo", repository_path)
                .await
        }
    }
}

async fn query_module_dependencies(
    graph: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<Vec<serde_json::Value>> {
    let cypher_no_branch = "MATCH (a:Module)-[:IMPORTS]->(b:Module)
         WHERE a.repository_path = $repo
         RETURN a.name AS from_module, b.name AS to_module";
    let cypher_with_branch = "MATCH (a:Module)-[:IMPORTS]->(b:Module)
         WHERE a.repository_path = $repo AND a.branch = $branch
         RETURN a.name AS from_module, b.name AS to_module";

    match branch {
        Some(br) => {
            graph
                .query_with_params(
                    cypher_with_branch,
                    vec![
                        ("repo", repository_path.to_string()),
                        ("branch", br.to_string()),
                    ],
                )
                .await
        }
        None => {
            graph
                .query_with_param(cypher_no_branch, "repo", repository_path)
                .await
        }
    }
}

async fn query_field_accesses(
    graph: &GraphClient,
    repository_path: &str,
    branch: Option<&str>,
) -> Result<Vec<serde_json::Value>> {
    let cypher_no_branch = "MATCH (method:CodeNode)-[:FIELD_ACCESS]->(field:CodeNode)
         WHERE method.repository_path = $repo
         RETURN method.name AS method_name, field.name AS field_name";
    let cypher_with_branch = "MATCH (method:CodeNode)-[:FIELD_ACCESS]->(field:CodeNode)
         WHERE method.repository_path = $repo
           AND method.branch = $branch
           AND field.branch = $branch
         RETURN method.name AS method_name, field.name AS field_name";

    match branch {
        Some(br) => {
            graph
                .query_with_params(
                    cypher_with_branch,
                    vec![
                        ("repo", repository_path.to_string()),
                        ("branch", br.to_string()),
                    ],
                )
                .await
        }
        None => {
            graph
                .query_with_param(cypher_no_branch, "repo", repository_path)
                .await
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn record_module_dep_from_absolute_paths() {
        let repo = "/run/media/alex/artefacts/projects/open/codecortex";
        let mut index = ProjectSymbolIndex::default();
        record_module_dep_from_paths(
            &mut index,
            &format!("{repo}/crates/cortex-analyzer/src/a.rs"),
            &format!("{repo}/crates/cortex-core/src/b.rs"),
            repo,
        );
        let from = "crates/cortex-analyzer/src";
        let to = "crates/cortex-core/src";
        assert!(
            index
                .module_dependencies
                .get(from)
                .is_some_and(|s| s.contains(to)),
            "expected dep {from} -> {to}, got {:?}",
            index.module_dependencies
        );
        assert!(
            index
                .module_dependents
                .get(to)
                .is_some_and(|s| s.contains(from))
        );
    }

    #[test]
    fn record_module_dep_skips_same_module() {
        let mut index = ProjectSymbolIndex::default();
        record_module_dep_from_paths(
            &mut index,
            "crates/foo/src/a.rs",
            "crates/foo/src/b.rs",
            "/repo",
        );
        assert!(index.module_dependencies.is_empty());
    }

    #[test]
    fn extract_module_after_repo_relative() {
        use crate::coupling::extract_module_from_path;
        let repo = "/data/proj";
        let abs = "/data/proj/crates/x/src/lib.rs";
        let rel = repo_relative_path(abs, repo);
        assert_eq!(rel, "crates/x/src/lib.rs");
        assert_eq!(extract_module_from_path(&rel), "crates/x/src");
        assert_eq!(module_key_from_path(abs, repo), "crates/x/src");
    }
}
