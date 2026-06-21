# C++ CLI Playbook

Use this playbook for high-performance native CLIs where startup time, binary portability, and low runtime overhead matter.

## Recommended Stack

- Parser: `CLI11` or `cxxopts`
- Build: CMake presets + release profile
- Packaging: static or mostly-static builds per target

## Implementation Checklist

1. Keep command parsing deterministic and strongly typed.
2. Separate parsing, command dispatch, and business logic into modules.
3. Return explicit non-zero exit codes for all failure categories.
4. Support `--help`, `--version`, shell completion generation, and `--json` machine output when relevant.
5. Add integration tests for command contracts and output stability.

## Pitfalls

- Heavy dynamic allocation in startup path
- Platform-specific path assumptions
- Mixed stdout/stderr semantics that break shell pipelines
