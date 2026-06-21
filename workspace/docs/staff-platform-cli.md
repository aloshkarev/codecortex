# Staff+ Platform CLI Guide

## Tooling Matrix

- `policyctl`: policy validation and enforcement.
- `impactctl`: impact and blast-radius discovery.
- `driftctl`: managed config drift scan/fix.
- `migrationctl`: rollout planning and rollback control.
- `auditctl`: traceability and snapshot capture.

## Suggested Workflow

1. `policyctl validate`
2. `impactctl symbol <target>`
3. `migrationctl plan --migration-id <id>`
4. `driftctl scan --fail-on-drift`
5. `migrationctl apply --migration-id <id> --canary <segment>`
6. `auditctl snapshot`

## Leadership Use Cases

- Tech lead: enforce standards and prevent unmanaged drift.
- Staff+: model impact, stage migrations, and provide governance evidence.
