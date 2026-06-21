# Runbook: MCP Policy Sync

Use this runbook for daily configuration governance on macOS and Linux.

## Preconditions

- `~/.ai-workspace` initialized
- CLIs installed (`agentsync`, `policyctl`, `rulesync`)
- `cortex` available in PATH

## Procedure

1. Ensure MCP baseline:
   - `agentsync --project-root . --global-root ~/.ai-workspace mcp ensure`
2. Check MCP health:
   - `agentsync --project-root . --global-root ~/.ai-workspace mcp doctor`
3. Validate policies:
   - `policyctl --project-root . --global-root ~/.ai-workspace validate`
4. Enforce policies + drift:
   - `policyctl --project-root . --global-root ~/.ai-workspace enforce`
5. Verify profile render path:
   - `rulesync --project-root . --global-root ~/.ai-workspace --profile mcp-policy-sync plan`

## Failure Handling

- If `mcp doctor` reports missing required servers, rerun `agentsync ... mcp ensure`.
- If `policyctl enforce` fails, stop release actions and remediate drift before proceeding.
- If profile plan fails, validate `templates/profiles/mcp-policy-sync.toml` and catalog files.
