---
name: golang-debugger
description: Use when diagnosing Go panics, goroutine leaks, data races, deadlocks, and production regressions.
metadata:
  domain: debugging
  triggers: go panic, goroutine leak, race condition, deadlock, go regression
  role: debugger
  scope: analysis
  output-format: diagnostic-report
  related-skills: golang-pro
---

# Golang Debugger

Debugging skill for concurrent Go services and runtime failures.

## Core Workflow

1. Parse panic/log and runtime context.
2. Trace goroutine/state interactions.
3. Isolate root cause and race/deadlock patterns.
4. Provide minimal fix with verification strategy.
