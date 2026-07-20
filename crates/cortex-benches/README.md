# cortex-benches

Performance benchmarks for CodeCortex using Criterion.

## Overview

This crate contains benchmarks for critical performance paths in CodeCortex:

| Benchmark | Description | Target | CI / gate |
| --------- | ----------- | ------ | --------- |
| `performance_scenarios` | Composite capsule/impact/TF-IDF/cache micro-scenarios | `cortex-mcp` | **yes** — `make perf-regression` |
| `capsule_benchmark` | Context capsule building | `cortex-mcp` | local |
| `impact_benchmark` | Impact graph construction | `cortex-mcp` | local |
| `cache_benchmark` | L1/L2 cache operations | `cortex-mcp` | local |
| `tfidf_benchmark` | TF-IDF scoring | `cortex-mcp` | local |
| `parse_batch_benchmark` | Parse fixture tree batch | `cortex-parser` | local |
| `pipeline_stage_benchmark` | Pipeline construct / empty run | `cortex-pipeline` | local |
| `watcher_perf_benchmark` | Bounded event queue saturation | `cortex-watcher` | local |
| `vector_smoke_benchmark` | Lance store open (temp dir) | `cortex-vector` | `CORTEX_BENCH_VECTOR=1` |
| `graph_bulk_benchmark` | Synthetic node build + writer chunk split | `cortex-core` | local |
| `hybrid_search_benchmark` | Hybrid rerank with mock store/embedder | `cortex-vector` | local |
| `token_efficiency_twag` (bin) | MCP bounded vs full-file tokens on TWAG | `cortex-mcp` | `CORTEX_TEST_TWAG=1` + fresh index |

## Performance budgets

`perf_budget.json` holds **p95** nanosecond budgets for `performance_scenarios` (CI gate via `make perf-regression`). `scripts/measurement/check_perf_regression.py` reads Criterion `sample.json` p95 (falls back to estimates median if samples are missing). Update budgets only when scenario semantics change or after measured regression on shared runners.

```bash
make perf-regression
# or:
cargo bench -p cortex-benches --bench performance_scenarios -- --sample-size 10
python3 scripts/measurement/check_perf_regression.py --strict
```

## Hermetic cache benches

`CacheHierarchy` defaults to `~/.cortex/cache` for L2. Hierarchy benches (`cache_benchmark`, `scenario_cache/hierarchy_put_get_500`) use a **tempdir** L2 root so CI/local runs never pollute the user cache. The `l2_hit` scenario clears L1 inside each Criterion iteration (hierarchy promotes L2→L1 on hit).

## Freshness-sensitive paths

Benchmarks that depend on indexed repository state are env-gated and reject **stale** / **partial** freshness:

| Path | Env | Guard |
| ---- | --- | ----- |
| TWAG token efficiency | `CORTEX_TEST_TWAG=1` | `index_status` freshness check before MCP calls |
| Lance smoke open | `CORTEX_BENCH_VECTOR=1` | opt-in (heavy); skipped by default |

`performance_scenarios` uses in-memory fixtures (no graph) but mirrors MCP tools whose production results are freshness-sensitive (`get_context_capsule`, `get_impact_graph`, tool cache revision).

Shared helpers: `cortex_benches::bench_guards`. See also `AGENTS.md` for agent contracts.

## Running Benchmarks

```bash
# Run all benchmarks (vector smoke skipped unless CORTEX_BENCH_VECTOR=1)
cargo bench -p cortex-benches

# CI regression gate
make perf-regression

# Run specific benchmark
cargo bench -p cortex-benches --bench capsule_benchmark

# TWAG token report (requires indexed TWAG checkout)
CORTEX_TEST_TWAG=1 cargo run -p cortex-benches --bin token_efficiency_twag

# Unit tests (report shape + bench guards)
cargo test -p cortex-benches
```

## Requirements

- Rust 1.70+ (edition 2024)
- `criterion` 0.8 with HTML reports feature
