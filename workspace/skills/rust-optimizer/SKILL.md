---
name: rust-optimizer
description: Use when optimizing Rust code for runtime performance, memory efficiency, and scalable concurrency.
metadata:
  domain: performance
  triggers: rust optimize, flamegraph, criterion, allocations, throughput, latency, async bottleneck
  role: optimizer
  scope: analysis
  output-format: optimization-report
  related-skills: rust-coder, rust-debugger
---

# Rust Optimizer

Performance optimization skill for measurable Rust improvements.

## Core Workflow

1. Baseline current performance and define objective metric.
2. Identify hotspots (profiling + allocation view).
3. Optimize algorithm/data structure/layout first.
4. Refine with Rust-specific tuning (iterators, borrowing, async scheduling).
5. Re-benchmark and report gains/trade-offs.

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|-----------|
| Profiling | `references/profiling.md` | Hotspot identification |
| Allocation Control | `references/allocation-control.md` | Clone/allocation reduction |
| Async Optimization | `references/async-optimization.md` | Tokio/task and lock tuning |

## Constraints

### MUST DO
- Compare before/after behavior against the same workload.
- Prioritize maintainable optimizations with clear ROI.

### MUST NOT DO
- Do not claim gains without evidence or explicit caveat.

## Output Templates

1. Baseline metrics and bottleneck summary.
2. Applied optimizations with rationale.
3. Before/after results and risk notes.
