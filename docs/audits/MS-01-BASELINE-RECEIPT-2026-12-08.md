# MS-01 — Baseline and Ownership Map Receipt

- **Branch:** `plan/two-tree-editor-consolidation-2026-12`
- **HEAD SHA:** `85d3baedb8ce1bd60e7112feac34d43a0a2881f6`
- **Date:** 2026-12-08 (America/Chicago)
- **Worktrees:** 4 (integration-firecraft-1.0, marketing-v0.3.5, pr188-reconcile, aegis/firecraft-marketing-refresh)
- **Working tree:** Clean at HEAD before fmt pass

## 1. Baseline checks

| Check | Command | Result |
|---|---|---|
| Format | `cargo fmt --manifest-path app/Cargo.toml -- --check` | **FAIL** — 1,675 lines diff, 22 files (pre-existing drift) |
| Format (applied) | `cargo fmt --manifest-path app/Cargo.toml` | Fixed 22 files: +612 / −295 lines |
| Clippy | `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings` | **PASS** (after fmt) |
| Tests (app/) | `cargo test --offline --manifest-path app/Cargo.toml` | **PASS** — 337 passed, 0 failed, 1 ignored |
| Module size | `bash scripts/module-size.sh` | **FAIL** — 3 files over 2,000 not allowlisted |
| WASM target | `rustup target list --installed` | `wasm32-unknown-unknown` installed |
| WASM check | `cargo check --offline --manifest-path app/Cargo.toml --target wasm32-unknown-unknown` | **PASS** (2 warnings: unused var, dead code) |

### Test breakdown

| Suite | Passed | Failed | Ignored |
|---|---|---|---|
| lib (unit + integration) | 310 | 0 | 1 |
| cli | 12 | 0 | 0 |
| hygiene | 5 | 0 | 0 |
| mcp | 10 | 0 | 0 |
| **Total** | **337** | **0** | **1** |

### Module-size gate failures

| File | Lines | Status |
|---|---|---|
| `app/src/app/object.rs` | 2,160 | OVER BUDGET (not allowlisted) |
| `app/src/panels/bodies.rs` | 2,318 | OVER BUDGET (not allowlisted) |
| `app/src/harness.rs` | 2,172 | OVER BUDGET (not allowlisted) |

Current allowlist: `app.rs`, `canvas.rs`, `layout.rs`, `menus.rs`, `panels/mod.rs`.

### WASM warnings

- `app.rs:5695` — unused variable `ctx` in `toggle_fullscreen`
- `app.rs:5612` — dead code `parse_semver_tuple`

## 2. Source inventory (exact SHA 85d3baed)

54 Rust source files under `app/src/`. Top 6 by line count:

| File | Lines | Tests | Role |
|---|---|---|---|
| `app.rs` | 7,985 | 72 | Application state, pointer/drag, broad editor |
| `canvas.rs` | 4,031 | 17 | Canvas adapter, rendering, overlays, hit testing |
| `layout.rs` | 2,656 | 2 | Frame composition, shortcuts, toolbars |
| `panels/bodies.rs` | 2,318 | 0 | Panel body renderers |
| `harness.rs` | 2,172 | 38 | Headless harness + UI regression suite |
| `app/object.rs` | 2,160 | 14 | Path, bitmap, symbol, shape, tween, effect ops |

## 3. Ownership map

### 3.1 `app.rs` (7,985 lines, 72 tests)

**Types declared:** 18 public enums/structs (`FireCraft`, `Tool`, `PanelId`, `DragKind`, `Drag`, `CanvasViewMode`, `FindReplaceMode`, `RulerUnit`, `DockZone`, `PanelGroup`, `PaperSize`, `PageSetupConfig`, `ToolsDockMode`, `BrushShape`, `FileMode`, `AiChatRole`, `AiChatTurn`, `AiContextScope`).

**`FireCraft` struct:** ~170 public fields. State categories:

