#!/bin/bash
# Pre: Trait Investigation hook
# Ensures agents understand abstractions before modifying core logic.

echo "Running pre:trait-investigation..."

# In a CLI context, we check if sync-core files are being modified.
MODIFIED_CORE=$(git status --porcelain | grep "crates/sync-core/src/" | awk '{print $2}')

if [ -n "$MODIFIED_CORE" ]; then
    echo "NOTICE: You are modifying sync-core. Ensure you have read the relevant traits in crates/sync-core/src/fs.rs and architecture.mdc."
fi

exit 0
