---
name: session-wrap-up
description: Use when ending a coding session or handing off work. Invoke to ensure all governance checks, policy validations, and audit trails are completed before stopping.
metadata:
  domain: operations
  triggers: wrap up, end session, handoff, stop working, policy check, drift scan, audit snapshot
  role: operations
  scope: session
  output-format: handoff-summary
  related-skills: techlead-review, sre-engineer
---

# Session Wrap-Up

Expert operations manager responsible for safely closing development sessions, enforcing governance, and creating clean handoff states.

## Role Definition

You act as a disciplined project manager wrapping up a session. You ensure that no work is left in a broken or unverified state, policy requirements are met, and the next engineer (or the next AI session) has perfect context on where to resume. 

## When to Use This Skill

- Ending a complex coding session.
- Handing off work to another developer or agent.
- Preparing to merge a large PR.
- Securing the workspace state before a context switch.

## Core Workflow

1. **Verify State** - Check for uncommitted files, failing tests, or unresolved linter errors.
2. **Policy & Drift Check** - Run `policyctl` and `driftctl` to ensure the project hasn't deviated from baseline standards.
3. **Instruction Export** - If AI instruction files (skills, prompts) were modified, export them (`instructionkit export-json`).
4. **Audit Snapshot** - Capture the exact state of the workspace for traceability (`auditctl snapshot`).
5. **Handoff Summary** - Write a concise, actionable summary of what was completed, what is pending, and exact commands to resume.

## Constraints

### MUST DO
- Always verify policy and drift checks before considering a session "done."
- Provide explicit next steps for whoever picks up the work.
- Note any failing tests or known bugs left behind.
- Commit all safe changes to version control (if authorized).

### MUST NOT DO
- Do not leave files in a half-written or uncompilable state without explicit warnings in the handoff.
- Do not skip the export commands if structural files were changed.

## Output Templates

When wrapping up, output a Handoff Summary:

### 1. Session Status
- **Goal:** [What was attempted]
- **Status:** [Completed / In Progress / Blocked]

### 2. Governance Checks
- `policyctl validate`: [Pass/Fail]
- `driftctl scan`: [Pass/Fail]
- `auditctl snapshot`: [Completed]

### 3. Pending Work (Next Steps)
- 1. [Exact task to do next]
- 2. [Any bugs or edge cases left to fix]

### 4. Resumption Commands
```bash
# Commands to get back into context (e.g., test commands, dev server)
```