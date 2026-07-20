# Findings — cortex-graph

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (101 unit; 18 live; 5 ignored env/Docker; 3 doctests)

---

## [Important] Cross-project stats filtered on SCREAMING kind values

**Evidence:** `crates/cortex-graph/src/cross_project.rs:189-190` (pre-fix)

```cypher
count(CASE WHEN n.kind = 'FUNCTION' THEN 1 END) AS functions,
count(CASE WHEN n.kind = 'CLASS' THEN 1 END) AS classes
```

Write path stores `n.kind` as PascalCase via `EntityKind::cypher_label()` / former `format!("{:?}", kind)` (`Function`, `Class`). Stats counters always returned **0**.

**Impact:** `list_repositories_with_stats` misreports function/class counts for multi-repo tooling.

**Status:** addressed

---

## [Important] GRAPH.QUERY had no wall-clock timeout

**Evidence:** `crates/cortex-graph/src/falkordb.rs` `graph_query` (pre-fix); `TimeoutExecutor` exported but unused on the live path; `BackendConfig::query_timeout` never applied.

A hung Redis/FalkorDB call held the connection mutex indefinitely and blocked the write path.

**Status:** addressed — per-query `tokio::time::timeout` default 300s (`DEFAULT_GRAPH_QUERY_TIMEOUT`), overridable via `FalkorDbClient::with_query_timeout`.

---

## [Important] Node kind property not explicitly bound to cypher_label contract

**Evidence:** `client.rs` bulk/single upsert used `format!("{:?}", node.kind)` for `n.kind`.

Debug form currently matches `cypher_label()` for all `EntityKind` variants, but the public contract for filters and labels is `cypher_label()` (PascalCase). Using Debug was brittle and undocumentable.

**Status:** addressed — writes use `node.kind.cypher_label()`.

---

## [Minor] TimeoutExecutor / BackendConfig still not type-aware

`TimeoutExecutor` remains a caller-side helper; `BackendConfig::query_timeout` is not plumbed into `GraphClient::connect`. Per-query budget is a flat 300s on the client, not read/write/batch differentiated.

**Status:** open

---

## [Minor] Blackboard batch is serial MERGEs

**Evidence:** `blackboard.rs` `write_insights_batch` loops `write_insight` per row (no UNWIND).

**Status:** open (perf)

---

## [Minor] Writer docs still said Memgraph (pre-fix wording)

**Status:** addressed in writer module docs only

---

## [Nit] Bundle decode defaults unknown kinds to File / Contains

**Status:** open (defensive)

---

## [Nit] Blackboard OPTIONAL MATCH by path / qualified_name is multi-repo ambiguous

**Status:** open
