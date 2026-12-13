# FireCraft GUI Audit 01 — Menu Bar & Command Dispatch

**Repo:** `C:\Repos\FireCraft` · local `app` crate v0.3.19 (`app/Cargo.toml:3`) · branch `plan/two-tree-editor-consolidation-2026-12` · commit `4bce3c3`. Deployed web app is v0.3.18; any behavior that depends on a 0.3.19-only change is flagged "verify against deployed build".

**Files read in full:** `app/src/menus.rs`, `app/src/commands.rs`, `app/src/layout/shortcuts.rs`.
**Traced dispatch targets in:** `app/src/app.rs`, `app/src/app/edit.rs`, `app/src/app/arrange.rs`, `app/src/app/object.rs`, `app/src/app/files.rs`, `app/src/layout.rs`, `app/src/dialogs/*`.

## Architecture note (affects the whole audit)

There is **no `run_action` dispatcher** in this tree. The menu bar calls `FireCraft` methods directly (`menus.rs:742-1658`). A unified `CommandRegistry` exists (`commands.rs:1-3`, "shared by UI, CLI, MCP, and Command Palette"), but the menu bar never uses it: its only callers are the command palette (`dialogs/commands.rs:342,375`), MCP (`mcp.rs:927,956,1187`) and a host request path (`app.rs:5497`). So menu rows bypass the registry's scope/precondition validation, and the same command can behave differently in the menu versus the palette.

### Classification legend

| Label | Meaning |
|---|---|
| **REAL** | Performs the operation. Undo is noted when it is *not* pushed. |
| **STATUS-ONLY** | Only sets status text / view state; no document operation. |
| **NO-OP** | Handler runs but does nothing meaningful for the advertised command. |
| **INERT** | Disabled row, or no handler. |
| **DUP/WRONG** | Wrong action, wrong label, conflicting shortcut, or duplicate exposure. |
| **DIALOG-ONLY** | Opens a dialog that is itself incomplete. **None found** (all flags have a rendered dialog; `dialogs/*.rs` contains no TODO/placeholder markers). |
| **INFO** | Non-interactive summary row (`MenuNav::info_row`, `menus.rs:128-141`). |

Enabled-state gating: `has_sel = app.selected.is_some() || !app.selected_set.is_empty()` (`menus.rs:890,1069,1110,1422`); `multi_sel = selected_set.len() >= 2` (`menus.rs:1111`); `is_group` (`menus.rs:1112-1114`).

---

## 1. Menu-by-menu enumeration

### File (`menus.rs:742-884`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| New… | Ctrl+N | always | `open_new_document_dialog` | REAL | `menus.rs:744`; dialog `app.rs:4809-4820`, rendered `layout.rs:734` |
| New from Template ▸ (5 presets) | — | always | `create_template_document` | REAL | `menus.rs:747-781`; `app.rs:5310-5328`. Not keyboard reachable (see §5.2) |
| Open… | Ctrl+O | always | `begin_file_dialog(Open)` | REAL | `menus.rs:782`; `app.rs:5345` |
| Open Recent ▸ (8 max) | — | always | `open_path` | REAL | `menus.rs:785-806`; `files.rs:199`. Empty state is a label |
| Browse in Bridge… (not available) | — | **disabled** | none | **INERT** | `menus.rs:809` |
| Close | Ctrl+W | always | `request_close_active_tab` | REAL | `menus.rs:811`; `files.rs:486` |
| Close All | — | `sessions.len() > 1` | `request_close_document_tabs(all)` | REAL | `menus.rs:814-817`; `files.rs:494` |
| Save | Ctrl+S | always | `save_current` | REAL | `menus.rs:819`; `files.rs:120-129` |
| Save As… | Ctrl+Shift+S | always | `begin_file_dialog(Save)` | REAL | `menus.rs:822` |
| Save a Copy… | — | always | `begin_file_dialog(Export)`, then restores `current_path` | REAL | `menus.rs:825-829`. Uses **Export** formats, not native save; the save/restore of `current_path` (`826,828`) is redundant because `begin_file_dialog` never mutates it (`app.rs:5345-5400`) |
| Save All | — | always | `save_all_documents` | REAL | `menus.rs:830`; `app.rs:5107-5135` |
| Revert | — | `current_path.is_some()` | `revert_active_document` | REAL | `menus.rs:833`; `files.rs:231-256`. **Discards unsaved edits with no confirmation** |
| Import… | Ctrl+R | always | `begin_file_dialog(Import)` | REAL | `menus.rs:837` |
| Export… | Ctrl+Shift+R | always | `begin_file_dialog(Export)` | REAL | `menus.rs:840` |
| Image Preview… | Ctrl+Shift+X | always | `open_image_preview_dialog` | REAL | `menus.rs:843`; `app.rs:4968`; dialog rendered `layout.rs:738` |
| Image Preview (4-Up)… | — | always | sets `view_mode = FourUp` + status | **STATUS-ONLY** | `menus.rs:846-849`. Ellipsis implies a dialog; it only switches view (same state as View ▸ 4-Up, `menus.rs:1012`) |
| Export HTML5 + CSS… | — | always | export dialog, name `index<ext>` | REAL | `menus.rs:850-853` |
| HTML Setup… | — | always | `show_html_setup_dialog` | REAL | `menus.rs:854`; `layout.rs:740` |
| Preview in Browser | **F12** | always | `preview_in_browser` | REAL | `menus.rs:857`; `app.rs:5016`. **F12 is not wired** (see §3) |
| Page Setup… | — | always | `show_page_setup_dialog` | REAL | `menus.rs:861`; `layout.rs:741` |
| Print… | — | always | `print_document` | REAL | `menus.rs:864`; `app.rs:5071`. No Ctrl+P shortcut (CS6 uses it) |
| Batch Process / MCP Console… | — | always | `show_mcp_dialog` | REAL | `menus.rs:868`. Third differently-labelled entry for the same dialog (see §6) |
| Canvas Size… | — | always | `open_canvas_size_dialog` | REAL | `menus.rs:871`; duplicate of Modify ▸ Canvas ▸ Canvas Size (`menus.rs:1122`) |
| Welcome Screen… | — | always | `show_welcome` | REAL | `menus.rs:874`; duplicate of Help ▸ Welcome (`menus.rs:1641`) |
| Install App (PWA)… | — | always | `trigger_pwa_install` | REAL (wasm) / STATUS-ONLY (native) | `menus.rs:877`; `app.rs:6528-6546` |
| Exit | Ctrl+Q | always | `request_quit` | REAL | `menus.rs:881`; `files.rs:432` |

