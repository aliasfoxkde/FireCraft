# Path and Vector Tools Deep Audit

## Priority

Path/vector editing is a core Fireworks workflow and has been explicitly reported broken. Treat this as P0/P1, not routine polish. No path UI or command can pass based on compilation or an isolated geometry unit test.

## Establish expected behavior

Read in full:
- Current docs/CS6-PARITY.md vector/path sections.
- Relevant path decisions, including path booleans, web point append, convert-to-paths and newer vector decisions.
- docs/research/Fireworks.md, fw-ui-evidence.md, fireworks-cs6-behavior-audit.md and applicable reference docs.
- crates/vector/src/, crates/engine/src/catalog/path.rs, crates/app/src/canvas.rs, editor.rs, toolstrip.rs, shell/canvas_ui.rs and path inspectors/panels.
- Existing path/vector interaction, serialization, rendering and export tests.

Establish expected behavior from clean-room notes, public docs, user-approved observations, VectorCraft/PhotoCraft where relevant. Record disagreements and chosen FireCraft contract. Do not copy Adobe code, proprietary resources or reverse-engineered source.

## Required functional cases

### Path creation
- Select Pen/Path through every supported entry point.
- Click to add anchors and create straight segments.
- Click-drag to create Bézier handles/tangents.
- Continue from existing endpoint where supported.
- Close path by targeting start anchor; distinguish closure from nearby new point.
- Create open/closed paths.
- Paths with 2, 3 and many points; repeated, near-coincident points and degenerate handles.
- Constrain angles with modifiers; verify snapping increment against contract.
- Snap to grid/guides/objects without corrupting geometry.
- Correct pointer mapping under zoom, pan, DPI and viewport scaling.

### Node and handle editing
- Select whole path and direct-select nodes.
- Move anchor while preserving expected handles.
- Move incoming/outgoing handles independently and symmetrically where appropriate.
- Convert corner/smooth/symmetric points where supported.
- Insert anchor at correct projected/nearest point.
- Delete anchor with endpoint/minimum-point rules.
- Close/open, join/split where supported.
- Box-select/multi-select nodes.
- Drag handle while modifiers change.
- Verify cursor, hover, selection and handle hit targets.

### Transform and selection
- Move, scale, rotate, skew and numeric transforms.
- Selection bounds agree with rendered geometry and transform origin.
- Preserve nodes/handles under transform.
- Group/ungroup and arrange paths.
- Copy/cut/paste/duplicate/clone and cross-document actions.
- Align/distribute and boolean selection rules.
- Paths inside groups/symbols/masks and locked/hidden layers.

### Shape and appearance
- Fill/stroke, color, opacity, width, cap, join, miter, dash, alignment and gradient.
- Open paths must not receive invalid fills; closed-path fill renders/exports predictably.
- Stroke/fill order and bounds consistent.
- Boolean union/subtract/intersect/exclude, offset, simplify, split, knife, flatten and convert-to-path only where implemented.
- Self-intersecting, near-collinear, tiny/huge, reversed-winding and nested contours.
- No NaN/Infinity, inverted empty geometry, lost segments or invalid serialization.

### Lifecycle
- One logical undo/redo per user action.
- Cancel/Escape without ghost nodes/partial mutation.
- Tool switch mid-path follows defined contract.
- Save/reopen Fireworks PNG preserves geometry/handles.
- SVG/raster exports match expected render.
- Zoom/pan while editing preserves correct coordinate space.
- Selection/layers/pages/states remain correct.

## Real-app scenarios

Fixtures: simple open polyline; closed polygon; smooth cubic with asymmetrical handles; mixed corner/smooth path; self-intersection/boolean shapes; styled/transformed path; nested layers/groups/symbols; large node-count and tiny geometry.

For each:
1. Record source SHA/build.
2. Capture starting state.
3. Execute with Antigravity/native UI or Playwright/WASM.
4. Capture canvas and selection/panel state.
5. Inspect actual model/serialized file/export render.
6. Compare expected result.
7. Undo/redo.
8. Save/reopen.

## Required test layers

- Geometry/unit/property tests.
- Engine command integration tests.
- Native editor interaction tests for tool/pointer dispatch.
- Browser E2E for WASM pointer/touch/focus/coordinates.
- Round-trip save/reopen and export tests.
- Golden render or independent numeric comparison where useful.
- Fuzz/property tests for degeneracy/hostile/malformed path data.
- Mutation analysis for path decision branches.

A passing geometry test does not prove Pen wiring. A successful click sequence does not prove the geometry. Require both.

## P0 stop conditions

Do not score/close a path case if expected geometry differs; pointer mapping fails after zoom/pan/DPI; handles jump/reverse/disappear; undo fragments incorrectly; save/reopen/export changes shape; modifiers are misleading; cancel/context menu creates a stray edit; or native and WASM behavior diverge without documented platform contract.
