# 03 — Panels, Widgets, Dialogs and Window Chrome

Read-only audit of `C:\Repos\FireCraft` (local v0.3.19, branch `plan/two-tree-editor-consolidation-2026-12`).
No code was modified. This is a static read of the source, not a live UI session: findings are
code-level and line-cited, and runtime-only questions are marked as such.

Area files read: `panels/{mod,tabs,bodies,bodies_styles,bodies_intelligence,properties,color,geometry,tools}.rs`,
`dialogs/{mod,about,ai,commands,confirm,file_browser,find_replace,mcp_cli,setup,splash}.rs`,
`layout.rs`, `layout/chrome.rs`, `layout/shortcuts.rs` (hotkey table), `theme.rs`, `shell_windows.rs`, `page.rs`.

---

## 1. Panel inventory and completeness

The panel system is a registry: 21 `PanelId`s (`app.rs:207-229`, `app.rs:233-255`) each with one
`PanelDescriptor` (`panels/mod.rs:321-427`), rendered through `render_panel_by_id`
(`panels/mod.rs:437-443`). The default right dock holds them in five tab groups
(`app.rs:1048-1132`). The bottom inspector hosts three more surfaces: Properties, Symbol
Properties and Intelligence (`layout/chrome.rs:537`).

Legend: **WORKING** = all visible controls do what they say; **PARTIAL** = core works but
controls are missing, misleading, or non-reversible; **BROKEN** = a control does something other
than its label; **MISSING** = CS6 counterpart absent.

