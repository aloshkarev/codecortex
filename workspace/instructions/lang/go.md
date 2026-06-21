# Go Guidelines

## Architecture and Style Defaults

- Keep packages cohesive and dependency direction explicit.
- Prefer concrete types internally and interfaces at boundaries.
- Keep handlers/services small and composable.

## Testing and Verification

- Run `go test ./...` for changed packages.
- Add table-driven tests for business logic and edge cases.

## Performance and Safety

- Use context cancellation/timeouts on I/O boundaries.
- Benchmark before optimizing (`go test -bench`).
- Guard goroutine fan-out with bounded worker patterns.

## Anti-Patterns

- Avoid hidden global state and mutable singletons.
- Avoid ignoring returned errors.