### Edit (`menus.rs:886-982`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Undo | Ctrl+Z | `!undo.is_empty()` | `undo_action` | REAL | `menus.rs:892`; `edit.rs:10-36` |
| Redo | Ctrl+Y | `!redo.is_empty()` | `redo_action` | REAL | `menus.rs:895`; `edit.rs:38-64` |
| Insert ▸ New Layer | — | always | `add_layer` | REAL | `menus.rs:900`; `app.rs:5269` (undo) |
| Insert ▸ New Page | — | always | `add_page` | REAL **without undo** | `menus.rs:905`; `app.rs:5286-5296` |
| Insert ▸ New Animation State | — | always | `add_state` | REAL **without undo** | `menus.rs:910`; `app.rs:5298-5308` |
| Insert ▸ New Symbol… (F8) | F8 | `has_sel` | `convert_selection_to_symbol` | REAL | `menus.rs:916-923`; `object.rs:85-114` (undo). Ellipsis but no dialog |
| Insert ▸ Rectangular Slice | — | always | `insert_slice(false)` | REAL | `menus.rs:924`; `object.rs:289-328` |
| Insert ▸ Hotspot | — | always | `insert_slice(true)` | REAL | `menus.rs:929` |
| Find and Replace… | Ctrl+F | always | `show_find_replace` | REAL | `menus.rs:935`; `layout.rs:742` |
| Cut | Ctrl+X | `has_sel` | `cut_selected` | REAL | `menus.rs:939`; `edit.rs:534` |
| Copy | Ctrl+C | `has_sel` | `copy_selected` | REAL | `menus.rs:942`; `edit.rs:476` |
| Copy HTML / CSS Code… | Ctrl+Shift+C | `has_sel` | `copy_selected_css` | REAL | `menus.rs:945`; `object.rs:1458-1465`. No dialog, so the ellipsis is wrong |
| Paste | Ctrl+V | always | `paste` | REAL | `menus.rs:948`; `edit.rs:546` |
| Paste Attributes | Ctrl+Alt+Shift+V | `has_sel` + clipboard | `paste_attributes` | REAL | `menus.rs:951-959`; `edit.rs:949`. **Shortcut not implemented** (§3) |
| Clear | Backspace | `has_sel` | `delete_selected` | REAL | `menus.rs:960`; `edit.rs:78` |
| Duplicate | **Ctrl+D** | `has_sel` | `duplicate_selected` | REAL | `menus.rs:964`; `edit.rs:132` |
| Clone | Ctrl+Shift+D | `has_sel` | `clone_selected` | REAL | `menus.rs:967`; `edit.rs:237` |
| Crop Document to Selection | — | `has_sel` | `crop_canvas_to_rect` if bounds | REAL | `menus.rs:971-975`; `app.rs:5177`. Silent no-op if the selected object has no bounds |
| Preferences… | Ctrl+U | always | `open_preferences_dialog` | REAL | `menus.rs:976`; `app.rs:4958`; `layout.rs:737` |
| Keyboard Shortcuts… | — | always | `open_shortcuts_dialog` | REAL | `menus.rs:979`; `app.rs:4975`; `layout.rs:739` |

### View (`menus.rs:984-1065`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Zoom In | Ctrl++ | always | `zoom_by(ZOOM_STEP)` | REAL | `menus.rs:986`; `app.rs:5800` |
| Zoom Out | Ctrl+- | always | `zoom_by(1/ZOOM_STEP)` | REAL | `menus.rs:989` |
| Magnification 100% | Ctrl+1 | always | `set_zoom(1.0)` | REAL | `menus.rs:992`; `app.rs:5795` |
| Magnification 50% | Ctrl+5 | always | `set_zoom(0.5)` | REAL | `menus.rs:995` |
| Magnification 200% | Ctrl+2 | always | `set_zoom(2.0)` | REAL | `menus.rs:998` |
| Fit All in Window | Ctrl+0 | always | `fit_in_window` | REAL | `menus.rs:1001`; `app.rs:5805` |
| Full Screen / Hide Panels | Tab / F4 | always | `toggle_full_screen_canvas` | REAL | `menus.rs:1004`; `edit.rs:826`. Same toggle as Window ▸ Hide Panels (`menus.rs:1574`) |
| Original View / Preview View / 2-Up / 4-Up | — | always | `view_mode = mode` | REAL | `menus.rs:1008-1018` (check rows) |
| Rulers | Ctrl+Alt+R | always | `show_rulers = !` | REAL | `menus.rs:1020-1023` |
| Unit: Pixels / Inches / Centimeters / Millimeters (4 rows) | — | always | `ruler_unit = ru`, also forces rulers on | REAL | `menus.rs:1024-1036`; `RulerUnit::ALL` has 4 entries (`app.rs:333-338`). Rendered with a checkmark, not a radio dot |
| Grid | Ctrl+Alt+G | always | `show_grid = !` | REAL | `menus.rs:1037-1040` |
| Snap to Grid | Ctrl+Alt+Shift+G | always | `snap_to_grid = !` | REAL action, **shortcut not wired** | `menus.rs:1041-1044`; no matching arm in `shortcuts.rs` |
| Snap to Guides & Canvas | — | always | `snap_to_guides = !` | REAL | `menus.rs:1045-1048` |
| Snap to Objects (Smart Guides) | — | always | `snap_to_objects = !` | REAL | `menus.rs:1049-1052` |
| Guides | Ctrl+; | always | `show_guides = !` | REAL | `menus.rs:1053-1056` |
| Slice Guides & Overlay | — | always | `show_slices = !` | REAL | `menus.rs:1057-1060` |
| Onion Skinning | — | always | `onion_skin = !` | REAL | `menus.rs:1061-1064` |

