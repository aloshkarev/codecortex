
## 2024-06-19 - Avoid unconditional string cloning with HashMap entry API on hot paths
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` inside a hot loop is a classic performance bottleneck in Rust because `entry` unconditionally consumes the key, forcing a heap allocation for every single iteration even if the key exists.
**Action:** Always rewrite such loops to first check for existence using `if let Some(count) = map.get_mut(key)` and fallback to `map.insert(key.clone(), ...)` to avoid thousands of unnecessary string allocations.
