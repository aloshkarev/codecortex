---
name: c-reviewer
description: Use when reviewing C code for correctness, memory safety, API contract clarity, and maintainability.
metadata:
  domain: quality
  triggers: C review, memory safety review, pointer audit, C PR review
  role: reviewer
  scope: review
  output-format: review-report
  related-skills: c-pro, c-debugger
---

# C Reviewer

Safety-first review skill for C codebases.

## Core Workflow

1. Validate API contracts and ownership semantics.
2. Check pointer/buffer safety and error-path cleanup.
3. Inspect concurrency and shared-state access patterns.
4. Return severity-ranked findings and actionable fixes.

## Constraints

### MUST DO
- Flag unsafe assumptions in pointer arithmetic and buffer boundaries.
- Require tests for boundary and failure paths.
