# cortex-parser

`cortex-parser` provides multi-language parsing using Tree-sitter.

It extracts symbols and structure used by indexer and analyzer crates.

## Supported languages

- Rust
- Python
- Go
- TypeScript
- JavaScript
- C
- C++
- Java
- PHP
- Ruby
- Kotlin
- Swift
- JSON
- Shell

## What is extracted

Depending on language grammar, extraction includes functions, methods, classes/structs, interfaces/traits, enums, modules/namespaces, and related signature metadata.

## Recent updates

- Parsers now emit `qualified_name` for extracted entities to improve symbol disambiguation.
- Language handlers for Rust, Python, TypeScript, Go, and Java augment edges with:
  - `MEMBER_OF`
  - `TYPE_REFERENCE` (same-file types resolve directly; cross-file uses `call_target:` placeholders)
  - `FIELD_ACCESS` (same-file fields resolve directly; method-call sites are excluded)
- These edges feed `goto`, `usages`, `quick_info`, and structural diff features in analyzer/CLI/MCP.

## Example

```rust
use cortex_parser::ParserRegistry;
use std::path::Path;

let registry = ParserRegistry::new();
let path = Path::new("src/main.rs");
let parser = registry.parser_for_path(path)?;
let result = parser.parse("fn main() {}", path);
```

## Test

```bash
cargo test -p cortex-parser -- --test-threads=1
```

## Features

Default build includes all languages (`full`). For a smaller dependency graph, disable defaults and enable only what you need:

```toml
cortex-parser = { path = "../cortex-parser", default-features = false, features = ["lang-rust", "lang-python"] }
```

| Feature | Grammar |
|---------|---------|
| `lang-rust` | Rust |
| `lang-python` | Python |
| `lang-go` | Go |
| `lang-typescript` | TypeScript |
| `lang-javascript` | JavaScript |
| `lang-c` | C |
| `lang-cpp` | C++ |
| `lang-java` | Java |
| `lang-php` | PHP |
| `lang-ruby` | Ruby |
| `lang-kotlin` | Kotlin |
| `lang-swift` | Swift |
| `lang-json` | JSON |
| `lang-shell` | Shell (bash) |
| `full` | All of the above |
