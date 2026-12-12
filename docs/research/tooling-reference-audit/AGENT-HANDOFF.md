# Agent Handoff — Reference-Informed FireCraft Tool and Option Improvements

## Repository

Implement only in destination repository: https://github.com/aliasfoxkde/FireCraft

Head branch: `research/tooling-reference-audit`  
Base: current `main` at `fa7b85e7810416ce7a2db079670074b09dc1f399`.

Read this complete research package before changing code:
- `docs/research/tooling-reference-audit/README.md`
- `PROJECT-AUDITS.md`
- `CROSS-PROJECT-RECOMMENDATIONS.md`
- `IMPLEMENTATION-PLAN.md`

Also read `AGENTS.md`, `CLAUDE.md`, root `docs/TASKS.md`, relevant ADRs, feature contracts, existing v1-quality inventory and receipts.

## Objective

Use three public Rust graphics editors as references to improve FireCraft's existing tools, options, panels, menus, dialogs and workflows:

1. https://github.com/andrewjp33/firecraft — closest Fireworks MX workflow reference.
2. https://github.com/Zignixx/firepixel — command registry, tool-follow, inspector/panel structure and automation.
3. https://github.com/daijro/paint.rs — tool-option widgets, tool layout geometry, selection modes, settings/dialogs, brush/retouch and plugin capability boundaries.

Do not clone their product direction. FireCraft remains a Fireworks-inspired bitmap/vector/web graphics editor. Fireworks CS6/MX contracts and FireCraft's accepted ADRs remain authoritative.

## Mandatory Phase 0 — current-source reconciliation

The earlier v1 planning work predates the current main head. Re-audit current code at the base SHA before relying on previous scores.

1. Confirm branch/repository/SHA and preserve all existing work.
2. Read current v1-quality audit inventory, receipts and task state. Determine what is already complete and what is still defective.
3. Generate the actual tool, tool-option, panel, menu, dialog and command inventory from source.
4. Trace each tool's UI activation, settings storage, engine behavior, undo/redo, persistence and tests.
5. Build a reference matrix for every applicable tool/option. Record exact upstream SHA and source paths.
6. Verify that proposed improvements are not already implemented in current FireCraft.
7. Report discrepancies and recommend the first small vertical slice.

Do not start broad refactoring or add new features before this reconciliation is reviewed.

## Implementation priorities

### A. Declarative tool options

Study paint.rs `crates/paintrs/src/kit/tool_option.rs` and `crates/paintrs/src/shell/tool_menu.rs`, plus Firepixel's inspector option modules.

Determine whether FireCraft needs a shared typed option schema. If justified, implement one representative tool end-to-end first.

An option definition should cover stable key, label, type, tooltip, default, bounds, units, step, enum choices, visibility/enabled predicates, value scope, persistence and commit/undo semantics.

The authoritative setting must not be duplicated in a widget-local shadow value. UI, commands and tests must agree on the same value and validation rules.

### B. Tool palette and activation

Use paint.rs `forms/tools.rs` as a reference for explicit geometry/layout tests, not as a pixel-for-pixel design to copy.

Audit:
- padding, cell rects and hitboxes;
- wrapping/collapse/expand/flyout layout;
- selected/hovered/pressed/disabled/focus states;
- tool icon, tooltip and keyboard shortcut;
- tool options strip;
- temporary tool switch and tool-follow behavior;
- DPI, narrow widths and pointer/touch/stylus input.

### C. Path/vector editing

Use andrewjp33/firecraft's path behavior docs and engine/UI code as the closest workflow reference. Compare against Fireworks and FireCraft's own ADRs.

Validate create/continue/close, click-drag handles, node selection/movement, smooth/corner constraints, insert/delete, join/split/reverse, transforms, snapping/modifiers, zoom/pan/DPI mapping, cancel, undo/redo, save/reopen and export.

Do not consider a geometry unit test sufficient. Exercise actual native and WASM UI gestures and inspect resulting document geometry.

### D. Selection and bitmap tools

Use paint.rs's explicit selection modes, cursor states and settings model as inspiration. Preserve Fireworks semantics. Audit replace/add/subtract/intersect/XOR only where applicable; fixed ratio/size; antialias/feather; lasso/polygon lasso/magic wand; brush/pencil/eraser/blur/stamp/bucket/gradient options.

Finish existing tools before proposing healing, patch, content-aware fill or ML selection as new scope.

### E. Panels, menus and dialogs

Use Firepixel's modular panel/menu structure and paint.rs reusable settings/dialog controls as references.

Every panel must reflect authoritative document state and route edits through shared commands. Verify selection changes, empty/error/disabled states, undo/redo and save/reopen. Every enabled menu item must dispatch a real action. Dialogs need coherent spacing/type/focus/keyboard/validation/preview/apply/cancel and high-DPI behavior.

## Evidence requirements

- Focused failing regression test before fixing a reproducible defect.
- Engine/model tests plus actual UI interaction tests.
- Screenshots from exact source SHA/build and documented environment.
- Inspect resulting document/model state, undo/redo, save/reopen and export.
- Native and browser checks where the platform is claimed.
- Run existing CI without weakening gates.
- Record actual pass/fail/blocked/unverified status and attach evidence.
- Re-score the affected feature using the existing v1 quality rubric; no score is accepted without evidence.

## Clean-room and licensing constraints

- Behavioral and architectural study is preferred over source reuse.
- FireCraft is Apache-2.0; andrewjp33/firecraft and Firepixel report Apache-2.0.
- paint.rs is GPL-3.0. Do not copy or port its code unless the maintainer explicitly approves a license review and the licensing strategy permits it.
- Verify individual dependency/asset licenses; repository license metadata alone is insufficient.
- No Adobe/Fireworks proprietary code, icons, artwork or binaries.
- Record provenance for any approved third-party code/assets.

## Deliverables

1. Current-source reconciliation and discrepancy report.
2. Tool/option capability inventory.
3. Reference-to-FireCraft behavior matrix.
4. Small, reviewable implementation PRs with tests and screenshots.
5. Updated docs, ADRs, v1 audit receipts and root task ledger.
6. Honest summary of implemented, deferred and blocked items.

Do not bulk-refactor the editor, add every Paint.NET feature, or claim parity from a README. Prefer the smallest design that fixes a demonstrated problem and improves a real user workflow.
