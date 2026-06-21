# Skills Index

Shared reusable skills for expert agents.  
Canonical structure and naming are defined in:

- `templates/SKILL.template.md`
- `../instructions/global/expert-agent-skill-framework.md`
- `../instructions/global/naming-conventions.md`
- `index.json` (machine-readable recommendation catalog and aliases)

## Fast Discovery (Canonical Domain Packs)

| Domain | Designer | Developer | Debugger | Reviewer | Optimizer | Adviser | Analyzer |
| --- | --- | --- | --- | --- | --- | --- | --- |
| System Architecture | `architecture-designer` | - | `architecture-debugger` | `architecture-reviewer` | - | - | - |
| Rust | - | `rust-engineer` | `rust-debugger` | `rust-reviewer` | `rust-optimizer` | - | - |
| C++ | - | `cpp-pro` | `cpp-debugger` | `cpp-reviewer` | `cpp-optimizer` | - | - |
| C | - | `c-pro` | `c-debugger` | `c-reviewer` | `c-optimizer` | - | - |
| TypeScript | - | `typescript-pro` | `typescript-debugger` | `typescript-reviewer` | `typescript-optimizer` | - | - |
| Python | - | `python-pro` | `python-debugger` | `python-reviewer` | `python-optimizer` | - | - |
| Golang | - | `golang-pro` | `golang-debugger` | `golang-reviewer` | `golang-optimizer` | - | - |
| DevOps | `devops-designer` | `devops-engineer` | - | - | `devops-optimizer` | - | - |
| Tech Lead | - | - | - | `techlead-review` | - | `techlead-adviser` | - |
| Staff Engineering | - | - | - | - | - | `staff-engineering-adviser` | `staff-impact-analysis` |

## Supporting Platform/Quality Skills

| Skill | Purpose |
| --- | --- |
| `code-reviewer` | General multi-language implementation review |
| `test-master` | Test strategy, quality gates, automation |
| `monitoring-expert` | Observability, alerting, profiling |
| `security-reviewer` | Security-focused design and implementation review |
| `codecortex` | Code graph context building with CodeCortex (`cortex`) |
| `session-wrap-up` | End-of-session governance and handoff |
| `api-designer` | API contracts and interface design |
| `sre-engineer` | Reliability operations and incident readiness |

## Naming and Reuse Rules

- Use role-oriented skills for routing (`<domain>-<role>`).
- Reuse shared instructions/checklists instead of duplicating long guidance.
- Keep specialist compatibility names (like `react-expert`) when required, but prefer canonical role-oriented naming for new packs.
- Canonicalization/alias map lives in `skills/index.json`; resolvers normalize aliases before validation.