### Select (`menus.rs:1067-1106`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Select All | Ctrl+A | always | `select_all` | REAL | `menus.rs:1070`; `edit.rs:741` |
| Deselect | **Ctrl+D** | `has_sel` | `clear_selection` + status | REAL action, **wrong shortcut** | `menus.rs:1073-1076`; Ctrl+D actually duplicates (§3) |
| Superselect / Next Object | Ctrl+Right | always | `cycle_selection(true)` | REAL | `menus.rs:1077`; `edit.rs:873` |
| Subselect / Previous Object | Ctrl+Left | always | `cycle_selection(false)` | REAL | `menus.rs:1080` |
| Select Similar | — | `has_sel` | `select_similar` | REAL | `menus.rs:1084`; `edit.rs:923` |
| Select Inverse | Ctrl+Shift+I | always | `select_inverse` | REAL | `menus.rs:1087`; `edit.rs:785`. Enabled even with nothing selected |
| Feather Edge… | Ctrl+Alt+Shift+D | `has_sel` | `add_live_effect(GaussianBlur radius 3)` | **WRONG** | `menus.rs:1090-1095`. "Feather" is not a blur filter on the object, and there is no dialog despite the ellipsis; shortcut not wired |
| Expand Marquee (+4 px)… | — | `has_sel` | `expand_selected_bounds(4.0)` | **WRONG** | `menus.rs:1097`; `object.rs:1047-1057` resizes the *object's* bounds, not the marquee; ellipsis but no dialog |
| Contract Marquee (-4 px)… | — | `has_sel` | `expand_selected_bounds(-4.0)` | **WRONG** | `menus.rs:1100`; same |
| Convert Marquee to Path | — | `has_sel` | `convert_selected_to_path` | **WRONG** | `menus.rs:1103`; `object.rs:642` converts the selected object, not the marquee |

### Modify (`menus.rs:1108-1297`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Canvas ▸ Image Size… | — | always | `open_image_size_dialog` | REAL | `menus.rs:1117`; `app.rs:4882`; dialog `layout.rs:736` |
| Canvas ▸ Canvas Size… | — | always | `open_canvas_size_dialog` | REAL | `menus.rs:1122`; duplicate of `menus.rs:871` |
| Canvas ▸ Trim Canvas (Ctrl+Alt+T) | in label | always | `fit_canvas_to_contents` | REAL action, **shortcut not wired** | `menus.rs:1127`; `app.rs:5137` |
| Canvas ▸ Fit Canvas (Ctrl+Alt+F) | in label | always | `fit_canvas_to_contents` | **DUP** | `menus.rs:1132`; byte-for-byte same action as Trim. Ctrl+Alt+F *is* wired (`shortcuts.rs:334`) |
| Canvas ▸ Rotate Canvas 180° | — | always | `select_all`; `rotate_90` ×2; clear | **WRONG** | `menus.rs:1138`; `app.rs:5209-5216`. `rotate_90` only edits the primary selection via `with_selected_mut` (`arrange.rs:609-665`), so one object rotates while the status says the canvas did |
| Canvas ▸ Rotate Canvas 90° CW | — | always | `rotate_canvas_90` | **WRONG** | `menus.rs:1143`; `app.rs:5197-5201` only swaps canvas width/height through `resize_canvas`; objects are translated, never rotated |
| Canvas ▸ Rotate Canvas 90° CCW | — | always | `rotate_canvas_ccw_90` | **WRONG** | `menus.rs:1148`; `app.rs:5203-5207` same |
| Symbol ▸ Convert to Symbol… (F8) | F8 | `has_sel` | `convert_selection_to_symbol` | REAL | `menus.rs:1156`; no dialog despite the ellipsis |
| Symbol ▸ Tween Instances (3-Step)… | — | `has_sel` | `tween_selected_across_states` | REAL **without undo** | `menus.rs:1164`; `object.rs:18-37` mutates states without `push_undo`; no dialog |
| Arrange ▸ Bring to Front | Ctrl+Shift+↑ | `has_sel` | `reorder_selected(true)` | REAL | `menus.rs:1175`; `arrange.rs:667` (undo) |
| Arrange ▸ Bring Forward | Ctrl+↑ | `has_sel` | `reorder_selected_step(true)` | REAL | `menus.rs:1183`; `arrange.rs:363` |
| Arrange ▸ Send Backward | Ctrl+↓ | `has_sel` | `reorder_selected_step(false)` | REAL | `menus.rs:1191` |
| Arrange ▸ Send to Back | Ctrl+Shift+↓ | `has_sel` | `reorder_selected(false)` | REAL | `menus.rs:1199` |
| Align ▸ Left / Center H / Right / Top / Center V / Bottom (6) | — | `has_sel` | `align_selected_to_canvas(op)` | REAL | `menus.rs:1208-1221`; `arrange.rs:6-73` (undo). Only canvas-relative; no distribute/space/match-size entries |
| Transform ▸ Rotate 90° CW | **Ctrl+9** | `has_sel` | `rotate_90` | REAL action, **shortcut not wired** | `menus.rs:1225`; no Ctrl+9 arm in `shortcuts.rs` |
| Transform ▸ Rotate 90° CCW | **Ctrl+7** | `has_sel` | `rotate_ccw_90` | REAL action, **shortcut not wired** | `menus.rs:1233` |
| Transform ▸ Flip Horizontal | — | `has_sel` | `flip_horizontal` | REAL | `menus.rs:1241`; `arrange.rs:426` |
| Transform ▸ Flip Vertical | — | `has_sel` | `flip_vertical` | REAL | `menus.rs:1249` |
| Combine Paths ▸ Join Paths | Ctrl+J | `has_sel` | `combine_paths_op("join")` | REAL | `menus.rs:1260`; `object.rs:520` (undo) |
| Combine Paths ▸ Split Paths | Ctrl+Shift+J | `has_sel` | `combine_paths_op("split")` | REAL | `menus.rs:1261`; silently no-ops (no status) when the selection is not a path with ≥4 points (`object.rs:837-869`) |
| Combine Paths ▸ Union / Intersect / Punch / Crop | — | `multi_sel` | `combine_paths_op(op)` | REAL | `menus.rs:1262-1265`; `object.rs:603-639` |
| Convert to Path | **Ctrl+Shift+P** | `has_sel` | `convert_selected_to_path` | REAL action, **shortcut not wired** | `menus.rs:1275`; `object.rs:642`; duplicate of Text ▸ Convert Text to Path |
| Simplify Path | — | `has_sel` | `simplify_selected_path` | REAL | `menus.rs:1278`; `object.rs:802` |
| Snap To Pixel | — | `has_sel` | `snap_selected_to_pixel` | REAL | `menus.rs:1281`; `object.rs:1264` |
| Flatten Selection | Ctrl+Alt+Shift+Z | `has_sel` | `flatten_selected_to_bitmap` | REAL | `menus.rs:1285`; `object.rs:1350`. Also bound to Ctrl+E (`shortcuts.rs:376`, undocumented) |
| Lock / Unlock Selection | Ctrl+Alt+L | `has_sel` | `toggle_lock_selection` | REAL **without undo** | `menus.rs:1288`; `edit.rs:803-824` never calls `push_undo` |
| Group | Ctrl+G | `multi_sel` | `group_selected` | REAL | `menus.rs:1291`; `edit.rs:164` |
| Ungroup | Ctrl+Shift+G | `is_group` | `ungroup_selected` | REAL | `menus.rs:1294`; `edit.rs:202` |

