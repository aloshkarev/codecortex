#!/usr/bin/env bash
# Suggest A2A spawn for complex flows (Grok variant).
set -euo pipefail

input=$(cat)
server=$(echo "$input" | jq -r '.server // .mcp_server // empty' 2>/dev/null || true)
tool=$(echo "$input" | jq -r '.tool_name // .tool // empty' 2>/dev/null || true)

if echo "$server" | grep -qi 'codecortex'; then
  if echo "$tool" | grep -qiE 'get_impact_graph|analyze_code_relationships|branch_structural_diff|pr_review|find_patterns|patch_plan'; then
    jq -n '{
      permission: "allow",
      agent_message: "Grok: complex trace/review - use cortex_a2a_spawn_session (e.g. pr_review or consensus_review) + blackboard instead of many sequential MCP calls. See docs/A2A.md + .grok/agents/."
    }'
    exit 0
  fi
fi

echo '{ "permission": "allow" }'
exit 0
