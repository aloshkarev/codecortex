# CodeCortex Cursor install pack

Copies advisory hooks and rules into a project's `.cursor/` directory (bootstrap also populates for other editors like .grok/, .rules for zed etc.).

## Install

Prefer `cortex workspace bootstrap` for full multi-editor + profile setup.

For Cursor-only direct from this pack (legacy):

From the **target project** root:

```bash
/path/to/64-codecortex/plugin/codecortex/cursor/install.sh
```

## MCP (example; use bootstrap for project config too)

Add to `~/.cursor/mcp.json` (global) or project via bootstrap:

```json
{
  "mcpServers": {
    "codecortex": {
      "command": "cortex",
      "args": ["mcp", "start"]
    }
  }
}
```

## Contents

- `hooks.json` + `hooks/*.sh` — same behavior as repo `docs/cursor/`
- `rules/*.mdc` — six codecortex rules
- `RULES-INDEX.md` — intent → skill → subagent map

Hooks are advisory only (no blocking).
