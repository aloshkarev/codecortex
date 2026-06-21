# Codecortex Full-Replacement Migration Notes

This workspace now uses `codecortex` as the canonical graph MCP provider.

## Scope Applied

- MCP catalog/policy cutover to `codecortex`
- CLI provider flow replacement in `rulesync` and `agentsync`
- policy validation alignment to require `codecortex`
- sync-core integration test fixtures updated to `codecortex`
- installer/tooling and README updated for `cortex` command usage

## Operator Checklist

1. Install CodeCortex CLI (`cortex`) and configure `~/.cortex/config.toml`.
2. Ensure graph backend availability (Memgraph recommended).
3. Run MCP ensure:
   - `agentsync --project-root <project> --global-root ~/.ai-workspace mcp ensure`
4. Run project bootstrap/index:
   - `rulesync --project-root <project> --global-root ~/.ai-workspace bootstrap --profile rust-backend`
5. Validate policy and MCP health:
   - `policyctl --project-root <project> --global-root ~/.ai-workspace validate`
   - `agentsync --project-root <project> --global-root ~/.ai-workspace mcp doctor`

## Expected Configuration State

- `mcp/servers.toml` contains `[codecortex]` with `command = "cortex"` and `args = ["mcp", "start"]`.
- `mcp/policies.toml` requires `codecortex` in `[healthcheck].required_servers`.
- Profile defaults and MCP recommendation catalogs include `codecortex` as the primary graph MCP.
