#!/usr/bin/env bash
# Advisory session context for CodeCortex (Grok Build / Grok CLI variant). Never blocks.
set -euo pipefail

cat <<'EOF'
{
  "additional_context": "CodeCortex (via user-codecortex MCP for Grok): Discover (get_project_profile for tech stack: langs/signals/deps/crates) → Act (scoped, get_patch_context before edits, auto skills/agents from profile+ catalogs) → Verify (freshness). Bootstrap auto-manages .ai-sync.toml + guidance + A2A. Prefer profile/context. Grok loads AGENTS + .grok/."
}
EOF
exit 0
