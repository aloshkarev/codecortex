# Rust Guidelines

## Architecture and Style Defaults

- Model invariants with enums/newtypes instead of boolean flags.
- Prefer borrowing over cloning on hot paths.
- Keep APIs narrow with `pub(crate)` where possible.

## Testing and Verification

- Run `cargo fmt`, `cargo clippy --all-targets --all-features`, and relevant tests.
- Add regression tests for bug fixes and edge conditions.

## Performance and Safety

- Avoid `unsafe` unless there is a measured requirement and documented invariants.
- Prefer explicit async boundaries and bounded concurrency.
- Use profiling before optimization claims.

## Anti-Patterns

- Do not rely on `unwrap()` in production paths.
- Do not use `Arc<Mutex<T>>` as a default ownership workaround.
