## 2024-07-16 - Entry clone optimization
**Learning:** Found HashMap::entry(key.clone()).or_insert(...) used in hot paths. This allocates a new String for every iteration, even when the key already exists!
**Action:** Use if let Some(count) = map.get_mut(key) { ... } else { map.insert(key.clone(), ...); } instead on hot paths.
