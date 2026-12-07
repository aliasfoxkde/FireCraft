# FireCraft — Source-Backed CS6 Audit & Atomic Task Handoff

## 1. Root-Cause Diagnosis (Why Previous Iterations Failed)
1. **Documentation & context bloat:** 812 files in `docs/` + 272 tracked experiment/check/screenshot files in root directories caused agents to skim stale roadmaps (`CLAUDE.md` still claimed `2026-11-07 / v0.2.5`).
2. **Rubber-stamped receipts:** All 99 receipts in `docs/planning/v1-quality-program/receipts/` were marked `PASS` with `9.2` scores against a single screenshot (`hero-workspace.png`), masking P0 broken handlers.
3. **Unverified UI handlers:** Menu items, panel shortcuts, and properties controls mutated dead fields, skipped `push_undo`/`sync_state()`, or set `app.status` without performing the operation.

---

## 2. Atomic Task Catalog

### Wave A — Fonts, Dialogs, Menus & Shortcuts (`fix/p0-fonts-dialogs-menus-shortcuts`)

#### `AT-01` — Font Catalog & Text Rendering
- **`app/src/fonts.rs:314-338`:** `FontCatalog::sync_to_egui` builds `egui::FontDefinitions::default()` and calls `ctx.set_fonts(defs)`, wiping out `FireCraft Phosphor` icon glyphs app-wide whenever any system font is selected. **Fix:** Preserve/re-register `FireCraft Phosphor` inside `sync_to_egui`. Add unit test asserting `FireCraft Phosphor` remains registered after `sync_to_egui`.
- **`app/src/canvas.rs:2338-2347, 740`:** `draw_obj` hardcodes `FontId::proportional(...)`, ignoring `font_family`, `bold`, `italic`. **Fix:** Resolve loaded `font_family` via `FontFamily::Name` and apply bold/italic styling.

#### `AT-02` — Modal Dialogs, Cancel Reverts, File Browser & Global `Escape`
- **`app/src/dialogs/ai.rs:6-79, 259-326`:** `custom_theme_dialog` recreates `let mut custom = app.custom_palette;` every frame, discarding all color edits and `Reset to Dark`/`Light` clicks; `ai_settings_dialog` mutates live fields so `Cancel` never reverts, and `Test request` fails if `ai_prompt` is empty. **Fix:** Stage draft structs on `FireCraft` initialized on open; send `"Reply with OK."` for `Test request`.
- **`app/src/dialogs/setup.rs:188-572`:** `canvas_size_dialog`, `html_setup_dialog`, and `page_setup_dialog` mutate `app.doc.dpi`, `app.html_setup`, and `app.page_setup` live so `Cancel`/`Escape` never reverts; `print_guides_slices` (`setup.rs:550`) is ignored by `build_print_html()` (`app.rs:4094-4113`). **Fix:** Stage drafts on open, commit on `Apply`/`OK`, lock `Canvas Size` aspect to `orig_h / orig_w`, and render guides/slices in `build_print_html()` when enabled.
- **`app/src/dialogs/file_browser.rs:222-242, 607-617, 848-855` & `app/src/menus.rs:844-847`:** Remove duplicate `file_browser_save_type` ComboBox from top filter row; strip `.fw.png` before `file_stem()` so `poster.fw.png` exports as `poster.jpg`; set `index.html` *after* `begin_file_dialog(FileMode::Export)` in `Export HTML5 + CSS…`; default `Save As` non-`.fw.png` stems to `<stem>.fw.png`.
- **`app/src/layout.rs:2048-2078`:** Global `Escape` omits `show_html_setup_dialog`, `show_page_setup_dialog`, `show_custom_theme_dialog`, `show_ai_settings`, `ai_chat_open`, `show_quit_confirm`, and leaves `pending_close_after_save`/`pending_close_tabs`/`pending_quit_after_save` dangling. **Fix:** Handle all modals in `Escape` and clear pending close/quit state.
- **`app/src/dialogs/mod.rs` + `mcp_cli.rs:81-101`:** Standardize `Cancel` + Primary right-aligned footer across dialogs; move `mcp_cli_dialog` `Close` below `mcp_output`.

