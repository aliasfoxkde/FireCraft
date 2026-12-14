# Audit 02 — Tools, Canvas Interaction, Path Editing, Text, Selection, Transforms

**Target:** FireCraft GUI (Rust + egui), standalone "two-tree" app.
**Source audited:** `C:\Repos\FireCraft`, branch `plan/two-tree-editor-consolidation-2026-12`, HEAD `4bce3c3 chore(release): prepare v0.3.19`, `app/Cargo.toml:3` = `0.3.19`.
**Deployed web build in the brief:** v0.3.18. Findings below are from the v0.3.19 local source; anything fixed between .18 and .19 may already differ in the deployed build.
**Method:** source-level read-only audit of the listed files plus `panels/bodies.rs`, `panels/properties.rs`, `app/object.rs`, `app/arrange.rs`, `app/edit.rs`, `layout/shortcuts.rs`, `menus.rs`, `doc/mod.rs`. No code was run; claims are code-path claims. Existing tests are noted where they cover a behavior.

Status legend: **WORKING** = real end-to-end implementation · **PARTIAL** = core gesture works but a significant CS6 capability is missing or limited · **STUB** = control exists but performs an unrelated/no-op action · **BROKEN** = advertised action produces the wrong result · **MISSING** = no implementation or no control.

---

## 1. Tool palette

The palette registers 37 tools in six CS6 categories (`panels/tools.rs:45-262`; `Tool` enum `app.rs:121-160`). Dispatch lives in `on_pointer_down` (`app.rs:3029-3525`), `on_pointer_drag` (`app.rs:4054-4362`) and `on_pointer_up` (`app.rs:4365-4621`).

