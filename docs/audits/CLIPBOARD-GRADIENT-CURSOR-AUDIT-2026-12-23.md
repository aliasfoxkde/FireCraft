# Clipboard, Gradient Editor and Cursor Accuracy Audit

**Audit date:** 2026-12-23  
**Source baseline:** main at da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba  
**Review evidence:** user-provided Subselection cursor close-up and Gradient Editor screenshot. App build/runtime/scale metadata are not present in the captures.  
**Scope:** standalone native and WASM editor in app/; clipboard interoperability, SVG gradient export/import, cursor geometry/hit testing, gradient-stop interaction and reusable color-picker popovers.

## Executive summary

Three user workflows have source-backed causes:

1. **Copy/paste between separate FireCraft instances is raster-only.** Regular Ctrl+C retains rich objects only in the current process, but publishes a flattened image to the OS/browser clipboard. A second FireCraft process/tab cannot access the first process's local clipboard_set and therefore pastes a Bitmap object.
2. **The separate SVG copy/export path is itself lossy for gradients.** formats::object_gradient_svg emits a two-stop linearGradient and ignores the real multi-stop array, opacity stops and GradientKind. Switching regular Copy to SVG alone would not preserve the gradient editor state.
3. **Gradient stop double-click is not implemented.** The color-stop track supports single-click selection/addition and drag movement/deletion, but does not handle double_clicked(). The selected-stop row uses the general color picker, whose HSV/RGBA mode is appended inline and whose overall popover uses fixed 274/430 px height estimates.

The Subselection cursor screenshot shows a visual artifact and the user reports pointer imprecision. Source uses two different cursor implementations: a native 16×21 CustomCursorImage and a WASM-painted overlay. The current tests verify basic contrast, not pixel geometry, hotspot alignment or target accuracy. This remains a visual-observed issue until reproduced on a known build.

## 1. Clipboard: separate FireCraft instances lose editability

### CLIP-001 — Regular Copy publishes only a flattened image

**Severity:** P0 for the reported cross-instance workflow.  
**Status:** SOURCE-CONFIRMED.

Source: app/src/app/edit.rs, copy_selected_with_result.

- Selected objects are cloned into process-local clipboard_set and clipboard.
- The selection is rasterized through copied_objects_to_rgba.
- Native builds call arboard::Clipboard::set_image.
- WASM encodes PNG and calls copy_browser_png, which writes an image/png ClipboardItem.
- The copy status explicitly identifies the external clipboard as a flattened bitmap.

The process-local object list is unavailable to a second process/tab. Regular Copy is therefore raster-only across instances today.

### CLIP-002 — Paste currently prefers raster over structured representations

**Severity:** P0 when multi-format publication is introduced.  
**Status:** SOURCE-CONFIRMED.

