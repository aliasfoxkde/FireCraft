//! Modal dialogs: New Document, Canvas Size, HTML/Page Setup, Saved Commands,
//! Command Palette (Ctrl+K), MCP/CLI Console, About, Custom Theme, AI Chat
//! and Settings, and the CS6 Welcome Splash.
//!
//! Notice: Every dialog uses a local `should_close` flag combined with `open` so clicking
//! `Cancel` or `OK` inside the window body is never overwritten by `open = true` at the end.

use crate::app::{FileMode, FindReplaceMode, FireCraft};
use eframe::egui::{self, Align2, RichText, Vec2};

mod about;
mod ai;
mod commands;
mod confirm;
mod file_browser;
mod find_replace;
mod mcp_cli;
mod setup;
mod splash;

pub use about::{about_dialog, keyboard_shortcuts_dialog, update_dialog};
pub use ai::{ai_chat_widget, ai_settings_dialog, custom_theme_dialog};
pub use commands::{command_palette_dialog, saved_commands_dialog};
pub use confirm::{quit_confirm_dialog, unsaved_changes_dialog};
pub use file_browser::file_dialog;
pub use find_replace::find_replace_dialog;
pub use mcp_cli::mcp_cli_dialog;
pub use setup::{
    canvas_size_dialog, html_setup_dialog, image_preview_dialog, image_size_dialog,
    new_document_dialog, page_setup_dialog, preferences_dialog,
};
pub use splash::{startup_splash, welcome_overlay};

/// Shared modal window builder: keeps every popup centered, consistently sized,
/// and immune to layout-jump across content mode changes.
pub(crate) fn modal_window<'a>(title: &'a str, width: f32) -> egui::Window<'a> {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .fixed_size(Vec2::new(width, 0.0))
        .default_width(width)
}

/// Shared dialog header: a compact accent rule, title, and one-line explanation. Keeping this in
/// one place makes every modal read as part of the same application instead of a collection of
/// unrelated windows.
pub(crate) fn dialog_header(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    title: &str,
    subtitle: &str,
) {
    let (rule, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), egui::Sense::hover());
    ui.painter().rect_filled(rule, 0.0, p.accent);
    ui.add_space(7.0);
    ui.label(RichText::new(title).size(16.0).strong().color(p.text));
    if !subtitle.is_empty() {
        ui.label(RichText::new(subtitle).small().color(p.text_dim));
    }
    ui.add_space(8.0);
}

pub(crate) fn primary_button(ui: &mut egui::Ui, p: crate::theme::Palette, label: &str) -> bool {
    ui.add(
        egui::Button::new(RichText::new(label).strong().color(p.accent_text))
            .fill(p.accent)
            .stroke(egui::Stroke::new(1.0, p.selection)),
    )
    .clicked()
}

pub(crate) fn dialog_footer_rule(ui: &mut egui::Ui, p: crate::theme::Palette) {
    ui.add_space(8.0);
    let (rule, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rule, 0.0, p.stroke);
    ui.add_space(7.0);
}
