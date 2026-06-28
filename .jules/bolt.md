## 2024-06-28 - Avoid unnecessary cloning in HashMap entries
**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` inside hot loops causes unnecessary heap allocations for `String` keys, as it clones the key on every iteration regardless of whether it exists.
**Action:** Replace this pattern with a `get_mut()` check followed by `insert()` to only clone the key when it's genuinely new. Use `key.as_str()` for the `get_mut` lookup if needed.
