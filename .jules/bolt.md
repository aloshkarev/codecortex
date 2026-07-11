
## 2024-07-11 - [Optimize HashMap insertions with get_mut instead of entry().or_insert()]
**Learning:** Using `map.entry(key.clone()).or_insert(...)` requires cloning the key even if it already exists in the map, causing unnecessary memory allocation and performance degradation, especially in hot loops like TF-IDF term frequency calculation.
**Action:** When updating a value in a `HashMap`, always prefer using `if let Some(val) = map.get_mut(&key)` for the fast path, and fallback to `map.insert(key.clone(), ...)` if the key doesn't exist. This avoids the unconditional clone overhead. Note: When querying a `HashMap<String, V>` using a borrowed key from a `HashSet<&String>`, use `.get_mut(term.as_str())` to avoid type mismatch errors.
