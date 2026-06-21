# C Guidelines

## Architecture and Style Defaults

- Prefer small modules with explicit ownership and lifecycle boundaries.
- Keep interfaces in headers minimal and stable.
- Centralize error codes and consistent cleanup patterns.

## Testing and Verification

- Compile with strict warnings and static analysis when available.
- Add unit/integration tests for boundary and failure paths.

## Performance and Safety

- Favor bounds-checked operations and defensive memory handling.
- Use sanitizers (ASan/UBSan) in development pipelines.
- Document lifetime and buffer ownership at API boundaries.

## Anti-Patterns

- Avoid unchecked pointer arithmetic in shared code paths.
- Avoid hidden global mutable state.
