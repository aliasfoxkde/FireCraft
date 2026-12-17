# Design refactor follow-up ledger

The active visual-consistency phase is defined by [DESIGN_REFACTOR_PLAN.md](../planning/DESIGN_REFACTOR_PLAN.md). This ledger retains the additional editor and extension requests for dedicated implementation phases; it does not mark the work below complete.

## Editor interaction work

- [x] Add multi-object resize with a shared transform origin and proportional scaling options. Transform handles use the union bounds, and resizing maps every selected object in every selected layer through the same scale; the regression test verifies the gap and positions scale together.
- [x] Make selected objects immediately identifiable in Layers across all visible layers. The panel now highlights primary and cross-layer selections; the cross-layer selection regression test passes.
- [ ] Audit Pointer and Subselection behavior, cursor feedback, direct point selection, and point-selection contrast. Current branch adds distinct native cursor images and changes Subselection to switch to the path under the pointer; verify on Windows, Linux, macOS and WASM.
- [x] Fix group resize so every child uses one shared transform and preserves relative position without overlap. Shared selection bounds now drive the same transform across all selected children; the cross-layer regression test covers relative spacing.
- [ ] Audit object geometry bounds versus visual shape and transform handles, including rotated paths and ellipses.
- [ ] Research whether `.fw.png` dynamic objects can be exchanged with Fireworks while preserving editable structure; document where fidelity cannot be retained.
- [ ] Fix the popped-out main tool palette so it can be moved and restored by Reset Workspace Layout.

## Optional extension marketplace

- [ ] Design a central extension manager and a Welcome-screen entry point. All bundled extensions stay disabled until enabled by the user.
- [ ] Standardize each listing: name, concise description, platform/compatibility, data and permission summary, screenshots/examples, version, enable/disable, and reset behavior.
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
