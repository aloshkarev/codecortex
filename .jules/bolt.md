## 2024-07-02 - Discovered memory optimization
## 2026-07-02 - Avoiding HashMap::entry allocations on hot paths
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` on hot paths (like TF-IDF term frequency loops) causes unnecessary string cloning and memory allocation on every iteration, even when the key already exists.
**Action:** Instead, use `if let Some(val) = map.get_mut(key) { ... }` with a fallback to `map.insert(key.clone(), ...)` to completely avoid cloning keys when updating existing entries, significantly reducing allocation overhead.
