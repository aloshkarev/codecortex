## 2024-06-14 - Avoid Hashmap Entry Allocations in Hot Paths
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` on hot loops (like processing TF-IDF terms) causes unnecessary heap allocations for `String` cloning on every iteration, even if the key exists.
**Action:** Use a lookup-then-insert pattern: `if let Some(count) = map.get_mut(key.as_str()) { *count += 1.0; } else { map.insert(key.clone(), 1.0); }` to avoid the allocation when the key already exists.
