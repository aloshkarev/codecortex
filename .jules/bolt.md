
## 2025-02-12 - Avoid Eager String Allocations in Hot Paths
**Learning:** `HashMap::entry(key.clone()).or_insert(...)` is an anti-pattern in hot loops (like TF-IDF token scoring) because it forces a String allocation on *every* single iteration, even if the key already exists in the map.
**Action:** Replace it with `if let Some(val) = map.get_mut(key.as_str()) { ... } else { map.insert(key.clone(), ...); }` to avoid the allocation when the entry is already present.
