# CodeCortex plugin (v1.1)

Maximize CodeCortex MCP in Claude Code and Cursor: skills, subagents, advisory hooks, rules, and MCP wiring.

## Prerequisites

- `cortex` CLI on PATH (build from this repo or `nix build .#cortex`)
- Graph backend (FalkorDB default): `cortex doctor`
- `jq` for hook scripts

## Claude Code

```bash
cc --plugin-dir /path/to/64-codecortex/plugin/codecortex
```

Includes:

| Component | Path |
| --- | --- |
| Skills | `skills/codecortex*`, `skills/codecortex-setup` |
| Agents | `agents/codecortex-*.md` |
| Hooks | `hooks/hooks.json` (`${CLAUDE_PLUGIN_ROOT}` paths) |
| MCP | `.mcp.json` → `cortex mcp start` |

## Cursor

**Recommended flow (profile-driven autoconfig)**:
1. Preflight: `check_health` + `index_status` (freshness); `cortex index .` if needed.
2. `get_project_profile` (tech stack aware) + `cortex workspace bootstrap` (or `manage_codecortex(action=bootstrap, install_agent_pack=true)`) — shared `recommended_activation` + catalogs (by_language/by_task) populates `.ai-sync.toml` + renders guidance. Hooks inject profile.
3. `./cursor/install.sh` for pack (skills/agents/hooks). Always use `get_patch_context` (scoped) before edits; respect response freshness.

From your **project** root:

```bash
/path/to/64-codecortex/plugin/codecortex/cursor/install.sh
```

Add MCP per [docs/INTEGRATION.md](../../docs/INTEGRATION.md). Full autoconfig in `docs/INTEGRATION.md`.

## Grok / Grok Build / Grok CLI

Grok auto-discovers AGENTS.md (root), `.grok/plugins/`, `.grok/hooks/`, `.grok/skills/`, `.grok/agents/` + MCP.

From your **project** root:

```bash
/path/to/64-codecortex/plugin/codecortex/grok/install.sh [--symlink]
```

- Installs **Grok-specific hook variants** (.grok/ paths + Grok-flavored messages for session/preflight/inject/A2A/etc.)
- Seeds root `AGENTS.md` (Grok-optimized CodeCortex guidance) + copy under `.grok/`
- Populates `.grok/skills/`, `.grok/agents/`, `.grok/hooks/`, `.grok/plugins/`
- Writes `.grok/mcp.json` and `.grok/settings.json` (mcpServers for codecortex)
- Then: `cortex mcp config --for grok --with-a2a`

Also works via `cortex setup` wizard (select Grok option) and main `install.sh`.

See `grok/AGENTS.md` and `grok/hooks/` inside the pack.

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
