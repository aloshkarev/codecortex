#!/usr/bin/env bash
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
WORKSPACE_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"
AI_WORKSPACE_DEFAULT="${HOME}/.ai-workspace"
AI_WORKSPACE="${AI_WORKSPACE:-$AI_WORKSPACE_DEFAULT}"
BIN_DIR="${AI_WORKSPACE}/.local/bin"
SHELL_DIR="${AI_WORKSPACE}/.shell"
BASH_COMPLETIONS_DIR="${AI_WORKSPACE}/.local/share/bash-completion/completions"
ZSH_COMPLETIONS_DIR="${AI_WORKSPACE}/.local/share/zsh/site-functions"
FISH_COMPLETIONS_DIR="${AI_WORKSPACE}/.local/share/fish/vendor_completions.d"
CLAUDE_PLUGIN_DIR="${AI_WORKSPACE}/.claude-plugin"
CLAUDE_COMMANDS_DIR="${AI_WORKSPACE}/.claude/commands"
BUILD_RELEASE=1
BOOTSTRAP_TOOLCHAINS=0

usage() {
  cat <<'EOF'
Usage: install-shell-integration.sh [--no-build] [--workspace=/path/to/workspace]

Options:
  --no-build            Skip cargo build and use existing release binaries
  --workspace=PATH      Install into PATH/.local and PATH/.shell
  --bootstrap-toolchains Print missing toolchain install hints
  -h, --help            Show this help message
EOF
}

warn() {
  printf "WARN: %s\n" "$*" >&2
}

preflight_check() {
  local name="$1"
  shift
  if "$@" >/dev/null 2>&1; then
    echo "OK preflight ${name}"
    return 0
  fi
  warn "preflight failed: ${name}"
  return 1
}

print_bootstrap_hints() {
  local os_name
  os_name="$(uname -s)"
  echo
  echo "Toolchain bootstrap hints (${os_name}):"
  if [[ "$os_name" == "Darwin" ]]; then
    echo "  C/C++: xcode-select --install"
    echo "  Rust:  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh && rustup default stable"
    echo "  Python: brew install python"
    echo "  Go: brew install go"
    echo "  Node: brew install node"
    echo "  Docker: install Docker Desktop"
  else
    echo "  C/C++: sudo apt-get update && sudo apt-get install -y build-essential"
    echo "  Rust:  curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh && rustup default stable"
    echo "  Python: sudo apt-get install -y python3 python3-pip"
    echo "  Go: sudo apt-get install -y golang-go"
    echo "  Node: sudo apt-get install -y nodejs npm"
    echo "  Docker: follow https://docs.docker.com/engine/install/"
  fi
}

run_with_timeout() {
  local timeout_seconds="$1"
  shift

  "$@" &
  local cmd_pid="$!"
  local elapsed=0

  while kill -0 "$cmd_pid" 2>/dev/null; do
    if (( elapsed >= timeout_seconds )); then
      kill "$cmd_pid" 2>/dev/null || true
      sleep 1
      kill -9 "$cmd_pid" 2>/dev/null || true
      wait "$cmd_pid" 2>/dev/null || true
      return 124
    fi
    sleep 1
    ((elapsed++))
  done

  wait "$cmd_pid"
}

for arg in "$@"; do
  case "$arg" in
    --no-build) BUILD_RELEASE=0 ;;
    --workspace=*)
      AI_WORKSPACE="${arg#*=}"
      BIN_DIR="${AI_WORKSPACE}/.local/bin"
      SHELL_DIR="${AI_WORKSPACE}/.shell"
      BASH_COMPLETIONS_DIR="${AI_WORKSPACE}/.local/share/bash-completion/completions"
      ZSH_COMPLETIONS_DIR="${AI_WORKSPACE}/.local/share/zsh/site-functions"
      FISH_COMPLETIONS_DIR="${AI_WORKSPACE}/.local/share/fish/vendor_completions.d"
      ;;
    --bootstrap-toolchains)
      BOOTSTRAP_TOOLCHAINS=1
      ;;
    -h|--help)
      usage
      exit 0
      ;;
    *)
      echo "Unknown argument: $arg" >&2
      usage >&2
      exit 1
      ;;
  esac
