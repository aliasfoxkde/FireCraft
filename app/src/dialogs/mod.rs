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
mod color_management;
mod commands;
mod confirm;
mod error_history;
mod file_browser;
mod find_replace;
mod mcp_cli;
mod setup;
mod splash;

pub use about::{about_dialog, keyboard_shortcuts_dialog, pwa_install_dialog, update_dialog};
pub use ai::{ai_chat_widget, ai_settings_dialog, custom_theme_dialog};
pub use color_management::color_management_dialog;
pub use commands::{command_palette_dialog, saved_commands_dialog};
pub use confirm::{quit_confirm_dialog, unsaved_changes_dialog};
pub use error_history::error_history_dialog;
pub use file_browser::file_dialog;
pub use find_replace::find_replace_dialog;
pub use mcp_cli::mcp_cli_dialog;
pub use setup::{
    canvas_size_dialog, html_setup_dialog, image_preview_dialog, image_size_dialog,
    new_document_dialog, page_setup_dialog, preferences_dialog, print_dialog,
};
pub use splash::{startup_splash, welcome_overlay};

/// Closes a floating popup window when the user clicks outside of it.
///
/// The frame on which the popup first becomes visible is recorded in egui's
/// temporary memory. The click that opened the popup (or the frame on which it
/// first appears) is ignored, so the popup does not close immediately. On
/// subsequent frames, a pointer click outside `win_rect` closes it.
///
/// Call this after `egui::Window::show` with the window's response rect.
pub fn popup_outside_click_closes(
    ctx: &egui::Context,
    key: &str,
    win_rect: egui::Rect,
    open: &mut bool,
) {
    let id = egui::Id::unique(key);
    if !*open {
        ctx.data_mut(|d| d.remove_temp::<u64>(id));
        return;
    }
    let frame = ctx.cumulative_frame_nr();
    let prev = ctx.data_mut(|d| d.get_temp::<u64>(id));
    if prev != Some(frame.saturating_sub(1)) {
        // Window just opened (either first time or after a previous close):
        // the opening click is still active, so ignore it on this frame.
        ctx.data_mut(|d| d.insert_temp(id, frame));
        return;
    }
    ctx.data_mut(|d| d.insert_temp(id, frame));
    let clicked_outside = ctx.input(|i| {
        i.pointer.any_click()
            && i.pointer
                .interact_pos()
                .is_none_or(|p| !win_rect.contains(p))
    });
    if clicked_outside {
        *open = false;
        // Clear the tracking frame immediately so the next reopen starts fresh
        // even when the caller early-returns while closed.
        ctx.data_mut(|d| d.remove_temp::<u64>(id));
    }
}

/// Shared modal window builder: centers on first open, stays movable by
/// dragging the title bar, and keeps a consistent width.
pub(crate) fn modal_window<'a>(
    ctx: &egui::Context,
    title: &'a str,
    width: f32,
) -> egui::Window<'a> {
    egui::Window::new(title)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .pivot(Align2::CENTER_CENTER)
        .default_pos(ctx.content_rect().center())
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

/// Specification for a keyboard-accessible modal dialog action button with an underscored
/// mnemonic character (e.g. `S`ave, `D`on't Save, `C`ancel).
pub(crate) struct DialogButtonSpec<'a> {
    pub label: &'a str,
    pub mnemonic_idx: Option<usize>,
    pub hotkey: Option<egui::Key>,
    pub primary: bool,
    pub right_aligned: bool,
}

impl<'a> DialogButtonSpec<'a> {
    pub(crate) const fn new(
        label: &'a str,
        mnemonic_idx: Option<usize>,
        hotkey: Option<egui::Key>,
        primary: bool,
        right_aligned: bool,
    ) -> Self {
        Self {
            label,
            mnemonic_idx,
            hotkey,
            primary,
            right_aligned,
        }
    }
}

