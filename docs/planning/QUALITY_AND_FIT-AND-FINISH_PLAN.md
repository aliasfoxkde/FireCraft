# FireCraft — v1 Quality and Fit-and-Finish Program

> **Status note (2026-12-18):** This handoff contains historical Phase-0 instructions and baselines. Do not restart from its old v0.3.14/v0.4.2 assumptions. The current repository baseline and sequenced next actions are recorded in the [2026-12-18 repository audit](../audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md) and the [live task ledger](../TASKS.md). The underlying per-feature evidence bar remains active; all 99 receipts are currently unverified.

You are taking over a comprehensive FireCraft v1 quality program.

## Correct repository

Repository: https://github.com/aliasfoxkde/FireCraft

Planning branch: `plan/v1-quality-fit-finish`

Planning package:

`docs/planning/v1-quality-program/`

Start by reading the complete:

`docs/planning/v1-quality-program/ANTIGRAVITY-HANDOFF.md`

Then read every document referenced by its reading list, along with the current repository instructions, task ledger, ADRs, release policies, feature inventories and relevant source code.

Do not skim documentation or rely on old audit conclusions without verifying the current source.

## Primary objective

Prepare FireCraft for onboarding real users through exhaustive, evidence-driven auditing and improvement.

Every user-visible feature must be reviewed. No exceptions.

This includes:
- Every tool and tool option.
- Every panel and inspector.
- Every menu, submenu and menu item.
- Every popup, modal, dialog and built-in window.
- Every toolbar, footer, palette and canvas control.
- Every command and entry point.
- Every document, editing, import, export and recovery workflow.
- Every other GUI element.

Each v1 feature must achieve at least **9/10 in every scoring dimension**, not merely a weighted average.

No feature passes without actual functional evidence, visual evidence, correct document results and an independent review.

## Mandatory first step: Phase 0

Do not start broad implementation immediately.

1. Inspect and preserve all existing repository changes, branches, worktrees and PRs.
2. Reconcile `FireCraft-CraftAnything-Experiment` v0.3.14 and its current main against destination `FireCraft` main.
3. Verify the experiment's live GitHub Pages build marker, source SHA and deployed asset hashes.
4. Reproduce the destination WASM browser bridge release failure.
5. Fix its root cause without weakening or bypassing the browser smoke.
6. Reconcile existing feature inventories, CS6 parity, GAPS, task boards, roadmap documents and ADRs.
7. Generate the actual tools, panels, menus, commands, dialogs and format inventory from current source.
8. Establish the exact migration-complete base SHA and record all test/build/release baselines.

Report Phase 0 findings and stop. Do not start the three implementation workstreams until this reconciliation is complete.

## Three independent workstreams

After Phase 0, create separate worktrees from the verified base SHA:

1. `work/v1-fit-finish`
2. `experiment/10x-performance-and-features`
3. `audit/maintainability`

Keep their code, tasks and PRs separate.

### Workstream 1 — Fit and finish

Use Antigravity on Windows for real native GUI interaction and screenshots. Use Playwright against actual WASM builds for browser behavior.

Audit every feature individually. Reproduce defects, create focused regression tests, fix root causes, inspect actual results, compare screenshots, and re-score.

Pay particular attention to the broken path/vector tools, all panels, tool palette geometry, every menu item and every popup/dialog.

### Workstream 2 — 10x/100x

Read and invoke the current `be-delusional` skill. Establish an actual baseline, select a measurable order-of-magnitude target, state hard invariants and define the proof bar.

This branch may remain an unused experiment. Never merge it wholesale. Extract only individual changes that pass normal review and v1 regression checks.

### Workstream 3 — Maintainability

Produce a source-backed architecture and maintainability report. Apply relevant methods from Matt Pocock, TStack, PStack and AStack.

Check compatibility with Antigravity before installing or adapting skills. Record exact upstream versions and limitations.

Refine findings into a dependency-ordered enhancement plan. Do not perform speculative mass refactoring.

## Deterministic verification

Build the project-local audit script described in the planning package.

It must enumerate all features, detect missing records, validate receipts and hashes, enforce the 9/10 score on every dimension, and fail closed on missing evidence or P0/P1 defects.

The script must not use AI to determine PASS.

## Non-negotiable constraints

- Preserve existing work.
- Do not weaken CI, browser smoke, tests, security or release gates.
- Do not claim behavior works because it compiles or a button responds.
- Do not claim visual quality from a test pass.
- Never use screenshots from a different build as evidence.
- Never copy proprietary Adobe code or assets.
- Do not bulk-merge the experimental branch.
- Do not merge or deploy without the required maintainer approval.
- Record exact source SHAs, commands, environments, results and evidence.

**Begin with Phase 0 only. Report the findings before implementing feature changes.**
