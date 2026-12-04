# Feature Inventory and Audit Model

## Objective

Build one exhaustive, source-derived catalogue of every user-facing feature in destination FireCraft. This catalogue is the denominator for v1 quality. It must be complete before scoring begins.

The audit includes every route into behavior: menus, panels, controls, tool options, context menus, shortcuts, commands, dialogs, file workflows, canvas gestures, document lifecycle, exports and error/recovery states.

## Inventory sources

Generate from authoritative registries wherever possible; do not maintain duplicate counts manually. Starting points at planning SHA:
- crates/app/src/toolstrip.rs: tool families, tools, shortcuts and flyout membership.
- crates/app/src/shell/panel_windows.rs, panels.rs, panels_web.rs: panel inventory, placement and rendering.
- crates/app/src/menus.rs: menus, submenus, labels, action IDs and enabled/checked state.
- crates/engine/src/catalog/: registered command catalog.
- crates/app/src/shell/: widgets, popups, dialogs, canvas UI, inspector, theme and input.
- crates/app/src/editor.rs, crates/app/src/canvas.rs, crates/vector/src/: editor and vector/path behavior.
- web/src/ and web/test.spec.ts: WASM host, browser bridge and browser workflows.
- xtask/src/: inventory, build, test, parity, corpus, scorecard and release tooling.

Recheck actual main at Phase 0. Module paths may change.

## Required inventory families

1. Application launch, startup, welcome/splash, first-run, preferences, theme and workspace persistence.
2. Every menu root, submenu and leaf, shortcut, enabled/disabled/checked state and command dispatch.
3. Toolbar, tool palette, tool groups, flyouts, active-tool indicators, options and footer controls.
4. Canvas, page/artboard, rulers, grids, guides, snapping, zoom/pan, preview modes, cursor, status and document tabs.
5. Every tool: vector, raster, selection, retouch, text, web/slice/hotspot, crop, transform, zoom, hand, color and any other current tool.
6. Every dockable panel, tab, panel body/action, header, collapsed/iconic state, resizing, scrolling and persistence.
7. Every popup, overlay, tooltip, context menu, radial/list menu, palette, file picker, modal, dialog, dropdown, color picker and confirmation.
8. Inspector/property surfaces for document, page, object, multi-selection, text, vector/path, bitmap, mask, symbol and slice.
9. New/open/recent/import/save/save-as/autosave/recovery/close/revert/duplicate/convert.
10. Export/optimization, supported formats, presets, quality/dimensions, slices, batch and packaging.
11. Vector/path operations, transforms, booleans, contours, fills, strokes, gradients, text-on-path and clipping/masking.
12. Bitmap/raster operations, brushes, selections, masks, compositing, filters, adjustments and retouch.
13. Pages, states/frames, layers, symbols, libraries, styles, swatches and reusable resources.
14. CLI, scripting, MCP, browser bridge, command palette/search and batch automation.
15. Native, WASM, PWA/WebOS claimed platform surfaces, DPI/scaling and browser lifecycle.
16. Invalid file, unsupported format, permissions, disk full, autosave failure, corruption, provider/network failure and cancellation.
17. Accessibility and input: keyboard/focus, screen readers/accessibility tree, mouse, pen, touch and high-DPI.

These are families, not a fixed count. Do not trust historical panel counts.

## Feature record

Each entry needs:
- Stable ID, e.g. UI-PANEL-LAYERS, TOOL-PATH-PEN, MENU-FILE-EXPORT-PNG, DIALOG-EXPORT.
- Family/subtype, visible name/label/aliases.
- Priority P0-P3.
- Expected outcome and normal workflow.
- Entry points: menu, toolbar, panel, command, shortcut, context menu, automation.
- Authoritative command IDs and model objects.
- Source modules/symbols and tests.
- Reference expectations with URL and checked date.
- Preconditions and state variants.
- Functional and visual acceptance IDs.
- Data integrity/persistence/export criteria.
- Accessibility/input criteria.
- Scores by rubric dimension.
- Known gaps, severity, owner, dependencies and disposition.
- Evidence receipts and exact tested SHA.
- Status: discovered, specified, queued, in-progress, failed, passed, deferred-with-reason or blocked.

## Reachability is mandatory

An engine command is not a complete UI feature. A panel registry entry is not a complete panel. A menu row that returns an unsupported message is not working unless explicitly classified as a documented gap/deferred function.

For each command:
- Determine UI reachability and entry points.
- Validate payload construction and state preconditions.
- Execute against a representative document.
- Confirm correct document changes and refusal behavior.
- Verify undo/redo, save/reopen and export where state changes.

Use existing command reachability/parity gates. Add registry-to-UI traceability so new commands cannot silently evade review.

## Inventory completeness gate

Before scoring:
- Every registered tool and panel has a stable feature ID.
- Every menu root, submenu and leaf is inventoried.
- Every dialog/popup family and concrete dialog is inventoried.
- Every engine command has a reachability disposition.
- Every format has import/export/read/write status.
- Every shortcut maps to action and focus scope.
- Dynamic/generated surfaces have an explicit discovery rule.
- No manual count is asserted without a generated receipt.

Run inventory generation twice on the same SHA and require identical canonical output. Commit snapshot and hash.

## No silent omissions

Items inaccessible due to broken code, test limits, hardware requirements or unresolved behavior remain in the inventory as blocked/evidence-gated. Missing evidence is not a pass.
