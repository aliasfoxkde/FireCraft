# Implementation Plan — Reference-Informed Tool and Option Quality

## Execution rules

This is a research-to-implementation plan for destination FireCraft. It does not authorize indiscriminate feature additions. Start with a current-source audit and a feature-to-reference matrix, then work through small vertical slices.

The root `docs/TASKS.md` remains the single live task ledger. Promote accepted atomic tasks there after review. Do not create a competing task authority.

## Phase 0 — Reconcile current FireCraft state

1. Confirm current main SHA and inspect the existing v1-quality audit receipts, inventory, roadmap and task state. The current audited base is `fa7b85e7810416ce7a2db079670074b09dc1f399`.
2. Determine which tool/panel/path defects have already been fixed since the earlier audit and which remain open.
3. Read relevant source fully: `app/src/toolstrip.rs`, `app/src/panels/tools.rs`, `app/src/panels/properties.rs`, `app/src/menus.rs`, `app/src/dialogs/`, `crates/engine/src/catalog/path.rs`, `crates/vector/src/`, plus applicable decisions and receipts.
4. Build an actual source-derived inventory of tools, options, commands, menus, panels and dialogs.
5. Compare the inventory with current v1 feature contracts and the three reference projects.
6. Do not re-open completed issues without checking their acceptance receipts at this SHA.

**Exit:** a discrepancy report and approved first vertical slice, with exact source/test references.

## Phase 1 — Tool metadata and declarative options

- Inventory current per-tool settings and UI code.
- Identify duplicated enum matches, hardcoded labels/ranges/defaults and unvalidated values.
- Define a typed option schema only if it reduces real duplication and has at least two consumers.
- Migrate one representative tool (e.g. Brush) end-to-end.
- Verify UI value ↔ settings ↔ engine command ↔ document state consistency.
- Add schema validation and tests for defaults, bounds, enum values, serialization and scope.
- Migrate remaining tools incrementally.

**Acceptance:** every implemented tool option is discoverable, validated, accessible, persisted at the correct scope, and visually consistent. Unsupported options are not shown as working.

## Phase 2 — Tool palette and tool activation

- Measure existing palette dimensions and padding against intended design.
- Use shared layout calculations for cell rects, hitboxes, flyouts and responsive modes.
- Add exact geometry tests at narrow/normal/wide sizes and high-DPI scales.
- Audit all tool icons, tooltip labels, keyboard shortcuts, selected/disabled states and flyouts.
- Define temporary tool switch/tool-follow behavior and test cancellation/return.
- Ensure pointer/touch/stylus activation does not cause canvas side effects.

**Acceptance:** no visual/hitbox drift, clipped palette, dead tool, incorrect shortcut or ambiguous tool-follow transition.

## Phase 3 — Path and vector workflows

- Compare FireCraft's current path engine and UI against the Fireworks reference and andrewjp33/firecraft behavior docs.
- Verify create/continue/close, click-drag handles, node selection/move, handle constraints, insert/delete, join/split, reverse and transforms.
- Test at varied zoom/pan/DPI, with snapping and modifiers.
- Verify Escape/cancel, tool switch, undo/redo, save/reopen and SVG/PNG export.
- Add property/fuzz tests for degenerate and self-intersecting geometry.
- Only add operations that match the product contract and are covered by tests.

**Acceptance:** engine, UI and serialized results agree; every supported gesture works in native and WASM where claimed.

## Phase 4 — Selection and bitmap tools

- Audit selection operation modes, constraints, edge quality and cursor feedback.
- Verify marquee, oval, lasso, polygon lasso, magic wand and bitmap edit behavior.
- Audit Brush/Pencil/Eraser/Blur/Stamp/Bucket/Gradient settings and preview.
- Compare clone/retouch/heal/patch/object selection as candidate enhancements only after baseline tools are solid.

**Acceptance:** selection and paint behavior matches contracts, is predictable under modifiers and has correct undo/save/export behavior.

## Phase 5 — Panels, menus and dialogs

- Audit Layers, Styles, Palette, Mixer, Swatches, History, Optimize, Align, Path, Pages, States/Switcher, Info, Libraries, CSS/URL/Behaviors and every panel registered at current source.
- Audit all menu items for enabled-state and real dispatch.
- Standardize shared dialog and popup controls, spacing, typography, focus, keyboard, preview/apply/cancel and DPI.
- Reuse declarative option controls where appropriate.

**Acceptance:** no panel is a stale shadow model; all edits are undoable and persistent; no active dead menu item; dialogs pass keyboard and visual review.

## Phase 6 — Live effects and advanced capabilities

Prioritize existing effects/brushes before new features. Consider live preview, adjustment layers, richer retouch, content-aware fill, object selection, plugin system and batch workflows only with explicit product decisions.

**Acceptance:** each accepted capability has a contract, measurable value, performance budget, security/license review and full test/evidence coverage.

## Phase 7 — Regression and certification

- Run the existing full FireCraft CI and test commands.
- Run native GUI and browser E2E.
- Compare before/after screenshots and model/document results.
- Run corpus round-trips, render parity and export checks.
- Verify no regression in v1-quality receipts.
- Update docs/CS6 parity, features/gaps, ADRs and root task ledger.
- Publish exact SHA and test/evidence report.

## Proposed atomic task IDs

| ID | Task | Priority |
|---|---|---|
| REF-000 | Reconcile current FireCraft audit receipts and inventory at current main SHA | P0 |
| REF-001 | Generate tool/option/capability inventory from current source | P0 |
| REF-002 | Compare FireCraft option definitions with Firepixel and paint.rs schemas | P1 |
| REF-003 | Design and test typed declarative option schema (if justified) | P1 |
| REF-004 | Migrate one tool end-to-end as a vertical slice | P1 |
| REF-005 | Add exact tool palette layout/hitbox tests | P1 |
| REF-006 | Audit tool shortcuts, flyouts, tool-follow and temporary switch semantics | P1 |
| REF-007 | Path gesture/UI contract comparison and regression cases | P0 |
| REF-008 | Path geometry/property/fuzz tests and UI integration | P0 |
| REF-009 | Selection modes/options/cursor feedback audit | P1 |
| REF-010 | Audit all panel bindings and undo/persistence | P1 |
| REF-011 | Audit menu reachability and command dispatch | P1 |
| REF-012 | Standardize reusable popup/dialog controls | P1 |
| REF-013 | Evaluate brush/retouch enhancements with explicit scope | P2 |
| REF-014 | Evaluate plugin architecture/security/license feasibility | P3 |
| REF-015 | Full regression and reference-evidence closeout | P0 |

Split any task that spans more than one independently reviewable workflow into smaller tasks before implementation.
