# FireCraft Documentation Map

## Active Core
- [AGENTS.md](../AGENTS.md) — Operating manual, two-tree layout, commands, clean-room & lint rules.
- [TASKS.md](TASKS.md) — Primary product and feature task ledger (atomic waves & open GitHub issues).
- [Repository Quality task ledger](tasks/REPOSITORY-QUALITY-TASKS.md) — Cross-cutting quality, documentation, CI, accessibility, architecture, and release receipts.
- [Two-tree consolidation task ledger](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) — Atomic canonical-model and integration tasks.
- [Documentation inventory](audits/DOCUMENTATION-INVENTORY.md) and [generated register](inventory/DOCUMENT-REGISTER.csv) — tracked-document roles, source history, inbound links, and recorded gaps in ownership/review metadata.
- [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md) — Source-backed CS6 audit & atomic task specs (`AT-01`..`AT-10`).
- [audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md](audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md) — Current release, PR/branch, evidence and execution audit.
- [audits/GITFORGE-BRANCH-REF-CLEANUP-2026-12-18.md](audits/GITFORGE-BRANCH-REF-CLEANUP-2026-12-18.md) — Exact-commit receipts for safely removed GitForge refs and preserved unmerged work.
- [audits/GITHUB-ACTIONS-STALE-RUN-CLEANUP-2026-12-19.md](audits/GITHUB-ACTIONS-STALE-RUN-CLEANUP-2026-12-19.md) — Exact run IDs for superseded Actions runs canceled while retaining current-head and latest-source validation.
- [audits/E2E-WASM-2026-12-19.md](audits/E2E-WASM-2026-12-19.md) — Current-source Firefox/Playwright WASM test receipt and explicit remaining editor E2E gaps.
- [audits/WCAG-2.2-ACCESSIBILITY-MATRIX.md](audits/WCAG-2.2-ACCESSIBILITY-MATRIX.md) — criterion-level WCAG 2.2 register, scope separation, evidence method and unreviewed status.
- [planning/v1-quality-program/evidence/type-readability-2026-12-19/README.md](planning/v1-quality-program/evidence/type-readability-2026-12-19/README.md) — exact-source short/default/tall native captures and verification for the compact 11px text floor.
- [audits/SITE-A11Y-AUTOMATED-SUBSET-2026-12-19.md](audits/SITE-A11Y-AUTOMATED-SUBSET-2026-12-19.md) — limited seven-rule axe results across public site routes, themes and viewport sizes.
- [planning/QUALITY_AND_FIT-AND-FINISH_PLAN.md](planning/QUALITY_AND_FIT-AND-FINISH_PLAN.md) — v1 quality program & 9/10 per-feature bar.
- [planning/v1-quality-program/](planning/v1-quality-program/inventory/features.json) — Feature inventory & per-feature receipts.
- [planning/REPOSITORY_QUALITY_PROGRAM.md](planning/REPOSITORY_QUALITY_PROGRAM.md) — Audited, phased quality program spanning both trees, coverage, CI/CD, docs, accessibility and release gates.
- [tasks/DESIGN-REFACTOR-FOLLOWUPS.md](tasks/DESIGN-REFACTOR-FOLLOWUPS.md) — User-requested editor and optional extension follow-ups.
- [research/FIREWORKS-EXTENSION-OPPORTUNITIES.md](research/FIREWORKS-EXTENSION-OPPORTUNITIES.md) — Historical extension catalog and community request research.
- [../DESIGN.md](../DESIGN.md) — Current application design-system rules and source-backed tokens.

## External tool and UI references
- [Browser Automation Stack Audit](research/browser-automation-stack.md) — screenshot failure evidence, a Firefox-backed capture tool, and an engine-neutral middleware direction.
- [Tooling Reference Audit](research/tooling-reference-audit/README.md) — source-backed comparison of andrewjp33/firecraft, Zignixx/firepixel and daijro/paint.rs.
- [Agent handoff](research/tooling-reference-audit/AGENT-HANDOFF.md) — Phase 0-first instructions for reference-informed implementation.

