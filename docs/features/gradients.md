# Gradients

FireCraft currently supports two kinds of gradient behavior: a two-color gradient fill attached to
a shape, and a standalone gradient object that can be linear or radial. Both use the active fill and
stroke colors when created. The fill direction can be edited on the canvas; the standalone object
has a radial toggle in Properties.

## Add and edit a shape gradient

1. Select a filled shape.
2. In the bottom **Properties** panel, choose **+ Gradient**. FireCraft uses the shape's current
   fill and stroke colors as the two endpoints.
3. Select either endpoint color in Properties to open the palette. Set its color through the swatches
   or the HEX/RGB fields; the color editor also exposes opacity.
4. Press **G** to select the Gradient tool. FireCraft shows the endpoint handles on the selected
   shape.
5. Drag either endpoint to change the gradient direction. The status bar reports **Gradient
   direction updated**; Undo restores the prior axis.
6. Choose **Remove** beside the gradient colors to return the shape to a flat fill.

The 0.3.13 live browser pass exercised these steps on a Star at 800×600. The [receipt](../archive/reports/browser-release-v0.3.13-hill-climb-2026-11-28.md)
contains captures of the two-color fill, handles, changed direction, and color editor. That run did
not export the gradient artwork; code-level renderer/export tests are separate evidence.

## Create a standalone gradient object

Select the **Gradient** tool from the Colors group and drag on an empty canvas area. The object uses
the active fill/stroke colors. Select the created object and use **Radial Gradient** in Properties
to switch its shape between linear and radial rendering.

## Current limits

- A shape gradient has exactly two color endpoints. Users cannot add, remove, reorder, or position
  intermediate color/opacity stops.
- Shape fills do not yet offer a linear/radial type selector. The radial control currently applies
  to standalone Gradient objects.
- The canvas exposes only start/end axis handles. Midpoint, width, rotate, skew, and keyboard
  constrained fill controls are not implemented.
- A two-color shape fill and the standalone Gradient object have different edit controls; their
  behavior should not be described as full Fireworks gradient parity.
- The live browser pass verified visible editing only. Save/reopen and every export format still
  need end-to-end visual comparison.

See [Canvas Tools and Effects Plan](../planning/CANVAS-TOOLS-AND-EFFECTS-PLAN.md) and task [37.3](../archive/tasks/phase-37-tool-navigation.md)
for the planned multi-stop model and acceptance criteria.
