## 2024-07-12 - Prevent unnecessary memory allocations in hot paths with HashMap::entry

**Learning:** Using `HashMap::entry(key.clone()).or_insert(...)` inside a hot path loop (like updating Term Frequency counts or building TF-IDF scores) causes significant unnecessary memory allocation because `key.clone()` is executed eagerly on every single iteration, even if the key already exists.
**Action:** When updating a `HashMap` in a hot loop with borrowed strings, check for existence using `.get_mut(key.as_str())` first. If it exists, update it. If not, only then call `map.insert(key.clone(), ...)`. This avoids copying the string unless a new entry is actually being added.
