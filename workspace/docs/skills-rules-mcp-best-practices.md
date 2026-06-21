# Skills, Rules, and MCP Best Practices

## Skills

- Keep each skill narrowly scoped and outcome-oriented.
- Define explicit input/output contracts to reduce ambiguity.
- Include fallback logic for partial failure and unavailable tools.
- Add a quality bar (tests, lint, security checks) in every skill.

## Rules

- Use layered rules: global baseline, team conventions, project overrides.
- Keep rule files small and topic-focused.
- Write rationale, not just constraints.
- Mark breaking rule changes and roll out gradually.

## MCP

- Maintain a strict allowlist of MCP server sources and hosts.
- Define timeout and retry budgets per server criticality.
- Preserve user sections on merge, update managed sections deterministically.
- Add health checks for required MCP servers in CI.

## Codegraph Context Usage

- Run impact analysis before broad refactors.
- Collect direct + transitive dependents before editing interfaces.
- Attach test impact notes for each risky symbol change.
- Use the output as a checklist for review and release readiness.