| # | Panel | Rating | What exists | Dead / misleading controls | Undo coverage |
|---|-------|--------|-------------|----------------------------|---------------|
| 1 | Tools palette | WORKING | Six CS6 categories, grouped flyouts, vector options, web overlay toggles, footer color wells (`panels/tools.rs:45-262`, `400-554`, `662-712`) | Group flyout only via the 6-7 px corner triangle or right-click (`tools.rs:322-325`, `474-489`); two different color pickers in the same app (footer `tools.rs:747-771` vs `panels/mod.rs:550-721`) | Color changes go through selection setters (undo pushed per change) |
| 2 | Optimize | WORKING | Preset/format/palette/quality/dither/transparency/matte, palette preview, size estimate, Export Now (`bodies.rs:8-249`) | Quality and Dither stay enabled for lossless formats (`bodies.rs:147-165`); matte row always shown (`bodies.rs:169-183`); format vocabulary differs from the Properties inspector (`bodies.rs:107-120` vs `properties.rs:1424-1430`) | Optimization fields are document settings, not undo steps |
| 3 | History | WORKING | Undo stack list, jump-to-step, Undo/Redo/Replay/Clear (`bodies.rs:252-312`) | Redo list not shown; Clear wipes both stacks with no confirmation (`bodies.rs:306-310`) | n/a (is the undo UI) |
| 4 | Align | WORKING | Relative-to toggle, 6 align, 6 distribute, match size, spacing + mode (`bodies.rs:394-612`) | Single-object align silently falls back to canvas (`app/arrange.rs:17`) | `push_undo("Align")` (`app/arrange.rs:38`) |
| 5 | Path | PARTIAL | 4 CS6 groups, ~30 icon buttons (`bodies.rs:615-1001`) | Multiple buttons share one implementation: open/close contour both toggle (`bodies.rs:734-757`), Join Points also toggles (`893-897`), Chamfer converts to path (`866-877`), Extend adds points (`934-938`), Sharpen simplifies (`939-943`); “Anti-Alias Edge” only writes a status string (`680-691`); all five “Select Points” icons just convert to path + switch tool (`950-971`) | Mixed; several mutate geometry with one undo |
| 6 | Pages | PARTIAL | Page list with color thumbnail, dimensions, count, New/Duplicate/Delete (`panels/tabs.rs:7-76`) | No rename, no reorder, thumbnail is a flat color; Delete/Duplicate mutate directly (`tabs.rs:53-73`) | **None** for delete/duplicate; `add_page` has none (`app.rs:5286-5296`) |
| 7 | States | PARTIAL | State list, delay, onion skin, tween/play, new/duplicate, frames/easing/FPS/loop, GIF/MP4 export (`tabs.rs:77-200`) | **No delete state**; no rename; delay edits mutate directly (`tabs.rs:110-120`); “Tween 3x” label is opaque | **None** for add (`app.rs:5298-5308`) or delay |
| 8 | Layers | PARTIAL | Blend, opacity, layer/object eye+lock, object swatches, selection, +Web Slice, +Layer, delete, duplicate (`tabs.rs:201-456`) | No rename, no drag-reorder, no nested layer groups; Web Layer cannot be deleted (`tabs.rs:437-439`) | Good here: blend (`218`), opacity (`239-241`), eye/lock (`275`, `290`, `337`, `358`) |
| 9 | Styles | PARTIAL | Library combo, live thumbnail grid, new/delete style (`bodies_styles.rs:4-332`) | No rename/import/export; 42×34 thumbnails; applying a style with nothing selected only changes the current fill/stroke (`app/object.rs:158-164`) | **None** for save/delete (`app/object.rs:198-229`) |
| 10 | Color Palette | PARTIAL | Selector/Mixers/Blender sub-tabs, swap, no-fill, stroke/fill hex, HLS/HSV/CMYK/RGB sliders, SV square, hue bar, harmonies (`panels/color.rs:6-347`) | **“Mixers” renders the same UI as Selector** (`color.rs:110` branches only for Blender); no alpha slider; hex fields give no invalid-input feedback (`color.rs:66-79`, `94-107`) | Undo on every slider tick (see §5.4) |
| 11 | Color Mixer | PARTIAL | Fill/stroke CS6 swatch popover, RGB sliders, hue ramp (`panels/mod.rs:747-828`) | RGB only, no alpha; popover is a second, different picker | Undo pushed per drag frame |
| 12 | Swatches | PARTIAL | CS6-style grid, left = fill, right = stroke (`bodies.rs:1004-1055`) | No scroll area, no add/remove/manage, no selection indicator; cell clamped 8-14 px (`bodies.rs:1007-1009`) | n/a |
| 13 | Info | PARTIAL | X/Y, W/H, R/G/B/A (`bodies.rs:1081-1125`) | R/G/B/A are the **current fill color**, not the pixel under the cursor; no unit/DPI display | n/a |
| 14 | Special Characters | WORKING | Fixed 45-glyph matrix, inserts glyph or appends to text (`bodies.rs:1160-1201`) | No scroll area, no search/categories; tiny set | Insert has undo (`app/object.rs:267`) |
| 15 | Image Editing | WORKING | Tool shortcuts, Flatten Bitmap, Adjust Colors row, Filters/Transform row (`bodies.rs:1202-1269`) | “ADJUST COLORS ▾” and “FILTERS & TRANSFORM ▾” are painted labels, not expandable menus (`bodies.rs:1229`, `1245-1249`) | Commands handled by app methods |
| 16 | Auto Shapes | WORKING | Square tile grid, vector previews, insert (`bodies.rs:1270-1331`) | No search; fixed 3-column layout | Insert pushes undo (`app/object.rs:232`) |
| 17 | Auto Shape Properties | PARTIAL | Corner radius, sides/inner ratio, or stroke width (`panels/mod.rs:830-901`) | Only a subset of parameters; no angle, text, or per-point controls | Mixed |
| 18 | Document Library | PARTIAL | Symbol list, Place Instance, Convert selection (`bodies.rs:1332-1364`) | No symbol preview, rename, delete, or edit; duplicates not detected | Place instance pushes object |
| 19 | Common Library | WORKING | 12 hard-coded UI widgets with painted previews (`panels/mod.rs:903-980`) | No search; previews use a hard-coded blue, ignoring the palette (`mod.rs:988`) | Insert handled by app |
| 20 | CSS Properties | PARTIAL | Generated CSS for the selected object + copy (`bodies.rs:1365-1391`) | Read-only, single object, no slice/HTML CSS, no editable fields | n/a |
| 21 | URL | PARTIAL | One URL field, four presets, assigns to slice (`panels/mod.rs:1144-1181`) | Hard-coded presets including the project repo and a mailto (`1166-1171`); no Alt/Target here | **None**: `set_selected_slice_meta` does not push undo (`app.rs:2540-2544`) |
| 22 | Behaviors | PARTIAL | List, add from 5 canned behaviors, remove, per-row × (`panels/mod.rs:1183-1255`) | No edit dialog; event/action/info are fixed strings (`1208-1214`); only for Slice selection | Removal/add via app methods |
| 23 | Intelligence | PARTIAL | Sub-tabs Chat & Keys / Memory & RAG / MCP & API / SDK Docs (`bodies_intelligence.rs:5-248`) | “Chat & Keys” body is a summary row only (`229-246`); chat lives in a separate window (`dialogs/ai.rs:94-265`); memory notes show only a count, no list/delete (`106-132`); added third-party MCP servers have no list/remove (`167-196`); API enable/port/token apply immediately (`134-166`) | Settings are app state, not undo |
| 24 | Properties Inspector | WORKING | Multi-select summary, object type/name, X/Y/W/H with aspect lock, fill/stroke/width/opacity/blend, shape-specific rows, text, slice, full gradient editor, live-filter stack with reorder (`properties.rs:9-1570`) | No object lock/visibility; filters column forces 248-260 px min width (`978`, `1063`); many edits bypass undo (see §5.4) | Mixed (see §5.4) |
| 25 | Symbol Properties | PARTIAL | Place another instance, open library, convert selection (`properties.rs:1573-1624`) | No symbol edit/rename/duplicate/delete | Convert pushes undo |
| 26 | Welcome / Start card | PARTIAL | Banner, logo, recent list, create/extend links, resources | “Recent items” are hard-coded names that load the demo instead of files (`bodies.rs:1525-1566`); fixed 610×365 card with no scroll (`1398-1400`) | n/a |
| 27 | Bottom inspector tabs | WORKING | Properties / Symbol Properties / Intelligence tabs, collapsible, resizable (`layout/chrome.rs:535-593`) | Intelligence tab shares the same panel as the docked Intelligence panel | n/a |

