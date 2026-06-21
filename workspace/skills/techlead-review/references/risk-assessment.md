# Risk Assessment

Evaluate the systemic risk of proposed changes to ensure stability, security, and smooth operations.

## Key Considerations

### 1. Deployment & Rollout Risks
- **Big Bang vs. Incremental:** Does this change require deploying multiple components simultaneously? Big bang deployments are highly risky.
- **Feature Flags:** Is the new behavior gated behind a feature flag so it can be disabled instantly without a redeploy?
- **Data Migrations:** Does this involve database schema changes? Schema changes should generally be separated from code changes that rely on them (Expand and Contract pattern).

### 2. Rollback Readiness
- Is it possible to revert this commit without breaking the system?
- If the database was migrated, how does the system handle a code rollback? Is the new schema backward-compatible with the old code?

### 3. Observability
- How will we know if this new feature is failing in production?
- Are there appropriate metrics, alerts, and log statements included in the change?

### 4. Security & Compliance
- Does this change touch authentication, authorization, or PII (Personally Identifiable Information)?
- Are new inputs properly sanitized?
- Are we logging sensitive data by accident?

### 5. Performance & Scalability
- Will this change cause N+1 queries?
- Does it introduce synchronous external calls in critical paths?
- What happens to memory/CPU consumption at 100x the current scale?