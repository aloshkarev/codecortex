## 2024-05-18 - HashMap entry clone in loops
**Learning:** `HashMap::entry(key.clone()).or_insert(...)` eagerly allocates a `String` on the heap on every iteration, even when the entry already exists. This can cause significant overhead in tight loops (like TF-IDF computations).
**Action:** Use a combination of `if let Some(...) = map.get_mut(key)` followed by an `.insert()` with `.clone()` only in the `else` branch for hot paths.
