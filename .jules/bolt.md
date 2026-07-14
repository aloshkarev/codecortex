## 2024-07-14 - Optimize TF-IDF Map Iteration
**Learning:** Found unnecessary hash map lookups on a hot path in `cortex-mcp/src/tfidf.rs` using `.entry(term.clone()).or_insert(...)` when counting term frequencies. Since terms are frequently updated, `.get_mut(term)` with a fallback to `insert()` avoids allocating new strings for keys that already exist in the map, minimizing overhead significantly.
**Action:** Replace `.entry(k.clone()).or_insert(...)` with `.get_mut()` checks on frequent map update loops.
