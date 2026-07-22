## 2024-07-22 - [Optimized TF-IDF memory allocation and lookup]
**Learning:** In hot loops like `term_frequency` and `rrf_fuse` within `cortex-mcp/src/tfidf.rs`, using `HashMap::entry(key.clone()).or_insert(...)` incurs unnecessary allocation and cloning on every iteration, even when the key already exists.
**Action:** Replace `HashMap::entry().or_insert()` with `HashMap::get_mut()` to only clone the key when insertion is required.