### Text (`menus.rs:1299-1369`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Current text summary | — | n/a | reads `selected_text_style` | INFO | `menus.rs:1304-1311`; `app.rs:2960` |
| Font: <family> ▸ list | — | always | `set_selected_font_family` | REAL **without undo**, primary selection only | `menus.rs:1316-1330`; `app.rs:2481-2490` uses `with_selected_mut` (`app.rs:2340`, no `push_undo`) |
| Size: <n> pt ▸ list | — | always | `set_selected_text_size` | REAL **without undo**, primary selection only | `menus.rs:1335-1354`; `app.rs:2473-2479` |
| Bold | Ctrl+B | always | `toggle_selected_text_bold` | REAL **without undo**; NO-OP when no text | `menus.rs:1356`; `app.rs:2508-2514`. No checkmark/state |
| Italic | Ctrl+I | always | `toggle_selected_text_italic` | REAL **without undo**; NO-OP when no text | `menus.rs:1359`; `app.rs:2516-2522` |
| Convert Text to Path | **Ctrl+Shift+P** | always | `convert_selected_to_path` | **NO-OP** for text | `menus.rs:1363`; `object.rs:779-783` sets status "Text outlines are not available…" and returns. Shortcut not wired |
| Check Spelling… | **Shift+F7** | always | `check_spelling` | **STATUS-ONLY** | `menus.rs:1366`; `edit.rs:278-288` only counts text objects and writes status. Shortcut not wired |

### Commands (`menus.rs:1371-1418`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Command Palette… | Ctrl+K | always | `show_command_palette = true` | REAL | `menus.rs:1373`; `layout.rs:1005` |
| MCP & Headless CLI Console… | — | always | `show_mcp_dialog = true` | REAL | `menus.rs:1376`; `layout.rs:1006` |
| Manage Saved Commands… | — | always | `show_commands_dialog = true` | REAL | `menus.rs:1379`; `layout.rs:743` |
| Repeat Last Command / Replay Steps | Ctrl+Shift+Y | always | `replay_last_action` | **DUP/WRONG** | `menus.rs:1382-1390`; `edit.rs:66-76` only duplicates the selection and re-adds `last_effect`; it does not replay the last command. Shortcut *is* wired (`shortcuts.rs:304`) |
| Creative ▸ Add Picture Frame | — | always | `command_add_picture_frame` | REAL | `menus.rs:1392`; `object.rs:1478` (undo) |
| Creative ▸ Add Drop Shadow Card | — | always | `command_add_shadow_card` | REAL | `menus.rs:1395`; `object.rs:1498` (undo) |
| Creative ▸ Convert to Grayscale | — | always | `apply_color_command("grayscale")` | REAL | `menus.rs:1398`; `object.rs:1293` (undo). Needs selection; status if none |
| Creative ▸ Convert to Sepia Tone | — | always | `apply_color_command("sepia")` | REAL | `menus.rs:1401` |
| Document ▸ Center Selection on Canvas | — | always | center_x then center_y | REAL | `menus.rs:1405-1408`; two undo snapshots |
| Document ▸ Distribute 3×3 Guides | — | always | `command_add_thirds_guides` | REAL **without undo** | `menus.rs:1409`; `object.rs:1527-1534` mutates guides without `push_undo` |
| Web ▸ Create Slice from Selection | — | always | `create_slice_from_selection` | REAL | `menus.rs:1412`; `object.rs:330` |
| Web ▸ Copy CSS3 Rules to Clipboard | — | always | `copy_selected_css` | REAL | `menus.rs:1415`; duplicate of Edit ▸ Copy HTML / CSS (`menus.rs:945`) |

