# Governance Policies

This directory contains policy-as-code files for tech lead and staff+ workflows.

## Recommended Files

- `default-policy.toml` - baseline validation and enforcement rules
- `team-*.toml` - team-specific overlays

## Policy Lifecycle

1. Edit policy
2. Validate with `policyctl validate`
3. Enforce with `policyctl enforce`
4. Snapshot changes with `auditctl snapshot`
