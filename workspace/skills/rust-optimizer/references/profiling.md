# Rust Profiling

Use tools by problem type:

- CPU hotspots: `cargo flamegraph`
- microbenchmarks: `cargo criterion`
- assembly validation: `cargo asm`
- memory behavior: `heaptrack`/`valgrind` equivalents as available

Always keep benchmark input stable across comparisons.
