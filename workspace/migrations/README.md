# Migrations

Managed rollout metadata for rules, skills, and MCP changes.

Use `migrationctl`:

- `migrationctl plan --migration-id <id>`
- `migrationctl apply --migration-id <id> --canary <segment>`
- `migrationctl status`
- `migrationctl rollback`
