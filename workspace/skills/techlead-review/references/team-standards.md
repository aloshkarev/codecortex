# Team Standards & Governance

A Tech Lead ensures that changes elevate the team's standard of engineering and maintainability.

## Key Considerations

### 1. Configuration Drift
- Does this PR alter project-wide linting, formatting, or build scripts?
- If so, is the change justified, documented, and communicated to the team?
- Will this cause merge conflicts for everyone else currently working on branches?

### 2. Testing Strategy
- Is the testing approach adequate? (Not just coverage %, but testing the right things).
- Are we overly reliant on slow end-to-end tests when unit tests would suffice?
- Does the PR introduce flaky tests?

### 3. Documentation & Knowledge Sharing
- Have architectural decision records (ADRs) or design docs been updated if the architecture shifted?
- Are complex workflows explained in runbooks or READMEs?
- Is the PR description itself clear enough to serve as a historical record of *why* this change was made?

### 4. Cognitive Load
- How hard will it be for a new engineer to understand this code?
- Does the change introduce bespoke, clever solutions when standard, boring solutions exist?
- Aim for "boring" technology and readable code over "clever" one-liners.