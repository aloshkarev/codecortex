# Dependency Boundary Review

Assess architecture boundaries with focus on coupling and contract safety.

## Checklist

- Are contracts explicit and versioned at boundaries?
- Is there directional dependency flow (no cyclic coupling)?
- Are cross-service calls bounded with timeout/retry/circuit controls?
- Is shared state ownership clear and single-writer where needed?
- Are integration points covered by contract tests?
