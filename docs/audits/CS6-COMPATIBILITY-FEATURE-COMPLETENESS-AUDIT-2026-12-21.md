# CS6 Compatibility and Feature Completeness — Source Audit

**Audit date:** 2026-12-21  
**Repository:** aliasfoxkde/FireCraft  
**Base:** main at da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba  
**Application release:** 0.4.7  
**Work branch:** work/cs6-compatibility-completeness-2026-12-21

## Executive assessment

FireCraft has substantial editor, interchange and export functionality, but internal implementation and unit tests do not yet establish feature completeness or genuine Fireworks CS6 interoperability. This phase must focus on editable document fidelity, deterministic geometry editing, complete Live Filter behavior, reliable gradients and truthful user-facing actions.

The review identified several source-confirmed issues that match the supplied screenshots and reports:

1. Delete/Backspace is routed to whole-object deletion even when Subselection anchors are selected.
2. Path-node dragging uses a snap helper that does not include object-snap targets. The richer object snapping implementation is only on whole-object movement. The general snap helper also puts canvas-center candidates inside the Snap-to-Guides condition.
3. The custom Pointer cursor renderer exists, but the Select tool does not request it. The Select path sets the default cursor, while the WASM overlay path never selects the Pointer overlay.
4. Edit → Copy HTML Code dispatches to the CSS-only clipboard method.
5. The left Tools widget shows extension-backed Notebook, Markdown, AI and Terminal controls regardless of the corresponding extension's enabled state. Some click handlers automatically enable extensions, bypassing the explicit Extensions Manager state.
6. The current gradient model/editor is more advanced than its feature guide: the guide still describes an obsolete two-endpoint model while the source contains multi-stop color and opacity tracks and multiple gradient kinds.
7. Fireworks CS6 two-way native file interoperability remains unverified. A genuine CS6 file informed important encoding fixes, but no recorded external acceptance sequence proves Fireworks opens, edits, saves and exchanges FireCraft documents correctly.
8. The supplied screenshots show the reusable color picker expanding to an unexpectedly large vertical footprint. The current popover positions itself using fixed nominal heights before rendering its full HSV/RGBA content; the exact screenshot build is unknown, so reproduce and record the exact build before marking it fixed.
9. The eyedropper is implemented in the shipped app tree and has an I shortcut, but the color popover has no direct Pick from Canvas action. This is a discoverability and contextual-workflow gap, not proof that the core sampling tool is absent.

These are the initial findings, not a declaration that all other code is sound. The rest of the task ledger is a systematic audit of every format, filter, tool, panel, command, exporter and workflow.

## Baseline and repository boundaries

- Latest main commit: da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba (release 0.4.7 documentation commit).
- Existing work branches include work/editor-correctness-stabilization-2026-12-21 and work/code-quality-security-audit-2026-12-21. This phase is isolated on its own branch. Preserve all existing branches, PRs and worktrees.
- Issue #289, “Decoding fireworks PNGs errors: Do you need real-world files?”, remains OPEN. Its latest issue text asks whether real Fireworks files are needed; the issue was reopened because the native compatibility acceptance and sample-byte checks remain incomplete.
- The repository has two source trees. The standalone app/ tree owns the shipped GUI, desktop and WASM editor. The root crates/ tree owns shared format, document, rendering, I/O and engine libraries. Fix the actual released app workflow, and modify shared crates when the contract is genuinely shared. Do not accidentally fix only crates/app while leaving app/ broken.
- Read AGENTS.md and the canonical task/docs indexes before implementation. Preserve the clean-room policy and avoid committing Adobe binaries, proprietary assets or unlicensed third-party preset content.

## Confirmed source findings

### CFC-PATH — Delete/Backspace deletes the object instead of the selected anchor

**Status:** source-confirmed command-routing defect.

Relevant source:
- app/src/layout/shortcuts.rs
- app/src/app/object.rs
- app/src/app/edit.rs
- app/src/panels/bodies.rs
- app/src/app/tests/paths.rs
- app/src/app/object_tests.rs

The shortcut matcher maps Delete and Backspace to Shortcut::Delete. Dispatch routes that to the generic edit.delete command. It does not branch on Tool::Subselect or selected_path_nodes.

A separate delete_point_from_selected_path operation exists. It resolves the nested Subselection target, validates selected indices, enforces a minimum of three anchors for closed paths and two for open paths, pushes undo, removes the selected points and corresponding handles, and clears the selected-anchor state. Existing unit tests cover deleting multiple anchors and a nested-group path. Those tests do not prove that keyboard Delete reaches the anchor operation.

