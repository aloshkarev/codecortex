#!/usr/bin/env bash
# Advisory session context for CodeCortex (never blocks).
set -euo pipefail

cat <<'EOF'
{
  "additional_context": "CodeCortex (user-codecortex MCP): Discover → Act → Verify. Preflight: manage_codecortex(action=assess|status) or check_health + index_status. Bootstrap/update: manage_codecortex(action=bootstrap|update) or cortex workspace update --targets cursor,hermes. Key tools: get_patch_context, analyze_architecture (top_n/budget 0=full project), analyze_code_smells, find_overrides/class_hierarchy/module_dependencies/find_call_chain, cortex_a2a_spawn_session. Hermes: ~/.hermes/config.yaml mcp_servers (not Codex JSON). Skills: codecortex, codecortex-hermes, codecortex-setup. Do not claim high impact when freshness is stale/partial/warming/unknown."
}
EOF
exit 0
