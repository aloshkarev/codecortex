# Findings — cortex-indexer

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (110 unit → 112 after fix; 6 doctest)

---

## [Critical] Partial discovery inferred mass file deletions

**Evidence:** `crates/cortex-indexer/src/indexer.rs` (pre-fix ~933–959)

`detect_hash_cache_deletions` treats every hash-cache path absent from the current `files` set as deleted. That is correct only when `files` is a **full** repo discovery.

Partial discovery still ran the same inference when:

1. `IndexChangePlan.changed_files` is non-empty (watch single-file / CLI `incremental-diff` without deletes)
2. `IndexConfig.include_files` / shard includes limit discovery
3. `max_files` truncation set `truncated = true` after slicing `files`

**Impact:** Incremental index of one file (daemon `incremental-diff`, `SmartWatchSession`) or subsystem includes could `delete_file_nodes_batch` + tombstone **the rest of the repository graph**.

**Fix sketch:** Gate deletion inference on complete-repo discovery:
`changed_files.is_empty() && include_files.is_empty() && !truncated`.

**Status:** addressed

---

## [Important] IMPORTS edges dropped — no Module endpoint nodes

**Evidence:**

- Parser: `cortex-parser/.../common.rs` `imports_edge` → `to: module:{name}`
- Edge write: `cortex-graph/src/client.rs` `MATCH (from:CodeNode {id}), (to:CodeNode {id})` — both ends required
- Indexer upserted `call_target:*` before edge flush but never `module:*`

**Impact:** Analyzer/`deps`/`File-[:IMPORTS]->Module` stay empty despite parser emitting IMPORTS; matches prior “IMPORTS often missing from indexes” comments.

**Fix sketch:** Collect `module:*` from spill IMPORTS edges; bulk `write_nodes` Module placeholders before `stream_to_writer`.

**Status:** addressed

---

## [Minor] Resolve call/type/field swallows graph errors

**Evidence:** `indexer.rs` resolve phases use `.await.unwrap_or(0)`

Transient DB failures report 0 resolved without failing the index run.

**Status:** open

---

## [Minor] mtime fast-path trusts size+mtime without hash

**Evidence:** `incremental.rs` `FileIndexState::matches_content` / `unchanged_from_disk_metadata`

Same-size same-second edits can skip re-index (by design for speed).

**Status:** open (documented tradeoff)

---

## [Minor] Watch delete-only plan still full-discovers

**Evidence:** empty `changed_files` with only `deleted_files` falls into full `collect_source_files_with_config`

Correct, but expensive on large trees.

**Status:** open

---

## [Nit] lib docs still say Memgraph in places via graph comments

Downstream of cortex-core model docs; not indexer-local critical.

**Status:** open
