# MCP Integration Snippets

This folder contains ready-to-copy snippets for AI clients:

- `cursor.mcp.json` -> Cursor MCP config
- `zed.settings.json` -> Zed `context_servers` config block
- `gemini.settings.json` -> Gemini CLI `settings.json` block
- `grok.mcp.json` -> Grok / Grok Build (mcpServers; auto + .grok/ + AGENTS.md). Grok-specific hooks + AGENTS import via grok/install.sh (legacy supplemental after bootstrap). Extra doctor detection.

CLI one-line commands for other clients:

- Claude Code:
  - `claude mcp add cortex -- cortex mcp start`
- Codex CLI:
  - `codex mcp add cortex -- cortex mcp start`
- Grok CLI / Grok Build:
  - `cortex mcp config --for grok --with-a2a` (writes mcpServers; Grok auto-loads .grok/ + AGENTS.md + skills/hooks/plugins)
- All editors (cursor/zed/gemini/codex/hermes/grok/claude): prefer `cortex workspace bootstrap` (auto sets [targets], installs pack/guidance/skills/mcp per editor + .ai-sync.toml)

Or use the built-in generator (recommended for A2A subagents):

```
cortex mcp config --for cursor --with-a2a
cortex mcp config --for zed --with-a2a --output-format json
cortex mcp config --for codex --with-a2a
cortex mcp config --for hermes --with-a2a
cortex mcp config --for grok --with-a2a
# Best for full setup across all: cortex workspace bootstrap [--targets cursor,zed,grok,hermes,codex,gemini,claude,cli]
# Workspace sync targets now include grok/zed/hermes (see .ai-sync.toml [targets] + cortex workspace bootstrap)
```

This emits ready MCP blocks + A2A orchestration notes (see docs/A2A.md for `cortex_a2a_spawn_session` + subagent roles via cortex-a2a).

For profile-driven autoconfig (recommended): run `cortex workspace bootstrap` or MCP workspace_setup/manage(bootstrap) first to populate .ai-sync.toml using get_project_profile + recommended_activation + catalogs, then install pack. Preflights and get_patch_context required for quality. See docs/INTEGRATION.md.

Use `cortex doctor` to verify Editor + A2A readiness (MCP configs, rules, agents, blackboard).

For host-optimized prompts: `cortex` wizard or MCP `codecortex_generate_model_prompt` + docs/skills/codecortex-prompt-engineering (Fable 5 / Opus 4.8 / GPT-5.5 / Kimi / GLM / Gemini 3.1 Pro / Qwen 3.7 for agent and plan modes).

Bootstrap script:

- `../bootstrap-codecortex-mcp.sh <repo-path>`

Grok-specific full import of hooks/plugins/skills (supplemental/legacy, after bootstrap for general):
- `plugin/codecortex/grok/install.sh` (from project root) or via `cortex setup` / main `install.sh` when .grok detected. Prefer `cortex workspace bootstrap --targets grok`.
