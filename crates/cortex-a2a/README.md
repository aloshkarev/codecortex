# cortex-a2a (v1.1)

CodeCortex Agent-to-Agent (A2A) orchestration: in-process role runners, task store, event bus, cooperation artifacts, and JSON wire types aligned with A2A v1.0.

## Main components

| Module | Responsibility |
| --- | --- |
| `hub` | `A2aHub` — spawn workflows, task lifecycle, bounded event log |
| `runtime::runners` | Built-in roles: gateway, patch planner, analyzer, validator, indexer, PR reviewer |
| `runtime::gateway` | In-process vs external HTTP dispatch (`dispatch_sync` waits for replies) |
| `runtime::external` | External `message:send` + task poll helpers (`a2a_*_url`) |
| `services` | `A2aServices` trait + `NullA2aServices` for tests/stdio-only hubs |
| `cooperation` | Typed artifacts; **`primary_workflow_artifact`** host helper |
| `wire` / `spec_codec` | A2A JSON + protobuf round-trip |
| `bus` | Per-role inboxes + broadcast firehose |
| `task_store` | In-memory and optional Sled-backed persistence |

## Workflows

- `consensus_review` — patch planner ↔ analyzer negotiation
- `patch_plan` — capsule-driven edit planning
- `impact_review` — graph-backed blast-radius review
- `pr_review` — delta + impact PR review

## Services wiring

- **Tests / stdio-only:** `NullA2aServices` (stub impact, `unknown` freshness)
- **Production MCP:** `cortex-mcp::McpA2aServices` (graph-backed intelligence)

Runners detect degraded mode via `is_impact_stub` and keep deadlock-demo heuristics only when graph analysis is unavailable.

## Freshness gating

When `[a2a].require_fresh_index = true`, patch planner, analyzer, validator, and PR reviewer reject only **stale** or **partial** index labels. `unknown` (NullA2aServices or graph unavailable) is a warning, not a hard block.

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

## Host contract: reading workflow results

Spawn-time artifacts include a **`planning`** blob that also has a `workflow` field. Hosts must **not** take the first artifact with `workflow`.

Use the library helper:

```rust
use cortex_a2a::primary_workflow_artifact;

let task = hub.get_task_wire(&task_id)?;
let result = primary_workflow_artifact(&task.artifacts)
    .expect("terminal workflow_result");
// result["status"] == "completed" | "approved" | ...
// result["workflow"] == "patch_plan" | "impact_review" | ...
```

Selection order: `artifactKind == workflow_result` → consensus `patch` → terminal `status` → last non-planning artifact. Kinds skipped: `planning`, `intelligence_pack`, `tool_delegation`, `capsule_ref`.

Poll with `get_task` / SSE until `status.state` is `completed` or `failed`.

## Parallel dispatch

`WorkflowEngine::send_parallel` and hub `dispatch_parallel_and_record` run role handlers concurrently (JoinSet), gated by `[a2a].max_parallel_roles`.

## Bus delivery

Role inboxes: `try_send` then await when full (backpressure). Closed inboxes increment `A2aBus::inbox_drop_count()` and log a warning — full channels do **not** drop.

## External roles

- Configure `roles.<name>.mode = "external"` and `agent_card_url`.
- HTTP origin is stripped from the agent-card URL; API path uses `[a2a.server].base_path` (default `/a2a/v1`).
- Prefer **`dispatch_sync`** so replies are polled via `tasks/{id}`. Async `dispatch` only POSTs `message:send`.

## Tests

```bash
cargo test -p cortex-a2a -- --test-threads=1
cargo test -p cortex-cli --test a2a_consensus_deadlock -- --test-threads=1
cargo test -p cortex-cli --test a2a_workflows_e2e -- --test-threads=1
```

Graph-backed (optional):

```bash
CORTEX_TEST_GRAPH=1 cargo test -p cortex-cli --test a2a_workflows_e2e \
  impact_review_returns_graph_backed -- --ignored --nocapture
```