| Tool | Status | Evidence | What works / what is missing |
|---|---|---|---|
| Pointer (`Select`) | WORKING | `app.rs:3050-3242`; `canvas/hit_test.rs:107-126` | Hit-test, click/move, 8-handle resize, shift/ctrl multi-select across layers, marquee on empty space, Alt-drag duplicate, gradient/auto-shape handle grabs. Missing: rotation handle, double-click to enter a group. |
| Subselection | PARTIAL | `app.rs:3068-3129`, `4153-4186`; `canvas.rs:3045-3147` | Anchor and Bézier control-handle select/move, shift toggles nodes. Missing: click a segment to add a point, click/Alt-click to delete a point, marquee-select nodes, corner↔smooth point conversion (the panel buttons are stubs, see §2). |
| Scale / Transform | PARTIAL | `app.rs:3050` (shares the Pointer branch) | The 8 resize handles and numeric W/H/X/Y (`panels/properties.rs:180-247`). No rotate handle, no skew, no distort, no free transform; the tool behaves like Pointer otherwise. |
| Mirror | WORKING | `app.rs:3340-3352`, `4606-4619`; `app/arrange.rs:426-607`; test `app/tests/tools.rs:69-119` | Drag axis chooses the flip axis, Shift forces vertical, short click flips horizontal. Bitmap pixels are really mirrored. Minor: no live preview during drag. |
| Marquee | PARTIAL | `app.rs:3243-3251`, `4417-4481`; bitmap path `app.rs:1908-2032` | Object rectangle selection, bitmap pixel marquee, shift = add. Missing: subtract/intersect modes, feather, anti-aliased edge, and a bitmap-vs-object mode switch (a bitmap under the drag always wins). |
| Oval Marquee | PARTIAL | `app.rs:4425-4473`; drawing `canvas.rs:535-545` | Same as Marquee. Oval object hit test checks only the object center + four bounds corners against the ellipse, so it is approximate. |
| Lasso | PARTIAL | `app.rs:3252-3260`, `4381-4416`; `app.rs:2034-2096` | Freehand loop selects objects or bitmap pixels by point-in-polygon, shift adds. Missing: subtract mode, feather, magnetic/edge-following lasso. Path is sampled every 2 px (`app.rs:4335`). |
| Magic Wand | PARTIAL | vector `app.rs:3261-3306`; bitmap flood fill `app.rs:2098-2193` | Bitmap: 4-connected flood fill of a whole bitmap. Vector: selects same-fill objects on one layer. Tolerance is hard-coded (64 summed RGBA for bitmap `app.rs:2170`, 48 summed RGB for vectors `app.rs:3286`); no tolerance UI, no contiguous-vs-global option, no anti-alias setting. |
| Crop | PARTIAL | `app.rs:3243-3251`, `4417-4423`, `5177-5195` | Drag ≥16 px resizes the page and translates all objects by the crop origin. It does **not** trim/discard outside content, does not crop bitmap pixels, and a drag <16 px falls through to the same `Marquee` handler and selects objects instead. |
| Hand | WORKING | `canvas.rs:329-345`; middle/space/Alt paths `canvas.rs:337-345`, `458-464` | Drag, middle-drag, Space+drag and Alt-scroll panning. |
| Zoom | WORKING | `app.rs:3039-3046`; `canvas.rs:426-457` | Click zooms in, Alt+click zooms out, Ctrl+scroll zooms at the cursor. No drag-a-rectangle zoom and no in/out cursor distinction. |
| Fit in Window | WORKING | `app.rs:3047-3049`; `panels/tools.rs:480-482` | Fits page to viewport (Ctrl+0 / Insert also bound in `layout/shortcuts.rs:337-338`). |
| Brush | WORKING | `app.rs:3459-3471`, `3660-3775`; settings `panels/properties.rs:1483-1565` | Raster painting into a bitmap (auto-creates a full-page Paint Layer when none is under the pointer, `app.rs:3637-3658`). Round/square tip, size 1-64, feather, opacity. Missing: pressure/velocity dynamics, spacing control, scatter/jitter, brush presets. Spacing is fixed at 25% (`app.rs:3769`). |
| Pencil | WORKING | `app.rs:3459-3471`, `4340-4346`; settings `panels/properties.rs:1483-1498` | Same raster painter with feather forced to 0 (hard edge). |
| Eraser | WORKING | `app.rs:3482-3494`, `3547-3635`; settings `panels/properties.rs:1499-1553` | Alpha erase with round/square tip, size, feather. Bitmap-only. |
| Blur | PARTIAL | `app.rs:3522-3524`, `3883-4006` | One-shot 3×3 box blur applied to the whole object on click, not a paintable brush. Requires a pre-selected object; clicking a bitmap does not select it. Vectors get a live Gaussian blur effect instead. |
| Sharpen | PARTIAL | `app.rs:3522-3524`, `3966-3989` | One-shot 5-tap sharpen of the whole object; same limitations as Blur. |
| Dodge | PARTIAL | `app.rs:3522-3524`, `3990-3994` | One-shot ×1.15 lighten of the whole object; vectors get a "brighten" color command. Not a brush. |
| Burn | PARTIAL | `app.rs:3522-3524`, `3995-3999` | One-shot ×0.85 darken; same limitations. |
| Rubber Stamp | PARTIAL | `app.rs:3495-3521`, `3777-3881`; settings `panels/properties.rs:1554-1564` | Alt+click sets a clone source, dragging clones pixels with feather/size. Missing: aligned/non-aligned option, source preview, working when no bitmap is under the pointer. |
| Replace Color | WORKING | `app.rs:3374-3392` | Seeds the Find & Replace dialog from the clicked object's fill and opens it. |
| Red Eye Removal | PARTIAL | `app.rs:3393-3395`, `4008-4052` | One-shot correction of red-dominant pixels over the whole selected bitmap; no drag-an-area, no pupil detection, requires selection first. |
| Line | WORKING | `app.rs:3307-3322`, `4507-4510`; draw `canvas.rs:2472-2477` | Drag creates a `Shape::Line` with the current stroke; Shift constrains to 45°. |
| Rectangle | WORKING | `app.rs:3307-3322`, `4490-4495` | Drag creates a filled/stroked rect; Shift constrains to a square (`app.rs:4375-4379`). |
| Rounded Rectangle | WORKING | `app.rs:4496-4501`; `hit_test.rs:41-57`; `app.rs:3131-3154` | Creates a 12 px rounded rect; the amber diamond and Properties slider adjust the radius. |
| Ellipse | WORKING | `app.rs:4502-4506`; draw `canvas.rs:2451-2471` | Drag creates an ellipse. |
| Polygon | WORKING | `app.rs:4511-4517`; sides control `panels/tools.rs:331-398` | Drag creates an N-gon using the palette "Sides" value. Radius is `(hi-lo).length()*0.5`, i.e. the half-diagonal, so the drawn preview and the committed bounds differ slightly. |
| Star | WORKING | `app.rs:4518-4524`; inner ratio `panels/tools.rs:380-392` | Drag creates a star with the configured point count and inner ratio; the diamond adjusts pointiness. |
| Pen (`Path`) | PARTIAL | creation `app.rs:2834-2913`, `canvas.rs:347-364`, `693-740`; finish `canvas.rs:354-364`, `380-394`, `layout/shortcuts.rs:85-91`, `145-151` | Creation works: click anchors, drag pulls symmetric Bézier handles, click the first anchor (≥3 nodes) to close, double-click/Enter/Escape/right-click to finish, min 2 nodes. Missing: using the Pen on an existing path to add/remove points, close/open it, or continue an end anchor; no rubber-band preview of the closing segment beyond the cursor. |
| Freeform Path | WORKING | `app.rs:3472-3481`, `4562-4592`; preview `canvas.rs:637-681` | Freehand stroke becomes an open vector path. Caveats: final width is hard-coded 1.0 and uses the stroke color (`app.rs:4569-4573`) while the drag preview uses the fill color and brush size (`canvas.rs:671-679`); no smoothing. |
| Knife | PARTIAL | `app.rs:3331-3339`, `4593-4605`; `app/object.rs:873-1019` | Drag across a vector object cuts it into two paths (cubic-aware clipping for closed shapes, exact split for open paths). Missing: bitmap cutting, multi-object cutting, and a short click splits the selected path at its midpoint (`object.rs:837-869`), not at the clicked point. |
| Text | PARTIAL | create `app.rs:3353-3373`; inline edit `canvas.rs:833-924`; draw `canvas.rs:2535-2581`; controls `panels/properties.rs:467-611` | Click creates text and opens an inline multiline editor; font family picker (system fonts), size 6-240, underline, alignment. Bold/italic are stored and exported but **not rendered** on the canvas (see §3). No text-on-path, no text-to-path. |
| Rectangle Slice | WORKING | `app.rs:4525-4542`; `app.rs:2241-2276` routes slices to the Web layer; properties `panels/properties.rs:612+` | Drag creates a web slice on the Web layer with URL/alt/target/format/behaviors editing. |
| Rectangle Hotspot | WORKING | `app.rs:4525-4542`; `doc/shapes.rs:507-526` | Drag creates a hotspot slice (`is_hotspot`). Only rectangle geometry is reachable: `HotspotShape::Circle/Polygon` exist in the model but no tool/control creates them. |
| Color Picker | PARTIAL | `app.rs:3396-3407` | Picks the flat fill of the hit object or the canvas background. Does not sample bitmap pixels, gradients, strokes, or an averaged area. On a bitmap with no flat fill it does nothing. |
| Paint Bucket | PARTIAL | `app.rs:3408-3434` | Fills a vector object or the canvas background. There is no raster flood fill; on a bitmap it sets an invisible `obj.fill` and reports "Filled selected object". |
| Gradient | PARTIAL | `app.rs:3435-3458`; create `app.rs:4543-4549`; handle drag `app.rs:4063-4092`; handles `canvas/hit_test.rs:16-39` | Drag creates a new gradient rectangle (always linear, `radial: false`). It does not apply a gradient to the selected shape. For the object it creates, the displayed handles are derived from `Shape::Gradient` (`canvas.rs:3149-3152`) but dragging only mutates `obj.gradient`, which is `None` on such objects, so the handle drag is a no-op. Handle editing only works for objects whose gradient was set from the Properties panel (`app.rs:2428-2436`; covered by `app/tests/tools.rs:23-66`). |
| Smudge | MISSING | no `Tool` variant (`app.rs:121-160`), no palette entry | Not implemented. |

