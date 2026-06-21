#!/usr/bin/env bash
# Inject CodeCortex skill for subagents (Grok variant - uses .grok/ layout).
set -euo pipefail

input=$(cat)
name=$(echo "$input" | jq -r '.subagent_type // .agent_name // .name // empty' 2>/dev/null || true)

skill=""
case "$name" in
  codecortex-indexer) skill=".grok/skills/codecortex-indexing/SKILL.md" ;;
  codecortex-analyzer) skill=".grok/skills/codecortex/SKILL.md" ;;
  codecortex-pr-reviewer|codecortex-patch-planner) skill=".grok/skills/codecortex-workflows/SKILL.md" ;;
esac

if [[ -z "$skill" ]]; then
  echo '{}'
  exit 0
fi

jq -n \
  --arg skill "$skill" \
  --arg name "$name" \
  '{
    agent_message: ("Grok: bind CodeCortex skill for " + $name + ": " + $skill + " (also see root AGENTS.md + .grok/agents/)")
  }'
exit 0
