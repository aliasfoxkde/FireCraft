//! HTML setup dialog.

use super::helpers::{clear_draft, draft_or_init, store_draft};
use super::*;

pub fn html_setup_dialog(app: &mut FireCraft) {
    if !app.show_html_setup_dialog {
        return;
    }
    let draft_id = egui::Id::unique("html_setup_draft");
    let mut draft = draft_or_init(&app.ctx, draft_id, &app.html_setup);
    let mut open = app.show_html_setup_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.palette;
    let max_w = (app.ctx.content_rect().width() - 24.0).clamp(240.0, 440.0);
    egui::Window::new("HTML Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(max_w)
        .max_width(max_w)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "HTML Setup",
                "Choose the markup style and web overlays included in HTML export.",
            );
            ui.horizontal(|ui| {
                ui.label("HTML Style:");
                let style_label = match draft.style {
                    crate::formats::HtmlStyle::Html5 => "HTML5 Semantic",
                    crate::formats::HtmlStyle::Xhtml1 => "XHTML 1.0 Transitional",
                    crate::formats::HtmlStyle::CssGrid => "HTML5 + CSS Grid",
                };
                egui::ComboBox::from_id_salt("html_setup_style_combo")
                    .width(190.0)
                    .selected_text(style_label)
                    .show_ui(ui, |ui| {
                        for (st, lbl) in [
                            (crate::formats::HtmlStyle::Html5, "HTML5 Semantic"),
                            (crate::formats::HtmlStyle::Xhtml1, "XHTML 1.0 Transitional"),
                            (crate::formats::HtmlStyle::CssGrid, "HTML5 + CSS Grid"),
                        ] {
                            if ui.selectable_label(draft.style == st, lbl).clicked() {
                                draft.style = st;
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.label("Extension:");
                egui::ComboBox::from_id_salt("html_setup_ext_combo")
                    .width(90.0)
                    .selected_text(draft.extension)
                    .show_ui(ui, |ui| {
                        for ext in [".html", ".htm"] {
                            if ui.selectable_label(draft.extension == ext, ext).clicked() {
                                draft.extension = ext;
                            }
                        }
                    });
            });
            ui.checkbox(&mut draft.include_slices, "Include Slices & Hotspots");
            ui.checkbox(&mut draft.center_in_browser, "Center Stage in Browser");
            ui.checkbox(
                &mut draft.include_viewport_meta,
                "Include Responsive Viewport Meta",
            );
            ui.checkbox(&mut draft.export_doc_bg, "Export Document Background Color");
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "html_setup",
                &[
                    DialogButtonSpec::new(
                        "Preview in Browser (F12)",
                        Some(0),
                        Some(Key::P),
                        false,
                        false,
                    ),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                ],
            ) {
                Some(0) => {
                    app.preview_in_browser();
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    app.html_setup = draft.clone();
                    app.status = "Updated HTML Setup options".to_string();
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_html_setup_dialog = open && !close_now;
    if app.show_html_setup_dialog {
        store_draft(&app.ctx, draft_id, &draft);
    } else {
        clear_draft::<crate::formats::HtmlExportOptions>(&app.ctx, draft_id);
    }
}
