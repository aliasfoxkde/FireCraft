# Design refactor follow-up ledger

The active visual-consistency phase is defined by [DESIGN_REFACTOR_PLAN.md](../planning/DESIGN_REFACTOR_PLAN.md). This ledger retains the additional editor and extension requests for dedicated implementation phases; it does not mark the work below complete.

## Editor interaction work

- [x] Add multi-object resize with a shared transform origin and proportional scaling options. Transform handles use the union bounds, and resizing maps every selected object in every selected layer through the same scale; the regression test verifies the gap and positions scale together.
- [x] Make selected objects immediately identifiable in Layers across all visible layers. The panel now highlights primary and cross-layer selections; the cross-layer selection regression test passes.
- [~] Audit Pointer and Subselection behavior, cursor feedback, direct point selection, and point-selection contrast. Native Pointer/Subselection cursors use distinct high-contrast fills; path-under-pointer and anchor-selection tests pass. Pointer mode draws visible resize and rotation handles at the same bounds used by hit testing; a rendering regression failed before the fix and passes. The user-provided Fireworks reference photos in ignored `temp/snippets/` (`IMG_20261214_072548704.jpg`, `IMG_20261214_072601156.jpg`, `IMG_20261214_072654149.jpg`, `IMG_20261214_072730956.jpg`) show a black filled Pointer cursor, white filled Subselection cursor, blue point-selection feedback, a center pivot, and a distinct cursor over a side resize handle. These are behavioral references only and are not committed. The app paints matching Pointer/Subselection and resize/rotation cursor overlays in the WASM canvas because eframe 0.38 does not implement bitmap cursors on web. The exact-source app suite passes at `ae9b4a11` (638 passed, 1 ignored), including both cursor overlay render tests. Build-matched Firefox 159/Xvfb screenshots verify the dark Pointer over a selected path, light Subselection over a path node, a blue selected anchor, and resize/rotation cursor overlays at the hit-tested handles; see [the WASM cursor captures](../audits/visual/cursor-wasm-2026-12-19/README.md). The capture wrapper now detects an unusable inherited display before starting its temporary Xvfb display. Keep this task open for Windows, Linux native, macOS, mobile-browser, rotated-object and full cursor/input matrix verification.
- [x] Fix group resize so every child uses one shared transform and preserves relative position without overlap. Shared selection bounds now drive the same transform across all selected children; the cross-layer regression test covers relative spacing.
- [~] Audit object geometry bounds versus visual shape and transform handles, including rotated paths and ellipses. Pointer selection outlines follow path, polygon, ellipse, line and rectangle contours; resize/rotation controls use the matching transform bounds. Path bounds use cubic extrema rather than control-point hulls. At `e668efa5`, non-uniform polygon resize converts its vertices to a path so the rendered contour fills the requested transform bounds; uniform resize keeps the editable polygon and updates Smart Shape metadata. Object- and app-level regressions pass, and the Linux native screenshot is recorded in [the polygon resize receipt](../audits/visual/polygon-resize-2026-12-19/README.md). Rotated paths, ellipses, pointer-drag behavior, and Windows/macOS/mobile input still need a complete geometry review.
- [ ] Research whether `.fw.png` dynamic objects can be exchanged with Fireworks while preserving editable structure; document where fidelity cannot be retained.
- [x] Fix the popped-out main tool palette so it can be moved and restored by Reset Workspace Layout. A headless UI regression drags from the actual header grip and checks the pointer delta; Reset Workspace Layout now restores the left dock and default position, with a focused reset regression.
- [x] Fix the floating main toolbar drag and reset behavior. Dragging from its grip now moves the toolbar, and Expanded Mode restores the default position and clears floating state; focused regressions cover both behaviors.
- [x] Move cross-layer multi-selection as one group. Pointer drag now applies the same movement and snapping to every selected object; a regression checks their relative spacing.

## Optional extension marketplace

- [~] Design a central extension manager and a Welcome-screen entry point. The existing manager's six utility entries default to disabled, disabled actions are blocked, and Welcome opens the manager. Lifecycle, manifest and capability work remains open; see the [phased marketplace plan](../planning/EXTENSION_MARKETPLACE_PLAN.md).
- [~] Standardize each listing: name, concise description, platform/compatibility, data and permission summary, screenshots/examples, version, enable/disable, and reset behavior. Current cards have a clearer description hierarchy, but compatibility, permissions, screenshots and persisted lifecycle are not implemented.
- [ ] Intelligence: BYOK AI and advanced features.
- [ ] Terminal: DOM, JavaScript and CLI control, with explicit capabilities for sensitive operations.
- [ ] Debugging: diagnostics, verbose logging and change tracking with redaction.
- [ ] Notebook: Jupyter-style document automation.
- [ ] Rich Text Editor: Markdown support and a path toward a Document Editor that can open FireCraft for advanced image editing.
- [ ] Sculta integration: evaluate CLI/WASM/MCP and asset/map exchange.
- [ ] Blender Connect: define reliable two-way communication for character art, sprite sheets, heat maps and depth maps.
- [ ] Validate broader extension opportunities against [Fireworks extension research](../research/FIREWORKS-EXTENSION-OPPORTUNITIES.md).

## Cross-app data transfer

- [ ] Test native copy/paste of editable vectors and text between Fireworks and FireCraft where formats permit; preserve dynamic nodes instead of silently flattening to bitmap when possible.
- [ ] Define a clear fallback when the source application or clipboard only provides rendered pixels.
