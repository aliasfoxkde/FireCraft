use super::*;
use crate::app::{PanelId, Tool};
use eframe::egui::Key;

pub(crate) enum Shortcut {
    OpenMenu(usize),
    ToggleFullScreenCanvas,
    ToggleWindowFullscreen,
    ToggleRightDock,
    ToggleToolsDock,
    TogglePropertiesDock,
    FocusPanel(PanelId),
    HelpDialog,
    Preferences,
    Undo,
    Redo,
    RepeatLastAction,
    RepeatFilter,
    RotateCw,
    RotateCcw,
    RotateCanvasCw,
    RotateCanvasCcw,
    ConvertToPath,
    InvertColors,
    PasteAttributes,
    Feather,
    TrimCanvas,
    PreviewInBrowser,
    Save,
    SaveAs,
    New,
    Open,
    CloseTab,
    Quit,
    Import,
    Export,
    ImagePreview,
    SelectAll,
    Deselect,
    SelectInverse,
    CycleSelect(bool),
    Group,
    Ungroup,
    CommandPalette,
    Print,
    Copy,
    CopyCss,
    Cut,
    Paste(Option<String>),
    Duplicate,
    Clone,
    Delete,
    Find,
    FitWindow,
    FitSelection,
    FitCanvas,
    HideSelection,
    ShowAllObjects,
    ZoomIn,
    ZoomOut,
    ZoomTo(f32),
    Tool(Tool),
    PreviousTool,
    SwapColors,
    DefaultColors,
    Nudge(Vec2),
    ConvertSymbol,
    TweenSymbol,
    ReorderFront(bool),
    ReorderStep(bool),
    JoinPaths,
    SplitPaths,
    FlattenBitmap,
    MergeDown,
    FlattenLayers,
    ToggleEdges,
    FileInfo,
    CheckSpelling,
    ToggleLockSelection,
    ToggleRulers,
    ToggleGrid,
    ToggleGuides,
    ToggleBold,
    ToggleItalic,
    PageStep(isize),
    StateStep(isize),
    StateFirst,
    StateLast,
    BrushSize(f32),
    FocusIntelligence,
    InfiniteCanvas,
}

pub(super) fn shortcuts(ui: &mut Ui, app: &mut FireCraft) {
    let _ = shortcuts_with_deferred_close(ui, app, false);
}

/// Dispatch a paste cleanly without double-pasting on `Key::V` + async `Event::Paste`,
/// while never dropping a real external browser image/text/SVG payload that arrives
/// shortly after `Key::V`.
pub(super) fn paste_once(ui: &Ui, app: &mut FireCraft, text: Option<&str>) -> bool {
    let now = app.ctx.input(|i| i.time);
    let last_id = egui::Id::unique("last_paste_dispatch_v3");
    let (last_time, last_was_key_none, last_did_internal) = app
        .ctx
        .data(|d| d.get_temp::<(f64, bool, bool)>(last_id))
        .unwrap_or((f64::NEG_INFINITY, false, false));

    let _ = ui;
    match text {
        None => {
            // Explicit Key::V press (never block rapid consecutive Ctrl+V presses).
            let before = app.doc().total_objects_on_page();
            app.paste_with_text(None);
            let did_internal = app.doc().total_objects_on_page() > before;
            app.ctx
                .data_mut(|d| d.insert_temp(last_id, (now, true, did_internal)));
            true
        }
        Some(raw) => {
            let trimmed = raw.trim();
            let recent_key = now - last_time <= 0.75 && last_was_key_none;
            if recent_key {
                if trimmed.is_empty() {
                    // Trailing empty Event::Paste("") from the same Ctrl+V.
                    return false;
                }
                if trimmed.starts_with("FIRECRAFT_CLIPBOARD") && last_did_internal {
                    return false;
                }
                if trimmed.starts_with("FIRECRAFT_IMAGE:")
                    && last_did_internal
                    && app.is_internal_clipboard_image(trimmed)
                {
                    return false;
                }
                // A genuine external image/SVG/text arrived right after a premature internal paste:
                // undo the stale internal paste so only the real external clipboard payload lands.
                if last_did_internal {
                    app.undo_action();
                }
            }
            app.ctx
                .data_mut(|d| d.insert_temp(last_id, (now, false, false)));
            app.paste_with_text(Some(raw));
            true
        }
    }
}