| Category | Field count | Examples |
|---|---|---|
| Document/session | 5 | `sessions`, `active_session`, `next_session_id`, `doc_tab_history`, `file_io` |
| Workspace/UI | ~60 | `panel_groups`, `show_*_dialog` (15+), `tools_*`, `right_dock_*`, `bottom_*`, `workspace_preset`, `theme_mode`, `palette` |
| Tool/gesture | ~30 | `tool`, `drag`, `pen_nodes`, `pen_handles`, `fill`, `stroke`, `brush_*`, `eraser_*`, `stamp_*`, `selected*` |
| View/overlay | ~15 | `view_mode`, `show_rulers`, `show_grid`, `show_guides`, `show_slices`, `infinite_canvas`, `onion_skin`, `zoom` (via doc) |
| AI/conversation | ~10 | `ai_*`, `ai_chat_*`, `ai_context_scope` |
| File dialog | ~12 | `file_dialog_*`, `file_mode`, `show_file_dialog` |
| Persistence | ~5 | `last_persist`, `last_workspace_sig`, `last_dirty_flag`, `current_path`, `recent_files` |
| Platform | ~3 | `ctx`, `textures`, `logo_tex`, `host_ready_sent` (wasm) |

**Methods:** 151 `pub fn` + 103 private `fn` on `impl FireCraft`. Grouped by responsibility:

| Area | Method count | Key methods |
|---|---|---|
| Construction/presets | 5 | `new`, `default_panel_groups`, `dual_column_groups`, `all_panels_floating_groups`, `apply_workspace_preset` |
| Panel management | 17 | `focus_or_open_panel`, `toggle_panel_visibility`, `close_panel`, `ungroup_*`, `group_panel_into`, `merge_groups`, `move_group_to_zone`, `stack_group`, `detach_stack`, `snap_floating_pos` |
| Selection | 5 | `selected_object`, `is_selected`, `select_single`, `toggle_select`, `clear_selection` |
| Property mutators | 22 | `set_selected_*` (fill, stroke, width, opacity, blend, gradient, bounds, corner_radius, polygon, text, font, slice, hotspot) |
| Live effects | 5 | `add_live_effect`, `remove_live_effect`, `toggle_live_effect`, `update_live_effect`, `clear_live_effects` |
| Document lifecycle | 12 | `new_document`, `open_*`, `close_document`, `save_all_documents`, `switch_document_tab`, `swap_document_tabs`, `touch_document_tab` |
| Pointer/drag | 3 | `on_pointer_down`, `on_pointer_drag`, `on_pointer_up` |
| Canvas operations | 15 | `resize_canvas`, `crop_canvas_to_rect`, `rotate_canvas_90`, `fit_in_window`, `set_zoom`, `zoom_by` |
| AI | 7 | `start_ai_request`, `poll_ai`, `send_ai_chat_prompt`, `clear_ai_chat`, `ai_context_summary` |
| Host/WebOS | 3 | `handle_host_request`, `handle_dropped_files`, `trigger_pwa_install` |
| Animation | 2 | `tick_animation`, `toggle_fullscreen` |
| Misc | ~60 | font loading, clipboard, print, export, update check, find/replace, pen tool, bitmap filters |

**Submodules:** `mod arrange`, `mod edit`, `mod files`, `mod find_replace`, `mod object` — all extend `impl FireCraft` via `use super::*`.

**Imports:** `crate::canvas`, `crate::colors`, `crate::constants`, `crate::demo`, `crate::doc`, `crate::theme`, `crate::host_client` (wasm).

**Tests:** 72 `#[test]` in embedded `mod tests` (line 5972+). Covers: workspace presets, pen tool, tab switching, file intent, text menu, auto shapes, polygon booleans, rotation, gradients, multi-tab, clipboard, selection, combine paths, flip, HTML/print, styles, document tabs, lasso/wand, convert-to-path, flatten, smart snapping, find/replace, join/split, AI, eraser, bitmap texture cache, brush, rubber stamp, paint bucket, pencil, bitmap filter, knife cut, slice behaviors, properties undo, image size.

**Cross-module dependencies:**
- Calls `canvas::show`, `canvas::hit_test*`, `canvas::tool_button`
- Calls `crate::doc::*` (Document, Obj, Shape, etc.)
- Calls `crate::geometry::*` (flatten_path, point_in_polygon)
- Calls `crate::formats::*` (rasterize, export)
- Called by: `layout.rs`, `canvas.rs`, `harness.rs`, `panels/*`, `menus.rs`, `mcp.rs`, `main.rs`