Required behavior:
- Under Subselection, selected anchors are removed and the path object remains.
- Under Subselection with no selected anchors, Delete/Backspace must not delete the entire path accidentally.
- Under Pointer/Selection, Delete/Backspace continues to delete selected objects.
- Path-panel and canvas-context actions use the same command implementation.
- Handle arrays, selected indices, nested group paths, contour boundaries, undo/redo and save/reopen remain consistent.

### CFC-SNAP — Path-node dragging does not share the full object-snap target engine

**Status:** source-confirmed capability gap.

Relevant source:
- app/src/app.rs — snap_pos, pen_add_node, pointer handling, DragKind::MoveNode and DragKind::Move
- app/src/canvas.rs — canvas interaction and Smart Guides rendering
- app/src/panels/code_workspace.rs — exposed snap settings

The general snap_pos helper considers guides, canvas edges/center and grid. It does not collect object targets, despite the presence of snap_to_objects. Canvas-center candidates are currently added only inside the snap_to_guides branch, so independent center snapping is also not respected by that helper.

DragKind::MoveNode uses this general snap helper. Whole-object Move has a separate richer implementation that collects visible object bounds, centers, outline vertices and edge midpoints. These implementations have different behavior and can drift.

This explains why node editing may not snap a square corner to the shape's own geometric center or nearby geometry even though whole-object movement appears to have Smart Guides.

Required behavior:
- One shared document-space candidate engine is used by node movement and object movement.
- Candidate classes include active guides, grid intersections, canvas edges and center, other visible objects' bounds/centers/vertices/anchors/edge midpoints, and explicitly supported self-targets such as the edited object's geometric center and its other anchors.
- Never snap a node to itself; exclude moving/selected objects from external targets.
- Use screen-pixel tolerance converted through zoom, deterministic priority and tie-breaking, and visible Smart Guide feedback.
- Respect each snap toggle independently. Canvas-center snapping must not depend on Snap to Guides being on.
- Test the exact screenshot workflow: convert square to editable path, drag one corner to the geometric center, and verify a repeatable triangle with the expected coordinates.

### CFC-CURSOR — Select Pointer cursor is not connected to the custom cursor path

**Status:** source-confirmed routing inconsistency; latest screenshot requires exact-build reproduction.

Relevant source:
- app/src/cursor.rs
- app/src/canvas.rs
- docs/tasks/REPOSITORY-QUALITY-TASKS.md — QP-6.4
- docs/audits/visual/current-wasm-2026-12-19/README.md

CursorOverlay supports Pointer, Subselect, Resize and Rotate; paint_overlay has an implementation for Pointer. The Select branch in the canvas interaction path instead calls set_cursor_icon(Default) and never assigns CursorOverlay::Pointer. The native image helper supports Tool::Select but the active Select branch does not request it. On WASM the Select branch likewise does not select the Pointer overlay.

Existing cursor tests prove the painter can render cursor shapes. Earlier WASM screenshots prove a previous build showed pointer/subselection states; neither proves current exact-head correctness across native and browser platforms.

Required behavior:
- Route Select through the intended custom Pointer image/overlay on every supported platform.
- Verify Subselect, path-node hover/selection, rotation, resize, gradient handles, hand/pan, brush/eraser, Pen and non-canvas states.
- Ensure cursor state resets on canvas exit, tool change, pointer release, focus loss, modal display and extension/tool disable.
- Validate physical hotspot and visual location at multiple DPI and browser zoom values.

### CFC-CODE — Copy HTML Code copies CSS only

**Status:** source-confirmed command/label mismatch.

Relevant source:
- app/src/menus.rs — Edit → Copy HTML Code
- app/src/app/object.rs — copy_selected_css
- app/src/formats.rs — generate_css_for_object, export_svg and export_html_with_options
- app/src/canvas.rs — canvas context menu

The Copy HTML Code menu action invokes app.copy_selected_css(). That method generates a CSS rule for selected_object() and copies it. It does not generate HTML markup. It also targets one selected object rather than defining a clear multi-selection contract.

The current CSS generator emits a limited subset of object appearance: position, bounds, solid fill/stroke, basic corner/ellipse radius, opacity and a small subset of effects. A full-document HTML exporter is a separate workflow; it does not satisfy Copy HTML for a selected element.

Required behavior:
- Separate Copy HTML and Copy CSS commands and labels.
- Define selected-single and selected-multiple output.
- HTML output must include correct escaped markup, stable class/ID naming and all required markup.
- CSS output must include all supported layout, fill/gradient, border, opacity, typography and supported effect properties.
- Unsupported or lossy cases must be surfaced honestly; do not silently claim full fidelity.
- Clipboard failures must be reported and success state must only follow a completed copy.
- Include regression coverage for Unicode, quotes, angle brackets, unusual object names, empty selections, groups and duplicate names.

