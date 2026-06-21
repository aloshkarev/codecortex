# Async Optimization

- Eliminate blocking calls inside async paths.
- Minimize lock scope and contention (`Mutex`/`RwLock`).
- Prefer message passing/channels for high-contention shared state.
- Bound concurrency to prevent scheduler starvation.
