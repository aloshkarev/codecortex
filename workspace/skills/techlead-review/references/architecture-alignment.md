# Architecture Alignment

When evaluating changes as a Tech Lead, assess whether the code moves the architecture closer to or further from its long-term goals.

## Key Considerations

### 1. Boundaries and Coupling
- Does this change bleed domain knowledge across service or module boundaries?
- Are we introducing circular dependencies?
- Are interfaces kept narrow and purposeful (Interface Segregation)?

### 2. Abstractions and Indirection
- Is the new abstraction actually necessary, or does it introduce premature complexity?
- "Duplication is far cheaper than the wrong abstraction." If this PR introduces a new generic base class or interface, challenge it.
- Does the change hide critical control flow behind "magic" (e.g., implicit event listeners, heavy reflection, unsearchable metaprogramming)?

### 3. State Management
- Is state managed centrally and predictably?
- Does the change introduce new mutable shared state?
- Are side effects cleanly isolated from pure logic?

### 4. Third-Party Dependencies
- Are we bringing in a heavy dependency for a trivial feature?
- Is the dependency actively maintained and widely adopted?
- Are we wrapping the dependency or leaking its types throughout our domain layer?