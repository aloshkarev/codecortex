## 2024-05-24 - Unconditional Clones in HashMap `entry().or_insert()`
**Learning:** Using `*map.entry(key.clone()).or_insert(0) += 1` inside hot loops causes massive unnecessary heap allocations on every iteration, even when the key already exists.
**Action:** Always prefer a two-step `get_mut` check and fallback `insert` (`if let Some(count) = map.get_mut(key) { ... } else { map.insert(key.clone(), ...) }`) for hot path counting and frequency calculations, especially with String keys.
