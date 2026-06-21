# Cursor hooks (CodeCortex)

Canonical hook sources for the pack live under `docs/cursor/`. For this repo and **other projects**, use `cortex workspace bootstrap` (installs per-target to `.cursor/`, `.grok/`, etc.). Distribution pack at `plugin/codecortex/cursor/`. The pack's install.sh (and grok equivalent) are legacy direct options.

Canonical sources for hooks and rules are under `docs/cursor/` (and mirrored in the plugin pack). This repository's own `.cursor/` is populated via `cortex workspace bootstrap` (or pack install) — not live symlinks to the docs tree. For development of the pack, edit under `docs/cursor/` then sync.

## Prerequisites

- `jq` on PATH (`command -v jq`)
- **user-codecortex** MCP enabled (`cortex mcp start`)

## Behavior

All hooks are **advisory only**: they inject context and suggestions. They never block writes, shell, or MCP (`permission: deny` is not used).

| Event | Script | Purpose |
| --- | --- | --- |
| `sessionStart` | `session-codecortex-context.sh` | Inject discover→act→verify, profile/tech from .ai-sync (recommended_activation + catalogs), preflights (check_health, index_status, get_patch_context) |
| `subagentStart` | `subagent-codecortex-inject.sh` | Bind CodeCortex subagents to skills |
| `preToolUse` | `preflight-before-edit.sh` | Suggest `get_patch_context` (scoped) for edits; profile context for tech stack |
| `postToolUse` | `after-task-codecortex.sh` | Suggest subagent for matching Task prompts |
| `subagentStop` | `subagent-codecortex-followup.sh` | Follow up on blocked freshness |
| `beforeMCPExecution` | `mcp-codecortex-reminder.sh` | Nudge toward CodeCortex for structure queries, use profile for autoconfig |

## Debugging

1. Save `hooks.json` (Cursor reloads on save).
2. Cursor **Hooks** settings tab or **Hooks** output channel.
3. Restart Cursor if hooks do not load.

## Related

- Rules: [`.cursor/rules/`](../../.cursor/rules/)
- Sync index: [RULES-INDEX.md](RULES-INDEX.md)
- Full multi-editor: [docs/INTEGRATION.md](../INTEGRATION.md); `cortex workspace bootstrap --targets ...`
