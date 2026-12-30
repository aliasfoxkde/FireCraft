//! Error history dialog for debugging and copying error messages.

use crate::app::FireCraft;
use eframe::egui::{self, RichText};

use super::{dialog_footer_rule, dialog_header, modal_window};

/// Renders the error history dialog showing recent errors with copy functionality.
pub fn error_history_dialog(app: &mut FireCraft) {
    if !app.show_error_history {
        return;
    }

    let p = app.palette;
    let mut open = app.show_error_history;
    let mut close_now = false;

    let win = modal_window(&app.ctx, "Error History", 600.0);
    let win = win.resizable(true).default_size([600.0, 400.0]).open(&mut open);

    win.show(&app.ctx, |ui| {
        dialog_header(
            ui,
            p,
            "Error History",
            "Recent errors logged during this session (most recent first)",
        );

        ui.add_space(8.0);

        if app.error_history.is_empty() {
            ui.label(RichText::new("No errors logged").color(p.text_dim));
        } else {
            // Error list with scrollable area.
            egui::ScrollArea::vertical()
                .id_salt("error_history_scroll")
                .show(ui, |ui| {
                    for (idx, entry) in app.error_history.iter().enumerate() {
                        ui.group(|ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new(&entry.timestamp)
                                        .small()
                                        .color(p.text_dim),
                                );
                                ui.separator();
                                ui.label(RichText::new(format!("Error #{}", idx + 1)).small());
                            });

                            ui.add_space(4.0);

                            // Error message with copy button.
                            ui.horizontal(|ui| {
                                let msg_label = ui.add(
                                    egui::Label::new(
                                        RichText::new(&entry.message).monospace().small(),
                                    )
                                    .wrap(),
                                );

                                if ui.button("Copy").clicked() {
                                    ui.ctx().copy_text(entry.message.clone());
                                }

                                msg_label.on_hover_text("Click Copy to copy this error message");
                            });

                            ui.add_space(4.0);
                        });

                        if idx < app.error_history.len() - 1 {
                            ui.add_space(4.0);
                        }
                    }
                });
        }

        ui.add_space(8.0);
        dialog_footer_rule(ui, p);
        ui.add_space(8.0);

        // Action buttons.
        let mut copy_all_clicked = false;
        let mut clear_clicked = false;

        ui.horizontal(|ui| {
            if !app.error_history.is_empty() {
                if ui.button("Copy All").clicked() {
                    copy_all_clicked = true;
                }
                if ui.button("Clear History").clicked() {
                    clear_clicked = true;
                }
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button("Close").clicked() {
                    close_now = true;
                }
            });
        });

        // Handle copy all.
        if copy_all_clicked {
            let all_errors: Vec<String> = app
                .error_history
                .iter()
                .map(|e| format!("[{}] {}", e.timestamp, e.message))
                .collect();
            let combined = all_errors.join("\n");
            ui.ctx().copy_text(combined);
        }

        // Handle clear.
        if clear_clicked {
            app.error_history.clear();
        }
    });

    // Close if the window was closed or the close button was clicked.
    app.show_error_history = open && !close_now;
}