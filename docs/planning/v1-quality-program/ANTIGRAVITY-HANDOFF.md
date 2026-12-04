# Antigravity Handoff — FireCraft v1 Quality and Fit-and-Finish

This is the operational handoff for Antigravity on Windows. The planning branch contains specifications only. Start with Phase 0; do not jump straight into broad UI changes.

---

## Copy/paste task

You are taking over the **FireCraft v1 Quality, Fit-and-Finish, and Engineering Excellence Program**.

### Goal

Make destination FireCraft dependable, correct, polished and ready for onboarding real users. The user's v0.3.14 audit identified serious problems in path/vector tools, tool palette layout, panels, menus, popups/dialogs and overall GUI quality. Treat this as a whole-application audit. Do not fix only the listed examples.

### Repository and planning package

**Only implementation repository:**
https://github.com/aliasfoxkde/FireCraft

**Planning branch:**
plan/v1-quality-fit-finish

**Planning package:**
docs/planning/v1-quality-program/README.md

**Source experiment:**
https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment

**Source release:**
https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.14

**Reference applications:**
- https://github.com/storytold/vectorcraft
- https://github.com/storytold/photocraft
- Fireworks CS6 behavioral reference material in this repository (local Adobe installation is reference-only; it must never enter Git).

**Skill repositories:**
- https://github.com/DannyMac180/skills/tree/main/be-delusional
- https://github.com/mattpocock/skills
- https://github.com/t3dotgg/tstack
- https://github.com/cursor/plugins/tree/main/harness/pstack
- https://github.com/aliasfoxkde/AStack (the supplied GauntletQA URL now resolves to this renamed repository).

Read FireCraft AGENTS.md and follow its operating rules. Then read CLAUDE.md, root docs/TASKS.md, docs/NEXT.md, docs/HANDOFF.md, docs/PROGRESS.md, relevant ADRs and the complete v1 quality package. Read relevant feature, parity, audit and research documents fully. Do not skim source or references because the file is long or appears familiar.

### Planning documents

1. README.md
2. BASELINE-AND-RELEASE-RECONCILIATION.md
3. FEATURE-INVENTORY-AND-AUDIT-MODEL.md
4. SCORING-RUBRIC.md
5. VISUAL-AUDIT-AND-SCREENSHOT-PROTOCOL.md
6. DETERMINISTIC-AUDIT-TOOLING.md
7. PATH-AND-VECTOR-TOOLS-DEEP-AUDIT.md
8. PANELS-MENUS-DIALOGS-AND-CHROME-AUDIT.md
9. REFERENCE-APPLICATIONS-AND-CLEAN-ROOM-RULES.md
10. IMPLEMENTATION-ROADMAP.md
11. BE-DELUSIONAL-EXPERIMENT.md
12. MAINTAINABILITY-AND-SKILL-INTEGRATION.md
13. AUDIT-RECEIPT-SCHEMA.md
14. TASK-DECOMPOSITION.md
15. ANTIGRAVITY-HANDOFF.md

### Critical release facts to refresh, not assume

At the time this plan was written:
- Experiment v0.3.14 release workflow 47319220900 reported success, including GitHub Pages deployment.
- Its tag source SHA was 1f0997e3384c0586e51a3fd6bcbac339edc95aab.
- Destination main was 244a24ee04437c9b006a0ada4edb1e75565e3796, workspace version 0.3.0.
- Destination latest published release observed was v0.2.5.
- Destination v0.3.0 release workflow 47332673837 failed in xtask dist --web: browser bridge smoke reported `openDocument: "load": invalid state (documents require native build)`; draft publication was skipped.
- The DEB package verification passed install/CLI/launch/uninstall/reinstall checks. Do not misdiagnose the web bridge failure as a Debian packaging failure.
- A successful deployment job does not replace direct verification of live BUILD-INFO and asset bytes.

These values can change. Refresh them before acting.

---

# STEP 1 — Phase 0 only: preserve, reconcile, reproduce

Do not begin broad v1 UI implementation yet.

## 1.1 Preserve local state and inspect the Git environment

1. Verify that the current working directory is the destination `aliasfoxkde/FireCraft`, not the experiment checkout.
2. Record `git rev-parse --show-toplevel`, `git remote -v`, current branch, HEAD, `git status --short --branch`, staged/unstaged changes and untracked files.
3. Run `git worktree list` and inspect local/remote branch state, current PRs, open issues and any active agent-owned work.
4. Preserve every pre-existing change. Do not reset, clean, delete, overwrite, force-push, prune worktrees or reassign another agent's branch without understanding ownership.
5. Refresh origin/main, planning branch, source experiment main and relevant PR heads. Record exact SHAs.

## 1.2 Read current authorities fully

