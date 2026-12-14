# CS6 Visual Reference Notes (via local vision model)

Source: `assets/screenshots/Fireworks_Layout_Design.jpg` and
`Fireworks-Expanded_Mode.jpg`, transcribed by the local Qwen4-35B-A3B "Turbo"
vision endpoint (http://192.168.0.203:8082/v1/models). Quantized model: treat as
a guide, verify against the CS6 parity docs before changing pixels.

## Menu bar

`File Edit View Select Modify Text Commands Filters Window Help`, then hand and
magnifier icons, a zoom field (`100%`), and on the far right the workspace
dropdown (`Expanded Mode`) plus window controls.

## Main toolbar order (CS6)

1. New
2. Open
3. Save
4. Save As / Export
5. Cut
6. Copy
7. Paste
8. Paste in Place / Attributes
9. Undo
10. Redo
11. align/distribute cluster (three icons)
12. second three-icon cluster
13. two-icon cluster
14. Preview / zoom-in
15. view options dropdown

Grouped by thin separators. FireCraft's toolbar should follow this grouping:
file actions, clipboard, history, arrange/align, view/preview.

## Tools panel (CS6)

Vertical category headers, tool icons in **two columns** inside each category:

- **Select**: pointer (black/white), subselection (black/white), marquee/lasso
  selection tools.
- **Bitmap**: marquee, lasso, crop, magic wand, brush, pencil, paint bucket,
  eyedropper, smudge, blur.
- **Vector**: pen, text (T), line, rectangle, ellipse, polygon, freeform, knife.
- **Web**: slice, hotspot, plus two more web tools.
- **Colors**: stroke well, fill well, swap/ default / no-fill controls.
- **View**: hand, zoom.

FireCraft currently renders six categories in CS6 order
(`panels::tools::tests::categories_are_cs6s_six_in_order`) but must be checked
for two-column grouping, per-category tool order and the missing tools
(Smudge is absent; Freeform/Knife placement).

## Implication

The tools palette and main toolbar should be driven by one ordered table
(category -> [tool ids]) shared with the CS6 parity docs, so the layout, the
flyouts and the MCP command ids cannot drift apart.