## Architecture, Format & Release Reference (CI-Linked)
- [WEBOS.md](WEBOS.md) — WebOS host integration & `xtask` smoke page.
- [CS6-PARITY.md](CS6-PARITY.md) & [climb/SCOREBOARD.tsv](climb/SCOREBOARD.tsv) — CS6 parity matrix.
- [research/fireworks-png-nodes.md](research/fireworks-png-nodes.md) — Fireworks PNG node dictionary.
- [research/Fireworks.md](research/Fireworks.md) — native document format, Clipboard interoperability findings and verified fidelity limits.
- [TOOLCHAINS.md](TOOLCHAINS.md), [RELEASING.md](RELEASING.md), [SHORTCUTS.md](SHORTCUTS.md), [APP-CANVAS-SHORTCUTS.md](APP-CANVAS-SHORTCUTS.md), [CHANGELOG.md](CHANGELOG.md), [ATTRIBUTION.md](ATTRIBUTION.md).
- [releases/](releases/) — Tracked release notes (`v0.4.2.md`, etc.).
- [decisions/](decisions/) — Architecture Decision Records (ADRs).

## Archive
- [archive/](archive/) — Historical roadmaps, milestone tickets, session logs, and pre-merge reports moved out of `docs/` root to reduce context overhead.


- [audits/CONSOLIDATION-AUDIT-2026-12-18.md](audits/CONSOLIDATION-AUDIT-2026-12-18.md) — current branch/PR inventory, verified CI blockers, architecture release gates and safe integration order.
- [audits/PR-RECONCILIATION-RECEIPT-2026-12-19.md](audits/PR-RECONCILIATION-RECEIPT-2026-12-19.md) — historical PR/CI snapshot from before the current consolidation; retained for traceability, not current status.
- [planning/ADVANCED-SVG-EDITING-AUTOMATION-PLAN-2026-12.md](planning/ADVANCED-SVG-EDITING-AUTOMATION-PLAN-2026-12.md) — consolidated, source-audited SVG editing and automation architecture/roadmap.
- [planning/IMAGE-PROCESSING-EXTENSION-PLAN-2026-12.md](planning/IMAGE-PROCESSING-EXTENSION-PLAN-2026-12.md) — optional model-free image processing and optimization extension plan.
- [decisions/0137-canonical-model-migration-order.md](decisions/0137-canonical-model-migration-order.md) — accepted migration sequence: preserve the neutral document model, complete parity, then converge session/history and production dispatch.
- [planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md](planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md) — source-audited field parity, characterization fixtures, migration steps and stop conditions.
- [planning/EXTENSION_MARKETPLACE_PLAN.md](planning/EXTENSION_MARKETPLACE_PLAN.md) — extension metadata, lifecycle and trust boundaries; current crate validates manifests only and does not execute code.
- [planning/REFERENCE-TO-ROADMAP-EXECUTION-PLAN-2026-12.md](planning/REFERENCE-TO-ROADMAP-EXECUTION-PLAN-2026-12.md) — reference-informed product sequence with evidence, clean-room and scope guardrails.
- [research/OPEN-SOURCE-REFERENCE-AUDIT-2026-12-18.md](research/OPEN-SOURCE-REFERENCE-AUDIT-2026-12-18.md) — source-backed review of supplied open-source references and how their useful observations map to existing tasks.

## Architecture Consolidation & Integration Standards
- [audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md) — exact-SHA audit of both editor trees, release divergence, data/format/persistence risks and CI coverage.
- [planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md) — phased implementation plan with shell-selection and migration gates.
- [planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md](planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md) — explicit migration order, parity inventory, and loss-aware acceptance gates for the canonical model/session/command path.
- [planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md](planning/APP-SOURCE-MODULARIZATION-PLAN-2026-12.md) — exact-SHA `app/src` audit, large-module analysis, cohesive target boundaries and atomic modularization work packages.
- [tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) — atomic CT and integration INT task ledger.
- [research/two-tree-reference-project-audit-2026-12-07.md](research/two-tree-reference-project-audit-2026-12-07.md) — VectorCraft, PhotoCraft, OxyBrush and engineering skill audit.
- [standards/APP-INTEGRATION-CONTRACT.md](standards/APP-INTEGRATION-CONTRACT.md) — reusable API/backend, SDK, CLI, MCP, auth and security contract for current and future apps.
- [history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md](history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md) — copy/paste execution contract for the assigned agent.
- [.agents/skills/README.md](../.agents/skills/README.md) — available architecture, design, review and app-integration skills.
- [standards/THIRD-PARTY-ENGINEERING-SKILL-NOTICE.md](standards/THIRD-PARTY-ENGINEERING-SKILL-NOTICE.md) — attribution and license notice for the adapted engineering skill material.
