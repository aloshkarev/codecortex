use crate::{GraphClient, GraphParam};
use cortex_core::Result;
use serde_json::Value;
use std::collections::HashMap;

/// Query builder that operates across multiple repositories.
#[derive(Debug, Clone)]
pub struct CrossProjectQueryBuilder {
    /// If None, queries all repositories. If Some, only these.
    repositories: Option<Vec<String>>,
    /// Optional branch filter. If None, queries all branches.
    branch_filter: Option<String>,
}

impl CrossProjectQueryBuilder {
    pub fn all() -> Self {
        Self {
            repositories: None,
            branch_filter: None,
        }
    }

    pub fn with_repositories(repositories: Vec<String>) -> Self {
        Self {
            repositories: Some(repositories),
            branch_filter: None,
        }
    }

    pub fn with_branch(mut self, branch: String) -> Self {
        self.branch_filter = Some(branch);
        self
    }

    /// Parameterized scope WHERE (or empty) plus bound params.
    ///
    /// Repositories bind as `$repos` (list); branch as `$branch`. User paths are
    /// never interpolated into the Cypher text.
    pub fn scope_filter(&self, node_var: &str) -> (String, HashMap<String, GraphParam>) {
        let mut conditions = Vec::new();
        let mut params = HashMap::new();
        if let Some(repos) = &self.repositories {
            conditions.push(format!("{node_var}.repository_path IN $repos"));
            params.insert(
                "repos".to_string(),
                GraphParam::List(repos.iter().cloned().map(GraphParam::String).collect()),
            );
        }
        if let Some(branch) = &self.branch_filter {
            conditions.push(format!("{node_var}.branch = $branch"));
            params.insert("branch".to_string(), GraphParam::String(branch.clone()));
        }
        let clause = if conditions.is_empty() {
            String::new()
        } else {
            format!("WHERE {}", conditions.join(" AND "))
        };
        (clause, params)
    }

    /// Build the WHERE clause for repository/branch filtering (`$repos` / `$branch`).
    pub fn build_scope_where(&self, node_var: &str) -> String {
        self.scope_filter(node_var).0
    }

    /// Parameterized Cypher for [`Self::find_by_name`].
    pub fn find_by_name_query(&self, name: &str) -> (String, HashMap<String, GraphParam>) {
        let (where_clause, mut params) = self.scope_filter("n");
        params.insert("name".to_string(), GraphParam::String(name.to_string()));
        let name_condition = if where_clause.is_empty() {
            "WHERE n.name CONTAINS $name"
        } else {
            "AND n.name CONTAINS $name"
        };

        let cypher = format!(
            "MATCH (n:CodeNode)
             {where_clause} {name_condition}
             RETURN n.name AS name, n.kind AS kind, n.path AS path,
                    n.line_number AS line, n.repository_path AS repository,
                    n.branch AS branch, coalesce(n.lang, '') AS language
             ORDER BY n.repository_path, n.name
             LIMIT 200"
        );
        (cypher, params)
    }

    /// Find symbols by name across all (or filtered) repositories.
    pub async fn find_by_name(&self, client: &GraphClient, name: &str) -> Result<Vec<Value>> {
        let (cypher, params) = self.find_by_name_query(name);
        client.raw_query_with_param_map(&cypher, params).await
    }

    /// Parameterized Cypher for [`Self::dead_code_cross_project`].
    pub fn dead_code_cross_project_query(&self) -> (String, HashMap<String, GraphParam>) {
        let (where_clause, params) = self.scope_filter("f");
        let cypher = format!(
            "MATCH (f:Function)
             {where_clause}
             OPTIONAL MATCH (caller:Function)-[:CALLS]->(f)
             WITH f, count(caller) AS incoming
             WHERE incoming = 0
               AND NOT f.name IN ['main', '__init__', '__main__', 'new', 'default', 'drop']
             RETURN f.name AS function, f.path AS path,
                    f.repository_path AS repository, f.branch AS branch,
                    f.line_number AS line, 'no incoming calls' AS reason
             ORDER BY f.repository_path, f.path, f.name
             LIMIT 500"
        );
        (cypher, params)
    }