Read:
- AGENTS.md and CLAUDE.md.
- docs/TASKS.md, docs/NEXT.md, docs/HANDOFF.md and docs/PROGRESS.md.
- docs/PLAN.md, docs/PLANNING.md and the existing post-MVP baseline/roadmap/execution plan.
- docs/CS6-PARITY.md, docs/FEATURES.md and docs/GAPS.md.
- docs/integration/2026-11-26-code-ui-audit.md and docs/integration/2026-11-26-ui-gap-matrix.md.
- docs/decisions/ and relevant release documents.
- all source/UI/research references that govern affected behavior.

Some older docs may describe work as pending that has since merged. Verify with GitHub/source. Preserve historical audit snapshots; do not rewrite old measurements as current.

The root docs/TASKS.md remains the only live task ledger. This planning package is not a second task board.

## 1.3 Reconcile experiment v0.3.14 into destination

1. Verify source v0.3.14 tag SHA and current experiment main SHA.
2. Determine which exact source changes are already in destination main; inspect PRs/commits and current source, not only PR title or merge ancestry.
3. Produce a feature-family delta matrix: already present, missing, diverged, superseded, intentionally excluded, conflicting.
4. Include UI features, tools, panels, menus, dialogs, engine commands, formats, tests, docs, build/release and browser host behavior.
5. Reconcile destination docs/ADR/task states with the real merged code.
6. Do not wholesale copy the experiment repo. Preserve destination architecture, history, decisions and clean-room rules.
7. Make any required integration changes in small PRs and preserve author credit. No broad merge without checking conflicts, semantics and tests.

## 1.4 Verify experiment release and public deployment

The successful release workflow is not enough.

1. Fetch the public Pages URL and the deployed build marker/BUILD-INFO.
2. Record live version, source SHA, manifest, service worker/cache version and asset URLs.
3. Download/inspect relevant deployed WASM/JS assets and calculate hashes.
4. Compare live identities/hashes with the v0.3.14 release tag and published release assets.
5. Open the live app and run a semantic browser smoke: launch, create/open, edit, save/reopen and export. Record exact environment and result.
6. State clearly whether the public website serves the v0.3.14 release or another revision.

## 1.5 Reproduce and fix destination WASM release failure

Run the current release build and reproduce:

```text
FireCraft host: FAIL openDocument: "load": invalid state (documents require native build)
```

1. Preserve exact failing command, source SHA, logs, Playwright trace, DOM/title, browser console, fixture and bridge call.
2. Inspect the browser/host bridge contract and the document loading/initialization state machine.
3. Determine whether the test fixture, bridge call, build artifact or WASM initialization is wrong. Verify the real user workflow, not just a test setup.
4. Write a focused regression test that fails for the reported reason.
5. Fix the root cause in a focused vertical slice.
6. Run the bridge smoke against actual release-built WASM bytes. It must produce the green DOM verdict.
7. Do NOT remove, skip, weaken, bypass or replace the smoke with a mock to get a green workflow.
8. Re-run the full existing CI and release artifact gates as appropriate.

## 1.6 Phase 0 deliverables

Produce:
- Current source and destination main/tag/PR/branch SHAs.
- Local worktree/branch/dirty-state inventory.
- Experiment-to-destination feature delta matrix.
- Actual tool/panel/menu/command/dialog/format inventory and code source map.
- Live Pages source/version/asset-hash report.
- Reproduction/root-cause/fix receipt for the WASM bridge error.
- Current native, WASM, browser and release baselines.
- Updated, evidence-backed docs/task references where stale.
- A clean migration-complete destination base SHA.
- P0/P1 blockers and proposed small PR sequence.

**Stop and report Phase 0 findings. Do not proceed to the three implementation workstreams until the base SHA is established and the release blocker is fixed.**

---

# STEP 2 — Create three independent worktrees

Only after Phase 0 base is agreed and the destination branch is clean enough to branch from.

Use the verified migration-complete SHA, not automatically whatever main points at later. If it is the current origin/main:

```bash
git fetch origin
BASE=$(git rev-parse origin/main)

git worktree add -b work/v1-fit-finish ../FireCraft-wt-v1-fit-finish "$BASE"
git worktree add -b experiment/10x-performance-and-features ../FireCraft-wt-10x-lab "$BASE"
git worktree add -b audit/maintainability ../FireCraft-wt-maintainability "$BASE"

git worktree list
```

If the base is a reviewed integration commit not yet merged, use that exact SHA for all three branches and report why. If any branch/worktree already exists, inspect/preserve it rather than overwrite it.

Keep the stable/main checkout clean. Each workstream must have a named owner and disjoint file ownership. Do not run simultaneous agents on the same panel/engine/command surface.

---

