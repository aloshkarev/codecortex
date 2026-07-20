# Self-review — cortex-core

Audit: `crate-audit-2026-07-20-cac866a7`  
Reviewer role: Wave 0 crate auditor (same agent)

## Important findings — closure

| ID | Finding | Status | Response |
| --- | --- | --- | --- |
| I1 | `include_hidden` inverted vs `WalkBuilder::hidden` | **addressed** | Polarity fixed to `hidden(!include_hidden)`; regression tests for `.secret/` and `.env` both false/true modes. |
| I2 | `CortexConfig::load` overwrote TOML indexer knobs | **addressed** | Profile apply retained; explicit TOML keys re-overlay via `overlay_explicit_indexing_fields`; `from_toml_str` + unit tests. |
| I3 | `insight_id` used unstable `DefaultHasher` | **addressed** | FNV-1a 64 with domain separators; stability test. Note: pre-existing ids may not match (same class of break as rustc hasher churn). |

**Open Important count: 0**

## Critical

None found.

## Minors (not fixed — gate)

| Finding | Disposition |
| --- | --- |
| Memgraph wording in `model.rs` docs | memory advice |
| Path filter `validate()` optional | AGENTS invariant + memory advice |
| Incomplete A2A root re-exports | memory advice |
| HOME-only paths | memory advice |
| Cyclomatic `else if` double-count | memory advice (heuristic by design) |

## Verification

```text
cargo test -p cortex-core -- --test-threads=1
# 166 unit + 9 integration (+1 ignored) + 5 doctest — all ok
```

## Docs delivered

- `crates/cortex-core/README.md` actualized
- `crates/cortex-core/AGENTS.md` created
- Audit artifacts under `docs/superpowers/audits/crate-audit-2026-07-20-cac866a7/crates/cortex-core/`
