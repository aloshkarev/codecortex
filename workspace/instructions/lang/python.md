# Python Guidelines

## Architecture and Style Defaults

- Use type hints on public APIs and domain models.
- Isolate side effects from pure logic for testability.
- Prefer explicit data models (`dataclass`/pydantic models where applicable).

## Testing and Verification

- Run tests and type checks for touched modules.
- Add regression tests for bug fixes and parser/validation edges.

## Performance and Safety

- Use async for I/O-heavy paths and avoid blocking event loops.
- Validate untrusted inputs and fail fast with explicit errors.
- Keep dependencies minimal and pinned via lockfiles.

## Anti-Patterns

- Avoid mutable default arguments.
- Avoid bare `except` blocks.
