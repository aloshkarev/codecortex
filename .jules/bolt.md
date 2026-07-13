## 2024-06-13 - Optimize hot path entry insertions
**Learning:** Using `entry(key.clone()).or_insert(...)` in high-throughput data processing paths like TF-IDF term frequency calculation and Reciprocal Rank Fusion (RRF) causes unnecessary heap allocations because the key is cloned even when it already exists in the `HashMap`. This leads to poor performance.
**Action:** When updating counts or scores in a loop (especially for strings), use the `get_mut` method first, and only fall back to `insert(key.clone(), ...)` if the entry is missing. This prevents cloning the key for existing entries.