**Counts (37 palette tools):** WORKING 18 · PARTIAL 19 · BROKEN 0 · STUB 0 · MISSING 0 (Smudge is absent from the palette entirely). The existing `harness_tests/audit.rs:4-82` only smoke-tests each tool for "does not panic / tool stays selected", so these statuses are not contradicted by tests.

---

## 2. Path editing

Panel UI: `panels/bodies.rs:620-1001`. Engine: `app/object.rs`.

| Capability | Status | Evidence | Detail |
|---|---|---|---|
| Pen path creation | WORKING | `app.rs:2834-2913`; `canvas.rs:347-364` | Click anchors, drag handles, close on first anchor, finish via double-click/Enter/Escape/right-click. |
| Add point | PARTIAL | `panels/bodies.rs:801-805`; `app/object.rs:1088-1156` | "Add Points" subdivides **every** segment at t=0.5 (De Casteljau, curve preserved). There is no click-on-segment insertion with the Pen/Subselect tools.
| Delete point | PARTIAL | `panels/bodies.rs:806-817`; `app/object.rs:1158-1201` | Deletes the nodes selected with Shift+click in Subselect. No click/Alt-click deletion, no Delete-key binding for a node.
| Corner ↔ smooth conversion | STUB | `panels/bodies.rs:818-841`; `app/object.rs:1203-1215` | Both "Convert to Corner Point" and "Convert to Smooth Point" call `round_selected_path_points(±4.0)`, which only changes a `Rect` corner radius. For any path it reports "Freeform corner rounding is unavailable; the path was left unchanged". There is no way to make a node a corner or smooth node or to retract handles.
| Point selection / move | WORKING | `app.rs:3084-3129`, `4153-4168`; draw `canvas.rs:3075-3111` | Click/shift-click nodes, drag anchors; control handles selectable and movable (`app.rs:3068-3083`, `4169-4186`). No marquee node selection, no select-all-points action (panel buttons at `bodies.rs:950-971` only convert+switch tool).
| Knife cut | PARTIAL | `app.rs:3331-3339`, `4593-4605`; `app/object.rs:873-1019` | Vector-only; the cut follows the drag line and preserves curves. A click without a drag splits at the midpoint.
| Open/close path | PARTIAL | `app/object.rs:1021-1045`; `panels/bodies.rs:734-757` | A real toggle exists, but both the "Close Path Contour" and "Open Path Contour" buttons call the same toggle, so "Open" on an already-open path closes it.
| Join | PARTIAL | `app/object.rs:388-518`, `577-602`; Ctrl+J `layout/shortcuts.rs:374` | Multi-path join chains contours by nearest endpoints and preserves handles. Single path "join" only closes it when it has ≥3 anchors. There is no join of two endpoints at a selected point.
| Split | PARTIAL | `app/object.rs:837-869`; Ctrl+Shift+J `layout/shortcuts.rs:375` | Splits a path with ≥4 anchors at the halfway index, not at the selected anchor; the second contour is a duplicate object.
| Combine (union/intersect/punch/crop) | WORKING (with limits) | `app/object.rs:520-640`, `1942-1986`; geo-crate booleans | Real boolean operations over closed polygons. Curves are flattened to polylines first (`object.rs:336-367`), handles are discarded, and multi-region or holed results are rejected with a status message.
| Reverse direction | WORKING | `app/object.rs:1059-1086` | Reverses points/handles and swaps incoming/outgoing.
| Simplify | WORKING | `app/object.rs:802-835`, `1858-1935` | Douglas-Peucker-style simplification at 0.75 px; loses Bézier handles (result is polyline).
| Align path points | WORKING | `app/object.rs:1217-1262`; `panels/bodies.rs:898-921` | Aligns ≥2 selected nodes to their average X or Y.
| Snap points to pixel | WORKING | `app/object.rs:1264-1280` | Rounds path anchors (or object bounds) to integers.

