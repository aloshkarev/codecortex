---
name: golang-optimizer
description: Use when optimizing Go services for latency, allocation reduction, and throughput under real workloads.
metadata:
  domain: performance
  triggers: go optimize, pprof, allocation, latency, throughput
  role: optimizer
  scope: analysis
  output-format: optimization-report
  related-skills: golang-pro
---

# Golang Optimizer

Optimization skill for measurable Go performance improvements.

## Core Workflow

1. Baseline with benchmarks and pprof data.
2. Remove allocation and contention hotspots.
3. Tune concurrency, buffering, and I/O boundaries.
4. Re-benchmark and report trade-offs.
