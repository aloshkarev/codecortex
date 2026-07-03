## 2024-05-24 - HashMap::entry overhead on hot paths
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` on hot paths (like TF-IDF term frequency counters) causes unnecessary memory allocation on every iteration, leading to significant performance overhead.
**Action:** Replace `entry().or_insert()` with a `get_mut()` check followed by `insert()` to avoid unnecessary cloning. Note that when querying a `HashMap<String, V>` using a borrowed key from a `HashSet<&String>`, use `.get_mut(term.as_str())` to avoid type mismatch errors.
