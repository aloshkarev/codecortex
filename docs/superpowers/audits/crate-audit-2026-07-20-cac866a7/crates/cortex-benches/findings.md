# Findings — cortex-benches

Audit: `crate-audit-2026-07-20-cac866a7`  
Baseline: unit tests **3 pass** (2 lib + 1 bin); all Criterion benches **compile** (`cargo test -p cortex-benches --benches --no-run`)

---

## [Important] `CacheHierarchy::new()` benches wrote production `~/.cortex/cache`

**Evidence:**

- `benches/cache_benchmark.rs` `bench_cache_hierarchy` used `CacheHierarchy::new()`
- `benches/performance_scenarios.rs` `hierarchy_put_get_500` used `CacheHierarchy::new()`
- `cortex-mcp` `CacheHierarchy::new` → `L2Cache::default_path()` → `$HOME/.cortex/cache`

CI gate (`make perf-regression`) and local hierarchy benches performed hundreds of L2 puts into the **user** cache directory each sample iteration.

**Impact:** Non-hermetic benches; pollute/evict operator cache entries; noisy disk I/O on shared runners for the CI budgeted scenario.

**Fix sketch:** `CacheHierarchy::with_settings(..., TempDir path)` for all hierarchy benches.

**Status:** addressed

---

## [Important] `l2_hit` measured L1 after first iteration

**Evidence:** `cache_benchmark.rs` cleared L1 **once** before `b.iter`, then called `cache.get` which promotes L2→L1 (`cache.rs` hierarchy `get`).

Only the first Criterion iteration hit L2; subsequent iterations were L1 hits while the function was still named `l2_hit`.

**Impact:** Local “L2 hit” numbers systematically understated disk path cost; misleading when tuning cache hierarchy.

**Fix sketch:** Clear L1 inside each iteration; assert hit level `"l2"` in debug builds.

**Status:** addressed

---

## [Important] Perf regression checker preferred median while claiming p95

**Evidence:** `scripts/measurement/check_perf_regression.py` `read_p95_ns` (pre-fix) read `estimates.json` **median** first; sample-based p95 was only a secondary path. `perf_budget.json` and README document **p95** budgets.

**Impact:** CI gate under-reported tail latency vs documented metric; budgets and measurements misaligned.

**Fix sketch:** Prefer `sample.json` p95; fall back to median only when samples missing.

**Status:** addressed

---

## [Important] Parse batch silent no-op if fixture tree empty/missing

**Evidence:** `parse_batch_benchmark.rs` collected `*.rs` under `cortex-parser/tests/fixtures/sample_project_rust` without asserting non-empty. Empty corpus → near-zero “parse” measurement.

**Impact:** Fixture moves/renames would greenlight a vacuous bench (local only; not CI-gated).

**Fix sketch:** `assert!(!files.is_empty(), ...)` before Criterion registration.

**Status:** addressed

---

## [Verified OK] Freshness helpers match system contract

**Evidence:** `bench_guards` blocks stale/partial only; `token_efficiency_twag` calls `reject_stale_freshness` after `index_status`. Aligns with A2A/MCP high-confidence gates (unknown allowed).

**Status:** no fix needed

---

## [Verified OK] Vector smoke env-gated

**Evidence:** `vector_smoke_benchmark` uses `require_env(VECTOR_BENCH_ENV, ...)` and returns early without registering work when unset.

**Status:** no fix needed

---

## [Verified OK] CI surface limited to in-memory MCP builders

**Evidence:** `performance_scenarios` exercises capsule/impact/TF-IDF/L1/hierarchy builders without FalkorDB. Documented as micro-scenario gate, not end-to-end index latency.

**Status:** no fix needed (coverage gap is product residual risk, not a crate defect)

---

## [Minor] Deprecated `criterion::black_box` warnings across benches

Prefer `std::hint::black_box` (Criterion deprecation).

**Status:** open

---

## [Minor] `graph_bulk_benchmark` synthetic IDs use `fn:bench:{i}`

Production entity IDs use PascalCase `Function:` via `entity_id` / `cypher_label()`. CPU-only construction; not written to graph.

**Status:** open

---

## [Minor] Vector smoke creates a new Tokio runtime per iteration

Inflates open-latency measurement.

**Status:** open

---

## [Minor] TWAG default path is machine-specific

`DEFAULT_TWAG = /run/media/alex/.../twag`; overridable via `CORTEX_TWAG_REPO`. Documented.

**Status:** open (by design for this workstation lab)