**Panel summary:** 21 registered panels, 27 surveyed surfaces. Roughly 9 are fully working,
16 are partial, 0 are outright missing from the registry. No panel is a stub, but several are
thin (Auto Shape Properties, Symbol Properties, URL, Behaviors, CSS).

---

## 2. Dialog audit

All dialogs are immediate-mode `egui::Window`s. A shared helper claims to keep them consistent
(`dialogs/mod.rs:36-43`), but it is not actually modal: there is no dimming layer and no input
blocking, so the canvas and other windows stay interactive behind every dialog. Several dialogs
can be open at once; the global Escape handler closes a batch of them (`layout/shortcuts.rs:92-123`).

| Dialog | Fields present | vs Fireworks CS6 | OK / Cancel / Escape | Cancel reverts? | Validation / focus |
|--------|----------------|------------------|---------------------|-----------------|--------------------|
| New Document (`setup.rs:9-194`) | Preset, W, H, resolution + presets, canvas color (white/transparent/custom), size estimate, Template button | Good; adds presets. No “save as preset”, no bleed | Buttons: Template / Cancel / Create. Escape via global handler | **No**: W/H/DPI/color live in shared `app.new_doc_*` and stay edited after Cancel | No validation beyond clamps; **default focus = Template** (`mod.rs:164-168`), so Enter creates a template document (`setup.rs:151-168`) |
| Canvas Size (`setup.rs:197-393`) | Preset, W/H in px/in/% , anchor 3×3, constrain, units, resolution + presets, physical size label | Strong; CS6-like anchor grid | Fit to Objects / Cancel / Apply | **No**: resolution writes `app.doc_mut().dpi` directly (`setup.rs:327-333`); W/H mutate shared state every frame (`268-269`) | Clamps only; default focus = Fit to Objects |
| Image Size (`setup.rs:613-711`) | W, H, resolution, constrain, resample | Good | Cancel / OK | Doc unchanged until OK, but shared `new_doc_*` fields keep edited values | Clamps only; default focus = Cancel |
| Page Setup (`setup.rs:511-609`) | Paper, orientation, margin, fit, scale, print guides | Missing printer selection; otherwise CS6-ish | Print / Cancel / OK | **No**: all widgets edit `app.page_setup` live (`532-582`) | Clamps only |
| HTML Setup (`setup.rs:396-508`) | HTML style, extension, slices, center, viewport meta, doc background | Matches CS6 intent | Preview / Cancel / OK | **No**: widgets edit `app.html_setup` live (`419-475`) | None |
| Preferences (`setup.rs:714-803`) | Theme, grid spacing, three snap toggles, align-to-canvas, customize colors | Much thinner than CS6 (no General/Edit/Launch/Import categories) | Cancel / OK; Escape only via global handler | Yes for drafts; but theme is not previewed and the nested Custom Theme dialog applies live | Drafts seeded on open (`app.rs:4958-4964`) |
| Custom Theme (`dialogs/ai.rs:6-89`) | 18 palette color slots, reset dark/light | Not a CS6 dialog; useful | Apply / Cancel | Yes: draft stored in ctx temp data (`13-17`, `82-88`) | No contrast warning |
| AI Settings (`ai.rs:269-363`) | Endpoint, model, key (password) | n/a | Done / Cancel | Mostly yes, **except** “Test request” writes all three fields to app state and sends (`333-341`), so Cancel afterwards keeps them | No URL validation |
| Find & Replace (`find_replace.rs:7-200`) | Mode, match case, find/replace text, find/replace color, selection color extraction, match count, Find Next, Replace All, Close | Missing single Replace, regex, scope, hidden-object toggle (despite subtitle claiming hidden objects are included), replace-in-slices options | No OK/Cancel; Close only; Escape via global handler | Non-modal, no revert model | No empty-query validation; match count is live |
| File Browser (`file_browser.rs:13-830`) | Address bar, places, breadcrumb, filter, type filter (read), column list, filename, save type, export format/scale/quality/transparency, action, Cancel | Missing New Folder, recents, multi-select, sort headers, keyboard list navigation, favorite pinning | Action / Cancel; Escape closes and clears pending save/quit (`27`, `88-95`) | Export options are app-level drafts and do not touch the doc before confirm (test `file_browser.rs:1020-1046`); HTML options inside Export do mutate `app.html_setup` live (`718-732`) | Action button always enabled; empty filename is handled in `commit_file_dialog` (not verified here) |
| Saved Commands (`commands.rs:7-73`) | Command list with Run, new-command name, Save Step, Close | Not a CS6 dialog | Save Step / Close | n/a | **“Save Step” only stores a name** (`59-64`); no steps are defined; no delete/rename/reorder |
| Command Palette (`commands.rs:76-482`) | Search, grouped entries (actions, panels, filters, widgets, objects, commands), arrows/Enter | Good CS6+ feature | Close (Esc) | n/a | Focus requested every frame (`115-122`); no fuzzy match; Enter runs selected row |
| MCP / CLI Console (`mcp_cli.rs:7-104`) | Protocol line, CLI examples, sample requests, JSON input, dispatch, copy, output | n/a | Close only; Escape via global handler | n/a | No JSON validation before dispatch (errors surface as output) |
| Save Changes? / Quit (`confirm.rs:7-203`) | Document name, dirty count, Save/Don't Save/Cancel or Save All/Discard/Cancel | Good; buttons are keyboard-mnemonics | **Per-tab dialog has no Escape handling** and is not in the global Escape list (`shortcuts.rs:92-123`), only the quit dialog is; window × cancels the whole close queue (`confirm.rs:95-99`) | Yes (nothing is applied until a choice) | Default focus = Save/Save All (good) |
| About / Updates / Shortcuts (`about.rs:5-343`) | Version, links, workflow shortcuts, update check, reset data; shortcuts filter | Good | Close | n/a | Shortcut list is hard-coded and already inconsistent with the real key table (`about.rs:267-311`) |
| Splash (`splash.rs:5-77`) | 2.4 s fading logo | Good | Any click or Escape skips (`13-19`) | n/a | Non-interactable overlay |
| Welcome (`splash.rs:79-119`) | 624×412 window around a fixed 610×365 card, checkbox, two CTAs | CS6 welcome-like | Window × / “Don't show again” | n/a | No scroll: clips at small viewports |

