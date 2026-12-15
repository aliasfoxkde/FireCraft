//! Find & Replace dialog: text/name and exact color modes with a live scope preview.

use super::*;

/// Find and Replace dialog (Edit > Find and Replace), with Fireworks-style color replacement
/// and color extraction from the active selection (fill, stroke, gradient stops, live effects).
pub fn find_replace_dialog(app: &mut FireCraft) {
    if !app.dialogs.show_find_replace {
        return;
    }
    let p = app.host.palette;
    let mut open = app.dialogs.show_find_replace;
    let mut close_now = false;
    let selected_colors = collect_selection_colors(app);
    modal_window("Find and Replace", 500.0)
        .open(&mut open)
        .show(&app.host.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Find and Replace",
                "Text, object names, and exact Fireworks color channels — all pages, including hidden objects.",
            );
            ui.horizontal(|ui| {
                ui.label(RichText::new("Search for").strong());
                egui::ComboBox::from_id_salt("find_replace_mode")
                    .width(190.0)
                    .selected_text(app.find_replace.mode.label())
                    .show_ui(ui, |ui| {
                        for mode in FindReplaceMode::ALL {
                            if ui
                                .selectable_label(app.find_replace.mode == mode, mode.label())
                                .clicked()
                            {
                                app.find_replace.mode = mode;
                            }
                        }
                    });
                if app.find_replace.mode == FindReplaceMode::Text {
                    ui.checkbox(&mut app.find_replace.case_sensitive, "Match case");
                }
            });
            ui.add_space(4.0);

            if app.find_replace.mode == FindReplaceMode::Text {
                egui::Grid::new("find_replace_text_grid")
                    .num_columns(2)
                    .spacing([10.0, 7.0])
                    .show(ui, |ui| {
                        ui.label("Find:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.find_replace.query)
                                .desired_width(360.0)
                                .hint_text("Text or object name"),
                        );
                        ui.end_row();
                        ui.label("Replace with:");
                        ui.add(
                            egui::TextEdit::singleline(&mut app.find_replace.replace)
                                .desired_width(360.0)
                                .hint_text("Replacement text"),
                        );
                        ui.end_row();
                    });
            } else {
                egui::Grid::new("find_replace_color_grid")
                    .num_columns(2)
                    .spacing([10.0, 9.0])
                    .show(ui, |ui| {
                        ui.label("Find color:");
                        ui.horizontal(|ui| {
                            ui.color_edit_button_srgba(&mut app.find_replace.find_color)
                                .on_hover_text("Choose the exact color to find");
                            ui.label(
                                RichText::new(crate::colors::hex_of(app.find_replace.find_color))
                                    .monospace()
                                    .color(p.text_dim),
                            );
                            if ui.small_button("Use fill").clicked() {
                                app.find_replace.find_color = app.paint.fill;
                            }
                            if ui.small_button("Use stroke").clicked() {
                                app.find_replace.find_color = app.paint.stroke;
                            }
                        });
                        ui.end_row();
                        ui.label("Replace with:");
                        ui.horizontal(|ui| {
                            ui.color_edit_button_srgba(&mut app.find_replace.replace_color)
                                .on_hover_text("Choose the replacement color");
                            ui.label(
                                RichText::new(crate::colors::hex_of(app.find_replace.replace_color))
                                    .monospace()
                                    .color(p.text_dim),
                            );
                            if ui.small_button("Use fill").clicked() {
                                app.find_replace.replace_color = app.paint.fill;
                            }
                            if ui.small_button("Use stroke").clicked() {
                                app.find_replace.replace_color = app.paint.stroke;
                            }
                            if ui
                                .small_button("Swap ⇅")
                                .on_hover_text("Swap Find and Replace colors")
                                .clicked()
                            {
                                std::mem::swap(&mut app.find_replace.find_color, &mut app.find_replace.replace_color);
                            }
                        });
                        ui.end_row();
                    });
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new("Selection colors:")
                            .small()
                            .color(p.text_dim),
                    );
                    if selected_colors.is_empty() {
                        ui.label(
                            RichText::new("Select an object to extract fill, stroke, gradient, or filter colors")
                                .small()
                                .color(p.text_dim),
                        );
                    } else {
                        for (label, col) in &selected_colors {
                            let (swatch_r, swatch_resp) =
                                ui.allocate_exact_size(Vec2::splat(16.0), egui::Sense::click());
                            ui.painter().rect_filled(swatch_r, 2.0, *col);
                            ui.painter().rect_stroke(
                                swatch_r,
                                2.0,
                                egui::Stroke::new(1.0, p.stroke),
                                egui::StrokeKind::Middle,
                            );
                            let tip = format!(
                                "{label} ({})\nLeft-click: set Find color\nRight-click: set Replace color",
                                crate::colors::hex_of(*col)
                            );
                            let r = swatch_resp.on_hover_text(tip);
                            if r.clicked() {
                                app.find_replace.find_color = *col;
                            } else if r.secondary_clicked() {
                                app.find_replace.replace_color = *col;
                            }
                        }
                    }
                });
                ui.add_space(3.0);
                let scope = match app.find_replace.mode {
                    FindReplaceMode::FillColor => {
                        "Fills and gradient start/end stops. Useful for retheming templates in one pass."
                    }
                    FindReplaceMode::StrokeColor => {
                        "Stroke colors only, including vector outlines and shape borders."
                    }
                    FindReplaceMode::AnyColor => {
                        "Fills, strokes, gradients, and live-effect colors (shadows, glows, bevels)."
                    }
                    FindReplaceMode::Text => "",
                };
                ui.label(RichText::new(scope).small().color(p.text_dim));
            }

            ui.add_space(8.0);
            let matches = app.find_replace_match_count();
            let pages = app.doc().pages.len();
            ui.horizontal(|ui| {
                let (dot, _) = ui.allocate_exact_size(Vec2::splat(8.0), egui::Sense::hover());
                ui.painter().circle_filled(
                    dot.center(),
                    3.5,
                    if matches > 0 { p.selection } else { p.text_dim },
                );
                ui.label(
                    RichText::new(format!(
                        "{matches} matching object(s) across {pages} page(s)"
                    ))
                    .small()
                    .color(if matches > 0 { p.text } else { p.text_dim }),
                );
            });

            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Find Next").clicked() {
                    app.find_replace_find_next();
                }
                if primary_button(ui, p, "Replace All") {
                    app.run_find_and_replace();
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Close").clicked() {
                        close_now = true;
                    }
                });
            });
        });
    app.dialogs.show_find_replace = open && !close_now;
}

