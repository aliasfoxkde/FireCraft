# FireCraft documentation

This is the documentation map. Each page links to deeper, focused docs — the root
[README](../README.md) is the product overview. Every page is focused on a reader question; add a
new page instead of expanding a broad one.

> **Hosted guide:** [Browse the FireCraft documentation site](https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/documentation/) for searchable navigation, featured guides, and rendered articles. The same site is bundled with the WebAssembly editor at `/documentation/`.

## Product and releases

- [Product overview and downloads](../README.md) — what FireCraft is, supported surfaces, and the current release links.
- [Product roadmap](planning/PRODUCT_ROADMAP.md) — current capabilities, planned work, future scope, and phase exit criteria.
- [Changelog](../.github/CHANGELOG.md) — changes grouped by release.
- [Windows 11 review checklist](reports/windows-11-review-v0.3.11.md) — interactive review steps; user acceptance is still pending.

## Tutorials

[Tutorials](tutorials/README.md) teach one tested outcome. Current set: getting started, drawing and editing, pages and states, exporting, and keybindings. Screenshots and full end-to-end coverage are being added through the [workflow evidence process](planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md).

- [Getting started](tutorials/getting-started.md) — install, launch, and the first document.
- [Drawing and editing](tutorials/drawing-and-editing.md) — paint, vector, and text workflows.
- [Pages and states](tutorials/pages-and-states.md) — multi-page documents and states.
- [Keybindings](tutorials/keybindings.md) — shortcut lookup.
- [Optimize and export](tutorials/optimize-and-export.md) — export dialogs, raster scale, and formats.

## Feature guides

[Feature inventory](features/README.md) is the canonical inventory. Focused pages:

- [Infinite canvas](features/infinite-canvas.md) — page bounds, off-page editing, and god view.
- [Vector paths](features/vector-paths.md) — cubic handles, Pen/Subselection gestures, and known limits.
- [Find & Replace](features/find-replace.md) — matching and replacing names, text, and colors.
- [File browser](features/file-browser.md) — open/save flow, navigation, filters, and current limitations.
- [Gradients](features/gradients.md) — fill gradients and their limitations.

## Reference

- [GLOSSARY](GLOSSARY.md) — product terms used by the interface, code, and docs.
- [Keybindings](tutorials/keybindings.md) — current shortcut lookup.
- [MCP and CLI automation](features/README.md#automation) — command surfaces and automation entry points.
- [Repository conventions](CONVENTIONS.md) — layout, docs rules, code rules, git rules, release evidence.

## Troubleshooting and support

- [Accessibility checklist](A11Y.md) — current checks, limitations, and remaining audit scope.
- [Bug reports](../.github/ISSUE_TEMPLATE/bug_report.yml) and [feature requests](../.github/ISSUE_TEMPLATE/feature_request.yml) — issue templates with focused fields.
- [Security reports](../.github/SECURITY.md) and [Code of Conduct](../.github/CODE_OF_CONDUCT.md).

## Development and architecture

- [Architecture](architecture.md) — subsystem ownership, dependency direction, and seams.
- [Build and release](build-release.md) — local development, packaging, and release workflow.
- [Architecture decisions](adr/README.md) — accepted decisions and trade-offs.
- [Contributor guide](../.github/CONTRIBUTING.md) and [agent instructions](../AGENTS.md).

## Planning and scope

- [Active task list](TASKS.md) — the single source of truth for open work.
- [Planning index](PLANNING.md) — all plans, roadmaps, and inputs with short descriptions.
- [Root plan](planning/PLAN.md) — phase ordering, exit criteria, and risk.
- [Consolidation plan](planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md) — which repo is primary.
- [Legacy migration register](history/LEGACY-FIRECRAFT-MIGRATION-REGISTER.md) — donor capability/ticket mapping.
- [Two-agent implementation plan](planning/FIRECRAFT_IMPLIMENTATION.md) — FireCraft quality gates + WebOS iframe fix + host protocol.
- [Owner development brief](planning/FIRECRAFT_DEV_PLANNING.md) — improvements, features, and process.

## Evidence and receipts

- [Current dated audit](audits/AUDIT-2026-11-28.md) — v0.3.12 release state, measured quality, verification receipts, and open limits.
- [2026-11-30 audit](audits/AUDIT-2026-11-30.md) — Phase 54 interaction-polish pass (uncommitted working tree).
- [Audit index](AUDITS.md) — all dated audits, marked as evidence not current state.
- [Reports index](REPORTS.md) — browser/native receipts and review checklists.
- [Progress log](PROGRESS.md) — chronological change receipts grouped by date.
- [Workflow verification catalog](workflows/README.md) — stable scenario IDs, existing proof, and sign-off needed.
- [Documentation and workflow evidence process](planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md) — the information architecture, screenshot rules, and staged completion plan.

## Research and history

- [Research index](RESEARCH.md) — reference audits and triage notes.
- [History index](HISTORY.md) — dated handoffs and registers.
- [Fireworks CS6 behavior audit](research/fireworks-cs6-behavior-audit.md) — observed CS6 expectations vs. implementation.
- [Reference gap audit](audits/FIREWORKS-REFERENCE-GAP-AUDIT-2026-11-28.md) — observed gaps vs. current behavior.
- [Architecture review](audits/ARCHITECTURE-REVIEW-2026-11-27.md) — ranked deepening recommendations.
