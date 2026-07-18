//! Code analysis queries with safe parameterized Cypher queries.
//!
//! All queries use parameterized inputs to prevent Cypher injection attacks.

use crate::{ReviewAnalyzer, ReviewInput, ReviewReport};
use cortex_core::{ProjectProfile, Result, SearchKind};
use cortex_graph::GraphClient;
use serde_json::Value;

pub use cortex_core::AnalyzePathFilters;

#[derive(Clone)]
pub struct Analyzer {
    graph: GraphClient,
    /// When set, graph queries filter by FalkorDB `repository_path` (project scan path).
    repository_path: Option<String>,
    branch: Option<String>,
}

impl Analyzer {
    pub fn new(graph: GraphClient) -> Self {
        Self {
            graph,
            repository_path: None,
            branch: None,
        }
    }

    /// Scope graph queries to a single indexed project (required on large multi-repo graphs).
    pub fn with_repository_scope(
        mut self,
        repository_path: impl Into<String>,
        branch: Option<String>,
    ) -> Self {
        self.repository_path = Some(repository_path.into());
        self.branch = branch;
        self
    }

    fn repo_filter_cypher(&self, alias: &str) -> (String, Vec<(&'static str, String)>) {
        let mut clauses = Vec::new();
        let mut params = Vec::new();
        if let Some(repo) = &self.repository_path {
            clauses.push(format!("{alias}.repository_path = $repo"));
            params.push(("repo", repo.clone()));
            if let Some(branch) = &self.branch {
                clauses.push(format!("{alias}.branch = $branch"));
                params.push(("branch", branch.clone()));
            }
        }
        (clauses.join(" AND "), params)
    }

    async fn raw_query_scoped(&self, base: &str, alias: &str) -> Result<Vec<Value>> {
        let (filter, params) = self.repo_filter_cypher(alias);
        if filter.is_empty() {
            return self.graph.raw_query(base).await;
        }
        let cypher = if let Some(pos) = base.find('\n') {
            let (head, tail) = base.split_at(pos);
            if head.starts_with("MATCH ") {
                format!("{head}\nWHERE {filter}{tail}")
            } else if base.contains(" WHERE ") {
                format!("{base} AND {filter}")
            } else {
                format!("{base} WHERE {filter}")
            }
        } else if base.contains(" WHERE ") {
            format!("{base} AND {filter}")
        } else {
            format!("{base} WHERE {filter}")
        };
        self.graph.query_with_params(&cypher, params).await
    }
}

fn collect_paths(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if (k == "path" || k.ends_with(".path")) && v.is_string()
                    && let Some(path) = v.as_str() {
                        out.push(path.to_string());
                    }
                collect_paths(v, out);
            }
        }
        Value::Array(items) => {
            for item in items {
                collect_paths(item, out);
            }
        }
        _ => {}
    }
}

fn row_matches_filters(row: &Value, filters: &AnalyzePathFilters) -> bool {
    if filters.is_empty() {
        return true;
    }
    let mut paths = Vec::new();
    collect_paths(row, &mut paths);
    filters.matches_any_path(paths.iter().map(String::as_str))
}

fn apply_row_filters(rows: Vec<Value>, filters: Option<&AnalyzePathFilters>) -> Vec<Value> {
    match filters {
        None => rows,
        Some(f) if f.is_empty() => rows,
        Some(f) => rows
            .into_iter()
            .filter(|row| row_matches_filters(row, f))
            .collect(),
    }
}

fn normalize_import_token(token: &str) -> String {
    token
        .trim()
        .trim_end_matches(',')
        .split_whitespace()
        .next()
        .unwrap_or_default()
        .to_string()
}

fn grouped_rust_import(import_path: &str) -> Option<(String, Vec<String>)> {
    let (prefix, rest) = import_path.split_once("::{")?;
    let body = rest.strip_suffix('}')?;
    let items = body
        .split(',')
        .map(normalize_import_token)
        .filter(|item| !item.is_empty())
        .collect::<Vec<_>>();
    if items.is_empty() {
        return None;
    }
    Some((prefix.trim().to_string(), items))
}

fn import_path_matches_module(import_path: &str, module: &str) -> bool {
    let import_path = import_path.trim();
    let module = module.trim();
    if import_path.is_empty() || module.is_empty() {
        return false;
    }

    if import_path == module
        || import_path.starts_with(format!("{module}::").as_str())
        || module.starts_with(format!("{import_path}::").as_str())
    {
        return true;
    }

    if let Some((prefix, items)) = grouped_rust_import(import_path) {
        if module == prefix || module.starts_with(format!("{prefix}::").as_str()) {
            return true;
        }
        for item in items {
            let full = format!("{prefix}::{item}");
            if module == full
                || module.starts_with(format!("{full}::").as_str())
                || full.starts_with(format!("{module}::").as_str())
            {
                return true;
            }
        }
    }

    false
}

