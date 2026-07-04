## 2025-02-18 - Avoid HashMap::entry().or_insert() on Hot Paths

**Learning:** `HashMap::entry().or_insert()` causes an allocation every time because the key is `.clone()`d even if the entry exists. In hot paths (like TF-IDF scoring and indexing), this creates massive GC and CPU overhead.
**Action:** Replace `*map.entry(key.clone()).or_insert(0) += 1` with `if let Some(count) = map.get_mut(key) { *count += 1; } else { map.insert(key.clone(), 1); }`
