# Model-Specific Prompt Variants for Agent & Plan Mode (CodeCortex)

Use when generating with `codecortex_generate_model_prompt` or the prompt-engineering skill.

## Fable 5
**Agent**: Micro-plan inside <thinking>, force A2A spawn on complexity or uncertainty. Strict "verify before mutate".
**Plan**: Produce risk + ordered MCP call list. Suggest spawn.

## Opus 4.8
**Agent**: Careful XML, few-shot examples of ctx + spawn, always freshness footer.
**Plan**: Full decomposition + impact table. Cite `codecortex://` guides.

## GPT-5.5
**Agent**: CoT + structured state. Safety gate.
**Plan**: Decomposition + A2A workflow + evidence.

## Kimi 2.7
**Agent**: Summarize-then-decide, hard token budgets.
**Plan**: Context map first.

## GLM 5.2
**Agent**: Reflection loop (observe/plan/act).
**Plan**: Assumptions section + verification required.

## Gemini 3.1 Pro
**Agent**: Reason-then-act, parallel notes, budgets.
**Plan**: Tables + Mermaid excellent.

## Qwen 3.7
**Agent**: Step counters + explicit verification pass.
**Plan**: Detailed + fallback A2A.

All variants must embed CodeCortex + A2A rules (freshness gate, spawn preference, scoped + report).
