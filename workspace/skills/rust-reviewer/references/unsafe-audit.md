# Unsafe Audit

For each `unsafe` block:

1. State safety invariants in comments.
2. Verify preconditions are checked before entering unsafe section.
3. Confirm no aliasing/lifetime violations are introduced.
4. Ensure tests cover unsafe boundary behavior.
