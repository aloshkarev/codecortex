#!/usr/bin/env bash
# Shrink-only architecture drift gate against a metrics baseline.
# Mirrors cortex_quality.sh (cortex-missing fallback) and a2a_consensus_review.sh
# (freshness == "fresh" preflight).
set -euo pipefail

ROOT="$(cd "$(dirname "$0")/../.." && pwd)"
REPORTS_DIR="${REPORTS_DIR:-${ROOT}/reports}"
CORTEX="${CORTEX_BIN:-cortex}"
BASELINE="${BASELINE:-${ROOT}/docs/architecture/metrics-baseline.json}"
SCAN_PATH="${1:-.}"

usage() {
    cat <<'EOF'
Usage: check_architecture_drift.sh [SCAN_PATH]

Environment:
  CORTEX_BIN      cortex CLI (default: cortex)
  REPORTS_DIR     Output directory (default: reports)
  BASELINE        Baseline JSON/TSV path (default: docs/architecture/metrics-baseline.json)

Exit codes:
  0  pass
  1  fail (violations)
  2  warn / freshness not fresh / no high-confidence verdict
  127 cortex missing (written as skipped JSON; exit 0 to match quality-script fallback)
EOF
}

if [[ "${1:-}" == "-h" || "${1:-}" == "--help" ]]; then
    usage
    exit 0
fi

mkdir -p "${REPORTS_DIR}"
OUT="${REPORTS_DIR}/architecture-drift.json"

if ! command -v "${CORTEX}" >/dev/null 2>&1; then
    echo "warning: cortex not found (${CORTEX}); skipping architecture drift gate" >&2
    echo '{"verdict":"warn","high_confidence_claims":"refused","warnings":["cortex_missing"]}' >"${OUT}"
    exit 0
fi

cd "${ROOT}"

if command -v jq >/dev/null 2>&1; then
    if ! "${CORTEX}" index status --json 2>/dev/null | jq -e '.freshness == "fresh"' >/dev/null 2>&1; then
        echo "warning: index freshness is not fresh; high-confidence architecture verdict refused" >&2
        echo '{"verdict":"warn","high_confidence_claims":"refused","freshness":"not_fresh","warnings":["index freshness is not fresh"]}' >"${OUT}"
        exit 2
    fi
fi

echo "==> cortex analyze architecture ${SCAN_PATH} --baseline ${BASELINE}"
set +e
"${CORTEX}" analyze architecture "${SCAN_PATH}" \
    --granularity crate \
    --top-n 0 \
    --budget-tokens 0 \
    --baseline "${BASELINE}" \
    --format json \
    >"${OUT}" 2>"${REPORTS_DIR}/architecture-drift.stderr"
status=$?
set -e

if [[ "${status}" -eq 0 ]]; then
    echo "PASS: architecture drift"
    exit 0
fi

echo "architecture drift command exited ${status}" >&2
if command -v jq >/dev/null 2>&1 && jq -e '.drift.verdict == "fail"' "${OUT}" >/dev/null 2>&1; then
    exit 1
fi
exit 2
