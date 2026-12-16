use super::*;
use crate::app::Tool;
use eframe::egui::Key;

#[derive(Clone, PartialEq, Debug)]
pub enum Shortcut {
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

/// A key combination with its modifier state.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct KeyCombo {
    pub key: Key,
    pub ctrl: bool,
    pub shift: bool,
    pub alt: bool,
}

impl KeyCombo {
    pub const fn new(key: Key, ctrl: bool, shift: bool, alt: bool) -> Self {
        Self {
            key,
            ctrl,
            shift,
            alt,
        }
    }

    /// Human and settings form, e.g. `Ctrl+Shift+U`.
    pub fn label(self) -> String {
        let mut label = String::new();
        if self.ctrl {
            label.push_str("Ctrl+");
        }
        if self.shift {
            label.push_str("Shift+");
        }
        if self.alt {
            label.push_str("Alt+");
        }
        label.push_str(&format!("{:?}", self.key));
        label
    }

    /// Parse [`Self::label`]; unknown keys or modifiers give `None`.
    pub fn parse(text: &str) -> Option<Self> {
        let mut combo = Self::new(Key::Space, false, false, false);
        let mut parts = text.split('+');
        let key = parts.next_back()?;
        combo.key = Key::ALL.iter().copied().find(|k| format!("{k:?}") == key)?;
        for part in parts {
            match part {
                "Ctrl" => combo.ctrl = true,
                "Shift" => combo.shift = true,
                "Alt" => combo.alt = true,
                _ => return None,
            }
        }
        Some(combo)
    }
}

/// Per-verb shortcut rebinding: a combo either triggers a verb or is
/// swallowed because the verb moved to another combo.
#[derive(Clone, Debug, Default)]
pub struct ShortcutOverrides {
    entries: Vec<(KeyCombo, Option<Shortcut>)>,
    /// A verb waiting for its next key combination.
    pub awaiting: Option<(Shortcut, KeyCombo)>,
}

/// The verbs the shortcut editor exposes, with a stable name and the
/// combo the default table binds them to.
pub fn rebindable_shortcuts() -> Vec<(&'static str, Shortcut, KeyCombo)> {
    vec![
        (
            "Undo",
            Shortcut::Undo,
            KeyCombo::new(Key::Z, true, false, false),
        ),
        (
            "Redo",
            Shortcut::Redo,
            KeyCombo::new(Key::Y, true, false, false),
        ),
        (
            "Deselect",
            Shortcut::Deselect,
            KeyCombo::new(Key::D, true, false, false),
        ),
        (
            "Duplicate",
            Shortcut::Duplicate,
            KeyCombo::new(Key::D, true, false, true),
        ),
        (
            "Group",
            Shortcut::Group,
            KeyCombo::new(Key::G, true, false, false),
        ),
        (
            "Ungroup",
            Shortcut::Ungroup,
            KeyCombo::new(Key::G, true, true, false),
        ),
        (
            "Select All",
            Shortcut::SelectAll,
            KeyCombo::new(Key::A, true, false, false),
        ),
        (
            "Select Inverse",
            Shortcut::SelectInverse,
            KeyCombo::new(Key::I, true, true, false),
        ),
        (
            "Clone",
            Shortcut::Clone,
            KeyCombo::new(Key::D, true, true, false),
        ),
        (
            "Copy",
            Shortcut::Copy,
            KeyCombo::new(Key::C, true, false, false),
        ),
        (
            "Cut",
            Shortcut::Cut,
            KeyCombo::new(Key::X, true, false, false),
        ),
        (
            "Save",
            Shortcut::Save,
            KeyCombo::new(Key::S, true, false, false),
        ),
        (
            "Join",
            Shortcut::JoinPaths,
            KeyCombo::new(Key::J, true, false, false),
        ),
        (
            "Split",
            Shortcut::SplitPaths,
            KeyCombo::new(Key::J, true, true, false),
        ),
        (
            "Convert to Path",
            Shortcut::ConvertToPath,
            KeyCombo::new(Key::P, true, true, false),
        ),
    ]
}

impl ShortcutOverrides {
    /// What `combo` does: `Some(Some(verb))` triggers it, `Some(None)`
    /// is swallowed, `None` leaves the default table in charge.
    pub fn claim(&self, combo: KeyCombo) -> Option<Option<Shortcut>> {
        self.entries
            .iter()
            .find(|(c, _)| *c == combo)
            .map(|(_, verb)| verb.clone())
    }

    /// Move `verb` from `old` to `new`; the old combo stops firing it.
    pub fn rebind(&mut self, verb: Shortcut, old: KeyCombo, new: KeyCombo) {
        self.entries
            .retain(|(c, v)| *c != old && *c != new && v.as_ref() != Some(&verb));
        self.entries.push((old, None));
        self.entries.push((new, Some(verb)));
    }