### Dialog-level findings

1. **Enter activates the wrong button.** `dialog_action_bar` defaults focus to index 0 (`dialogs/mod.rs:164-168`) and Enter triggers the focused button (`197-201`). In New Document that is “Template: Web Hero”, in Canvas Size “Fit to Objects”, in HTML Setup “Preview in Browser”. Enter should activate the primary action (Create / Apply / OK).
2. **Button order is inconsistent.** Most dialogs place the primary action at the far right (Create, Apply, OK, Open), but the Save Changes / Quit dialogs place Cancel at the far right (`confirm.rs:56-60`, `168-172`). That is the Windows convention, but it differs from the rest of this app.
3. **Cancel is often not a cancel.** HTML Setup, Page Setup, Canvas Size (DPI + shared W/H) and the Export dialog's HTML options all edit live app/document state; only Custom Theme, AI Settings (mostly) and Preferences use drafts.
4. **Duplicated titles.** Window title and body header repeat the same heading in Find & Replace (`find_replace.rs:15-23`), MCP Console (`mcp_cli.rs:14`, `24-29`), AI Settings (`ai.rs:287`, `295-300`) and both confirm dialogs (`confirm.rs:23`, `32-37`; `121`, `130-139`).
5. **Escape coverage is ad hoc.** Some dialogs handle Escape locally (`file_browser.rs:27`, `setup.rs:401`, `516`, `commands.rs:478`), others rely on the global handler, and the per-tab Save Changes dialog has neither.
6. **Fixed minimum widths exceed narrow modes.** About/MCP use `min_width(520)` (`about.rs:116`, `mcp_cli.rs:21`), confirm uses 400-420 (`confirm.rs:29`, `127`), file browser 420 (`file_browser.rs:40-47`). The app deliberately enters “Mobile Mode” below 600 px (`layout.rs:57-58`), so these can fill or exceed the viewport. Only HTML Setup adapts (`setup.rs:403`).
7. `about_dialog` calls `.anchor()` twice (`about.rs:119-120`) — harmless but indicates copy-paste drift.

