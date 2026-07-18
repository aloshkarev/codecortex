# cortex-a2a (v1.1)

`cortex-a2a` implements the CodeCortex Agent-to-Agent (A2A) orchestration layer: in-process role runners, task store, event bus, cooperation artifacts, and JSON wire types aligned with A2A v1.0.

## Main components

| Module | Responsibility |
| --- | --- |
| `hub` | `A2aHub` — spawn workflows, task lifecycle, bounded event log |
| `runtime::runners` | Built-in roles: gateway, patch planner, analyzer, validator, indexer, PR reviewer |
| `services` | `A2aServices` trait + `NullA2aServices` for tests/stdio-only hubs |
| `cooperation` | Typed task artifacts (intelligence packs, delegations, workflow results) |
| `wire` / `spec_codec` | A2A JSON + protobuf round-trip |
| `task_store` | In-memory and optional Sled-backed persistence |

## Workflows

- `consensus_review` — patch planner ↔ analyzer negotiation (deadlock demo via `demo_fixture`)
- `patch_plan` — capsule-driven edit planning
- `impact_review` — graph-backed blast-radius review
- `pr_review` — delta + impact PR review

## Services wiring

- **Tests / stdio-only:** `NullA2aServices` (stub impact, `unknown` freshness)
- **Production MCP:** `cortex-mcp::McpA2aServices` (graph-backed intelligence)

Runners detect degraded mode via `is_impact_stub` and keep deadlock-demo heuristics only when graph analysis is unavailable.

## Freshness gating

When `[a2a].require_fresh_index = true`, patch planner, analyzer, validator, and PR reviewer reject only **stale** or **partial** index labels. `unknown` (NullA2aServices or graph unavailable) is treated as a warning, not a hard block.

## Hub event log

`A2aHub` keeps an in-memory ring of the last 10,000 envelopes (`MAX_HUB_EVENTS`); older events are evicted for task history and SSE subscribe.

## Example

```rust
use cortex_a2a::{A2aHub, SpawnSessionRequest};
use cortex_core::A2aConfig;

let hub = A2aHub::new(A2aConfig::default());
let resp = hub
    .spawn_session(SpawnSessionRequest::with_scope(
        "plan auth fix",
        "patch_plan",
        vec!["src/auth.rs".to_string()],
        6000,
    ))
    .expect("spawn");
println!("task_id={}", resp.task_id);
```

## Tests

```bash
cargo test -p cortex-a2a
cargo test -p cortex-cli --test a2a_consensus_deadlock
```
