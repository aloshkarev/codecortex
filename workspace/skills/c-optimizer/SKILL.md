---
name: c-optimizer
description: Use when optimizing C code for CPU/memory efficiency, cache locality, and deterministic runtime behavior.
metadata:
  domain: performance
  triggers: C optimize, perf, cache miss, memory footprint, hot path
  role: optimizer
  scope: analysis
  output-format: optimization-report
  related-skills: c-pro
---

# C Optimizer

Performance optimization skill for C hot paths.

## Core Workflow

1. Establish baseline metrics and hotspot evidence.
2. Improve algorithm/data-layout first.
3. Reduce branches, allocations, and memory traffic.
4. Re-measure and report gains/trade-offs.

## Constraints

### MUST DO
- Optimize based on measurements, not guesses.
- Preserve correctness and readability in critical modules.
