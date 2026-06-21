---
name: c-debugger
description: Use when diagnosing C compile/runtime failures including segfaults, memory corruption, race conditions, and undefined behavior.
metadata:
  domain: debugging
  triggers: c segfault, gdb, valgrind, asan, ubsan, memory corruption, c crash
  role: debugger
  scope: analysis
  output-format: diagnostic-report
  related-skills: c-pro
---

# C Debugger

Root-cause analysis skill for C memory and runtime failures.

## Core Workflow

1. Parse symptom and failure signal (stacktrace/log).
2. Trace pointer/state transitions and ownership changes.
3. Identify invariant violation and triggering path.
4. Provide minimal safe fix and prevention checks.

## Constraints

### MUST DO
- Explain UB source in concrete terms.
- Recommend sanitizer/static analysis checks.