done

mkdir -p "$BIN_DIR" "$SHELL_DIR" "$BASH_COMPLETIONS_DIR" "$ZSH_COMPLETIONS_DIR" "$FISH_COMPLETIONS_DIR"
mkdir -p "$CLAUDE_PLUGIN_DIR" "$CLAUDE_COMMANDS_DIR"

preflight_ok=0
preflight_check "python3" command -v python3 || preflight_ok=1
preflight_check "pip" python3 -m pip --version || preflight_ok=1
preflight_check "node" command -v node || preflight_ok=1
preflight_check "npx" command -v npx || preflight_ok=1
preflight_check "docker" command -v docker || preflight_ok=1
preflight_check "cortex" command -v cortex || preflight_ok=1
if [[ "$preflight_ok" -ne 0 && "$BOOTSTRAP_TOOLCHAINS" -eq 1 ]]; then
  print_bootstrap_hints
fi

if [[ "$BUILD_RELEASE" -eq 1 ]]; then
  if ! command -v cargo >/dev/null 2>&1; then
    echo "Missing dependency: cargo" >&2
    if command -v rustup >/dev/null 2>&1; then
      echo "Detected rustup but no active toolchain. Run: rustup default stable" >&2
    else
      echo "Install Rust toolchain first: https://rustup.rs/" >&2
    fi
    exit 1
  fi

  if ! cargo --version >/dev/null 2>&1; then
    echo "cargo is installed but not usable (likely no default Rust toolchain)." >&2
    echo "Run: rustup default stable" >&2
    exit 1
  fi

  echo "Building release binaries..."
  cargo build --release \
    -p rulesync \
    -p agentsync \
    -p instructionkit \
    -p policyctl \
    -p impactctl \
    -p driftctl \
    -p migrationctl \
    -p auditctl \
    --manifest-path "${WORKSPACE_ROOT}/Cargo.toml"
fi

for bin in rulesync agentsync instructionkit policyctl impactctl driftctl migrationctl auditctl; do
  src="${WORKSPACE_ROOT}/target/release/${bin}"
  if [[ ! -x "$src" ]]; then
    echo "Binary not found: $src" >&2
    echo "Run without --no-build or build release binaries first." >&2
    exit 1
  fi
  cp "$src" "${BIN_DIR}/${bin}"
  chmod +x "${BIN_DIR}/${bin}"
done

cp "${WORKSPACE_ROOT}/scripts/shell/ai-tools.sh" "${SHELL_DIR}/ai-tools.sh"
cp "${WORKSPACE_ROOT}/scripts/shell/ai-tools.fish" "${SHELL_DIR}/ai-tools.fish"
cp "${WORKSPACE_ROOT}/scripts/tools" "${BIN_DIR}/tools"
chmod +x "${BIN_DIR}/tools"

sync_dir_if_needed() {
  local src="$1"
  local dst="$2"
  mkdir -p "$dst"
  if [[ "$(cd "$src" && pwd)" == "$(cd "$dst" && pwd)" ]]; then
    return 0
  fi
  cp -R "${src}/." "$dst/"
}

if [[ -d "${WORKSPACE_ROOT}/.claude-plugin" ]]; then
  sync_dir_if_needed "${WORKSPACE_ROOT}/.claude-plugin" "${CLAUDE_PLUGIN_DIR}"
fi
if [[ -d "${WORKSPACE_ROOT}/.claude/commands" ]]; then
  sync_dir_if_needed "${WORKSPACE_ROOT}/.claude/commands" "${CLAUDE_COMMANDS_DIR}"
fi

