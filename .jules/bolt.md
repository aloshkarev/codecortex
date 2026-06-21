
## 2024-06-21 - [HashMap Optimization Avoids Allocations]
**Learning:** `HashMap::entry(key.clone()).or_insert(...)` on hot paths causes unnecessary memory allocation on every iteration because `clone()` executes before the method call regardless of whether the key exists.
**Action:** Use `if let Some(val) = map.get_mut(key)` with a fallback to `insert(key.clone(), ...)` instead. This speeds up hot loops processing tokenized documents by avoiding allocations for frequently occurring terms.