**Safest first extraction:** The **panel management** methods (17 methods, ~400 lines, lines 1323–1720). They operate on `panel_groups`, `next_panel_group_id`, `iconic_flyout_panel`, `dragging_panel`, `dragging_group`, `panel_title_rects`, `floating_window_rects` — a self-contained workspace-state cluster with no document mutation. Could become a `WorkspaceState` struct or `app/panels.rs` module with a narrow interface.

### 3.2 `canvas.rs` (4,031 lines, 17 tests)

**Public API:** `show()` (main entry), `to_screen()`, `hit_test()`, `hit_test_handle()`, `hit_test_auto_handle()`, `hit_test_gradient_handle()`, `hit_test_path_control_handle()`, `selection_handles()`, `auto_handle_for()`, `gradient_handle_positions()`, `tool_button()`. Types: `GradientHandle`, `TextureCache`.

**State ownership:** None — pure function module. Reads/writes ~40 `FireCraft` fields across document, workspace, gesture, tool-parameter and texture categories.

**Responsibilities mixed:**
1. Viewport layout and pointer dispatch (~800 lines)
2. Document rendering (shapes, paths, text, bitmaps, effects) (~1500 lines)
3. Overlay drawing (selection handles, guides, grid, rulers, slices) (~800 lines)
4. Hit testing and selection geometry (~400 lines)
5. Context menu (~200 lines)
6. Tool-specific cursor/preview logic (~300 lines)

**Imports:** `crate::app`, `crate::constants`, `crate::doc`, `crate::geometry`, `crate::icons`, `crate::theme`.

**Tests:** 17 `#[test]` in embedded `mod tests` (line 3192+). Covers: coordinate conversion, hit testing, selection handles, gradient handles, auto-shape handles, path control handles.

**Safest first extraction:** The **hit testing** functions (6 pub fns, ~400 lines, lines 2916–3189). They are pure geometry predicates that read document state but don't mutate it. Could become a `canvas/hit_test.rs` or move to `crates/geom` with typed results.

### 3.3 `layout.rs` (2,656 lines, 2 tests)

**Public API:** Single `pub fn show(ui: &mut Ui, app: &mut FireCraft)`. All other functions are private.

**Responsibilities mixed:**
1. Frame composition (panel layout, dock positioning, floating windows) — ~500 lines
2. Main toolbar rendering — ~100 lines
3. Keyboard shortcut dispatch (`Shortcut` enum + `shortcuts_with_deferred_close`) — ~550 lines
4. Floating window management (drag ghost, area seeding, snap) — ~200 lines
5. Dock column rendering (iconic strip, flyout, collapse) — ~400 lines
6. Tools rail (top bar, grip, dock/floating contents) — ~200 lines
7. Status bar — ~30 lines
8. Screenshot capture — ~40 lines

**Imports:** `crate::app`, `crate::canvas`, `crate::constants`, `crate::dialogs`, `crate::icons`, `crate::menus`, `crate::panels`, `crate::theme`.

**Tests:** 2 `#[test]` in embedded `mod floating_tools_tests`. Minimal coverage.

**Safest first extraction:** The **keyboard shortcut system** (`Shortcut` enum + `shortcuts_with_deferred_close` + `shortcuts`). ~550 lines, self-contained (reads input, dispatches to `app.*` methods), no rendering dependency. Could become `layout/shortcuts.rs`.

### 3.4 `panels/bodies.rs` (2,318 lines, 0 tests)

**Public API:** 2 `pub fn` (`intelligence_panel`, `start_panel`) + 16 `pub(super) fn` panel renderers (`optimize_panel`, `history_panel`, `align_panel`, `paths_panel`, `swatches_panel`, `info_panel`, `styles_panel`, `library_panel`, `pages_tab`, `states_tab`, `layers_tab`, `special_chars_tab`, `image_editing_tab`, `auto_shapes_tab`, `document_library_tab`, `css_properties_tab`). Plus helpers: `align_icon_btn`, `path_icon_btn`, `slider_row`, `small_icon_cell`, `draw_auto_shape_preview`.

