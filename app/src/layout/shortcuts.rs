use super::*;
use crate::app::Tool;
use crate::commands;
use eframe::egui::Key;

enum Shortcut {
    OpenMenu(usize),
    ToggleFullScreenCanvas,
    ToggleWindowFullscreen,
    ToggleRightDock,
    ToggleToolsDock,
    TogglePropertiesDock,
    FocusRightPanel(usize, usize),
    HelpDialog,
    Preferences,
    Undo,
    Redo,
    RepeatLastAction,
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
    Copy,
    CopyCss,
    Cut,
    Paste(Option<String>),
    Duplicate,
    Clone,
    Delete,
    Find,
    FitWindow,
    FitCanvas,
    FitSelection,
    TrimCanvas,
    RotateCw90,
    RotateCcw90,
    FeatherEdge,
    InvertColors,
    ToggleSnapToGrid,
    PasteAttributes,
    PreviewInBrowser,
    CheckSpelling,
    ConvertToPath,
    InsertButton,
    InsertSymbol,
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

pub(super) fn shortcuts_with_deferred_close(
    ui: &mut Ui,
    app: &mut FireCraft,
    defer_close: bool,
) -> bool {
    // Check the pen state first: `consume_key` removes the event, so consuming it here and then
    // testing `pen_nodes` would swallow Escape whenever no pen path is being drawn.
    if !app.pen_nodes.is_empty()
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
    {
        app.finish_pen_path(false);
        ui.ctx().request_repaint();
        return false;
    }
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        if let Some(fid) = ui.ctx().memory(|m| m.focused()) {
            ui.ctx().memory_mut(|m| m.surrender_focus(fid));
        }
        let closed_popup =
            app.active_menu.is_some() || app.context_menu_pos.is_some() || app.has_open_modal();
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
        app.show_custom_theme_dialog = false;
        app.show_ai_settings = false;
        app.ai_chat_open = false;
        app.show_commands_dialog = false;
        app.show_mcp_dialog = false;
        app.show_about_dialog = false;
        app.show_update_dialog = false;
        app.show_quit_confirm = false;
        app.pending_close_tab = None;
        app.pending_close_after_save = None;
        app.pending_close_tabs.clear();
        app.pending_quit_after_save = false;
        app.file_dialog.visible = false;
        app.show_welcome = false;
        if !closed_popup {
            // Cancel any in-progress creation/drag/text edit, then return to the Pointer tool.
            // Selection is preserved so users can immediately continue editing.
            app.drag = None;
            app.inline_text_edit_obj = None;
            app.alt_hand_pan = false;
            if app.tool != Tool::Select {
                app.status = "Pointer tool (Esc)".to_string();
            }
            app.set_tool(Tool::Select);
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
            app.paste_with_text(paste_text.as_deref());
            ui.ctx().request_repaint();
        }
        return false;
    }
    let menu_open = app.active_menu.is_some();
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

                    // When a top-level menu is open, arrow keys, Enter, Space, and Escape belong to menu navigation
                    if menu_open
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
                        (Key::F2, false, false, false) => Some(Shortcut::FocusRightPanel(1, 2)), // Layers
                        (Key::F2, false, true, false) => Some(Shortcut::FocusRightPanel(1, 1)), // States
                        (Key::F5, false, false, false) => Some(Shortcut::FocusRightPanel(1, 0)), // Pages
                        (Key::F6, false, false, false) => Some(Shortcut::FocusRightPanel(0, 0)), // Optimize
                        (Key::F7, false, false, false) => Some(Shortcut::FocusRightPanel(3, 3)), // Library
                        (Key::F7, false, true, false) => Some(Shortcut::CheckSpelling),
                        (Key::F7, true, false, false) => Some(Shortcut::FocusRightPanel(3, 4)), // CSS
                        (Key::F9, true, false, false) => Some(Shortcut::FocusRightPanel(2, 2)), // Swatches
                        (Key::F9, false, true, false) => Some(Shortcut::FocusRightPanel(2, 1)), // Color Mixer
                        (Key::F10, false, true, false) => Some(Shortcut::FocusRightPanel(0, 1)), // History
                        (Key::F11, true, false, false) => Some(Shortcut::FocusRightPanel(2, 0)), // Styles
                        (Key::F12, false, false, false) => Some(Shortcut::PreviewInBrowser),
                        (Key::F12, false, true, true) => Some(Shortcut::FocusRightPanel(2, 3)), // Info
                        (Key::F8, false, false, false) => Some(Shortcut::ConvertSymbol),
                        (Key::F8, false, true, true) => Some(Shortcut::TweenSymbol),
                        (Key::F8, true, false, false) => Some(Shortcut::InsertSymbol),
                        (Key::F8, true, true, false) => Some(Shortcut::InsertButton),

