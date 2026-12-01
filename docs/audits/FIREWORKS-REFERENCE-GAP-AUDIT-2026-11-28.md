# Fireworks reference gap audit — 2026-11-28

This is a scoped comparison of FireCraft's currently implemented editor shell against Adobe's
archived Fireworks CS6 guide. It is not a claim of feature parity. The guide is used to identify
workflow expectations; implementation status below is based on the FireCraft source and tests on
the current branch.

Reference: [Adobe Fireworks CS6 Help PDF](https://help.adobe.com/archive/en/fireworks/cs6/fireworks_reference.pdf).

## Observed expectations in Fireworks

- The Tools panel has six labeled categories: Select, Bitmap, Vector, Web, Colors, and View.
- Related tools are grouped and expose a corner marker. The Pen group can contain multiple path
  tools, and its flyout shows icons, names, and shortcuts.
- The Property Inspector is context-sensitive: it shows document properties, current-tool options,
  or selected-object properties. It is docked at the bottom by default and can be resized or
  collapsed.
- The Pen places corner anchors with clicks and curve anchors with click-drag. The Subselection
  tool edits anchors and handles. Fireworks also supports closing paths, open paths, and converting
  corner/curve points.
- Panels can be dragged out of a group to float independently. Floating groups can be stacked and
  resized; the Property Inspector can be undocked.
- Text controls include family and style, size, kerning, spacing, color, leading, and baseline shift;
  typeface can be changed from the Text menu or Property Inspector.

The guide's workspace, tool-group, Properties Inspector, Pen, and text sections are the evidence for
these expectations. Its exact screenshots and instructions can vary by platform/version.

## FireCraft state on this branch

| Area | Implemented and evidenced | Known gap / acceptance still needed |
|---|---|---|
| Tools categories | Six categories are present and labeled. A regression verifies Pencil, Color Picker, Paint Bucket, and Gradient are separate direct controls. | The full tool matrix still lacks end-to-end behavior checks; some entries are partial or approximations. Review every flyout, shortcut, disabled state, undo path, and output. |
| Pen and paths | Clicks create corner anchors; drag creates symmetric cubic handles; Subselection moves anchors and individual controls; undo/redo includes control edits. Legacy paths load sharp. Shared adaptive flattening serves canvas, hit testing, and raster output; SVG keeps cubic commands. De Casteljau point insertion retains curve geometry. Focused regressions cover these behaviors. | Asymmetric creation/modifier coupling, save/reopen of a live curve, live browser/native curves, booleans/knife curve fidelity, transform and format matrices, and full CS6 comparison remain open. See [Vector Paths](../features/vector-paths.md) and task 53.4. |
| Properties | The bottom inspector exposes document, selected-object, Auto Shape, gradient and some live-filter controls. Unit tests cover selected-shape rows and selected filter/gradient mutations. | No complete object/tool-to-control inventory; raster, text, path, slice, symbol, multi-selection, undo, rendering and export behavior are not comprehensively proven. See task 53.7. |
| Text menu | Font family/size lists, bold, italic, text-to-path, and spelling entry points exist. | No kerning, leading, baseline shift or full paragraph/style model. The current family/size submenus have not received a keyboard, selection-state, or live visual audit. See task 53.6. |
| Docking and popouts | FireCraft supports in-workspace floating areas and native detached canvas viewports; the floating Tools palette now wraps its content in the UI harness. | Floating tool/panel areas still live inside the root app viewport; they cannot leave the app window as independent desktop panels. Browser WASM cannot provide OS-native windows. See task 53.8. |
| File operations | Open/Import/Save/Export use the same in-app file browser. New regressions cover a stable common width across all four modes and resize/visibility behavior. | The OS-level file chooser is not used; native platform and browser workflows still need interactive acceptance for each operation and mode-specific options. |

## Source and verification boundaries

- Adobe guide lines on this audit date describe six categories and context-sensitive tool/object
  properties; see [official workspace/tool reference](https://help.adobe.com/archive/en/fireworks/cs6/fireworks_reference.pdf).
- The former straight-anchor gap is addressed by `PathHandles`, Pen drag routing, and shared curve
  geometry. Current focused tests prove those specific native-state/model/render/export seams, not
  the complete path workflow or Fireworks parity.
- Headless egui tests prove state changes at the tested seam. They do not establish native OS
  clipboard integration, cross-platform GUI behavior, or full Fireworks parity.
- This file should be revised only when new implementation and behavior evidence changes the table.
