# Implementation Roadmap

## Execution model

The three workstreams are independent branches/worktrees from one verified migration-complete FireCraft SHA. Work proceeds in small reviewable vertical slices. Phase exit requires evidence; elapsed time, task count, agent report or compilation is not a gate.

## Phase 0 — Source/release reconciliation and safe base

Goal: know exactly what is in destination main and what remains to migrate from experiment v0.3.14.

Tasks:
1. Refresh repository identity, remotes, main SHA, tags, PRs, worktrees, local dirty/untracked work. Preserve everything. Do not reset/clean/delete active worktrees.
2. Reconcile experiment tag v0.3.14/current source main against destination main. Record per-feature imported/diverged/missing/superseded dispositions.
3. Verify experiment public Pages build marker and assets directly.
4. Reproduce destination v0.3.0 WASM bridge failure and fix root cause without weakening test.
5. Reconcile destination planning/docs/ADR/task states with source.
6. Record native, WASM, browser and release baselines for exact SHAs.
7. Resolve merge order for source/import and destination PRs. Do not overwrite/merge without approvals.

Exit: agreed source integrated; delta matrix signed off; WASM smoke green on built artifact; main gates green; release/deployment evidence current; exact base SHA recorded.

## Phase 1 — Exhaustive inventory and acceptance model

Read feature/parity/gap docs and relevant decisions/research fully. Re-scan tools, panels, menus, submenus, dialogs, popups, commands, formats, workflow entry points and platform surfaces. Generate registry inventory and reconcile with user-visible features. Create stable feature IDs, behavior contracts, test cases, reference matrix, 9/10 rubric, screenshot protocol and deterministic validator. Prove validator catches intentionally missing/failed evidence before it becomes required.

Exit: no unaccounted tool/panel/menu/command/dialog/format; all v1 candidates have expected behavior/tests; inventory/validator self-tests pass; no score passes without evidence.

## Phase 2 — Shared visual system and application chrome

Capture whole-app Windows baseline. Audit theme tokens/fonts/spacing/borders/radii/colors/icons/tooltips/focus/hover/pressed/disabled states. Fix docking/sizing/minimum dimensions/clipping/popover anchoring/menu/modal bounds/persistence. Fix palette geometry/padding and GitHub icon-only link. Standardize typography and popup/dialog patterns. Add visual regression fixtures where stable.

Exit: shared chrome passes; no app-wide clipping/unstyled default widget; global states coherent; desktop behavior preserved.

## Phase 3 — Canvas, selection, vector/path and core tools

Reproduce every reported tool/path defect. Audit pointer transforms/hit-testing/gesture ownership under DPI/zoom/pan. Complete Pen/Path creation, anchor/handle editing, join/close/delete/split and transforms. Complete shapes/fill/stroke/gradient/selection/booleans. Verify undo/redo/save/reopen/export. Audit each remaining tool from inventory.

Exit: v1 path cases pass native/browser as applicable; no critical path defect; every v1 tool scores ≥9 in each dimension.

## Phase 4 — All panels and inspectors

Iterate every panel ID. Confirm model binding/state refresh/command/undo/persistence; panel workflows and empty/error states; visual geometry/type/icons/scroll/tabs/headers; docking/stacking/drag/drop/collapse/iconic/persisted layouts. Add inventory and interaction tests.

Exit: every panel has pass or explicit deferral outside v1; no panel passes from screenshot alone; all v1 panels ≥9.

## Phase 5 — Menus, dialogs, popups and command discovery

Audit every root/submenu/leaf. Verify labels/order/accelerators/state/dispatch against selected CS6 contract. Audit every modal/popup/utility. Standardize spacing/type/control/button states. Verify keyboard, cancellation, validation, focus and safe bounds. Verify context-menu radial/list action parity.

Exit: every menu item has dispatch proof or explicit gap; every popup/dialog passes; no P0/P1.

## Phase 6 — Complete feature-by-feature hill climb

Cover documents, pages, states, layers, styles, swatches, color, text, raster/retouch, masks, filters, symbols, libraries, slices/hotspots, animation, import/export, optimization, scripting/CLI/MCP and recovery.

Execute by dependency/value. Every feature follows reproduce → specify → test → fix → inspect → score → receipt. No unrelated UI batching without separate receipts.

Exit: every v1 feature scores 9+ in every dimension; all non-v1 features have explicit dispositions; critical user journeys pass E2E.

## Phase 7 — Regression, accessibility, performance and release candidate

Run cargo run -p xtask -- ci and applicable full gate. Run Windows GUI scenarios through Antigravity. Run Playwright on exact release-built WASM artifacts. Run round-trip corpus/import/export/property/fuzz/mutation checks. Audit accessibility criterion-by-criterion. Benchmark startup/interaction/path/large docs/panels/render/export. Validate installer/upgrade/uninstall per claimed target. Verify release assets/checksums/provenance/live deployment. Update docs and known limitations.

Exit: v1 release-check green; claimed platforms certified or excluded; no P0/P1; claims match measurements; maintainer approves candidate.

## Workstream 2 — 10x/100x lab

Independent from fit-and-finish. Baseline first. See BE-DELUSIONAL-EXPERIMENT.md.

## Workstream 3 — Maintainability review

Independent source-backed audit using selected external skills. No mass refactor until findings have severity/evidence/benefit/cost/dependencies. See MAINTAINABILITY-AND-SKILL-INTEGRATION.md.

## Stop/continue rules

A failed phase gate blocks advancement for that family. Parallelize only disjoint audit families with named reviewers. Do not have multiple agents edit same panel/engine/command surface. Reviewers may reject despite green tests. Keep release/deploy/force-push/deletion behind maintainer approval.