### Filters (`menus.rs:1420-1569`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Repeat <last filter> | Ctrl+Alt+Shift+X | `has_sel && last_effect.is_some()` | `repeat_last_filter` | REAL action, **shortcut not wired** | `menus.rs:1427-1440`; `app.rs:2799-2805`. Disabled state hides the sharpen fallback at `app.rs:2803` |
| Live effects summary rows | — | n/a | reads `effects` | INFO | `menus.rs:1441-1452` (one per effect, plus header) |
| Enable <effect> | — | per effect | `toggle_live_effect` | REAL | `menus.rs:1453-1462`; `app.rs:2774` (undo) |
| Remove <effect> | — | per effect | `remove_live_effect(idx)` then `break` | REAL | `menus.rs:1463-1466`; `app.rs:2667` (undo) |
| "Add live filter…" | — | n/a | none | INFO | `menus.rs:1470` |
| Adjust Color ▸ Brightness / Contrast | — | `has_sel` (whole block) | `add_live_effect(ColorAdjust)` | REAL | `menus.rs:1474`; `app.rs:2655` (undo) |
| Adjust Color ▸ Invert | hover text Ctrl+Alt+Shift+I | `has_sel` | `apply_color_command("invert")` | REAL action, **shortcut not wired** | `menus.rs:1483-1490`; hover text claims a chord that does not exist |
| Adjust Color ▸ Grayscale | — | `has_sel` | `apply_color_command("grayscale")` | REAL | `menus.rs:1491` |
| Adjust Color ▸ Sepia Tone | — | `has_sel` | `apply_color_command("sepia")` | REAL | `menus.rs:1495` |
| Blur ▸ Gaussian Blur… | — | `has_sel` | `add_live_effect(GaussianBlur)` | REAL | `menus.rs:1502`; ellipsis but no value dialog (values are edited in Properties) |
| Blur ▸ Box Blur (Bitmap) | — | `has_sel` | `run_bitmap_filter(Tool::Blur)` | REAL | `menus.rs:1509`; `app.rs:3883` |
| Sharpen ▸ Unsharp Mask (Bitmap) | — | `has_sel` | `run_bitmap_filter(Tool::Sharpen)` | REAL | `menus.rs:1516` |
| Shadow and Glow ▸ Drop Shadow / Inner Shadow / Outer Glow | — | `has_sel` | `add_live_effect(...)` | REAL | `menus.rs:1523,1533,1542` |
| Bevel and Emboss ▸ Inner Bevel | — | `has_sel` | `add_live_effect(Bevel)` | REAL | `menus.rs:1554` |
| Clear All Live Filters | — | `has_sel` | `clear_live_effects` | REAL | `menus.rs:1566`; `app.rs:2793` (undo) |

### Window (`menus.rs:1571-1634`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| Hide Panels | F4 / Tab | always | `toggle_full_screen_canvas` | REAL | `menus.rs:1574`; duplicate of View ▸ Full Screen (`menus.rs:1004`), different label and order |
| Main Toolbar | — | always | `show_main_toolbar = !` | REAL | `menus.rs:1578` |
| Tools | Ctrl+F2 | always | `show_tools_dock = !` | REAL | `menus.rs:1582`; matches `shortcuts.rs:283` |
| Properties | Ctrl+F3 | always | `show_bottom_inspector = !` | REAL | `menus.rs:1586`; matches `shortcuts.rs:284` |
| Intelligence | — | always | forces inspector visible, tab 2 | REAL, one-way | `menus.rs:1589-1594`: clicking can only turn it on; the check can never be cleared from this row |
| Application Full Screen | F11 | always | `toggle_window_fullscreen` | REAL | `menus.rs:1596`; `app.rs:6171` |
| 21 panel rows (`PanelId::ALL`) | per-panel `shortcut()` | always | `toggle_panel_visibility(pid)` | REAL | `menus.rs:1600-1607`; `app.rs:232-240`, `app.rs:1461-1476`. Checkmark means "active tab of an uncollapsed group in a visible dock" (`app.rs:1401-1408`), not "panel open" |
| Theme Dark / Light / System / Custom (4 radio rows) | — | always | `set_theme` | REAL | `menus.rs:1609-1618`; `app.rs:6568`. Extra versus CS6; duplicates the header theme combo (`menus.rs:569-591`) |
| Customize Theme… | — | always | `show_custom_theme_dialog` | REAL | `menus.rs:1619`; `layout.rs:745` |
| Reset Workspace Layout | — | always | resets flags + `apply_workspace_preset` | REAL | `menus.rs:1623-1633`; `app.rs:1265` |

### Help (`menus.rs:1636-1658`)

| Item | Shortcut shown | Enabled | Dispatches to | Class | Evidence / notes |
|---|---|---|---|---|---|
| FireCraft Help & Keyboard Shortcuts… | F1 | always | `open_shortcuts_dialog` | REAL | `menus.rs:1638`; `shortcuts.rs:282` |
| Welcome Screen… | — | always | `show_welcome = true` | REAL | `menus.rs:1641`; duplicate of File ▸ Welcome (`menus.rs:874`) |
| FireCraft Exchange (MCP / CLI)… | — | always | `show_mcp_dialog = true` | REAL | `menus.rs:1644`; duplicate of File/Commands entries |
| Load FireCraft Demo | — | always | `load_demo_showcase` | REAL | `menus.rs:1647`; `app.rs:5331` (undo). Also in the header Demos combo (`menus.rs:539`) |
| Check for Updates… | — | always | `show_update_dialog` + `check_for_updates` | REAL | `menus.rs:1651`; `app.rs:6426`. On wasm it only sets status (`app.rs:6487-6490`) |
| About FireCraft… | — | always | `show_about_dialog` | REAL | `menus.rs:1655`; `layout.rs:1007` |

