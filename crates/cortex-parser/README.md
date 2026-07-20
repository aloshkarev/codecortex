# cortex-parser

Multi-language source parsing for CodeCortex via Tree-sitter. Emits `cortex_core::CodeNode` / `CodeEdge` graphs used by the indexer and analyzer.

> **Workspace note:** Not listed in root `[workspace].members` (historical “extracted” comment), but lives at `crates/cortex-parser` and is a path dependency of indexer/MCP/benches. Prefer `cargo test -p cortex-parser` from the repo root (resolves via the package graph) or `--manifest-path crates/cortex-parser/Cargo.toml`.

## Supported languages

| Language | Extensions | Feature |
|----------|------------|---------|
| Rust | `.rs` | `lang-rust` |
| C | `.c`, `.h` | `lang-c` |
| C++ | `.cpp`, `.hpp`, `.cc`, `.cxx` | `lang-cpp` |
| Python | `.py` | `lang-python` |
| Go | `.go` | `lang-go` |
| TypeScript | `.ts`, `.tsx` | `lang-typescript` |
| JavaScript | `.js`, `.jsx`, `.mjs`, `.cjs` | `lang-javascript` |
| Java | `.java` | `lang-java` |
| PHP | `.php` | `lang-php` |
| Ruby | `.rb` | `lang-ruby` |
| Kotlin | `.kt`, `.kts` | `lang-kotlin` |
| Swift | `.swift` | `lang-swift` |
| JSON | `.json` | `lang-json` |
| Shell | `.sh`, `.bash` | `lang-shell` |

Default feature `full` enables all of the above.

## What is extracted

Depending on grammar coverage: functions/methods, classes/structs/traits/interfaces/enums, modules, constants, macros, parameters, variables, plus edges:

- `CONTAINS`, `CALLS`, `IMPORTS`, `INHERITS` / `IMPLEMENTS`
- Navigation: `MEMBER_OF`, `TYPE_REFERENCE`, `FIELD_ACCESS`, `HAS_PARAMETER`

Entities carry `qualified_name` and (for functions) `cyclomatic_complexity` in properties. Source snippets are truncated at 4096 UTF-8 bytes.

## ID contract (kind casing)

Entity IDs use **`EntityKind::cypher_label()` PascalCase** prefixes via `entity_id`:

```text
Function:src/main.rs:main:1
Struct:src/point.rs:Point:3
Variable:src/main.rs:answer:5
file:src/main.rs
module:std::collections
call_target:helper   # unresolved cross-file callee placeholder
```

Do **not** invent lowercase short prefixes (`function:`, `var:`) for entity nodes — they will not join graph MERGEs after re-index.

Serde of `EntityKind` remains `SCREAMING_SNAKE_CASE` (`"FUNCTION"`); cypher labels stay PascalCase (`Function`).

## Example

```rust
use cortex_parser::ParserRegistry;
use std::path::Path;

let registry = ParserRegistry::new();
let path = Path::new("src/main.rs");
let parser = registry.parser_for_path(path)?;
let result = parser.parse("fn main() {}", path)?;
```

## Features (smaller builds)

```toml
cortex-parser = { path = "../cortex-parser", default-features = false, features = ["lang-rust", "lang-python"] }
```

## Tests

```bash
cargo test -p cortex-parser -- --test-threads=1
# equivalent:
cargo test --manifest-path crates/cortex-parser/Cargo.toml -- --test-threads=1
```

Integration fixture: `tests/sample_project_rust.rs`.