---

## 3. Widget quality and layout

### 3.1 Hit targets

| Control | Size | Evidence |
|---------|------|----------|
| Panel header chevron | 14×14 | `panels/mod.rs:124-126` |
| Panel tab | 19 px tall, min 24 px wide | `panels/mod.rs:186`, `1492` |
| Header close / menu buttons | 18×18 | `panels/mod.rs:1390-1397` |
| Tool button | 20 or 24 px square | `panels/tools.rs:279-281` |
| Layer eye/lock cells | 16×16 | `bodies.rs:1127-1145` |
| Align / Path icon buttons | 22×20 and 22×18 | `bodies.rs:322`, `363` |
| Swatch cells | 8-14 px | `bodies.rs:1007-1009` |
| Optimize palette chips | 10 px | `bodies.rs:218` |
| CS6 color-popover swatch matrix | 11 px cells | `panels/mod.rs:563` |
| Gradient stop thumbs | 8×8 | `properties.rs:839-842` |
| Harmony swatches | 13 px | `color.rs:325` |
| Fill/stroke wells (overlapping) | 16×16, offset by 6 px | `tools.rs:719-724` |

The 16 px icon cells and 10-11 px swatches have tooltip-only affordances and no keyboard focus
state; they are usable with a mouse but below a comfortable target. The footer wells overlap:
the stroke well is allocated on top of the bottom-right 6 px of the fill well (`tools.rs:719-724`),
so a click near the fill well's corner goes to stroke.

### 3.2 Truncation and clipping

- Panel-group tab labels are clipped with a clip rect but **no ellipsis** (`panels/mod.rs:1517-1525`), so long labels are cut mid-glyph.
- The iconic dock truncates by **bytes**, not chars (`layout.rs:1756-1760`): `title.truncate(9)` would panic on a non-ASCII title. All current titles are ASCII, so it is latent.
- The bottom-dock tab strip has no overflow handling at all: tab widths are `(12 + len*5.6).min(132)` and laid out left-to-right (`panels/mod.rs:183-237`); at a narrow window they run under the ≡ glyph.
- The welcome card is a fixed 610×365 allocation (`bodies.rs:1398-1400`) inside a 624×412 window (`splash.rs:84-98`) with no scroll; on short screens it clips.
- Document tab labels use the intentional `compact_tab_label` ellipsis (`layout/chrome.rs:24-32`), which is the good pattern the panel tabs should reuse.

### 3.3 Nested scrolling and fixed heights

