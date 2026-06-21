#!/usr/bin/env bash
# Install CodeCortex hooks, plugins, skills, agents for Grok CLI / Grok Build.
# Grok auto-discovers AGENTS.md, .grok/plugins, .grok/hooks, .grok/skills + MCP servers.
# Usage from project root:
#   /path/to/codecortex/plugin/codecortex/grok/install.sh [--symlink]
set -euo pipefail

GROK_PACK="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
PLUGIN_ROOT="$(cd "${GROK_PACK}/.." && pwd)"
PROJECT_ROOT="$(pwd)"
USE_SYMLINK=0

while [[ $# -gt 0 ]]; do
  case "$1" in
    --symlink) USE_SYMLINK=1; shift ;;
    -h|--help)
      echo "Usage: install.sh [--symlink]"
      echo "  Imports CodeCortex skills/agents/hooks into ${PROJECT_ROOT}/.grok/"
      echo "  (Grok Build/CLI auto-loads these + AGENTS.md + MCP)"
      exit 0
      ;;
    *) echo "unknown option: $1" >&2; exit 1 ;;
  esac
done

install_tree() {
  local src="$1"
  local dest="$2"
  local name
  name="$(basename "$src")"
  local target="${dest}/${name}"
  if [[ -e "$target" ]]; then
    echo "warning: ${target} exists — skipping (use MCP workspace_setup with overwrite)"
    return 0
  fi
  if [[ "$USE_SYMLINK" -eq 1 ]]; then
    ln -s "$src" "$target"
  elif [[ -d "$src" ]]; then
    cp -a "$src" "$target"
  else
    cp -a "$src" "$target"
  fi
  echo "  imported ${target}"
}

echo "Importing CodeCortex for Grok into ${PROJECT_ROOT}/.grok/ ..."
mkdir -p "${PROJECT_ROOT}/.grok/skills" "${PROJECT_ROOT}/.grok/agents"
mkdir -p "${PROJECT_ROOT}/.grok/hooks" "${PROJECT_ROOT}/.grok/plugins"

# Import shared skills (from plugin root)
echo "  skills..."
for d in "${PLUGIN_ROOT}/skills/"*/; do
  [[ -d "$d" ]] || continue
  install_tree "$d" "${PROJECT_ROOT}/.grok/skills"
done

# Import agents
echo "  agents..."
for f in "${PLUGIN_ROOT}/agents/"*.md; do
  [[ -f "$f" ]] || continue
  install_tree "$f" "${PROJECT_ROOT}/.grok/agents"
done

# Import hooks (prefer grok-specific variants under grok/hooks/ for Grok-tailored messages/paths; fallback to shared)
echo "  hooks..."
HOOK_SRC="${GROK_PACK}/hooks"
if [[ ! -d "$HOOK_SRC" ]] || [[ -z "$(ls "$HOOK_SRC"/*.sh 2>/dev/null)" ]]; then
  HOOK_SRC="${PLUGIN_ROOT}/hooks"
fi
if [[ -d "$HOOK_SRC" ]]; then
  cp -a "$HOOK_SRC/"*.sh "${PROJECT_ROOT}/.grok/hooks/" 2>/dev/null || true
  chmod +x "${PROJECT_ROOT}/.grok/hooks/"*.sh 2>/dev/null || true
  echo "  hooks from $HOOK_SRC"
fi

# Grok may also look under project.grok/ or specific plugin dir; provide a plugins/ entry point
# Symlink or copy the top-level README as plugin manifest hint
if [[ -f "${PLUGIN_ROOT}/README.md" ]]; then
  cp -a "${PLUGIN_ROOT}/README.md" "${PROJECT_ROOT}/.grok/plugins/codecortex.md" 2>/dev/null || true
fi

# Import / seed AGENTS.md at project root (primary discovery for Grok Build/CLI).
# Grok-specific version references .grok/ layout + CodeCortex workflows.
if [[ -f "${GROK_PACK}/AGENTS.md" ]]; then
  if [[ -f "${PROJECT_ROOT}/AGENTS.md" ]]; then
    echo "warning: backing up existing AGENTS.md to AGENTS.md.bak.codecortex"
    cp "${PROJECT_ROOT}/AGENTS.md" "${PROJECT_ROOT}/AGENTS.md.bak.codecortex" || true
  fi
  cp -a "${GROK_PACK}/AGENTS.md" "${PROJECT_ROOT}/AGENTS.md"
  echo "  AGENTS.md (Grok-optimized at root; Grok auto-discovers)"
elif [[ -f "${PLUGIN_ROOT}/../../AGENTS.md" ]]; then
  # Fallback to repo root AGENTS if no grok variant
  if [[ ! -f "${PROJECT_ROOT}/AGENTS.md" ]]; then
    cp -a "${PLUGIN_ROOT}/../../AGENTS.md" "${PROJECT_ROOT}/AGENTS.md" || true
    echo "  AGENTS.md (repo root fallback)"
  fi
fi

# Also place a copy under .grok/ for explicit discovery
if [[ -f "${PROJECT_ROOT}/AGENTS.md" ]]; then
  cp -a "${PROJECT_ROOT}/AGENTS.md" "${PROJECT_ROOT}/.grok/AGENTS.md" 2>/dev/null || true
fi

# Write a grok-friendly hooks manifest (if Grok supports Cursor/Claude style hooks.json)
if [[ -f "${GROK_PACK}/hooks.json" ]]; then
  if [[ -f "${PROJECT_ROOT}/.grok/hooks.json" ]]; then
    cp "${PROJECT_ROOT}/.grok/hooks.json" "${PROJECT_ROOT}/.grok/hooks.json.bak.codecortex" || true
  fi
  cp "${GROK_PACK}/hooks.json" "${PROJECT_ROOT}/.grok/hooks.json"
  echo "  .grok/hooks.json (adapted)"
fi

# Drop MCP config (Grok picks mcpServers from .grok/settings.json or mcp.json)
CORTEX_CMD="${CORTEX_MCP_COMMAND:-cortex}"
MCP_BLOCK='{
  "mcpServers": {
    "codecortex": {
      "command": "'"${CORTEX_CMD}"'",
      "args": ["mcp", "start"],
      "cwd": "'"${PROJECT_ROOT}"'"
    }
  }
}'

mkdir -p "${PROJECT_ROOT}/.grok"
echo "$MCP_BLOCK" > "${PROJECT_ROOT}/.grok/mcp.json"
# If user has a settings.json, we don't overwrite it; suggest manual merge or use cortex mcp config
if [[ ! -f "${PROJECT_ROOT}/.grok/settings.json" ]]; then
  echo "$MCP_BLOCK" > "${PROJECT_ROOT}/.grok/settings.json"
fi

echo ""
echo "Grok import complete."
echo "  - AGENTS.md (root + .grok/)"
echo "  - .grok/skills/ , .grok/agents/ , .grok/hooks/ , .grok/plugins/"
echo "  - .grok/mcp.json + .grok/settings.json (mcpServers)"
echo ""
echo "Grok Build/CLI auto-discovers AGENTS.md + .grok/ + MCP. Hooks are Grok-specific variants."
echo "Run: cortex doctor   to verify."
echo "Run: cortex mcp config --for grok --with-a2a   for A2A wiring snippet."