    /// Find dead code across repositories in scope.
    pub async fn dead_code_cross_project(&self, client: &GraphClient) -> Result<Vec<Value>> {
        let (cypher, params) = self.dead_code_cross_project_query();
        client.raw_query_with_param_map(&cypher, params).await
    }

    /// Find functions with the same name across different repositories.
    pub async fn find_similar_across_repos(
        &self,
        client: &GraphClient,
        min_repos: usize,
    ) -> Result<Vec<Value>> {
        self.find_similar_across_repos_filtered(client, min_repos, None)
            .await
    }

    /// Parameterized Cypher for [`Self::find_similar_across_repos_filtered`].
    pub fn find_similar_across_repos_filtered_query(
        &self,
        min_repos: usize,
        name_contains: Option<&str>,
    ) -> (String, HashMap<String, GraphParam>) {
        let (where_clause, mut params) = self.scope_filter("f");
        params.insert("min_repos".to_string(), GraphParam::Int(min_repos as i64));
        let name_pred = if let Some(needle) = name_contains {
            params.insert("needle".to_string(), GraphParam::String(needle.to_string()));
            " AND toLower(f.name) CONTAINS toLower($needle)"
        } else {
            ""
        };
        let match_where = if where_clause.is_empty() {
            if name_contains.is_some() {
                format!("WHERE true{name_pred}")
            } else {
                String::new()
            }
        } else {
            format!("{where_clause}{name_pred}")
        };
        let cypher = format!(
            "MATCH (f:Function)
             {match_where}
             WITH f.name AS name, collect(DISTINCT f.repository_path) AS repos,
                  collect({{path: f.path, repo: f.repository_path, line: f.line_number}}) AS locations
             WHERE size(repos) >= $min_repos
             RETURN name, size(repos) AS repo_count, repos, locations
             ORDER BY repo_count DESC, name
             LIMIT 100"
        );
        (cypher, params)
    }

    /// Like [`Self::find_similar_across_repos`] with optional case-insensitive name substring filter.
    ///
    /// The filter is applied in Cypher so it is not lost under `LIMIT` when many single-repo
    /// symbols sort before the needle alphabetically.
    pub async fn find_similar_across_repos_filtered(
        &self,
        client: &GraphClient,
        min_repos: usize,
        name_contains: Option<&str>,
    ) -> Result<Vec<Value>> {
        let (cypher, params) =
            self.find_similar_across_repos_filtered_query(min_repos, name_contains);
        client.raw_query_with_param_map(&cypher, params).await
    }

    /// Parameterized Cypher for [`Self::compare_repositories`].
    pub fn compare_repositories_query(
        repo_a: &str,
        repo_b: &str,
    ) -> (String, HashMap<String, GraphParam>) {
        let mut params = HashMap::new();
        params.insert("repo_a".to_string(), GraphParam::String(repo_a.to_string()));
        params.insert("repo_b".to_string(), GraphParam::String(repo_b.to_string()));
        let cypher = "MATCH (a:Function {repository_path: $repo_a})
             MATCH (b:Function {repository_path: $repo_b})
             WHERE a.name = b.name
             RETURN a.name AS function_name,
                    a.path AS path_a, a.line_number AS line_a,
                    b.path AS path_b, b.line_number AS line_b,
                    coalesce(a.lang, '') AS language
             ORDER BY a.name
             LIMIT 200"
            .to_string();
        (cypher, params)
    }

    /// Compare two repositories: find functions that exist in both.
    pub async fn compare_repositories(
        &self,
        client: &GraphClient,
        repo_a: &str,
        repo_b: &str,
    ) -> Result<Vec<Value>> {
        let (cypher, params) = Self::compare_repositories_query(repo_a, repo_b);
        client.raw_query_with_param_map(&cypher, params).await
    }

    /// Parameterized Cypher for [`Self::list_repositories_with_stats`].
    pub fn list_repositories_with_stats_query(&self) -> (String, HashMap<String, GraphParam>) {
        let (where_clause, params) = self.scope_filter("n");
        let cypher = format!(
            "MATCH (n:CodeNode)
             {where_clause}
             WITH n.repository_path AS repo, n.branch AS branch,
                  count(n) AS symbol_count,
                  count(CASE WHEN n.kind = 'Function' THEN 1 END) AS functions,
                  count(CASE WHEN n.kind = 'Class' THEN 1 END) AS classes
             RETURN repo, branch, symbol_count, functions, classes
             ORDER BY repo, branch"
        );
        (cypher, params)
    }

