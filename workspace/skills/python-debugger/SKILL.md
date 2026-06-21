---
name: python-debugger
description: Use when diagnosing Python exceptions, async deadlocks, data-shape bugs, and production behavior regressions.
metadata:
  domain: debugging
  triggers: python traceback, async bug, data bug, runtime error, mypy/runtime mismatch
  role: debugger
  scope: analysis
  output-format: diagnostic-report
  related-skills: python-pro
---

# Python Debugger

Debugging skill for fast root-cause isolation in Python systems.

## Core Workflow

1. Parse traceback and failure context.
2. Reconstruct data/control path to root cause.
3. Provide minimal fix with test coverage recommendation.
4. Add preventive checks (typing, linting, runtime validation).
