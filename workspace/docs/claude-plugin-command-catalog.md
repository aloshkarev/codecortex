# Claude Plugin Command Catalog

This workspace ships a Claude Code plugin command set focused on daily engineering workflows.

## Command Files

- `.claude/commands/mcp-policy-sync.md`
- `.claude/commands/feature-delivery.md`
- `.claude/commands/subagent-dispatch.md`

## Command Intents

| Command | Purpose | Primary CLIs |
| --- | --- | --- |
| `mcp-policy-sync` | Ensure and enforce MCP/policy configuration correctness | `agentsync`, `policyctl` |
| `feature-delivery` | Drive plan -> apply -> verify delivery loop | `rulesync`, `make check` |
| `subagent-dispatch` | Select best Codex subagents for the request | agent catalog + skill catalog |

## Operational Notes

- Commands use canonical MCP IDs: `context7`, `docker_mcp`, `codecortex`.
- Safety defaults favor deterministic checks and explicit rollback guidance.
- For cross-OS bootstrap, use `scripts/install-shell-integration.sh` then `tools doctor`.
