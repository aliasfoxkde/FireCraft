# `FireCraft` god-struct partition (B2.1, 2026-12-15)

> **Status:** classification only. Nothing has been extracted yet; the plan item is
> [B2](REMAINING-WORK-PLAN-2026-12-14.md). This document is the specification the
> extractions follow.

## Measured

`FireCraft` (`app/src/app.rs`, starts at line 516) has **225 public fields** spanning
~330 lines of declaration and the whole editor. They fall into 12 ownership groups;
every field belongs to exactly one, and the script that produced this list asserts
that the groups cover all 225.

## Groups and target types

| Group | Fields | Target type |
|---|---:|---|
| Panels & workspace | 34 | `WorkspaceLayout` |
| Canvas & view | 26 | `CanvasView` |
| AI & services | 21 | `ServicesState` |
| Editing state | 21 | `EditingState` |
| Tools & drawing | 20 | `ToolState` |
| Selection & interaction | 15 | `InteractionState` |
| File dialog | 13 | `FileDialogState` |
| Sessions & tabs | 13 | `TabState` (around the existing `sessions`) |
| Animation | 9 | `AnimationState` |
| Dialogs & menus | 40 | `DialogState` |
| Inspector & library | 7 | `InspectorState` |
| Host & theme | 6 | `HostContext` |

## Members

### Host & theme (6) → `HostContext`

ctx file_io theme_mode custom_palette palette font_catalog

### File dialog (13) → `FileDialogState`

show_file_dialog file_dialog_needs_position file_dialog_last_viewport_size file_mode file_dialog_dir file_dialog_entries file_dialog_name file_dialog_export_quality file_dialog_export_transparent_bg file_dialog_export_scale file_dialog_address file_dialog_filter file_dialog_type_filter

### Sessions & tabs (13) → `TabState`

sessions active_session next_session_id doc_tab_history floating_doc_tabs current_path recent_files pending_close_tab pending_close_tabs pending_close_after_save pending_quit_after_save show_quit_confirm allow_close

### Selection & interaction (15) → `InteractionState`

clipboard_prefill selected selected_set selected_path_nodes selected_extra_layers selected_layer context_menu_pos drag tool_flyout focus_canvas cursor_doc_pos clipboard clipboard_set clipboard_image_hash bitmap_selection

### Canvas & view (26) → `CanvasView`

view_mode status smart_guides_lines textures logo_tex frames screenshot_path screenshot_saved show_rulers ruler_unit show_grid snap_to_grid snap_to_guides snap_to_objects show_guides show_slices infinite_canvas onion_skin align_to_canvas space_mode alt_hand_pan canvas_size canvas_rect pending_fit viewport_preset_initialized last_viewport_size

### Tools & drawing (20) → `ToolState`

tool previous_tool fill stroke swatches pen_nodes pen_handles pen_drag_anchor guide_drag brush_size brush_feather brush_opacity brush_shape eraser_feather eraser_shape stamp_source stamp_offset grid_size polygon_sides star_ratio

### Panels & workspace (34) → `WorkspaceLayout`

top_right_tab layers_tab middle_right_tab library_tab bottom_tab color_tab color_subtab show_main_toolbar show_tools_dock tools_collapsed tools_zone tools_floating_pos show_right_dock right_dock_collapsed right_dock_zone right_dock_floating_pos iconic_flyout_panel show_bottom_inspector bottom_collapsed bottom_height properties_collapse_rect panels_toggle_rect full_screen_canvas window_fullscreen panel_groups next_panel_group_id last_persist last_workspace_sig last_dirty_flag dragging_panel dragging_group panel_title_rects floating_window_rects workspace_preset

### Animation (9) → `AnimationState`

anim_playing anim_last_tick anim_fps anim_loop_mode tween_frames tween_easing tween_delta tween_end_opacity tween_end_scale

### Inspector & library (7) → `InspectorState`

prop_aspect_lock style_library selected_style_idx selected_effect_idx intel_subtab selected_gradient_stop last_effect

### AI & services (21) → `ServicesState`

api_config api_server rag_enabled rag_knowledge_dir rag_max_snippets memory_entries memory_draft mcp_third_party_servers mcp_name_draft mcp_endpoint_draft ai_base_url ai_model ai_key ai_prompt ai_status ai_rx show_ai_settings ai_chat_open ai_chat_messages ai_context_scope ai_include_context

### Editing state (21) → `EditingState`

new_url_input rename_page_idx rename_page_buf inline_text_edit_obj find_query replace_query find_replace_mode find_color replace_color find_case_sensitive saved_commands new_command_name new_doc_width new_doc_height canvas_unit canvas_anchor canvas_constrain canvas_size_original new_doc_dpi new_doc_bg new_doc_transparent

### Dialogs & menus (40) → `DialogState`

show_custom_theme_dialog show_command_palette palette_filter show_mcp_dialog mcp_input mcp_output active_menu active_menu_item show_new_dialog show_canvas_size_dialog show_image_size_dialog image_size_resample show_preferences_dialog prefs_draft_theme prefs_draft_grid prefs_draft_snap_grid prefs_draft_snap_guides prefs_draft_snap_objects prefs_draft_align_canvas show_image_preview_dialog preview_draft_format preview_draft_quality preview_draft_scale show_shortcuts_dialog shortcuts_filter shortcut_overrides show_html_setup_dialog show_page_setup_dialog html_setup page_setup show_find_replace show_commands_dialog show_about_dialog show_update_dialog update_status update_latest_version update_release_url show_welcome dont_show_welcome_again host_ready_sent