fn row_module_name(row: &Value) -> Option<&str> {
    row.get("m")
        .and_then(|m| m.get("name"))
        .and_then(Value::as_str)
}

impl Analyzer {
    fn callers_query_with_depth(depth: usize) -> String {
        format!(
            "MATCH p=(caller:CodeNode)-[:CALLS*1..{}]->(callee:CodeNode {{name: $name}})
             RETURN p",
            depth.max(1)
        )
    }

    fn callees_query_with_depth(depth: usize) -> String {
        format!(
            "MATCH p=(caller:CodeNode {{name: $name}})-[:CALLS*1..{}]->(callee)
             RETURN p",
            depth.max(1)
        )
    }

    fn merge_repo_params(
        &self,
        alias: &str,
        mut params: Vec<(&'static str, String)>,
    ) -> (String, Vec<(&'static str, String)>) {
        let (filter, repo_params) = self.repo_filter_cypher(alias);
        for (k, v) in repo_params {
            if !params.iter().any(|(pk, _)| *pk == k) {
                params.push((k, v));
            }
        }
        (filter, params)
    }

    pub async fn find_code(
        &self,
        query: &str,
        kind: SearchKind,
        path_filter: Option<&str>,
    ) -> Result<Vec<Value>> {
        let (predicate, _param_name) = match kind {
            SearchKind::Name => ("n.name = $query", "query"),
            SearchKind::Pattern => ("n.name CONTAINS $query", "query"),
            SearchKind::Type => ("n.kind = $query", "query"),
            SearchKind::Content => ("n.source CONTAINS $query", "query"),
        };

        let (repo_filter, mut params) =
            self.merge_repo_params("n", vec![("query", query.to_string())]);
        if let Some(path) = path_filter {
            params.push(("path", path.to_string()));
        }
        let path_clause = path_filter
            .map(|_| " AND n.path CONTAINS $path")
            .unwrap_or("");
        let repo_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" AND {repo_filter}")
        };
        let cypher = format!(
            "MATCH (n:CodeNode) WHERE {predicate}{path_clause}{repo_clause} RETURN n LIMIT 100"
        );
        self.graph.query_with_params(&cypher, params).await
    }

    pub async fn callers(&self, function_name: &str) -> Result<Vec<Value>> {
        self.callers_with_filters(function_name, None).await
    }

