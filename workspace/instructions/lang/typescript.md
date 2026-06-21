# TypeScript Guidelines

## Architecture and Style Defaults

- Keep strict mode enabled and model domain constraints in types.
- Use discriminated unions for state machines and workflows.
- Prefer explicit module boundaries and narrow exported APIs.

## Testing and Verification

- Run typecheck and tests for changed packages/apps.
- Add tests for runtime validation when ingesting untrusted data.

## Performance and Safety

- Avoid runtime assumptions from compile-time types; validate external inputs.
- Use `satisfies` and typed builders for configuration safety.
- Keep bundle impact visible for new dependencies.

## Anti-Patterns

- Avoid `any` in public surfaces unless explicitly justified.
- Avoid `as` assertions as a substitute for validation/narrowing.
