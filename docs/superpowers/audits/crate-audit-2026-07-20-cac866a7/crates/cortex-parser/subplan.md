# Subplan — cortex-parser (Wave 1)

**Crate:** `crates/cortex-parser`  
**Audit run:** `crate-audit-2026-07-20-cac866a7`  
**Model:** grok-4.5  
**Severity gate:** fix Critical + Important only; Minors → memory advice

## Mission

Audit multi-language Tree-sitter parsing leaf: registry, parse pool, language extractors, signature extraction. Verify kind/ID contracts against `cortex-core`, run tests (package is path-dep of workspace members), fix high-severity defects, actualize README + create AGENTS.md, append A2A memory.

## Checklist

- [x] Baseline tests: `cargo test -p cortex-parser -- --test-threads=1` (or `--manifest-path crates/cortex-parser/Cargo.toml`)
- [x] Deep-read `lib.rs`, `parser_impl.rs`, `registry.rs`, `parse_pool.rs`, `languages/common.rs`, language modules
- [x] Map public API + feature flags (`full` / `lang-*`)
- [x] Write `findings.md` with severity + file:line evidence
- [x] Fix Critical + Important in workspace main tree
- [x] Re-run tests after fixes
- [x] Write `fixes.md`
- [x] Actualize `crates/cortex-parser/README.md`
- [x] Create `crates/cortex-parser/AGENTS.md`
- [x] Append cortex-parser section to audit `memory.md`
- [x] Write `review.md` (zero open Important)

## Exit criteria

1. All Critical/Important findings Status: addressed.
2. Tests pass.
3. README reflects languages, ID contract, features, test command.
4. AGENTS.md present.
5. memory.md updated.
6. review.md closes every Important finding.

## Public API map

| Area | Key exports |
| --- | --- |
| Registry | `ParserRegistry::new`, `parser_for_path` |
| Trait | `Parser::parse` → `ParseResult` |
| Result | `ParseResult { nodes, edges, imports, calls }` |
| Signature | `SignatureExtractor`, `Signature`, `Parameter`, `Visibility`, `SelfType` |
| Languages | feature-gated tree-sitter extractors via `languages` |

## Test baseline (pre-fix)

- Lib: 77 passed → post-fix 79
- Integration `sample_project_rust`: 5 passed
- Doc-tests: 1 compile ok
