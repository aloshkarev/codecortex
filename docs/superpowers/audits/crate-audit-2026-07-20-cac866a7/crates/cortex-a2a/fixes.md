# Fixes — cortex-a2a

Audit: `crate-audit-2026-07-20-cac866a7`  
Post-fix tests: **pass**  
- `cargo test -p cortex-a2a -- --test-threads=1` (18 unit + integrations)  
- `cargo test -p cortex-cli --test a2a_workflows_e2e` (3 pass, 1 ignored)

## Summary

| Severity | Finding | Action |
| --- | --- | --- |
| Important | External URL base_path mismatch | Shared URL helpers; both paths use config |
| Minor | Bus drop counter comment | Clarified closed-only |
| Verified | primary_workflow_artifact | No change |

---

### 1. External A2A URL helpers

**Files:** `runtime/external.rs`, `runtime/gateway.rs`, `runtime/mod.rs`

- `normalize_a2a_base_path`, `a2a_message_send_url`, `a2a_task_url`
- `send_and_collect_replies(..., a2a_base_path)`
- `dispatch_sync` External and `dispatch_external` share helpers + `config.server.base_path`
- Unit test for custom base path
