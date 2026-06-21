---
name: python-reviewer
description: Use when reviewing Python code for correctness, type quality, testability, and production readiness.
metadata:
  domain: quality
  triggers: python PR review, pytest review, typing review, python code quality
  role: reviewer
  scope: review
  output-format: review-report
  related-skills: python-pro, test-master
---

# Python Reviewer

Review skill emphasizing correctness, clarity, and runtime reliability.

## Core Workflow

1. Validate API contracts and data model consistency.
2. Review error handling, retries/timeouts, and side-effect boundaries.
3. Inspect typing quality and test coverage.
4. Return severity-ranked findings with clear fixes.
