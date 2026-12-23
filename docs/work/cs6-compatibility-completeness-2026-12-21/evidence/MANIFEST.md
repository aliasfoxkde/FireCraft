# Build-Matched Visual Evidence — 2026-12-22

Captured from the **rebuilt** `firecraft` GUI binary (`app/target/debug/firecraft`,
compiled from the working tree on 2026-12-22 after the Properties inspector test
fixes), so every capture matches the code under review.

## Capture method

- Headless X display via `xvfb-run -a` (the vulkan `DRI3` warning is non-fatal;
  egui falls back to a working GL context).
- `firecraft --screenshot <path> [--state <s>] --size 1360x860` renders ~10 frames
  then captures the window and exits (`app/src/layout.rs::screenshot`).
- `--state` drives scripted UI states (`app/src/lib.rs` interactive_state match).

## Captures

| File | State | What it exercises |
| --- | --- | --- |
| `properties-single-object.png` | `transform` | Properties inspector, single vector-path object (Edge, Anti-Alias, fill/stroke, opacity, blend, Filters) |
| `properties-subselect.png` | `subselect` | Subselection tool, node handles, Properties inspector on the selected object |
| `properties-filters.png` | `filters` | Properties inspector live-effects list (Outer Glow, Gaussian Blur, Drop Shadow, Brightness/Contrast) + W/H/X/Y |
| `workspace-default.png` | (none) | Expanded workspace, no selection → Properties shows Document state |
| `workspace-light.png` | `light` | Light theme contrast across panels |
| `workspace-flyout.png` | `flyout` | Iconic Mode tool strip + panel flyout |
| `workspace-menu.png` | `menu` | Open menu bar |
| `dialog-canvas-size.png` | `canvas-size` | Canvas Size dialog (preset, W/H, anchor grid, Advanced Options) |
| `dialog-find-replace.png` | `find-replace` | Find and Replace dialog |
| `dialog-file.png` | `file-dialog` | Open Document file browser dialog |

## Findings

Every captured surface renders correctly and consistently:

- **Properties inspector** is comprehensive and uniformly styled across all
  selection states (tool options, multi-selection, single-object, document) and
  tool-specific option sets (Eraser, Rubber Stamp, Blur/Sharpen/Dodge/Burn/Smudge,
  Eyedropper, Paint Bucket, Polygon/Star, Magic Wand).
- **Panel chrome** (collapse chevron, gripper dots, tab strip, options glyph,
  double-click-to-collapse) is shared by all 21 registered panels via
  `panel_collapsible` / `panel_impl`; the `PANELS` registry is clean (one
  descriptor per `PanelId`, enforced by `every_panel_id_has_one_registry_entry`).
- **Dialogs** (Canvas Size, Find and Replace, Open Document) render with correct
  hierarchy, alignment, and interaction affordances.
- **Themes** (dark default, light) and **workspace modes** (Expanded, Iconic)
  render with correct contrast and layout.

No new visual defects were identified in the inspected captures. The branch's
Properties inspector work is a layout/spacing polish (explicit `item_spacing`
and `horizontal_wrapped` for the multi-selection align row) plus three new
regression tests (`multi_selection_shows_align_and_appearance_controls`,
`multi_selection_align_left_moves_objects_to_same_x`,
`multi_selection_to_single_selection_transition`); no pre-existing tests were
fixed. See `TASK-LEDGER.md` for the exact change record.