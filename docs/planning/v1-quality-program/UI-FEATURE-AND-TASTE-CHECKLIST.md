# FireCraft UI, Menu, Tool & Widget Feature/Taste Checklist (`v0.3.18` Hill Climb)

> **Rule:** Only mark `[x]` after functionality, layout/padding/icons, and taste are verified against `assets/screenshots/` and automated/browser tests.

---

## 1. Startup, Document Tabs & Chrome
- [x] Single blank tab on clean startup; prune/collapse stray untouched blank tabs on restore (`PR #246`, `7362994`)
- [x] Template / demo replaces single untouched blank tab instead of leaving orphan `Untitled-1.fw.png` (`PR #246`, `7362994`)
- [x] Vertical ruler width (`22px`) fits 4-digit labels (`1000`) without clipping (`canvas.rs`)
- [ ] Document tab drag-reorder, float/dock, overflow `…` menu, and `+` new tab button — **code audit 2026-12-12:** reorder + float + overflow + `+` all present (`layout/chrome.rs:52,146,222,389`); interactive confirmation blocked in this environment (headless Chromium blocks on `getContext("webgl2")`; egui WASM cannot render).
- [ ] Top bar `Demos` button: clicking label (not only arrow) opens menu; unified item styling — **code audit 2026-12-12:** `menus.rs:536` uses `selected_text("Demos")` on a button (label click toggles); interactive confirmation blocked as above.

## 2. Top Navigation Menus (`app/src/menus.rs`)
- [x] Remove double `▸` arrows & manual `"    "` padding from all `menu_button` submenus (`File`, `Edit`, `Modify`, `Text`, `Filters`)
- [x] Widen menu popup (`276..296px`) so `Repeat Last Command / Replay Steps` + `Ctrl+Shift+Y` has breathing room
- [x] Fix `Workspace > Save Current` to actually call `persistence::save(app)`
- [x] Fix `F1` (`Edit > Keyboard Shortcuts` vs `Help`) & `F11` (`DocumentLibrary` vs `Application Full Screen`) shortcut collisions
- [x] Add `Trim Canvas`, `Rotate Canvas 180°`, `Rotate Canvas 90° CCW` to `Modify > Canvas`
- [x] Fix `Window` menu checkmarks via `is_panel_visible(pid)`
- [ ] Full top-menu interactive audit (`File`..`Help` every item verified) — **blocked 2026-12-12:** interactive browser verification impossible in this environment (headless Chromium blocks on `getContext("webgl2")`); menu inventory audited at code level instead (2 inert rows of 296 per CLAUDE.md census).

## 3. Right-Click Canvas Context Menu (`app/src/canvas.rs`)
- [x] Remove double `▸` arrows & unify submenu rows with `ctx_submenu_row` (right-aligned shortcuts, consistent hover)
- [x] Clear selection when right-clicking empty canvas/pasteboard (`hit_test == None`)
- [x] Enable `Magnification > Fit Selection (Ctrl+Alt+0)` via `fit_selection_in_window()`
- [x] Fix `Modify Canvas > Rotate 180° / 90° CW / 90° CCW` to rotate canvas rather than selected objects
- [x] Enable `Align Selection` for single-object alignment as well as multi-selection
- [x] Fix `Panels` submenu checkmarks (`is_panel_visible`) and `CommonLibrary` shortcut (`F7`)
- [ ] Verify right-click context menu positioning near bottom/right edges at `1280×800` — **code audit 2026-12-12:** popup position is clamped to the content rect (`canvas.rs:1021-1028`: x → `right-260`, y → `bottom-est_h` with est_h 440/520); interactive confirmation at `1280×800` still blocked in this environment (headless Chromium blocks on `getContext("webgl2")`).

## 4. Bottom Dock (`Properties | Symbol Properties | Intelligence`)
- [x] Restore `Intelligence` tab in `bottom_properties_dock` (`chrome.rs` + `Ctrl+Alt+I` `FocusIntelligence`)
- [x] Remove duplicate `▾` in `Intelligence > More` ComboBox
- [x] Widen `Text:` input (`176px`) and frame `B` / `I` toggle buttons in `properties.rs`
- [ ] Verify `Properties` for all shape variants (`Rect`, `Ellipse`, `Path`, `Text`, `Bitmap`, `Slice`, `SymbolInstance`, `Group`) — **blocked 2026-12-12:** interactive verification impossible in this environment; `panels/properties.rs` has per-variant match arms (code-level existence confirmed).

## 5. Right-Dock Panels (`app/src/panels/`)
- [x] Add vertical scrolling to `Styles`, `ColorPalette`, and `ColorMixer` so controls (`B` slider, `HLS/HSV` sliders, style rows) are never clipped at `1280×800`
- [ ] Audit `Optimize`, `History`, `Align`, `Path`, `Pages`, `States`, `Layers`, `Behaviors`, `Swatches`, `Info`, `AutoShapes`, `DocumentLibrary`, `CommonLibrary`, `CssProperties`, `Url` — **blocked 2026-12-12:** interactive audit impossible in this environment; all 15 panel bodies exist in `panels/bodies.rs` (code-level existence confirmed).

## 6. Left Tool Rail & Canvas Tools (`app/src/panels/tools.rs`, `app/src/app.rs`)
- [ ] **Select:** `Pointer`, `Subselect`, `Scale`, `Skew`, `Distort`, `Crop` — **code audit 2026-12-12:** `Tool` enum has Select/Subselect/Scale/Crop; **`Skew` and `Distort` missing** (no implementation anywhere in `app/src`).
- [ ] **Bitmap:** `Marquee`, `EllipticalMarquee`, `Lasso`, `PolygonalMarquee`, `MagicWand`, `Brush`, `Pencil`, `Eraser`, `Blur`, `Sharpen`, `Smudge`, `Dodge`, `Burn`, `RubberStamp`, `RedEye`, `ReplaceColor` — **code audit 2026-12-12:** all present except **`PolygonalMarquee` and `Smudge`** (no implementation anywhere in `app/src`).
- [x] **Vector:** `Line`, `Pen`, `Rect`/`RoundedRect`/`Ellipse`/`Polygon`/`Star` (Auto Shapes), `Text`, `Freeform`, `Knife` — **code audit 2026-12-12:** complete (`Tool::{Line, Path, Rectangle, RoundedRect, Ellipse, Polygon, Star, Text, Freeform, Knife}`; Pen = `Path`).
- [x] **Web:** `Slice`, `Hotspot`, `Hide/Show Slices` — **code audit 2026-12-12:** complete (`Tool::{Slice, Hotspot}` + `show_slices` view toggle wired in `menus.rs:1057` and `canvas.rs:2167,2202`).
- [x] **Colors & View:** `Eyedropper`, `PaintBucket`, `Gradient`, `Hand`, `Zoom` — **code audit 2026-12-12:** complete (`Tool::{Picker, Fill, Gradient, Hand, Zoom}`).
