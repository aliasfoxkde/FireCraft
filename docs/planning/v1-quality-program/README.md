# FireCraft v1 Quality, Fit-and-Finish, and Engineering Excellence Program

**Status:** proposed execution program; documentation-only at creation.  
**Repository:** aliasfoxkde/FireCraft  
**Planning branch:** plan/v1-quality-fit-finish  
**Main SHA inspected:** 244a24ee04437c9b006a0ada4edb1e75565e3796  
**Date:** 2026-12-04  
**Primary GUI operator:** Antigravity on Windows.

## Purpose

The v0.3.14 audit identified broad correctness and presentation problems: path/vector tools behave incorrectly, tool palette spacing is wrong, panels feel incomplete, popups/dialogs are inconsistent, the menu structure/behavior is wrong, and the complete GUI needs a systematic review.

This program is not a cosmetic pass over a few screenshots. Every user-visible feature, registered tool, panel, menu item, popup/dialog, document workflow, export path and critical operation must be inventoried and audited.

A feature is not complete because a command exists, a panel can be opened, a widget paints or a test asserts that an action returned. It is complete when expected user behavior is correct, the interface is discoverable and polished, failure/empty/disabled states work, data persists/round-trips as required, and results have reproducible evidence.

## Three independent workstreams

| Workstream | Branch/worktree | Outcome | Merge policy |
|---|---|---|---|
| 1. v1 fit-and-finish | work/v1-fit-finish | Every in-scope feature audited and hill-climbed to at least 9/10 on every rubric dimension | Normal PR/review; candidate for v1 |
| 2. 10x/100x laboratory | experiment/10x-performance-and-features | Aggressive, measured performance and product experiments | May remain unused; extract only individually reviewed changes |
| 3. Maintainability | audit/maintainability | Honest architecture/maintainability report and phased refinement program | Audit first; remediation only through approved tickets/PRs |

Create worktrees only after Phase 0 establishes the migration-complete base SHA. Keep experimental and maintainability changes separate from stable fit-and-finish.

## Release reality at planning time

- Experiment v0.3.14 is published; release workflow 47319220900 completed successfully, including the GitHub Pages deployment job.
- Release: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.14
- Workflow: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/actions/runs/47319220900
- Tag source SHA: 1f0997e3384c0586e51a3fd6bcbac339edc95aab.
- The Pages deployment job succeeded, but this audit has not independently fetched the live BUILD-INFO and asset bytes. Phase 0 must verify the public endpoint.
- Destination FireCraft main was inspected at 244a24ee04437c9b006a0ada4edb1e75565e3796; Cargo workspace version 0.3.0; latest published release observed v0.2.5.
- Destination v0.3.0 release workflow 47332673837 failed in xtask dist --web. Browser bridge smoke reported: openDocument: load: invalid state (documents require native build). Debian package verification passed; draft publication was skipped.
- This is a release blocker. Do not disable, skip, weaken or mock away the browser bridge smoke.

See BASELINE-AND-RELEASE-RECONCILIATION.md.

## Governing authorities

This program supplements, and does not replace:
1. AGENTS.md — operating rules, clean-room boundary, commands and session protocol.
2. docs/TASKS.md — single live task ledger.
3. docs/NEXT.md — detailed current phases and acceptance.
4. docs/HANDOFF.md and docs/PROGRESS.md — current handoff and dated state.
5. docs/CS6-PARITY.md, docs/FEATURES.md and docs/GAPS.md — user-visible capability inventories.
6. docs/POST-MVP-ROADMAP.md — broad product direction and workstream specs.
7. docs/decisions/ — accepted decisions.
8. docs/release/, docs/RELEASE-ENGINEERING-PLAN.md and docs/RELEASING.md — release scope and evidence.

This plan is a proposal until approved. Promote accepted atomic work into the existing docs/TASKS.md and one-ticket-per-file system. Do not create a competing live checklist.

## Document map

- BASELINE-AND-RELEASE-RECONCILIATION.md
- FEATURE-INVENTORY-AND-AUDIT-MODEL.md
- SCORING-RUBRIC.md
- VISUAL-AUDIT-AND-SCREENSHOT-PROTOCOL.md
- DETERMINISTIC-AUDIT-TOOLING.md
- PATH-AND-VECTOR-TOOLS-DEEP-AUDIT.md
- PANELS-MENUS-DIALOGS-AND-CHROME-AUDIT.md
- REFERENCE-APPLICATIONS-AND-CLEAN-ROOM-RULES.md
- IMPLEMENTATION-ROADMAP.md
- BE-DELUSIONAL-EXPERIMENT.md
- MAINTAINABILITY-AND-SKILL-INTEGRATION.md
- AUDIT-RECEIPT-SCHEMA.md
- TASK-DECOMPOSITION.md
- ANTIGRAVITY-HANDOFF.md

## Definition of v1 quality

Every v1 feature must:
- exist in the authoritative inventory;
- have an independently specified behavior/workflow;
- pass every mandatory functional acceptance criterion;
- score at least 9.0/10 in every rubric dimension;
- have the required screenshot/state matrix and real native/browser evidence;
- preserve save/reopen, undo/redo, export and document integrity where relevant;
- have no open P0/P1 defect;
- have task, test evidence, screenshot evidence, score, source SHA and reviewer recorded.

Out-of-scope features require an explicit disposition and honest user-facing status. v1 does not require 100% CS6 parity; it requires a dependable, polished and accurately scoped product.
