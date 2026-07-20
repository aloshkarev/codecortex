# Findings — cortex-pipeline

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline tests: **pass** (45 → 46 unit; 1 ignored doctest)

---

## [Important] Directory extract had no file-count bound

**Evidence:** `crates/cortex-pipeline/src/stage.rs:214-250` (pre-fix)

`extract_directory` walked the full tree and retained full file `source` for every supported file. Only per-file size (`max_file_size`) was capped.

**Impact:** Pointing the experimental pipeline at a large monorepo could OOM via unbounded `context.extracted` buffers.

**Fix sketch:** `max_files` (default 50_000) with skip + single warning when exceeded.

**Status:** addressed

---

## [Important] `PipelineContext.complete` only set by LoadStage

**Evidence:** `pipeline.rs:116-124` (pre-fix) vs `stage.rs:544-564`

`Pipeline::run` set `state.is_complete` but never `context.complete`. Only `LoadStage` flipped the context flag. Custom pipelines without LoadStage left `complete == false` after a successful run (state said complete).

**Impact:** Callers checking `context.complete` get false negatives without LoadStage.

**Fix sketch:** Set `context.complete = true` at end of successful `Pipeline::run`.

**Status:** addressed

---

## [Minor] `entity_type` always lowercase `"module"` for file-level extract

**Evidence:** `stage.rs:260`

Not aligned with graph `EntityKind` SCREAMING_SNAKE / cypher PascalCase. Acceptable for stub; document.

**Status:** open

---

## [Minor] Cognify complexity substring heuristics

**Evidence:** `stage.rs:374-385` (`matches("if")` etc.)

Over-counts vs `cortex_core` heuristics; experimental only.

**Status:** open

---

## [Nit] Doctest ignored (`rust,ignore`)

**Evidence:** `lib.rs:24`

Async example ignored rather than `tokio::test` style.

**Status:** open