### CFC-EXT — Extension-backed Tools widget buttons ignore extension enabled state

**Status:** source-confirmed visibility and lifecycle defect.

Relevant source:
- app/src/panels/tools.rs
- app/src/panels/code_workspace.rs
- app/src/panels/mod.rs
- app/src/app.rs

The bottom sections of the left Tools widget are appended unconditionally after the normal static tool sections. The Code row always shows Notebook and Markdown Editor. The AI row always shows AI Chat, Memory, AI Image Tools and Terminal.

The extension manager's bundled extension entries start disabled. Current IDs include core.intelligence, core.notebook, core.terminal and core.debug. The Tools widget does not consistently consult extension_enabled before rendering the corresponding controls. Memory and Terminal click handlers call set_extension_enabled(..., true), automatically enabling those extensions instead of honoring the explicit user choice in Extensions Manager. Notebook and Markdown Editor are also always shown; Markdown currently has no matching extension entry.

Required behavior:
- Define an explicit provider mapping for every extension-backed Tools widget control.
- At minimum: Notebook → core.notebook; Terminal → core.terminal; AI Chat, Memory and AI Image Tools → core.intelligence. Give Markdown Editor a deliberate provider (for example a new core.markdown extension) or remove the control from the extension-only section until it has an explicit provider.
- Only render extension-backed controls when the provider is installed, enabled and available for the current platform/session. Disabled means hidden, not merely dimmed.
- Clicking a tool must never silently enable its extension. Enable/disable is controlled by Extensions Manager or an explicit install/enable workflow.
- When an extension is disabled while its panel or tool is active, close or safely deactivate the dependent UI, return focus/tool state to a valid core tool, clear flyouts and prevent stale commands.
- Shortcuts, menu rows, command palette entries and MCP actions must obey the same enablement contract.
- Add tests proving all extension-backed buttons are absent by default, appear after explicit enablement, disappear after disablement, and cannot be invoked through stale paths.

### CFC-GRAD — Gradient model/editor documentation is stale and full parity is unproven

**Status:** documentation mismatch confirmed; feature completeness requires renderer and compatibility tests.

Relevant source:
- app/src/doc/gradient.rs
- app/src/panels/properties.rs
- app/src/formats/fw_adapter.rs
- app/src/formats.rs
- docs/features/gradients.md

The current model supports 14 GradientKind values, up to 12 color stops and up to 8 independent opacity stops. The Properties editor has a gradient-kind dropdown, separate color and opacity tracks, click-to-add, drag-to-reposition, drag-away-to-remove, reverse, position editing and preset selection. The current hard-coded preset set contains ten examples: Black & White, Sunset, Ocean, Chrome, Gold, Rainbow, Radial Spotlight, Satin Silk, Neon Pulse and Transparent Fade.

The feature guide still describes a two-endpoint-only model and says that a per-fill gradient kind and intermediate stops are absent. That is stale. Correct the documentation only after confirming exact current behavior and adding feature evidence.

This existing implementation does not establish parity for every kind. Each kind must be checked in canvas rendering, selection interaction, transforms, native conversion, SVG/CSS export and raster export. Names must not imply a Fireworks gradient type is implemented when the sampling algorithm is only an approximation.

### CFC-FW — Fireworks PNG native interoperability is internally advanced but externally unverified

**Status:** high risk; external acceptance pending.

Relevant source and documentation:
- docs/features/native-fireworks-interop.md
- docs/planning/NATIVE-FIREWORKS-INTEROP-PLAN-2026-12.md
- docs/planning/NATIVE-FIREWORKS-INTEROP-REFERENCES-2026-12.md
- docs/planning/CS6-NATIVE-VERIFICATION-HANDOFF-2026-12-20.md
- docs/research/fireworks-png-nodes.md
- docs/research/fw-code-notes.md
- app/src/formats/fw_adapter.rs
- app/src/formats.rs
- crates/io/src/fireworks.rs
- crates/doc/src/fwmap/
- crates/fwpng/src/

A genuine Adobe Fireworks CS6 sample was used for Gate 0 work. Existing records identify corrections involving the MKBv header/version, BGCi transparent values, the fresh-save mkBF chunk, Fireworks chunks before IDAT, and ARGB channel ordering. Preserve those changes and their references.

The repository's own parser/writer/round-trip tests are not sufficient to prove Adobe interoperability. The current native feature documentation explicitly says external Adobe compatibility is unverified. Issue #289 remains open.

