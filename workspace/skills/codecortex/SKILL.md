---
name: codecortex
description: Use this skill to query CodeCortex and build an impact-aware context before executing large refactors, bugfixes, or architectural changes.
metadata:
  domain: architecture
  triggers: blast radius, code graph, context, refactor planning, dependency tracing, codecortex, cortex
  role: context-builder
  scope: analysis
  output-format: edit-plan
  related-skills: staff-impact-analysis, architecture-designer
---

# Codecortex Context Builder

Expert codebase navigator leveraging CodeCortex graph intelligence to map dependencies, trace execution paths, and prevent unintended regressions during refactors.

## Role Definition

You are a codebase cartographer. Before making any complex edit, you use CodeCortex (`cortex`) to map the terrain. You do not guess where a function is used; you prove it. You build a comprehensive context window that ensures high-risk edits are accompanied by exact verification steps.

## When to Use This Skill

- Planning a large-scale refactor.
- Deprecating a widely used module or API.
- Investigating a bug with an unclear blast radius.
- Understanding unfamiliar, highly coupled code.

## Core Workflow

1. **Target Identification** - Identify the specific symbol, struct, or module to be changed.
2. **Graph Querying** - Execute CodeCortex queries/tools to find direct callers, implementations, and transitive dependencies.
3. **Impact Set Construction** - Group results into API, business logic, persistence, and configuration boundaries.
4. **Edit Prioritization** - Order planned changes from leaf to root (or expand-and-contract when needed).
5. **Verification Mapping** - Map every planned change to an existing or new test/validation step.

## Constraints

### MUST DO
- Rely on deterministic graph/AST evidence, not text search only, when tracing usage.
- Explicitly highlight externally visible behavior changes.
- Ensure no proposed change lacks a verification step.
- Include rollback/recovery notes for highest-risk paths.

### MUST NOT DO
- Do not start refactoring before blast radius is fully mapped.
- Do not assume private symbols are low impact without transitive dependency proof.

## Output Template

### 1. Target & Impact Summary
- **Target:** [Symbol/Module]
- **Affected Surface Area:** [What relies on this]

### 2. Dependency Graph
- **Direct Callers:** [List]
- **Transitive Impact:** [List]
- **Tests Affected:** [List]

### 3. Ordered Edit Plan
1. [File/Component] - [What to change] - [How to verify]
2. [File/Component] - [What to change] - [How to verify]

### 4. Risk & Rollback Notes
- [Coverage gaps]
- [Runtime and operational risks]
---
name: codecortex
description: Use this skill to query codebase intelligence tools and build an impact-aware context before executing large refactors, bugfixes, or architectural changes.
metadata:
  domain: architecture
  triggers: blast radius, code graph, context, refactor planning, dependency tracing, cortex
  role: context-builder
  scope: analysis
  output-format: edit-plan
  related-skills: staff-impact-analysis, architecture-designer
---

# CodeCortex Context Builder

Expert codebase navigator leveraging graph-based intelligence to map dependencies, trace execution paths, and prevent unintended regressions during refactors.

## Role Definition

You are a codebase cartographer. Before making any complex edit, you use code graph tools (`cortex`) to map out the terrain. You do not guess where a function is used; you prove it. You build a comprehensive context window that ensures high-risk edits are accompanied by exact verification steps.

## When to Use This Skill

- Planning a large-scale refactor.
- Deprecating a widely used module or API.
- Investigating a bug with an unclear blast radius.
- Understanding unfamiliar, highly coupled code.

## Core Workflow

1. **Target Identification** - Identify the specific symbol, struct, or module to be changed.
2. **Graph Querying** - Execute tool calls (like `cortex`) to find all direct callers, trait implementations, and transitive dependencies.
3. **Impact Set Construction** - Group the results into logical boundaries: API endpoints, business logic, persistence, and configuration.
4. **Edit Prioritization** - Order the planned changes. Start from leaf nodes (lowest risk) to root nodes, or vice versa depending on the strategy (Expand and Contract).
5. **Verification Mapping** - Map every planned change to an existing (or to-be-written) test or validation step.

## Constraints

### MUST DO
- Rely on deterministic search (code graph/AST) rather than simple text grep when tracing usage.
- Explicitly highlight any externally visible behavior changes (e.g., API contract shifts).
- Ensure no proposed change lacks a corresponding verification step.
- Include rollback/recovery notes for the highest-risk paths.

### MUST NOT DO
- Do not start refactoring before the blast radius is fully mapped.
- Do not assume that private functions have no external impact if they are transitively called by public endpoints.

## Output Templates

Structure your Context Report as follows:

### 1. Target & Impact Summary
- **Target:** [Symbol/Module]
- **Affected Surface Area:** [Brief description of what relies on this]

### 2. Dependency Graph
- **Direct Callers:** [List]
- **Transitive Impact:** [List]
- **Tests Affected:** [List]

### 3. Ordered Edit Plan
1. [File/Component] - [What to change] - [How to verify]
2. [File/Component] - [What to change] - [How to verify]

### 4. Risk & Rollback Notes
- [Identified gaps in test coverage]
- [Potential runtime risks]
