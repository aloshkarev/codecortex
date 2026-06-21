# Regression Isolation

Use this for release-induced incidents.

## Isolation Flow

1. Compare incident start with deployment/change window.
2. Segment by feature flag, region, shard, or tenant.
3. Bisect behavior via canary controls where possible.
4. Confirm fix with same telemetry used to detect regression.
