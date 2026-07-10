
## 2024-05-18 - HashMap::entry().or_insert() on Hot Paths
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` inside tight loops (like in TF-IDF or BM25 term frequency counting) causes an unnecessary memory allocation and string cloning on every single iteration, even if the key already exists in the map. This creates a significant performance bottleneck in scoring and indexing operations due to the overhead of heap allocations for the cloned strings.
**Action:** When updating counts in a HashMap on a hot path, avoid `entry().or_insert()`. Instead, use `if let Some(count) = map.get_mut(key.as_str()) { *count += ... } else { map.insert(key.clone(), ...); }` to only allocate and clone when inserting a new key.
