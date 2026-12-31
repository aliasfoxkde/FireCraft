//! New document dialog.

use super::*;

pub fn new_document_dialog(app: &mut FireCraft) {
    if !app.show_new_dialog {
        return;
    }
    let mut open = app.show_new_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("New Document")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(450.0)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "New Document",
                "Set up the canvas and color space. Presets are editable before creation.",
            );
            if let Some((cw, ch)) = app.clipboard_prefill {
                ui.label(
                    RichText::new(format!(
                        "Pre-sized to clipboard image ({:.0}×{:.0} px) — the canvas will fit to it when created.",
                        cw, ch
                    ))
                    .small()
                    .color(app.palette.accent),
                );
                ui.add_space(4.0);
            }
            let unit_id = egui::Id::unique("new_doc_unit_idx");
            let mut unit_idx: usize = ui.ctx().data(|d| d.get_temp(unit_id).unwrap_or(0));
            let dpi = (app.new_doc_dpi.max(1)) as f32;
            let px_per_unit = |u: usize, d: f32| -> f32 {
                match u {
                    1 => d,        // inches
                    2 => d / 25.4, // millimeters
                    3 => d / 2.54, // centimeters
                    _ => 1.0,      // pixels
                }
            };
            let unit_label = |u: usize| -> &'static str {
                match u {
                    1 => "Inches (in)",
                    2 => "Millimeters (mm)",
                    3 => "Centimeters (cm)",
                    _ => "Pixels (px)",
                }
            };
            let unit_suffix = |u: usize| -> &'static str {
                match u {
                    1 => " in",
                    2 => " mm",
                    3 => " cm",
                    _ => " px",
                }
            };

            let bytes = (app.new_doc_width * app.new_doc_height * 4.0) / (1024.0 * 1024.0);
            let w_in = app.new_doc_width / dpi;
            let h_in = app.new_doc_height / dpi;
            let w_mm = w_in * 25.4;
            let h_mm = h_in * 25.4;
            ui.label(
                RichText::new(format!(
                    "Canvas Size: {bytes:.2}M ({:.0}×{:.0} px @ {} ppi)",
                    app.new_doc_width, app.new_doc_height, app.new_doc_dpi
                ))
                .small()
                .color(app.palette.text_dim),
            );
            ui.label(
                RichText::new(format!(
                    "Print Reference: {w_in:.2}×{h_in:.2} in  ·  {w_mm:.1}×{h_mm:.1} mm"
                ))
                .small()
                .color(app.palette.accent),
            );
            ui.add_space(4.0);
            egui::Grid::new("new_doc_grid")
                .num_columns(3)
                .spacing([10.0, 6.0])
                .show(ui, |ui| {
                    ui.label("Preset Size:");
                    let current_preset =
                        format!("{:.0}×{:.0} px", app.new_doc_width, app.new_doc_height);
                    egui::ComboBox::from_id_salt("new_doc_size_preset_combo")
                        .width(195.0)
                        .selected_text(current_preset)
                        .show_ui(ui, |ui| {
                            ui.label(RichText::new("Screen / Web").small().color(p.text_dim));
                            for &(label, w, h) in constants::RESOLUTION_PRESETS {
                                let active = (app.new_doc_width - w).abs() < 0.5
                                    && (app.new_doc_height - h).abs() < 0.5;
                                if ui.selectable_label(active, label).clicked() {
                                    app.new_doc_width = w;
                                    app.new_doc_height = h;
                                }
                            }
                            ui.separator();
                            ui.label(
                                RichText::new("Print / Paper (at current DPI)")
                                    .small()
                                    .color(p.text_dim),
                            );
                            let paper_presets: [(&str, f32, f32); 9] = [
                                ("US Letter (8.5×11 in)", 8.5, 11.0),
                                ("US Legal (8.5×14 in)", 8.5, 14.0),
                                ("Tabloid / Ledger (11×17 in)", 11.0, 17.0),
                                ("A4 (210×297 mm)", 210.0 / 25.4, 297.0 / 25.4),
                                ("A3 (297×420 mm)", 297.0 / 25.4, 420.0 / 25.4),
                                ("A5 (148×210 mm)", 148.0 / 25.4, 210.0 / 25.4),
                                ("Photo 4×6 in", 4.0, 6.0),
                                ("Photo 5×7 in", 5.0, 7.0),
                                ("Card (2.5×3.5 in)", 2.5, 3.5),
                            ];
                            for (label, pin_w, pin_h) in paper_presets {
                                let pw = (pin_w * dpi).round().clamp(1.0, 16384.0);
                                let ph = (pin_h * dpi).round().clamp(1.0, 16384.0);
                                let active = (app.new_doc_width - pw).abs() < 1.0
                                    && (app.new_doc_height - ph).abs() < 1.0;
                                if ui.selectable_label(active, label).clicked() {
                                    app.new_doc_width = pw;
                                    app.new_doc_height = ph;
                                    if unit_idx == 0 {
                                        unit_idx = if label.contains("mm") { 2 } else { 1 };
                                    }
                                }
                            }
                        });
                    ui.label("");
                    ui.end_row();

                    ui.label("Units:");
                    egui::ComboBox::from_id_salt("new_doc_unit_combo")
                        .width(145.0)
                        .selected_text(unit_label(unit_idx))
                        .show_ui(ui, |ui| {
                            for i in 0..4 {
                                ui.selectable_value(&mut unit_idx, i, unit_label(i));
                            }
                        });
                    ui.label("");
                    ui.end_row();

                    let scale = px_per_unit(unit_idx, dpi);
                    let suffix = unit_suffix(unit_idx);
                    let speed = if unit_idx == 0 { 2.0 } else { 0.05 };
                    let decimals = match unit_idx {
                        0 => 0,
                        2 => 1,
                        _ => 2,
                    };
                    let max_val = (16384.0 / scale).max(1.0);
                    let min_val = (1.0 / scale).max(0.01);

                    let mut disp_w = app.new_doc_width / scale;
                    ui.label("Width:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut disp_w)
                                .speed(speed)
                                .fixed_decimals(decimals)
                                .range(min_val..=max_val)
                                .suffix(suffix),
                        )
                        .changed()
                    {
                        app.new_doc_width = (disp_w * scale).round().clamp(1.0, 16384.0);
                    }
                    ui.label(
                        RichText::new(if unit_idx == 0 {
                            format!("{w_in:.2} in / {w_mm:.1} mm")
                        } else {
                            format!("{:.0} px", app.new_doc_width)
                        })
                        .small()
                        .color(p.text_dim),
                    );
                    ui.end_row();

                    let mut disp_h = app.new_doc_height / scale;
                    ui.label("Height:");
                    if ui
                        .add(
                            egui::DragValue::new(&mut disp_h)
                                .speed(speed)
                                .fixed_decimals(decimals)
                                .range(min_val..=max_val)
                                .suffix(suffix),
                        )
                        .changed()
                    {
                        app.new_doc_height = (disp_h * scale).round().clamp(1.0, 16384.0);
                    }
                    ui.label(
                        RichText::new(if unit_idx == 0 {
                            format!("{h_in:.2} in / {h_mm:.1} mm")
                        } else {
                            format!("{:.0} px", app.new_doc_height)
                        })
                        .small()
                        .color(p.text_dim),
                    );
                    ui.end_row();
                    ui.ctx().data_mut(|d| d.insert_temp(unit_id, unit_idx));

                    ui.label("Resolution:");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut app.new_doc_dpi)
                                .speed(1.0)
                                .range(36..=1200),
                        );
                        egui::ComboBox::from_id_salt("new_doc_dpi_preset_combo")
                            .width(90.0)
                            .selected_text(format!("{} ppi", app.new_doc_dpi))
                            .show_ui(ui, |ui| {
                                for &dpi in constants::DPI_PRESETS {
                                    if ui
                                        .selectable_label(
                                            app.new_doc_dpi == dpi,
                                            format!("{dpi} Pixels/Inch"),
                                        )
                                        .clicked()
                                    {
                                        app.new_doc_dpi = dpi;
                                    }
                                }
                            });
                    });
                    ui.label("Pixels/Inch");
                    ui.end_row();
                });

            ui.separator();
            ui.label(RichText::new("Canvas color").strong());
            let ws_col = p.canvas_pad;
            let ws_rgb = [
                f32::from(ws_col.r()) / 255.0,
                f32::from(ws_col.g()) / 255.0,
                f32::from(ws_col.b()) / 255.0,
            ];
            let is_white = !app.new_doc_transparent && app.new_doc_bg == [1.0, 1.0, 1.0];
            let is_black = !app.new_doc_transparent && app.new_doc_bg == [0.0, 0.0, 0.0];
            let is_ws = !app.new_doc_transparent
                && (app.new_doc_bg[0] - ws_rgb[0]).abs() < 0.01
                && (app.new_doc_bg[1] - ws_rgb[1]).abs() < 0.01
                && (app.new_doc_bg[2] - ws_rgb[2]).abs() < 0.01;
            ui.horizontal_wrapped(|ui| {
                if ui.radio(is_white, "White").clicked() {
                    app.new_doc_transparent = false;
                    app.new_doc_bg = [1.0, 1.0, 1.0];
                }
                if ui.radio(is_black, "Black").clicked() {
                    app.new_doc_transparent = false;
                    app.new_doc_bg = [0.0, 0.0, 0.0];
                }
                if ui.radio(app.new_doc_transparent, "Transparent").clicked() {
                    app.new_doc_transparent = true;
                }
                if ui
                    .radio(is_ws, "Match Workspace")
                    .on_hover_text("Use the active UI theme canvas surround color")
                    .clicked()
                {
                    app.new_doc_transparent = false;
                    app.new_doc_bg = ws_rgb;
                }
                if ui
                    .radio(!app.new_doc_transparent && !is_white && !is_black && !is_ws, "Custom:")
                    .clicked()
                {
                    app.new_doc_transparent = false;
                }
                if ui.color_edit_button_rgb(&mut app.new_doc_bg).changed() {
                    app.new_doc_transparent = false;
                }
            });
            ui.add_space(2.0);
            ui.horizontal(|ui| {
                if ui
                    .small_button("Save as Default")
                    .on_hover_text("Save these document size, resolution, and canvas color settings to Preferences")
                    .clicked()
                {
                    crate::app_defaults::AppDefaults::capture_from_new_doc_draft(app);
                    let _ = app.save_portable_config();
                    app.status = format!(
                        "Saved new document defaults ({})",
                        app.app_defaults.canvas_bg_mode.label()
                    );
                }
                if ui.small_button("Defaults…").clicked() {
                    app.open_preferences_tab(5);
                }
            });

            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "new_document",
                &[
                    DialogButtonSpec::new("Template: Web Hero", Some(0), Some(Key::T), false, false),
                    DialogButtonSpec::new("Cancel", Some(2), Some(Key::N), false, false),
                    DialogButtonSpec::new("Create", Some(0), Some(Key::C), true, true),
                ],
            ) {
                Some(0) => {
                    app.create_template_document(
                        "Web Hero Banner",
                        app.new_doc_width.max(800.0),
                        app.new_doc_height.max(600.0),
                    );
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    let w = app.new_doc_width.max(1.0);
                    let h = app.new_doc_height.max(1.0);
                    let bg = Color32::from_rgb(
                        (app.new_doc_bg[0] * 255.0) as u8,
                        (app.new_doc_bg[1] * 255.0) as u8,
                        (app.new_doc_bg[2] * 255.0) as u8,
                    );
                    app.new_document_with_options(
                        w,
                        h,
                        app.new_doc_dpi,
                        bg,
                        app.new_doc_transparent,
                    );
                    app.clipboard_prefill = None;
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_new_dialog = open && !close_now;
}
