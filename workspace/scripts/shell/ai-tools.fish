# ai-workspace shell integration (fish)
if not set -q AI_WORKSPACE
    set -gx AI_WORKSPACE "$HOME/.ai-workspace"
end

set -gx AI_TOOLS_BIN "$AI_WORKSPACE/.local/bin"
set -gx AI_FISH_COMPLETIONS_DIR "$AI_WORKSPACE/.local/share/fish/vendor_completions.d"
if not contains -- $AI_TOOLS_BIN $PATH
    set -gx PATH $AI_TOOLS_BIN $PATH
end

if not contains -- $AI_FISH_COMPLETIONS_DIR $fish_complete_path
    set -g fish_complete_path $AI_FISH_COMPLETIONS_DIR $fish_complete_path
end

alias rsync-ai='rulesync --project-root . --global-root "$AI_WORKSPACE"'
alias async-ai='agentsync --project-root . --global-root "$AI_WORKSPACE"'
alias ikit='instructionkit --project-root .'
alias pctl='policyctl --project-root . --global-root "$AI_WORKSPACE"'
alias ictl='impactctl --project-root .'
alias dctl='driftctl --project-root . --global-root "$AI_WORKSPACE"'
alias mctl='migrationctl --project-root . --global-root "$AI_WORKSPACE"'
alias actl='auditctl --project-root .'
