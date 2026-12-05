# Vector paths

FireCraft stores editable paths as ordered anchors plus incoming and outgoing cubic Bézier control
vectors. Each control vector is relative to its anchor, so moving the whole object does not change
the curve. Older `.fw.png` project payloads that have no handle field load as sharp, straight
anchors.

## Current interactions

- Choose **Pen** and click to add sharp anchors. Click the first anchor to close a contour, or press
  Enter / double-click / right-click to finish an open contour.
- Click-drag while adding an anchor to create aligned, symmetric cubic controls. The drag direction
  establishes the outgoing direction and the opposite incoming direction.
- Choose **Subselection** and drag a visible control square to adjust that incoming or outgoing
  control. Anchor movement preserves relative control vectors. Undo and redo include control edits.
- **Add Points** splits each cubic segment at its midpoint with De Casteljau subdivision; it retains
  the same geometric curve. Simplification intentionally flattens to a polyline. Reverse Path swaps
  incoming/outgoing vectors as it reverses anchor order.
- Canvas painting, hit testing, PNG rasterization, and SVG export consume the same path geometry.
  Raster and canvas renderers adaptively flatten cubics; SVG keeps cubic `C` commands.

## Current limits

- Pen drag creates symmetric handles. Independent/asymmetric handle creation and a keyboard modifier
  to break/restore handle coupling are not provided yet.
- Boolean path operations operate on flattened contours and can lose Bézier editability. Self-
  intersecting/degenerate fills are rejected instead of guessing a fill.
- Knife, join, simplify, snapping, alignment, bounds resize, and node deletion need broader curve-
  specific acceptance coverage. Raster/SVG tests cover a cubic path, but they do not establish
  parity across every export format or effect.
- Browser and native Windows/macOS interaction, zoom/high-DPI control hit testing, and a complete
  Fireworks reference comparison remain open. Do not interpret this page as full Fireworks parity.

## Evidence

Behavior regressions currently cover Pen drag creation, Subselection control dragging, undo/redo,
De Casteljau point insertion, legacy projects without handles, adaptive flattening, cubic SVG output,
and raster fill of a cubic contour. The active remaining scope is tracked as [TASK 53.4](../TASKS.md).