fn mnemonic_layout_job(
    label: &str,
    mnemonic_idx: Option<usize>,
    color: egui::Color32,
    strong: bool,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let font_id = egui::FontId::proportional(13.0);
    let base_fmt = egui::TextFormat {
        font_id: font_id.clone(),
        color,
        ..Default::default()
    };
    let _ = strong;
    let Some(char_idx) = mnemonic_idx else {
        job.append(label, 0.0, base_fmt);
        return job;
    };
    let mut byte_start = None;
    let mut byte_end = None;
    for (ci, (bi, ch)) in label.char_indices().enumerate() {
        if ci == char_idx {
            byte_start = Some(bi);
            byte_end = Some(bi + ch.len_utf8());
            break;
        }
    }
    if let (Some(s), Some(e)) = (byte_start, byte_end) {
        if s > 0 {
            job.append(&label[..s], 0.0, base_fmt.clone());
        }
        job.append(
            &label[s..e],
            0.0,
            egui::TextFormat {
                font_id,
                color,
                underline: egui::Stroke::new(1.2, color),
                ..Default::default()
            },
        );
        if e < label.len() {
            job.append(&label[e..], 0.0, base_fmt);
        }
    } else {
        job.append(label, 0.0, base_fmt);
    }
    job
}

/// Shared modal dialog action bar supporting ArrowLeft/ArrowRight/ArrowUp/ArrowDown and
/// Tab/Shift+Tab focus cycling, Enter/Space activation, underscored mnemonics (plain key
/// when not editing text, or Alt+key anytime), and mouse clicks. Returns the activated button index.
pub(crate) fn dialog_action_bar(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    id_salt: &str,
    buttons: &[DialogButtonSpec<'_>],
) -> Option<usize> {
    dialog_action_bar_with_keyboard(ui, p, id_salt, buttons, true)
}

/// Renders a sample action bar without registering its modal-wide key handler.
/// The ordinary egui buttons remain focusable and pointer-clickable.
pub(crate) fn dialog_action_bar_sample(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    id_salt: &str,
    buttons: &[DialogButtonSpec<'_>],
) -> Option<usize> {
    dialog_action_bar_with_keyboard(ui, p, id_salt, buttons, false)
}

fn dialog_action_bar_with_keyboard(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    id_salt: &str,
    buttons: &[DialogButtonSpec<'_>],
    keyboard_enabled: bool,
) -> Option<usize> {
    if buttons.is_empty() {
        return None;
    }
    let focus_id = ui.scope_id().with(("dialog_focus", id_salt));
    let len = buttons.len();
    // Enter should hit the dialog's primary action first, not whichever button
    // happens to be laid out first (Template/Fit/Preview). Arrow/Tab still move
    // focus away from this default.
    let default_focus = buttons.iter().position(|spec| spec.primary).unwrap_or(0);
    let mut focus_idx = ui
        .ctx()
        .data_mut(|d| d.get_temp::<usize>(focus_id).unwrap_or(default_focus))
        .min(len - 1);

    let text_focused = ui.ctx().text_edit_focused();
    let mut triggered: Option<usize> = None;

    if keyboard_enabled {
        ui.input_mut(|i| {
            for (idx, spec) in buttons.iter().enumerate() {
                if let Some(key) = spec.hotkey {
                    let alt_hit = i.consume_key(egui::Modifiers::ALT, key);
                    let plain_hit = !text_focused && i.consume_key(egui::Modifiers::NONE, key);
                    if alt_hit || plain_hit {
                        triggered = Some(idx);
                        focus_idx = idx;
                        return;
                    }
                }
            }
            if !text_focused {
                if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowRight)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowDown)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Tab)
                {
                    focus_idx = (focus_idx + 1) % len;
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowLeft)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::ArrowUp)
                    || i.consume_key(egui::Modifiers::SHIFT, egui::Key::Tab)
                {
                    focus_idx = (focus_idx + len - 1) % len;
                } else if i.consume_key(egui::Modifiers::NONE, egui::Key::Enter)
                    || i.consume_key(egui::Modifiers::NONE, egui::Key::Space)
                {
                    triggered = Some(focus_idx);
                }
            }
        });
    }

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing.x = 6.0;
        for (idx, spec) in buttons.iter().enumerate() {
            if spec.right_aligned {
                continue;
            }
            let focused = idx == focus_idx;
            let text_col = if spec.primary { p.accent_text } else { p.text };
            let job = mnemonic_layout_job(spec.label, spec.mnemonic_idx, text_col, spec.primary);
            let mut btn = egui::Button::new(job);
            if spec.primary {
                btn = btn.fill(p.accent);
            }
            let stroke_col = if focused {
                p.selection
            } else if spec.primary {
                p.accent
            } else {
                p.stroke
            };
            btn = btn.stroke(egui::Stroke::new(
                if focused { 1.8 } else { 1.0 },
                stroke_col,
            ));
            if ui.add(btn).clicked() {
                focus_idx = idx;
                triggered = Some(idx);
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            for (idx, spec) in buttons.iter().enumerate().rev() {
                if !spec.right_aligned {
                    continue;
                }
                let focused = idx == focus_idx;
                let text_col = if spec.primary { p.accent_text } else { p.text };
                let job =
                    mnemonic_layout_job(spec.label, spec.mnemonic_idx, text_col, spec.primary);
                let mut btn = egui::Button::new(job);
                if spec.primary {
                    btn = btn.fill(p.accent);
                }
                let stroke_col = if focused {
                    p.selection
                } else if spec.primary {
                    p.accent
                } else {
                    p.stroke
                };
                btn = btn.stroke(egui::Stroke::new(
                    if focused { 1.8 } else { 1.0 },
                    stroke_col,
                ));
                if ui.add(btn).clicked() {
                    focus_idx = idx;
                    triggered = Some(idx);
                }
            }
        });
    });

    ui.ctx().data_mut(|d| d.insert_temp(focus_id, focus_idx));
    triggered
}

