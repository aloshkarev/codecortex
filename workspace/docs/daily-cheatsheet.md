# Daily Cheatsheet

Single-page command reference for day-to-day work with this workspace.

## One-Time Machine Setup

```bash
cd ~/.ai-workspace
./scripts/install-shell-integration.sh --workspace="$HOME/.ai-workspace" --bootstrap-toolchains
source ~/.zshrc   # or ~/.bashrc / fish config
tools doctor
```

## Universal Daily Start (Any Project)

```bash
agentsync --project-root . --global-root ~/.ai-workspace mcp ensure
# CodeCortex: profile-driven via `get_project_profile` + `cortex workspace bootstrap` (or MCP) for `.ai-sync.toml` + A2A.
agentsync --project-root . --global-root ~/.ai-workspace mcp doctor
rulesync --project-root . --global-root ~/.ai-workspace plan
rulesync --project-root . --global-root ~/.ai-workspace apply
rulesync --project-root . --global-root ~/.ai-workspace doctor
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## Rust Project

```bash
rulesync --project-root . --global-root ~/.ai-workspace --profile rust-backend plan
rulesync --project-root . --global-root ~/.ai-workspace --profile rust-backend apply
agentsync --project-root . --global-root ~/.ai-workspace mcp ensure
# CodeCortex: profile-driven via `get_project_profile` + `cortex workspace bootstrap` (or MCP) for `.ai-sync.toml` + A2A.
make check
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## C++ Project

```bash
rulesync --project-root . --global-root ~/.ai-workspace --profile cpp-systems plan
rulesync --project-root . --global-root ~/.ai-workspace --profile cpp-systems apply
agentsync --project-root . --global-root ~/.ai-workspace mcp ensure
# CodeCortex: profile-driven via `get_project_profile` + `cortex workspace bootstrap` (or MCP) for `.ai-sync.toml` + A2A.
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## New Project Bootstrap

```bash
rulesync --project-root . --global-root ~/.ai-workspace init --project-name my-project
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery plan
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery apply
agentsync --project-root . --global-root ~/.ai-workspace mcp ensure
# CodeCortex: profile-driven via `get_project_profile` + `cortex workspace bootstrap` (or MCP) for `.ai-sync.toml` + A2A.
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## Documentation Workflow

```bash
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery plan
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery apply
make check
policyctl --project-root . --global-root ~/.ai-workspace validate
```

If docs-only changes do not require sync changes:

```bash
rulesync --project-root . --global-root ~/.ai-workspace doctor
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## Idea / Research Workflow

```bash
agentsync --project-root . --global-root ~/.ai-workspace mcp ensure
# CodeCortex: profile-driven via `get_project_profile` + `cortex workspace bootstrap` (or MCP) for `.ai-sync.toml` + A2A.
rulesync --project-root . --global-root ~/.ai-workspace --profile mcp-policy-sync plan
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## Feature Delivery Runbook Loop

```bash
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery plan
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery diff
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery apply
rulesync --project-root . --global-root ~/.ai-workspace --profile feature-delivery doctor
make check
policyctl --project-root . --global-root ~/.ai-workspace validate
```

## Fast Failure Triage

```bash
tools doctor
agentsync --project-root . --global-root ~/.ai-workspace mcp doctor
policyctl --project-root . --global-root ~/.ai-workspace validate
rulesync --project-root . --global-root ~/.ai-workspace doctor
agentsync --project-root . --global-root ~/.ai-workspace mcp ensure
# CodeCortex: profile-driven via `get_project_profile` + `cortex workspace bootstrap` (or MCP) for `.ai-sync.toml` + A2A.
```