**State ownership:** None — pure function module. Reads/writes `FireCraft` fields extensively via `app.*`.

**Imports:** `use super::*` (inherits from `panels/mod.rs` which re-exports `egui`, `FireCraft`, `Tool`, `icons`, `doc` types, etc.). Also references `crate::theme::Palette`, `crate::doc::*`, `crate::mcp::PROTOCOL_VERSION`, `crate::app::AiContextScope`, `crate::canvas::tool_button`.

**Tests:** 0 embedded tests. All panel testing is done through `harness.rs`.

**Safest first extraction:** Group by workflow domain. The **styles/library** cluster (`styles_panel`, `library_panel`, `apply_style_preset_value` in object.rs) forms a cohesive unit. The **align/paths** cluster (`align_panel`, `paths_panel`, `align_icon_btn`, `path_icon_btn`) is another. Each could become a separate file under `panels/bodies/`.

### 3.5 `app/object.rs` (2,160 lines, 14 tests)

**Public API:** 30+ `pub fn` on `impl FireCraft`: `duplicate_state`, `tween_selected_across_states`, `convert_selection_to_symbol`, `create_default_button_symbol`, `place_symbol_instance`, `apply_style_preset_value`, `delete_selected_style`, `save_selection_as_style`, `insert_auto_shape`, `insert_special_glyph`, `insert_slice`, `create_slice_from_selection`, `combine_paths_op`, `convert_selected_to_path`, `simplify_selected_path`, `split_selected_path`, `knife_cut_along_segment`, `toggle_selected_path_closed`, `expand_selected_bounds`, `reverse_selected_path`, `add_points_to_selected_path`, `delete_point_from_selected_path`, `round_selected_path_points`, `align_selected_path_points`, `snap_selected_to_pixel`, `convert_stroke_to_fill`, `apply_color_command`, `flatten_selected_to_bitmap`, `copy_selected_css`, `execute_saved_command`, `command_add_picture_frame`, `command_add_shadow_card`, `command_add_thirds_guides`. Plus private helpers: `obj_to_polygon_points`, `obj_to_path_with_handles`, `join_contours_with_handles`, `segment_intersection`, `clip_polygon_halfplane`, `simplify_polyline`, `simplify_open_polyline`, `polygon_boolean`, `polygon_area`.

**State ownership:** Extends `impl FireCraft` via `use super::*`. Reads/writes document state through `self.doc_mut()`.

**Imports:** `use super::*` (from `app.rs`). References `crate::doc::*`, `crate::geometry::flatten_path`, `crate::formats::rasterize_selection`, `crate::formats::generate_css_for_object`.

**Tests:** 14 `#[test]` in embedded `mod tests` (line 1687+). Covers: ellipse/line/gradient conversion, path edits, add/delete points, join paths, open path reduction, align nodes, freeform rounding, bitmap color filters, symbol conversion/placement, tween, knife cut, join paths.

**Safest first extraction:** The **polygon boolean/geometry helpers** (`polygon_boolean`, `polygon_area`, `segment_intersection`, `clip_polygon_halfplane`, `simplify_polyline`, `simplify_open_polyline`) are pure geometry functions with no `FireCraft` dependency. They could move to `crates/geom` or a local `app/geometry.rs`. This would reduce object.rs by ~200 lines and improve testability.

### 3.6 `harness.rs` (2,172 lines, 38 tests)

**Public API:** `pub struct Harness` with `pub fn new()`, `pub fn frame()`, `pub fn frame_at()`. Private helpers: `raw_input`, `click`, `frame_with_focused_field`, `frame_with_floating_viewport_events`, `press`, `text_obj`, `group`, `host_request`, `host_reply`, `apply_request`.

**State ownership:** Owns `Harness` struct (egui `Context`, `RawInput` accumulator). Tests create `FireCraft` instances and drive them through frames.

**Imports:** `crate::app::FireCraft`, `crate::doc::Shape`, `crate::app::{PanelId, Tool}`.