Native paste_with_text obtains native_image first. paste_from_clipboard_sources immediately inserts the image and returns before considering native text. The WASM bridge checks non-SVG image/* first and returns FIRECRAFT_IMAGE; image/svg+xml is checked only afterward.

Publishing SVG and PNG together without changing read precedence would still produce a bitmap.

Required paste priority:
1. Valid FireCraft-private structured payload.
2. Valid/importable image/svg+xml.
3. Supported raster image.
4. Plain text/path fallback.

Invalid structured data must fall through to SVG or PNG safely. Existing screenshot and copied-raster paste must continue to produce Bitmap objects.

### CLIP-003 — Multi-format clipboard contract

Normal Copy/Cut should publish multiple representations for the same selection:

- **FireCraft-private structured data:** versioned and validated. Preserve selected objects and editable supported model state, including GradientFill stops, opacity stops, kind, axis/third position, groups, path handles/holes, effects, symbols and resources required by the selection. Reuse existing serialized document/model types if safe; do not create a second incompatible object model.
- **Standard SVG:** interoperable vector representation for features the SVG format can express.
- **PNG:** compatibility fallback for applications that only accept images.

The native clipboard backend must publish these formats simultaneously. arboard::set_image alone does not satisfy the contract. Evaluate maintained multi-format clipboard support or narrow platform adapters for Windows, macOS and Linux. Do not ship three unrelated implementations unless the existing backend cannot expose the required formats.

For WASM, use multi-representation ClipboardItem where supported. Verify permissions, secure-context requirements, MIME restrictions and browser support. Do not expose private JSON as ordinary visible text if that would paste garbage into external text editors.

The private payload is untrusted input: version, size, schema, nesting, object count, image dimensions, IDs and symbol references require validation.

### CLIP-004 — Selection and paste semantics

- Copy selections across primary and extra layers in deterministic order.
- Preserve relative placement as one cohesive set and retain required symbol/resource closure.
- Paste must select the pasted object set and create one undo step.
- Cut must safely publish before deleting; failure must never silently destroy source content.
- Report the representation actually used: editable FireCraft objects, SVG vectors or raster bitmap.
- A stale process-local clipboard_set must not override a newer unrelated OS clipboard payload.

## 2. SVG export and gradient fidelity

### GRAD-001 — SVG export drops most editable gradient state

**Severity:** P0 for editable gradient interchange.  
**Status:** SOURCE-CONFIRMED.

The GradientFill model contains 14 GradientKind variants, up to 12 color stops, up to 8 opacity stops, normalized axis endpoints, optional third position and preserved native gradient data.

formats::object_gradient_svg currently always emits a linearGradient with only gradient.start and gradient.end at 0% and 100%. It ignores the active stop arrays, opacity ramp, kind and optional third handle. A plausible-looking exported gradient is not necessarily the gradient the user edited.

Required behavior:
- For SVG linear gradients, export every active color stop with its real offset, color and alpha. Represent the independent opacity ramp using stop-opacity only where the result is equivalent.
- Preserve user-space axis geometry and object bounds.
- Map standard radial gradients only where FireCraft geometry is representable, including focal/third point when supported.
- Do not silently map FireCraft-only gradient kinds to generic linear and claim fidelity.
- Preserve all 14 kinds through FireCraft-private clipboard data. For external SVG, report any approximation or use a documented raster fallback for the affected object.
- Keep SVG gradient IDs unique across selected objects and groups.
- Import all emitted color and opacity stops back into editable GradientFill data.

### GRAD-002 — Round-trip test coverage

Create minimal fixtures for:
- Two, three and maximum color stops.
- Non-uniform offsets and normalized duplicate/near-duplicate offsets.
- Independent opacity stops at zero, partial and full opacity.
- Linear and radial gradients plus all custom FireCraft kinds.
- Non-default angle/axis, out-of-bounds axis values and optional third point.
- Multiple gradient-filled objects in one selection, including unique SVG IDs.
- Nested groups and selections spanning layers.

For standard SVG-compatible gradients, compare stop values and canvas appearance after import. For FireCraft-only gradient kinds, verify the private payload is exact and external fallback is honestly reported.

## 3. Gradient Editor interaction and color-picker flow

### GRAD-003 — Double-click on color-stop markers is missing

**Severity:** P1 usability gap.  
**Status:** SOURCE-CONFIRMED.

app/src/panels/properties.rs, show_gradient_editor_popover allocates one Sense::click_and_drag response for the color track. It handles single-click selection/addition and drag movement/deletion, but does not handle double_clicked().

Required behavior:
- Single-click a visible color pin selects that exact stop.
- Double-click a color pin selects it and opens/focuses its color editor immediately.
- The second click must not add another stop.
- Stop identity remains stable when offsets are normalized/reordered.
- Double-clicking an opacity pin selects/focuses opacity controls, never the color editor.
- Preserve empty-track click-to-add, drag-to-move, drag-off-to-delete, Add/Remove, reverse, position, angle and undo semantics.

### GRAD-004 — Advanced color picker disrupts the parent popover layout

**Severity:** P1 visual/interaction defect.  
**Status:** SOURCE-CONFIRMED layout policy; the screenshot shows the reported visual result.

app/src/panels/mod.rs, cs6_color_button opens a separate foreground egui Area. Its popup height is estimated as 274 px compact or 430 px expanded. HSV/RGBA is appended inline after the palette, HEX/RGB and opacity rows. Position is selected using the guessed height, below the swatch when there is room or above otherwise.

Inside the Gradient Editor selected-stop row, the reused color button opens a second popup. The advanced picker is therefore a nested, independently sized overlay with no dedicated contained subview. It can appear below the gradient editor, overlap other UI or clip when the full estimated height does not fit.

Required behavior:
- The compact picker opens adjacent to the selected stop swatch.
- Advanced HSV/RGBA opens as a bounded overlay/sidecar or replaces content in the same bounded picker surface.
- It must not resize/reflow the Gradient Editor or push stop controls below the editor.
- Use actual available viewport space and clamp the complete popup. If necessary use a bounded internal scroll or compact/advanced tab.
- Preserve selected stop and focus while the color editor is open.
- Escape closes the topmost color sub-editor first, then the gradient editor on a subsequent Escape.
- Outside click, focus return, keyboard navigation and z-order must be predictable.
- Reuse one color-picker component across Properties, Gradient Editor and toolbar fill/stroke; do not create a third unrelated picker.

### GRAD-005 — Gradient Editor component polish

Retain all 14 gradient types, stop tracks, presets and controls while improving:
- Alignment of preview, track markers, selected-stop editor and position/angle fields.
- Visual distinction between color and opacity tracks.
- Selected-pin visibility and comfortable hit regions.
- Discoverability of click-select, empty-track-add, drag-move, drag-delete and double-click-edit.
- Keyboard/focus state, tooltip wording and stop identity.
- High-stop-count behavior and viewport-edge placement.

Keep the compact professional editor design. Do not solve this by removing gradient features.

## 4. Cursor rendering and pointer accuracy

### CUR-001 — Subselection cursor has a reported artifact

**Severity:** P1 visual issue pending reproduction.  
**Status:** VISUAL-OBSERVED; exact build/runtime/scale unknown.

Source: app/src/cursor.rs and app/src/canvas.rs.

The cursor has two distinct implementations:
- Native: 16×21 RGBA CustomCursorImage, hotspot [0, 0].
- WASM: canvas-painted egui overlay using polygon triangulation and a 1 px outline.

The native and WASM rasterization paths are not proven visually equivalent. Existing tests verify high-contrast fills, not pixel geometry, hotspot, anti-aliasing, artifacts or click-to-target accuracy.

Required behavior:
- Crisp, artifact-free Pointer/Subselection cursor with a documented hotspot at the visible arrow tip.
- Native and WASM use identical logical geometry, size, orientation and hotspot.
- Never render both system cursor and overlay.
- Cursor position must remain aligned to egui pointer and canvas document transform.
- Restore normal cursor when leaving canvas, opening popup/modal, changing focus or switching tools.
- Verify canvas edge clipping, OS scale/DPI, browser zoom and devicePixelRatio.

### CUR-002 — Pointer precision needs measured validation

**Severity:** P1 user-reported; first divergence not yet isolated.  
**Status:** REVIEW REQUIRED.

Test cursor alignment separately from hit testing:
- Visible hotspot equals actual pointer position.
- Screen pointer maps to the expected canvas and document position.
- Subselection anchor/handle hit regions remain stable screen-space sizes across zoom.
- Hover feedback and clicked object/anchor agree.
- Viewport dragging, split views, floating canvas, browser zoom and OS scaling introduce no systematic offset.
- Clicking a visible anchor with the cursor tip selects that anchor, not a neighboring node or offset point.

For each test, record pointer screen position, canvas rectangle, viewport offset, zoom, document position, hit-test result and target identity. Correct the first divergence; do not merely enlarge hit tolerance to conceal a cursor hotspot error.

### CUR-003 — Avoidable per-frame cursor geometry allocation

**Severity:** P2 performance opportunity.  
**Status:** SOURCE-CONFIRMED.

The WASM paint_pointer path constructs local/screen point vectors and reruns triangulate_simple_polygon for the outline and inner shapes; stroke_polygon allocates another vector. This repeats while the pointer is over the canvas.

Precompute fixed vertices/triangles or use static mesh data. Preserve shape and hotspot. Add pixel/geometry parity tests. Do not optimize at the cost of visual correctness.

## 5. Cross-cutting constraints

- Preserve workspace modes, panel arrangement and docking/floating behavior.
- Preserve compact professional FireCraft styling. Do not add oversized cards or hide gradient controls.
- Structured FireCraft clipboard data is the exact same-product interchange; SVG is standard vector interchange; PNG is visual fallback.
- Clipboard content is untrusted. Validate schema, lengths, object count, nesting, dimensions, IDs and referenced symbols/resources.
- Keep paste one undo step and edits directed at the intended object/gradient.
- A same-process clipboard_set test does not prove cross-instance transfer.
- Do not add a clipboard dependency until its simultaneous-format capability and platform support are verified.

## 6. Evidence matrix

**Clipboard:** native Windows/Linux/macOS when available; WASM Chromium/Firefox/Safari where supported; separate FireCraft processes/tabs; multi-stop linear/radial/custom gradient; grouped multi-object selection; symbols; screenshot/PNG fallback; invalid structured payload; Copy/Cut/Paste, undo and save/reopen.

**Gradient Editor:** two/max stops; color and opacity tracks; single-click, double-click, empty-track add, drag move/delete, reverse, position/angle, presets, nested picker at all viewport edges, dark/light themes, undo and persistence.

**Cursor:** native and WASM, 25/50/100/200/400% canvas zoom, 100% and elevated DPI/DPR/browser zoom, viewport offset/split/floating canvas, viewport edges, tool/focus transitions, anchor hover/click identity.

Each receipt records source SHA, build, OS/browser, viewport, display scale/DPR, browser zoom, canvas zoom/viewport offset, clipboard flavors, pasted object kind and before/after screenshots.

## 7. Exit criteria

- A separate FireCraft instance pastes editable objects with exact supported gradient data, not bitmaps.
- Clipboard publishes private structured data, SVG and PNG where backend supports it; Paste prefers the highest-fidelity valid representation.
- SVG standard linear/radial gradients preserve stops and opacity; custom FireCraft gradient kinds remain exact through private data and have honest external fallback.
- Double-click color pin opens the exact stop editor without adding another stop.
- Advanced HSV/RGBA stays in a bounded overlay/subview and never reflows the Gradient Editor.
- Subselection cursor is crisp on native and WASM; hotspot and hit testing are accurate across zoom/scale.
- WASM cursor has no avoidable per-frame triangulation/allocation.
- P0/P1 findings have focused tests and independent exact-SHA workflow receipts.
# Current implementation and validation note — 2026-12-24

The original findings remain valid as reproduction context; implementation now exists for private structured clipboard data and format precedence, SVG standard gradients, gradient-stop editing, picker bounds and cursor geometry. These code changes do not close the audit by themselves. At source `3dbe74db88269feb67109a092b6e2743c56ee6a0`, the complete UI-to-UI workflows, cursor target evidence across zoom/scale, save/reopen, non-Linux clipboard backends and production release gates remain unverified. See the [atomic ledger](../tasks/CLIPBOARD-GRADIENT-CURSOR-TASKS-2026-12-23.md) and [current handoff](../history/CLIPBOARD-GRADIENT-CURSOR-HANDOFF-2026-12-23.md).

