# ai-workspace shell integration (bash/zsh)
export AI_WORKSPACE="${AI_WORKSPACE:-$HOME/.ai-workspace}"
export AI_TOOLS_BIN="$AI_WORKSPACE/.local/bin"
export AI_BASH_COMPLETIONS_DIR="$AI_WORKSPACE/.local/share/bash-completion/completions"
export AI_ZSH_COMPLETIONS_DIR="$AI_WORKSPACE/.local/share/zsh/site-functions"

case ":$PATH:" in
  *":$AI_TOOLS_BIN:"*) ;;
  *) export PATH="$AI_TOOLS_BIN:$PATH" ;;
esac

alias rsync-ai='rulesync --project-root . --global-root "$AI_WORKSPACE"'
alias async-ai='agentsync --project-root . --global-root "$AI_WORKSPACE"'
alias ikit='instructionkit --project-root .'
alias pctl='policyctl --project-root . --global-root "$AI_WORKSPACE"'
alias ictl='impactctl --project-root .'
alias dctl='driftctl --project-root . --global-root "$AI_WORKSPACE"'
alias mctl='migrationctl --project-root . --global-root "$AI_WORKSPACE"'
alias actl='auditctl --project-root .'

if [ -n "${BASH_VERSION:-}" ]; then
  for completion_file in rulesync agentsync instructionkit; do
    file_path="$AI_BASH_COMPLETIONS_DIR/$completion_file"
    if [ -f "$file_path" ]; then
      # shellcheck disable=SC1090
      source "$file_path"
    fi
  done
fi

if [ -n "${ZSH_VERSION:-}" ]; then
  fpath=("$AI_ZSH_COMPLETIONS_DIR" $fpath)
fi