echo "Generating shell completions..."
for cli in rulesync agentsync instructionkit; do
  "${BIN_DIR}/${cli}" completions bash > "${BASH_COMPLETIONS_DIR}/${cli}"
  "${BIN_DIR}/${cli}" completions zsh > "${ZSH_COMPLETIONS_DIR}/_${cli}"
  "${BIN_DIR}/${cli}" completions fish > "${FISH_COMPLETIONS_DIR}/${cli}.fish"
done

echo "Ensuring required MCP configuration..."
if run_with_timeout 45 \
  "${BIN_DIR}/agentsync" \
  --project-root "${WORKSPACE_ROOT}" \
  --global-root "${AI_WORKSPACE}" \
  mcp ensure; then
  mcp_status=0
else
  mcp_status=$?
fi
if [[ "$mcp_status" -ne 0 ]]; then
  if [[ "$mcp_status" -eq 124 ]]; then
    warn "agentsync mcp ensure timed out after 45s; continuing installation."
  else
    warn "agentsync mcp ensure failed with exit code ${mcp_status}. You can retry manually with:"
  fi
  warn "${BIN_DIR}/agentsync --project-root \"${WORKSPACE_ROOT}\" --global-root \"${AI_WORKSPACE}\" mcp ensure"
fi

echo "Running post-install MCP/policy checks..."
if ! run_with_timeout 20 \
  "${BIN_DIR}/agentsync" \
  --project-root "${WORKSPACE_ROOT}" \
  --global-root "${AI_WORKSPACE}" \
  mcp doctor >/dev/null 2>&1; then
  warn "agentsync mcp doctor check failed; investigate with: tools doctor"
fi
if ! run_with_timeout 20 \
  "${BIN_DIR}/policyctl" \
  --project-root "${WORKSPACE_ROOT}" \
  --global-root "${AI_WORKSPACE}" \
  validate >/dev/null 2>&1; then
  warn "policyctl validate check failed; run policyctl validate manually"
fi
if ! run_with_timeout 20 \
  "${BIN_DIR}/rulesync" \
  --project-root "${WORKSPACE_ROOT}" \
  --global-root "${AI_WORKSPACE}" \
  --profile rust-backend \
  plan >/dev/null 2>&1; then
  warn "rulesync profile rendering check failed; run rulesync --profile rust-backend plan manually"
fi

ensure_line() {
  local file="$1"
  local line="$2"
  mkdir -p "$(dirname "$file")"
  touch "$file"
  if ! grep -Fq "$line" "$file"; then
    printf "\n%s\n" "$line" >> "$file"
  fi
}

bash_line="[ -f \"${SHELL_DIR}/ai-tools.sh\" ] && source \"${SHELL_DIR}/ai-tools.sh\""
zsh_line="[ -f \"${SHELL_DIR}/ai-tools.sh\" ] && source \"${SHELL_DIR}/ai-tools.sh\""
fish_line="test -f \"${SHELL_DIR}/ai-tools.fish\"; and source \"${SHELL_DIR}/ai-tools.fish\""

ensure_line "${HOME}/.bashrc" "$bash_line"
ensure_line "${HOME}/.zshrc" "$zsh_line"
ensure_line "${HOME}/.config/fish/config.fish" "$fish_line"

if [[ "$(uname -s)" == "Darwin" ]]; then
  ensure_line "${HOME}/.bash_profile" "$bash_line"
fi

echo "Installed binaries to ${BIN_DIR}"
echo "Shell integration files copied to ${SHELL_DIR}"
echo "Completions written to:"
echo "  ${BASH_COMPLETIONS_DIR}"
echo "  ${ZSH_COMPLETIONS_DIR}"
echo "  ${FISH_COMPLETIONS_DIR}"
echo "Claude plugin files:"
echo "  ${CLAUDE_PLUGIN_DIR}"
echo "  ${CLAUDE_COMMANDS_DIR}"
echo "Restart terminal or source your shell rc file:"
echo "  source ~/.bashrc  # bash"
echo "  source ~/.zshrc   # zsh"
echo "  source ~/.config/fish/config.fish  # fish"
echo
echo "Run diagnostics:"
echo "  tools doctor"