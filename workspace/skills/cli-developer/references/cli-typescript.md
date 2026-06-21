# TypeScript CLI Playbook

Use this playbook for cross-platform CLIs in Node.js ecosystems with strong DX.

## Recommended Stack

- Parser: `commander` or `yargs`
- Validation: `zod` for structured input boundaries
- Packaging: dual ESM/CJS only when compatibility requires it

## Implementation Checklist

1. Keep command contracts typed end-to-end.
2. Centralize common flags (`--verbose`, `--json`, `--config`).
3. Provide deterministic stderr/stdout behavior for shell composition.
4. Ship completion scripts and docs for primary flows.
5. Add integration tests that execute packaged commands.

## Pitfalls

- Runtime/compile target mismatch
- Slow cold start from heavy top-level imports
- Breaking flag semantics between minor versions
