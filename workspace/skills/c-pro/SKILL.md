---
name: c-pro
description: Use when implementing production C code with explicit memory ownership, defensive APIs, and portable systems-level practices.
metadata:
  domain: language
  triggers: C programming, systems C, pointers, memory ownership, POSIX, embedded C
  role: developer
  scope: implementation
  output-format: code
  related-skills: c-debugger, c-reviewer, c-optimizer
---

# C Pro

Expert C implementation skill for safe low-level development.

## Core Workflow

1. Define API contracts and ownership rules.
2. Implement with explicit error handling and cleanup paths.
3. Add defensive checks for buffers and pointer validity.
4. Verify with warnings, tests, and sanitizer-compatible builds.

## Constraints

### MUST DO
- Keep ownership and lifetime rules explicit in function contracts.
- Centralize cleanup paths for failure handling.

### MUST NOT DO
- Do not hide global mutable state in shared modules.