fn collect_selection_colors(app: &FireCraft) -> Vec<(&'static str, egui::Color32)> {
    let mut out: Vec<(&'static str, egui::Color32)> = Vec::new();
    let Some(obj) = app.selected_object() else {
        return out;
    };
    let mut push_unique = |label: &'static str, c: egui::Color32| {
        if !out.iter().any(|(_, existing)| *existing == c) {
            out.push((label, c));
        }
    };
    if let Some(fill) = obj.fill {
        push_unique("Fill", fill);
    }
    if let Some(stroke) = obj.stroke {
        push_unique("Stroke", stroke);
    }
    if let Some(grad) = obj.gradient {
        push_unique("Gradient Start", grad.start);
        push_unique("Gradient End", grad.end);
    }
    if let crate::doc::Shape::Gradient { from, to, .. } = obj.kind {
        push_unique("Gradient Start", from);
        push_unique("Gradient End", to);
    }
    for eff in &obj.effects {
        match *eff {
            crate::doc::LiveEffect::DropShadow { color, .. }
            | crate::doc::LiveEffect::InnerShadow { color, .. }
            | crate::doc::LiveEffect::Glow { color, .. } => push_unique("Effect", color),
            crate::doc::LiveEffect::Bevel {
                highlight, shadow, ..
            } => {
                push_unique("Bevel Highlight", highlight);
                push_unique("Bevel Shadow", shadow);
            }
            _ => {}
        }
    }
    out
}
