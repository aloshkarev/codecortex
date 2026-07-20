# Fixes — cortex-graph

Audit: `crate-audit-2026-07-20-cac866a7`  
Post-fix tests: **pass** (`cargo test -p cortex-graph -- --test-threads=1` — 101 unit + 18 live + 3 doctests)

## Summary

| Severity | Finding | Action |
| --- | --- | --- |
| Important | Cross-project FUNCTION/CLASS kind filters | PascalCase Function/Class |
| Important | No GRAPH.QUERY timeout | Wired 300s timeout on FalkorDbClient |
| Important | kind via Debug | Write `cypher_label()` |
| Minor | TimeoutExecutor type tiers unused | Deferred |
| Minor | Blackboard serial batch | Deferred |

---

### 1. Cross-project kind casing

**File:** `crates/cortex-graph/src/cross_project.rs`

`list_repositories_with_stats` now counts `n.kind = 'Function'` / `'Class'`, matching write path.

### 2. Per-query timeout

**File:** `crates/cortex-graph/src/falkordb.rs`

- `DEFAULT_GRAPH_QUERY_TIMEOUT = 300s`
- `graph_query` wraps `GRAPH.QUERY` in `tokio::time::timeout`
- `with_query_timeout` / `query_timeout()` for overrides

### 3. Node kind property contract

**File:** `crates/cortex-graph/src/client.rs`

Single + bulk node upserts set `n.kind` from `EntityKind::cypher_label()`.

### 4. Writer wording

**File:** `crates/cortex-graph/src/writer.rs` — Memgraph → FalkorDB UNWIND description.
