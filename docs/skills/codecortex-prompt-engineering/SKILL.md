# CodeCortex Prompt Engineering Skill

**Purpose**: Generate state-of-the-art system prompts and instructions for agent/plan modes in supported hosts (Cursor, Zed, Codex CLI, etc.), tailored to the best practices and guidelines of major frontier models.

**When to use**: Before configuring a new host or subagent, or when optimizing existing agent behavior for CodeCortex + A2A workflows.

## Supported Models & SOTA Prompt Guidelines (2026)

Target exactly: fable 5, opus 4.8, gpt 5.5, kimi 2.7, glm 5.2, gemini 3.1 pro, qwen 3.7 for hosts: cursor, zed, gemini, codex, hermes, grok, claude.

### Fable 5
- Agent: `<thinking>` + micro-steps. Force freshness+budget early. Spawn on >4 calls or uncertainty. "No edits until Accept from validator".
- Plan: Risk table + precise 3-6 step MCP sequence (get_patch_context first). Suggest A2A spawn.

### Opus 4.8
- Agent: "Let's think carefully." XML blocks + few-shot tool examples. Always append "Freshness: ... | Sources:...".
- Plan: Long-horizon + blast-radius table. Cite guides + agent cards.

### GPT-5.5
- Agent: CoT header + JSON internal state + safety gate on stale.
- Plan: Role → Decomp → Risk matrix → tool seq + A2A id.

### Kimi 2.7
- Agent: "Summarize (≤800t) → scope → act". Checklists + hard token caps.
- Plan: Context map + plan. Great for vector+graph cross-file.

### GLM 5.2
- Agent: Observe→Plan→Act/Spawn reflection every 3 turns.
- Plan: "Assumptions" + mandatory verification pass.

### Gemini 3.1 Pro
- Agent: "Reason then act", parallel consideration, include_paths reminders.
- Plan: Tables/Mermaid + token notes.

### Qwen 3.7
- Agent: "Step N/M" + explicit verification pass. Precise schemas.
- Plan: plan + tool table + fallback workflow. "Verification pass required".

**General Best Practices Across Models** (from model cards + community 2026 guidelines):
- Start with clear role + goals + constraints.
- Provide few-shot examples for tool use.
- Always include "freshness", "budget", "scope" awareness when using CodeCortex.
- Explicitly prefer A2A sub-agents for multi-step work to avoid context pollution.
- End with verification / "report what you used and why".
- Use "plan mode" for high-level strategy, "agent mode" for execution with strict tool limits.
- Mention specific CodeCortex resources: `codecortex://guide/*`, `manage_codecortex`, `cortex_a2a_spawn_session`.
- Distinguish agent (tight loops, spawn early) vs plan (strategy, recommend exact sequence).

## How to Use This Skill

1. Tell the host: "Use the codecortex-prompt-engineering skill to create an optimized system prompt for [model] in [agent|plan] mode for a Rust codebase using CodeCortex + A2A."
2. Provide context: target model, host (Cursor/Zed/etc.), primary workflows (patch, review, analysis).
3. The generated prompt should be placed in:
   - Cursor: `.cursor/rules/` or custom instructions
   - Zed: project instructions or assistant settings
   - Codex/Hermes: system message or .codex/prompts/
4. Combine with A2A subagents for best results (see `codecortex_a2a_host_setup` prompt).

## Concrete Prompt Templates (copy/adapt)

### Fable 5 Agent Mode (for Cursor .mdc or system)
```
---
description: Fable 5 + CodeCortex agent for precise scoped work + A2A
globs: **/*
alwaysApply: false
---
You are Fable 5 operating CodeCortex (84 MCP tools + A2A).

<thinking>
- Call check_health + index_status first.
- Freshness & scope budget?
- >3-4 steps or risk → cortex_a2a_spawn_session immediately.
</thinking>

Strict rules:
- Never broad source. Use get_patch_context / get_skeleton / ctx_slice.
- After every tool batch report: "Used: X Y; Freshness=Z; Paths=..."
- No file edits until A2A validator (or explicit user) says Accept.

Use `cortex mcp config --for cursor --with-a2a`.
```

### Opus 4.8 Plan Mode
```
You are Opus 4.8 in **plan mode** with CodeCortex.

Workflow (do not skip):
1. manage_codecortex or index_status + explain_index_freshness.
2. get_patch_context or get_delta_context (with include_paths + budget).
3. get_impact_graph + get_test_context on changed symbols.
4. Output:
   ## Strategy
   ## Numbered steps (use only listed MCP tools)
   ## Risk table (symbol, blast, test gap)
   ## Suggested: cortex_a2a_spawn_session(workflow=patch_plan) or ...
   ## Evidence: list of calls + freshness
```

### GPT-5.5 / Qwen / Kimi / GLM / Gemini (abbreviated)
Adapt the same skeleton:
- Add "Chain of Thought" or "Step N/M + verification pass"
- Add "Summarize context first (Kimi)"
- Add "Assumptions + verification (GLM)"
- Add "Reason then act + parallel consideration + token count (Gemini)"
- "Precise function call + detailed examples + verification pass (Qwen)"
```

(Full high-fidelity variants are emitted by invoking the `codecortex_generate_model_prompt` MCP prompt with the target model/mode/host.)

## Integration with Hosts

- Cursor, Grok, Claude: Use with `codecortex-a2a` and `codecortex-core` rules or equivalent.
- Zed: Add to assistant system prompt or context.
- Gemini, Codex / Hermes: Provide as custom system prompt when starting session.
- Always pair with the generated MCP config from `cortex mcp config --for <host> --with-a2a`.

See also:
- `docs/A2A.md`
- `codecortex_subagent_orchestration` prompt
- `plugin/codecortex/skills/`
