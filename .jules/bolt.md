## 2024-07-18 - [Rust Map Entry Allocation Anti-Pattern]
**Learning:** Using `*map.entry(key.clone()).or_insert(0) += 1` in hot loops (like TF-IDF token counting) causes massive, unnecessary `String` allocations because `.clone()` is evaluated eagerly *before* checking if the entry exists.
**Action:** Always replace `.entry(key.clone()).or_insert(...)` with a two-step `if let Some(v) = map.get_mut(key) { ... } else { map.insert(key.clone(), ...) }` on performance-critical paths when the key requires an expensive clone/allocation.
