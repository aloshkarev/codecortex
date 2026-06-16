## 2026-06-16 - Optimize HashMap Insertions
**Learning:** In Rust, using `HashMap::entry(key.clone()).or_insert(...)` on hot paths (like TF-IDF term frequency counters) causes unnecessary memory allocation on every iteration because the key is cloned before the check.
**Action:** Use `if let Some(count) = map.get_mut(key)` with a fallback to `insert(key.clone(), ...)` instead. When querying a `HashMap<String, V>` using a borrowed key from a `HashSet<&String>`, use `.get_mut(term.as_str())` to avoid type mismatch errors.
