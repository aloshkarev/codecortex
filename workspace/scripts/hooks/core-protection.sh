#!/bin/bash
# Pre: Core Protection hook
# Prevents unauthorized modification of sensitive configuration files.

PROTECTED_FILES=(".ai-sync.toml" "Cargo.toml" "governance/policies/")
MODIFIED_FILES=$(git status --porcelain | awk '{print $2}')

echo "Running pre:core-protection..."

for file in "${PROTECTED_FILES[@]}"; do
    if echo "$MODIFIED_FILES" | grep -q "$file"; then
        echo "WARNING: You are attempting to modify a protected file: $file"
        echo "This requires explicit justification in your implementation plan."
        # We don't exit 1 here to allow intentional changes, but the agent will see this warning.
    fi
done

exit 0
