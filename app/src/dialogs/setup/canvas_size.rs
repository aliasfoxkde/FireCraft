//! Canvas size dialog.

use super::*;

pub fn canvas_size_dialog(app: &mut FireCraft) {
    if !app.show_canvas_size_dialog {
        return;
    }
    let mut open = app.show_canvas_size_dialog;
    let mut close_now = false;
    let p = app.palette;
    let cur_page_only_id = egui::Id::unique("canvas_size_current_page_only");
    let mut current_page_only: bool = app
        .ctx
        .data(|d| d.get_temp(cur_page_only_id).unwrap_or(true));

    egui::Window::new("Canvas Size")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(396.0)
        .anchor(egui::Align2::CENTER_CENTER, Vec2::ZERO)
        .show(&app.ctx.clone(), |ui| {
            let dpi = app.doc().dpi as f32;
            let (orig_w, orig_h) = app.canvas_size_original;

            // Preset selector dropdown + quick W/H swap button
            let active_preset_label = constants::RESOLUTION_PRESET_GROUPS
                .iter()
                .flat_map(|(_, items)| items.iter())
                .find(|&&(_, w, h)| {
                    (app.new_doc_width - w).abs() < 0.5 && (app.new_doc_height - h).abs() < 0.5
                })
                .map(|&(lbl, w, h)| format!("{lbl} ({w:.0}×{h:.0})"))
                .or_else(|| {
                    app.custom_canvas_presets
                        .iter()
                        .find(|(_, w, h)| {
                            (app.new_doc_width - *w).abs() < 0.5
                                && (app.new_doc_height - *h).abs() < 0.5
                        })
                        .map(|(n, w, h)| format!("{n} ({w:.0}×{h:.0})"))
                })
                .unwrap_or_else(|| "Custom".to_string());

            ui.add_space(6.0);
            ui.horizontal(|ui| {
                ui.label(RichText::new("Preset:").small().color(p.text_dim));
                egui::ComboBox::from_id_salt("canvas_size_preset_combo")
                    .width(268.0)
                    .selected_text(active_preset_label)
                    .show_ui(ui, |ui| {
                        for (group, items) in constants::RESOLUTION_PRESET_GROUPS {
                            ui.label(RichText::new(*group).small().strong().color(p.accent));
                            for &(label, w, h) in *items {
                                let active = (app.new_doc_width - w).abs() < 0.5
                                    && (app.new_doc_height - h).abs() < 0.5;
                                if ui
                                    .selectable_label(active, format!("{label} — {w:.0}×{h:.0}"))
                                    .clicked()
                                {
                                    app.new_doc_width = w;
                                    app.new_doc_height = h;
                                }
                            }
                            ui.separator();
                        }
                        if !app.custom_canvas_presets.is_empty() {
                            ui.label(RichText::new("My Presets").small().strong().color(p.accent));
                            let presets = app.custom_canvas_presets.clone();
                            for (name, w, h) in presets {
                                let active = (app.new_doc_width - w).abs() < 0.5
                                    && (app.new_doc_height - h).abs() < 0.5;
                                if ui
                                    .selectable_label(active, format!("{name} — {w:.0}×{h:.0}"))
                                    .clicked()
                                {
                                    app.new_doc_width = w;
                                    app.new_doc_height = h;
                                }
                            }
                        }
                    });
                if ui
                    .small_button("⇄")
                    .on_hover_text("Swap Width and Height")
                    .clicked()
                {
                    std::mem::swap(&mut app.new_doc_width, &mut app.new_doc_height);
                }
            });
            ui.add_space(6.0);

            // ── "New size" framed group box (Fireworks CS6 layout) ──
            ui.label(RichText::new("New size").small().strong().color(p.text));
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::same(10))
                .show(ui, |ui| {
                    let mut disp_w = app.canvas_unit.display(app.new_doc_width, dpi, orig_w);
                    let mut disp_h = app.canvas_unit.display(app.new_doc_height, dpi, orig_h);
                    let (disp_min, disp_max) = match app.canvas_unit {
                        constants::CanvasSizeUnit::Inches => (0.5, 500.0),
                        constants::CanvasSizeUnit::Percent => (1.0, 4000.0),
                        _ => (1.0, 10000.0),
                    };
                    let prev_w_px = app.new_doc_width;
                    let prev_h_px = app.new_doc_height;
                    let aspect = (prev_h_px / prev_w_px.max(1.0)).max(0.01);
                    let mut width_changed = false;
                    let mut height_changed = false;

                    egui::Grid::new("canvas_new_size_grid")
                        .num_columns(4)
                        .spacing([8.0, 6.0])
                        .show(ui, |ui| {
                            ui.label(RichText::new("↔").strong().color(p.text));
                            width_changed = ui
                                .add_sized(
                                    [72.0, 22.0],
                                    egui::DragValue::new(&mut disp_w)
                                        .speed(1.0)
                                        .range(disp_min..=disp_max),
                                )
                                .changed();
                            egui::ComboBox::from_id_salt("canvas_size_unit_w")
                                .width(128.0)
                                .selected_text(app.canvas_unit.label())
                                .show_ui(ui, |ui| {
                                    for u in constants::CanvasSizeUnit::ALL {
                                        if ui
                                            .selectable_label(app.canvas_unit == *u, u.label())
                                            .clicked()
                                        {
                                            app.canvas_unit = *u;
                                        }
                                    }
                                });
                            ui.label(
                                RichText::new(format!("W: {:.0}", app.new_doc_width))
                                    .monospace()
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.end_row();

                            ui.label(RichText::new("↕").strong().color(p.text));
                            height_changed = ui
                                .add_sized(
                                    [72.0, 22.0],
                                    egui::DragValue::new(&mut disp_h)
                                        .speed(1.0)
                                        .range(disp_min..=disp_max),
                                )
                                .changed();
                            egui::ComboBox::from_id_salt("canvas_size_unit_h")
                                .width(128.0)
                                .selected_text(app.canvas_unit.label())
                                .show_ui(ui, |ui| {
                                    for u in constants::CanvasSizeUnit::ALL {
                                        if ui
                                            .selectable_label(app.canvas_unit == *u, u.label())
                                            .clicked()
                                        {
                                            app.canvas_unit = *u;
                                        }
                                    }
                                });
                            ui.label(
                                RichText::new(format!("H: {:.0}", app.new_doc_height))
                                    .monospace()
                                    .small()
                                    .color(p.text_dim),
                            );
                            ui.end_row();
                        });

                    app.new_doc_width = app.canvas_unit.to_px(disp_w, dpi, orig_w).max(1.0);
                    app.new_doc_height = app.canvas_unit.to_px(disp_h, dpi, orig_h).max(1.0);
                    if app.canvas_constrain {
                        if width_changed && (app.new_doc_width - prev_w_px).abs() > 0.001 {
                            app.new_doc_height = (app.new_doc_width * aspect).max(1.0);
                        } else if height_changed && (app.new_doc_height - prev_h_px).abs() > 0.001 {
                            app.new_doc_width = (app.new_doc_height / aspect).max(1.0);
                        }
                    }

                    ui.add_space(10.0);
                    // 3×3 Visual Anchor Grid (matching Fireworks CS6 directional anchor tiles)
                    ui.horizontal_top(|ui| {
                        ui.add_space(4.0);
                        ui.label(RichText::new("Anchor:").color(p.text));
                        ui.add_space(4.0);
                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::splat(3.0);
                            for row in 0..3 {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::splat(3.0);
                                    for col in 0..3 {
                                        let idx = row * 3 + col;
                                        let anchor = constants::CanvasAnchor::ALL[idx];
                                        let selected = anchor == app.canvas_anchor;
                                        let glyph = match idx {
                                            0 => "↘",
                                            1 => "↓",
                                            2 => "↙",
                                            3 => "→",
                                            4 => "✥",
                                            5 => "←",
                                            6 => "↗",
                                            7 => "↑",
                                            _ => "↖",
                                        };
                                        let btn = egui::Button::new(
                                            RichText::new(if selected { "●" } else { glyph })
                                                .small()
                                                .strong()
                                                .color(if selected {
                                                    Color32::WHITE
                                                } else {
                                                    p.text
                                                }),
                                        )
                                        .fill(if selected { p.selection } else { p.well })
                                        .stroke(egui::Stroke::new(
                                            1.0,
                                            if selected { p.accent } else { p.stroke },
                                        ))
                                        .corner_radius(3.0)
                                        .min_size(Vec2::new(26.0, 24.0));
                                        if ui
                                            .add(btn)
                                            .on_hover_text(format!(
                                                "Anchor: {} (keeps this point fixed)",
                                                anchor.label()
                                            ))
                                            .clicked()
                                        {
                                            app.canvas_anchor = anchor;
                                        }
                                    }
                                });
                            }
                            ui.add_space(4.0);
                            ui.checkbox(&mut current_page_only, "Current page only");
                        });
                    });
                });

            ui.add_space(6.0);
            // ── Collapsible Advanced Options ──
            egui::CollapsingHeader::new(
                RichText::new("Advanced Options")
                    .small()
                    .strong()
                    .color(p.text),
            )
            .id_salt("canvas_size_advanced_options")
            .default_open(false)
            .show(ui, |ui| {
                ui.checkbox(
                    &mut app.canvas_constrain,
                    "Constrain proportions (Lock Aspect)",
                );
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Quick Δ:").small().color(p.text_dim));
                    for delta in [-50.0_f32, -20.0, 20.0, 50.0, 100.0] {
                        let lbl = if delta > 0.0 {
                            format!("+{delta:.0}")
                        } else {
                            format!("{delta:.0}")
                        };
                        if ui.small_button(lbl).clicked() {
                            app.new_doc_width = (app.new_doc_width + delta).max(1.0);
                            app.new_doc_height = (app.new_doc_height + delta).max(1.0);
                        }
                    }
                    if ui.small_button("Fit to Objects").clicked() {
                        app.fit_canvas_to_contents();
                        close_now = true;
                    }
                });
                ui.horizontal(|ui| {
                    ui.label(RichText::new("Resolution:").small().color(p.text_dim));
                    ui.add(
                        egui::DragValue::new(&mut app.canvas_dpi_draft)
                            .speed(5.0)
                            .range(36..=1200)
                            .suffix(" ppi"),
                    );
                    for &preset_dpi in &[72u32, 96, 150, 300] {
                        if ui
                            .selectable_label(
                                app.canvas_dpi_draft == preset_dpi,
                                format!("{preset_dpi}"),
                            )
                            .clicked()
                        {
                            app.canvas_dpi_draft = preset_dpi;
                        }
                    }
                });
                let mm_w = app.new_doc_width * 25.4 / app.canvas_dpi_draft as f32;
                let mm_h = app.new_doc_height * 25.4 / app.canvas_dpi_draft as f32;
                let in_w = app.new_doc_width / app.canvas_dpi_draft as f32;
                let in_h = app.new_doc_height / app.canvas_dpi_draft as f32;
                ui.label(
                    RichText::new(format!(
                        "Print: {in_w:.2} × {in_h:.2} in  ({mm_w:.1} × {mm_h:.1} mm)"
                    ))
                    .small()
                    .color(p.text_dim),
                );
                ui.horizontal(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut app.canvas_preset_name_draft)
                            .desired_width(160.0)
                            .hint_text("Save custom preset…"),
                    );
                    if ui.small_button("Save Preset").clicked() {
                        let name = app.canvas_preset_name_draft.trim().to_string();
                        if !name.is_empty() {
                            app.custom_canvas_presets.retain(|(n, _, _)| n != &name);
                            app.custom_canvas_presets.push((
                                name.clone(),
                                app.new_doc_width,
                                app.new_doc_height,
                            ));
                            app.status = format!(
                                "Saved canvas preset '{name}' ({:.0}×{:.0})",
                                app.new_doc_width, app.new_doc_height
                            );
                        }
                    }
                });
            });

            ui.add_space(6.0);
            // ── "Current size" framed group box (matching Fireworks CS6) ──
            ui.label(RichText::new("Current size").small().strong().color(p.text));
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(egui::Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(14, 8))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("↔").color(p.text_dim));
                        ui.label(RichText::new(format!("{orig_w:.0}  pixels")).color(p.text));
                    });
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("↕").color(p.text_dim));
                        ui.label(RichText::new(format!("{orig_h:.0}  pixels")).color(p.text));
                    });
                });

            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "canvas_size",
                &[
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                ],
            ) {
                Some(0) => {
                    if !current_page_only {
                        let cur_idx = app.doc().current_page;
                        let page_count = app.doc().pages.len();
                        let new_w = app.new_doc_width.max(1.0);
                        let new_h = app.new_doc_height.max(1.0);
                        for pi in 0..page_count {
                            if pi != cur_idx
                                && let Some(pg) = app.doc_mut().pages.get_mut(pi)
                            {
                                pg.width = new_w;
                                pg.height = new_h;
                            }
                        }
                    }
                    app.apply_canvas_size_dialog();
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                _ => {}
            }
        });
    app.ctx
        .data_mut(|d| d.insert_temp(cur_page_only_id, current_page_only));
    app.show_canvas_size_dialog = open && !close_now;
}