pub(crate) fn dialog_footer_rule(ui: &mut egui::Ui, p: crate::theme::Palette) {
    ui.add_space(8.0);
    let (rule, _) =
        ui.allocate_exact_size(Vec2::new(ui.available_width(), 1.0), egui::Sense::hover());
    ui.painter().rect_filled(rule, 0.0, p.stroke);
    ui.add_space(7.0);
}

#[cfg(test)]
mod popup_tests {
    use super::*;

    #[test]
    fn popup_reopens_cleanly_after_outside_click_close() {
        let ctx = egui::Context::default();
        let win_rect =
            egui::Rect::from_min_size(egui::pos2(100.0, 100.0), egui::vec2(200.0, 200.0));
        let outside_click = || egui::RawInput {
            events: vec![
                egui::Event::PointerButton {
                    pos: egui::pos2(10.0, 10.0),
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
                egui::Event::PointerButton {
                    pos: egui::pos2(10.0, 10.0),
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
            ..Default::default()
        };

        // Frame 0: popup opens on an outside click — must stay open.
        let mut open = true;
        let mut out = ctx.run_ui(outside_click(), |_ui| {
            popup_outside_click_closes(&ctx, "reopen_test", win_rect, &mut open);
        });
        out.textures_delta.clear();
        assert!(open, "opening click must not immediately close popup");

        // Frame 1: user clicks outside while open — popup closes.
        let mut out = ctx.run_ui(outside_click(), |_ui| {
            popup_outside_click_closes(&ctx, "reopen_test", win_rect, &mut open);
        });
        out.textures_delta.clear();
        assert!(
            !open,
            "outside click on subsequent frame should close popup"
        );

        // Frame 2: popup is closed (caller early-returns, does not call helper).
        let mut out = ctx.run_ui(egui::RawInput::default(), |_ui| {});
        out.textures_delta.clear();

        // Frame 3: user clicks button outside rect to reopen — must stay open.
        open = true;
        let mut out = ctx.run_ui(outside_click(), |_ui| {
            popup_outside_click_closes(&ctx, "reopen_test", win_rect, &mut open);
        });
        out.textures_delta.clear();
        assert!(
            open,
            "reopening popup after outside-click close must not instantly close it"
        );
    }
}