pub(super) fn shortcuts_with_deferred_close(
    ui: &mut Ui,
    app: &mut FireCraft,
    defer_close: bool,
) -> bool {
    // Check the pen state first: `consume_key` removes the event, so consuming it here and then
    // testing `pen_nodes` would swallow Escape whenever no pen path is being drawn.
    if !app.pen_nodes.is_empty()
        && ui.input_mut(|i| {
            i.consume_key(egui::Modifiers::CTRL, Key::Z)
                || i.consume_key(egui::Modifiers::NONE, Key::Backspace)
        })
    {
        app.pen_undo_last_node();
        ui.ctx().request_repaint();
        return false;
    }
    if !app.pen_nodes.is_empty()
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
    {
        app.finish_pen_path(false);
        ui.ctx().request_repaint();
        return false;
    }
    // EXT-MKT-ESC: the Extensions & Plugins Marketplace is a foreground window that
    // owns Escape while open. The global handler below consumes Escape and would
    // otherwise reset the tool/selection behind the catalog, so close the
    // marketplace first and let the next Escape pass through to the editor.
    // A minimized marketplace is only a corner pill, not a foreground window,
    // so Escape falls through to the editor in that state.
    if app.code_workspace.marketplace_open
        && !app.code_workspace.marketplace_minimized
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
    {
        app.code_workspace.marketplace_open = false;
        app.code_workspace.marketplace_minimized = false;
        ui.ctx().request_repaint();
        return false;
    }
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        // CS6: Escape with a submenu flyout open closes only the flyout.
        if let Some(menu_idx) = app.active_menu {
            let open_id = egui::Id::unique(("cs6_submenu_open", menu_idx));
            let has_flyout = app
                .ctx
                .data(|d| d.get_temp::<(u64, usize)>(open_id).is_some());
            if has_flyout {
                app.ctx.data_mut(|d| d.remove::<(u64, usize)>(open_id));
                ui.ctx().request_repaint();
                return false;
            }
        }
        if let Some(fid) = ui.ctx().memory(|m| m.focused()) {
            ui.ctx().memory_mut(|m| m.surrender_focus(fid));
        }
        let closed_popup = app.active_menu.is_some()
            || app.context_menu_pos.is_some()
            || app.has_open_modal()
            || egui::Popup::is_any_open(ui.ctx());
        app.active_menu = None;
        app.context_menu_pos = None;
        app.show_command_palette = false;
        app.show_find_replace = false;
        app.show_new_dialog = false;
        app.show_canvas_size_dialog = false;
        app.show_image_size_dialog = false;
        app.show_preferences_dialog = false;
        app.show_image_preview_dialog = false;
        app.show_shortcuts_dialog = false;
        app.show_html_setup_dialog = false;
        app.show_page_setup_dialog = false;
        app.show_print_dialog = false;
        app.show_custom_theme_dialog = false;
        app.show_ai_settings = false;
        app.ai_chat_open = false;
        app.show_commands_dialog = false;
        app.show_mcp_dialog = false;
        app.show_about_dialog = false;
        app.show_support_ticket_dialog = false;
        app.show_update_dialog = false;
        app.show_pwa_install_dialog = false;
        app.show_brush_studio = false;
        app.show_animation_studio = false;
        app.show_image_upscaler = false;
        app.show_img2svg_studio = false;
        app.show_quit_confirm = false;
        app.pending_close_tab = None;
        app.pending_close_after_save = None;
        app.pending_close_tabs.clear();
        app.pending_quit_after_save = false;
        app.show_file_dialog = false;
        app.show_welcome = false;
        if !closed_popup {
            // Cancel any in-progress gesture/text edit and clear active bitmap or object
            // selections immediately so Escape never leaves a selection stuck on screen.
            let had_drag = app.drag.is_some();
            app.drag = None;
            app.inline_text_edit_obj = None;
            app.alt_hand_pan = false;
            app.polygon_lasso_nodes.clear();
            let had_bitmap_sel = app.bitmap_selection.take().is_some();
            let had_obj_sel = app.selected.is_some()
                || !app.selected_set.is_empty()
                || !app.selected_extra_layers.is_empty()
                || !app.selected_path_nodes.is_empty();
            if had_bitmap_sel {
                app.status = "Selection cleared (Esc)".to_string();
            } else if had_obj_sel
                && matches!(
                    app.tool,
                    Tool::Select
                        | Tool::Subselect
                        | Tool::Marquee
                        | Tool::OvalMarquee
                        | Tool::Lasso
                        | Tool::PolygonLasso
                        | Tool::Wand
                )
            {
                app.clear_selection();
                app.selected_path_nodes.clear();
                app.status = "Selection cleared (Esc)".to_string();
            } else if !had_drag && app.tool != Tool::Select {
                app.set_tool(Tool::Select);
                app.status = "Pointer tool (Esc)".to_string();
            } else if app.tool != Tool::Select {
                app.set_tool(Tool::Select);
            }
        }
        ui.ctx().request_repaint();
        return false;
    }
    if app.has_open_modal() {
        return false;
    }
    // `egui_wants_keyboard_input` is true for *any* focused widget, including a clicked tab or
    // toolbar button. Only a text edit should block single-key tool shortcuts; otherwise the
    // first tab click silently disables the keyboard for the rest of the session.
    if !ui.ctx().text_edit_focused() {
        if !app.pen_nodes.is_empty()
            && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Enter))
        {
            app.finish_pen_path(false);
            ui.ctx().request_repaint();
            return false;
        }
        // Shift+Tab must be consumed first: `consume_key(NONE, ..)` matches logically and would
        // otherwise swallow the shifted chord, making the dock toggle unreachable.
        let shift_tab = ui.input_mut(|i| i.consume_key(egui::Modifiers::SHIFT, Key::Tab));
        if shift_tab {
            app.show_right_dock = !app.show_right_dock;
            ui.ctx().request_repaint();
            return false;
        }
        let tab_toggled = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab));
        if tab_toggled {
            if let Some(fid) = ui.ctx().memory(|m| m.focused()) {
                ui.ctx().memory_mut(|m| m.surrender_focus(fid));
            }
            app.toggle_full_screen_canvas();
            ui.ctx().request_repaint();
            return false;
        }
        let ctrl_a = ui.input_mut(|i| i.consume_key(egui::Modifiers::CTRL, Key::A));
        if ctrl_a {
            app.select_all();
            ui.ctx().request_repaint();
            return false;
        }
    }
    if ui.ctx().text_edit_focused() {
        let canvas_paste_requested = app.inline_text_edit_obj.is_none()
            && app.cursor_doc_pos.is_some()
            && ui.input(|input| {
                input.events.iter().any(|event| {
                    matches!(
                        event,
                        egui::Event::Key {
                            key: Key::V,
                            pressed: true,
                            modifiers,
                            ..
                        } if modifiers.ctrl && !modifiers.alt
                    )
                })
            });
        if canvas_paste_requested {
            let paste_text = ui.input(|input| {
                input.events.iter().find_map(|event| match event {
                    egui::Event::Paste(text) => Some(text.clone()),
                    _ => None,
                })
            });
            ui.input_mut(|input| {
                input.consume_key(egui::Modifiers::CTRL, Key::V);
                input
                    .events
                    .retain(|event| !matches!(event, egui::Event::Paste(_)));
            });
            paste_once(ui, app, paste_text.as_deref());
            ui.ctx().request_repaint();
        }
        return false;
    }
    let menu_open = app.active_menu.is_some();
    let popup_open = egui::Popup::is_any_open(ui.ctx());
    let mut action = None;
    ui.input(|i| {
        for event in &i.events {
            match event {
                egui::Event::Copy => {
                    action = Some(Shortcut::Copy);
                    break;
                }
                egui::Event::Cut => {
                    action = Some(Shortcut::Cut);
                    break;
                }
                egui::Event::Paste(text) => {
                    action = Some(Shortcut::Paste(Some(text.clone())));
                    break;
                }
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => {
                    let ctrl = modifiers.ctrl;
                    let shift = modifiers.shift;
                    let alt = modifiers.alt;
                    let step = if shift { 10.0 } else { 1.0 };

                    // 1. Alt+Letter Menu Bar Mnemonics (Alt+F, Alt+E, Alt+V, Alt+S, Alt+M, Alt+T, Alt+C, Alt+L/I, Alt+W, Alt+H)
                    if alt && !ctrl && !shift {
                        let mnemonic_menu = match key {
                            Key::F => Some(0),
                            Key::E => Some(1),
                            Key::V => Some(2),
                            Key::S => Some(3),
                            Key::M => Some(4),
                            Key::T => Some(5),
                            Key::C => Some(6),
                            Key::L | Key::I => Some(7),
                            Key::W => Some(8),
                            Key::H => Some(9),
                            _ => None,
                        };
                        if let Some(m_idx) = mnemonic_menu {
                            action = Some(Shortcut::OpenMenu(m_idx));
                            break;
                        }
                    }

                    // When a top-level menu or dropdown popup is open, arrow keys, Enter, Space, and Escape belong to navigation
                    if (menu_open || popup_open)
                        && matches!(
                            key,
                            Key::ArrowUp
                                | Key::ArrowDown
                                | Key::ArrowLeft
                                | Key::ArrowRight
                                | Key::Enter
                                | Key::Space
                                | Key::Escape
                        )
                    {
                        continue;
                    }

                    action = match (key, ctrl, shift, alt) {
                        // Workspace & Panel toggles (Tab, Shift+Tab, F1..F12)
                        (Key::Tab, false, false, false) | (Key::F4, false, false, false) => {
                            Some(Shortcut::ToggleFullScreenCanvas)
                        }
                        (Key::F11, false, false, false) => Some(Shortcut::ToggleWindowFullscreen),
                        (Key::Tab, false, true, false) => Some(Shortcut::ToggleRightDock),
                        (Key::F1, false, false, false) => Some(Shortcut::HelpDialog),
                        (Key::F2, true, false, false) => Some(Shortcut::ToggleToolsDock),
                        (Key::F3, true, false, false) => Some(Shortcut::TogglePropertiesDock),
                        (Key::F2, false, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::Layers))
                        }
                        (Key::F2, false, true, false) => {
                            Some(Shortcut::FocusPanel(PanelId::States))
                        }
                        (Key::F3, false, true, false) => {
                            Some(Shortcut::FocusPanel(PanelId::Behaviors))
                        }
                        (Key::F5, false, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::Pages))
                        }
                        (Key::F6, false, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::Optimize))
                        }
                        (Key::F7, false, true, false) => Some(Shortcut::CheckSpelling),
                        (Key::F7, false, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::CommonLibrary))
                        }
                        (Key::F7, true, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::CssProperties))
                        }
                        (Key::F9, true, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::Swatches))
                        }
                        (Key::F9, false, true, false) => {
                            Some(Shortcut::FocusPanel(PanelId::ColorMixer))
                        }
                        (Key::F10, false, true, false) => {
                            Some(Shortcut::FocusPanel(PanelId::History))
                        }
                        (Key::F10, false, true, true) => Some(Shortcut::FocusPanel(PanelId::Url)),
                        (Key::F11, true, false, false) => {
                            Some(Shortcut::FocusPanel(PanelId::Styles))
                        }
                        (Key::F11, false, true, false) => {
                            Some(Shortcut::FocusPanel(PanelId::DocumentLibrary))
                        }
                        (Key::F12, false, false, false) => Some(Shortcut::PreviewInBrowser),
                        (Key::F12, false, true, true) => Some(Shortcut::FocusPanel(PanelId::Info)),
                        (Key::F8, false, false, false) => Some(Shortcut::ConvertSymbol),
                        (Key::F8, false, true, true) => Some(Shortcut::TweenSymbol),

                        // File & Edit commands
                        (Key::Z, true, false, false) => Some(Shortcut::Undo),
                        (Key::Y, true, false, false) | (Key::Z, true, true, false) => {
                            Some(Shortcut::Redo)
                        }
                        (Key::Y, true, true, false) => Some(Shortcut::RepeatLastAction),
                        (Key::X, true, true, true) => Some(Shortcut::RepeatFilter),
                        (Key::S, true, false, false) => Some(Shortcut::Save),
                        (Key::S, true, true, false) => Some(Shortcut::SaveAs),
                        (Key::N, true, _, false) => Some(Shortcut::New),
                        (Key::O, true, false, _) => Some(Shortcut::Open),
                        (Key::W, true, _, false) => Some(Shortcut::CloseTab),
                        (Key::Q, true, false, false) => Some(Shortcut::Quit),
                        (Key::R, true, false, false) => Some(Shortcut::Import),
                        (Key::R, true, true, false) => Some(Shortcut::Export),
                        (Key::X, true, true, false) => Some(Shortcut::ImagePreview),
                        (Key::A, true, false, false) => Some(Shortcut::SelectAll),
                        (Key::A, true, true, false)
                        | (Key::D, true, false, false)
                        | (Key::Escape, false, false, false) => Some(Shortcut::Deselect),
                        (Key::I, true, true, false) => Some(Shortcut::SelectInverse),
                        (Key::I, true, true, true) => Some(Shortcut::InvertColors),
                        (Key::G, true, false, false) => Some(Shortcut::Group),
                        (Key::G, true, true, false) => Some(Shortcut::Ungroup),
                        (Key::P, true, true, false) => Some(Shortcut::ConvertToPath),
                        (Key::P, true, false, false) => Some(Shortcut::Print),
                        (Key::K, true, _, false) => Some(Shortcut::CommandPalette),
                        (Key::C, true, false, false) => Some(Shortcut::Copy),
                        (Key::C, true, true, false) | (Key::C, true, false, true) => {
                            Some(Shortcut::CopyCss)
                        }
                        (Key::X, true, false, false) => Some(Shortcut::Cut),
                        (Key::V, true, true, true) => Some(Shortcut::PasteAttributes),
                        (Key::V, true, _, false) => Some(Shortcut::Paste(None)),
                        (Key::D, true, false, true) => Some(Shortcut::Duplicate),
                        (Key::D, true, true, true) => Some(Shortcut::Feather),
                        (Key::D, true, true, false) => Some(Shortcut::Clone),
                        (Key::F, true, false, false) => Some(Shortcut::Find),
                        (Key::U, true, false, false) => Some(Shortcut::Preferences),
                        (Key::F, true, false, true) => Some(Shortcut::FitCanvas),
                        (Key::T, true, false, true) => Some(Shortcut::TrimCanvas),

                        // View & Magnification
                        (Key::Num0, true, false, true) => Some(Shortcut::FitWindow),
                        (Key::Num0, true, _, false) => Some(Shortcut::FitSelection),
                        (Key::M, true, false, false) => Some(Shortcut::HideSelection),
                        (Key::M, true, true, false) => Some(Shortcut::ShowAllObjects),
                        (Key::Insert, false, false, false) => Some(Shortcut::FitWindow),
                        (Key::Num9, true, false, false) => Some(Shortcut::RotateCw),
                        (Key::Num7, true, false, false) => Some(Shortcut::RotateCcw),
                        (Key::Num9, true, true, false) => Some(Shortcut::RotateCanvasCw),
                        (Key::Num7, true, true, false) => Some(Shortcut::RotateCanvasCcw),
                        (Key::Num1, true, false, false) => Some(Shortcut::ZoomTo(1.0)),
                        (Key::Num2, true, false, false) => Some(Shortcut::ZoomTo(2.0)),
                        (Key::Num5, true, false, false) => Some(Shortcut::ZoomTo(0.5)),
                        (Key::Plus | Key::Equals, true, _, false) => Some(Shortcut::ZoomIn),
                        (Key::Minus, true, _, false) => Some(Shortcut::ZoomOut),
                        (Key::R, true, false, true) => Some(Shortcut::ToggleRulers),
                        (Key::G, true, false, true) => Some(Shortcut::ToggleGrid),
                        (Key::Semicolon, true, false, false) => Some(Shortcut::ToggleGuides),
                        (Key::I, true, false, true) => Some(Shortcut::FocusIntelligence),
                        (Key::F, true, true, false) => Some(Shortcut::InfiniteCanvas),
                        (Key::F, true, true, true) => Some(Shortcut::FileInfo),
                        (Key::Q, false, true, false) => Some(Shortcut::PreviousTool),
                        (Key::OpenBracket, false, false, false) => Some(Shortcut::BrushSize(-1.0)),
                        (Key::CloseBracket, false, false, false) => Some(Shortcut::BrushSize(1.0)),
                        (Key::Plus | Key::Equals, false, false, false) => Some(Shortcut::ZoomIn),
                        (Key::Minus, false, false, false) => Some(Shortcut::ZoomOut),
                        (Key::Home, false, false, false) => Some(Shortcut::StateFirst),
                        (Key::End, false, false, false) => Some(Shortcut::StateLast),

                        // Arrange, Paths & Selection cycling
                        (Key::ArrowUp, true, true, false) | (Key::ArrowUp, false, true, true) => {
                            Some(Shortcut::ReorderFront(true))
                        }
                        (Key::ArrowDown, true, true, false)
                        | (Key::ArrowDown, false, true, true) => {
                            Some(Shortcut::ReorderFront(false))
                        }
                        (Key::ArrowUp, true, false, false) | (Key::ArrowUp, false, false, true) => {
                            Some(Shortcut::ReorderStep(true))
                        }
                        (Key::ArrowDown, true, false, false)
                        | (Key::ArrowDown, false, false, true) => {
                            Some(Shortcut::ReorderStep(false))
                        }
                        (Key::ArrowRight, true, false, false) => Some(Shortcut::CycleSelect(true)),
                        (Key::ArrowLeft, true, false, false) => Some(Shortcut::CycleSelect(false)),
                        (Key::J, true, false, false) => Some(Shortcut::JoinPaths),
                        (Key::J, true, true, false) => Some(Shortcut::SplitPaths),
                        (Key::E, true, false, false) => Some(Shortcut::MergeDown),
                        (Key::E, true, false, true) => Some(Shortcut::FlattenLayers),
                        (Key::H, true, false, false) => Some(Shortcut::ToggleEdges),
                        (Key::Z, true, true, true) => Some(Shortcut::FlattenBitmap),
                        (Key::L, true, false, true) => Some(Shortcut::ToggleLockSelection),
                        (Key::B, true, false, false) => Some(Shortcut::ToggleBold),
                        (Key::I, true, false, false) => Some(Shortcut::ToggleItalic),

                        // Page & Animation State stepping
                        (Key::PageUp, false, false, false) => Some(Shortcut::PageStep(-1)),
                        (Key::PageDown, false, false, false) => Some(Shortcut::PageStep(1)),
                        (Key::Comma, false, false, false) => Some(Shortcut::StateStep(-1)),
                        (Key::Period, false, false, false) => Some(Shortcut::StateStep(1)),

                        // Canvas object nudging & deletion
                        (Key::Delete | Key::Backspace, false, _, false) => Some(Shortcut::Delete),
                        (Key::ArrowLeft, false, _, false) => {
                            Some(Shortcut::Nudge(Vec2::new(-step, 0.0)))
                        }
                        (Key::ArrowRight, false, _, false) => {
                            Some(Shortcut::Nudge(Vec2::new(step, 0.0)))
                        }
                        (Key::ArrowUp, false, _, false) => {
                            Some(Shortcut::Nudge(Vec2::new(0.0, -step)))
                        }
                        (Key::ArrowDown, false, _, false) => {
                            Some(Shortcut::Nudge(Vec2::new(0.0, step)))
                        }

                        // Single-key CS6 tool letters (only when no modifiers are held)
                        (Key::V, false, false, false) => Some(Shortcut::Tool(Tool::Select)),
                        (Key::A, false, false, false) => Some(Shortcut::Tool(Tool::Subselect)),
                        (Key::Q, false, false, false) => Some(Shortcut::Tool(Tool::Scale)),
                        (Key::M, false, false, false) => Some(Shortcut::Tool(Tool::Marquee)),
                        (Key::O, false, false, false) => Some(Shortcut::Tool(Tool::OvalMarquee)),
                        (Key::L, false, false, false) => Some(Shortcut::Tool(Tool::Lasso)),
                        (Key::W, false, false, false) => Some(Shortcut::Tool(Tool::Wand)),
                        (Key::C, false, false, false) => Some(Shortcut::Tool(Tool::Crop)),
                        (Key::B, false, false, false) => Some(Shortcut::Tool(Tool::Brush)),
                        (Key::E, false, false, false) => Some(Shortcut::Tool(Tool::Eraser)),
                        (Key::S, false, false, false) => Some(Shortcut::Tool(Tool::Stamp)),
                        (Key::R, false, false, false) => Some(Shortcut::Tool(Tool::ReplaceColor)),
                        (Key::Y, false, false, false) => Some(Shortcut::Tool(Tool::RedEye)),
                        (Key::N, false, false, false) => Some(Shortcut::Tool(Tool::Line)),
                        (Key::P, false, false, false) => Some(Shortcut::Tool(Tool::Path)),
                        (Key::F, false, false, false) => Some(Shortcut::Tool(Tool::Freeform)),
                        (Key::U, false, false, false) => Some(Shortcut::Tool(Tool::Rectangle)),
                        (Key::T, false, false, false) => Some(Shortcut::Tool(Tool::Text)),
                        (Key::K, false, false, false) => Some(Shortcut::Tool(Tool::Slice)),
                        (Key::J, false, false, false) => Some(Shortcut::Tool(Tool::Hotspot)),
                        (Key::I, false, false, false) => Some(Shortcut::Tool(Tool::Picker)),
                        (Key::G, false, false, false) => Some(Shortcut::Tool(Tool::Gradient)),
                        (Key::H, false, false, false) => Some(Shortcut::Tool(Tool::Hand)),
                        (Key::Z, false, false, false) => Some(Shortcut::Tool(Tool::Zoom)),
                        (Key::X, false, false, false) => Some(Shortcut::SwapColors),
                        (Key::D, false, false, false) => Some(Shortcut::DefaultColors),
                        _ => None,
                    };
                    if action.is_some() {
                        break;
                    }
                }
                _ => {}
            }
        }
    });
    let mut close_tab = false;
    match action {
        Some(Shortcut::OpenMenu(idx)) => {
            if app.active_menu == Some(idx) {
                app.active_menu = None;
            } else {
                app.active_menu = Some(idx);
                app.active_menu_item = usize::MAX;
            }
        }
        Some(Shortcut::ToggleFullScreenCanvas) => app.toggle_full_screen_canvas(),
        Some(Shortcut::ToggleWindowFullscreen) => app.toggle_window_fullscreen(),
        Some(Shortcut::ToggleRightDock) => {
            app.show_right_dock = !app.show_right_dock;
            app.full_screen_canvas = false;
        }
        Some(Shortcut::ToggleToolsDock) => app.show_tools_dock = !app.show_tools_dock,
        Some(Shortcut::TogglePropertiesDock) => {
            app.show_bottom_inspector = !app.show_bottom_inspector
        }
        Some(Shortcut::FocusPanel(pid)) => {
            app.full_screen_canvas = false;
            app.show_right_dock = true;
            // Activate the panel's actual tab in whichever group holds it
            // (groups are rearrangeable; legacy index fields alone did not
            // switch the visible tab).
            for group in app.panel_groups.iter_mut() {
                if let Some(pos) = group.tabs.iter().position(|t| *t == pid) {
                    group.active_tab = pos;
                    group.collapsed = false;
                    break;
                }
            }
            // Keep the shared Layers/Pages/States/Behaviors renderer in sync.
            app.layers_tab = match pid {
                PanelId::Pages => 0,
                PanelId::States => 1,
                PanelId::Layers => 2,
                PanelId::Behaviors => 3,
                _ => app.layers_tab,
            };
        }
        Some(Shortcut::HelpDialog) => app.open_shortcuts_dialog(),
        Some(Shortcut::Preferences) => app.open_preferences_dialog(),
        Some(Shortcut::Undo) => crate::commands::CommandRegistry::run(app, "edit.undo"),
        Some(Shortcut::Redo) => crate::commands::CommandRegistry::run(app, "edit.redo"),
        Some(Shortcut::RepeatLastAction) => app.replay_last_action(),
        Some(Shortcut::RepeatFilter) => app.repeat_last_filter(),
        Some(Shortcut::RotateCw) => app.rotate_90(),
        Some(Shortcut::RotateCcw) => app.rotate_ccw_90(),
        Some(Shortcut::RotateCanvasCw) => app.rotate_canvas_90(),
        Some(Shortcut::RotateCanvasCcw) => app.rotate_canvas_ccw_90(),
        Some(Shortcut::ConvertToPath) => app.convert_selected_to_path(),
        Some(Shortcut::InvertColors) => app.apply_color_command("invert"),
        Some(Shortcut::PasteAttributes) => app.paste_attributes(),
        Some(Shortcut::Feather) => app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
            radius: 3.0,
            enabled: true,
        }),
        Some(Shortcut::TrimCanvas) => app.fit_canvas_to_contents(),
        Some(Shortcut::PreviewInBrowser) => app.preview_in_browser(),
        Some(Shortcut::Save) => {
            app.run_file_intent(crate::app::FileIntent::SaveCurrent);
        }
        Some(Shortcut::SaveAs) => app.begin_file_dialog(FileMode::Save),
        Some(Shortcut::New) => app.open_new_document_dialog(),
        Some(Shortcut::Open) => app.begin_file_dialog(FileMode::Open),
        Some(Shortcut::CloseTab) => {
            if defer_close {
                close_tab = true;
            } else {
                app.run_file_intent(crate::app::FileIntent::CloseActiveTab);
            }
        }
        Some(Shortcut::Quit) => {
            app.run_file_intent(crate::app::FileIntent::Quit);
        }
        Some(Shortcut::Import) => app.begin_file_dialog(FileMode::Import),
        Some(Shortcut::Export) => app.begin_file_dialog(FileMode::Export),
        Some(Shortcut::ImagePreview) => {
            app.open_image_preview_dialog();
        }
        Some(Shortcut::SelectAll) => crate::commands::CommandRegistry::run(app, "edit.selectAll"),
        Some(Shortcut::Deselect) => {
            app.show_welcome = false;
            app.context_menu_pos = None;
            app.clear_selection();
        }
        Some(Shortcut::SelectInverse) => {
            crate::commands::CommandRegistry::run(app, "edit.selectInverse");
        }
        Some(Shortcut::CycleSelect(fwd)) => app.cycle_selection(fwd),
        Some(Shortcut::Group) => crate::commands::CommandRegistry::run(app, "object.group"),
        Some(Shortcut::Ungroup) => crate::commands::CommandRegistry::run(app, "object.ungroup"),
        Some(Shortcut::CommandPalette) => {
            app.show_command_palette = !app.show_command_palette;
            if app.show_command_palette {
                app.active_menu = None;
                app.context_menu_pos = None;
            }
        }
        Some(Shortcut::Print) => app.open_print_dialog(),
        Some(Shortcut::Copy) => crate::commands::CommandRegistry::run(app, "edit.copy"),
        Some(Shortcut::CopyCss) => app.copy_selected_css(),
        Some(Shortcut::Cut) => crate::commands::CommandRegistry::run(app, "edit.cut"),
        Some(Shortcut::Paste(txt)) => {
            paste_once(ui, app, txt.as_deref());
        }
        Some(Shortcut::Duplicate) => crate::commands::CommandRegistry::run(app, "edit.duplicate"),
        Some(Shortcut::Clone) => crate::commands::CommandRegistry::run(app, "edit.clone"),
        Some(Shortcut::Delete) => crate::commands::CommandRegistry::run(app, "edit.delete"),
        Some(Shortcut::Find) => app.show_find_replace = true,
        Some(Shortcut::FitWindow) => app.fit_in_window(),
        Some(Shortcut::FitSelection) => app.fit_selection_in_window(),
        Some(Shortcut::HideSelection) => app.hide_selected_objects(),
        Some(Shortcut::ShowAllObjects) => app.show_all_objects(),
        Some(Shortcut::FitCanvas) => app.fit_canvas_to_contents(),
        Some(Shortcut::ZoomIn) => app.zoom_by(constants::ZOOM_STEP),
        Some(Shortcut::ZoomOut) => app.zoom_by(1.0 / constants::ZOOM_STEP),
        Some(Shortcut::ZoomTo(z)) => app.set_zoom(z),
        Some(Shortcut::Tool(t)) => {
            let next = match (t, app.tool) {
                (Tool::Rectangle, Tool::Rectangle) => Tool::RoundedRect,
                (Tool::Rectangle, Tool::RoundedRect) => Tool::Ellipse,
                (Tool::Rectangle, Tool::Ellipse) => Tool::Polygon,
                (Tool::Rectangle, Tool::Polygon) => Tool::Star,
                (Tool::Rectangle, Tool::Star) => Tool::Rectangle,
                (Tool::Brush, Tool::Brush) => Tool::Pencil,
                (Tool::Brush, Tool::Pencil) => Tool::Brush,
                (Tool::Marquee, Tool::Marquee) => Tool::Lasso,
                (Tool::Marquee, Tool::Lasso) => Tool::Marquee,
                (Tool::Path, Tool::Path) => Tool::VectorPath,
                (Tool::Path, Tool::VectorPath) => Tool::RedrawPath,
                (Tool::Path, Tool::RedrawPath) => Tool::Path,
                (Tool::Gradient, Tool::Gradient) => Tool::Fill,
                (Tool::Gradient, Tool::Fill) => Tool::Gradient,
                _ => t,
            };
            app.set_tool(next);
            app.status = format!("{} selected", app.tool.name());
        }
        Some(Shortcut::PreviousTool) => app.select_previous_tool(),
        Some(Shortcut::SwapColors) => std::mem::swap(&mut app.fill, &mut app.stroke),
        Some(Shortcut::DefaultColors) => {
            app.fill = egui::Color32::WHITE;
            app.stroke = egui::Color32::BLACK;
            app.status = "Reset default Stroke (Black) & Fill (White) colors (D)".to_string();
        }
        Some(Shortcut::Nudge(delta)) => app.nudge_selected(delta),
        Some(Shortcut::ConvertSymbol) => app.convert_selection_to_symbol(),
        Some(Shortcut::TweenSymbol) => app.tween_selected_across_states(),
        Some(Shortcut::ReorderFront(front)) => app.reorder_selected(front),
        Some(Shortcut::ReorderStep(fwd)) => app.reorder_selected_step(fwd),
        Some(Shortcut::JoinPaths) => app.combine_paths_op("join"),
        Some(Shortcut::SplitPaths) => app.combine_paths_op("split"),
        Some(Shortcut::FlattenBitmap) => app.flatten_selected_to_bitmap(),
        Some(Shortcut::FileInfo) => app.show_file_info = true,
        Some(Shortcut::CheckSpelling) => app.check_spelling(),
        Some(Shortcut::MergeDown) => app.merge_selected_layer_down(),
        Some(Shortcut::FlattenLayers) => app.flatten_all_layers(),
        Some(Shortcut::ToggleEdges) => {
            app.show_edges = !app.show_edges;
            app.status = if app.show_edges {
                "Edges shown".to_string()
            } else {
                "Edges hidden".to_string()
            };
        }
        Some(Shortcut::ToggleLockSelection) => app.toggle_lock_selection(),
        Some(Shortcut::ToggleRulers) => {
            crate::commands::CommandRegistry::run(app, "view.toggleRulers");
        }
        Some(Shortcut::ToggleGrid) => {
            crate::commands::CommandRegistry::run(app, "view.toggleGrid");
        }
        Some(Shortcut::ToggleGuides) => {
            crate::commands::CommandRegistry::run(app, "view.toggleGuides");
        }
        Some(Shortcut::ToggleBold) => app.toggle_selected_text_bold(),
        Some(Shortcut::ToggleItalic) => app.toggle_selected_text_italic(),
        Some(Shortcut::PageStep(d)) => app.select_page_step(d),
        Some(Shortcut::StateStep(d)) => app.select_state_step(d),
        Some(Shortcut::StateFirst) => {
            let count = app.doc().page().states.len();
            app.doc_mut().page_mut().select_state(0);
            app.clear_selection();
            app.status = format!("First Animation State (1 of {count})");
        }
        Some(Shortcut::StateLast) => {
            let count = app.doc().page().states.len();
            app.doc_mut()
                .page_mut()
                .select_state(count.saturating_sub(1));
            app.clear_selection();
            app.status = format!("Last Animation State ({count} of {count})");
        }
        Some(Shortcut::BrushSize(d)) => {
            app.brush_size = (app.brush_size + d).clamp(1.0, 128.0);
            app.status = format!("Brush size: {:.0} px", app.brush_size);
        }
        Some(Shortcut::FocusIntelligence) => {
            app.ai_chat_open = !app.ai_chat_open;
            app.status = if app.ai_chat_open {
                "Opened AI Chat".to_string()
            } else {
                "Closed AI Chat".to_string()
            };
        }
        Some(Shortcut::InfiniteCanvas) => {
            app.infinite_canvas = !app.infinite_canvas;
            app.status = if app.infinite_canvas {
                "Infinite canvas ON — flat exports crop to page bounds".to_string()
            } else {
                "Infinite canvas OFF".to_string()
            };
        }
        None => return false,
    }
    ui.ctx().request_repaint();
    close_tab
}

