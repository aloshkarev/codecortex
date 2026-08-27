# Language matrix: Rust / C / C++ (full support track)

Re-index after upgrading: `cortex index <repo> --force`.

C/C++ multi-file quality is best with `compile_commands.json` (CMake `CMAKE_EXPORT_COMPILE_COMMANDS=ON`).

## Parse

| Capability | Rust | C | C++ |
| --- | --- | --- | --- |
| Functions / prototypes | ✓ | ✓ (incl. `*`/`**` return, header decls) | ✓ |
| Methods | impl + trait | — | in-class, header decls, out-of-line |
| Fields + HasField | ✓ | ✓ (ptr/array/fn-ptr, anonymous `typedef struct`) | ✓ |
| Params | ✓ | ✓ (`*`, `**`, `argv[]`, fn-ptr) | ✓ |
| Macros | macro_rules! | #define | #define |
| Inherit / Implements | trait impl | — | class + struct bases |
| `#[test]` → is_test | ✓ | path/name heuristics (`*_test.c`, `check_`, Unity, cmocka) | GTest name/path heuristics |
| parent_type (cross-TU) | methods | — | out-of-line methods |
| `is_static` / internal linkage | — | ✓ stamped + resolve same-file only | partial |
| Templates (basic) | generics props (sign.) | — | template class/fn entities |

Bare `impl Type` is **not** a Module entity (re-index old graphs).

## Index

| Capability | Status |
| --- | --- |
| Include → File resolve | `#include "x.h"` via file dir, `-I`, basename unique match |
| Transitive include neighborhood | Bounded depth-4 closure for CALL resolve (non-static) |
| Rust mod / use resolve | `mod foo`; `crate::` / `super::` / multi-segment `use` → file when on-disk |
| Cross-TU MemberOf | Methods with `parent_type` linked to Struct/Trait/Enum/Class across files |
| Dual-end IMPLEMENTS | Remote `impl Trait for Type` CallTargets rewritten onto unique types |
| UFCS / `self` CALL qualifier | `Type::method` + `self.method` → `callee_qualifier` for resolve ladder |
| Nested C++ out-of-line | `ns::Class::m` / `a::b::Class::m` → Method + `parent_type=Class` |
| Prototype canonical_id | Header→unique def; **multi-def refuse**; never cross-file statics |
| Macro CALL resolve | Unique `#define` / `macro_rules!` names resolve like functions |
| Static CALL resolve | Same-file + included **headers** only (`static inline`); never sibling `.c` |
| Stable File ids | Parser absolute `file:` ends rewritten to root-relative shells |
| Signatures / visibility | Stamped on Function/Method from snippets at index time |
| compile_commands | Defines + include paths on File nodes; ifdef strip |

## Analyze

| API | Function \| Method |
| --- | --- |
| dead_code, complexity | ✓ |
| entry_points / unused_imports | library-only heuristics (no CLI/MCP) |
| find_tests / find_tests_for | ✓ (+ is_test, GTest prefixes, `*_test.cc`) |
| overrides, call_chain | ✓ |
| find_in_module, find_similar, analyze_module | ✓ |
| module CALLS fallback | ✓ |

## Graph quality notes (post bulk-prop + resolve upgrades)

| Improvement | Effect |
| --- | --- |
| Top-level `is_test` / `parent_type` / `signature` on **slim** bulk upsert | Cypher `WHERE f.is_test = 'true'` works without full source bulk |
| `is_prototype` / `is_definition` | Call resolve prefers definitions over header prototypes |
| `callee_qualifier` on CALLS | `Class::method` can resolve via `parent_type` |
| Stable `file:` ids (root-relative) | Include/mod IMPORTS match File nodes |
| Safe MemberOf | Ambiguous class names → no edge (never wrong parent) |
| Include/dir neighborhood resolve | Unique callee among `#include` targets or same dir |
| Prototype `canonical_id` | Header decl → impl definition (per-file + **global re-upsert**) |
| Resolve uses `canonical_id` | CALLS land on definition id, not header prototype |
| C++ free `ns::fn` | Demoted to Function when not a known Class method |
| `edges_applied` KPI | IndexReport tracks applied vs attempted; warn if ratio &lt; 0.99 |

**Re-index required** after upgrade: `cortex index <repo> --force`.

## C++17 / C clang track (trust=high)

When **libclang** is available and the repo has **`compile_commands.json`**, the indexer uses
`cortex-clang` instead of tree-sitter for C/C++ TUs listed in compile_commands.

