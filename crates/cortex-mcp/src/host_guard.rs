//! Host-side guards to keep MCP tool responses bounded.

/// Default row cap for expensive graph tools when A2A host guards are disabled.
pub const DEFAULT_EXPENSIVE_ROW_LIMIT: usize = 500;

/// Resolve an expensive-tool row limit from an optional request override.
pub fn expensive_row_limit(requested: Option<usize>, max_cap: usize) -> usize {
    requested
        .unwrap_or(DEFAULT_EXPENSIVE_ROW_LIMIT)
        .clamp(1, max_cap)
}

/// Broad relationship queries that should prefer path filters on large repos.
pub fn relationship_query_needs_scope(query_type: &str) -> bool {
    matches!(
        query_type,
        "dead_code"
            | "find_all_callers"
            | "find_all_callees"
            | "module_deps"
            | "variable_scope"
            | "find_complexity"
    )
}

/// Truncate Cypher result rows for the host context; returns `(rows, was_truncated)`.
pub fn truncate_cypher_rows(
    mut rows: Vec<serde_json::Value>,
    max_rows: usize,
) -> (Vec<serde_json::Value>, bool) {
    if max_rows == 0 {
        return (rows, false);
    }
    let truncated = rows.len() > max_rows;
    if truncated {
        rows.truncate(max_rows);
    }
    (rows, truncated)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn truncates_when_over_max() {
        let rows: Vec<_> = (0..10).map(|i| json!({"n": i})).collect();
        let (out, truncated) = truncate_cypher_rows(rows, 3);
        assert!(truncated);
        assert_eq!(out.len(), 3);
        assert_eq!(out[2]["n"], 2);
    }

    #[test]
    fn no_truncate_when_under_max() {
        let rows = vec![json!({"n": 1})];
        let (out, truncated) = truncate_cypher_rows(rows, 50);
        assert!(!truncated);
        assert_eq!(out.len(), 1);
    }

    #[test]
    fn expensive_row_limit_clamps_request() {
        assert_eq!(expensive_row_limit(None, 200), 200);
        assert_eq!(expensive_row_limit(Some(0), 200), 1);
        assert_eq!(expensive_row_limit(Some(9999), 200), 200);
    }

    #[test]
    fn relationship_scope_hint_for_broad_queries() {
        assert!(relationship_query_needs_scope("dead_code"));
        assert!(!relationship_query_needs_scope("find_callers"));
    }
}
