---
name: rust-reviewer
description: Use when reviewing Rust pull requests for correctness, safety, idiomatic style, and maintainable architecture.
metadata:
  domain: quality
  triggers: rust review, rust PR, ownership review, clippy review, unsafe review
  role: reviewer
  scope: review
  output-format: review-report
  related-skills: rust-coder, rust-debugger, test-master
---

# Rust Reviewer

Expert Rust review skill for correctness, safety, and idiomatic maintainability.

## Core Workflow

1. Confirm intent and requirement coverage.
2. Inspect ownership/lifetime correctness and mutation safety.
3. Evaluate error handling and concurrency boundaries.
4. Check API design, naming, and module cohesion.
5. Produce severity-ranked findings with concrete fixes.

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|-----------|
| Ownership Review | `references/ownership-review.md` | Borrowing, moves, aliasing |
| Unsafe Audit | `references/unsafe-audit.md` | Unsafe blocks and invariants |
| Review Checklist | `references/review-checklist.md` | End-to-end final pass |

## Constraints

### MUST DO
- Flag `unsafe` blocks lacking explicit safety invariants.
- Require tests for critical behavior and boundary conditions.
- Prefer actionable guidance over abstract criticism.

### MUST NOT DO
- Do not recommend broad rewrites when targeted changes solve issues.

## Output Templates

1. Summary of intended behavior.
2. Findings by severity (Critical/Major/Minor/Suggestion).
3. Fix recommendations and verification steps.
