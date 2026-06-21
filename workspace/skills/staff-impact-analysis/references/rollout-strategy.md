# Rollout Strategy

A Staff-level change requires a meticulously planned rollout strategy with defined phases, verification steps, and escape hatches.

## 1. Feature Flags
- Wrap the new architecture or logic in a dynamic feature flag.
- This allows operations to decouple *deployment* (putting code on servers) from *release* (exposing the feature to users).
- It enables an instant rollback (toggling the flag off) without waiting for CI/CD pipelines to build and deploy a revert commit.

## 2. Canary Deployments
- Route a small percentage of traffic (e.g., 1%, then 10%, then 50%) to the new code or new infrastructure.
- Monitor error rates, latency, and business metrics closely on the canary group compared to the baseline.
- If anomalies are detected, the deployment is automatically or manually halted and rolled back.

## 3. Defining Rollback Triggers
Never deploy without knowing exactly what will cause you to abort. Define explicit triggers:
- **Technical Triggers:** 5xx error rate exceeds 1%; p99 latency increases by >200ms; memory usage spikes by 30%.
- **Business Triggers:** Checkout conversion drops by >2%; significant increase in support tickets.

## 4. The Point of No Return
Identify if and when a rollback becomes impossible or highly destructive.
- E.g., Once a destructive database migration has occurred and new user data has been written in the new format, rolling back code without migrating data backwards will cause data loss.
- Mitigation: Delay the point of no return as long as possible (e.g., by using dual writes).