---
name: codecortex-setup
description: Bootstraps CodeCortex for the current project — cortex doctor, graph index, optional vector index, and MCP health checks. Use when the user asks to set up codecortex, bootstrap code intelligence, connect cortex MCP, or prepare the repo for graph-backed analysis. Invoke via /codecortex-setup in Grok for bootstrap flows.
user-invocable: true
argument-hint: "bootstrap or doctor action"
when-to-use: "Repo first-use, after index drift, or to install via bootstrap for any supported editors (cursor, zed, grok, etc.) + .ai-sync.toml."
disable-model-invocation: false
---

# CodeCortex setup

User-invoked bootstrap for CodeCortex on the active repository.

## Prerequisites check

1. Confirm `cortex` is on PATH (`cortex --version` or `which cortex`).
2. Confirm `jq` is available if using project hooks.

## Bootstrap steps

Run in order (Shell):

```bash
cortex doctor
cortex index "$(pwd)" --force
cortex vector-index "$(pwd)"   # optional; needed for vector_search_hybrid
```

## MCP verification + tech stack + quality

If **codecortex** / **user-codecortex** MCP is connected:

1. Preflight: `check_health` + `index_status` (note: graph may report unknown freshness; profile uses FS fallbacks) + `get_project_profile` (tech stack: langs/signals/dep-*/frameworks from enhanced analyzer + Cargo/other manifests)
2. Auto skill/agents: shared recommended_activation(profile, catalogs) auto-loads by_language/by_task + defaults from indexes (workspace/share/pack), merges profile signals/dep-*/frameworks, populates .ai-sync.toml uniformly in CLI/MCP. Renders guidance.
3. A2A: spawn for propose-project-agents using profile payload + catalog lookup
4. Quality working with codebase: ALWAYS start with `get_project_profile` (via manage/bootstrap or doctor), use `get_patch_context` (scoped include_paths + budget_tokens) before *any* edit, check response `freshness`. Inject/use profile/tech-stack (langs, signals, dep-*, frameworks from analyzer + Cargo) + .ai-sync activation for context. Shared helper + catalogs drive skills/agents. Prefer `recommend_tools` first. 

Example A2A (structured):
`cortex_a2a_spawn_session task="ANALYZE profile + catalogs (by_language/by_task); RECOMMEND tech-stack matched activation ONLY from indexes; OUTPUT patches + rationale" workflow="patch_plan"`

Read `codecortex://guide/agent-pack-bootstrap`.

## After setup

Run profile-driven autoconfig for agents/skills/hooks/rules:

```bash
cortex workspace bootstrap
# or selective:
cortex workspace bootstrap --targets cursor,hermes
```

MCP: `manage_codecortex(action=bootstrap|update|status|detect_editors)`.

### Update (keep MCP command/args + pack current)

```bash
cortex workspace update --targets cursor,hermes
cortex workspace status
cortex doctor
```

- **Cursor:** merges `.cursor/mcp.json` `mcpServers.codecortex` (preserves sibling servers).
- **Hermes:** upserts `mcp_servers.codecortex` in `~/.hermes/config.yaml` (YAML — not Codex JSON).

Point the user to packaged capabilities:

| Need | Skill / agent |
| --- | --- |
| Analysis | `codecortex` skill / `codecortex-analyzer` agent |
| Hermes MCP | `codecortex-hermes` |
| Index repair | `codecortex-indexing` / `codecortex-indexer` |
| Patch plan | `codecortex-workflows` / `codecortex-patch-planner` |
| PR review | `codecortex-workflows` / `codecortex-pr-reviewer` |

Plugin root: `${CLAUDE_PLUGIN_ROOT}` when installed via Claude Code plugin.

## Editor users

1. Detect: `cortex workspace status` (confidence + evidence).
2. Bootstrap: `cortex workspace bootstrap [--targets …]` — Hermes only when detected or explicit.
3. Update: `cortex workspace update --targets cursor,hermes`.
4. Hermes: see skill `codecortex-hermes` (`~/.hermes/config.yaml` `mcp_servers`).

**Sync:** Run `plugin/codecortex/scripts/sync-from-docs.sh` after changing canonical docs in the repo.