Other path-panel controls that are mislabeled or non-functional:

- "Path to Marquee" only switches to the Marquee tool and prints a status; it creates no selection (`bodies.rs:758-770`).
- "Chamfer Points" calls `convert_selected_to_path` (`bodies.rs:866-877`).
- "Join Points" toggles path closure (`bodies.rs:893-897`).
- "Extend Path" calls "Add Points" (`bodies.rs:934-938`).
- "Sharpen Corner" calls "Simplify Path" (`bodies.rs:939-943`).
- "Inverse/Select All/First/Previous/Next Point" all do the same thing: convert to path + switch to Subselect (`bodies.rs:950-971`).
- "Hard Path Edge" clears live effects (`bodies.rs:675-679`); "Anti-Alias Edge" only sets a status string (`bodies.rs:680-691`); "Feather Path Edge" adds a Gaussian blur live effect (`bodies.rs:692-706`).

---

## 3. Text

| Capability | Status | Evidence | Detail |
|---|---|---|---|
| Create / edit | WORKING | `app.rs:3353-3373`; `canvas.rs:833-924` | Click creates a text object and an inline editor; double-click with Pointer also edits (`canvas.rs:369-379`). Escape/Ctrl+Enter/click-outside commits; empty text is deleted. Editing mutates the object every frame with **no undo snapshot**.
| Font family | WORKING (control) | `panels/properties.rs:501-566`; `app.rs:2481-2490` | Searchable font list, system-font reload, per-object family.
| Font size | WORKING (control) | `panels/properties.rs:490-500`; `app.rs:2473-2479` | 6-240 pt.
| Bold / italic | PARTIAL | stored `doc/shapes.rs:461-468`; toggles `app.rs:2508-2522`; export only `formats.rs:423-427`; canvas draw ignores them `canvas.rs:2535-2581` | The flags are saved and used for SVG/CSS export, but egui canvas rendering uses only family and size, so B/I never change the on-screen text. Underline and alignment do render (`canvas.rs:2553-2581`).
| Text on path | MISSING | no `TextOnPath` shape or code (search across `app/src` returns nothing) | Not supported.
| Text → path | MISSING | `app/object.rs:779-783` | Explicitly reports "Text outlines are not available; the text object was left unchanged".

