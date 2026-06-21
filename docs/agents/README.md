# CodeCortex subagents

Autonomous subagents for Cursor (Task tool) that run multi-step CodeCortex MCP workflows in isolation. Canonical definitions live here; Cursor discovers them via [`.cursor/agents/`](../../.cursor/agents/) symlinks.

## Prerequisites

1. **MCP:** `user-codecortex` enabled (`cortex mcp start` in `~/.cursor/mcp.json` — see [docs/INTEGRATION.md](../INTEGRATION.md)).
2. **Graph backend:** `cortex doctor` passes (FalkorDB default).
3. **Indexed repo:** at least one `cortex index <repo>` before analyzer / reviewer / planner tasks.
4. For autoconfig: use `get_project_profile` + bootstrap (recommended_activation + catalogs) to setup skills/agents/hooks from tech stack. Hooks and preflights enforce `get_patch_context` and freshness.

## Delegation matrix

| User intent | Subagent | Skill |
| --- | --- | --- |
| Stale/unknown index, setup, watch, jobs | [codecortex-indexer](codecortex-indexer.md) | [codecortex-indexing](../skills/codecortex-indexing/SKILL.md) |
| Callers, impact, dead code, complexity, NL search | [codecortex-analyzer](codecortex-analyzer.md) | [codecortex](../skills/codecortex/SKILL.md) |
| Branch or PR review before merge | [codecortex-pr-reviewer](codecortex-pr-reviewer.md) | [codecortex-workflows](../skills/codecortex-workflows/SKILL.md) |
| Plan edit before coding | [codecortex-patch-planner](codecortex-patch-planner.md) | [codecortex-workflows](../skills/codecortex-workflows/SKILL.md) |
| Local validation in A2A sessions | [codecortex-validator](codecortex-validator.md) | [codecortex-workflows](../skills/codecortex-workflows/SKILL.md) |

## A2A hybrid topology

```mermaid
flowchart LR
  Host[Host MCP client]
  GW[Gateway hub]
  Bus[A2A bus]
  InProc[Indexer Analyzer in-process]
  Ext[Planner Validator external]
  Graph[(Graph blackboard)]

  Host -->|cortex_a2a_spawn_session| GW
  GW --> Bus
  Bus --> InProc
  Bus --> Ext
  InProc --> Graph
  Ext --> Graph
```

**A2A Communication Contract (M2M Prompting Guidelines — Mandatory for all delegations):**

All TaskDelegation messages (in `task_description`) **MUST** use the structured format:

- **Form**: YAML document + `<input_payload>...</input_payload>` XML boundary.
- **Language**: Procedural English only (`PARSE`, `EXTRACT`, `EVALUATE`, `DETERMINE`, `CALCULATE` — no "please", no apologies, no prose).
- **5 Principles** (enforced by orchestrator when building prompts):
  1. Zero Anthropomorphism (token economy).
  2. Strict Serialization Contracts (output_schema_contract + only valid JSON).
  3. Programmatic Exception Handling (`null` / "FAILED" status, never natural language errors).
  4. Stateless Context Injection (`task_id` in system_metadata always).
  5. Absolute Boundary Demarcation (XML tags protect against injection; raw data stays data).

Use the `codecortex_a2a_structured_prompt` MCP prompt or `cortex_a2a::services::build_structured_a2a_prompt` helper to generate them.

Runners (in-process) call `extract_input_payload` (and `is_structured_a2a_prompt`) when task_description is present to obtain clean input; full YAML is retained on blackboard for audit.

Sub-agents MUST parse the YAML, execute only the directives, and return **only** the JSON matching the schema (in FinalResult or CodeInsight). Artifacts include `rationale` + `confidence`.

### Role-specific output_schema_contract examples (use via builder)
- `example_patch_plan_schema()` — patch_planner
- `example_analyzer_schema()` — analyzer CodeInsight
- `example_pr_reviewer_schema()` — pr_reviewer
- `example_validator_schema()` — validator
- `example_indexer_schema()` — indexer

See full defs + `extract_input_payload` in `crates/cortex-a2a/src/services.rs`, usage in hub/runners, and A2A.md.

See example in the user's A2A spec and `crates/cortex-a2a/src/services.rs`.

Configure roles and HTTP in `~/.cortex/config.toml` — see [docs/A2A.md](../A2A.md).

## Parent orchestration

```mermaid
flowchart TD
  Q[Classify user request]
  Q -->|index stale or setup| Idx[codecortex-indexer]
  Q -->|callers impact search| Ana[codecortex-analyzer]
  Q -->|branch or PR review| PR[codecortex-pr-reviewer]
  Q -->|plan edit| Patch[codecortex-patch-planner]
  Idx --> Verify[index_status fresh]
  Verify --> Ana
  Verify --> PR
  Verify --> Patch
```

**Rules:**

- Run **codecortex-indexer** before impact-heavy analyzer/reviewer work when `freshness` is not fresh.
- Parent agent implements code changes; **codecortex-patch-planner** is read-only.
- Backend/DB/deploy questions → not CodeCortex; see `codecortex://guide/agent-platforms`.

## Skills vs subagents

| Mechanism | When |
| --- | --- |
| **Skill** | Parent agent inline routing (quick, single-turn) |
| **Subagent** | Long chains (10+ MCP calls), isolated context, strict tool boundaries |
| **MCP prompt** | `codecortex_patch_plan`, `codecortex_branch_review`, `codecortex_generate_model_prompt`, etc. |
| **Prompt engineering skill** | SOTA agent/plan prompts per model (fable 5 / opus 4.8 / gpt 5.5 / kimi 2.7 / glm 5.2 / gemini 3.1 pro / qwen 3.7) |
| **Cursor rules** | Persistent `.cursor/rules/codecortex-*.mdc` — synced via [RULES-INDEX.md](../cursor/RULES-INDEX.md) |
| **Cursor hooks** | Advisory nudges at session/edit/Task — [docs/cursor/README.md](../cursor/README.md) |

## Invocation

Delegate via Cursor Task tool with the agent name, e.g.:

- `codecortex-indexer` — "Index is stale for /path/to/repo; repair and confirm freshness."
- `codecortex-pr-reviewer` — "Review branch feature/x against main."

Pass `repo_path`, branch names, `include_paths`, and task text in the prompt.

## Related docs

- [AGENTS.md](../../AGENTS.md) — repo-wide agent entry
- [docs/skills/](../skills/) — parent-agent skills
- MCP prompts and guides — `codecortex://guide/agent-workflows`