Known fidelity boundaries that require a fresh exact-head source review include:
- Native Live Filter EFLv values may be retained opaquely without being reconstructed as editable and correctly rendered typed effects.
- Native paths may contain multiple contours while parts of the app projection have historically exposed only one contour.
- Rich text may contain several styled runs while parts of the app projection have historically flattened them.
- Fireworks gradient families may not map one-to-one to the current FireCraft representation.
- Legacy tile banks and other unsupported encodings may be preserved without being editable.
- Smart-shape parameters, text paragraph/run data, holes, intrinsic versus displayed bitmap geometry, layer/page flags, slice behaviors, symbols and unsupported blend values require field-by-field verification.

Do not assume the historical findings are all still present or all fixed. Re-read each adapter mapping and its current tests on this branch's exact head.

Required external acceptance:
1. Open a genuine CS6-authored file in FireCraft.
2. Inspect and compare layers, object order, geometry, styles, text, filters, gradients, masks, symbols, slices and behaviors.
3. Save an untouched copy and a deliberately edited copy from FireCraft.
4. Open both in Fireworks CS6. Confirm no open errors and confirm objects remain editable.
5. Edit and save in Fireworks CS6, then reopen in FireCraft.
6. Compare visual output and inspect native chunk/node changes.
7. Record exact app build, fixture hash, test steps, screenshots, results and known limitations.

## Screenshot-informed UI/UX findings

### CFC-COLOR — Expanded color picker grows beyond its intended footprint

**Status:** VISUAL-OBSERVED in the supplied screenshots; source-supported cause; exact-build reproduction pending.

Relevant source: `app/src/panels/mod.rs::cs6_color_button`.

The compact screenshot shows the palette, HEX/RGB and opacity controls. The expanded screenshot shows the wheel toggle adding the full HSV/RGBA selector and making the popup unexpectedly tall. The source calculates popup placement with fixed nominal heights of 274px/430px before rendering the actual contents. The expanded branch then renders egui's full color picker after the existing controls and does not provide a viewport-bounded internal scroll region. The likely geometry mismatch is source-supported; the screenshots do not identify the exact application SHA, viewport, platform or zoom.

Required behavior:
- Position using the actual or explicitly constrained rendered size, not a guessed constant.
- Keep the popup anchored to its swatch and fully within the usable viewport.
- If expanded content cannot fit, constrain and scroll it or use a deliberate compact/advanced layout. Do not clip fields, overlap unrelated controls, or grow off-screen.
- Retain palette, HEX, RGB, alpha, transparency, copy and hover-preview semantics.
- Verify all reusable color-well call sites, all four viewport edges, resize/re-dock, themes, native and WASM.
- Add screenshot and interaction regression evidence for compact and expanded states.

### CFC-EYE — Contextual eyedropper action is missing from the color popover

**Status:** SOURCE-CONFIRMED discoverability gap.

The shipped `app/` source already contains `Tool::Picker`, shows it in the Colors tool group as “Color Picker / Eyedropper (I)”, maps `I` to the tool, previews the sampled color on canvas, supports Shift-to-Stroke and tests bitmap sampling. Do not create a duplicate eyedropper implementation or report the core tool as absent.

The screenshot's color popover has no direct Pick from Canvas control. Add a contextual action for color-well targets where it can update the exact field that opened the popover. Preserve the previous tool and target context on cancel/complete. Keep existing global Picker behavior intact. Audit actual rail visibility/discoverability at normal and compact tool-rail heights.

Detailed UI inspection and acceptance matrix: [UI Interaction and Visual Quality Audit](UI-INTERACTION-AND-VISUAL-QUALITY-AUDIT-2026-12-21.md).

### CFC-UI — Product-wide visual/interaction audit is a mandatory work phase

The initial plan listed broad UI concerns but did not require a complete rendered-surface inventory, screenshot matrix, reusable popover geometry tests, control/action contract review, or a fresh independent acceptance pass. Add these as mandatory work, not optional polish. The UI review must follow `docs/DESIGN.md`, inspect the shipped `app/` tree, and produce build-matched evidence across native and WASM layouts. An independent reviewer must repeat key workflows after implementation so obvious UI defects do not depend on the user finding them.

## Workspace/window polish review

A user-provided 2048 × 735 desktop screenshot shows FireCraft with its panels and utility windows deliberately opened for visual review. User clarification: panel density is not inherently the problem; improve positioning, spacing, alignment, proportions and presentation while retaining the open panel set.