Text hit-testing is also inaccurate: `hit_test.rs:192-195` uses a single-line box and always assumes left alignment, while multi-line text and center/right alignment occupy different boxes (`doc/mod.rs:227-236`, `canvas.rs:2553-2557`).

---

## 4. Selection

| Capability | Status | Evidence | Detail |
|---|---|---|---|
| Marquee modes (new/add/subtract/intersect) | PARTIAL | `app.rs:2199-2238`, `4474` | Only new and add (Shift). Alt/Ctrl are not used for selection modes; Ctrl-drag in the Pointer branch toggles objects, but marquee/lasso ignore it. Shift also square-constrains the drag as a side effect (`app.rs:4354-4361`).
| Magic Wand tolerance | MISSING | fixed constants `app.rs:2170`, `3286`; no tolerance field | No UI or model setting.
| Select Similar | PARTIAL | `app/edit.rs:923-945` | Matches only `type_label()` on the active layer; no similarity by fill, stroke, size, style, or across layers.
| Select Behind | MISSING | no code; only `cycle_selection` (`edit.rs:873-921`) | No Ctrl+click-through or "select behind" command.
| Feather selection | MISSING | `menus.rs:1090-1095` | The "Feather Edge…" menu item actually adds a Gaussian blur **live effect to the object**; there is no selection feather (and no selection mask to feather).
| Expand/Contract marquee | STUB | `menus.rs:1097-1102`; `app/object.rs:1047-1057` | Calls `expand_selected_bounds`, which resizes the selected object, not the marquee.
| Save / restore selection | MISSING | no code | No saved selections, no alpha channel from selection.
| Add mode | WORKING | `app.rs:2202-2205` | Shift union for objects and bitmap masks (`commit_bitmap_selection` ORs masks, `app.rs:1908-1929`).
| Select All / Inverse / Deselect | WORKING (limits) | `app/edit.rs:741-801`; `app.rs:1840-1846` | Select All covers all visible unlocked layers; Inverse only the active layer and keeps extra-layer entries.
| Bitmap pixel selection | PARTIAL | `app.rs:1908-2193` | Rect/oval/lasso/wand masks with an outline. No feather, no subtract, no free transform of the selected pixels, no "grow/shrink" of the mask.

---

## 5. Transforms

| Capability | Status | Evidence | Detail |
|---|---|---|---|
| Scale | WORKING | `app.rs:4306-4332` (8 handles); `panels/properties.rs:180-247` (numeric); `app/arrange.rs:416-424` | Handle resize with Shift constraint, numeric W/H with aspect lock. Bitmap display size changes without resampling; Text size is derived from height.
| Skew | MISSING | no code | Not implemented.
| Distort / perspective | MISSING | no code | Not implemented.
| Free rotate | MISSING | `canvas.rs:3184-3195` has only 8 resize handles | Rotation is only available in 90° menu commands.
| Rotate 90° CW (object) | PARTIAL | `app/arrange.rs:609-665` | Rotates rect/ellipse/polygon/line/path geometry, but Bitmap, Text and SymbolInstance only move their `at` origin (`arrange.rs:648-650`); bitmap pixels and text are not rotated. The matrix `d → (d.y, -d.x)` (`arrange.rs:615-618`) is a counter-clockwise turn on a y-down canvas, so the "CW" label is inverted.
| Rotate 90° CCW (object) | BROKEN | `app/arrange.rs:402-414` | Only swaps the bounding box dimensions around the center; no geometry or pixels are rotated.
| Rotate canvas 90° CW / CCW | BROKEN | `app.rs:5197-5207` | Both call `resize_canvas(h, w)` (page resize + anchored object offset). Content is not rotated at all; only the status string claims it.
| Rotate canvas 180° | WORKING | `app.rs:5209-5216` | Selects all and applies two object rotations (which for 180° is correct).
| Flip horizontal / vertical | WORKING | `app/arrange.rs:426-607` | True reflection of geometry, bitmap pixels, handles, text/bitmap origins; multi-selection uses the union bounds.
| Numeric transforms | PARTIAL | `panels/properties.rs:180-247` | X/Y/W/H only (with undo on drag start/focus). No rotation, skew, or matrix fields.
| 9-slice scaling | MISSING | no code | Not implemented for symbols or bitmaps.

