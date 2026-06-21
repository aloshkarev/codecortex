#!/bin/bash
# Pre: Policy Gatekeeper hook
# Validates changes against project governance policies.

echo "Running pre:policy-gatekeeper..."
make policy-validate
if [ $? -eq 0 ]; then
    echo "SUCCESS: Policy validation passed."
    exit 0
else
    echo "ERROR: Policy validation failed. Check governance/policies/ for compliance."
    exit 1
fi