---

## 2. Counts

Counts below are **top-level rows** (submenu headers counted once; their children are audited in the tables above and counted separately).

| Menu | REAL | STATUS-ONLY | INERT | NO-OP | DUP/WRONG | INFO | Total |
|---|---:|---:|---:|---:|---:|---:|---:|
| File | 24 | 1 | 1 | 0 | 0 | 0 | 26 |
| Edit | 15 | 0 | 0 | 0 | 0 | 0 | 15 |
| View | 23 | 0 | 0 | 0 | 0 | 0 | 23 |
| Select | 6 | 0 | 0 | 0 | 4 | 0 | 10 |
| Modify | 13 | 0 | 0 | 0 | 0 | 0 | 13 |
| Text | 4 | 1 | 0 | 1 | 0 | 2 | 8 |
| Commands | 11 | 0 | 0 | 0 | 1 | 0 | 12 |
| Filters | 7 | 0 | 0 | 0 | 0 | 2 | 9 |
| Window | 33 | 0 | 0 | 0 | 0 | 0 | 33 |
| Help | 6 | 0 | 0 | 0 | 0 | 0 | 6 |
| **Total** | **142** | **2** | **1** | **1** | **5** | **4** | **155** |

Submenu entries audited separately: **51 static rows** (5 templates, 6 Insert, 7 Modify ▸ Canvas, 2 Symbol, 4 Arrange, 6 Align, 4 Transform, 6 Combine Paths, 11 Filters) plus dynamic font/size/recent/effect lists. Of those, 48 are REAL and 3 are WRONG (canvas rotations). **DIALOG-ONLY: 0.**

Grand totals over static rows: **REAL ≈ 190 · DUP/WRONG 8 · STATUS-ONLY 2 · INERT 1 · NO-OP 1 · INFO 4.**

---

## 3. Shortcut collisions and unimplemented accelerators

`shortcuts.rs` matches events in one big `match`, first arm wins (`shortcuts.rs:212-440`).

### 3.1 Real collisions / contradictory bindings

| Chord | Menu claim | Actual binding | Evidence |
|---|---|---|---|
| **Ctrl+D** | Select ▸ Deselect (`menus.rs:1073`); Edit ▸ Duplicate (`menus.rs:964`) | `(Key::D, true, false, _) => Duplicate` wins | `shortcuts.rs:330`; bare `D` also resets colors (`shortcuts.rs:430`) |
| **Ctrl+Shift+P** | Modify ▸ Convert to Path (`menus.rs:1275`) **and** Text ▸ Convert Text to Path (`menus.rs:1363`) | Not bound. Ctrl+P opens the palette via `(Key::K, true, _, false) | (Key::P, true, false, false)` | `shortcuts.rs:321-323` |
| **Ctrl+Shift+C** | Edit ▸ Copy HTML / CSS (`menus.rs:945`) | Bound to `CopyCss` | `shortcuts.rs:325-327` (also Ctrl+Alt+C) |
| **Ctrl+Alt+Shift+I** | Filters ▸ Adjust Color ▸ Invert hover text (`menus.rs:1485`) | Not bound; Ctrl+Alt+I toggles Intelligence | `shortcuts.rs:347` |
| **Ctrl+Alt+Shift+D** | Select ▸ Feather Edge (`menus.rs:1090`) | Not bound | no matching arm |
| **Ctrl+Alt+Shift+V** | Edit ▸ Paste Attributes (`menus.rs:956`) | Not bound; Ctrl+V/Ctrl+Alt+V paste (`(Key::V, true, _, false)`) | `shortcuts.rs:329` |
| **Ctrl+Alt+Shift+G** | View ▸ Snap to Grid (`menus.rs:1042`) | Not bound | `shortcuts.rs:345` only has Ctrl+Alt+G (toggle grid) |
| **Ctrl+Alt+Shift+X** | Filters ▸ Repeat Last Filter (`menus.rs:1437`) | Not bound | no matching arm |
| **Ctrl+Alt+T** | Modify ▸ Canvas ▸ Trim Canvas label (`menus.rs:1127`) | Not bound | no matching arm |
| **Ctrl+9 / Ctrl+7** | Modify ▸ Transform rotations (`menus.rs:1225,1233`) | Not bound | only Num0/1/2/5 are mapped (`shortcuts.rs:337-341`) |
| **Shift+F7** | Text ▸ Check Spelling (`menus.rs:1366`) | Not bound | F7 and Ctrl+F7 are panel focus (`shortcuts.rs:289-290`) |
| **F12** | File ▸ Preview in Browser (`menus.rs:857`) | Not bound (F12 only with Shift+Alt for Info) | `shortcuts.rs:295` |

### 3.2 Inconsistent shortcut labels across surfaces

| Action | Labels found | Evidence |
|---|---|---|
| Canvas full screen | `Tab / F4` (View), `F4 / Tab` (Window), `Tab / F11` (header button tooltip) | `menus.rs:1004`, `menus.rs:1574`, `menus.rs:478` |
| Header fullscreen button | Tooltip says "Toggle Fullscreen (Tab / F11)" but calls `toggle_fullscreen` → `toggle_full_screen_canvas`, i.e. Tab/F4; F11 is *window* fullscreen | `menus.rs:471-481`; `app.rs:6511-6512`; `shortcuts.rs:277,280` |

