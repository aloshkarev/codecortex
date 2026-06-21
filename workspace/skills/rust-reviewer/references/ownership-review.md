# Ownership Review Checklist

- Are ownership transfers explicit and necessary?
- Can expensive clones be replaced by borrowing?
- Are mutable borrows scoped tightly to avoid conflicts?
- Are interior mutability choices (`RefCell`, `Mutex`, `RwLock`) justified?
- Do lifetimes encode intent rather than accidental coupling?