#### `AT-03` — Menu Handlers, Context Menus & Shortcuts
- **`app/src/menus.rs:489` / `app/src/app.rs:1195`:** Match `"CS6 Dual-Column" | "Dual-Column"` in `apply_workspace_preset`.
- **`app/src/menus.rs:805-828` / `app/src/app.rs:4133-4145` / `files.rs:189-218`:** Wire `File > Close All` to `request_close_document_tabs`, `File > Save All` across all dirty `open_docs`, and `File > Revert` to reload active tab in-place.
- **`app/src/menus.rs:1075-1077` / `app/src/app/edit.rs:689-703`:** Make `Select > Select Similar` actually select matching objects into `selected_set`.
- **`app/src/canvas.rs:1082, 1085` / `app/src/app/arrange.rs:46-58`:** Fix `"center_h"`/`"center_v"` -> `"center_x"`/`"center_y"`.
- **`app/src/menus.rs:1118-1122` / `canvas.rs:1240-1258` / `arrange.rs:402-414, 609-665`:** Fix `rotate_90` Y-down CW sign `(-d.y, d.x)`, implement geometric `rotate_ccw_90` across `selected_set`, and rotate all objects + canvas dimensions in `rotate_canvas_90`.
- **`app/src/menus.rs:1438-1446`:** Remove duplicate destructive `apply_color_command("brighten")` from `Filters > Brightness / Contrast`; add `Inner Glow`.
- **`app/src/menus.rs:1559-1566` / `app/src/layout.rs:2236-2246, 2397-2406`:** Call `toggle_panel_visibility(pid)` in `Window` menu, wrap panel list in `ScrollArea`, and rewire all 10 panel hotkeys (`F2`, `Shift+F2`, `F6`, `Shift+F9`, `Ctrl+F9`, `Shift+F10`, `Ctrl+F11`, `Alt+Shift+F12`, `Shift+F3`, `Alt+Shift+F10`) to `Shortcut::TogglePanel(PanelId)`.
- **`app/src/layout.rs:2266-2315`:** Fix `Ctrl+Shift+C` (`Copy CSS`), `Ctrl+Shift+P` (`Convert to Path` vs `CommandPalette`), `Ctrl+D` collision (`Deselect` vs `Duplicate`), and bind `F12`, `Ctrl+Alt+E` (`flatten_all_layers_to_bitmap`), `Ctrl+Alt+Shift+V`, `Ctrl+Alt+Shift+G`.
- **`app/src/canvas.rs:1026-1047`:** Distinguish Hotspot vs Slice in context menu; make behavior items append real `WebBehavior` entries.

---

### Wave B — Tools, Properties, Layers, Styles, Chrome & Canvas (`fix/p0-tools-properties-layers-canvas`)

#### `AT-04` — Left Tools Panel (`app/src/panels/tools.rs`, `app/src/app.rs`, `app/src/canvas.rs`)
- Change `compact = width < 76.0` (`tools.rs:394`) to `< 58.0` so docked `68px` inner rail uses centered `24×22` 2-col buttons and shows Fill/Stroke + Swap/Default/No-Fill directly.
- Wire Fill & Stroke footer wells (`tools.rs:700-765`) to open `cs6_color_button`-style swatch/RGB popovers; fix top divider (`left_top..right_top`), duplicate tooltip, and Fill-over-Stroke order.
- Stack Web visibility buttons vertically when `columns == 1` (`tools.rs:482-525`); shrink flyout triangle `8px -> 4px`; clamp Right-dock flyout inside `content_rect()`.
- Route `Tool::Pencil` to hard-edged pixel stamping (`feather = 0.0`) instead of vector paths; add `push_undo` + cursor radius to `Blur`/`Sharpen`/`Dodge`/`Burn`/`RedEye`.

#### `AT-05` — Properties Inspector (`app/src/panels/properties.rs`, `app/src/app.rs`, `app/src/doc.rs`)
- Wrap Document-mode Brush/Eraser/Pencil/Stamp options (`properties.rs:985-1056`) in `ui.vertical(|ui| { ... })` so they never clip horizontally.
- Switch `properties_panel` (`properties.rs:12`) to `ScrollArea::both()`, raise `bottom_height` default to `168.0` (`app.rs:793`, `chrome.rs:562`).
- Add `push_undo` on Properties edits (once per drag/focus gesture for continuous inputs).
- Fix multi-selection check (`properties.rs:19`) to include `selected_extra_layers`; replace raw `app.selected = None` / `Some(i)` in `tabs.rs:39, 104, 244` and `app.rs:3791, 3815` with `clear_selection()` / `select_single(Some(i))`.
- Add Aspect Lock on `W/H`, preserve negative-slope `Shape::Line` in `Obj::set_bounds` (`doc.rs:674`), move `Blend:` to main appearance row, hide Fill/Stroke/Gradient on Bitmap/Slice/Hotspot, normalize Slice format `"PNG32"` vs `"PNG 32"`, and add Hotspot Shape (`Rectangle`/`Circle`/`Polygon`) + Hotspot Color.

