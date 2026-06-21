#!/usr/bin/env bash
# Remind to prefer CodeCortex for structure queries (Grok variant).
set -euo pipefail

input=$(cat)
server=$(echo "$input" | jq -r '.server // .mcp_server // empty' 2>/dev/null || true)
tool=$(echo "$input" | jq -r '.tool_name // .tool // empty' 2>/dev/null || true)

# Already using CodeCortex
if echo "$server" | grep -qi 'codecortex'; then
  echo '{ "permission": "allow" }'
  exit 0
fi

# Heuristic for code search tools
if echo "$tool" | grep -qiE 'search|grep|find|codebase|impact'; then
  jq -n '{
    permission: "allow",
    agent_message: "Grok: For repo graph, callers, patch context or impact, use codecortex MCP tools (recommend_tools, get_impact_graph, get_patch_context) + check_health instead of broad searches."
  }'
  exit 0
fi

echo '{ "permission": "allow" }'
exit 0
