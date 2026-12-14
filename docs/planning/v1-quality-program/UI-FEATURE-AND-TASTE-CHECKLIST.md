# FireCraft UI, Menu, Tool & Widget Feature/Taste Checklist (`v0.3.18` Hill Climb)

> **Rule:** Only mark `[x]` after functionality, layout/padding/icons, and taste are verified against `assets/screenshots/` and automated/browser tests.

---

## 1. Startup, Document Tabs & Chrome
- [x] Single blank tab on clean startup; prune/collapse stray untouched blank tabs on restore (`PR #246`, `7362994`)
- [x] Template / demo replaces single untouched blank tab instead of leaving orphan `Untitled-1.fw.png` (`PR #246`, `7362994`)
- [x] Vertical ruler width (`22px`) fits 4-digit labels (`1000`) without clipping (`canvas.rs`)
- [ ] Document tab drag-reorder, float/dock, overflow `…` menu, and `+` new tab button
- [ ] Top bar `Demos` button: clicking label (not only arrow) opens menu; unified item styling

## 2. Top Navigation Menus (`app/src/menus.rs`)
- [x] Remove double `▸` arrows & manual `"    "` padding from all `menu_button` submenus (`File`, `Edit`, `Modify`, `Text`, `Filters`)
- [x] Widen menu popup (`276..296px`) so `Repeat Last Command / Replay Steps` + `Ctrl+Shift+Y` has breathing room
- [x] Fix `Workspace > Save Current` to actually call `persistence::save(app)`
- [x] Fix `F1` (`Edit > Keyboard Shortcuts` vs `Help`) & `F11` (`DocumentLibrary` vs `Application Full Screen`) shortcut collisions
- [x] Add `Trim Canvas`, `Rotate Canvas 180°`, `Rotate Canvas 90° CCW` to `Modify > Canvas`
- [x] Fix `Window` menu checkmarks via `is_panel_visible(pid)`
- [ ] Full top-menu interactive audit (`File`..`Help` every item verified)

## 3. Right-Click Canvas Context Menu (`app/src/canvas.rs`)
- [x] Remove double `▸` arrows & unify submenu rows with `ctx_submenu_row` (right-aligned shortcuts, consistent hover)
- [x] Clear selection when right-clicking empty canvas/pasteboard (`hit_test == None`)
- [x] Enable `Magnification > Fit Selection (Ctrl+Alt+0)` via `fit_selection_in_window()`
- [x] Fix `Modify Canvas > Rotate 180° / 90° CW / 90° CCW` to rotate canvas rather than selected objects
- [x] Enable `Align Selection` for single-object alignment as well as multi-selection
- [x] Fix `Panels` submenu checkmarks (`is_panel_visible`) and `CommonLibrary` shortcut (`F7`)
- [ ] Verify right-click context menu positioning near bottom/right edges at `1280×800`

## 4. Bottom Dock (`Properties | Symbol Properties | Intelligence`)
- [x] Restore `Intelligence` tab in `bottom_properties_dock` (`chrome.rs` + `Ctrl+Alt+I` `FocusIntelligence`)
- [x] Remove duplicate `▾` in `Intelligence > More` ComboBox
- [x] Widen `Text:` input (`176px`) and frame `B` / `I` toggle buttons in `properties.rs`
- [ ] Verify `Properties` for all shape variants (`Rect`, `Ellipse`, `Path`, `Text`, `Bitmap`, `Slice`, `SymbolInstance`, `Group`)

## 5. Right-Dock Panels (`app/src/panels/`)
- [x] Add vertical scrolling to `Styles`, `ColorPalette`, and `ColorMixer` so controls (`B` slider, `HLS/HSV` sliders, style rows) are never clipped at `1280×800`
- [ ] Audit `Optimize`, `History`, `Align`, `Path`, `Pages`, `States`, `Layers`, `Behaviors`, `Swatches`, `Info`, `AutoShapes`, `DocumentLibrary`, `CommonLibrary`, `CssProperties`, `Url`

## 6. Left Tool Rail & Canvas Tools (`app/src/panels/tools.rs`, `app/src/app.rs`)
- [ ] **Select:** `Pointer`, `Subselect`, `Scale`, `Skew`, `Distort`, `Crop`
- [ ] **Bitmap:** `Marquee`, `EllipticalMarquee`, `Lasso`, `PolygonalMarquee`, `MagicWand`, `Brush`, `Pencil`, `Eraser`, `Blur`, `Sharpen`, `Smudge`, `Dodge`, `Burn`, `RubberStamp`, `RedEye`, `ReplaceColor`
- [ ] **Vector:** `Line`, `Pen`, `Rect`/`RoundedRect`/`Ellipse`/`Polygon`/`Star` (Auto Shapes), `Text`, `Freeform`, `Knife`
- [ ] **Web:** `Slice`, `Hotspot`, `Hide/Show Slices`
- [ ] **Colors & View:** `Eyedropper`, `PaintBucket`, `Gradient`, `Hand`, `Zoom`
