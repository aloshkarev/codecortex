# Architecture Risk Review

Evaluate system risk before merge/release.

## High-Risk Signals

- Single point of failure on critical path.
- Unbounded queues or fan-out without backpressure.
- No rollback path for data/schema migration.
- Cross-region assumptions without latency/failure testing.
- Security boundaries mixed with business logic.

## Required Mitigations

- Degrade mode defined.
- Rollback trigger thresholds defined.
- Canary and observability plan included.
