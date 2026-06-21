#!/usr/bin/env bash
# Suggest patch context before edits (Grok-specific advisory).
set -euo pipefail

input=$(cat)
path=$(echo "$input" | jq -r '
  .tool_input.path //
  .tool_input.file_path //
  .tool_input.target_file //
  .path //
  empty
' 2>/dev/null || true)

if [[ -z "$path" ]] || [[ "$path" != *"crates/"* && "$path" != *"/src/"* ]]; then
  echo '{}'
  exit 0
fi

jq -n \
  --arg path "$path" \
  '{
    agent_message: ("Grok + CodeCortex: non-trivial edit detected at " + $path + ". Use get_patch_context (codecortex) scoped to module, or spawn codecortex-patch-planner before reads. Check AGENTS.md and .grok/ for rules. Verify with index_status / freshness.")
  }'
exit 0