## Progress

- 2026-12-15: `AnimationState` (9 fields) extracted into `app/src/state.rs`;
  `FireCraft.animation` is the facade field. 216 fields remain.
- 2026-12-15: `InspectorState` (7 fields) extracted; `FireCraft.inspector` is the
  facade field. 209 fields remain.
- 2026-12-15: `FileDialogState` (13 fields) extracted; `FireCraft.file_dialog` is
  the facade field. `file_io` reclassified into `HostContext` because it is the I/O
  boundary, not dialog state. 196 fields remain.
- 2026-12-15: `ServicesState` (21 fields) extracted; `FireCraft.services` is the
  facade field. 175 fields remain.
- 2026-12-15: `FindReplaceState` (6 fields) extracted from the Editing state group;
  `FireCraft.find_replace` is the facade field. 169 fields remain.
- 2026-12-15: `NewDocumentState` (9 fields) extracted; `FireCraft.new_document`
  is the facade field. 160 fields remain.
- 2026-12-15: `InlineEditState` (4 fields) extracted; `FireCraft.inline_edit` is
  the facade field. 156 fields remain.
- 2026-12-15: `BrushState` (6 fields) extracted; `FireCraft.brush` is the facade
  field. 150 fields remain.
- 2026-12-15: `ToolOptionsState` (7 fields) extracted; `FireCraft.tool_options`
  is the facade field. 143 fields remain.
- 2026-12-15: `PaintState` (3 fields) extracted; `FireCraft.paint` is the facade
  field. 140 fields remain.
- 2026-12-15: `CommandsState` (2 fields) extracted; `FireCraft.commands` is the
  facade field. 138 fields remain.
- 2026-12-15: `SelectionState` (5 fields) extracted; `FireCraft.selection` is the
  facade field. 133 fields remain.
- 2026-12-15: `TabState` (13 fields) extracted; `FireCraft.tabs` is the facade
  field. 120 fields remain.
- 2026-12-15: `CanvasView` (25 fields) extracted; `FireCraft.canvas` is the facade
  field. `status` stays on `FireCraft` as cross-cutting feedback. 95 fields remain.
- 2026-12-15: `ToolState` (2 fields) extracted; `guide_drag` and `grid_size` moved
  into `CanvasView`, which finishes the Tools group. 93 fields remain.
- 2026-12-15: `InteractionState` (5 fields) and `ClipboardState` (4 fields)
  extracted. 84 fields remain.
- 2026-12-15: `DialogState` (40 fields) extracted; `FireCraft.dialogs` is the
  facade field. This is the largest group. 44 fields remain.
- 2026-12-15: `WorkspaceLayout` (34 fields) extracted; `FireCraft.workspace` is the
  facade field. The struct now holds 27 fields: 19 facade fields plus 8 raw ones -
  `HostContext`'s 6 (`ctx`, `file_io`, `theme_mode`, `custom_palette`, `palette`,
  `font_catalog`), `status`, and `bitmap_selection` (which belongs with the
  interaction group).
- 2026-12-15: `HostContext` (6 fields, including `file_io`) extracted; `bitmap_selection`
  moved into `InteractionState`. `FireCraft` now holds 21 fields: the 20 facade fields
  plus `status`, which stays as cross-cutting feedback by design. Every group in the
  table above is extracted.

## Extraction order

Start with groups whose fields are read in few places and are not part of the
per-frame hot path, and end with the ones the canvas mutates every frame:

1. `DialogState` (40): pure UI flags and drafts, touched only by dialogs and menus.
2. `FileDialogState` (14): one dialog's private state.
3. `AnimationState` (9): the animation strip and its tween drafts.
4. `InspectorState` (7): inspector tabs and style-library selection.
5. `ServicesState` (21): AI, memory, MCP servers and the HTTP API handle.
6. `EditingState` (21): find/replace, new-document drafts, saved commands.
7. `HostContext` (5): theme resolution and the egui context.
8. `ToolState` (20): tool, paint colors, brushes, pen draft, grid size.
9. `InteractionState` (15): selection, drag, clipboard, cursor.
10. `CanvasView` (26): view mode, rulers, grid and snapping, textures.
11. `WorkspaceLayout` (34): dock/tab layout, workspace persistence.
12. `TabState` (13): sessions and the close/quit flow.

## Rules for each extraction

- Move the fields **and** the methods that only touch them; do not leave half in
  each place.
- `FireCraft` keeps a facade field per group and delegates, so call sites migrate
  in the same commit as the extraction (no parallel access paths).
- Add one assertion per group that the facade's direct field count only shrinks:
  a test with the expected count, lowered in the same commit that extracts a group.
- Verify with `cargo test -p firecraft`, `cargo clippy -p firecraft --all-targets
  -- -D warnings`, and `cargo run -p xtask -- ci` before pushing.
