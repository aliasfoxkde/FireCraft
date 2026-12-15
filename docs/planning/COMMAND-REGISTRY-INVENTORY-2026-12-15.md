# Command registry inventory - app tree (B1.1, 2026-12-15)

> **Status:** first pass for `app/src/menus.rs` only. The legacy tree
> (`crates/app/src/menus.rs`, 4472 lines) is the next pass.

## Method

A parser walks `app/src/menus.rs`, tracks the enclosing `*_menu` function, and for
every `nav.row` / `nav.check_row` / `nav.radio_row` call records the label, the
shortcut string and **every** `app.<path>(...)` call or assignment in the row's body,
in source order. Guards are kept on purpose (for example `tabs.sessions.len` before
`request_close_document_tabs`); deciding which call is the action is part of the
registry design, not of the inventory.

Result: **104 rows**, 102 with at least one call,
2 with none, 1 labelled "not available".

## Inventory

| Menu | Item | Shortcut | Calls in the body (guards included) |
|---|---|---|---|
| file_menu | New… | Ctrl+N | open_new_document_dialog |
| file_menu | Open… | Ctrl+O | begin_file_dialog |
| file_menu | Browse in Bridge… (not available) |  |  |
| file_menu | Close | Ctrl+W | request_close_active_tab |
| file_menu | Close All |  | tabs.sessions.len, request_close_document_tabs |
| file_menu | Save | Ctrl+S | save_current |
| file_menu | Save As… | Ctrl+Shift+S | begin_file_dialog |
| file_menu | Save a Copy… |  | tabs.current_path.clone, begin_file_dialog; sets tabs.current_path |
| file_menu | Save All |  | save_all_documents |
| file_menu | Revert |  | tabs.current_path.is_some, revert_active_document |
| file_menu | Import… | Ctrl+R | begin_file_dialog |
| file_menu | Export… | Ctrl+Shift+R | begin_file_dialog |
| file_menu | Image Preview… | Ctrl+Shift+X | open_image_preview_dialog |
| file_menu | Image Preview (4-Up)… |  | ; sets canvas.view_mode, status |
| file_menu | Export HTML5 + CSS… |  | begin_file_dialog; sets file_dialog.name |
| file_menu | HTML Setup… |  | ; sets dialogs.show_html_setup_dialog |
| file_menu | Preview in Browser | F12 | preview_in_browser |
| file_menu | Page Setup… |  | ; sets dialogs.show_page_setup_dialog |
| file_menu | Print… |  | print_document |
| file_menu | Batch Process / MCP Console… |  | ; sets dialogs.show_mcp_dialog |
| file_menu | Canvas Size… |  | open_canvas_size_dialog |
| file_menu | Welcome Screen… |  | ; sets dialogs.show_welcome |
| file_menu | Install App (PWA)… |  | trigger_pwa_install |
| file_menu | Exit | Ctrl+Q | request_quit |
| edit_menu | Undo | Ctrl+Z | undo_action |
| edit_menu | Redo | Ctrl+Y | redo_action |
| edit_menu | Find and Replace… | Ctrl+F | ; sets dialogs.show_find_replace |
| edit_menu | Cut | Ctrl+X | cut_selected |
| edit_menu | Copy | Ctrl+C | copy_selected |
| edit_menu | Copy HTML / CSS Code… | Ctrl+Shift+C | copy_selected_css |
| edit_menu | Paste | Ctrl+V | paste |
| edit_menu | Clear | Backspace | delete_selected |
| edit_menu | Duplicate | Ctrl+Alt+D | duplicate_selected |
| edit_menu | Clone | Ctrl+Shift+D | clone_selected |
| edit_menu | Crop Document to Selection |  |  |
| edit_menu | Preferences… | Ctrl+U | open_preferences_dialog |
| edit_menu | Keyboard Shortcuts… |  | open_shortcuts_dialog |
| view_menu | Zoom In | Ctrl++ | zoom_by |
| view_menu | Zoom Out | Ctrl+- | zoom_by |
| view_menu | Magnification 100% | Ctrl+1 | set_zoom |
| view_menu | Magnification 50% | Ctrl+5 | set_zoom |
| view_menu | Magnification 200% | Ctrl+2 | set_zoom |
| view_menu | Fit All in Window | Ctrl+0 | fit_in_window |
| view_menu | Full Screen / Hide Panels | Tab / F4 | toggle_full_screen_canvas |
| view_menu |  |  | ; sets canvas.view_mode |
| view_menu | Rulers | Ctrl+Alt+R | ; sets canvas.show_rulers |
| view_menu | Grid | Ctrl+Alt+G | ; sets canvas.show_grid |
| view_menu | Snap to Grid | Ctrl+Alt+Shift+G | ; sets canvas.snap_to_grid |
| view_menu | Snap to Guides & Canvas |  | ; sets canvas.snap_to_guides |
| view_menu | Snap to Objects (Smart Guides) |  | ; sets canvas.snap_to_objects |
| view_menu | Guides | Ctrl+; | ; sets canvas.show_guides |
| view_menu | Clear Guides |  | clear_guides |
| view_menu | Slice Guides & Overlay |  | ; sets canvas.show_slices |
| view_menu | Onion Skinning |  | ; sets canvas.onion_skin |
| select_menu | Select All | Ctrl+A | select_all |
| select_menu | Deselect | Ctrl+D | clear_selection; sets status |
| select_menu | Superselect / Next Object | Ctrl+Right | cycle_selection |
| select_menu | Subselect / Previous Object | Ctrl+Left | cycle_selection |
| select_menu | Select Similar |  | select_similar |
| select_menu | Select Inverse | Ctrl+Shift+I | select_inverse |
| select_menu | Feather Edge… | Ctrl+Alt+Shift+D | feather_selection_edge |
| select_menu | Expand Marquee (+4 px)… |  | expand_selected_bounds |
| select_menu | Contract Marquee (-4 px)… |  | expand_selected_bounds |
| select_menu | Convert Marquee to Path |  | convert_selected_to_path |
| modify_menu | Convert to Path | Ctrl+Shift+P | convert_selected_to_path |
| modify_menu | Simplify Path |  | simplify_selected_path |
| modify_menu | Snap To Pixel |  | snap_selected_to_pixel |
| modify_menu | Flatten Selection | Ctrl+Alt+Shift+Z | flatten_selected_to_bitmap |
| modify_menu | Lock / Unlock Selection | Ctrl+Alt+L | toggle_lock_selection |
| modify_menu | Group | Ctrl+G | group_selected |
| modify_menu | Ungroup | Ctrl+Shift+G | ungroup_selected |
| text_menu | Bold | Ctrl+B | toggle_selected_text_bold |
| text_menu | Italic | Ctrl+I | toggle_selected_text_italic |
| text_menu | Convert Text to Path | Ctrl+Shift+P | convert_selected_to_path |
| text_menu | Check Spelling… | Shift+F7 | check_spelling |
| commands_menu | Command Palette… | Ctrl+K | ; sets dialogs.show_command_palette |
| commands_menu | MCP & Headless CLI Console… |  | ; sets dialogs.show_mcp_dialog |
| commands_menu | Manage Saved Commands… |  | ; sets dialogs.show_commands_dialog |
| commands_menu | Creative ▸ Add Picture Frame |  | command_add_picture_frame |
| commands_menu | Creative ▸ Add Drop Shadow Card |  | command_add_shadow_card |
| commands_menu | Creative ▸ Convert to Grayscale |  | apply_color_command |
| commands_menu | Creative ▸ Convert to Sepia Tone |  | apply_color_command |
| commands_menu | Document ▸ Center Selection on Canvas |  | align_selected_to_canvas |
| commands_menu | Document ▸ Distribute 3×3 Guides |  | command_add_thirds_guides |
| commands_menu | Web ▸ Create Slice from Selection |  | create_slice_from_selection |
| commands_menu | Web ▸ Copy CSS3 Rules to Clipboard |  | copy_selected_css |
| filters_menu |   Remove {} |  | remove_live_effect |
| filters_menu | Clear All Live Filters |  | clear_live_effects |
| window_menu | Hide Panels | F4 / Tab | toggle_full_screen_canvas |
| window_menu | Main Toolbar |  | ; sets workspace.show_main_toolbar |
| window_menu | Tools | Ctrl+F2 | ; sets workspace.show_tools_dock |
| window_menu | Properties | Ctrl+F3 | ; sets workspace.show_bottom_inspector |
| window_menu | Intelligence |  | ; sets workspace.show_bottom_inspector, workspace.bottom_collapsed, workspace.bottom_tab |
| window_menu | Application Full Screen | F11 | toggle_window_fullscreen |
| window_menu |  |  | toggle_panel_visibility; sets workspace.full_screen_canvas, workspace.show_right_dock |
| window_menu |  |  | set_theme |
| window_menu | Customize Theme… |  | ; sets dialogs.show_custom_theme_dialog |
| window_menu | Reset Workspace Layout |  | apply_workspace_preset; sets workspace.full_screen_canvas, workspace.show_main_toolbar, workspace.show_tools_dock, workspace.tools_collapsed, workspace.show_right_dock, workspace.show_bottom_inspector, workspace.bottom_collapsed, status |
| help_menu | FireCraft Help & Keyboard Shortcuts… | F1 | open_shortcuts_dialog |
| help_menu | Welcome Screen… |  | ; sets dialogs.show_welcome |
| help_menu | FireCraft Exchange (MCP / CLI)… |  | ; sets dialogs.show_mcp_dialog |
| help_menu | Load FireCraft Demo |  | load_demo_showcase |
| help_menu | Check for Updates… |  | check_for_updates; sets dialogs.show_update_dialog |
| help_menu | About FireCraft… |  | ; sets dialogs.show_about_dialog |

## Next

1. Run the same pass over `crates/app/src/menus.rs` and merge the two tables.
2. Give every row a stable id and a typed payload (B1.2), one row = one command.
3. Rows that only set `app.*` fields become commands with a `set` payload, not
   ad-hoc assignments.
4. B1.5's golden test asserts every row maps to exactly one id.