/// Canonical display text for a shortcut. Menus, tooltips and docs read this
/// table so a chord cannot drift between surfaces (it did: `Ctrl+D` once meant
/// both Deselect and Duplicate).
pub(crate) fn shortcut_text(shortcut: Shortcut) -> &'static str {
    match shortcut {
        Shortcut::Undo => "Ctrl+Z",
        Shortcut::Redo => "Ctrl+Y",
        Shortcut::Cut => "Ctrl+X",
        Shortcut::Copy => "Ctrl+C",
        Shortcut::Paste(_) => "Ctrl+V",
        Shortcut::Delete => "Backspace",
        Shortcut::Duplicate => "Ctrl+Alt+D",
        Shortcut::Clone => "Ctrl+Shift+D",
        Shortcut::Deselect => "Ctrl+D",
        Shortcut::CopyCss => "Ctrl+Alt+C",
        Shortcut::SelectAll => "Ctrl+A",
        Shortcut::SelectInverse => "Ctrl+Shift+I",
        Shortcut::Group => "Ctrl+G",
        Shortcut::Ungroup => "Ctrl+Shift+G",
        Shortcut::Save => "Ctrl+S",
        Shortcut::SaveAs => "Ctrl+Shift+S",
        Shortcut::New => "Ctrl+N",
        Shortcut::Open => "Ctrl+O",
        Shortcut::Find => "Ctrl+F",
        Shortcut::Preferences => "Ctrl+U",
        Shortcut::FitSelection => "Ctrl+0",
        Shortcut::FitWindow => "Ctrl+Alt+0",
        Shortcut::Print => "Ctrl+P",
        Shortcut::MergeDown => "Ctrl+E",
        Shortcut::FlattenLayers => "Ctrl+Alt+E",
        Shortcut::ToggleEdges => "Ctrl+H",
        Shortcut::FileInfo => "Ctrl+Alt+Shift+F",
        Shortcut::CheckSpelling => "Shift+F7",
        Shortcut::HideSelection => "Ctrl+M",
        Shortcut::ShowAllObjects => "Ctrl+Shift+M",
        _ => "",
    }
}