#### `AT-06` — Layers, States, Behaviors & Styles (`app/src/panels/tabs.rs`, `bodies.rs`, `mod.rs`, `doc.rs`, `app/object.rs`)
- Fix Layers `140px` double-`ScrollArea` cramp (`app.rs:990`, `tabs.rs:191`) -> `230px` single scroll tree pinned between Blend/Opacity header and CS6 icon footer.
- Render aligned CS6 columns (`Eye | Lock | ▸/▾ | Icon | Elided Name`) for layers and objects, with disclosure collapse, drag-to-reorder, inline double-click rename, and `push_undo` + `sync_state()` + `dirty = true`.
- Protect Web Layer from receiving non-slice art in `push_object` (`app.rs:1804`); disable Blend/Opacity on Web Layer.
- Move `behaviors: Vec<WebBehavior>` onto `Shape::Slice` (`doc.rs:289`), remove fake startup seed (`app.rs:819-830`), and wire `behaviors_panel` to the selected Slice/Hotspot.
- Fix Styles thumbnails (`bodies.rs:1223-1325`) to read `StylePreset` data instead of `app.style_library`; fix `apply_style_preset_value` for `Group`, `Gradient`, and `Slice`; set `dirty = true` + undo on `save_selection_as_style`; add `Reset`, `Rename`, `Redefine`, and JSON `Import`/`Export`.

#### `AT-07` — Panel Chrome & Canvas P0s (`app/src/panels/mod.rs`, `layout.rs`, `canvas.rs`, `app/object.rs`)
- Fix `panel_collapsible` chevron-over-gripper overlap (`mod.rs:109-126`) and remove `.min(88.0)` tab truncation (`mod.rs:185`).
- Fix right-dock horizontal clipping (`Swatches`, `Special Chars`, `Auto Shapes`, `Common Library`, `Color Palette`) via `ScrollBarVisibility::VisibleWhenNeeded`, `5px` horizontal margin, and dynamic `available_width()` sizing.
- Fix splitter double-click (`mod.rs:1573` reset to `default_height()`), `≡`/`»` button padding (`Vec2::ZERO`), `menus.rs:34` `is_compact_header` threshold (`< 1220.0`), and `layout.rs:1572` collapsed dock `grip_r` + click-outside dismissal on `iconic_flyout_panel`.
- Fix `2-Up` / `4-Up` pointer coordinates (`canvas.rs:141-145, 272`); fix inline text click-outside phantom object + undo (`canvas.rs:293-323, 771-792`).
- Set `show_slices = true` on Slice/Hotspot creation, cyan preview for Hotspot, empty default URL, and opaque CS6 top-left badge pill.
- Restrict Knife (`object.rs:853-965`) to vector shapes intersected by segment `a..b`; hide 8-point handles during `Tool::Subselect`, move all `selected_path_nodes` in `MoveNode`, and wire Path panel `Corner`/`Smooth`/`Select Points` buttons.

---

### Wave C — Missing CS6 Dialogs, Full Live-Effect Rendering & Visual Audit (`AT-08`..`AT-10`)
- **`AT-08`:** Implement `Image Size…` (proportional scaling + bitmap resampling), `Preferences…` (`Ctrl+U`), `Image Preview…` (`Ctrl+Shift+X`), `Keyboard Shortcuts…`, and real `Behaviors` HTML/JS export.
- **`AT-09`:** Implement `InnerShadow`, `InnerGlow`, `GaussianBlur`, `ColorAdjust`, shape-masked `Bevel`, and `blend_mode` compositing in `canvas.rs` + `formats/`.
- **`AT-10`:** Execute genuine per-feature functional + visual screenshot audit for all 99 features in `docs/planning/v1-quality-program/`.

---

## 3. Do-Not-Rubber-Stamp Verification Checklist
1. Every fix MUST include a focused unit/harness regression test.
2. Run `cargo fmt --all`, `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings`, and `cargo test --offline --manifest-path app/Cargo.toml` (0 failures).
3. Run `python scripts/check_docs.py` after any doc edits (0 broken links).
4. Never mark any receipt in `docs/planning/v1-quality-program/receipts/` as `PASS` without build-matched functional + visual screenshot evidence.
