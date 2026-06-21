# Python CLI Playbook

Use this playbook for fast delivery CLIs with strong ergonomics and packaging simplicity.

## Recommended Stack

- Parser/framework: `typer` or `click`
- Rich terminal UX: `rich` (optional, TTY-aware)
- Packaging: `pyproject.toml` console scripts

## Implementation Checklist

1. Keep command modules small and testable.
2. Validate inputs early with clear remediation messages.
3. Support non-interactive mode for CI and automation.
4. Separate presentation from command logic.
5. Provide reproducible entry points and lock dependencies.

## Pitfalls

- Hidden side effects in module import time
- Unbounded retries/network calls in command path
- ANSI output in non-TTY contexts