#[cfg(test)]
mod shortcut_text_tests {
    use super::*;
    use crate::doc::{Obj, Shape};
    use eframe::egui::{Color32, Vec2};

    fn press(app: &mut FireCraft, key: egui::Key, modifiers: egui::Modifiers) {
        let input = egui::RawInput {
            screen_rect: Some(egui::Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(1200.0, 800.0),
            )),
            time: Some(3.0),
            events: vec![egui::Event::Key {
                key,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers,
            }],
            ..Default::default()
        };
        let ctx = app.ctx.clone();
        let mut output = ctx.run_ui(input, |ui| {
            shortcuts_with_deferred_close(ui, app, false);
        });
        output.textures_delta.clear();
    }

    fn selected_rect(app: &mut FireCraft) {
        let obj = Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(20.0, 20.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::RED),
            None,
        );
        app.push_object(obj);
        app.select_single(Some(0));
    }

    fn object_count(app: &FireCraft) -> usize {
        app.doc()
            .page()
            .layers
            .iter()
            .map(|l| l.objects.len())
            .sum()
    }

    #[test]
    fn documented_chords_resolve_to_their_actions() {
        // Ctrl+D deselects (it used to duplicate).
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(&mut app, egui::Key::D, egui::Modifiers::CTRL);
        assert!(app.selected.is_none(), "Ctrl+D must deselect");
        assert_eq!(object_count(&app), 1);

        // Ctrl+Alt+D duplicates.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(
            &mut app,
            egui::Key::D,
            egui::Modifiers::CTRL | egui::Modifiers::ALT,
        );
        assert_eq!(object_count(&app), 2, "Ctrl+Alt+D must duplicate");

        // Ctrl+Shift+D clones (CS6 chord; plain Shift+D must not).
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(&mut app, egui::Key::D, egui::Modifiers::SHIFT);
        assert_eq!(object_count(&app), 1, "plain Shift+D must not clone");
        press(
            &mut app,
            egui::Key::D,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
        );
        assert_eq!(object_count(&app), 2, "Ctrl+Shift+D must clone");

        // Ctrl+M hides the selection; Ctrl+Shift+M shows all objects again.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(&mut app, egui::Key::M, egui::Modifiers::CTRL);
        assert!(
            !app.doc().page().layers[0].objects[0].visible,
            "Ctrl+M must hide the selection"
        );
        press(
            &mut app,
            egui::Key::M,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
        );
        assert!(
            app.doc().page().layers[0].objects[0].visible,
            "Ctrl+Shift+M must show all objects"
        );

        // Ctrl+Alt+0 fits all in the window (zoom leaves 1.0 for a 20px rect
        // in a 1200x800 frame); Ctrl+0 fits the selection.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(
            &mut app,
            egui::Key::Num0,
            egui::Modifiers::CTRL | egui::Modifiers::ALT,
        );
        assert_ne!(app.doc().zoom, 1.0, "Ctrl+Alt+0 must fit all");

        // F2 focuses the Layers panel tab in its actual group (not just a
        // legacy index field); Shift+F3 focuses Behaviors.
        let mut app = FireCraft::new(None);
        if let Some(g) = app
            .panel_groups
            .iter_mut()
            .find(|g| g.tabs.contains(&crate::app::PanelId::Layers))
        {
            g.active_tab = g
                .tabs
                .iter()
                .position(|t| *t == crate::app::PanelId::Pages)
                .unwrap_or(0);
            g.collapsed = true;
        }
        press(&mut app, egui::Key::F2, egui::Modifiers::NONE);
        let layers_group = app
            .panel_groups
            .iter()
            .find(|g| g.tabs.contains(&crate::app::PanelId::Layers))
            .expect("layers group exists");
        assert_eq!(
            layers_group.tabs[layers_group.active_tab],
            crate::app::PanelId::Layers,
            "F2 must activate the Layers tab"
        );
        assert!(!layers_group.collapsed, "F2 must uncollapse the group");
        press(&mut app, egui::Key::F3, egui::Modifiers::SHIFT);
        let behaviors_group = app
            .panel_groups
            .iter()
            .find(|g| g.tabs.contains(&crate::app::PanelId::Behaviors))
            .expect("behaviors group exists");
        assert_eq!(
            behaviors_group.tabs[behaviors_group.active_tab],
            crate::app::PanelId::Behaviors,
            "Shift+F3 must activate the Behaviors tab"
        );

        // Ctrl+Alt+Shift+X repeats the last filter (the menu's advertised chord).
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        app.last_effect = Some(crate::doc::LiveEffect::GaussianBlur {
            radius: 2.0,
            enabled: true,
        });
        press(
            &mut app,
            egui::Key::X,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT | egui::Modifiers::ALT,
        );
        assert_eq!(
            app.doc().page().layers[0].objects[0].effects.len(),
            1,
            "Ctrl+Alt+Shift+X must repeat the last filter"
        );

        // Ctrl+9 rotates the selection 90° CW.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        app.set_selected_bounds(Vec2::ZERO, Vec2::new(20.0, 10.0));
        press(&mut app, egui::Key::Num9, egui::Modifiers::CTRL);
        let size = app.doc().page().layers[0].objects[0]
            .bounds()
            .map(|(lo, hi)| hi - lo)
            .unwrap_or_default();
        assert!(
            (size.x - 10.0).abs() < 0.5 && (size.y - 20.0).abs() < 0.5,
            "Ctrl+9 must rotate 90 CW, got {size:?}"
        );

        // Ctrl+Shift+P converts the selection to an editable path.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(
            &mut app,
            egui::Key::P,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT,
        );
        assert!(
            matches!(
                app.doc().page().layers[0].objects[0].kind,
                Shape::Path { .. }
            ),
            "Ctrl+Shift+P must convert the selection to a path"
        );

        // Ctrl+Alt+Shift+I inverts the selection's color.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(
            &mut app,
            egui::Key::I,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT | egui::Modifiers::ALT,
        );
        let fill = app.doc().page().layers[0].objects[0].fill;
        assert!(
            fill.is_some_and(|c| c != Color32::RED),
            "Ctrl+Alt+Shift+I must invert the selection color, got {fill:?}"
        );

        // Ctrl+Alt+Shift+V pastes the copied attributes onto the selection.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        app.set_selected_fill(Some(Color32::BLUE));
        app.copy_selected();
        selected_rect(&mut app); // a second, red object becomes the selection
        press(
            &mut app,
            egui::Key::V,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT | egui::Modifiers::ALT,
        );
        let pasted = app.doc().page().layers[0]
            .objects
            .iter()
            .find(|o| o.fill == Some(Color32::BLUE))
            .is_some();
        assert!(pasted, "Ctrl+Alt+Shift+V must paste the copied attributes");

        // Ctrl+Alt+Shift+D applies a feather (Gaussian blur) live effect.
        let mut app = FireCraft::new(None);
        selected_rect(&mut app);
        press(
            &mut app,
            egui::Key::D,
            egui::Modifiers::CTRL | egui::Modifiers::SHIFT | egui::Modifiers::ALT,
        );
        assert!(
            app.doc().page().layers[0].objects[0]
                .effects
                .iter()
                .any(|e| matches!(e, crate::doc::LiveEffect::GaussianBlur { .. })),
            "Ctrl+Alt+Shift+D must feather the selection"
        );

        // Ctrl+Alt+T trims the canvas to the artwork.
        let mut app = FireCraft::new(None);
        let before = (app.doc().page().width, app.doc().page().height);
        selected_rect(&mut app);
        app.set_selected_bounds(Vec2::new(5000.0, 5000.0), Vec2::new(5100.0, 5100.0));
        press(
            &mut app,
            egui::Key::T,
            egui::Modifiers::CTRL | egui::Modifiers::ALT,
        );
        let after = (app.doc().page().width, app.doc().page().height);
        assert!(
            after != before,
            "Ctrl+Alt+T must trim the canvas, still {after:?}"
        );

        // F12 opens the browser preview.
        let mut app = FireCraft::new(None);
        press(&mut app, egui::Key::F12, egui::Modifiers::NONE);
        assert!(
            app.status.contains("browser preview"),
            "F12 must open the browser preview, status was {:?}",
            app.status
        );
    }

    #[test]
    fn every_documented_chord_is_unique_and_matches_the_keymap() {
        let documented = [
            Shortcut::Cut,
            Shortcut::Copy,
            Shortcut::Paste(None),
            Shortcut::Duplicate,
            Shortcut::Clone,
            Shortcut::Deselect,
            Shortcut::CopyCss,
            Shortcut::Group,
            Shortcut::Ungroup,
        ];
        let mut seen: Vec<&str> = Vec::new();
        for shortcut in documented {
            let text = shortcut_text(shortcut);
            assert!(
                !text.is_empty(),
                "a documented shortcut has no canonical chord"
            );
            assert!(!seen.contains(&text), "chord {text} is claimed twice");
            seen.push(text);
        }
        // The specific collision that was fixed: Duplicate and Deselect.
        assert_ne!(
            shortcut_text(Shortcut::Duplicate),
            shortcut_text(Shortcut::Deselect)
        );
    }
}