Shortcut mismatches in this area: the UI advertises `Ctrl+9` / `Ctrl+7` for Rotate 90° CW/CCW (`menus.rs:1225`, `1233`; `canvas.rs:1132`, `1137`) but `layout/shortcuts.rs` has no Num7/Num9 binding. It also advertises `Ctrl+D` for Deselect (`menus.rs:1073`) while `Ctrl+D` is bound to Duplicate (`layout/shortcuts.rs:330`). The zoom-level submenu lists `Ctrl+3/4/6/8` (`canvas.rs:1346-1351`), but only Ctrl+1/2/5 are bound (`shortcuts.rs:339-341`).

---

## 6. Bitmap vs vector mode, pixel tools, brush dynamics, undo

| Area | Status | Evidence | Detail |
|---|---|---|---|
| Bitmap/vector mode | PARTIAL | no mode field anywhere; tool branches decide by object type (`app.rs:3459-3524`, `1908-2193`) | Fireworks' explicit Bitmap/Vector editing mode does not exist. Selection priority is implicit: a marquee over any bitmap selects pixels (`app.rs:4426-4430`), so object selection of overlapping bitmaps is not possible without Escape first.
| Pixel tools | PARTIAL | `app.rs:3459-3524`, `3547-4006` | Brush, Pencil, Eraser and Stamp are real raster painters. Blur/Sharpen/Dodge/Burn/Red Eye are whole-object one-shots. No Smudge, no raster flood fill, no pixel-level transform of a selection.
| Brush dynamics | PARTIAL | `app.rs:3660-3775`; settings `panels/properties.rs:1483-1565` | Size, opacity, feather, round/square. No pressure, tilt, velocity, spacing, jitter, scatter, texture, or presets. Spacing is fixed at 25%.
| Undo integration | PARTIAL | `app.rs:2340-2354` (no undo in `with_selected_mut`), `2508-2522` (bold/italic), `2473-2490` (size/family), `2415-2421` (width/opacity); gesture starts `3219-3227`, `3155-3165`, `3459-3494` | Moves, resizes, node/handle moves, brush/eraser/stamp strokes, gradient drags, path ops, flips and crops snapshot at gesture start; Escape cancels and pops the snapshot (`app.rs:4636-4660`). **Not undoable:** inline text typing, bold/italic/underline, font family/size, stroke width, opacity, alignment, several panel setters. A plain click on an object pushes a "Move" snapshot even if nothing moves (`app.rs:3219`), so the undo stack fills with no-op entries. Brush dabs also call `page.sync_state()` and clear the whole texture cache on every dab (`app.rs:3755-3758`), a performance risk on large documents.

---

## 7. Canvas UX issues

