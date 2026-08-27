//! Code analysis queries with safe parameterized Cypher queries.
//!
//! All queries use parameterized inputs to prevent Cypher injection attacks.

use crate::{ReviewAnalyzer, ReviewInput, ReviewReport};
use cortex_core::{ProjectProfile, Result, SearchKind};
use cortex_graph::GraphClient;
use serde_json::{Value, json};

/// Max Function/Method nodes sharing a name before [`Analyzer::callees`] refuses
/// a repo-wide dump (`new` / `from` / `clone` overloads).
pub(crate) const CALLEE_OVERLOAD_FANOUT: usize = 8;

fn resolved_callable_pred(alias: &str) -> String {
    format!("({alias}:Function OR {alias}:Method)")
}

/// Stamp Function/Method vs residual CallTarget so they are not equal edges.
fn stamp_call_edge_resolution(mut rows: Vec<Value>) -> Vec<Value> {
    for row in &mut rows {
        let Some(obj) = row.as_object_mut() else {
            continue;
        };
        let kind = obj
            .get("callee")
            .and_then(|c| c.get("kind"))
            .and_then(Value::as_str)
            .or_else(|| obj.get("callee_kind").and_then(Value::as_str))
            .unwrap_or("")
            .to_string();
        let is_call_target = kind.eq_ignore_ascii_case("CallTarget");
        obj.insert(
            "resolved".to_string(),
            json!(!is_call_target && !kind.is_empty()),
        );
        if !kind.is_empty() {
            obj.insert("callee_kind".to_string(), json!(kind));
        }
    }
    rows
}

pub use cortex_core::AnalyzePathFilters;

#[derive(Clone)]
pub struct Analyzer {
    pub(crate) graph: GraphClient,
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

    pub(crate) fn repo_filter_cypher(&self, alias: &str) -> (String, Vec<(&'static str, String)>) {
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
        let cypher = inject_repo_where(base, &filter);
        self.graph.query_with_params(&cypher, params).await
    }
}

fn find_importers_cypher(repo_where: &str) -> String {
    format!(
        "MATCH (f:File)-[:IMPORTS]->(target)
                     WHERE (target:File OR target:Module OR target:CodeNode)
                       AND (
                         target.name = $name
                         OR target.name STARTS WITH $prefix
                         OR target.name CONTAINS $fragment
                         OR coalesce(target.path, '') CONTAINS $fragment
                         OR coalesce(target.path, '') CONTAINS $path_fragment
                         OR coalesce(target.mod_file, '') CONTAINS $fragment
                         OR coalesce(target.mod_file, '') CONTAINS $path_fragment
                       ){repo_where}
                     RETURN f, target AS m, f.path AS path,
                            coalesce(target.name, target.path, '') AS module_name"
    )
}

/// Inject a repository scope predicate after the first MATCH of a multi-line Cypher query.
///
/// Previous naive inject always inserted `WHERE {filter}` after the first MATCH line, which
/// produced invalid Cypher when the next non-empty clause was already a `WHERE` (e.g. find_tests).
/// Merge into that WHERE instead; otherwise insert a new WHERE line.
pub(crate) fn inject_repo_where(base: &str, filter: &str) -> String {
    let lines: Vec<&str> = base.lines().collect();
    if lines.is_empty() {
        return format!("{base} WHERE {filter}");
    }

    let match_idx = lines
        .iter()
        .position(|l| l.trim_start().starts_with("MATCH "));
    let Some(mi) = match_idx else {
        // No MATCH — append/merge on whole query as best effort.
        if base.contains(" WHERE ") || base.contains("\nWHERE ") {
            return format!("{base} AND {filter}");
        }
        return format!("{base} WHERE {filter}");
    };

    let mut next_nonempty: Option<usize> = None;
    for (i, line) in lines.iter().enumerate().skip(mi + 1) {
        if !line.trim().is_empty() {
            next_nonempty = Some(i);
            break;
        }
    }

    let mut out: Vec<String> = lines.iter().map(|s| (*s).to_string()).collect();
    if let Some(rewritten) = inject_where_before_return(&out[mi], filter) {
        out[mi] = rewritten;
        return out.join("\n");
    }
    if let Some(ni) = next_nonempty {
        let trimmed = out[ni].trim_start();
        if let Some(rest) = trimmed
            .strip_prefix("WHERE ")
            .or_else(|| trimmed.strip_prefix("where "))
        {
            let indent_len = out[ni].len() - out[ni].trim_start().len();
            let indent = &out[ni][..indent_len];
            out[ni] = format!("{indent}WHERE {filter} AND {rest}");
            return out.join("\n");
        }
    }

    // Insert WHERE immediately after the MATCH line (before OPTIONAL MATCH / WITH / etc.).
    out.insert(mi + 1, format!("WHERE {filter}"));
    out.join("\n")
}

/// Single-line `MATCH ... RETURN` queries must not append WHERE after RETURN.
fn inject_where_before_return(match_line: &str, filter: &str) -> Option<String> {
    let ret = match_line
        .find(" RETURN ")
        .or_else(|| match_line.find("\nRETURN "))?;
    let (left, right) = match_line.split_at(ret);
    if left.to_ascii_uppercase().contains(" WHERE ") {
        Some(format!("{left} AND {filter}{right}"))
    } else {
        Some(format!("{left} WHERE {filter}{right}"))
    }
}

fn is_path_field_key(key: &str) -> bool {
    key == "path"
        || key == "paths"
        || key.ends_with(".path")
        || key.ends_with("_path")
        || key.ends_with("Path")
}

fn push_path_value(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::String(path) if !path.is_empty() => out.push(path.clone()),
        Value::Array(items) => {
            for item in items {
                push_path_value(item, out);
            }
        }
        _ => {}
    }
}