# WORKSTREAM 1 — Exhaustive v1 fit-and-finish

Read FEATURE-INVENTORY-AND-AUDIT-MODEL.md, SCORING-RUBRIC.md, VISUAL-AUDIT-AND-SCREENSHOT-PROTOCOL.md, DETERMINISTIC-AUDIT-TOOLING.md, PATH-AND-VECTOR-TOOLS-DEEP-AUDIT.md, PANELS-MENUS-DIALOGS-AND-CHROME-AUDIT.md and REFERENCE-APPLICATIONS-AND-CLEAN-ROOM-RULES.md.

## 1A. Inventory every feature

Audit EVERY SINGLE user-visible feature. No exceptions:
- Every tool and tool option.
- Every panel and inspector.
- Every menu, submenu and menu leaf.
- Every popup, tooltip, context menu and dialog.
- Every toolbar, footer, palette and canvas widget.
- Every command and entry point.
- Every import/export format and document lifecycle.
- Every page/state/layer/style/symbol/resource/animation feature.
- Every user-critical workflow and claimed native/browser/host surface.

Generate the inventory from actual source registries. An AI-created checklist alone is not a completeness proof. Every registered item maps to a stable feature ID and acceptance case or explicit disposition.

Do not use a historical fixed count as the denominator. Reconcile actual current source.

## 1B. Audit one feature at a time

For each feature:
1. Read its source, docs, ADRs, tests and relevant reference behavior fully.
2. State the expected behavior and provenance.
3. Capture baseline screenshots from the real app built from the current audited SHA.
4. Reproduce failures and log concrete discrepancies.
5. Create a focused failing behavior test before changing code when reproducible.
6. Fix root cause in a small vertical slice.
7. Run focused tests, adjacent regressions, repo gates and actual GUI interaction.
8. Inspect real document/model state, undo/redo, save/reopen and export where relevant.
9. Capture matching after screenshots in the same environment.
10. Score each dimension independently.
11. Repeat until all dimensions are ≥9.0 and all mandatory gates pass.

Do not mark complete if evidence is missing, any dimension is below 9, a P0/P1 remains, or the exact build identity is unknown. A feature outside v1 must be explicitly deferred with an owner/reason and honest user-facing claim.

## 1C. Known issues — mandatory, not exhaustive

- GitHub link is a GitHub icon only, with accessible name and tooltip.
- Tool widget padding/geometry: measure panel inset, group spacing, cell/icon bounds, selected state, flyout placement/hitbox, footer/options, collapse modes, DPI.
- EVERY panel, including Layers, Styles, Palette, Mixer, Switcher and all panels in current registry. Verify actual bindings, operations, states, styling and persistence.
- Path/vector tools: Pen, Path, Direct Selection, node/handle editing, geometry, hit-testing, pointer coordinate transforms, transforms, snapping/modifiers, booleans, fills/strokes, selection, undo, save/reopen and export.
- EVERY built-in popup/window/dialog: sizing, padding, fonts, hierarchy, alignment, focus, keyboard, cancel/rollback, validation, disabled/error/empty states and DPI.
- EVERY menu item: hierarchy/order, separators, label, accelerator, enabled/checked state, keyboard navigation and actual dispatch.
- EVERY OTHER GUI element. This is not permission to stop after the items above.

## 1D. Windows visual acceptance

Antigravity on Windows is the primary native GUI review operator. Use real release-like builds and fixtures. Also run Playwright against exact WASM output. Headless Rust tests alone do not certify visual quality.

Use the screenshot matrix in VISUAL-AUDIT-AND-SCREENSHOT-PROTOCOL.md. Capture:
- 1280×800, 1366×768, 1920×1080, 2560×1440, 1024×768;
- Windows 100%, 125%, 150%, 200% scaling where available;
- dark/light theme;
- normal, empty, populated, selected, hover, focus, active, disabled, expanded/collapsed, overflow, error and restored states.

Every screenshot must be tagged with repo/branch/SHA/build/environment/fixture and hash. Pair it with a reproducible action/result record. Screenshot proves appearance only; test pass proves only its tested behavior.

---

# WORKSTREAM 2 — be-delusional 10x/100x experiment

Read the complete current be-delusional SKILL.md. Follow it: state tame ceiling, strongest order-of-magnitude lever, hard invariant and proof bar; rewrite the target prompt before executing. Do not treat the skill itself as an implementation agent.

Use the isolated experiment worktree. Measure before editing:
- startup;
- document open/save/export for small/medium/large files;
- pan/zoom and redraw/frame timing;
- path hit-test/boolean/node edits across increasing complexity;
- layer/page/state traversal;
- brush/bitmap/filter workloads;
- memory and WASM payload/startup;
- CI/build time only where it is a real productivity bottleneck.