1. **2-Up / 4-Up hit testing is misaligned.** Panes render at `min(zoom, fit)` with a 26 px header reserve (`canvas.rs:1576-1599`), while pointer→document conversion uses the editor zoom, the outer rect (including rulers) and no header offset (`canvas.rs:286-327`). Unless the editor zoom happens to equal the pane fit zoom, clicks land at the wrong document position.
2. **Preview panes stay editable.** Nothing in the pointer block checks `view_mode` or `preview_mode` (`canvas.rs:286-527`); only selection handles are suppressed in preview rendering (`canvas.rs:3001`). Clicks in the Preview/2-Up/4-Up panes still select and mutate objects.
3. **Rulers, grid and guides are only coherent in Original view.** Grid and guides are drawn only for `CanvasViewMode::Original` (`canvas.rs:150`, `168`), while rulers are drawn for the whole viewport even in 2-Up/4-Up (`canvas.rs:174-183`), so ruler coordinates do not match the pane origins.
4. **Guides cannot be created from the rulers.** The ruler UI only cycles units when the corner is clicked (`canvas.rs:184-199`). Guides come from imported Fireworks documents or the "Distribute 3×3 Guides" command (`app/object.rs:1527-1534`); there is no drag-from-ruler, add-guide menu, or guide delete/lock UI.
5. **Cursor feedback is minimal.** Only Hand (pointing hand) and Pen (crosshair) set a cursor (`canvas.rs:329-335`, `460`); brush, eraser, marquee, lasso, wand, text, shapes, crop and knife keep the default arrow, and the 8 resize handles never show directional resize cursors.
6. **No rotation/skew handle.** The selection box is 8 resize handles only (`canvas.rs:3184-3195`); the amber diamond is an auto-shape parameter handle, and gradient handles are separate.
7. **Group editing requires ungrouping.** `hit_obj` returns the group as a whole (`hit_test.rs:233`) and there is no double-click-to-enter-group path.
8. **Crop fallback is surprising.** A small crop drag becomes an object marquee selection (`app.rs:4417-4423`).
9. **Oval/lasso selection is corner-approximate.** Only an object's center and bounds corners are tested against the oval/lasso (`app.rs:4400`, `4454-4463`).
10. **Text selection boxes drift from rendered text** for multi-line, centered or right-aligned text (`hit_test.rs:192-195`).
11. **Snapping exists but has no indicator in creation/resize.** `snap_pos` snaps to guides, page edges/center and grid (`app.rs:2971-3009`); smart guide lines appear only while moving objects (`app.rs:4208-4302`).
12. **Zoom/panning is solid** (Ctrl+scroll at cursor, Alt-scroll hand mode, Space/middle drag, Hand and Zoom tools, Fit) with clamps from `constants::ZOOM_MIN/MAX` (`canvas.rs:426-524`). The Zoom tool lacks drag-zoom and a zoom-out cursor.
13. **Tool shortcut cycling is inconsistent:** `M` cycles Marquee→Lasso while Oval Marquee is only reachable with `O` (`layout/shortcuts.rs:530-531`, `409`).

---

## 8. Worst issues in this area (ranked)

1. Rotate 90° CCW does nothing to content (bounds swap only), and both canvas Rotate 90° commands only resize the page (`app/arrange.rs:402-414`; `app.rs:5197-5207`).
2. Rotate 90° CW math turns content counter-clockwise and leaves bitmap pixels and text unrotated (`app/arrange.rs:609-665`).
3. The Gradient tool's own handles cannot be dragged: handle edits only touch `obj.gradient`, which is `None` on tool-created `Shape::Gradient` objects (`app.rs:3435-3458`, `4063-4092`).
4. 2-Up/4-Up pointer mapping disagrees with the rendered pane zoom/origin, and preview panes remain editable (`canvas.rs:286-327` vs `1576-1599`).
5. Path "corner/smooth" conversion and most "Select Points" controls are stubs or mislabeled actions (`panels/bodies.rs:818-841`, `950-971`).
6. Bold and italic are stored and exported but never rendered on canvas (`canvas.rs:2535-2581`).
7. Selection lacks subtract/intersect, wand tolerance, feather, save/restore, and select-behind (`app.rs:2199-2238`, `2170`, `3286`; `menus.rs:1090-1102`).
8. Crop does not crop content (no trimming, no bitmap crop) and short drags select objects instead (`app.rs:4417-4423`, `5177-5195`).
9. Text edits and text style changes bypass undo, while a plain object click records a no-op undo step (`app.rs:2340-2354`, `2508-2522`, `3219`).
10. No text-on-path, no text-to-path, no 9-slice, no skew/distort, no Smudge (`app/object.rs:779-783`; absence).
11. Advertised shortcuts are dead or conflicting: `Ctrl+9`/`Ctrl+7`, `Ctrl+3/4/6/8`, and `Ctrl+D` (Deselect label vs Duplicate binding) (`menus.rs:1073`, `1225`, `1233`; `layout/shortcuts.rs:330`, `339-341`).
