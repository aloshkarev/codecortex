# Rust CLI Playbook

Use this playbook for robust CLIs with strong type safety and low operational risk.

## Recommended Stack

- Parser: `clap` derive API
- Output: `serde` + optional JSON mode
- Errors: `thiserror`/`anyhow` with concise user-facing messages

## Implementation Checklist

1. Model subcommands with enums and typed argument structs.
2. Keep `main` minimal; route to command handlers.
3. Distinguish user errors from internal failures via exit codes.
4. Gate interactive UX behind TTY checks.
5. Add snapshot tests for `--help` and integration tests for command behavior.

## Pitfalls

- Panics on invalid user input
- Blocking operations in async code paths
- Unstable output format for scripted consumers
