---
name: context-routing
description: Select optional agent skills, model services, scanners, or CI adapters for a task without loading entire catalogs into context. Use when routing or composing integrations; use qa for the full quality workflow.
---

# Context Routing

Choose the smallest eligible capability set from declared metadata. Keep routing explainable, opt-in, and reversible; deterministic checks remain authoritative.

## Workflow

1. Reduce the request to task type, affected surface, required capability, user-selected tools, and explicit constraints. Do not send source code, prompts, credentials, or repository paths to a routing service by default.
2. Read the local capability registry and its allowlist. Reject unknown IDs, unreviewed sources, missing permissions, stale revisions, and capabilities that do not match the task.
3. Select using metadata first. Load only the chosen skill or adapter entrypoint; follow its own references when needed. Keep unrelated skill bodies and design collections out of context.
4. If a configured decision service is used, provide only minimized task facts and eligible IDs. Require a valid eligible result with evidence/confidence; abstention, timeout, or weak evidence returns to deterministic selection.
5. Report the selection and reason. Optional routing cannot grant permissions, make external calls, waive quality gates, or treat generated advice as verified behavior.

Use the [integration registry](../../../integrations/registry.toml) and [QA integration contract](../qa/references/integrations.md) for capability metadata and adapter boundaries. The extracted Amortyx principles are recorded in the [source audit](../../../docs/research/SYSTEM_SKILL_AUDIT_2026-12-04.md). Amortyx and OpenCodifier remain design references here until their live paths have both success and failure evidence.

## Completion

Only task-relevant, enabled, provenance-reviewed capabilities are loaded. If none qualify, the core workflow continues without optional services.
