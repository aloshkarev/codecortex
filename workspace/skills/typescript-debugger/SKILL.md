---
name: typescript-debugger
description: Use when diagnosing TypeScript compile errors, runtime type mismatches, async flow bugs, and integration regressions.
metadata:
  domain: debugging
  triggers: ts error, type mismatch, narrowing bug, runtime validation bug, tsconfig issue
  role: debugger
  scope: analysis
  output-format: diagnostic-report
  related-skills: typescript-pro
---

# TypeScript Debugger

Debugging skill for type-system and runtime-boundary issues.

## Core Workflow

1. Reproduce type/runtime failure path.
2. Isolate mismatch between static types and runtime data.
3. Fix with proper narrowing/validation and minimal patch.
4. Add regression checks for type and runtime behavior.