- `panel_group_widget` wraps every body in a vertical `ScrollArea` (`panels/mod.rs:1584-1595`); `properties_panel` adds a second `ScrollArea::both` (`properties.rs:12-14`), and `color_panel`/`color_mixer_panel` add their own (`color.rs:9-14`, `mod.rs:749-754`). Nested scroll regions fight for wheel input.
- Many panels cap content with magic heights instead of the available height: Pages 114 px (`tabs.rs:15`), States 110 (`83`), History 100 (`bodies.rs:264`), live filters 88 (`properties.rs:1066`), CSS 84 (`bodies.rs:1380`), Styles 48-180 (`bodies_styles.rs:72`). In a tall dock this wastes space; in a short one it clips.
- Special Characters and Swatches have **no** scroll area (`bodies.rs:1160-1201`, `1004-1055`).
- The Properties filter list enforces `min_width(248-260)` (`properties.rs:978`, `1063`); combined with the fixed right dock (210-540 px, `layout.rs:234-244`) it can force horizontal scrolling.

### 3.4 Control-style and undo inconsistencies

- Mixed widget vocabularies in the same panel: `ui.small_button`, `egui::Button::small`, `selectable_label`, `selectable_value`, painter-drawn rows and raw `interact` rects (e.g. `bodies.rs:268-270` vs `bodies.rs:322` vs `bodies_styles.rs:313-318`). The visual result varies by pixel height and hover treatment.
- Row heights vary across adjacent rows: 18, 19, 20, 21, 22, 23, 24 px (`tools.rs:701`, `mod.rs:85`, `bodies.rs:322`, `tabs.rs:277`, `chrome.rs:146`, `file_browser.rs:391`).
- **Undo gaps** (edits applied with no history step): text size (`properties.rs:2473`), bold/italic/underline/align (`2508-2538`), corner radius (`2442`), polygon params (`2450`), font family (`2481`), slice meta from the URL panel (`app.rs:2540`), page add/delete/duplicate (`app.rs:5286`, `tabs.rs:53-73`), state add (`app.rs:5298`), style save/delete (`app/object.rs:198-229`).
- **Undo spam**: the CS6 color popover and gradient editor call setters that push an undo step on every changed frame (`panels/mod.rs:590-596`, `properties.rs:952-954` → `app.rs:2401-2402`, `2428-2430`). A single drag can create dozens of history entries.

### 3.5 Spacing and alignment

- Each panel overrides `item_spacing` locally with different values: zero in the group header (`mod.rs:1306`), 2 (`color.rs:8`), 3 (`tabs.rs:260`), 4 (`bodies.rs:397`), 6 (`styles`). There is no shared panel spacing token.
- Section bands and labels are painted at hard-coded font sizes 9.0-11.5 (`tools.rs:424`, `mod.rs:226`, `bodies.rs:964`, `bodies_styles.rs:171`).
- Right-side action clusters use `right_to_left` in some panels and plain horizontal in others (`tabs.rs:52`, `bodies.rs:243`, `properties.rs`), so button order differs between panels.

---

## 4. Docking, resizing, collapsing, visibility and hotkeys

**What works**

- Right dock is resizable (210-540 px), can move left/right/float, and collapses to an iconic strip (`layout.rs:212-359`, `1648-1839`).
- Bottom inspector is resizable by a custom 4 px grip, double-click resets to 128 px, and its height is app-owned and persisted (`layout/chrome.rs:544-564`).
- Panel groups have a 5 px bottom splitter, clamped 72-520 px, double-click restores the panel's default height (`panels/mod.rs:1600-1623`).
- Groups and tabs can be dragged, merged, stacked, torn off and re-docked; drop targets and ghost previews exist (`layout.rs:553-745`, `panels/mod.rs:1296-1356`).
- Floating groups snap magnetically to edges and to each other (`panels/geometry.rs:8-93`).
- Workspace presets, iconic mode, window-menu visibility toggles and reset layout exist (`menus.rs:1571-1634`, `app.rs:1265-1345`).
- Layout persistence covers panel groups, tool zone, right-dock collapsed state and bottom height (`persistence.rs:43-49`, `107-115`, `156-164`).

**Gaps and defects**

