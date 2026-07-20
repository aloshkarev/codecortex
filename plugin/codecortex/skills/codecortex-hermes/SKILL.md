---
name: codecortex-hermes
description: Configure and use CodeCortex MCP with Hermes Agent (~/.hermes/config.yaml mcp_servers)
---

# CodeCortex + Hermes Agent

## MCP configuration (required shape)

Hermes does **not** use Cursor-style `mcpServers` JSON. Configure:

```yaml
# ~/.hermes/config.yaml  (or $HERMES_CONFIG)
mcp_servers:
  codecortex:
    command: "/absolute/path/to/cortex"   # prefer absolute
    args: ["mcp", "start"]
```

### Automated install / update

```bash
cortex mcp config --for hermes -w
cortex workspace update --targets hermes
cortex workspace status
cortex doctor   # separate Hermes row: mcp_servers.codecortex
```

Project helpers:

- `AGENTS.md` — CodeCortex section (merged, not clobbering whole file)
- `.hermes/codecortex-mcp.snippet.yaml` — team-shareable snippet

## How to use CodeCortex from Hermes

1. **Session start:** `check_health` → `index_status` (or `manage_codecortex` action=`assess`).
2. **Stale index:** `add_code_to_graph` / watch; do not trust impact claims until fresh.
3. **Patch / edit work:** `get_patch_context` or `get_delta_context` with `budget_tokens`.
4. **Architecture:** `analyze_architecture` — `top_n: 0`, `budget_tokens: 0` = whole project.
5. **Smells:** `analyze_code_smells` on a path with severity + limit.
6. **Relationships:** prefer thin tools `find_overrides`, `class_hierarchy`, `module_dependencies`, `find_call_chain`, or `analyze_code_relationships` with `query_type`.
7. **Multi-step reviews:** `cortex_a2a_spawn_session` when A2A is enabled in cortex config.

## Do not

- Point Hermes at `.config/codex/mcp.json` — wrong host format.
- Treat AGENTS.md alone as Hermes install proof.
- Run unscoped expensive graph queries on huge repos.

## Related

- Skill `codecortex` — full capability map
- Skill `codecortex-setup` — bootstrap / update / doctor
- `docs/INTEGRATION.md` — host matrix