                        // File & Edit commands
                        (Key::Z, true, false, false) => Some(Shortcut::Undo),
                        (Key::Y, true, false, false) | (Key::Z, true, true, false) => {
                            Some(Shortcut::Redo)
                        }
                        (Key::Y, true, true, false) => Some(Shortcut::RepeatLastAction),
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
                        (Key::A, true, true, false) | (Key::Escape, false, false, false) => {
                            Some(Shortcut::Deselect)
                        }
                        (Key::I, true, true, false) => Some(Shortcut::SelectInverse),
                        (Key::G, true, false, false) => Some(Shortcut::Group),
                        (Key::G, true, true, false) => Some(Shortcut::Ungroup),
                        (Key::K, true, _, false) | (Key::P, true, false, false) => {
                            Some(Shortcut::CommandPalette)
                        }
                        (Key::P, true, true, false) => Some(Shortcut::ConvertToPath),
                        (Key::C, true, false, false) => Some(Shortcut::Copy),
                        (Key::C, true, true, false) | (Key::C, true, false, true) => {
                            Some(Shortcut::CopyCss)
                        }
                        (Key::X, true, false, false) => Some(Shortcut::Cut),
                        (Key::V, true, _, false) => Some(Shortcut::Paste(None)),
                        (Key::V, true, true, true) => Some(Shortcut::PasteAttributes),
                        (Key::D, true, false, true) => Some(Shortcut::Duplicate),
                        (Key::D, true, false, false) => Some(Shortcut::Deselect),
                        (Key::D, true, true, false) => Some(Shortcut::Clone),
                        (Key::D, true, true, true) => Some(Shortcut::FeatherEdge),
                        (Key::F, true, false, false) => Some(Shortcut::Find),
                        (Key::U, true, false, false) => Some(Shortcut::Preferences),
                        (Key::F, true, false, true) => Some(Shortcut::FitCanvas),
                        (Key::T, true, false, true) => Some(Shortcut::TrimCanvas),