1. **Dock width is not persisted.** The workspace snapshot stores zone/collapse/bottom height but not the right-dock width set by the egui splitter (`persistence.rs:43-49`). Unless egui memory is persisted separately, the width resets on restart.
2. **Floating groups cannot be resized horizontally.** `floating_width` is only copied from the parent or set at creation (`layout.rs:474-486`, `571`, `617`); only body height has a splitter.
3. **Two different ≡ behaviors.** In the right dock the ≡ opens a real options menu (`panels/mod.rs:1418-1478`); in `panel_impl` (bottom dock) the same glyph just cycles tabs (`panels/mod.rs:270-276`, tooltip “Panel Options — Click to cycle panel tab”). A menu affordance that cycles content is misleading.
4. **Status text promises a control that does not exist.** Undocking reports “click 📌 to dock” (`app.rs:1501`), but no pin control is drawn anywhere in the group header.
5. **Shortcut metadata is wrong in three places at once.**
   - `PanelId::shortcut()` (`app.rs:299-317`) says Styles = Ctrl+F11, Document Library = Shift+F11, Info = Alt+Shift+F12, URL = Alt+Shift+F10, Behaviors = Shift+F3.
   - The real key table maps Shift+F11 → Styles, F7 → Document Library, F12+Ctrl+Alt → Info, and has no URL or Behaviors binding (`layout/shortcuts.rs:283-297`).
   - The Window menu prints `PanelId::shortcut()` (`menus.rs:1602`), and the About shortcut list repeats yet another version (`about.rs:267-311`).
   - Tools/Properties menu rows say Ctrl+F2 / Ctrl+F3 (`menus.rs:1582`, `1586`) while the actual bindings are plain F2 / F3 (`shortcuts.rs:283-284`).
6. **No keyboard panel management.** Panels can be focused by function keys, but cannot be moved, resized, reordered or torn off from the keyboard.
7. **Visibility is a flat list.** The Window menu shows all 21 panels as one ungrouped list (`menus.rs:1600-1607`), unlike CS6's grouped submenus, and “visible” is computed per tab membership (`app.rs:1397-1405`) while closing the last tab deletes the group (`app.rs:1478-1492`).
8. **Escape closes dialogs unconditionally** (`shortcuts.rs:92-123`), even when a combo box or popup inside the dialog is open, because the popup and dialog both react to the same key.

---

## 5. Theme and visual quality

**Strengths**

- Two measured CS6 palettes (charcoal dark, classic light), System and Custom modes (`theme.rs:12-171`).
- Square corners everywhere, CS6-like 1 px strokes, compact menu margin and 21 px interact height (`theme.rs:174-258`).
- Contrast is covered by unit tests for text on all surfaces and for accent labels (`theme.rs:290-327`).
- Dense information layout is broadly faithful to CS6: small tab strips, icon grids, color wells and a bottom inspector.

**Issues**

1. **Documented palette does not match the constants.** The comment cites `#2F5D8A` / `#E8A33D` accents (`theme.rs:73-75`), but `DARK.accent` is `#3A72A8` (`theme.rs:84`) and the banner is `#383216` / `#F8CA18` (`theme.rs:92-93`). Light accent is `#2A6FAF` (`theme.rs:108`).
2. **Dim text fails WCAG AA at its actual size.** `text_dim` is only required to reach 3:1 (`theme.rs:316-320`), but it is used for 9-10.5 px labels all over the UI (`tools.rs:424`, `mod.rs:226`), where AA requires 4.5:1.
3. **Hard-coded colors bypass the theme.** The Common Library preview always paints a blue `Color32::from_rgb(56,132,238)` (`panels/mod.rs:988`) and the Styles checkerboard switches on `is_dark()` with literal grays (`bodies_styles.rs:88-97`). Custom themes will not recolor these.
4. **Typography has no scale.** Body 12.5 / button 12 / small 10.5 / heading 15.5 are centrally set (`theme.rs:233-257`), but panels paint at 8.0, 8.5, 9.0, 9.5, 10.0, 10.5, 11.0, 11.5 and 12.0 ad hoc (`bodies.rs:964`, `tools.rs:424`, `layout/chrome.rs:204`, `mod.rs:226`).
5. **Mixed icon language.** Vector phosphor icons sit beside text glyphs and emoji: `×`, `≡`, `▸/▾`, `⇄`, `⊘`, `⋮⋮`, `⚙`, `📋`, `🌈`, `🗑` (`mod.rs:637`, `703`, `properties.rs:1096`, `1168`, `bodies_styles.rs:314`). Emoji render differently per platform and clash with the monochrome CS6 look.
6. **Density is high but uneven.** CS6-like panels are dense; dialogs are airier with duplicated headers and wide fixed widths. The default right dock's groups total roughly 930 px of content (`app.rs:1048-1132`), which overflows a 900 px window and relies on an outer scroll.

