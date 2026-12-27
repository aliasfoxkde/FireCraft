# Vector Precision and Path Editing

**Level:** Intermediate · **Evidence:** Draft; verify on the exact candidate build.

![FireCraft vector workspace and shape tools](../../../assets/screenshots/04-tool-rectangle.png)

## Outcome

Create precise vector geometry and reshape Bézier paths while keeping the source editable.

1. Create a new document and select an appropriate page size.
2. Draw a rectangle or ellipse; inspect dimensions, fill and stroke in Properties.
3. Use Pen: click for corner nodes and click-drag for curve handles.
4. Switch to Subselect to move anchors and adjust incoming/outgoing handles.
5. Transform the path, then inspect it at high zoom and final output size.
6. Duplicate the source before destructive Path operations. Test the available join/boolean/simplify actions.
7. Undo/redo, save, reopen and compare the rendered geometry.

Check path handles after transforms, stroke alignment, fill boundaries and SVG export. Note flattened or unsupported features.

**Related:** [All Tools](../features/TOOLS-REFERENCE.md) · [Vector Paths](../features/vector-paths.md) · [Gradients](../features/gradients.md) · [Usage](../USAGE.md)