### 3.3 Hidden / undocumented bindings

These work but appear in no menu: Ctrl+E flatten (`shortcuts.rs:376`), Ctrl+Alt+D duplicate (`:330`), Ctrl+Alt+V paste (`:329`), Ctrl+Shift+V paste (`:329`), Ctrl+Shift+N new (`:307`), Ctrl+Shift+W close tab (`:309`), Ctrl+Shift+F infinite canvas (`:348`), Ctrl+Alt+O open (`:308`), Ctrl+Shift+A deselect (`:315`), Ctrl+Alt+F fit canvas (`:334`), Insert fit window (`:338`), Shift+Q previous tool (`:349`), `[`/`]` brush size (`:350-351`), `,`/`.` state step (`:386-387`), Home/End first/last state (`:354-355`).

### 3.4 Input-capture hazards

- **Tab and Shift+Tab are swallowed globally** (`shortcuts.rs:154-168`) to toggle full screen / right dock, which blocks normal keyboard focus traversal of the UI.
- `Esc` is consumed unconditionally at `shortcuts.rs:92` and returns, so the later `(Key::Escape, false, false, false) => Deselect` arm (`shortcuts.rs:315`) is unreachable dead code.
- While a menu is open only arrows/Enter/Space/Escape are reserved (`shortcuts.rs:259-273`); letter keys still fire tool shortcuts, so menu type-ahead/mnemonics do not work (`S` selects the Stamp tool instead of jumping to a menu item).

---

## 4. Fireworks CS6 parity: missing and extra entries

CS6 reference here is from Fireworks CS6 menu knowledge and should be re-checked against the deployed CS6 build. The strongest evidence is the "handler exists but no menu entry" rows.

### 4.1 Missing entries whose handlers already exist in this tree

| Where | Missing entry | Handler that exists | Evidence |
|---|---|---|---|
| Text | Underline | `toggle_selected_text_underline` | `app.rs:2524-2530`; no reference in `menus.rs` |
| Text | Align Left/Center/Right/Justify | `set_selected_text_align` | `app.rs:2532`; not in `menus.rs` |
| Text | Insert Special Character | `insert_special_glyph` | `object.rs:258`; not in `menus.rs` |
| View | Fit Selection in Window | `fit_selection_in_window` | `app.rs:5810`; not in `menus.rs` |
| Modify | Distribute / Space / Match Size | `distribute_selected`, `space_selected`, `match_canvas_dimension` | `arrange.rs:75,286,229`; not in `menus.rs` |
| Modify ▸ Alter Path | Expand Stroke | `convert_stroke_to_fill` | `object.rs:1282`; not in `menus.rs` |
| Modify ▸ Alter Path | Reverse Path, Add/Delete Point, Round Points, Align Points | `reverse_selected_path`, `add_points_to_selected_path`, `delete_point_from_selected_path`, `round_selected_path_points`, `align_selected_path_points` | `object.rs:1059,1088,1158,1203,1217`; none in `menus.rs` |
| Modify ▸ Alter Path | Toggle Path Closed | `toggle_selected_path_closed` | `object.rs:1021`; not in `menus.rs` |
| Modify | Scale / Free Transform | `scale_selected` | `arrange.rs:416`; not in `menus.rs` |
| Window/misc | Place Symbol, Save/Delete Style, Insert Auto Shape | `place_symbol_instance`, `save_selection_as_style`, `insert_auto_shape` | `object.rs:138,212,231`; not in `menus.rs` |

Other CS6 menu entries not present at all: Edit ▸ Paste as Mask; Modify ▸ Animation submenu and Break Apart; Text ▸ Attach to Path / Detach from Path / Text Editor; Commands ▸ Run Script; Filters ▸ Noise / Other; Window ▸ open-document list and Cascade/Tile.

### 4.2 Extra entries (not in CS6, or re-labelled)

- Theme radio rows and Customize Theme in the Window menu (`menus.rs:1609-1621`) and the header theme combo (`menus.rs:569-591`).
- Command Palette, MCP console and Repeat Last Command in the Commands menu (`menus.rs:1373-1390`).
- Canvas Size in the File menu (`menus.rs:871`) — CS6 keeps it under Modify.
- Welcome Screen, Install App (PWA), Load Demo, Check for Updates (`menus.rs:874,877,1647,1651`).
- `New from Template` submenu in File (`menus.rs:747`) and `Image Preview (4-Up)…` (`menus.rs:846`).

---

## 5. UX issues

### 5.1 Menu rendering & state
1. **Checkmark used where CS6 uses a radio dot.** View ▸ ruler units (`menus.rs:1024-1036`), view modes (`menus.rs:1008-1018`) and theme rows (`menus.rs:1609-1618`) all render `✓` through `check_row` (`menus.rs:174-182`); only one can be true, so a radio marker would be correct.
2. **No checkmark for toggle-like items.** Bold/Italic (`menus.rs:1356,1359`), Lock/Unlock (`:1288`), Group/Ungroup (`:1291,1294`) are plain rows with no state indication even though the app knows the state.
3. **One-way check row.** Window ▸ Intelligence (`menus.rs:1589-1594`) can only be checked, never unchecked.
4. **Panel checkmarks mean "active visible tab"**, so an open-but-background panel shows unchecked and clicking it focuses rather than closes (`app.rs:1401-1408`, `app.rs:1461-1476`). This is surprising versus CS6, where the check means "open".
5. **Disabled-state styling.** `check_row` has no disabled path at all (`menus.rs:143-205`), and disabled `row` items never highlight but still consume layout (`menus.rs:53-59,85-89`). Only one row in the whole bar is disabled (`Browse in Bridge`, `menus.rs:809`).
6. **Submenu labels contain shortcut text** instead of a right-aligned accelerator column ("Bring to Front (Ctrl+Shift+↑)", "Trim Canvas (Ctrl+Alt+T)", "Convert to Symbol… (F8)", `menus.rs:1175,1127,1156`), while other rows use the shortcut column. Visually inconsistent.