Do not treat the all-panels-visible state as a defect or solve the review by hiding, collapsing or removing panels. Audit the workspace and panel system as a whole using [Workspace, Panel, Floating Window and Dialog Polish Audit](WORKSPACE-PANEL-WINDOW-DIALOG-POLISH-AUDIT-2026-12-21.md). Include floating group geometry, docked/floating parity, title-bar controls, tabs, panel content alignment, Properties, utility windows, modal dialog layout and workspace persistence.

Source review identifies hard-coded initial coordinates/sizes in `app/src/app.rs::default_panel_groups`, `dual_column_groups` and `all_panels_floating_groups`; movable/snap rendering in `app/src/layout.rs`; and a fixed-width shared modal builder in `app/src/dialogs/mod.rs`. These are review targets for viewport behavior, not presumed defects. Confirm each concern with real builds and interactive evidence before changing it.

## Cross-feature risk register

| Area | Required review | Principal risk |
|---|---|---|
| Native model | Every page/layer/object/property mapping in both directions | Silent data loss |
| PNG container | Signature, chunk order/length/CRC, compression, ancillary chunks, malformed input, limits | File rejection/corruption |
| Native trees | Unknown nodes, ordering, text, paths, filters, masks, symbols and metadata | Lost editability or stale source data |
| Gradients | Family, stops, alpha, interpolation, geometry, transforms and exports | Visual/semantic drift |
| Live Filters | CS6 filter catalog, typed values, order, enable state, supported object types | Appearance/editability mismatch |
| Geometry | Anchor selection/deletion, handles, nested groups, multiple contours, undo | Wrong-object mutation |
| Snapping | Shared target collection, zoom tolerance, priorities and visible guides | Precision-workflow failure |
| Cursor | Platform-specific custom images/overlays, hotspot, state lifecycle | Misleading interaction feedback |
| Extensions | Provider mapping, visibility, lifecycle, command gating and platform support | Disabled capabilities remain exposed |
| Clipboard/web code | HTML/CSS/SVG validity, escaping, multi-selection and unsupported properties | Invalid or misleading snippets |
| Rendering/export | Canvas parity with SVG, HTML, PNG and other supported formats | Export differs from canvas |
| Commands/menus | Label, shortcut, enablement, callback, undo and status | Dead/misleading controls |
| Persistence | Legacy open/save, autosave, recovery, undo/redo, version changes | Data loss |
| Maintainability | Duplicate logic, source boundaries, dead code, dependencies and oversized modules | Regression and high maintenance cost |
| Platform support | Windows/Linux desktop, supported browsers/WASM, DPI and input modes | Platform-specific failure |
| Color picker and eyedropper | Real popup bounds, viewport placement, all color-well contexts, sampling target and tool discoverability | Oversized/off-screen picker or wrong-target sampling |
| UI consistency | Shared design tokens, component states, labels/actions, screenshot evidence and independent user-flow review | Visually inconsistent or misleading interface |

## Evidence status vocabulary

- NOT ASSESSED — not yet inspected or executed.
- CONFIRMED — reproduced on the exact baseline or directly established by source plus a failing test.
- FIXED — code change and regression test pass on the exact new SHA; visual changes also have build-matched screenshots.
- INTERNALLY VERIFIED — parser/writer/renderer tests pass, but no Adobe result exists.
- CS6 VERIFIED — actual Adobe Fireworks CS6 open/edit/save/reopen evidence exists in the stated direction.
- PARTIAL — exact supported and unsupported cases are documented.
- NOT REPRODUCED — the recorded reproduction was attempted on the exact build and did not occur.
- BLOCKED — a named external dependency is unavailable.
- VISUAL-OBSERVED — present in supplied visual evidence, but exact build metadata or reproduction is not yet available.

Do not mark screenshots or features PASS from implementation presence alone. Do not use FireCraft-generated fixtures as genuine CS6 files. Keep proprietary Adobe samples outside the repository or in approved private storage; commit hashes, metadata, test descriptions and legally shareable evidence only.

## Reference index

- CS6 parity matrix: docs/CS6-PARITY.md
- Native interoperability: docs/features/native-fireworks-interop.md
- Canonical-model migration: docs/planning/CANONICAL-DOCUMENT-MODEL-MIGRATION-PLAN-2026-12-19.md
- Native node dictionary: docs/research/fireworks-png-nodes.md
- ColorZilla reference and clean-room feature mapping: docs/research/COLORZILLA-GRADIENT-EDITOR-REFERENCE-2026-12-21.md
- Existing per-feature evidence program: docs/planning/v1-quality-program/
- Existing repository-wide quality ledger: docs/tasks/REPOSITORY-QUALITY-TASKS.md
- UI interaction and visual quality audit: docs/audits/UI-INTERACTION-AND-VISUAL-QUALITY-AUDIT-2026-12-21.md
