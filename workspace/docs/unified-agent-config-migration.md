# Unified Agent Config Migration

## Target Model

- Profile-driven project metadata (`project_profile`) and memory bank policy (`memory_bank`) in `.ai-sync.toml`. CodeCortex `get_project_profile` populates it during autoconfig bootstrap (MCP/CLI) from index.
- Deterministic recommendation catalogs for MCP/skills/agents:
  - `mcp/index.json`
  - `skills/index.json`
  - `agents/index.json`
- Scoped planning categories in `sync-core` for precise CLI responsibility boundaries.
- MCP policy enforcement during render for required managed servers.
- Hybrid memory-bank generation: managed baseline + preserved local override section.

## File-Level Backlog and Rollout

### Phase 1: Schema and Resolver

- `crates/sync-core/src/config.rs`: add `ProjectProfileConfig`, `MemoryBankConfig`, `Language::{C,Typescript}`.
- `crates/sync-core/src/activation.rs`: explicit profile-default merge + project override merge, alias normalization, recommendation loading and application.
- `templates/ai-sync.project.toml`: add `project_profile` and `memory_bank`.
- `templates/profiles/*.toml`: add profile metadata defaults and memory-bank defaults.

### Phase 2: Rendering and Planning

- `crates/sync-core/src/render.rs`: add memory-bank rendering, MCP policy load/validation, configurable `managedBy`.
- `crates/sync-core/src/planner.rs`: add `PlanScope` and scoped planning path, include memory-bank operation.
- `crates/sync-core/src/workflow.rs`: add scoped-plan preparation API.
- `crates/agentsync/src/main.rs`: consume scoped planning for MCP and agent-facing outputs.

### Phase 3: Catalogs, Docs, and Validation

- `mcp/index.json`, `skills/index.json`, `agents/index.json`: recommendation and alias catalogs.
- `mcp/policies.toml`: required-server set aligned with configured canonical IDs.
- `README.md`, `skills/README.md`, `agents/README.md`, `instructions/README.md`: discovery and operating contract updates.
- `crates/sync-core/tests/workflow_integration.rs`: recommendation + memory-bank override preservation test.

## Rollback Strategy

1. Set `[project_profile].enabled = false` and `[memory_bank].enabled = false` per project if recommendation or memory behavior is not desired.
2. Remove `index.json` catalog files to disable catalog-driven recommendations (manual activation remains).
3. Revert to non-scoped usage by calling existing all-scope workflows (`run_apply`, `run_diff`, `run_doctor`).
4. If MCP policy gate is too strict for a rollout window, set `mcp/policies.toml` `healthcheck.fail_open = true`.

## Verification Matrix

| Dimension | Checks |
| --- | --- |
| Profiles | `rulesync --list-profiles`, apply each template profile and validate generated outputs |
| Languages | Validate recommendation injection for `c`, `cpp`, `rust`, `go`, `python`, `typescript` |
| Clients | Verify `Cursor` (`.cursor/rules`, `.cursor/mcp.json`), `Zed` (`.rules`), `Claude`/`Gemini`/`Codex` docs |
| MCP policy | Ensure missing required managed server fails when `fail_open=false` |
| Memory bank | Confirm override block persists across repeated apply runs |
| OS parity | Run same profile on macOS and Ubuntu and compare deterministic generated artifacts |

## Acceptance Checklist

- `cargo test -p sync-core` passes including memory-bank and unknown-activation coverage.
- `cargo test -p agentsync -p rulesync` passes.
- Managed memory bank file is generated only when enabled.
- `agentsync` scoped operations no longer depend on post-plan output filtering.
- MCP required-server policy is enforced against managed set.
- Readme/index docs include catalog-driven recommendation model and memory-bank behavior.
