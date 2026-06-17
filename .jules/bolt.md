## 2026-06-17 - HashMap::entry overhead on hot paths
**Learning:** In Rust, using `HashMap::entry(key.clone()).or_insert(...)` on hot paths (like TF-IDF term frequency counters) causes unnecessary memory allocation on every iteration because of the unconditional `clone()`. `get_mut` with fallback to `insert` is faster.
**Action:** When updating frequencies/counters on a hot loop in Rust, use `if let Some(count) = map.get_mut(key)` instead of the `entry` API if the key requires allocation (like `String::clone`).