**Tests:** 38 `#[test]` in embedded `mod tests`. Covers: headless boot, pen tool, menu mnemonics, panel toggles, clipboard paste, floating canvas, tab switching, tool shortcuts, frame budget, workspace shell states, splash screen, shortcut dispatch, menu rows, find/replace, dialog toggles, panel gestures, styles/filters, context menu, v1 audit (99 features).

**Safest first extraction:** Separate **harness support** (the `Harness` struct + frame helpers, ~150 lines) from **test scenarios** (~2000 lines). The test scenarios could be organized into workflow-specific test modules (`harness/tests/canvas.rs`, `harness/tests/panels.rs`, `harness/tests/menus.rs`, etc.). This improves reviewability without changing behavior.

## 4. Dependency sketch

```
main.rs ──► layout.rs ──► canvas.rs
   │            │              │
   │            ├──► menus.rs  │
   │            ├──► panels/*  │
   │            ├──► dialogs/* │
   │            └──► theme.rs  │
   │                           │
   └──► app.rs ◄──────────────┘
         │
         ├──► app/arrange.rs
         ├──► app/edit.rs
         ├──► app/files.rs
         ├──► app/find_replace.rs
         ├──► app/object.rs
         │
         ├──► session.rs (DocumentSession)
         ├──► doc.rs (Document, Obj, Shape)
         ├──► geometry.rs (flatten_path, point_in_polygon)
         ├──► formats.rs (rasterize, export)
         ├──► icons.rs
         ├──► constants.rs
         ├──► colors.rs
         ├──► demo.rs
         ├──► fonts.rs
         ├──► persistence.rs
         ├──► mcp.rs
         └──► host_client.rs (wasm)
```

**Key observations:**
- `app.rs` is the central hub; every module depends on `FireCraft`.
- `canvas.rs` and `layout.rs` are pure consumers of `app.rs` state.
- `app/object.rs`, `app/arrange.rs`, `app/edit.rs`, `app/files.rs`, `app/find_replace.rs` all extend `impl FireCraft` via `use super::*`.
- No circular dependencies detected.
- `crates/engine` is **not yet imported** by `app/`. CT-31/32 must add this dependency.

## 5. Next recommended task

**CT-31 — Unify command registry.** Add `crates/engine` as a dependency to `app/Cargo.toml`. Import `CommandRegistry`, `Session`, `History`, `Delta`. Create a thin adapter in `app/src/commands.rs` that maps UI/CLI/MCP/WebOS actions to canonical engine commands. Do not create a second registry. Start with the existing `app/object.rs` methods as candidates for migration to engine commands.

**Rationale:** CT-31 is the prerequisite for CT-32 (unify mutation/undo/dirty/cache path). Without a unified command registry, every surface (menus, panels, shortcuts, canvas, CLI, MCP) has its own mutation path. The engine's `CommandRegistry` already exists and is tested; the work is wiring `app/` to it.

## 6. Remaining risks

1. **Format drift:** 22 files had pre-existing formatting issues. The fmt pass fixed them but changed 612 lines. This must be committed separately or acknowledged in the PR.
2. **Module-size gate:** 3 files exceed 2,000 lines but are not allowlisted. Either add them to the allowlist with documented reasons, or extract responsibilities to bring them under budget. Do not add blanket exemptions.
3. **WASM warnings:** 2 warnings (unused variable, dead code) should be fixed before the next release.
4. **Engine integration:** `app/` does not yet depend on `crates/engine`. CT-31/32 must add this without breaking existing tests.
5. **Test coverage gaps:** `panels/bodies.rs` has 0 embedded tests; `layout.rs` has only 2. Most panel/layout testing is through `harness.rs`, which is good for integration but weak for unit testing.
6. **State ownership:** `FireCraft` has ~170 public fields. Extracting state into cohesive structs (workspace, gesture, AI) will require careful refactoring to avoid breaking callers.

## 7. Evidence artifacts

- Format diff: 22 files, +612 / −295 lines (committed separately)
- Clippy: clean after fmt
- Tests: 337 passed, 0 failed, 1 ignored
- Module-size: 3 failures (object.rs, bodies.rs, harness.rs)
- WASM: target installed, check passes with 2 warnings
- Ownership map: sections 3.1–3.6 above

---

**MS-01 complete.** No production code moved. Baseline recorded. Next: CT-31.