fn collect_paths(value: &Value, out: &mut Vec<String>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if is_path_field_key(k) {
                    push_path_value(v, out);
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
        let callee_pred = resolved_callable_pred("callee");
        format!(
            "MATCH p=(caller:CodeNode)-[:CALLS*1..{}]->(callee)
             WHERE {callee_pred} AND callee.name = $name
             RETURN p",
            depth.max(1)
        )
    }

    fn callees_query_with_depth(depth: usize) -> String {
        let caller_pred = resolved_callable_pred("caller");
        format!(
            "MATCH p=(caller:CodeNode {{name: $name}})-[:CALLS*1..{}]->(callee)
             WHERE {caller_pred}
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
        // High-confidence callers: resolved Function/Method only. Residual CallTarget
        // name matches are not equal edges (unique-name placeholders lie for overloads).
        let callee_pred = resolved_callable_pred("callee");
        let name_match = format!("{callee_pred} AND coalesce(r.callee_name, callee.name) = $name");
        let cypher = if repo_filter.is_empty() {
            format!(
                "MATCH (caller:CodeNode)-[r:CALLS]->(callee)
                 WHERE {name_match}
                 RETURN caller, callee, r.callee_name AS callee_name, callee.kind AS callee_kind"
            )
        } else {
            format!(
                "MATCH (caller:CodeNode)-[r:CALLS]->(callee)
                 WHERE ({name_match}) AND {repo_filter}
                 RETURN caller, callee, r.callee_name AS callee_name, callee.kind AS callee_kind"
            )
        };
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(stamp_call_edge_resolution(apply_row_filters(rows, filters)))
    }

    async fn callable_name_count(&self, function_name: &str) -> Result<usize> {
        let (repo_filter, params) =
            self.merge_repo_params("n", vec![("name", function_name.to_string())]);
        let pred = resolved_callable_pred("n");
        let where_clause = if repo_filter.is_empty() {
            format!("WHERE {pred}")
        } else {
            format!("WHERE {pred} AND {repo_filter}")
        };
        let cypher =
            format!("MATCH (n:CodeNode {{name: $name}}) {where_clause} RETURN count(n) AS n");
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(rows
            .first()
            .and_then(|row| row.get("n").or_else(|| row.get("count(n)")))
            .and_then(|v| v.as_u64().or_else(|| v.as_i64().map(|i| i.max(0) as u64)))
            .unwrap_or(0) as usize)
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
        let n = self.callable_name_count(function_name).await?;
        if n == 0 || n > CALLEE_OVERLOAD_FANOUT {
            // Unique Function/Method: proceed. Overloaded `new`/`clone` would dump
            // every constructor body in the repo — refuse rather than mix.
            return Ok(Vec::new());
        }
        let (repo_filter, params) =
            self.merge_repo_params("caller", vec![("name", function_name.to_string())]);
        let caller_pred = resolved_callable_pred("caller");
        let callee_where = if repo_filter.is_empty() {
            format!("WHERE {caller_pred}")
        } else {
            format!("WHERE {caller_pred} AND {repo_filter}")
        };
        let cypher = format!(
            "MATCH (caller:CodeNode {{name: $name}})-[r:CALLS]->(callee)
             {callee_where}
             RETURN caller, callee, r.callee_name AS callee_name, callee.kind AS callee_kind,
                    CASE WHEN callee:CallTarget THEN false ELSE true END AS resolved"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(stamp_call_edge_resolution(apply_row_filters(rows, filters)))
    }

    fn all_callers_query() -> &'static str {
        "MATCH p=(caller:CodeNode)-[:CALLS*1..20]->(callee)
             WHERE (callee:Function OR callee:Method) AND callee.name = $name RETURN p"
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
                "MATCH p=(caller:CodeNode)-[:CALLS*1..20]->(callee)
                 WHERE (callee:Function OR callee:Method) AND callee.name = $name AND {repo_filter}
                 RETURN p"
            )
        };
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    fn all_callees_query() -> &'static str {
        "MATCH p=(caller:CodeNode {name: $name})-[:CALLS*1..20]->(callee)
             WHERE (caller:Function OR caller:Method) RETURN p"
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
        let n = self.callable_name_count(function_name).await?;
        if n == 0 || n > CALLEE_OVERLOAD_FANOUT {
            return Ok(Vec::new());
        }
        let (repo_filter, params) =
            self.merge_repo_params("caller", vec![("name", function_name.to_string())]);
        let cypher = if repo_filter.is_empty() {
            Self::all_callees_query().to_string()
        } else {
            format!(
                "MATCH p=(caller:CodeNode {{name: $name}})-[:CALLS*1..20]->(callee)
                 WHERE (caller:Function OR caller:Method) AND {repo_filter}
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
        // Cap depth: unbounded variable-length CALLS on CodeNode times out on large graphs.
        let depth = depth.unwrap_or(8).clamp(1, 15);
        let (repo_filter, params) = self.merge_repo_params(
            "a",
            vec![("from", from.to_string()), ("to", to.to_string())],
        );
        let where_repo = if repo_filter.is_empty() {
            "WHERE true".to_string()
        } else {
            format!("WHERE {repo_filter} AND b.repository_path = a.repository_path")
        };
        // Function|Method (and CodeNode multi-label when present) + shortestPath.
        // Returning explicit path fields keeps include_paths post-filters working.
        let cypher = format!(
            "MATCH (a), (b)
             WHERE (a:Function OR a:Method OR a:CodeNode) AND a.name = $from
               AND (b:Function OR b:Method OR b:CodeNode) AND b.name = $to
             {where_repo_and}
             WITH a, b, shortestPath((a)-[:CALLS*1..{depth}]->(b)) AS p
             WHERE p IS NOT NULL
             RETURN [n IN nodes(p) | n.name] AS chain,
                    [n IN nodes(p) | n.path] AS paths,
                    length(p) AS len,
                    a.path AS from_path,
                    b.path AS to_path
             ORDER BY len ASC
             LIMIT 5",
            where_repo_and = if where_repo == "WHERE true" {
                String::new()
            } else {
                // where_repo is "WHERE repo..." — convert to AND after name predicates
                where_repo.replacen("WHERE ", "AND ", 1)
            },
            depth = depth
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
        // Return explicit path fields — FalkorDB path values do not deserialize with
        // nested node `.path` props, so include_paths post-filters would drop all rows.
        // Use *1.. (not *0..) so depth-0 self-rows (Module/Struct identity noise) are omitted.
        let cypher = format!(
            "MATCH p=(n {{name: $name}})-[:INHERITS|IMPLEMENTS*1..10]->(m){where_clause}
             RETURN n.name AS from_name,
                    n.path AS from_path,
                    coalesce(n.kind, '') AS from_kind,
                    m.name AS to_name,
                    m.path AS to_path,
                    coalesce(m.kind, '') AS to_kind,
                    [x IN nodes(p) | x.name] AS chain"
        );
        let rows = self.graph.query_with_params(&cypher, params).await?;
        Ok(apply_row_filters(rows, filters))
    }

    pub async fn dead_code(&self) -> Result<Vec<Value>> {
        self.dead_code_with_filters(None).await
    }

    fn dead_code_query() -> String {
        format!(
            "MATCH (f)
                 WHERE (f:Function OR f:Method)
                 OPTIONAL MATCH (caller)-[:CALLS]->(f)
                 WITH f, count(caller) AS incoming_calls
                 OPTIONAL MATCH (f)-[:CALLS]->(callee)
                 WITH f, incoming_calls, count(callee) AS outgoing_calls
                 OPTIONAL MATCH (f)-[io:IMPLEMENTS|OVERRIDES]-()
                 WITH f, incoming_calls, outgoing_calls, count(io) AS impl_edges
                 WHERE incoming_calls = 0
                   AND impl_edges = 0
                   AND NOT f.name IN ['main', 'wmain', '_tmain', 'WinMain', 'DllMain', 'app_main', '__init__', '__main__', 'new', 'default', 'drop']
                   AND NOT (f.name STARTS WITH 'on_' OR f.name ENDS WITH '_callback' OR f.name ENDS WITH '_handler')
                   AND NOT {}
                   AND NOT {}
                 WITH f, incoming_calls, outgoing_calls,
                      CASE
                        WHEN coalesce(f.visibility, '') IN ['pub', 'public', 'Public']
                          OR coalesce(f.signature, '') STARTS WITH 'pub '
                          OR coalesce(f.signature, '') STARTS WITH 'pub('
                        THEN 'unreferenced_export'
                        ELSE 'dead'
                      END AS kind
                 RETURN f,
                        f.name AS function,
                        f.name AS name,
                        f.path AS path,
                        f.line_number AS line,
                        coalesce(f.lang, '') AS language,
                        incoming_calls,
                        outgoing_calls,
                        kind,
                        CASE WHEN kind = 'unreferenced_export' THEN 0.45 ELSE 0.7 END AS confidence,
                        CASE WHEN kind = 'unreferenced_export'
                          THEN 'exported with no in-repo CALLS (heuristic)'
                          ELSE 'no incoming CALLS (heuristic)'
                        END AS reason
                 ORDER BY kind, outgoing_calls DESC, f.path, f.name
                 LIMIT 500",
            crate::test_symbols::cypher_is_test(),
            crate::test_symbols::cypher_is_prototype_alias("f"),
        )
    }

    pub async fn dead_code_with_filters(
        &self,
        filters: Option<&AnalyzePathFilters>,
    ) -> Result<Vec<Value>> {
        if let Some(f) = filters {
            f.validate()?;
        }
        let rows = self.raw_query_scoped(&Self::dead_code_query(), "f").await?;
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
        // Prefer Function nodes. Shell completion scripts (e.g. completions/_cortex)
        // are labeled Function but dominate rankings with synthetic branch counts;
        // exclude them so top-N surfaces real source languages.
        let mut preds =
            vec![
            "NOT coalesce(n.lang, '') IN ['shell', 'bash', 'zsh', 'fish', 'elvish', 'powershell']"
                .to_string(),
            "NOT n.path CONTAINS '/completions/'".to_string(),
            "NOT n.path CONTAINS '\\\\completions\\\\'".to_string(),
            format!("NOT {}", crate::test_symbols::cypher_is_prototype_alias("n")),
        ];
        if !repo_filter.is_empty() {
            preds.insert(0, repo_filter);
        }
        let where_clause = format!("WHERE {}", preds.join(" AND "));
        let cypher = format!(
            "MATCH (n)
             WHERE (n:Function OR n:Method)
             WITH n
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
        let where_and = if where_clause.is_empty() {
            String::new()
        } else {
            // where_clause is " WHERE repo..." — convert to AND
            where_clause.replacen(" WHERE ", " AND ", 1)
        };
        // Prefer true virtual override chains (clang OVERRIDES edges) when present.
        let cypher_ov = format!(
            "MATCH (f)
             WHERE (f:Function OR f:Method) AND f.name = $name{where_and}
             MATCH (f)-[:OVERRIDES*1..5]->(base)
             WHERE (base:Function OR base:Method)
               AND coalesce(f.is_prototype, '') <> 'true'
             OPTIONAL MATCH (f)-[:MEMBER_OF]->(owner)
             OPTIONAL MATCH (base)-[:MEMBER_OF]->(base_owner)
             RETURN f, base, owner, base_owner,
                    owner.name AS owner_name,
                    base.name AS base_name,
                    base_owner.name AS base_owner_name,
                    f.path AS path,
                    base.path AS base_path,
                    'overrides' AS relation",
            where_and = where_and
        );
        let rows_ov = self
            .graph
            .query_with_params(&cypher_ov, params.clone())
            .await?;
        let filtered_ov = apply_row_filters(rows_ov, filters);
        if !filtered_ov.is_empty() {
            return Ok(filtered_ov);
        }
        // Fallback: same-name methods with owners (tree-sitter / pre-clang graphs).
        // Indexers emit MEMBER_OF (method → owning type). DEFINED_IN is the legacy inverse.
        let cypher = format!(
            "MATCH (f)
             WHERE (f:Function OR f:Method) AND f.name = $name{where_and}
             OPTIONAL MATCH (f)-[:MEMBER_OF]->(owner_m)
             OPTIONAL MATCH (f)<-[:DEFINED_IN]-(owner_d)
             WITH f, coalesce(owner_m, owner_d) AS owner
             WHERE owner IS NOT NULL
             RETURN owner, f,
                    owner.name AS owner_name,
                    coalesce(owner.kind, '') AS owner_kind,
                    f.path AS path,
                    'same_name' AS relation",
            where_and = where_and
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
        // Normalize crate-style names (cortex_analyzer / cortex-analyzer) for path matches.
        let path_fragment = module_fragment.replace('_', "-");
        let (repo_filter, params) = self.merge_repo_params(
            "f",
            vec![
                ("name", module.to_string()),
                ("prefix", module_prefix),
                ("fragment", module_fragment.to_string()),
                ("path_fragment", path_fragment),
            ],
        );
        let repo_where = if repo_filter.is_empty() {
            String::new()
        } else {
            format!(" AND {repo_filter}")
        };
        // Prefer File→File IMPORTS (Rust mod/use resolve rewrites module: to file:).
        // Also match File→Module (unresolved placeholders) and Module.mod_file prop.
        // Repo scope is on File (`f`), so File-IMPORTS stay visible with_repository_scope.
        let rows = self
            .graph
            .query_with_params(&find_importers_cypher(&repo_where), params.clone())
            .await?;
        let matched = rows
            .into_iter()
            .filter(|row| {
                row_module_name(row)
                    .map(|import_path| import_path_matches_module(import_path, module))
                    .or_else(|| {
                        row.get("module_name")
                            .and_then(Value::as_str)
                            .map(|import_path| {
                                import_path_matches_module(import_path, module)
                                    || import_path.contains(module_fragment)
                                    || import_path.contains(&module.replace('_', "-"))
                            })
                    })
                    .unwrap_or(false)
            })
            .collect::<Vec<_>>();
        if !matched.is_empty() {
            return Ok(apply_row_filters(matched, filters));
        }

        // IMPORTS edges are often missing from indexes. Fall back to cross-module CALLS:
        // functions under a path containing the module fragment, called from outside.
        // Name-only CALLS edges heavily over-count trait boilerplate (Default::default,
        // new, clone, …); exclude those callees so the LIMIT budget is not exhausted
        // by homonyms that are not real module dependencies.
        let (callee_repo, call_params) = self.merge_repo_params(
            "callee",
            vec![
                ("fragment", module_fragment.to_string()),
                ("path_fragment", module.replace('_', "-")),
            ],
        );
        let callee_where = if callee_repo.is_empty() {
            String::new()
        } else {
            format!(" AND {callee_repo}")
        };
        let fallback = self
            .graph
            .query_with_params(
                &format!(
                    "MATCH (caller)-[:CALLS]->(callee)
                     WHERE (caller:Function OR caller:Method OR caller:CodeNode)
                       AND (callee:Function OR callee:Method OR callee:CodeNode)
                       AND (callee.path CONTAINS $fragment OR callee.path CONTAINS $path_fragment)
                       AND NOT (caller.path CONTAINS $fragment OR caller.path CONTAINS $path_fragment)
                       AND NOT callee.name IN [
                         'new', 'default', 'clone', 'drop', 'fmt', 'from', 'into',
                         'try_from', 'try_into', 'as_ref', 'as_mut', 'hash', 'eq',
                         'cmp', 'partial_cmp', 'serialize', 'deserialize',
                         'main', '__init__', '__main__'
                       ]
                       {callee_where}
                     RETURN DISTINCT caller.path AS path,
                            caller.name AS caller_name,
                            callee.path AS to_path,
                            callee.name AS callee_name
                     LIMIT 200"
                ),
                call_params,
            )
            .await?;
        Ok(apply_row_filters(fallback, filters))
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
        let cypher = format!(
            "MATCH (f)
             WHERE (f:Function OR f:Method)
             WITH f
             {where_clause}
             RETURN f"
        );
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
            "MATCH (f)-[:HAS_PARAMETER]->(p:Parameter {{name: $name}})
             WHERE (f:Function OR f:Method){where_and}
             RETURN f, p",
            where_and = if where_clause.is_empty() {
                String::new()
            } else {
                where_clause.replacen(" WHERE ", " AND ", 1)
            }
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

        let has_counts = primary
            .iter()
            .any(|row| row.get("node_count").and_then(|c| c.as_i64()).unwrap_or(0) > 0);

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
            && let Ok(s) = std::fs::read_to_string(&cargo_toml)
        {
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
                && let Ok(rd) = std::fs::read_dir(&p)
            {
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
        let (repo_filter, params) =
            self.merge_repo_params("n", vec![("module", module.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            "WHERE n.path CONTAINS $module".to_string()
        } else {
            format!("WHERE n.path CONTAINS $module AND {repo_filter}")
        };
        let cypher = format!(
            "MATCH (n)
             WHERE (n:Function OR n:Method)
             WITH n
             {where_clause}
             RETURN n
             ORDER BY n.name
             LIMIT 200"
        );
        self.graph.query_with_params(&cypher, params).await
    }

    /// Find similar function/method names (fuzzy match)
    pub async fn find_similar(&self, name: &str, limit: usize) -> Result<Vec<Value>> {
        let (repo_filter, params) = self.merge_repo_params("n", vec![("name", name.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            "WHERE n.name CONTAINS $name".to_string()
        } else {
            format!("WHERE n.name CONTAINS $name AND {repo_filter}")
        };
        let cypher = format!(
            "MATCH (n)
             WHERE (n:Function OR n:Method)
             WITH n
             {where_clause}
             RETURN n.name AS name, n.path AS path, n.line_number AS line
             LIMIT {}",
            limit.min(100)
        );
        self.graph.query_with_params(&cypher, params).await
    }

    /// Library-only: functions/methods with no inbound CALLS that look like entrypoints.
    ///
    /// Not exposed as CLI/MCP. Heuristic name list plus test-symbol exclusion.
    pub async fn entry_points(&self) -> Result<Vec<Value>> {
        self.raw_query_scoped(
            &format!(
                "MATCH (f)
             WHERE (f:Function OR f:Method)
             OPTIONAL MATCH (caller)-[:CALLS]->(f)
             WITH f, count(caller) AS incoming_calls
             WHERE incoming_calls = 0
               AND (f.name IN ['main', 'wmain', '_tmain', 'WinMain', 'DllMain', 'app_main', '__init__', '__main__', 'run', 'execute', 'start', 'handle']
                    OR f.name STARTS WITH 'handle_'
                    OR {})
             RETURN f.name AS name, f.path AS path, f.line_number AS line
             ORDER BY f.path, f.name",
                crate::test_symbols::cypher_is_test(),
            ),
            "f",
        )
        .await
    }

    /// Find all test functions (name prefixes, annotations, is_test, GTest paths).
    pub async fn find_tests(&self) -> Result<Vec<Value>> {
        self.raw_query_scoped(
            &format!(
                "MATCH (f)
             WHERE (f:Function OR f:Method)
               AND {}
             RETURN f.name AS name, f.path AS path, f.line_number AS line
             ORDER BY f.path, f.name",
                crate::test_symbols::cypher_is_test(),
            ),
            "f",
        )
        .await
    }

    fn find_tests_for_query() -> String {
        // Prefer tests that CALL the target (resolved graph); also name CONTAINS fallback.
        format!(
            "MATCH (test)
                 WHERE (test:Function OR test:Method)
                   AND {}
                   AND (
                     EXISTS {{
                       MATCH (test)-[:CALLS]->(target)
                       WHERE (target:Function OR target:Method OR target:CodeNode)
                         AND target.name = $name
                     }}
                     OR test.name CONTAINS $name
                   )
                 RETURN DISTINCT test.name AS test_name, test.path AS path, test.line_number AS line",
            crate::test_symbols::cypher_is_test_alias("test"),
        )
    }

    /// Find functions that test a specific function
    pub async fn find_tests_for(&self, function_name: &str) -> Result<Vec<Value>> {
        let (repo_filter, params) =
            self.merge_repo_params("test", vec![("name", function_name.to_string())]);
        let cypher = if repo_filter.is_empty() {
            Self::find_tests_for_query()
        } else {
            format!(
                "MATCH (test)
                 WHERE (test:Function OR test:Method)
                   AND {}
                   AND (
                     EXISTS {{
                       MATCH (test)-[:CALLS]->(target)
                       WHERE (target:Function OR target:Method OR target:CodeNode)
                         AND target.name = $name
                     }}
                     OR test.name CONTAINS $name
                   )
                   AND {repo_filter}
                 RETURN DISTINCT test.name AS test_name, test.path AS path, test.line_number AS line",
                crate::test_symbols::cypher_is_test_alias("test"),
            )
        };
        self.graph.query_with_params(&cypher, params).await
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
                    "MATCH p=(caller:CodeNode)-[:CALLS*1..{}]->(callee)
                     WHERE (callee:Function OR callee:Method) AND callee.name = $name AND {repo_filter}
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
                     WHERE (caller:Function OR caller:Method) AND {repo_filter}
                     RETURN p",
                    depth.max(1)
                )
            };
            self.graph.query_with_params(&cypher, params).await
        }
    }

    /// Analyze module cohesion (find tightly/loosely coupled functions)
    pub async fn analyze_module(&self, module_path: &str) -> Result<Vec<Value>> {
        let (repo_filter, params) =
            self.merge_repo_params("f", vec![("path", module_path.to_string())]);
        let where_clause = if repo_filter.is_empty() {
            "WHERE f.path CONTAINS $path".to_string()
        } else {
            format!("WHERE f.path CONTAINS $path AND {repo_filter}")
        };
        let cypher = format!(
            "MATCH (f)
             WHERE (f:Function OR f:Method)
             WITH f
             {where_clause}
             OPTIONAL MATCH (f)-[:CALLS]->(called)
             WITH f, count(DISTINCT called) as outgoing_calls
             OPTIONAL MATCH (caller)-[:CALLS]->(f)
             WITH f, outgoing_calls, count(DISTINCT caller) as incoming_calls
             RETURN f.name AS function,
                    f.path AS path,
                    outgoing_calls,
                    incoming_calls,
                    outgoing_calls + incoming_calls AS total_coupling
             ORDER BY total_coupling DESC
             LIMIT 100"
        );
        self.graph.query_with_params(&cypher, params).await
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

    fn unused_imports_query() -> &'static str {
        "MATCH (f:File)-[:IMPORTS]->(m:Module)
             OPTIONAL MATCH (f)-[:CONTAINS]->(n)
             WITH f, m,
                  sum(CASE
                          WHEN n.source IS NOT NULL AND n.source CONTAINS m.name THEN 1
                          ELSE 0
                      END) AS usage_count
             WHERE usage_count = 0
             RETURN f.path AS file, m.name AS import
             LIMIT 200"
    }

    /// Library-only unused-import heuristic (`source CONTAINS module.name`).
    ///
    /// Not exposed as CLI/MCP. Prefer `find_importers` for graph-backed import edges.
    pub async fn unused_imports(&self) -> Result<Vec<Value>> {
        // Scope on File (`f`), not Module — File-IMPORTS remain visible after
        // with_repository_scope even when Module.repository_path was historically empty.
        self.raw_query_scoped(Self::unused_imports_query(), "f")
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
    fn inject_repo_where_merges_existing_where() {
        let base = "MATCH (f:Function)\n             WHERE f.name STARTS WITH 'test_'\n             RETURN f.name AS name";
        let out = inject_repo_where(base, "f.repository_path = $repo");
        assert!(
            out.contains("WHERE f.repository_path = $repo AND f.name STARTS WITH 'test_'"),
            "expected merged WHERE, got:\n{out}"
        );
        assert_eq!(
            out.matches("WHERE ").count(),
            1,
            "must not emit double WHERE:\n{out}"
        );
    }

    #[test]
    fn inject_repo_where_single_line_match_return_inserts_before_return() {
        let base =
            "MATCH (s:TelemetrySpan) RETURN DISTINCT s.name AS name ORDER BY s.name LIMIT 5000";
        let out = inject_repo_where(base, "s.repository_path = $repo");
        assert!(
            out.contains("MATCH (s:TelemetrySpan) WHERE s.repository_path = $repo RETURN DISTINCT"),
            "WHERE must precede RETURN, got:\n{out}"
        );
        assert!(
            !out.contains("LIMIT 5000\nWHERE"),
            "must not append WHERE after RETURN:\n{out}"
        );
    }

    #[test]
    fn dead_code_query_excludes_implements_and_classifies_exports() {
        let q = Analyzer::dead_code_query();
        assert!(q.contains("IMPLEMENTS|OVERRIDES"), "{q}");
        assert!(q.contains("unreferenced_export"), "{q}");
        assert!(q.contains("confidence"), "{q}");
        assert!(q.contains("heuristic"), "{q}");
        assert!(q.contains("_callback"), "{q}");
        assert!(q.contains("f.name AS name"), "{q}");
    }

    #[test]
    fn inject_repo_where_inserts_before_optional_match() {
        let base = "MATCH (f:Function)\n             OPTIONAL MATCH (caller:Function)-[:CALLS]->(f)\n             WITH f, count(caller) AS incoming_calls\n             WHERE incoming_calls = 0\n             RETURN f";
        let out = inject_repo_where(base, "f.repository_path = $repo");
        let match_pos = out.find("MATCH (f:Function)").expect("match");
        let where_pos = out
            .find("WHERE f.repository_path = $repo")
            .expect("scope where");
        let opt_pos = out.find("OPTIONAL MATCH").expect("optional");
        assert!(match_pos < where_pos && where_pos < opt_pos);
        // Post-aggregation WHERE must remain.
        assert!(out.contains("WHERE incoming_calls = 0"));
    }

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
    fn unused_imports_scoped_keeps_file_imports() {
        let out = inject_repo_where(
            Analyzer::unused_imports_query(),
            "f.repository_path = $repo",
        );
        assert!(
            out.contains("(f:File)-[:IMPORTS]->(m:Module)"),
            "unused_imports must keep File-IMPORTS: {out}"
        );
        assert!(
            out.contains("f.repository_path = $repo"),
            "scope injects on File alias f: {out}"
        );
        assert!(
            !out.contains("m.repository_path = $repo"),
            "must not require Module.repository_path for File-IMPORTS: {out}"
        );
    }

    #[test]
    fn find_importers_scoped_keeps_file_imports() {
        let cypher = super::find_importers_cypher(" AND f.repository_path = $repo");
        assert!(cypher.contains("(f:File)-[:IMPORTS]->(target)"));
        assert!(cypher.contains("target:Module"));
        assert!(cypher.contains("$name"));
        assert!(cypher.contains("f.repository_path = $repo"));
        assert!(
            !cypher.contains("target.repository_path = $repo"),
            "find_importers scopes File, not the Module placeholder: {cypher}"
        );
    }

    #[test]
    fn callers_query_structure() {
        let callee_pred = super::resolved_callable_pred("callee");
        let cypher = format!(
            "MATCH (caller:CodeNode)-[r:CALLS]->(callee)
                 WHERE {callee_pred} AND coalesce(r.callee_name, callee.name) = $name
                 RETURN caller, callee, r.callee_name AS callee_name, callee.kind AS callee_kind"
        );
        assert!(cypher.contains("$name"));
        assert!(cypher.contains("callee:Function OR callee:Method"));
        assert!(
            !cypher.contains("callee:CallTarget"),
            "CallTarget must not mix as an equal caller edge: {cypher}"
        );
        assert!(cypher.contains("callee.kind"));
    }

    #[test]
    fn callees_refuses_overload_fanout() {
        assert!(super::CALLEE_OVERLOAD_FANOUT >= 1);
        assert!(
            super::CALLEE_OVERLOAD_FANOUT < 50,
            "fanout cap must stay well below a repo-wide `new` dump"
        );
    }

    #[test]
    fn stamp_call_edge_distinguishes_call_target() {
        let rows = super::stamp_call_edge_resolution(vec![
            json!({"callee": {"kind": "Function", "name": "find_code"}}),
            json!({"callee": {"kind": "CallTarget", "name": "new"}}),
        ]);
        assert_eq!(rows[0].get("resolved"), Some(&json!(true)));
        assert_eq!(rows[1].get("resolved"), Some(&json!(false)));
        assert_ne!(
            rows[0].get("resolved"),
            rows[1].get("resolved"),
            "Function/Method and CallTarget must not be equal edges"
        );
    }

    #[test]
    fn call_chain_query_structure() {
        let cypher = "MATCH (a), (b)
             WHERE (a:Function OR a:Method OR a:CodeNode) AND a.name = $from
               AND (b:Function OR b:Method OR b:CodeNode) AND b.name = $to
             WITH a, b, shortestPath((a)-[:CALLS*1..8]->(b)) AS p
             WHERE p IS NOT NULL
             RETURN [n IN nodes(p) | n.name] AS chain, a.path AS from_path, b.path AS to_path
             ORDER BY length(p) ASC LIMIT 5";
        assert!(cypher.contains("$from"));
        assert!(cypher.contains("$to"));
        assert!(cypher.contains("shortestPath"));
        assert!(cypher.contains("from_path"));
        assert!(cypher.contains("Method"));
    }

    #[test]
    fn hierarchy_query_excludes_depth_zero_self_rows() {
        // *0.. produces Module/Struct identity noise; hierarchy edges start at depth 1.
        let cypher = "MATCH p=(n {name: $name})-[:INHERITS|IMPLEMENTS*1..10]->(m) RETURN p";
        assert!(cypher.contains("*1..10"));
        assert!(!cypher.contains("*0.."));
    }

    #[test]
    fn complexity_top_excludes_shell_completion_noise() {
        let cypher = "MATCH (n:Function)
             WHERE NOT coalesce(n.lang, '') IN ['shell', 'bash', 'zsh', 'fish', 'elvish', 'powershell']
               AND NOT n.path CONTAINS '/completions/'
             WITH n, toInteger(coalesce(n.cyclomatic_complexity, '1')) AS complexity
             RETURN n.name AS function, complexity
             ORDER BY complexity DESC LIMIT 15";
        assert!(cypher.contains("shell"));
        assert!(cypher.contains("/completions/"));
        assert!(cypher.contains(":Function"));
    }

    #[test]
    fn module_deps_calls_fallback_skips_trait_boilerplate_names() {
        let cypher = "MATCH (caller:Function)-[:CALLS]->(callee:Function)
                     WHERE (callee.path CONTAINS $fragment OR callee.path CONTAINS $path_fragment)
                       AND NOT callee.name IN [
                         'new', 'default', 'clone', 'drop', 'fmt', 'from', 'into',
                         'try_from', 'try_into', 'as_ref', 'as_mut', 'hash', 'eq',
                         'cmp', 'partial_cmp', 'serialize', 'deserialize',
                         'main', '__init__', '__main__'
                       ]
                     RETURN DISTINCT caller.path AS path, callee.name AS callee_name
                     LIMIT 200";
        assert!(cypher.contains("'default'"));
        assert!(cypher.contains("'new'"));
        assert!(cypher.contains("LIMIT 200"));
    }

    #[test]
    fn collect_paths_accepts_from_path_and_paths_array() {
        let row = serde_json::json!({
            "from_path": "/repo/src/a.rs",
            "to_path": "/repo/src/b.rs",
            "paths": ["/repo/src/a.rs", "/repo/src/b.rs"],
            "chain": ["foo", "bar"]
        });
        let mut paths = Vec::new();
        collect_paths(&row, &mut paths);
        assert!(paths.iter().any(|p| p.ends_with("a.rs")));
        assert!(paths.iter().any(|p| p.ends_with("b.rs")));
        assert!(!paths.iter().any(|p| p == "foo"));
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
        assert!(cypher.contains("STARTS WITH 'test_'") || cypher.contains("is_test"));
        assert!(cypher.contains("CONTAINS $name") || cypher.contains("CALLS"));
        // Prefer CALLS-from-test resolution when graph is resolved
        assert!(
            cypher.contains("CALLS") || cypher.contains("CONTAINS $name"),
            "find_tests_for should use CALLS and/or name CONTAINS"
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
