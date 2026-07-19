## 2024-07-20 - Avoid `.clone()` in `entry()` on hot paths
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` on hot paths (like TF-IDF term frequency counters) causes unnecessary memory allocation on every iteration, even when the key already exists.
**Action:** Use `if let Some(count) = map.get_mut(key)` with a fallback to `insert(key.clone(), ...)` instead to significantly improve performance. Note that for keys from a `HashSet<&String>`, `.get_mut(term.as_str())` is required to avoid type mismatch errors.
