---
name: memory-curation
description: Distill verified, reusable lessons from session memory, incident notes, and handoffs into concise project-owned documentation. Use when asked to preserve or reconcile cross-session learning, not for ordinary memory lookup or raw transcript export.
---

# AStack Memory Curation

Turn a recurring lesson into a source other maintainers can find and verify. Prefer the repository's documented memory/search route; when unavailable, use a bounded approved local fallback and report the coverage limit. Read [the curation protocol](references/curation-protocol.md) when choosing evidence, destination, and record shape.

## Workflow

1. **Scope the search.** Identify the project, topic, relevant date range, and whether the user wants current decisions, prior incidents, unresolved tasks, or durable lessons. Search only relevant memory/session stores and repository paths.
2. **Read pointers, then sources.** Use titles, tags, and summaries to find candidates; inspect the cited receipt, diff, test, code, or run output before treating a memory as fact. Session notes may be incomplete or stale.
3. **Reconcile authority.** Read the target repository's instructions and source-of-truth map. Compare the lesson with current code/config and newer records. A current implementation or authoritative contract overrides an older note; report unresolved contradictions.
4. **Select durable knowledge.** Keep only a reusable rule, verified failure mode, decision rationale, or open action that will change future behavior. Separate observed facts, inference, recommendation, and unknowns.
5. **Choose one home.** Put policy in its standard/reference, stable pitfalls in a compact memory or operational-traps guide, decisions in the existing ADR/decision log, and unfinished work in the canonical task ledger. Add a pointer from indexes; do not copy the full lesson into multiple sources.
6. **Write with provenance.** Preserve date, scope, source or artifact, exact validation evidence, owner/review need, and what was not tested. Remove secrets, private personal information, raw conversation, credentials, and incidental local paths.
7. **Validate and hand off.** Check links, authority, sensitive content, and any referenced command or test. Report stores searched, sources inspected, conflicts, new/updated canonical document, and limitations.

## Guardrails

- A memory summary is a search lead, not proof. Read the referenced artifact and verify claims that can drift.
- Do not promote a one-time workaround into universal policy without repeat evidence or an explicit owner decision.
- Keep historical records dated and scoped. Do not rewrite old receipts to make them appear current.
- Preserve exact failure evidence where safe, but never publish raw prompts, transcripts, credentials, private data, or unnecessary infrastructure details.
- Do not create another task list or memory database entry by default. Update durable model memory only when explicitly requested and supported by the active tool.

## Related skills

- Use [AStack Documentation and Structure](../doc-structure/SKILL.md) to reorganize or audit the destination documentation system.
- Use [AStack Baseline Audit](../baseline-audit/SKILL.md) when lessons are part of a broad measured remediation program.
