# Allocation Control

- Prefer borrowing over cloning for read paths.
- Use `with_capacity`/`reserve` for predictable growth.
- Avoid unnecessary `String` creation; use `&str`/`Cow` where suitable.
- Replace repeated heap allocations with reusable buffers when safe.
