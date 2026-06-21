# Developer Environment Roadmap

## Objective
Keep Cursor, Zed, and terminal agents behavior aligned from one source of truth with fast feedback and minimal drift.

## Priority Improvements

1. CI drift checks for rules and lock export.
2. Profile-driven bootstrap for common stacks.
3. MCP server policy and health checks.
4. Codegraph-driven impact analysis for risky changes.
5. Incremental sync and cache reuse by checksum.

## Operating Model

- Source of truth: this repository.
- Apply loop: `sync-plan` -> `sync-apply` -> `doctor`.
- Verification loop: `check` + CI lock export + drift gate.

## Team Rules

- Do not hand-edit generated files when managed by sync.
- Require lock refresh for instruction package changes.
- Record breaking rule changes in changelog notes.
- Use codegraph context for broad refactors.

## Success Metrics

- Drift incidents per sprint.
- Median sync time.
- Onboarding time to first merged PR.
- Rollback frequency after rules updates.