    /// List all indexed repositories with symbol counts.
    pub async fn list_repositories_with_stats(&self, client: &GraphClient) -> Result<Vec<Value>> {
        let (cypher, params) = self.list_repositories_with_stats_query();
        client.raw_query_with_param_map(&cypher, params).await
    }
}

#[cfg(test)]
mod tests {
    use super::CrossProjectQueryBuilder;
    use crate::GraphParam;

    const HOSTILE: &str = r#"O'Reilly\repo'"quote"#;

    fn param_holds_payload(
        params: &std::collections::HashMap<String, GraphParam>,
        payload: &str,
    ) -> bool {
        params.values().any(|p| match p {
            GraphParam::String(s) => s == payload,
            GraphParam::List(items) => items
                .iter()
                .any(|i| matches!(i, GraphParam::String(s) if s == payload)),
            _ => false,
        })
    }

    #[test]
    fn test_cross_project_query_builder_all() {
        let builder = CrossProjectQueryBuilder::all();
        assert!(builder.build_scope_where("n").is_empty());
    }

    #[test]
    fn test_cross_project_query_builder_filtered() {
        let builder = CrossProjectQueryBuilder::with_repositories(vec![
            "/repo/a".to_string(),
            "/repo/b".to_string(),
        ]);
        let (where_clause, params) = builder.scope_filter("n");
        assert!(where_clause.contains("n.repository_path IN $repos"));
        assert!(!where_clause.contains("/repo/a"));
        assert!(!where_clause.contains("/repo/b"));
        match params.get("repos") {
            Some(GraphParam::List(items)) => {
                assert_eq!(items.len(), 2);
            }
            other => panic!("expected $repos list, got {other:?}"),
        }
    }

    #[test]
    fn test_cross_project_query_builder_with_branch() {
        let builder = CrossProjectQueryBuilder::all().with_branch("main".to_string());
        let (where_clause, params) = builder.scope_filter("n");
        assert!(where_clause.contains("n.branch = $branch"));
        assert!(!where_clause.contains("'main'"));
        assert_eq!(
            params.get("branch"),
            Some(&GraphParam::String("main".to_string()))
        );
    }

    #[test]
    fn find_by_name_parameterizes_quotes_and_backslashes() {
        let builder = CrossProjectQueryBuilder::with_repositories(vec![HOSTILE.to_string()])
            .with_branch(HOSTILE.to_string());
        let (cypher, params) = builder.find_by_name_query(HOSTILE);
        assert!(cypher.contains("$name"), "expected $name: {cypher}");
        assert!(cypher.contains("$repos"), "expected $repos: {cypher}");
        assert!(cypher.contains("$branch"), "expected $branch: {cypher}");
        assert!(
            !cypher.contains(HOSTILE),
            "hostile payload interpolated into Cypher: {cypher}"
        );
        assert!(param_holds_payload(&params, HOSTILE));
    }

    #[test]
    fn compare_repositories_parameterizes_quotes_and_backslashes() {
        let (cypher, params) =
            CrossProjectQueryBuilder::compare_repositories_query(HOSTILE, HOSTILE);
        assert!(cypher.contains("$repo_a"));
        assert!(cypher.contains("$repo_b"));
        assert!(!cypher.contains(HOSTILE));
        assert!(param_holds_payload(&params, HOSTILE));
    }

    #[test]
    fn similar_across_repos_parameterizes_needle_and_scope() {
        let builder = CrossProjectQueryBuilder::with_repositories(vec![HOSTILE.to_string()]);
        let (cypher, params) = builder.find_similar_across_repos_filtered_query(2, Some(HOSTILE));
        assert!(cypher.contains("$needle"));
        assert!(cypher.contains("$repos"));
        assert!(cypher.contains("$min_repos"));
        assert!(!cypher.contains(HOSTILE));
        assert!(param_holds_payload(&params, HOSTILE));
    }
}
