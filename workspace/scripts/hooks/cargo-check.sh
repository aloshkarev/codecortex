#!/bin/bash
# Stop: Cargo Check hook
# Ensures the repository remains in a valid state (fmt, clippy, tests).

echo "Running stop:cargo-check..."
make check
if [ $? -eq 0 ]; then
    echo "SUCCESS: Repository quality gate passed."
    exit 0
else
    echo "ERROR: Repository quality gate failed. Please fix formatting, clippy warnings, or test failures."
    exit 1
fi
