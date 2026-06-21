# Runbook: Feature Delivery

Use this runbook for deterministic daily delivery with configuration and quality gates.

## Preconditions

- Project has `.ai-sync.toml`
- Selected profile(s) resolved
- Required subagents available in `agents/`

## Procedure

1. Plan:
   - `rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery plan`
2. Review diffs:
   - `rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery diff`
3. Apply config updates:
   - `rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery apply`
4. Validate sync:
   - `rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery doctor`
5. Run quality gate:
   - `make check`
6. Governance check:
   - `policyctl --project-root . --global-root ~/.ai-workspace validate`

## Suggested Subagent Sequence

1. `<language>-code-developer`
2. `<language>-code-reviewer` or `code-reviewer`
3. `techlead-reviewer` for release gate

## Failure Handling

- On failed `doctor` or policy validation, remediate before merge.
- On failed tests/lint/build, fix highest-severity issues first and rerun quality gate.
