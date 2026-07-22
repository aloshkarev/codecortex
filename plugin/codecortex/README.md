# CodeCortex plugin (v1.2)

Maximize CodeCortex MCP across editors (Cursor, Gemini, Codex, Hermes, Grok, Zed, Claude): skills, subagents, hooks, rules, MCP, and full autoconfig via `cortex workspace bootstrap`.

## Prerequisites

- `cortex` CLI on PATH (build from this repo or `nix build .#cortex`)
- Graph backend (FalkorDB default): `cortex doctor`
- `jq` for hook scripts

## Full Automation (all editors: cursor, gemini, codex, hermes, grok, zed, claude)

Use `cortex workspace bootstrap [--targets cursor,zed,grok,hermes,codex,gemini,claude,cli]` (recommended, profile-driven for all).

**Binary-only installs:** the agent pack is **compile-time embedded** in `cortex` (from `share/codecortex-agent-pack`). Bootstrap extracts it to `~/.local/share/codecortex/agent-pack` when no on-disk pack is found. Inspect with `cortex workspace pack status`.

Legacy direct pack installs (use only if bootstrap not available; --symlink is optional/legacy):

- Cursor: `./cursor/install.sh`

- Grok: `./grok/install.sh [--symlink]` (most editors covered by bootstrap)

See `docs/INTEGRATION.md` for MCP snippets per editor, guidance files, etc. Always `get_patch_context` before edits.

## Claude Code

```bash
cc --plugin-dir /path/to/64-codecortex/plugin/codecortex
```

## Discover → Act → Verify

1. **Discover** — `resources/read` → `codecortex://guide/agent-workflows`; `recommend_tools`
2. **Act** — scoped MCP tools, `get_patch_context` before broad reads
3. **Verify** — `check_health`, `index_status`, response `freshness`

## Subagents

| Agent | Use when |
| --- | --- |
| `codecortex-indexer` | Stale index, setup, watch |
| `codecortex-analyzer` | Callers, impact, dead code, search |
| `codecortex-pr-reviewer` | Branch / PR review |
| `codecortex-patch-planner` | Plan edits (read-only) |

## Maintaining the plugin

Canonical sources live in the repo `docs/` tree. After editing skills, agents, or hooks:

```bash
./plugin/codecortex/scripts/sync-from-docs.sh
```

See [AGENTS.md](../../AGENTS.md) and [docs/cursor/RULES-INDEX.md](cursor/RULES-INDEX.md).

## License

Apache-2.0