    /// `(verb debug name, combo label)` pairs for the settings file.
    pub fn export(&self) -> Vec<(String, String)> {
        self.entries
            .iter()
            .filter_map(|(combo, verb)| {
                let verb = verb.as_ref()?;
                Some((format!("{verb:?}"), combo.label()))
            })
            .collect()
    }

    /// Reapply saved pairs; unknown verbs or combos are ignored.
    pub fn import(&mut self, saved: &[(String, String)]) {
        for (verb_name, combo_label) in saved {
            let Some((_, verb, default)) = rebindable_shortcuts()
                .into_iter()
                .find(|(_, verb, _)| format!("{verb:?}") == *verb_name)
            else {
                continue;
            };
            let Some(combo) = KeyCombo::parse(combo_label) else {
                continue;
            };
            self.rebind(verb, default, combo);
        }
    }

    /// The combo `verb` is currently bound to, if it was rebound.
    pub fn combo_for(&self, verb: &Shortcut) -> Option<KeyCombo> {
        self.entries
            .iter()
            .find(|(_, v)| v.as_ref() == Some(verb))
            .map(|(c, _)| *c)
    }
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
    if !app.tool_options.pen_nodes.is_empty()
        && ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape))
    {
        app.finish_pen_path(false);
        ui.ctx().request_repaint();
        return false;
    }
    if ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Escape)) {
        if let Some(fid) = ui.ctx().memory(egui::Memory::focused) {
            ui.ctx().memory_mut(|m| m.surrender_focus(fid));
        }
        let closed_popup = app.dialogs.active_menu.is_some()
            || app.interaction.context_menu_pos.is_some()
            || app.has_open_modal();
        app.dialogs.active_menu = None;
        app.interaction.context_menu_pos = None;
        app.dialogs.show_command_palette = false;
        app.dialogs.show_find_replace = false;
        app.dialogs.show_new_dialog = false;
        app.dialogs.show_canvas_size_dialog = false;
        app.dialogs.show_image_size_dialog = false;
        app.dialogs.show_preferences_dialog = false;
        app.dialogs.show_image_preview_dialog = false;
        app.dialogs.show_shortcuts_dialog = false;
        app.dialogs.show_html_setup_dialog = false;
        app.dialogs.show_page_setup_dialog = false;
        app.dialogs.show_custom_theme_dialog = false;
        app.services.show_ai_settings = false;
        app.services.ai_chat_open = false;
        app.dialogs.show_commands_dialog = false;
        app.dialogs.show_mcp_dialog = false;
        app.dialogs.show_about_dialog = false;
        app.dialogs.show_update_dialog = false;
        app.tabs.show_quit_confirm = false;
        app.tabs.pending_close_tab = None;
        app.tabs.pending_close_after_save = None;
        app.tabs.pending_close_tabs.clear();
        app.tabs.pending_quit_after_save = false;
        app.file_dialog.show = false;
        app.dialogs.show_welcome = false;
        if !closed_popup {
            // Cancel any in-progress creation/drag/text edit, then return to the Pointer tool.
            // Selection is preserved so users can immediately continue editing.
            app.interaction.drag = None;
            app.inline_edit.text_edit_obj = None;
            app.canvas.alt_hand_pan = false;
            if app.tools.current != Tool::Select {
                app.status = "Pointer tool (Esc)".to_string();
            }
            app.set_tool(Tool::Select);
        }
        ui.ctx().request_repaint();
        return false;
    }
    // A pending rebind captures the next key combination even while the
    // shortcuts dialog (a modal) is open.
    if let Some((verb, old)) = app.dialogs.shortcut_overrides.awaiting.clone() {
        let pressed = ui.input(|i| {
            i.events.iter().find_map(|event| match event {
                egui::Event::Key {
                    key,
                    pressed: true,
                    modifiers,
                    ..
                } => Some((*key, modifiers.ctrl, modifiers.shift, modifiers.alt)),
                _ => None,
            })
        });
        if let Some((key, ctrl, shift, alt)) = pressed {
            if key == Key::Escape {
                app.dialogs.shortcut_overrides.awaiting = None;
            } else {
                app.dialogs.shortcut_overrides.rebind(
                    verb,
                    old,
                    KeyCombo::new(key, ctrl, shift, alt),
                );
                app.dialogs.shortcut_overrides.awaiting = None;
            }
            ui.ctx().request_repaint();
            return false;
        }
    }
    if app.has_open_modal() {
        return false;
    }
    // `egui_wants_keyboard_input` is true for *any* focused widget, including a clicked tab or
    // toolbar button. Only a text edit should block single-key tool shortcuts; otherwise the
    // first tab click silently disables the keyboard for the rest of the session.
    if !ui.ctx().text_edit_focused() {
        if !app.tool_options.pen_nodes.is_empty()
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
            app.workspace.show_right_dock = !app.workspace.show_right_dock;
            ui.ctx().request_repaint();
            return false;
        }
        let tab_toggled = ui.input_mut(|i| i.consume_key(egui::Modifiers::NONE, Key::Tab));
        if tab_toggled {
            if let Some(fid) = ui.ctx().memory(egui::Memory::focused) {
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
        let canvas_paste_requested = app.inline_edit.text_edit_obj.is_none()
            && app.interaction.cursor_doc_pos.is_some()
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
    let menu_open = app.dialogs.active_menu.is_some();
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
                    match app
                        .dialogs
                        .shortcut_overrides
                        .claim(KeyCombo::new(*key, ctrl, shift, alt))
                    {
                        Some(Some(verb)) => {
                            action = Some(verb);
                            break;
                        }
                        Some(None) => break,
                        None => {}
                    }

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
                        (Key::Tab | Key::F4, false, false, false) => {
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
            if app.dialogs.active_menu == Some(idx) {
                app.dialogs.active_menu = None;
            } else {
                app.dialogs.active_menu = Some(idx);
                app.dialogs.active_menu_item = 0;
            }
        }
        Some(Shortcut::ToggleFullScreenCanvas) => app.toggle_full_screen_canvas(),
        Some(Shortcut::ToggleWindowFullscreen) => app.toggle_window_fullscreen(),
        Some(Shortcut::ToggleRightDock) => {
            app.workspace.show_right_dock = !app.workspace.show_right_dock;
            app.workspace.full_screen_canvas = false;
        }
        Some(Shortcut::ToggleToolsDock) => {
            app.workspace.show_tools_dock = !app.workspace.show_tools_dock;
        }
        Some(Shortcut::TogglePropertiesDock) => {
            app.workspace.show_bottom_inspector = !app.workspace.show_bottom_inspector;
        }
        Some(Shortcut::FocusRightPanel(group, tab)) => {
            app.workspace.full_screen_canvas = false;
            app.workspace.show_right_dock = true;
            match group {
                0 => app.workspace.top_right_tab = tab,
                1 => app.workspace.layers_tab = tab,
                2 => app.workspace.middle_right_tab = tab,
                _ => app.workspace.library_tab = tab,
            }
        }
        Some(Shortcut::HelpDialog) => app.open_shortcuts_dialog(),
        Some(Shortcut::Preferences) => app.open_preferences_dialog(),
        Some(Shortcut::Undo) => crate::commands::CommandRegistry::run(app, "edit.undo"),
        Some(Shortcut::Redo) => crate::commands::CommandRegistry::run(app, "edit.redo"),
        Some(Shortcut::RepeatLastAction) => app.replay_last_action(),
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
            app.dialogs.show_welcome = false;
            app.interaction.context_menu_pos = None;
            app.clear_selection();
        }
        Some(Shortcut::SelectInverse) => {
            crate::commands::CommandRegistry::run(app, "edit.selectInverse");
        }
        Some(Shortcut::CycleSelect(fwd)) => app.cycle_selection(fwd),
        Some(Shortcut::Group) => crate::commands::CommandRegistry::run(app, "object.group"),
        Some(Shortcut::Ungroup) => crate::commands::CommandRegistry::run(app, "object.ungroup"),
        Some(Shortcut::CommandPalette) => {
            app.dialogs.show_command_palette = !app.dialogs.show_command_palette;
        }
        Some(Shortcut::Copy) => crate::commands::CommandRegistry::run(app, "edit.copy"),
        Some(Shortcut::CopyCss) => app.copy_selected_css(),
        Some(Shortcut::Cut) => crate::commands::CommandRegistry::run(app, "edit.cut"),
        Some(Shortcut::Paste(txt)) => app.paste_with_text(txt.as_deref()),
        Some(Shortcut::PasteAttributes) => app.paste_attributes(),
        Some(Shortcut::Duplicate) => crate::commands::CommandRegistry::run(app, "edit.duplicate"),
        Some(Shortcut::Clone) => crate::commands::CommandRegistry::run(app, "edit.clone"),
        Some(Shortcut::Delete) => crate::commands::CommandRegistry::run(app, "edit.delete"),
        Some(Shortcut::Find) => app.dialogs.show_find_replace = true,
        Some(Shortcut::CheckSpelling) => app.check_spelling(),
        Some(Shortcut::PreviewInBrowser) => app.preview_in_browser(),
        Some(Shortcut::FitWindow) => app.fit_in_window(),
        Some(Shortcut::FitCanvas) => app.fit_canvas_to_contents(),
        Some(Shortcut::FitSelection) => app.fit_selection_in_window(),
        Some(Shortcut::TrimCanvas) => app.trim_canvas_to_contents(),
        Some(Shortcut::RotateCw90) => app.rotate_canvas_90(),
        Some(Shortcut::RotateCcw90) => app.rotate_canvas_ccw_90(),
        Some(Shortcut::FeatherEdge) => app.feather_selection_edge(),
        Some(Shortcut::ZoomIn) => app.zoom_by(constants::ZOOM_STEP),
        Some(Shortcut::ZoomOut) => app.zoom_by(1.0 / constants::ZOOM_STEP),
        Some(Shortcut::ZoomTo(z)) => app.set_zoom(z),
        Some(Shortcut::Tool(t)) => {
            let next = match (t, app.tools.current) {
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
            app.status = format!("{} selected", app.tools.current.name());
        }
        Some(Shortcut::PreviousTool) => app.select_previous_tool(),
        Some(Shortcut::SwapColors) => std::mem::swap(&mut app.paint.fill, &mut app.paint.stroke),
        Some(Shortcut::DefaultColors) => {
            app.paint.fill = egui::Color32::WHITE;
            app.paint.stroke = egui::Color32::BLACK;
            app.status = "Reset default Stroke (Black) & Fill (White) colors (D)".to_string();
        }
        Some(Shortcut::InvertColors) => app.apply_color_command("invert"),
        Some(Shortcut::Nudge(delta)) => app.nudge_selected(delta),
        Some(Shortcut::ConvertSymbol) => app.convert_selection_to_symbol(),
        Some(Shortcut::InsertSymbol) => {
            app.insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
            app.convert_selection_to_symbol();
        }
        Some(Shortcut::InsertButton) => app.insert_common_library_item("Primary Button"),
        Some(Shortcut::ConvertToPath) => app.convert_selected_to_path(),
        Some(Shortcut::TweenSymbol) => app.tween_selected_across_states(),
        Some(Shortcut::ReorderFront(front)) => app.reorder_selected(front),
        Some(Shortcut::ReorderStep(fwd)) => app.reorder_selected_step(fwd),
        Some(Shortcut::JoinPaths) => app.combine_paths_op("join"),
        Some(Shortcut::SplitPaths) => app.combine_paths_op("split"),
        Some(Shortcut::FlattenBitmap) => app.flatten_selected_to_bitmap(),
        Some(Shortcut::ToggleLockSelection) => app.toggle_lock_selection(),
        Some(Shortcut::ToggleRulers) => {
            crate::commands::CommandRegistry::run(app, "view.toggleRulers");
        }
        Some(Shortcut::ToggleGrid) => {
            crate::commands::CommandRegistry::run(app, "view.toggleGrid");
        }
        Some(Shortcut::ToggleSnapToGrid) => {
            crate::commands::CommandRegistry::run(app, "view.toggleSnapGrid");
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
            app.brush.size = (app.brush.size + d).clamp(1.0, 128.0);
            app.status = format!("Brush size: {:.0} px", app.brush.size);
        }
        Some(Shortcut::FocusIntelligence) => {
            app.services.ai_chat_open = !app.services.ai_chat_open;
            app.status = if app.services.ai_chat_open {
                "Opened AI Chat".to_string()
            } else {
                "Closed AI Chat".to_string()
            };
        }
        Some(Shortcut::InfiniteCanvas) => {
            app.canvas.infinite_canvas = !app.canvas.infinite_canvas;
            app.status = if app.canvas.infinite_canvas {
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn key_combo_round_trips_through_label() {
        let combo = KeyCombo::new(Key::U, true, true, true);
        assert_eq!(combo.label(), "Ctrl+Shift+Alt+U");
        assert_eq!(KeyCombo::parse(&combo.label()), Some(combo));
        assert_eq!(KeyCombo::parse("Ctrl+NotAKey"), None);
    }

    #[test]
    fn catalog_verbs_and_defaults_are_unique() {
        let catalog = rebindable_shortcuts();
        let mut verbs: Vec<String> = catalog
            .iter()
            .map(|(_, verb, _)| format!("{verb:?}"))
            .collect();
        let mut combos: Vec<String> = catalog.iter().map(|(_, _, combo)| combo.label()).collect();
        let count = catalog.len();
        verbs.sort();
        verbs.dedup();
        combos.sort();
        combos.dedup();
        assert_eq!(verbs.len(), count, "each rebindable verb is distinct");
        assert_eq!(combos.len(), count, "no two verbs share a default combo");
    }

    #[test]
    fn overrides_round_trip_through_export_and_import() {
        let mut overrides = ShortcutOverrides::default();
        let (_, verb, default) = rebindable_shortcuts()[0].clone();
        let new = KeyCombo::new(Key::U, true, true, false);
        overrides.rebind(verb.clone(), default, new);
        let saved = overrides.export();
        let mut back = ShortcutOverrides::default();
        back.import(&saved);
        assert_eq!(back.claim(new), Some(Some(verb)));
        assert_eq!(back.claim(default), Some(None));
    }
}
