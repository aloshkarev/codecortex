# Agents Index

Canonical naming and structure:

- `../instructions/global/naming-conventions.md`
- `AGENT.template.md`
- `index.json` (machine-readable recommendation catalog and aliases)

## Fast Discovery (Canonical Domain Packs)

| Domain | Designer | Developer | Debugger | Reviewer | Optimizer | Adviser | Analyzer |
| --- | --- | --- | --- | --- | --- | --- | --- |
| System Architecture | `system-architecture-designer` | - | `system-architecture-debugger` | `system-architecture-reviewer` | - | - | - |
| Rust | - | `rust-code-developer` | `rust-code-debugger` | `rust-code-reviewer` | `rust-code-optimizer` | - | - |
| C++ | - | `cpp-code-developer` | `cpp-code-debugger` | `cpp-code-reviewer` | `cpp-code-optimizer` | - | - |
| C | - | `c-code-developer` | `c-code-debugger` | `c-code-reviewer` | `c-code-optimizer` | - | - |
| TypeScript | - | `typescript-code-developer` | `typescript-code-debugger` | `typescript-code-reviewer` | `typescript-code-optimizer` | - | - |
| Python | - | `python-code-developer` | `python-code-debugger` | `python-code-reviewer` | `python-code-optimizer` | - | - |
| Golang | - | `golang-code-developer` | `golang-code-debugger` | `golang-code-reviewer` | `golang-code-optimizer` | - | - |
| DevOps | `devops-designer` | - | - | - | `devops-optimizer` | - | - |
| Tech Lead | - | - | - | `techlead-reviewer` | - | `techlead-adviser` | - |
| Staff Engineering | - | - | - | - | - | `staff-engineering-adviser` | `staff-engineering-analyzer` |

## General-Purpose and Utility Agents

| Agent | Purpose |
| --- | --- |
| `code-reviewer` | General code review against plans and standards |
| `human-content-writer` | Reverse AI-style rewrite utility |

## Notes

- Coding domains use `<domain>-code-<role>`.
- Non-coding domains use `<domain>-<role>`.
- Legacy names are kept as compatibility aliases and normalized via `agents/index.json`.