Require profiler traces and repeated measurements with fixture hashes, OS/hardware/renderer, cache state, run count, median, p95/p99 and variance. Push same axis 10x/100x; do not add unrelated scope. 10x/100x claim must be per-workload and user-visible; prove true ceiling if target is impossible.

Hard invariants:
- no data loss or file corruption;
- accepted v1 behavior unchanged;
- no undo/save/export/import regressions;
- no weakened tests/CI/parity/security;
- no unlicensed or unexplained dependency;
- no experimental work bulk-merged.

The experiment may remain unused. Extract only individual commits after review against current main, each with its own ticket/PR, tests and v1 quality evidence.

---

# WORKSTREAM 3 — Maintainability report and refinement plan

Read and apply selected current versions of:

**Matt Pocock —** research, triage, codebase-design, improve-codebase-architecture, to-spec, to-tickets, tdd and code-review.

**TStack —** takeover, modernize, full-stop, babysit-pr, file-pr and catch-up.

**PStack —** poteto-mode, architect, arena, benchmark-checklist, create-verification-skill, maintain-verification-skill, correct; especially hillclimb, visual-parity, perf-issue, refactoring and multi-phase-plan playbooks.

**AStack (GauntletQA successor) —** baseline-audit, qa, execution-first, repo-hygiene and pattern-scan.

Check Antigravity compatibility. These skill collections target different runtimes; inspect the current Antigravity skill format. If a skill's slash commands, tool APIs or subagent features are unsupported, port only its portable method and document the adaptation. Pin upstream commit SHA and check license. Do not create a skill zoo.

Produce a full source-backed report over:
- crate/layer/dependency structure;
- module depth, responsibility, cohesion/coupling/locality;
- duplicate logic and scattered state;
- undo/persistence/command ownership;
- native/WASM/platform differences;
- error handling and recovery;
- performance/memory hot spots;
- test architecture, coverage/mutation quality and GUI evidence;
- docs/ADR/task authority and drift;
- build/release and CI;
- security/hostile inputs/licensing;
- agent/worktree/PR workflow.

Each finding requires path/symbol/line/SHA/evidence, observed fact vs inference, severity/confidence/impact, root cause, suggested change, alternative, cost/risk/rollback, acceptance and dependencies. No generic “refactor this module” recommendations.

Use independent reviews to refine the report. Use codebase-design vocabulary (module, interface, depth, seam, adapter, leverage, locality). Turn approved candidates into small specs/tickets with blocking edges. Do not perform a speculative whole-codebase rewrite.

Deliver MAINTAINABILITY-REPORT.md, a visual before/after HTML report for prioritized candidates when useful, MAINTAINABILITY-ROADMAP.md, a proposed task breakdown and a skill compatibility/pinning record.

---

# Deterministic audit tool — non-negotiable

Build and test the project-local audit script described in DETERMINISTIC-AUDIT-TOOLING.md. It must:
- enumerate every inventory ID deterministically;
- detect missing/duplicate/unknown features and source inventory drift;
- walk one feature/case at a time;
- validate mandatory criteria, receipt links and hashes;
- bind evidence to exact source SHA and build identity;
- enforce ≥9.0 in every dimension;
- fail closed on missing evidence, P0/P1, blocked mandatory criteria or unknown status;
- produce stable Markdown/JSON/CSV reports;
- use no LLM call to decide PASS.

An agent may investigate or propose a finding. It cannot self-certify it. Humans judge visual taste; the script requires reviewer records and validates artifact provenance.

---

# Global engineering and delivery rules

- Follow FireCraft AGENTS.md, CLAUDE.md, accepted ADRs and clean-room requirements.
- Preserve pre-existing work. No destructive git cleanup.
- Root docs/TASKS.md remains the single live task ledger.
- Use small reviewable PRs and complete vertical slices.
- Test behavior, not implementation details.
- Never disable a failing browser smoke to pass a release.
- Never invent parity, visual acceptance, performance or platform-support claims.
- Keep stable fit-and-finish, experimental and maintainability worktrees separate.
- No automatic merge, production deployment, force-push or branch deletion without required maintainer authorization.
- Record exact SHA, command, environment, artifact, screenshot and result.
- If evidence is unavailable, mark BLOCKED/UNVERIFIED, not PASS.

## Periodic handoff

At the end of each phase/session, report:
- worktree/branch/SHA;
- tasks completed/remaining;
- exact tests and screenshots;
- feature scores and P0/P1/P2 findings;
- PR and CI status;
- benchmark numbers and profiler context;
- blockers and next deterministic action.

**Begin with Phase 0 only. Do not start feature implementation or the 10x lab until source/destination reconciliation and the WASM release blocker are resolved and the migration-complete base SHA is recorded.**
