## 2024-07-09 - [Optimize HashMap Insertion in Hot Paths]
**Learning:** In Rust, using `HashMap::entry(key.clone()).or_insert(...)` on hot paths (like TF-IDF term frequency counters) causes unnecessary memory allocation on every iteration because `clone()` is always evaluated, even if the key exists.
**Action:** Use `if let Some(count) = map.get_mut(key)` to mutate existing entries without allocation, falling back to `insert(key.clone(), ...)` only when the entry doesn't exist.
