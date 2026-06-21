# C++ Guidelines

## Architecture and Style Defaults

- Prefer RAII and ownership clarity (`unique_ptr` default, shared ownership only when required).
- Keep headers lean; prefer forward declarations over include sprawl.
- Use modern C++ features (ranges, constexpr, concepts) when they improve clarity/safety.

## Testing and Verification

- Compile with strong warnings (`-Wall -Wextra -Wpedantic`) and treat serious warnings as blockers.
- Add tests for boundary behavior and lifetime-sensitive paths.

## Performance and Safety

- Profile first, then optimize hotspots.
- Use ASan/UBSan/TSan in debug pipelines for risky changes.
- Isolate UB-prone operations behind tested abstractions.

## Anti-Patterns

- Avoid raw `new`/`delete` in business logic.
- Avoid broad `using namespace` in headers.
