# Go CLI Playbook

Use this playbook for operational CLIs where static binaries and reliability are primary.

## Recommended Stack

- Parser: `cobra`
- Config: `viper` (with explicit precedence rules)
- Distribution: cross-compiled static binaries

## Implementation Checklist

1. Model command tree with clear ownership and boundaries.
2. Keep business logic independent from Cobra command wiring.
3. Enforce context cancellation and timeout-aware network calls.
4. Return explicit exit codes for automation workflows.
5. Add end-to-end tests for critical commands and config paths.

## Pitfalls

- Global mutable state across subcommands
- Silent config precedence conflicts
- Inconsistent error formats across commands
