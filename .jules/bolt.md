
## 2024-05-18 - HashMap Clone Avoidance in Hot Loops
**Learning:** Using `entry(key.clone()).or_insert(...)` inside a loop iterating over terms forces a memory allocation for every key, even if it already exists in the `HashMap`. This is a significant bottleneck in term frequency and document frequency computations.
**Action:** Use `get_mut` followed by an `insert` block (e.g., `if let Some(count) = map.get_mut(key) { *count += 1; } else { map.insert(key.clone(), 1); }`) to avoid allocating a new String unless a new entry is actually created. Also remember that when iterating over a `HashSet<&String>`, you must use `.get_mut(term.as_str())` to match string slice types and avoid mismatches.