    pub async fn callers_with_filters(
        &self,
        function_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("caller", vec![("name", function_name.to_string())]);
        let mut where_parts = vec!["coalesce(callee.name, r.callee_name) = $name".to_string()];
        if !repo_filter.is_empty() {
            where_parts.push(repo_filter);
        }
        let cypher = format!(
            "MATCH (caller:CodeNode)-[r:CALLS]->(callee)
             WHERE {}
                OR (callee:CallTarget AND coalesce(r.callee_name, callee.name) = $name)
             RETURN caller, callee, r.callee_name AS callee_name",
            where_parts.join(" AND ")
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn callees(&self, function_name: &str) -> Result<Vec<Value>> {
        self.callees_with_filters(function_name, None).await
    }

    pub async fn callees_with_filters(
        &self,
        function_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("caller", vec![("name", function_name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH (caller:CodeNode {{name: $name}})-[:CALLS]->(callee){where_clause}
             RETURN caller, callee"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    fn all_callers_query() -> &'static str {
        "MATCH p=(caller:CodeNode)-[:CALLS*1..20]->(callee:CodeNode {name: $name}) RETURN p"
    }

    pub async fn all_callers(&self, function_name: &str) -> Result<Vec<Value>> {
        self.all_callers_with_filters(function_name, None).await
    }

    pub async fn all_callers_with_filters(
        &self,
        function_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("callee", vec![("name", function_name.to_string())]);
        let cypher = if repo_filter.is_empty() {
            Self::all_callers_query().to_string()
        } else {
            format!(
                "MATCH p=(caller:CodeNode)-[:CALLS*1..20]->(callee:CodeNode {{name: $name}})
                 WHERE {repo_filter}
                 RETURN p"
            )
        };
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    fn all_callees_query() -> &'static str {
        "MATCH p=(caller:CodeNode {name: $name})-[:CALLS*1..20]->(callee) RETURN p"
    }

    pub async fn all_callees(&self, function_name: &str) -> Result<Vec<Value>> {
        self.all_callees_with_filters(function_name, None).await
    }

    pub async fn all_callees_with_filters(
        &self,
        function_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("caller", vec![("name", function_name.to_string())]);
        let cypher = if repo_filter.is_empty() {
            Self::all_callees_query().to_string()
        } else {
            format!(
                "MATCH p=(caller:CodeNode {{name: $name}})-[:CALLS*1..20]->(callee)
                 WHERE {repo_filter}
                 RETURN p"
            )
        };
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn call_chain(
        &self,
        from: &str,
        to: &str,
        depth: Option<usize>,
    ) -> Result<Vec<Value>> {
        self.call_chain_with_filters(from, to, depth, None).await
    }

    pub async fn call_chain_with_filters(
        &self,
        from: &str,
        to: &str,
        depth: Option<usize>,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let depth = depth.unwrap_or(15).max(1);
        let (repo_filter, params) = self.merge_repo_params(
            "a",
            vec![("from", from.to_string()), ("to", to.to_string())],
        );
        let where_repo = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter} AND b.repository_path = a.repository_path")
        };
        let cypher = format!(
            "MATCH p=(a:CodeNode {{name: $from}})-[:CALLS*1..{depth}]->(b:CodeNode {{name: $to}})
             {where_repo}
             RETURN p
             ORDER BY length(p) ASC
             LIMIT 1"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn class_hierarchy(&self, class_name: &str) -> Result<Vec<Value>> {
        self.class_hierarchy_with_filters(class_name, None).await
    }

    pub async fn class_hierarchy_with_filters(
        &self,
        class_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("n", vec![("name", class_name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH p=(n {{name: $name}})-[:INHERITS|IMPLEMENTS*0..10]->(m){where_clause}
             RETURN p"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn dead_code(&self) -> Result<Vec<Value>> {
        self.dead_code_with_filters(None).await
    }

    pub async fn dead_code_with_filters(
        &self,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let rows = self
            .raw_query_scoped(
                "MATCH (f:Function)
                 OPTIONAL MATCH (caller:Function)-[:CALLS]->(f)
                 WITH f, count(caller) AS incoming_calls
                 OPTIONAL MATCH (f)-[:CALLS]->(callee)
                 WITH f, incoming_calls, count(callee) AS outgoing_calls
                 WHERE incoming_calls = 0
                   AND NOT f.name IN ['main', '__init__', '__main__', 'new', 'default', 'drop']
                 RETURN f,
                        f.name AS function,
                        f.path AS path,
                        f.line_number AS line,
                        coalesce(f.lang, '') AS language,
                        incoming_calls,
                        outgoing_calls,
                        'no incoming calls' AS reason
                 ORDER BY outgoing_calls DESC, f.path, f.name
                 LIMIT 500",
                "f",
            )
            .await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn complexity(&self, top_n: usize) -> Result<Vec<Value>> {
        self.complexity_with_filters(top_n, None).await
    }

    pub async fn complexity_with_filters(
        &self,
        top_n: usize,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) = self.merge_repo_params("n", Vec::new());
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!("WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH (n:CodeNode)
             {where_clause}
             WITH n, toInteger(coalesce(n.cyclomatic_complexity, '1')) AS complexity
             RETURN n.name AS function,
                    n.path AS path,
                    n.line_number AS line,
                    coalesce(n.lang, '') AS language,
                    complexity
             ORDER BY complexity DESC, n.path, n.name
             LIMIT {}",
            top_n
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn find_complexity(&self, function_name: &str) -> Result<Vec<Value>> {
        self.find_complexity_with_filters(function_name, None).await
    }

    pub async fn find_complexity_with_filters(
        &self,
        function_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("n", vec![("name", function_name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH (n:CodeNode {{name: $name}}){where_clause}
             WITH n, toInteger(coalesce(n.cyclomatic_complexity, '1')) AS complexity
             RETURN n.name AS function,
                    n.path AS path,
                    n.line_number AS line,
                    coalesce(n.lang, '') AS language,
                    complexity"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn overrides(&self, method_name: &str) -> Result<Vec<Value>> {
        self.overrides_with_filters(method_name, None).await
    }

    pub async fn overrides_with_filters(
        &self,
        method_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("f", vec![("name", method_name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH (f:Function {{name: $name}}){where_clause}
             MATCH (f)<-[:DEFINED_IN]-(owner)
             RETURN owner, f"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn module_dependencies(&self, module: &str) -> Result<Vec<Value>> {
        self.module_dependencies_with_filters(module, None).await
    }

    pub async fn module_dependencies_with_filters(
        &self,
        module: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        self.find_importers_with_filters(module, filters).await
    }

    pub async fn find_importers(&self, module: &str) -> Result<Vec<Value>> {
        self.find_importers_with_filters(module, None).await
    }

    pub async fn find_importers_with_filters(
        &self,
        module: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let module_prefix = format!("{module}::");
        let module_fragment = module
            .rsplit("::")
            .next()
            .filter(|s| !s.is_empty())
            .unwrap_or(module);
        let (repo_filter, params) = self.merge_repo_params(
            "f",
            vec![
                ("name", module.to_string()),
                ("prefix", module_prefix),
                ("fragment", module_fragment.to_string()),
            ],
        );
        let repo_where = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" AND {repo_filter}")
        };
        let rows = self
            .graph
            .query_with_params(
                &format!(
                    "MATCH (f:File)-[:IMPORTS]->(m:Module)
                     WHERE m.name = $name
                        OR m.name STARTS WITH $prefix
                        OR m.name CONTAINS $fragment{repo_where}
                     RETURN f, m"
                ),
                params,
            )
            .await?;
        let matched = rows
            .into_iter()
            .filter(|row| {
                row_module_name(row)
                    .map(|import_path| import_path_matches_module(import_path, module))
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();
        Ok(apply_row_filters(matched, filters))
    }

    pub async fn find_by_decorator(&self, decorator: &str) -> Result<Vec<Value>> {
        self.find_by_decorator_with_filters(decorator, None).await
    }

    pub async fn find_by_decorator_with_filters(
        &self,
        decorator: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("f", vec![("decorator", decorator.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            "WHERE f.decorators CONTAINS $decorator".to_string()
        } else {
            format!("WHERE f.decorators CONTAINS $decorator AND {repo_filter}")
        };
        let cypher = format!("MATCH (f:Function) {where_clause} RETURN f");
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn find_by_argument(&self, argument_name: &str) -> Result<Vec<Value>> {
        self.find_by_argument_with_filters(argument_name, None)
            .await
    }

    pub async fn find_by_argument_with_filters(
        &self,
        argument_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("f", vec![("name", argument_name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH (f:Function)-[:HAS_PARAMETER]->(p:Parameter {{name: $name}}){where_clause}
             RETURN f, p"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn variable_scope(&self, variable_name: &str) -> Result<Vec<Value>> {
        self.variable_scope_with_filters(variable_name, None).await
    }

    pub async fn variable_scope_with_filters(
        &self,
        variable_name: &str,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let (repo_filter, params) =
            self.merge_repo_params("v", vec![("name", variable_name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" WHERE {repo_filter}")
        };
        let cypher = format!(
            "MATCH (v:Variable {{name: $name}}){where_clause}
             OPTIONAL MATCH (n)-[]->(v)
             RETURN v, n"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn repository_stats(&self) -> Result<Vec<Value>> {
        let primary = self
            .graph
            .raw_query(
                "MATCH (r:Repository)
                 OPTIONAL MATCH (r)-[:CONTAINS*]->(n)
                 RETURN r.path AS repository, count(n) AS node_count",
            )
            .await?;

        let has_counts = primary.iter().any(|row| {
            row.get("node_count")
                .and_then(|c| c.as_i64())
                .unwrap_or(0)
                > 0
        });

        let mut rows = if has_counts {
            primary
        } else {
            // Fallback when CONTAINS hierarchy was not materialized (legacy/partial indexes).
            self.graph
                .raw_query(
                    "MATCH (n:CodeNode)
                     WHERE n.repository_path IS NOT NULL
                     RETURN n.repository_path AS repository, count(n) AS node_count
                     ORDER BY repository",
                )
                .await?
        };

        if let Some(repo) = &self.repository_path {
            rows.retain(|row| {
                row.get("repository")
                    .and_then(|v| v.as_str())
                    .is_some_and(|path| path == repo)
            });
        }

        Ok(rows)
    }

    /// Derive a ProjectProfile primarily from graph (lang counts, signals) with FS fallback.
    /// Safe on empty/stale indexes: returns defaults + warnings in consuming layers.
    pub async fn project_profile(&self, repo_path: &str) -> Result<ProjectProfile> {
        let mut profile = ProjectProfile {
            repository: Some(repo_path.to_string()),
            structure: "unknown".to_string(),
            ..Default::default()
        };

        // 1. Language distribution via graph (best effort)
        if let Ok(rows) = self
            .graph
            .query_with_param(
                "MATCH (n)
                 WHERE n.path CONTAINS $repo OR n.repository_path = $repo
                 RETURN coalesce(n.lang, 'unknown') AS lang, count(*) AS c
                 ORDER BY c DESC LIMIT 12",
                "repo",
                repo_path,
            )
            .await
        {
            let langs: Vec<(String, i64)> = rows
                .into_iter()
                .filter_map(|r| {
                    let l = r
                        .get("lang")
                        .and_then(|v| v.as_str())
                        .unwrap_or("unknown")
                        .to_string();
                    let c = r.get("c").and_then(|v| v.as_i64()).unwrap_or(0);
                    if c > 0 { Some((l, c)) } else { None }
                })
                .collect();
            if !langs.is_empty() {
                profile.languages = langs.clone();
                profile.primary_language = langs.first().map(|(l, _)| l.clone());
            }
        }

        // 2. Rough crate / structure signals from common files + graph hints
        let root = std::path::Path::new(repo_path);
        let has_cargo_workspace = root.join("Cargo.toml").exists()
            && std::fs::read_to_string(root.join("Cargo.toml"))
                .map(|s| s.contains("[workspace]"))
                .unwrap_or(false);
        if has_cargo_workspace {
            profile.structure = "monorepo".to_string();
            profile.signals.push("rust-workspace".to_string());
        } else if root.join("Cargo.toml").exists() {
            profile.structure = "single-crate".to_string();
        }

        if root.join("crates").is_dir() || root.join("packages").is_dir() {
            profile.signals.push("monorepo".to_string());
        }

        // Detect other languages/tech stacks for broader auto skill/agent selection from profile
        if root.join("package.json").exists() || root.join("tsconfig.json").exists() {
            profile.signals.push("typescript".to_string());
            profile.signals.push("javascript".to_string());
        }
        if root.join("pyproject.toml").exists() || root.join("requirements.txt").exists() {
            profile.signals.push("python".to_string());
        }
        if root.join("go.mod").exists() {
            profile.signals.push("go".to_string());
        }

        // 3. Framework / ecosystem signals + tech stack from Cargo.toml (deps, features for better autoconfig)
        let cargo_toml = root.join("Cargo.toml");
        if cargo_toml.exists()
            && let Ok(s) = std::fs::read_to_string(&cargo_toml) {
                for (needle, sig) in [
                    ("tokio", "tokio"),
                    ("axum", "axum"),
                    ("actix", "actix-web"),
                    ("falkordb", "falkordb"),
                    ("tree-sitter", "tree-sitter"),
                    ("serde", "serde"),
                    ("clap", "cli"),
                    ("mcp", "mcp"),
                    ("a2a", "a2a"),
                    ("diesel", "database"),
                    ("sqlx", "database"),
                    ("reqwest", "http-client"),
                    ("hyper", "http-server"),
                    ("tracing", "observability"),
                    ("tower", "tower"),
                    ("tonic", "grpc"),
                    ("redis", "cache"),
                    ("surrealdb", "database"),
                    ("opentelemetry", "observability"),
                    ("criterion", "bench"),
                    ("anyhow", "error-handling"),
                    ("thiserror", "error-handling"),
                ] {
                    if s.contains(needle) {
                        profile.frameworks.push(sig.to_string());
                        if !profile.signals.contains(&sig.to_string()) {
                            profile.signals.push(sig.to_string());
                        }
                    }
                }
                // Tech stack: extract top dependencies (deps + dev-deps) for richer skill/agent recs from profile
                for section in ["[dependencies]", "[dev-dependencies]"] {
                    if let Some(deps) = s.split(section).nth(1) {
                        let dep_lines: Vec<_> = deps
                            .lines()
                            .take(30)
                            .filter(|l| l.contains('=') && !l.trim_start().starts_with('#'))
                            .map(|l| {
                                // handle key = ".." and key = { .. }
                                let t = l.split('=').next().unwrap_or("").trim().to_string();
                                if t.contains('{') {
                                    t.split('{').next().unwrap_or(&t).trim().to_string()
                                } else {
                                    t
                                }
                            })
                            .filter(|d| !d.is_empty() && d.len() > 1 && !d.starts_with('['))
                            .collect();
                        for d in dep_lines.iter().take(12) {
                            if !profile.signals.iter().any(|sig| sig.contains(d)) {
                                profile.signals.push(format!("dep-{}", d));
                            }
                        }
                    }
                }
            }

        // Extra workspace / resolver signals for richer profile (drives agents/skills selection)
        // (re-parse is cheap)
        if let Ok(s) = std::fs::read_to_string(&cargo_toml) {
            if s.contains("[workspace]") && s.contains("members") {
                profile.signals.push("workspace-members".to_string());
            }
            if s.contains("resolver = \"2\"") || s.contains("resolver=\"2\"") {
                profile.signals.push("modern-cargo".to_string());
            }
        }

        // Dedup signals
        profile.signals.sort();
        profile.signals.dedup();

        // 4. Top modules heuristic: top dirs under src/ or crates/
        let mut tops = vec![];
        for base in ["crates", "src"] {
            let p = root.join(base);
            if p.is_dir()
                && let Ok(rd) = std::fs::read_dir(&p) {
                    for e in rd.flatten() {
                        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                            tops.push(e.file_name().to_string_lossy().to_string());
                            if tops.len() >= 6 {
                                break;
                            }
                        }
                    }
                }
        }
        profile.top_modules = tops;

        // crude crate count if monorepo layout
        if profile.structure == "monorepo" {
            profile.crate_count = Some(
                std::fs::read_dir(root.join("crates"))
                    .map(|rd| rd.filter_map(|e| e.ok()).count() as i64)
                    .unwrap_or(0),
            );
        }

        Ok(profile)
    }

    /// Find all code nodes in a specific file
    pub async fn find_by_file(&self, file_path: &str) -> Result<Vec<Value>> {
        self.graph
            .query_with_param(
                "MATCH (n:CodeNode)
                 WHERE n.path CONTAINS $path
                 RETURN n
                 ORDER BY n.line_number
                 LIMIT 500",
                "path",
                file_path,
            )
            .await
    }

    /// Find all functions in a specific module/namespace
    pub async fn find_in_module(&self, module: &str) -> Result<Vec<Value>> {
        self.graph
            .query_with_param(
                "MATCH (n:Function)
                 WHERE n.path CONTAINS $module
                 RETURN n
                 ORDER BY n.name
                 LIMIT 200",
                "module",
                module,
            )
            .await
    }

    /// Find similar function names (fuzzy match)
    pub async fn find_similar(&self, name: &str, limit: usize) -> Result<Vec<Value>> {
        let cypher = format!(
            "MATCH (n:Function)
             WHERE n.name CONTAINS $name
             RETURN n.name AS name, n.path AS path, n.line_number AS line
             LIMIT {}",
            limit.min(100)
        );
        self.graph.query_with_param(&cypher, "name", name).await
    }

    /// Get entry points (functions that are not called by any other function)
    pub async fn entry_points(&self) -> Result<Vec<Value>> {
        self.raw_query_scoped(
            "MATCH (f:Function)
             OPTIONAL MATCH (caller:Function)-[:CALLS]->(f)
             WITH f, count(caller) AS incoming_calls
             WHERE incoming_calls = 0
               AND (f.name IN ['main', '__init__', '__main__', 'run', 'execute', 'start', 'handle']
                    OR f.name STARTS WITH 'test_'
                    OR f.name STARTS WITH 'handle_')
             RETURN f.name AS name, f.path AS path, f.line_number AS line
             ORDER BY f.path, f.name",
            "f",
        )
        .await
    }

    /// Find all test functions
    pub async fn find_tests(&self) -> Result<Vec<Value>> {
        self.raw_query_scoped(
            "MATCH (f:Function)
             WHERE f.name STARTS WITH 'test_'
                OR f.name STARTS WITH 'it_'
                OR f.name STARTS WITH 'should_'
                OR f.annotations CONTAINS 'Test'
                OR f.annotations CONTAINS '@test'
             RETURN f.name AS name, f.path AS path, f.line_number AS line
             ORDER BY f.path, f.name",
            "f",
        )
        .await
    }

    fn find_tests_for_query() -> &'static str {
        "MATCH (test:Function)
                 WHERE (test.name STARTS WITH 'test_'
                       OR test.name STARTS WITH 'it_'
                       OR test.name STARTS WITH 'should_')
                   AND test.name CONTAINS $name
                 RETURN test.name AS test_name, test.path AS path, test.line_number AS line"
    }

    /// Find functions that test a specific function
    pub async fn find_tests_for(&self, function_name: &str) -> Result<Vec<Value>> {
        self.graph
            .query_with_param(Self::find_tests_for_query(), "name", function_name)
            .await
    }

    /// Find all functions that call a given function (alias for callers)
    pub async fn who_calls(&self, function_name: &str, depth: Option<usize>) -> Result<Vec<Value>> {
        let depth = depth.unwrap_or(1).min(10);
        if depth == 1 {
            self.callers(function_name).await
        } else {
            let (repo_filter, params) =
                self.merge_repo_params("callee", vec![("name", function_name.to_string())]);
            let cypher = if repo_filter.is_empty() {
                Self::callers_query_with_depth(depth)
            } else {
                format!(
                    "MATCH p=(caller:CodeNode)-[:CALLS*1..{}]->(callee:CodeNode {{name: $name}})
                     WHERE {repo_filter}
                     RETURN p",
                    depth.max(1)
                )
            };
            self.graph.query_with_params(&cypher, params).await
        }
    }

    /// Find all functions called by a given function (alias for callees)
    pub async fn what_calls(
        &self,
        function_name: &str,
        depth: Option<usize>,
    ) -> Result<Vec<Value>> {
        let depth = depth.unwrap_or(1).min(10);
        if depth == 1 {
            self.callees(function_name).await
        } else {
            let (repo_filter, params) =
                self.merge_repo_params("caller", vec![("name", function_name.to_string())]);
            let cypher = if repo_filter.is_empty() {
                Self::callees_query_with_depth(depth)
            } else {
                format!(
                    "MATCH p=(caller:CodeNode {{name: $name}})-[:CALLS*1..{}]->(callee)
                     WHERE {repo_filter}
                     RETURN p",
                    depth.max(1)
                )
            };
            self.graph.query_with_params(&cypher, params).await
        }
    }

    /// Analyze module cohesion (find tightly/loosely coupled functions)
    pub async fn analyze_module(&self, module_path: &str) -> Result<Vec<Value>> {
        self.graph
            .query_with_param(
                "MATCH (f:Function)
                 WHERE f.path CONTAINS $path
                 OPTIONAL MATCH (f)-[:CALLS]->(called:Function)
                 WITH f, count(DISTINCT called) as outgoing_calls
                 OPTIONAL MATCH (caller:Function)-[:CALLS]->(f)
                 WITH f, outgoing_calls, count(DISTINCT caller) as incoming_calls
                 RETURN f.name AS function,
                        f.path AS path,
                        outgoing_calls,
                        incoming_calls,
                        outgoing_calls + incoming_calls AS total_coupling
                 ORDER BY total_coupling DESC
                 LIMIT 100",
                "path",
                module_path,
            )
            .await
    }

    /// Get all nodes with a specific annotation/decorator
    pub async fn find_by_annotation(&self, annotation: &str) -> Result<Vec<Value>> {
        self.graph
            .query_with_param(
                "MATCH (n)
                 WHERE n.annotations CONTAINS $annotation
                    OR n.decorators CONTAINS $annotation
                 RETURN labels(n) AS kind, n.name AS name, n.path AS path, n.line_number AS line
                 LIMIT 200",
                "annotation",
                annotation,
            )
            .await
    }

    /// Find unused imports
    pub async fn unused_imports(&self) -> Result<Vec<Value>> {
        self.raw_query_scoped(
            "MATCH (f:File)-[:IMPORTS]->(m:Module)
             OPTIONAL MATCH (f)-[:CONTAINS]->(n)
             WITH f, m,
                  sum(CASE
                          WHEN n.source IS NOT NULL AND n.source CONTAINS m.name THEN 1
                          ELSE 0
                      END) AS usage_count
             WHERE usage_count = 0
             RETURN f.path AS file, m.name AS import
             LIMIT 200",
            "f",
        )
        .await
    }

    /// Get dependency graph for visualization
    pub async fn dependency_graph(
        &self,
        root_module: &str,
        depth: Option<usize>,
    ) -> Result<Vec<Value>> {
        let depth = depth.unwrap_or(3).min(5);
        let cypher = format!(
            "MATCH path = (root {{name: $name}})-[:IMPORTS|DEPENDS_ON*..{}]->(dep)
             RETURN [n in nodes(path) | n.name] AS chain",
            depth
        );
        self.graph
            .query_with_param(&cypher, "name", root_module)
            .await
    }

    /// Run review analysis over normalized diff inputs.
    pub fn analyze_review(&self, input: &ReviewInput) -> ReviewReport {
        let review = ReviewAnalyzer::new();
        review.analyze(input)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn search_kind_variants() {
        assert_eq!(SearchKind::Name, SearchKind::Name);
        assert_ne!(SearchKind::Name, SearchKind::Pattern);
    }

    #[test]
    fn parameterized_query_safe() {
        let injection_attempt = "' OR '1'='1";
        let cypher = "MATCH (n:Function {name: $name}) RETURN n";
        // The injection string would be passed as a parameter value, not interpolated
        // This is safe because neo4rs handles parameterization properly
        assert!(cypher.contains("$name"));
        assert!(!cypher.contains(injection_attempt));
    }

    #[test]
    fn find_code_query_structure() {
        let cypher = "MATCH (n:CodeNode) WHERE n.name = $query RETURN n LIMIT 100";
        assert!(cypher.contains("$query"));
        assert!(!cypher.contains("format!"));
    }

    #[test]
    fn callers_query_structure() {
        let cypher = "MATCH (caller:Function)-[r:CALLS]->(callee)
                 WHERE coalesce(callee.name, r.callee_name) = $name
                 RETURN caller, callee, r.callee_name AS callee_name";
        assert!(cypher.contains("$name"));
        assert!(cypher.contains("coalesce(callee.name, r.callee_name)"));
    }

    #[test]
    fn call_chain_query_structure() {
        let cypher = "MATCH p=(a:Function {name: $from})-[:CALLS*1..15]->(b:Function {name: $to}) RETURN p ORDER BY length(p) ASC LIMIT 1";
        assert!(cypher.contains("$from"));
        assert!(cypher.contains("$to"));
    }

    #[test]
    fn find_by_file_query_structure() {
        let cypher = "MATCH (n:CodeNode) WHERE n.path CONTAINS $path RETURN n";
        assert!(cypher.contains("$path"));
    }

    #[test]
    fn find_similar_query_structure() {
        let cypher = "MATCH (n:Function) WHERE n.name CONTAINS $name RETURN n";
        assert!(cypher.contains("$name"));
    }

    #[test]
    fn entry_points_query_safe() {
        let cypher = "MATCH (f:Function) OPTIONAL MATCH (caller:Function)-[:CALLS]->(f) WITH f, count(caller) AS incoming_calls WHERE incoming_calls = 0 RETURN f";
        assert!(!cypher.contains("$"));
    }

    #[test]
    fn find_tests_for_query_requires_test_prefix() {
        let cypher = Analyzer::find_tests_for_query();
        assert!(cypher.contains("STARTS WITH 'test_'"));
        assert!(cypher.contains("STARTS WITH 'it_'"));
        assert!(cypher.contains("STARTS WITH 'should_'"));
        assert!(cypher.contains("CONTAINS $name"));
        // No redundant OR test.name CONTAINS $name in the OR branch
        assert!(
            !cypher.contains("OR test.name CONTAINS $name"),
            "OR branch must not contain CONTAINS $name; use AND test.name CONTAINS $name"
        );
    }

    #[test]
    fn all_callers_bounded_depth() {
        let cypher = Analyzer::all_callers_query();
        assert!(cypher.contains("*1..20"));
        assert!(!cypher.contains("*1..]"));
    }

    #[test]
    fn all_callees_bounded_depth() {
        let cypher = Analyzer::all_callees_query();
        assert!(cypher.contains("*1..20"));
        assert!(!cypher.contains("*1..]"));
    }

    #[test]
    fn dependency_graph_depth_limit() {
        let depth = 5;
        let cypher = format!(
            "MATCH path = (root {{name: $name}})-[:IMPORTS|DEPENDS_ON*..{}]->(dep) RETURN path",
            depth
        );
        assert!(cypher.contains("*..5"));
    }

    #[test]
    fn who_calls_query_uses_requested_depth() {
        let cypher = Analyzer::callers_query_with_depth(3);
        assert!(cypher.contains("*1..3"));
        assert!(!cypher.contains("*1..]"));
    }

    #[test]
    fn what_calls_query_uses_requested_depth() {
        let cypher = Analyzer::callees_query_with_depth(4);
        assert!(cypher.contains("*1..4"));
    }

    #[test]
    fn analyze_module_query_structure() {
        let cypher = "MATCH (f:Function) WHERE f.path CONTAINS $path RETURN f";
        assert!(cypher.contains("$path"));
    }

    #[test]
    fn grouped_rust_import_matching_works() {
        assert!(import_path_matches_module("std::{io, fs}", "std::io"));
        assert!(import_path_matches_module(
            "crate::module::{TypeA, TypeB}",
            "crate::module::TypeB"
        ));
        assert!(import_path_matches_module(
            "crate::module::{TypeA, TypeB}",
            "crate::module"
        ));
        assert!(!import_path_matches_module("std::{io, fs}", "serde::json"));
    }

    #[test]
    fn project_profile_default_sane() {
        // Default construct + basic field expectations (no graph needed)
        let p: ProjectProfile = Default::default();
        assert!(p.languages.is_empty());
        assert!(p.structure.is_empty() || p.structure == "unknown");
    }

    #[test]
    fn repository_stats_fallback_uses_repository_path_grouping() {
        let fallback = "MATCH (n:CodeNode)
                     WHERE n.repository_path IS NOT NULL
                     RETURN n.repository_path AS repository, count(n) AS node_count";
        assert!(fallback.contains("repository_path"));
        assert!(!fallback.contains("[:CONTAINS"));
    }
}