---

## 6. Prioritized polish list

### P0 — correctness / data-loss risk

1. **Fix dialog default focus and Enter.** Default to the primary action; never let Enter fire Template / Fit / Preview. `dialogs/mod.rs:164-201`, `setup.rs:151-159`.
2. **Make Cancel a cancel in Canvas Size, Page Setup, HTML Setup and Export HTML options.** Use draft structs (as Preferences/Custom Theme already do) and commit only on OK. `setup.rs:268-269`, `327-333`, `419-475`, `532-582`, `file_browser.rs:718-732`.
3. **Close undo gaps and stop undo spam.** Add single history steps for page/state/style operations and text/shape parameter edits; coalesce color/gradient drags into one step. `tabs.rs:53-73`, `app.rs:5286-5308`, `app/object.rs:198-229`, `properties.rs:952-954`, `mod.rs:590-596`.
4. **Unify shortcut metadata with the real key table** and regenerate the Window menu and About list from it. `app.rs:299-317`, `layout/shortcuts.rs:283-297`, `menus.rs:1582-1602`, `about.rs:267-311`.
5. **Add Escape handling to the per-tab Save Changes dialog** and make Escape close topmost popup first, then the dialog. `confirm.rs:7-103`, `shortcuts.rs:92-123`.

### P1 — misleading or broken controls

6. **Path panel:** wire each button to a distinct operation or remove it; implement anti-alias instead of a status string; make point-selection icons actually select points. `bodies.rs:680-691`, `734-757`, `866-897`, `934-943`, `950-971`.
7. **Color Palette:** give “Mixers” its own UI (or remove the sub-tab); add alpha; show invalid-hex feedback. `color.rs:110`, `66-107`.
8. **Info panel:** show the sampled pixel under the cursor (and selection size in document units), not the current fill RGBA. `bodies.rs:1087-1123`.
9. **States / Pages:** add delete/rename/reorder, and make all list mutations undoable. `tabs.rs:53-73`, `77-200`.
10. **Unify the two color pickers** (footer picker vs CS6 popover) and fix the overlapping 16 px wells. `tools.rs:719-771`, `mod.rs:550-721`.
11. **Truncate tab labels with an ellipsis and by chars, not bytes.** `mod.rs:1517-1525`, `layout.rs:1756-1760`.
12. **Make dialogs truly modal** (dim + block input) and enforce one dialog family at a time. `dialogs/mod.rs:36-43`.
13. **Responsive dialogs:** lower min widths, add scroll to the welcome card, and size windows to the viewport. `about.rs:116`, `mcp_cli.rs:21`, `bodies.rs:1398-1400`, `splash.rs:84-98`.
14. **Eliminate nested scroll areas** in Properties/Color inside the group scroll. `properties.rs:12-14`, `mod.rs:1584-1595`.

### P2 — consistency and taste

15. Consolidate typography into named text styles; stop painting ad-hoc 8-11 px sizes.
16. Replace emoji/text glyphs with the existing vector icon set.
17. Replace magic max-heights with `available_height()`; add scroll to Special Characters and Swatches.
18. Add focus rings to painter-drawn icon buttons (currently no keyboard focus indication).
19. Remove duplicate dialog titles; remove the duplicate `.anchor` call. `about.rs:119-120`.
20. Persist right-dock width; add a horizontal resize grip to floating groups. `persistence.rs:43-49`, `layout.rs:474-486`.
21. Make Intelligence settings apply on an explicit Apply; list and allow removal of memory notes and third-party MCP servers. `bodies_intelligence.rs:106-196`.
22. Give the URL panel Alt/Target and undo; give Behaviors an edit dialog. `panels/mod.rs:1144-1255`, `app.rs:2540`.
23. Make the bottom dock ≡ open the same options menu as the right dock. `mod.rs:270-276` vs `1418-1478`.
24. Replace hard-coded Welcome “recent items” with real recent files (the Jump List already has a recent-file list, `shell_windows.rs:44-94`).
