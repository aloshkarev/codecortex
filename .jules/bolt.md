## 2026-06-18 - Optimize HashMap access in TF-IDF hot paths to reduce allocations
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` causes unnecessary allocations and slows down hot paths, especially in loops.
**Action:** Use `get_mut` with a fallback to `insert` instead of `entry().or_insert()` when the key needs to be cloned.
