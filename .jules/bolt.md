## 2024-05-24 - Optimize HashMap access avoiding unnecessary String clone

**Learning:** When using `HashMap::entry(key.clone()).or_insert(...)` on hot paths like Term Frequency-Inverse Document Frequency loops, it causes unnecessary memory allocations and copying for every iteration when the key already exists. This overhead can be particularly damaging to performance within frequently accessed scoring and indexing loops.

**Action:** Prefer utilizing `if let Some(val) = map.get_mut(key)` with a fallback to `map.insert(key.clone(), new_val)` to safely update values while minimizing overhead and improving execution speed.