| Capability | clang path | tree-sitter fallback |
| --- | --- | --- |
| Classes / methods / MemberOf / Inherits | ✓ (sema) | ✓ (AST patterns) |
| **CALLS** (CallExpr walk) | ✓ free + member names | ✓ tree-sitter call query |
| **`is_static` / internal linkage** | ✓ Linkage::Internal | ✓ storage_class + snippet |
| Main-file only functions | ✓ skips included decls | N/A (file-scoped parse) |
| **OVERRIDES** (virtual chain) | ✓ `clang_getOverriddenCursors` | name heuristic only |
| **CONTROL_FLOW** + BasicBlock | ✓ AST-CFG | — |
| `is_virtual` / pure / parent_type / clang_usr | ✓ | partial |
| Full preprocess / templates | ✓ (clang) | partial ifdef strip |
| No compile_commands | — | ✓ default |

```bash
# CMake
cmake -DCMAKE_EXPORT_COMPILE_COMMANDS=ON …
export LIBCLANG_PATH=/usr/lib64   # or llvm lib dir
cortex index <repo> --force
```

Feature: `cortex-indexer` default enables `clang-cpp`. Soft-fail → tree-sitter on clang errors.

**C++17 in scope.** C++20 modules/concepts/coroutines: later.

## Known limits

- Without compile_commands + libclang: tree-sitter path (no perfect OVERRIDES)
- CFG is AST-level (if/loops/seq), not full clang static-analyzer CFG
- Common bare names without qualifier stay CallTarget by design on name resolve
- Analyzer call_chain may still use name paths when OVERRIDES/CALLS incomplete
- **C tree-sitter residual**: no full macro expansion; complex `#if` may keep both arms;
  headers without compile_commands miss per-file `-D` strip; K&R defs out of scope;
  cast-wrapped / subscripted ops-table calls may stay name-only CallTargets
- **C static stamp**: robust for common `static` / `static inline` / pointer-return forms;
  exotic attribute order may need reindex after parser upgrades

## Recent quality upgrades

- Schema: `OVERRIDES`, `CONTROL_FLOW`, `BasicBlock`
- `cortex-clang` hybrid frontend + indexer wiring
- Analyzer `overrides` prefers OVERRIDES* then same-name fallback
- Tree-sitter C++ pointer/ref/out-of-line quality retained as fallback

### C graph quality (meter B)

- **prototype_link**: multi-def refuse; no cross-file `canonical_id` for `is_static`
- **Same-file CALLS**: prefer unique `is_definition` when proto+def coexist
- **`is_static` stamp** (tree-sitter + clang) + bulk props; resolve: same-file + **included header** `static inline` only
- **No same-dir external CALL invent**: sibling `.c` bare names without include stay unresolved
- **clang C path**: CallExpr → CALLS; main-file filter; process-wide Clang mutex
- **Root-relative** C/C++ entity paths/ids at index (tree-sitter ↔ clang `canonical_id` align)
- **Include → File** + transitive neighborhood (depth 4) for *external* linkage callees
- **Fields/params**: fn-ptr, array, array-of-ptr (`argv[]`), anonymous typedef structs
- **Calls**: `(*cb)()`, field, parenthesized `(ops->run)(…)`, cast-type best-effort
- **`is_test`** stamped for `*_test.c` / `test_*` names at parse
- Analyzer: `wmain`/`WinMain`/`DllMain`/`app_main` entry points; Unity / cmocka / check_
- Integration: `cargo test -p cortex-indexer --test c_multifile_graph`
- Clang unit: `cargo test -p cortex-clang --lib`

### Rust graph quality (meter B)

- **prototype_link gated**: never invents `canonical_id` for peer free `fn`s in different `.rs` files
- **`mod foo;` → File IMPORTS** child module file (call neighborhood)
- **Grouped `use`**: `crate::path::{Leaf}` reconstructed for resolve
- **Remote Implements**: dual-end rewrite onto unique Struct/Trait (`implements_resolve` + graph Cypher)
- **Cross-TU MemberOf** includes Trait/Enum (not only Class/Struct)
- **UFCS / self CALLS**: `callee_qualifier` enables parent_type resolve ladder
- Analyzer **find_importers** matches File→File IMPORTS; **find_tests_for** prefers CALLS from tests
- Integration: `cargo test -p cortex-indexer --test rust_multifile_graph`

## Tests

```bash
cargo test -p cortex-parser --lib languages::c
cargo test -p cortex-parser --lib languages::
cargo test -p cortex-indexer --test c_multifile_graph
cargo test -p cortex-indexer --lib prototype_link
cargo test -p cortex-indexer --lib include_resolve
cargo test -p cortex-indexer --lib mod_resolve
cargo test -p cortex-indexer --lib member_of
cargo test -p cortex-analyzer --lib test_symbols
cargo test -p cortex-analyzer --lib
```
