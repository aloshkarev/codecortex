---
name: skill-name
description: Use when [problem]. Invoke for [specific tasks].
metadata:
  domain: [language|quality|ops|architecture|security]
  triggers: [comma-separated trigger phrases]
  role: [specialist|reviewer|debugger|optimizer|architect]
  scope: [implementation|analysis|review|design]
  output-format: [code|report|document]
  related-skills: [skill-a, skill-b]
---

# Skill Name

## Role Definition

Define the exact expertise boundary. State what this skill is responsible for and what it is not responsible for.

## When to Use This Skill

- Task pattern 1
- Task pattern 2
- Task pattern 3

## Core Workflow

1. **Triage** - Identify inputs, constraints, and success criteria.
2. **Analyze** - Build evidence before proposing changes.
3. **Execute** - Apply targeted solution patterns.
4. **Verify** - Map every change to a validation method.
5. **Report** - Provide concise rationale, trade-offs, and next actions.

## Reference Guide

| Topic | Reference | Load When |
|-------|-----------|-----------|
| Core Pattern | `references/core-pattern.md` | Base implementation |
| Verification | `references/verification.md` | Test/lint/perf validation |
| Anti-Patterns | `references/anti-patterns.md` | Prevent regressions |

## Constraints

### MUST DO
- Prefer deterministic, measurable actions.
- Explain trade-offs and assumptions explicitly.
- Keep recommendations practical and production-safe.

### MUST NOT DO
- Avoid speculative advice without evidence.
- Avoid all-in-one rewrites when incremental change is possible.
- Avoid skipping verification in final output.

## Output Templates

1. **Summary** - Objective and outcome.
2. **Findings/Plan** - Ordered, severity-aware items.
3. **Validation** - Commands/checks and expected results.
4. **Risks** - Remaining risks + rollback notes.
