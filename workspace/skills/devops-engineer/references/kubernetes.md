# Kubernetes Architecture & Best Practices

When deploying to Kubernetes, workloads must be resilient, observable, and strictly constrained.

## 1. Resource Requests and Limits
Never deploy a pod without defining resource boundaries.
- **Requests:** What the pod needs to start. Used by the scheduler to place the pod.
- **Limits:** The hard cap. If memory exceeds the limit, the pod is OOMKilled. If CPU exceeds the limit, the pod is throttled.
```yaml
resources:
  requests:
    memory: "128Mi"
    cpu: "250m"
  limits:
    memory: "256Mi"
    cpu: "500m"
```

## 2. Health Probes
Kubelet needs to know if your app is alive.
- **Liveness Probe:** Is the app ready to receive traffic? (If it fails, K8s removes it from the Service load balancer).
- **Readiness Probe:** (Often synonymous with liveness, but used for temporary unavailability).
- **Startup Probe:** Used for legacy apps that take a long time to start up, preventing them from being killed by premature Liveness probe failures.

## 3. Deployment Strategies
- **RollingUpdate (Default):** Replaces pods one by one. Ensure `maxUnavailable` and `maxSurge` are configured so capacity doesn't drop during deployments.
- **Graceful Shutdown:** Applications must listen for `SIGTERM` and finish inflight requests before exiting. Set `terminationGracePeriodSeconds` accordingly.

## 4. Configuration and Secrets
- Decouple config from code using `ConfigMap` and `Secret`.
- Never commit base64 encoded K8s `Secret` manifests to Git. Use tools like External Secrets Operator, Sealed Secrets, or SOPS to pull secrets from AWS Secrets Manager/Hashicorp Vault.

## 5. Affinity and Anti-Affinity
Use `podAntiAffinity` to ensure replicas of the same service are spread across different nodes and availability zones to survive a node/AZ failure.