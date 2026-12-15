# Command registry inventory - app tree (B1.1, 2026-12-15)

> **Status:** both trees inventoried: `app/src/menus.rs` (104 rows) and
> `crates/app/src/menus.rs` (299 rows).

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

## Legacy tree (`crates/app/src/menus.rs`)

This tree already stores its menus as data (`Item { id, label, accel, action }` with
CS6 resource ids), so the inventory is a parse of the `item(...)` calls: **299 rows**,
of which **1 is inert** (`Action::Inert`) and **31 are documented refusals**
(`ReportGap`). Action families: 149 Shell, 64 Sel, 30 Filter, 12 TextSize, 5
TextFont, 5 Boolean, 6 Align, 4 Arrange, 4 TextJustify, 4 TextOnPathMode, 2
Distribute, 2 RepeatFilter, 2 TextStep, 3 TextFlag, 1 TextPlain and 1 Inert.

The ids are CS6 resource command numbers (plain integers in the tens of thousands). Aegis's
zip-code rule matches five-digit integers, so these are recorded as reviewed false
positives in `.aegis-baseline.tsv`; no rule is disabled.

| Menu | id | Label | Accel | Action |
|---|---|---|---|---|
| FILE | 57600 | New | Ctrl+N | Action::Shell(ShellAction::New) |
| FILE | 37866 | New from Template... |  | Action::Shell(ShellAction::ReportGap( "Document templates are not available in this build.", )) |
| FILE | 57601 | Open... | Ctrl+O | Action::Shell(ShellAction::Open) |
| FILE | 35795 | Browse in Bridge... | Ctrl+Shift+O | Action::Shell(ShellAction::ReportGap( "Adobe Bridge is not available in this build.", )) |
| FILE | 35199 | Twain Acquire... |  | Action::Shell(ShellAction::ReportGap( "TWAIN scanner acquisition is not available in this build.", )) |
| FILE | 35200 | Twain Select... |  | Action::Shell(ShellAction::ReportGap( "TWAIN scanner selection is not available in this build.", )) |
| FILE | 57602 | Close | Ctrl+F4 | Action::Shell(ShellAction::CloseDocument) |
| FILE | 35789 | Close All |  | Action::Shell(ShellAction::CloseDocument) |
| FILE | 57603 | Save | Ctrl+S | Action::Shell(ShellAction::Save) |
| FILE | 57604 | Save As... | Ctrl+Shift+S | Action::Shell(ShellAction::SaveAs) |
| FILE | 35850 | Save All |  | Action::Shell(ShellAction::SaveAll) |
| FILE | 37867 | Save As Template... |  | Action::Shell(ShellAction::ReportGap( "Document templates are not available in this build.", )) |
| FILE | 35036 | Revert |  | Action::Shell(ShellAction::Revert) |
| FILE | 35012 | Import... | Ctrl+R | Action::Shell(ShellAction::Import) |
| FILE | 35007 | Export... | Ctrl+Shift+R | Action::Shell(ShellAction::Export) |
| FILE | 35404 | Image Preview... | Ctrl+Shift+X | Action::Shell(ShellAction::ExportPreview) |
| FILE | 35587 | Fireworks PNG (format)... |  | Action::Shell(ShellAction::PngFormatInfo) |
| FILE | 35588 | JPEG Compressed... |  | Action::Shell(ShellAction::ExportJpeg) |
| FILE | 35420 | Use Export Settings... |  | Action::Shell(ShellAction::ReportGap( "Saved export-settings presets are not available in this build.", )) |
| FILE | 35416 | Update HTML... |  | Action::Shell(ShellAction::ReportGap( "HTML export and re-export are not available in this build.", )) |
| FILE | 35792 | File Info... | Ctrl+Alt+Shift+F | Action::Shell(ShellAction::FileInfo) |
| FILE | 35181 | Export Wizard... |  | Action::Shell(ShellAction::ExportWizard) |
| FILE | 35302 | Batch Process... |  | Action::Shell(ShellAction::ReportGap( "Batch processing of multiple files is not available in this build.", )) |
| FILE | 35313 | Preview in Primary Browser | F12 | Action::Shell(ShellAction::PreviewInBrowser { secondary: false, all_pages: false, }) |
| FILE | 35315 | Preview in Secondary Browser | Shift+F12 | Action::Shell(ShellAction::PreviewInBrowser { secondary: true, all_pages: false, }) |
| FILE | 49003 | Preview All Pages in Primary Browser | Ctrl+F12 | Action::Shell(ShellAction::PreviewInBrowser { secondary: false, all_pages: true, }) |
| FILE | 35314 | Set Primary Browser... |  | Action::Shell(ShellAction::SetBrowser { secondary: false }) |
| FILE | 35316 | Set Secondary Browser... |  | Action::Shell(ShellAction::SetBrowser { secondary: true }) |
| FILE | 57605 | Page Setup... |  | Action::Shell(ShellAction::ReportGap( "Printing and page setup are not available in this build.", )) |
| FILE | 57607 | Print... | Ctrl+P | Action::Shell(ShellAction::ReportGap( "Printing is not available in this build.", )) |
| FILE | 35452 | HTML Setup... |  | Action::Shell(ShellAction::ReportGap( "HTML export options are not available in this build.", )) |
| FILE | 57665 | Exit | Alt+F4 | Action::Shell(ShellAction::Quit) |
| EDIT | 57643 | Undo | Ctrl+Z | Action::Shell(ShellAction::Undo) |
| EDIT | 57644 | Redo | Ctrl+Shift+Z | Action::Shell(ShellAction::Redo) |
| EDIT | 35191 | New Button... |  | Action::Shell(ShellAction::InsertWeb { what: InsertWebKind::Button, }) |
| EDIT | 35195 | New Symbol... | Ctrl+F8 | Action::Sel(SelAction::NewSymbol) |
| EDIT | 35179 | Hotspot | Ctrl+Shift+U | Action::Shell(ShellAction::InsertWeb { what: InsertWebKind::Hotspot, }) |
| EDIT | 35237 | Rectangular Slice |  | Action::Shell(ShellAction::InsertWeb { what: InsertWebKind::RectSlice, }) |
| EDIT | 35786 | Polygon Slice | Alt+Shift+P | Action::Shell(ShellAction::InsertWeb { what: InsertWebKind::PolygonSlice, }) |
| EDIT | 35180 | Empty Bitmap | Ctrl+Alt+Y | Action::Sel(SelAction::EmptyBitmap) |
| EDIT | 35581 | Bitmap Via Copy |  | Action::Sel(SelAction::BitmapViaCopy) |
| EDIT | 35582 | Bitmap Via Cut |  | Action::Sel(SelAction::BitmapViaCut) |
| EDIT | 35309 | Layer | Shift+L | Action::Sel(SelAction::NewLayer) |
| EDIT | 35301 | State | Shift+F | Action::Sel(SelAction::NewFrame) |
| EDIT | 35809 | Page |  | Action::Sel(SelAction::NewPage) |
| EDIT | 43402 | Find and Replace... |  | Action::Shell(ShellAction::ReportGap( "Find and Replace needs the text-search service, which this build does not ship", )) |
| EDIT | 57635 | Cut | Ctrl+X | Action::Shell(ShellAction::Cut) |
| EDIT | 57634 | Copy | Ctrl+C | Action::Shell(ShellAction::Copy) |
| EDIT | 35411 | Copy as Vectors |  | Action::Shell(ShellAction::ReportGap( "Copy as Vectors needs the vector-clipboard serializer, which this build does not ship", )) |
| EDIT | 35415 | Copy HTML Code... |  | Action::Shell(ShellAction::ReportGap( "Copy HTML Code needs the HTML clipboard serializer, which this build does not ship", )) |
| EDIT | 57637 | Paste | Ctrl+V | Action::Shell(ShellAction::Paste) |
| EDIT | 57632 | Clear | Del | Action::Sel(SelAction::Delete) |
| EDIT | 0 | Delete All... |  | Action::Shell(ShellAction::DeleteAll) |
| EDIT | 35430 | Paste as Mask | Ctrl+Alt+V | Action::Shell(ShellAction::PasteAsMask) |
| EDIT | 35127 | Paste Inside | Ctrl+Shift+V | Action::Shell(ShellAction::PasteInside) |
| EDIT | 35033 | Paste Attributes | Ctrl+Alt+Shift+V | Action::Shell(ShellAction::ReportGap( "Paste Attributes needs the attributes clipboard, which this build does not ship", )) |
| EDIT | 35006 | Duplicate | Ctrl+Alt+D | Action::Sel(SelAction::Duplicate) |
| EDIT | 35003 | Clone | Ctrl+Shift+C | Action::Sel(SelAction::Clone) |
| EDIT | 35145 | Crop Selected Bitmap | Ctrl+Alt+C | Action::Shell(ShellAction::ReportGap( "Crop Selected Bitmap needs the bitmap-crop verb, which this build does not ship", )) |
| EDIT | 35346 | Crop Document |  | Action::Sel(SelAction::CropDocument) |
| EDIT | 35034 | Preferences... |  | Action::Shell(ShellAction::ShowPreferences) |
| EDIT | 35429 | Keyboard Shortcuts... |  | Action::Shell(ShellAction::ShowShortcuts) |
| VIEW | 35063 | Zoom In | Ctrl+= | Action::Shell(ShellAction::ZoomIn) |
| VIEW | 35064 | Zoom Out | Ctrl+- | Action::Shell(ShellAction::ZoomOut) |
| VIEW | 35624 | 6% |  | Action::Shell(ShellAction::ZoomTo(0.06)) |
| VIEW | 35617 | 12% |  | Action::Shell(ShellAction::ZoomTo(0.12)) |
| VIEW | 35620 | 25% |  | Action::Shell(ShellAction::ZoomTo(0.25)) |
| VIEW | 35623 | 50% |  | Action::Shell(ShellAction::ZoomTo(0.5)) |
| VIEW | 35625 | 66% |  | Action::Shell(ShellAction::ZoomTo(0.66)) |
| VIEW | 35616 | 100% |  | Action::Shell(ShellAction::ZoomTo(1.0)) |
| VIEW | 35626 | 150% |  | Action::Shell(ShellAction::ZoomTo(1.5)) |
| VIEW | 35619 | 200% |  | Action::Shell(ShellAction::ZoomTo(2.0)) |
| VIEW | 35627 | 300% |  | Action::Shell(ShellAction::ZoomTo(3.0)) |
| VIEW | 35622 | 400% |  | Action::Shell(ShellAction::ZoomTo(4.0)) |
| VIEW | 35629 | 800% |  | Action::Shell(ShellAction::ZoomTo(8.0)) |
| VIEW | 35618 | 1600% |  | Action::Shell(ShellAction::ZoomTo(16.0)) |
| VIEW | 35621 | 3200% |  | Action::Shell(ShellAction::ZoomTo(32.0)) |
| VIEW | 35628 | 6400% |  | Action::Shell(ShellAction::ZoomTo(64.0)) |
| VIEW | 35066 | Fit Selection | Ctrl+0 | Action::Shell(ShellAction::FitSelection) |
| VIEW | 35065 | Fit All | Ctrl+Alt+0 | Action::Shell(ShellAction::FitAll) |
| VIEW | 35367 | Gamma 1.8 |  | Action::Shell(ShellAction::ToggleGamma) |
| VIEW | 35071 | Hide Selection | Ctrl+M | Action::Sel(SelAction::Hide) |
| VIEW | 35826 | Tooltips |  | Action::Shell(ShellAction::ToggleTooltips) |
| VIEW | 35072 | Show All | Ctrl+Shift+M | Action::Shell(ShellAction::ShowAllHidden) |
| VIEW | 35130 | Rulers | Ctrl+Alt+R | Action::Shell(ShellAction::ToggleRulers) |
| VIEW | 35131 | Show Grid | Ctrl+' | Action::Shell(ShellAction::ToggleGrid) |
| VIEW | 35132 | Snap to Grid | Ctrl+Shift+' | Action::Shell(ShellAction::ToggleSnapToGrid) |
| VIEW | 35133 | Edit Grid... | Ctrl+Alt+G | Action::Shell(ShellAction::EditGrid) |
| VIEW | 35134 | Show Guides | Ctrl+; | Action::Shell(ShellAction::ToggleGuides) |
| VIEW | 35135 | Lock Guides | Ctrl+Alt+; | Action::Shell(ShellAction::ToggleGuidesLocked) |
| VIEW | 35136 | Snap to Guides | Ctrl+Shift+; | Action::Shell(ShellAction::ToggleSnapToGuides) |
| VIEW | 49004 | Clear Guides |  | Action::Shell(ShellAction::ClearGuides) |
| VIEW | 35815 | Show Smart Guides | Ctrl+\\ | Action::Shell(ShellAction::ToggleSmartGuides) |
| VIEW | 35821 | Snap to Smart Guides | Ctrl+Shift+\\ | Action::Shell(ShellAction::ToggleSnapToSmartGuides) |
| VIEW | 35299 | Slice Guides | Ctrl+Alt+Shift+; | Action::Shell(ShellAction::ToggleSliceGuides) |
| VIEW | 35426 | Slice Overlay |  | Action::Shell(ShellAction::ToggleSliceOverlay) |
| VIEW | 35088 | Edges | Ctrl+H | Action::Shell(ShellAction::ToggleEdges) |
| SELECT | 35038 | Select All | Ctrl+A | Action::Shell(ShellAction::SelectAll) |
| SELECT | 35040 | Deselect | Ctrl+D | Action::Shell(ShellAction::Deselect) |
| SELECT | 35194 | Superselect | Ctrl+↑ | Action::Sel(SelAction::SelectParents) |
| SELECT | 35193 | Subselect | Ctrl+↓ | Action::Sel(SelAction::SelectChildren) |
| SELECT | 35041 | Select Similar |  | Action::Sel(SelAction::SelectSimilar) |
| SELECT | 35039 | Select Inverse | Ctrl+Shift+I | Action::Shell(ShellAction::SelectInverse) |
| SELECT | 35089 | Feather... |  | Action::Shell(ShellAction::FeatherDialog) |
| SELECT | 35405 | Expand Marquee... |  | Action::Sel(SelAction::AdjustPixelSel { what: "expand", amount: 2, }) |
| SELECT | 35406 | Contract Marquee... |  | Action::Sel(SelAction::AdjustPixelSel { what: "contract", amount: 2, }) |
| SELECT | 35407 | Border Marquee... |  | Action::Sel(SelAction::AdjustPixelSel { what: "border", amount: 2, }) |
| SELECT | 35408 | Smooth Marquee... |  | Action::Sel(SelAction::AdjustPixelSel { what: "smooth", amount: 2, }) |
| SELECT | 35780 | Convert Marquee to Path |  | Action::Sel(SelAction::MarqueeToPath) |
| SELECT | 35467 | Save Bitmap Selection... |  | Action::Sel(SelAction::SaveSelection) |
| SELECT | 35468 | Restore Bitmap Selection... |  | Action::Sel(SelAction::RestoreSelection) |
| SELECT | 35783 | Delete Bitmap Selection... |  | Action::Sel(SelAction::DeleteSavedSelection) |
| MODIFY | 35226 | Image Size... |  | Action::Shell(ShellAction::ImageSize) |
| MODIFY | 35004 | Canvas Size... |  | Action::Shell(ShellAction::CanvasSize) |
| MODIFY | 35005 | Canvas Color... |  | Action::Shell(ShellAction::CanvasColor) |
| MODIFY | 35250 | Trim Canvas |  | Action::Document(DocumentAction::TrimCanvas) |
| MODIFY | 35574 | Fit Canvas |  | Action::Document(DocumentAction::FitCanvas) |
| MODIFY | 35348 | Rotate 180° |  | Action::Document(DocumentAction::Rotate(180)) |
| MODIFY | 35349 | Rotate 90° CW |  | Action::Document(DocumentAction::Rotate(90)) |
| MODIFY | 35350 | Rotate 90° CCW |  | Action::Document(DocumentAction::Rotate(270)) |
| MODIFY | 35451 | Animate Selection... |  | Action::Sel(SelAction::AnimateSelection) |
| MODIFY | 35463 | Settings... |  | Action::Shell(ShellAction::ReportGap( "animation settings need the animation dialog, which this build does not ship", )) |
| MODIFY | 35472 | Remove Animation |  | Action::Sel(SelAction::RemoveAnimation) |
| MODIFY | 35189 | Convert to Symbol... | F8 | Action::Sel(SelAction::ConvertToSymbol) |
| MODIFY | 35334 | Edit Symbol |  | Action::Sel(SelAction::EditSymbol) |
| MODIFY | 35842 | Edit in Place |  | Action::Sel(SelAction::EditSymbol) |
| MODIFY | 35188 | Tween Instances... | Ctrl+Alt+Shift+T | Action::Sel(SelAction::TweenInstances) |
| MODIFY | 35190 | Break Apart |  | Action::Sel(SelAction::BreakApart) |
| MODIFY | 35807 | Swap Symbol... |  | Action::Shell(ShellAction::ReportGap( "Swap Symbol needs an instance re-target verb, which this build does not ship", )) |
| MODIFY | 35445 | Add Pop-up Menu... |  | Action::Shell(ShellAction::ReportGap( "Pop-up menus need the behavior structure editor, which this build does not ship", )) |
| MODIFY | 35592 | Edit Pop-up Menu... |  | Action::Shell(ShellAction::ReportGap( "Pop-up menus need the behavior structure editor, which this build does not ship", )) |
| MODIFY | 35593 | Delete Pop-up Menu |  | Action::Shell(ShellAction::ReportGap( "Pop-up menus need the behavior structure editor, which this build does not ship", )) |
| MODIFY | 35431 | Reveal All |  | Action::Sel(SelAction::AddMask { mode: "reveal all" }) |
| MODIFY | 35432 | Hide All |  | Action::Sel(SelAction::AddMask { mode: "hide all" }) |
| MODIFY | 35430 | Paste as Mask | Ctrl+Alt+V | Action::Shell(ShellAction::PasteAsMask) |
| MODIFY | 35128 | Group as Mask | Ctrl+Shift+G | Action::Shell(ShellAction::ReportGap( "Group as Mask needs a mask-group verb, which this build does not ship", )) |
| MODIFY | 35433 | Reveal Selection |  | Action::Sel(SelAction::AddMask { mode: "reveal selection", }) |
| MODIFY | 35434 | Hide Selection |  | Action::Sel(SelAction::AddMask { mode: "hide selection", }) |
| MODIFY | 35435 | Disable Mask | Ctrl+Shift+K | Action::Sel(SelAction::ToggleMask), DynamicLabel::MaskToggle |
| MODIFY | 35436 | Delete Mask |  | Action::Sel(SelAction::RemoveMask { what_if_image: "discard", }) |
| MODIFY | 35469 | Save Selection as JPEG Mask |  | Action::Sel(SelAction::SaveJpegMask) |
| MODIFY | 35470 | Restore JPEG Mask as Selection |  | Action::Sel(SelAction::RestoreJpegMask) |
| MODIFY | 35576 | Settings... |  | Action::Shell(ShellAction::ReportGap( "JPEG mask settings need the selective-JPEG dialog, which this build does not ship", )) |
| MODIFY | 35471 | Remove JPEG Mask |  | Action::Sel(SelAction::ClearJpegMask) |
| MODIFY | 35784 | Lock Selection |  | Action::Sel(SelAction::LockSelection) |
| MODIFY | 35009 | Flatten Selection | Ctrl+Alt+Shift+Z | Action::Sel(SelAction::FlattenSelection) |
| MODIFY | 35583 | Merge Down | Ctrl+Alt+E | Action::Sel(SelAction::MergeDown) |
| MODIFY | 35008 | Flatten Layers | Ctrl+Alt+Shift+E | Action::Sel(SelAction::FlattenLayers) |
| MODIFY | 35178 | Free Transform | Ctrl+T | Action::Shell(ShellAction::TransformMode(TransformMode::Scale)) |
| MODIFY | 35060 | Scale |  | Action::Shell(ShellAction::NumericTransform) |
| MODIFY | 0 | Scale To... |  | Action::Shell(ShellAction::ScaleTo) |
| MODIFY | 35061 | Skew |  | Action::Shell(ShellAction::NumericTransform) |
| MODIFY | 35090 | Distort |  | Action::Shell(ShellAction::TransformMode(TransformMode::Distort)) |
| MODIFY | 35201 | Numeric Transform... | Ctrl+Shift+T | Action::Shell(ShellAction::NumericTransform) |
| MODIFY | 35173 | Rotate 180° |  | Action::Sel(SelAction::Rotate(180.0)) |
| MODIFY | 35174 | Rotate 90° CW | Ctrl+9 | Action::Sel(SelAction::Rotate(90.0)) |
| MODIFY | 35175 | Rotate 90° CCW | Ctrl+7 | Action::Sel(SelAction::Rotate(-90.0)) |
| MODIFY | 35176 | Flip Horizontal |  | Action::Sel(SelAction::Reflect { horizontal: true, vertical: false, }) |
| MODIFY | 35177 | Flip Vertical |  | Action::Sel(SelAction::Reflect { horizontal: false, vertical: true, }) |
| MODIFY | 35152 | Remove Transformations |  | Action::Sel(SelAction::RemoveTransformations) |
| MODIFY | 35067 | Bring to Front | Ctrl+F | Action::Arrange(Arrange::Front) |
| MODIFY | 35068 | Bring Forward | Ctrl+Shift+F | Action::Arrange(Arrange::Forward) |
| MODIFY | 35070 | Send Backward | Ctrl+Shift+B | Action::Arrange(Arrange::Backward) |
| MODIFY | 35069 | Send to Back | Ctrl+B | Action::Arrange(Arrange::Back) |
| MODIFY | 35073 | Left | Ctrl+Alt+1 | Action::Align("left") |
| MODIFY | 35075 | Center Vertical | Ctrl+Alt+2 | Action::Align("centerX") |
| MODIFY | 35074 | Right | Ctrl+Alt+3 | Action::Align("right") |
| MODIFY | 35077 | Top | Ctrl+Alt+4 | Action::Align("top") |
| MODIFY | 35076 | Center Horizontal | Ctrl+Alt+5 | Action::Align("centerY") |
| MODIFY | 35078 | Bottom | Ctrl+Alt+6 | Action::Align("bottom") |
| MODIFY | 35080 | Distribute Widths | Ctrl+Alt+7 | Action::Distribute("horizontal") |
| MODIFY | 35079 | Distribute Heights | Ctrl+Alt+9 | Action::Distribute("vertical") |
| MODIFY | 35781 | Convert Path to Marquee... |  | Action::Sel(SelAction::PathToMarquee) |
| MODIFY | 35094 | Join | Ctrl+J | Action::Boolean("union") |
| MODIFY | 35095 | Split | Ctrl+Shift+J | Action::Sel(SelAction::SplitPaths) |
| MODIFY | 35211 | Union |  | Action::Boolean("union") |
| MODIFY | 35212 | Intersect |  | Action::Boolean("intersect") |
| MODIFY | 35217 | Punch |  | Action::Boolean("punch") |
| MODIFY | 35213 | Crop |  | Action::Boolean("crop") |
| MODIFY | 35214 | Simplify... |  | Action::Sel(SelAction::Simplify) |
| MODIFY | 35215 | Expand Stroke... |  | Action::Sel(SelAction::ExpandStroke) |
| MODIFY | 35216 | Inset Path... |  | Action::Sel(SelAction::Inset(2.0)) |
| MODIFY | 35183 | Hard Fill |  | Action::Sel(SelAction::FillEdge { mode: "hard" }) |
| MODIFY | 35184 | Anti-Alias Fill |  | Action::Sel(SelAction::FillEdge { mode: "antialias" }) |
| MODIFY | 35185 | Feather Fill |  | Action::Sel(SelAction::FillEdge { mode: "feather" }) |
| MODIFY | 35849 | Snap To Pixel | Ctrl+K | Action::Shell(ShellAction::ReportGap( "Snap To Pixel needs a view snap mode, which this build does not ship", )) |
| MODIFY | 35010 | Group | Ctrl+G | Action::Sel(SelAction::Group) |
| MODIFY | 35062 | Ungroup | Ctrl+U | Action::Sel(SelAction::Ungroup) |
| TEXT | 35343 | Liberation Sans |  | Action::TextFont("Liberation Sans") |
| TEXT | 35344 | Arial |  | Action::TextFont("Arial") |
| TEXT | 35345 | Verdana |  | Action::TextFont("Verdana") |
| TEXT | 35346 | Times New Roman |  | Action::TextFont("Times New Roman") |
| TEXT | 35347 | Courier New |  | Action::TextFont("Courier New") |
| TEXT | 35230 | Other... |  | Action::Shell(ShellAction::ReportGap( "a custom font size needs the size-entry dialog, which this build does not ship", )) |
| TEXT | 35635 | Smaller |  | Action::TextStep(-1) |
| TEXT | 35636 | Larger |  | Action::TextStep(1) |
| TEXT | 35196 | 8 |  | Action::TextSize(8.0) |
| TEXT | 35197 | 9 |  | Action::TextSize(9.0) |
| TEXT | 35198 | 10 |  | Action::TextSize(10.0) |
| TEXT | 35047 | 12 |  | Action::TextSize(12.0) |
| TEXT | 35048 | 14 |  | Action::TextSize(14.0) |
| TEXT | 35049 | 18 |  | Action::TextSize(18.0) |
| TEXT | 35050 | 24 |  | Action::TextSize(24.0) |
| TEXT | 35051 | 36 |  | Action::TextSize(36.0) |
| TEXT | 35052 | 48 |  | Action::TextSize(48.0) |
| TEXT | 35053 | 72 |  | Action::TextSize(72.0) |
| TEXT | 35054 | 96 |  | Action::TextSize(96.0) |
| TEXT | 35141 | 120 |  | Action::TextSize(120.0) |
| TEXT | 35057 | Plain | Ctrl+Alt+Shift+P | Action::TextPlain |
| TEXT | 35055 | Faux Bold | Ctrl+Alt+Shift+B | Action::TextFlag("bold") |
| TEXT | 35056 | Faux Italic | Ctrl+Alt+Shift+I | Action::TextFlag("italic") |
| TEXT | 35320 | Underline | Ctrl+Alt+Shift+U | Action::TextFlag("underline") |
| TEXT | 35044 | Left | Ctrl+Alt+Shift+L | Action::TextJustify(0) |
| TEXT | 35042 | Centered Horizontally | Ctrl+Alt+Shift+C | Action::TextJustify(1) |
| TEXT | 35045 | Right | Ctrl+Alt+Shift+R | Action::TextJustify(2) |
| TEXT | 35043 | Justified | Ctrl+Alt+Shift+J | Action::TextJustify(3) |
| TEXT | 35114 | Top |  | Action::Shell(ShellAction::ReportGap( "vertical text alignment needs an engine verb the format does not yet document", )) |
| TEXT | 35115 | Centered Vertically |  | Action::Shell(ShellAction::ReportGap( "vertical text alignment needs an engine verb the format does not yet document", )) |
| TEXT | 35116 | Bottom |  | Action::Shell(ShellAction::ReportGap( "vertical text alignment needs an engine verb the format does not yet document", )) |
| TEXT | 35117 | Justified Vertically |  | Action::Shell(ShellAction::ReportGap( "vertical text alignment needs an engine verb the format does not yet document", )) |
| TEXT | 49005 | Attach In Path |  | Action::Sel(SelAction::AttachToPath) |
| TEXT | 35118 | Attach to Path | Ctrl+Shift+Y | Action::Sel(SelAction::AttachToPath) |
| TEXT | 35119 | Detach from Path |  | Action::Sel(SelAction::DetachFromPath) |
| TEXT | 35120 | Rotate Around Path |  | Action::TextOnPathMode(0) |
| TEXT | 35121 | Vertical |  | Action::TextOnPathMode(1) |
| TEXT | 35122 | Skew Vertical |  | Action::TextOnPathMode(2) |
| TEXT | 35123 | Skew Horizontal |  | Action::TextOnPathMode(3) |
| TEXT | 35124 | Reverse Direction |  | Action::Sel(SelAction::ReversePathText) |
| TEXT | 35125 | Convert to Paths | Ctrl+Shift+P | Action::Sel(SelAction::ConvertToPaths) |
| TEXT | 35591 | Check Spelling... |  | Action::Shell(ShellAction::ReportGap( "Check Spelling needs the spelling engine, which this build does not ship", )) |
| TEXT | 35594 | Spelling Setup... |  | Action::Shell(ShellAction::ReportGap( "Spelling Setup needs the spelling engine, which this build does not ship", )) |
| COMMANDS | 35386 | Manage Saved Commands... |  | Action::Inert |
| COMMANDS | 35590 | Manage Extensions... |  | Action::Shell(ShellAction::ManageExtensions) |
| COMMANDS | 35319 | Run Script... |  | Action::Shell(ShellAction::ManageExtensions) |
| FILTERS | 35035 | Repeat Filter |  | Action::RepeatFilter |
| FILTERS | 0 | Invert |  | Action::Filter("invert") |
| FILTERS | 0 | Brightness/Contrast |  | Action::Filter("brightnessContrast") |
| FILTERS | 0 | Levels |  | Action::Filter("levels") |
| FILTERS | 0 | Curves |  | Action::Filter("curves") |
| FILTERS | 0 | Hue/Saturation |  | Action::Filter("hueSaturation") |
| FILTERS | 0 | Auto Levels |  | Action::Filter("autoLevels") |
| FILTERS | 0 | Color Fill |  | Action::Filter("colorFill") |
| FILTERS | 0 | Convert to Alpha |  | Action::Filter("convertToAlpha") |
| FILTERS | 0 | Blur |  | Action::Filter("blur") |
| FILTERS | 0 | Blur More |  | Action::Filter("blurMore") |
| FILTERS | 0 | Gaussian Blur |  | Action::Filter("gaussianBlur") |
| FILTERS | 0 | Motion Blur |  | Action::Filter("motionBlur") |
| FILTERS | 0 | Radial Blur |  | Action::Filter("radialBlur") |
| FILTERS | 0 | Zoom Blur |  | Action::Filter("zoomBlur") |
| FILTERS | 0 | Sharpen |  | Action::Filter("sharpen") |
| FILTERS | 0 | Sharpen More |  | Action::Filter("sharpenMore") |
| FILTERS | 0 | Unsharp Mask |  | Action::Filter("unsharpMask") |
| FILTERS | 0 | Add Noise |  | Action::Filter("addNoise") |
| FILTERS | 0 | Find Edges |  | Action::Filter("findEdges") |
| FILTERS | 0 | Clouds |  | Action::Filter("clouds") |
| FILTERS | 0 | Difference Clouds |  | Action::Filter("differenceClouds") |
| FILTERS | 0 | Drop Shadow |  | Action::Filter("dropShadow") |
| FILTERS | 0 | Inner Shadow |  | Action::Filter("innerShadow") |
| FILTERS | 0 | Solid Shadow |  | Action::Filter("solidShadow") |
| FILTERS | 0 | Inner Glow |  | Action::Filter("innerGlow") |
| FILTERS | 0 | Glow |  | Action::Filter("glow") |
| FILTERS | 0 | Inner Bevel |  | Action::Filter("innerBevel") |
| FILTERS | 0 | Outer Bevel |  | Action::Filter("outerBevel") |
| FILTERS | 0 | Raised Emboss |  | Action::Filter("emboss") |
| FILTERS | 0 | Inset Emboss |  | Action::Filter("pillowEmboss") |
| WINDOW | 57648 | Duplicate Window |  | Action::Shell(ShellAction::SingleDocument) |
| WINDOW | 35298 | Hide Panels | Tab | Action::Shell(ShellAction::ToggleHidePanels) |
| WINDOW | 35058 | Tools | Ctrl+Alt+T | Action::Shell(ShellAction::ToggleTools) |
| WINDOW | 35586 | Properties |  | Action::Shell(ShellAction::TogglePanel("Properties")) |
| WINDOW | 43409 | Optimize |  | Action::Shell(ShellAction::TogglePanel("Optimize")) |
| WINDOW | 43412 | Layers | Ctrl+Alt+L | Action::Shell(ShellAction::TogglePanel("Layers")) |
| WINDOW | 45816 | Common Library |  | Action::Shell(ShellAction::TogglePanel("Common Library")) |
| WINDOW | 49125 | CSS Properties |  | Action::Shell(ShellAction::TogglePanel("CSS Properties")) |
| WINDOW | 35798 | Pages | Ctrl+Alt+O | Action::Shell(ShellAction::TogglePanel("Pages")) |
| WINDOW | 43410 | States | Ctrl+Alt+K | Action::Shell(ShellAction::TogglePanel("States")) |
| WINDOW | 43418 | History |  | Action::Shell(ShellAction::TogglePanel("History")) |
| WINDOW | 43422 | Auto Shapes |  | Action::Shell(ShellAction::TogglePanel("Auto Shapes")) |
| WINDOW | 43415 | Styles | Ctrl+Alt+J | Action::Shell(ShellAction::TogglePanel("Styles")) |
| WINDOW | 43416 | Document Library |  | Action::Shell(ShellAction::TogglePanel("Document Library")) |
| WINDOW | 43414 | URL | Ctrl+Alt+U | Action::Shell(ShellAction::TogglePanel("URL")) |
| WINDOW | 43405 | Color Mixer | Ctrl+Alt+M | Action::Shell(ShellAction::TogglePanel("Color Mixer")) |
| WINDOW | 43408 | Swatches | Ctrl+Alt+S | Action::Shell(ShellAction::TogglePanel("Swatches")) |
| WINDOW | 43404 | Info | Ctrl+Alt+I | Action::Shell(ShellAction::TogglePanel("Info")) |
| WINDOW | 43413 | Behaviors | Ctrl+Alt+H | Action::Shell(ShellAction::TogglePanel("Behaviors")) |
| WINDOW | 43402 | Find and Replace |  | Action::Shell(ShellAction::TogglePanel("Find and Replace")) |
| WINDOW | 43403 | Slices |  | Action::Shell(ShellAction::TogglePanel("Slices")) |
| WINDOW | 43406 | HTML Preview |  | Action::Shell(ShellAction::TogglePanel("HTML Preview")) |
| WINDOW | 57650 | Cascade |  | Action::Shell(ShellAction::SingleDocument) |
| WINDOW | 57651 | Tile Horizontally |  | Action::Shell(ShellAction::SingleDocument) |
| WINDOW | 57652 | Tile Vertically |  | Action::Shell(ShellAction::SingleDocument) |
| HELP | 57667 | Online Help |  | Action::Shell(ShellAction::OnlineHelp) |
| HELP | 0 | Keyboard Shortcuts\tF1 |  | Action::Shell(ShellAction::ShowShortcuts) |
| HELP | 0 | Feature List |  | Action::Shell(ShellAction::FeatureList) |
| HELP | 0 | Roadmap and Tutorials |  | Action::Shell(ShellAction::Tutorials) |
| HELP | 0 | Report a Bug or Request a Feature... |  | Action::Shell(ShellAction::ReportIssue) |
| HELP | 0 | Release Notes |  | Action::Shell(ShellAction::ReleaseNotes) |
| HELP | 35637 | Manage Extensions... |  | Action::Shell(ShellAction::ManageExtensions) |
| HELP | 57664 | About FireCraft... |  | Action::Shell(ShellAction::About) |
| HELP | 35035 | Repeat Filter |  | Action::RepeatFilter |

## Next

1. Give every row a stable id and a typed payload (B1.2), one row = one command;
   the legacy tree's CS6 ids are the natural candidates for the shared ids.
2. Reconcile the two trees row by row: same label, different id or handler.
3. Rows that only set `app.*` fields become commands with a `set` payload, not
   ad-hoc assignments.
4. B1.5's golden test asserts every row maps to exactly one id.
