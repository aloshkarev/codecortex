#!/usr/bin/env bash
# Advisory follow-up for freshness (Grok variant).
set -euo pipefail

input=$(cat)
output=$(echo "$input" | jq -r '.output // .result // .message // empty' 2>/dev/null || true)

if [[ -z "$output" ]]; then
  echo '{}'
  exit 0
fi

if ! echo "$output" | grep -qiE 'blocked_freshness|freshness.*unknown|freshness.*stale|freshness.*partial'; then
  echo '{}'
  exit 0
fi

jq -n '{
  followup_message: "Grok: CodeCortex freshness issue detected. Spawn codecortex-indexer (or run cortex index), then use check_health + explain_index_freshness before high-confidence work. See AGENTS.md."
}'
exit 0
