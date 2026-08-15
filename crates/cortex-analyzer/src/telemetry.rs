//! Graph queries for telemetry spans and metrics (no new graph client).

use serde::{Deserialize, Serialize};
use serde_json::Value;

use crate::Analyzer;
use cortex_core::Result;

/// Symbol that emits a named span. Stable contract for TraceWeaver CodeSymbolMapper.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct SpanEmitter {
    pub file: String,
    pub name: String,
    pub line: u32,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub callers: Vec<String>,
}

/// Listed TelemetrySpan node.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
pub struct TelemetrySpanInfo {
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub domain: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub operation: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub crate_name: Option<String>,
}

impl Analyzer {
    /// Reverse lookup: span name → emitting functions (optional callers).
    pub async fn find_span_emitters(
        &self,
        span_name: &str,
        include_callers: bool,
        limit: usize,
    ) -> Result<Vec<SpanEmitter>> {
        let limit = limit.clamp(1, 500);
        let cypher = if include_callers {
            format!(
                "MATCH (s:TelemetrySpan {{name: $span_name}})<-[:EMITS_SPAN]-(f)\n\
                 OPTIONAL MATCH (f)<-[:CALLS*1..3]-(caller)\n\
                 RETURN f.path AS file, f.name AS name, f.line_number AS line, collect(DISTINCT caller.name)[..20] AS callers\n\
                 LIMIT {limit}"
            )
        } else {
            format!(
                "MATCH (s:TelemetrySpan {{name: $span_name}})<-[:EMITS_SPAN]-(f)\n\
                 RETURN f.path AS file, f.name AS name, f.line_number AS line\n\
                 LIMIT {limit}"
            )
        };
        let rows = self
            .query_span_params(&cypher, vec![("span_name", span_name.to_string())])
            .await?;
        Ok(parse_emitter_rows(&rows, include_callers))
    }

    /// List TelemetrySpan nodes, optionally filtered by crate name substring on emitter path.
    pub async fn list_telemetry_spans(
        &self,
        crate_filter: Option<&str>,
        limit: usize,
    ) -> Result<Vec<TelemetrySpanInfo>> {
        let limit = limit.clamp(1, 2000);
        let cypher = if crate_filter.is_some() {
            format!(
                "MATCH (s:TelemetrySpan)<-[:EMITS_SPAN]-(f)\n\
                 WHERE f.path CONTAINS $crate_filter\n\
                 RETURN DISTINCT s.name AS name, s.domain AS domain, s.operation AS operation, f.path AS path\n\
                 LIMIT {limit}"
            )
        } else {
            format!(
                "MATCH (s:TelemetrySpan)\n\
                 RETURN s.name AS name, s.domain AS domain, s.operation AS operation\n\
                 LIMIT {limit}"
            )
        };
        let params = match crate_filter {
            Some(c) => vec![("crate_filter", c.to_string())],
            None => Vec::new(),
        };
        let rows = self.query_span_params(&cypher, params).await?;
        Ok(parse_span_info_rows(&rows))
    }

    pub async fn list_telemetry_span_names(&self) -> Result<Vec<String>> {
        let rows = self
            .query_span_params(
                "MATCH (s:TelemetrySpan) RETURN DISTINCT s.name AS name ORDER BY s.name LIMIT 5000",
                Vec::new(),
            )
            .await?;
        Ok(rows
            .iter()
            .filter_map(|row| row.get("name").and_then(Value::as_str).map(str::to_string))
            .collect())
    }

    async fn query_span_params(
        &self,
        cypher: &str,
        extra: Vec<(&'static str, String)>,
    ) -> Result<Vec<Value>> {
        let (filter, mut params) = self.repo_filter_cypher("s");
        params.extend(extra);
        let query = if filter.is_empty() {
            cypher.to_string()
        } else {
            crate::analyzer::inject_repo_where(cypher, &filter)
        };
        self.graph.query_with_params(&query, params).await
    }
}

pub fn parse_emitter_rows(rows: &[Value], include_callers: bool) -> Vec<SpanEmitter> {
    let mut out = Vec::new();
    for row in rows {
        let file = row
            .get("file")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        let line = row
            .get("line")
            .and_then(Value::as_u64)
            .or_else(|| {
                row.get("line")
                    .and_then(Value::as_i64)
                    .map(|n| n.max(0) as u64)
            })
            .unwrap_or(0) as u32;
        if name.is_empty() {
            continue;
        }
        let callers = if include_callers {
            row.get("callers")
                .and_then(Value::as_array)
                .map(|a| {
                    a.iter()
                        .filter_map(|v| v.as_str().map(str::to_string))
                        .filter(|s| !s.is_empty())
                        .collect()
                })
                .unwrap_or_default()
        } else {
            Vec::new()
        };
        out.push(SpanEmitter {
            file,
            name,
            line,
            callers,
        });
    }
    out
}

pub fn parse_span_info_rows(rows: &[Value]) -> Vec<TelemetrySpanInfo> {
    let mut out = Vec::new();
    let mut seen = std::collections::BTreeSet::new();
    for row in rows {
        let name = row
            .get("name")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        if name.is_empty() || !seen.insert(name.clone()) {
            continue;
        }
        let crate_name = row
            .get("path")
            .and_then(Value::as_str)
            .and_then(crate_from_path);
        out.push(TelemetrySpanInfo {
            domain: row
                .get("domain")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| split_domain(&name)),
            operation: row
                .get("operation")
                .and_then(Value::as_str)
                .map(str::to_string)
                .or_else(|| split_operation(&name)),
            name,
            crate_name,
        });
    }
    out
}

fn crate_from_path(path: &str) -> Option<String> {
    let mut parts = path.split(['/', '\\']);
    while let Some(p) = parts.next() {
        if p == "crates" {
            return parts.next().map(str::to_string);
        }
    }
    None
}

fn split_domain(name: &str) -> Option<String> {
    name.split('.').nth(1).map(str::to_string)
}

fn split_operation(name: &str) -> Option<String> {
    let mut parts = name.split('.');
    let _ = parts.next()?;
    let _ = parts.next()?;
    let rest: Vec<&str> = parts.collect();
    if rest.is_empty() {
        None
    } else {
        Some(rest.join("."))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn parse_emitters_stable_contract() {
        let rows = vec![json!({
            "file": "crates/wmg-cp/src/orchestrator.rs",
            "name": "handle_access_request",
            "line": 42,
            "callers": ["ingress", "retry"]
        })];
        let emitters = parse_emitter_rows(&rows, true);
        assert_eq!(emitters.len(), 1);
        assert_eq!(emitters[0].file, "crates/wmg-cp/src/orchestrator.rs");
        assert_eq!(emitters[0].name, "handle_access_request");
        assert_eq!(emitters[0].line, 42);
        assert_eq!(emitters[0].callers, vec!["ingress", "retry"]);
    }

    #[test]
    fn parse_emitters_without_callers() {
        let rows = vec![json!({
            "file": "a.rs",
            "name": "foo",
            "line": 1
        })];
        let emitters = parse_emitter_rows(&rows, false);
        assert!(emitters[0].callers.is_empty());
    }
}