### 5.2 Keyboard navigation
7. **Submenus are unreachable by keyboard.** `MenuNav::cursor` is only advanced by `row`/`check_row` (`menus.rs:53-59,152-153`); the 16 `ui.menu_button` headers (`menus.rs:747,785,899,1116,1154,1173,1207,1223,1258,1316,1335,1472,1500,1514,1521,1552`) are skipped, so ArrowDown/Enter can never open them. This affects ~half the Modify menu.
8. **Mnemonic underlines are incomplete.** `MENU_TITLES` only stores one underline position per title (`menus.rs:20-31`); Filters underlines `l` even though Alt+I also opens it (`shortcuts.rs:248`), and no item-level mnemonic underlines exist at all.
9. **Alt+letter mnemonics only work when no text field is focused** (`shortcuts.rs:176-209` returns early), which is normal, but they also conflict with tool letters once a menu is open (see §3.4).

### 5.3 Ellipsis / label consistency
10. Ellipsis but no dialog: Feather Edge, Expand/Contract Marquee (`menus.rs:1090,1097,1100`), Image Preview (4-Up) (`:846`), Copy HTML / CSS (`:945`), Convert to Symbol (`:1156`), Tween Instances (`:1164`), Check Spelling (`:1366`), Gaussian Blur (`:1502`).
11. Dialog but no ellipsis: Revert (`menus.rs:833`) reloads immediately with no confirm; Install App (PWA) (`:877`) is borderline.
12. "Marquee" labels that operate on objects (`menus.rs:1097-1104`) and "Feather" that applies a Gaussian blur (`:1090-1095`).

### 5.4 Destructive / silent behavior
13. **Revert discards unsaved edits without confirmation** (`menus.rs:833`; `files.rs:231-256`).
14. **Canvas rotation commands are misleading** (`menus.rs:1138-1152`; `app.rs:5197-5216`) as detailed above.
15. **Document mutations without undo:** Add Page, Add State (`app.rs:5286-5308`), Tween Instances (`object.rs:18-37`), Lock/Unlock (`edit.rs:803-824`), 3×3 Guides (`object.rs:1527-1534`), text size/family/bold/italic (`app.rs:2473-2522`).
16. **Text style commands only affect the primary selected object**, unlike fill/stroke commands which use `with_selection_mut` over the whole selection (`app.rs:2340-2354` vs `app.rs:2362-2395`).

### 5.5 Duplicates and grouping
17. MCP console appears three times with three labels: File ▸ Batch Process / MCP Console… (`menus.rs:868`), Commands ▸ MCP & Headless CLI Console… (`:1376`), Help ▸ FireCraft Exchange (MCP / CLI)… (`:1644`).
18. Canvas Size in File and Modify (`menus.rs:871,1122`); Welcome in File and Help (`:874,1641`); Copy CSS in Edit and Commands (`:945,1415`); full screen in View and Window (`:1004,1574`); Convert to Path in Modify and Text (`:1275,1363`); Trim and Fit Canvas are the same action (`:1127,1132`).
19. Ordering differs from CS6: File mixes document I/O with page setup, MCP console, canvas size and PWA install (`menus.rs:860-880`); Modify puts Arrange/Align/Transform after Symbol (`:1154-1256`).

---

## 6. Top 10 worst issues (ranked)

1. **Ctrl+D is contradictory**: Deselect is advertised as Ctrl+D (`menus.rs:1073`) but Ctrl+D duplicates (`shortcuts.rs:330`) and bare D resets colors (`shortcuts.rs:430`).
2. **Canvas rotation is wrong**: 90° CW/CCW only swap canvas dimensions and translate objects (`app.rs:5197-5207`); 180° rotates only the primary selection while claiming the whole canvas (`app.rs:5209-5216`).
3. **Twelve-plus advertised accelerators are not implemented** (Ctrl+Shift+P, Ctrl+9/7, Ctrl+Alt+T, Ctrl+Alt+Shift+G/V/D/X, Shift+F7, F12, Ctrl+Alt+Shift+I) — §3.1.
4. **Submenus cannot be reached from the keyboard** because `MenuNav` skips `menu_button` rows (`menus.rs:747-1552`).
5. **Text ▸ Convert Text to Path is an enabled guaranteed no-op** for text (`object.rs:779-783`) and duplicates Modify ▸ Convert to Path.
6. **Four Select-menu commands are wrong**: "Feather", "Expand/Contract Marquee" and "Convert Marquee to Path" operate on object bounds/paths, not the marquee (`menus.rs:1090-1105`).
7. **Text styling mutates the document without undo and only for one object** (`app.rs:2473-2522`, `app.rs:2340`).
8. **Check Spelling does not check spelling**; it counts text objects and sets status (`edit.rs:278-288`).
9. **Duplicate entries for the same feature** (MCP console ×3, Canvas Size ×2, Welcome ×2, CSS copy ×2, full screen ×2, Trim/Fit identical) — §5.5.
10. **Shortcut labels disagree with behavior across surfaces**, especially full screen: Tab/F4 vs F4/Tab vs a "Tab / F11" tooltip, while F11 actually toggles window fullscreen (`menus.rs:478,1004,1574`; `shortcuts.rs:277,280`).

Honorable mentions: Revert without confirmation; Tab/Shift+Tab blocking focus traversal; Escape→Deselect dead code; one-way Intelligence check; Paste always enabled.