                        // View & Magnification
                        (Key::Num0, true, false, true) => Some(Shortcut::FitSelection),
                        (Key::Num0, true, _, false) => Some(Shortcut::FitWindow),
                        (Key::Insert, false, false, false) => Some(Shortcut::FitWindow),
                        (Key::Num1, true, false, false) => Some(Shortcut::ZoomTo(1.0)),
                        (Key::Num2, true, false, false) => Some(Shortcut::ZoomTo(2.0)),
                        (Key::Num3, true, false, false) => Some(Shortcut::ZoomTo(3.0)),
                        (Key::Num4, true, false, false) => Some(Shortcut::ZoomTo(4.0)),
                        (Key::Num5, true, false, false) => Some(Shortcut::ZoomTo(0.5)),
                        (Key::Num6, true, false, false) => Some(Shortcut::ZoomTo(16.0)),
                        (Key::Num7, true, false, false) => Some(Shortcut::RotateCcw90),
                        (Key::Num8, true, false, false) => Some(Shortcut::ZoomTo(8.0)),
                        (Key::Num9, true, false, false) => Some(Shortcut::RotateCw90),
                        (Key::Plus | Key::Equals, true, _, false) => Some(Shortcut::ZoomIn),
                        (Key::Minus, true, _, false) => Some(Shortcut::ZoomOut),
                        (Key::R, true, false, true) => Some(Shortcut::ToggleRulers),
                        (Key::G, true, false, true) => Some(Shortcut::ToggleGrid),
                        (Key::G, true, true, true) => Some(Shortcut::ToggleSnapToGrid),
                        (Key::Semicolon, true, false, false) => Some(Shortcut::ToggleGuides),
                        (Key::I, true, false, true) => Some(Shortcut::FocusIntelligence),
                        (Key::I, true, true, true) => Some(Shortcut::InvertColors),
                        (Key::F, true, true, false) => Some(Shortcut::InfiniteCanvas),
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
                        (Key::E, true, false, false) | (Key::Z, true, true, true) => {
                            Some(Shortcut::FlattenBitmap)
                        }
                        (Key::L, true, false, true) => Some(Shortcut::ToggleLockSelection),
                        (Key::L, true, true, false) => Some(Shortcut::InfiniteCanvas),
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
                app.active_menu_item = 0;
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
        Some(Shortcut::FocusRightPanel(group, tab)) => {
            app.full_screen_canvas = false;
            app.show_right_dock = true;
            match group {
                0 => app.top_right_tab = tab,
                1 => app.layers_tab = tab,
                2 => app.middle_right_tab = tab,
                _ => app.library_tab = tab,
            }
        }
        Some(Shortcut::HelpDialog) => app.open_shortcuts_dialog(),
        Some(Shortcut::Preferences) => app.open_preferences_dialog(),
        Some(Shortcut::Undo) => commands::dispatch(app, "edit.undo"),
        Some(Shortcut::Redo) => commands::dispatch(app, "edit.redo"),
        Some(Shortcut::RepeatLastAction) => commands::dispatch(app, "commands.repeatLast"),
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
        Some(Shortcut::SelectAll) => commands::dispatch(app, "edit.selectAll"),
        Some(Shortcut::Deselect) => {
            app.show_welcome = false;
            app.context_menu_pos = None;
            commands::dispatch(app, "edit.deselect");
        }
        Some(Shortcut::SelectInverse) => commands::dispatch(app, "edit.selectInverse"),
        Some(Shortcut::CycleSelect(fwd)) => {
            commands::dispatch(
                app,
                if fwd {
                    "object.cycleNext"
                } else {
                    "object.cyclePrev"
                },
            );
        }
        Some(Shortcut::Group) => commands::dispatch(app, "object.group"),
        Some(Shortcut::Ungroup) => commands::dispatch(app, "object.ungroup"),
        Some(Shortcut::CommandPalette) => app.show_command_palette = !app.show_command_palette,
        Some(Shortcut::Copy) => commands::dispatch(app, "edit.copy"),
        Some(Shortcut::CopyCss) => commands::dispatch(app, "web.copyCss"),
        Some(Shortcut::Cut) => commands::dispatch(app, "edit.cut"),
        Some(Shortcut::Paste(txt)) => match txt.as_deref() {
            None => commands::dispatch(app, "edit.paste"),
            Some(t) => app.paste_with_text(Some(t)),
        },
        Some(Shortcut::PasteAttributes) => app.paste_attributes(),
        Some(Shortcut::Duplicate) => commands::dispatch(app, "edit.duplicate"),
        Some(Shortcut::Clone) => commands::dispatch(app, "edit.clone"),
        Some(Shortcut::Delete) => commands::dispatch(app, "edit.delete"),
        Some(Shortcut::Find) => app.show_find_replace = true,
        Some(Shortcut::CheckSpelling) => app.check_spelling(),
        Some(Shortcut::PreviewInBrowser) => commands::dispatch(app, "web.previewInBrowser"),
        Some(Shortcut::FitWindow) => commands::dispatch(app, "view.fitInWindow"),
        Some(Shortcut::FitCanvas) => commands::dispatch(app, "document.fitCanvas"),
        Some(Shortcut::FitSelection) => app.fit_selection_in_window(),
        Some(Shortcut::TrimCanvas) => commands::dispatch(app, "document.trimCanvas"),
        Some(Shortcut::RotateCw90) => commands::dispatch(app, "object.rotate90"),
        Some(Shortcut::RotateCcw90) => app.rotate_ccw_90(),
        Some(Shortcut::FeatherEdge) => app.feather_selection_edge(),
        Some(Shortcut::ZoomIn) => commands::dispatch(app, "view.zoomIn"),
        Some(Shortcut::ZoomOut) => commands::dispatch(app, "view.zoomOut"),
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
        Some(Shortcut::InvertColors) => commands::dispatch(app, "filter.invert"),
        Some(Shortcut::Nudge(delta)) => app.nudge_selected(delta),
        Some(Shortcut::ConvertSymbol) => commands::dispatch(app, "object.convertToSymbol"),
        Some(Shortcut::InsertSymbol) => {
            app.insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
            app.convert_selection_to_symbol();
        }
        Some(Shortcut::InsertButton) => app.insert_common_library_item("Primary Button"),
        Some(Shortcut::ConvertToPath) => commands::dispatch(app, "object.convertToPath"),
        Some(Shortcut::TweenSymbol) => commands::dispatch(app, "state.tween3x"),
        Some(Shortcut::ReorderFront(front)) => {
            commands::dispatch(
                app,
                if front {
                    "object.bringToFront"
                } else {
                    "object.sendToBack"
                },
            );
        }
        Some(Shortcut::ReorderStep(fwd)) => {
            commands::dispatch(
                app,
                if fwd {
                    "object.bringForward"
                } else {
                    "object.sendBackward"
                },
            );
        }
        Some(Shortcut::JoinPaths) => commands::dispatch(app, "path.join"),
        Some(Shortcut::SplitPaths) => commands::dispatch(app, "path.split"),
        Some(Shortcut::FlattenBitmap) => commands::dispatch(app, "object.flattenToBitmap"),
        Some(Shortcut::ToggleLockSelection) => commands::dispatch(app, "object.toggleLock"),
        Some(Shortcut::ToggleRulers) => commands::dispatch(app, "view.toggleRulers"),
        Some(Shortcut::ToggleGrid) => commands::dispatch(app, "view.toggleGrid"),
        Some(Shortcut::ToggleSnapToGrid) => commands::dispatch(app, "view.toggleSnapGrid"),
        Some(Shortcut::ToggleGuides) => commands::dispatch(app, "view.toggleGuides"),
        Some(Shortcut::ToggleBold) => app.toggle_selected_text_bold(),
        Some(Shortcut::ToggleItalic) => app.toggle_selected_text_italic(),
        Some(Shortcut::PageStep(d)) => app.select_page_step(d),
        Some(Shortcut::StateStep(d)) => {
            commands::dispatch(app, if d < 0 { "state.prev" } else { "state.next" });
        }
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
