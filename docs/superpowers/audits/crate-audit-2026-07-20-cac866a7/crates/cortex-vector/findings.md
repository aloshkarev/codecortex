# Findings — cortex-vector

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (51 lib)

---

## [Important] HybridSearch docs claimed graph integration it does not perform

**Evidence:** `crates/cortex-vector/src/lib.rs:8-16` (pre-fix), `hybrid.rs:1-10`, `HybridResult.graph_context` always `None` in all methods

Crate-level architecture diagram and module docs stated “Combines GraphClient + VectorStore”. There is **no** `cortex-graph` dependency; `graph_context` is never populated. Callers could assume structural CALLS/INHERITS enrichment happens here.

**Impact:** Agents/integrators mis-route graph enrichment; stale API mental model.

**Fix sketch:** Rewrite docs to describe vector + metadata re-ranking only; document `GraphContext` as reserved for upper layers.

**Status:** addressed

---

## [Minor] JsonStore is fully in-memory with full-file rewrite on each upsert

**Evidence:** `json_store.rs:39-42`, `json_store.rs:81-91`, `json_store.rs:206-242`

Documented as small-deploy store; unbounded `Vec<VectorDocument>` growth and O(n) rewrite.

**Status:** open (by design for JsonStore; prefer LanceStore)

---

## [Minor] Hard-coded `EMBEDDING_DIMENSION = 1536` for store validate

**Evidence:** `lib.rs` const, `schema.rs:64-69`, `json_store`/`lancedb_store` search checks

Ollama can pad to other dims via `with_target_dimension`, but stores reject non-1536 vectors.

**Status:** open (contract: production vectors are 1536 unless stores gain configurable dim)

---

## [Nit] Metadata `kind` is free-form string (lowercase in tests)

**Evidence:** `schema.rs:168-169`, tests use `"function"`; hybrid intent boost lowercases before match

Unlike graph `EntityKind` SCREAMING_SNAKE / PascalCase labels. Documented in crate docs after audit.

**Status:** open (document-only; hybrid already lowercases)
