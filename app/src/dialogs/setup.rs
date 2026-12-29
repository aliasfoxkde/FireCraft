use super::{
    DialogButtonSpec, dialog_action_bar, dialog_footer_rule, dialog_header, primary_button,
};
use crate::app::FireCraft;
use crate::constants;
use eframe::egui::{self, Color32, Key, RichText, Vec2};

#[path = "setup/image_size.rs"]
mod image_size;
pub use image_size::image_size_dialog;

/// Staged dialog state: edits live in egui's temp data until the dialog's OK
/// commits them, so Cancel (or the close button) leaves the app untouched.
fn draft_or_init<T: Clone + Send + Sync + 'static>(
    ctx: &egui::Context,
    id: egui::Id,
    live: &T,
) -> T {
    ctx.data(|d| d.get_temp::<T>(id))
        .unwrap_or_else(|| live.clone())
}

fn store_draft<T: Clone + Send + Sync + 'static>(ctx: &egui::Context, id: egui::Id, draft: &T) {
    ctx.data_mut(|d| d.insert_temp(id, draft.clone()));
}

fn clear_draft<T: 'static>(ctx: &egui::Context, id: egui::Id) {
    ctx.data_mut(|d| d.remove::<T>(id));
}

/// The Fireworks CS6 New Document dialog.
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
        .default_width(450.0)
        .movable(true)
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
                            ui.label(RichText::new("Print / Paper (at current DPI)").small().color(p.text_dim));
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

                    ui.label("Resolution:");
                    ui.horizontal(|ui| {
                        ui.add(
                            egui::DragValue::new(&mut app.new_doc_dpi)
                                .speed(1.0)
                                .range(36..=1200),
                        );
                        egui::ComboBox::from_id_salt("new_doc_dpi_preset_combo")
                            .width(108.0)
                            .selected_text(format!("{} ppi", app.new_doc_dpi))
                            .show_ui(ui, |ui| {
                                for &dpi_opt in constants::DPI_PRESETS {
                                    if ui
                                        .selectable_label(
                                            app.new_doc_dpi == dpi_opt,
                                            format!("{dpi_opt} Pixels/Inch"),
                                        )
                                        .clicked()
                                    {
                                        app.new_doc_dpi = dpi_opt;
                                    }
                                }
                            });
                    });
                    ui.label("Pixels/Inch");
                    ui.end_row();
                });
            ui.ctx().data_mut(|d| d.insert_temp(unit_id, unit_idx));

            ui.separator();
            ui.label(RichText::new("Canvas color").strong());
            ui.horizontal(|ui| {
                if ui
                    .radio(
                        !app.new_doc_transparent && app.new_doc_bg == [1.0, 1.0, 1.0],
                        "White",
                    )
                    .clicked()
                {
                    app.new_doc_transparent = false;
                    app.new_doc_bg = [1.0, 1.0, 1.0];
                }
                if ui.radio(app.new_doc_transparent, "Transparent").clicked() {
                    app.new_doc_transparent = true;
                }
                if ui
                    .radio(
                        !app.new_doc_transparent && app.new_doc_bg != [1.0, 1.0, 1.0],
                        "Custom:",
                    )
                    .clicked()
                {
                    app.new_doc_transparent = false;
                }
                if ui.color_edit_button_rgb(&mut app.new_doc_bg).changed() {
                    app.new_doc_transparent = false;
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

/// Canvas Size & Resolution dialog (Modify > Canvas > Canvas Size).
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
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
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

/// HTML Setup dialog (File > HTML Setup…).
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
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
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

/// Page Setup dialog (File > Page Setup…).
fn paint_sheet_preview(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    setup: &crate::app::PageSetupConfig,
    doc_aspect: f32,
    tile_grid: Option<(u32, u32)>,
) {
    let box_size = Vec2::new(178.0, 210.0);
    let (outer, _) = ui.allocate_exact_size(box_size, egui::Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(outer, 4.0, p.well);
    painter.rect_stroke(
        outer,
        4.0,
        egui::Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );

    let (sw, sh) = setup.effective_size_in();
    let pad = 20.0;
    let max_w = (outer.width() - pad * 2.0).max(20.0);
    let max_h = (outer.height() - pad * 2.0 - 18.0).max(20.0);
    let scale = (max_w / sw.max(0.1)).min(max_h / sh.max(0.1));
    let pw = sw * scale;
    let ph = sh * scale;
    let sheet = egui::Rect::from_center_size(
        egui::pos2(outer.center().x, outer.center().y - 6.0),
        Vec2::new(pw, ph),
    );
    painter.rect_filled(
        sheet.translate(Vec2::new(2.0, 3.0)),
        1.0,
        egui::Color32::from_black_alpha(75),
    );
    painter.rect_filled(sheet, 1.0, egui::Color32::WHITE);
    painter.rect_stroke(
        sheet,
        1.0,
        egui::Stroke::new(1.0, egui::Color32::from_gray(120)),
        egui::StrokeKind::Inside,
    );

    if setup.bleed_in > 0.0 {
        let b = (setup.bleed_in * scale).clamp(1.0, 12.0);
        painter.rect_stroke(
            sheet.expand(b),
            0.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(220, 72, 72)),
            egui::StrokeKind::Middle,
        );
    }

    let inner = egui::Rect::from_min_max(
        egui::pos2(
            sheet.left() + setup.margin_left_in * scale,
            sheet.top() + setup.margin_top_in * scale,
        ),
        egui::pos2(
            sheet.right() - setup.margin_right_in * scale,
            sheet.bottom() - setup.margin_bottom_in * scale,
        ),
    );
    if inner.width() > 4.0 && inner.height() > 4.0 {
        painter.rect_stroke(
            inner,
            0.0,
            egui::Stroke::new(1.0, egui::Color32::from_rgb(76, 148, 224)),
            egui::StrokeKind::Inside,
        );
        // Artwork silhouette inside printable region
        let art_rect = if setup.fit_to_page {
            let aw = inner.width().min(inner.height() * doc_aspect.max(0.1));
            let ah = aw / doc_aspect.max(0.1);
            egui::Rect::from_center_size(inner.center(), Vec2::new(aw * 0.96, ah * 0.96))
        } else {
            let f = (setup.scale_pct / 100.0).clamp(0.15, 1.0);
            egui::Rect::from_center_size(
                inner.center(),
                Vec2::new(inner.width() * f, inner.height() * f),
            )
        };
        painter.rect_filled(art_rect, 1.0, p.accent.gamma_multiply(0.32));
        painter.rect_stroke(
            art_rect,
            1.0,
            egui::Stroke::new(1.0, p.accent),
            egui::StrokeKind::Inside,
        );
        if let Some((cols, rows)) = tile_grid {
            let cols = cols.clamp(1, 12);
            let rows = rows.clamp(1, 12);
            for c in 1..cols {
                let x = inner.left() + inner.width() * (c as f32 / cols as f32);
                painter.line_segment(
                    [egui::pos2(x, inner.top()), egui::pos2(x, inner.bottom())],
                    egui::Stroke::new(1.0, egui::Color32::from_gray(45)),
                );
            }
            for r in 1..rows {
                let y = inner.top() + inner.height() * (r as f32 / rows as f32);
                painter.line_segment(
                    [egui::pos2(inner.left(), y), egui::pos2(inner.right(), y)],
                    egui::Stroke::new(1.0, egui::Color32::from_gray(45)),
                );
            }
        }
    }

    if setup.crop_marks {
        let len = 5.0;
        let col = egui::Color32::from_gray(35);
        for (px, py, dx, dy) in [
            (sheet.left(), sheet.top(), -1.0, -1.0),
            (sheet.right(), sheet.top(), 1.0, -1.0),
            (sheet.left(), sheet.bottom(), -1.0, 1.0),
            (sheet.right(), sheet.bottom(), 1.0, 1.0),
        ] {
            painter.line_segment(
                [
                    egui::pos2(px + dx * 2.0, py),
                    egui::pos2(px + dx * (2.0 + len), py),
                ],
                egui::Stroke::new(1.0, col),
            );
            painter.line_segment(
                [
                    egui::pos2(px, py + dy * 2.0),
                    egui::pos2(px, py + dy * (2.0 + len)),
                ],
                egui::Stroke::new(1.0, col),
            );
        }
    }

    let caption = if let Some((cols, rows)) = tile_grid {
        format!("{cols} × {rows} = {} sheets", cols * rows)
    } else {
        format!("{sw:.2} × {sh:.2} in")
    };
    painter.text(
        egui::pos2(outer.center().x, outer.bottom() - 8.0),
        egui::Align2::CENTER_BOTTOM,
        caption,
        egui::FontId::proportional(10.5),
        p.text_dim,
    );
}

/// Page Setup dialog (File > Page Setup…).
pub fn page_setup_dialog(app: &mut FireCraft) {
    if !app.show_page_setup_dialog {
        return;
    }
    let draft_id = egui::Id::unique("page_setup_draft");
    let mut draft = draft_or_init(&app.ctx, draft_id, &app.page_setup);
    let mut open = app.show_page_setup_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let p = app.palette;
    let doc_aspect = {
        let pg = app.doc().page();
        (pg.width / pg.height.max(1.0)).clamp(0.15, 6.0)
    };
    egui::Window::new("Page Setup")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(600.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Page Setup",
                "Paper size, margins, bleed, print marks, and artwork layout. Does not resize the canvas.",
            );
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(365.0);
                    ui.label(RichText::new("PAPER & ORIENTATION").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    egui::Grid::new("page_setup_paper_grid")
                        .num_columns(2)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Paper Size:");
                            egui::ComboBox::from_id_salt("page_setup_paper_combo")
                                .width(220.0)
                                .selected_text(draft.paper.label())
                                .show_ui(ui, |ui| {
                                    for &paper in crate::app::PaperSize::ALL {
                                        if ui
                                            .selectable_label(draft.paper == paper, paper.label())
                                            .clicked()
                                        {
                                            draft.paper = paper;
                                        }
                                    }
                                });
                            ui.end_row();
                            if draft.paper == crate::app::PaperSize::Custom {
                                ui.label("Custom Size:");
                                ui.horizontal(|ui| {
                                    ui.add(
                                        egui::DragValue::new(&mut draft.custom_width_in)
                                            .speed(0.1)
                                            .range(1.0..=100.0)
                                            .prefix("W ")
                                            .suffix(" in"),
                                    );
                                    ui.add(
                                        egui::DragValue::new(&mut draft.custom_height_in)
                                            .speed(0.1)
                                            .range(1.0..=100.0)
                                            .prefix("H ")
                                            .suffix(" in"),
                                    );
                                });
                                ui.end_row();
                            }
                            ui.label("Orientation:");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut draft.landscape, false, "Portrait");
                                ui.radio_value(&mut draft.landscape, true, "Landscape");
                            });
                            ui.end_row();
                            ui.label("Units:");
                            ui.horizontal(|ui| {
                                ui.radio_value(&mut draft.unit, crate::app::PageUnit::Inches, "in");
                                ui.radio_value(
                                    &mut draft.unit,
                                    crate::app::PageUnit::Millimeters,
                                    "mm",
                                );
                                ui.radio_value(
                                    &mut draft.unit,
                                    crate::app::PageUnit::Centimeters,
                                    "cm",
                                );
                            });
                            ui.end_row();
                        });

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("MARGINS & BLEED").small().strong().color(p.text_dim));
                        ui.checkbox(&mut draft.margins_linked, "Link all");
                    });
                    ui.add_space(3.0);
                    let u = draft.unit;
                    let sfx = u.suffix();
                    let spd = match u {
                        crate::app::PageUnit::Inches => 0.05,
                        crate::app::PageUnit::Centimeters => 0.1,
                        crate::app::PageUnit::Millimeters => 0.5,
                    };
                    egui::Grid::new("page_setup_margins_grid")
                        .num_columns(4)
                        .spacing([6.0, 4.0])
                        .show(ui, |ui| {
                            let mut mt = u.inches_to_unit(draft.margin_top_in);
                            let mut mr = u.inches_to_unit(draft.margin_right_in);
                            let mut mb = u.inches_to_unit(draft.margin_bottom_in);
                            let mut ml = u.inches_to_unit(draft.margin_left_in);
                            let max_v = u.inches_to_unit(3.0);
                            ui.label("Top:");
                            let ct = ui
                                .add(egui::DragValue::new(&mut mt).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.label("Right:");
                            let cr = ui
                                .add(egui::DragValue::new(&mut mr).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.end_row();
                            ui.label("Bottom:");
                            let cb = ui
                                .add(egui::DragValue::new(&mut mb).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.label("Left:");
                            let cl = ui
                                .add(egui::DragValue::new(&mut ml).speed(spd).range(0.0..=max_v).suffix(sfx))
                                .changed();
                            ui.end_row();
                            if ct || cr || cb || cl {
                                let changed_val = if ct {
                                    u.to_inches(mt)
                                } else if cr {
                                    u.to_inches(mr)
                                } else if cb {
                                    u.to_inches(mb)
                                } else {
                                    u.to_inches(ml)
                                };
                                if draft.margins_linked {
                                    draft.margin_top_in = changed_val;
                                    draft.margin_right_in = changed_val;
                                    draft.margin_bottom_in = changed_val;
                                    draft.margin_left_in = changed_val;
                                    draft.margin_in = changed_val;
                                } else {
                                    draft.margin_top_in = u.to_inches(mt);
                                    draft.margin_right_in = u.to_inches(mr);
                                    draft.margin_bottom_in = u.to_inches(mb);
                                    draft.margin_left_in = u.to_inches(ml);
                                    draft.margin_in = draft.margin_top_in;
                                }
                            }
                        });
                    ui.horizontal(|ui| {
                        ui.label("Bleed:");
                        let mut bleed = u.inches_to_unit(draft.bleed_in);
                        if ui
                            .add(
                                egui::DragValue::new(&mut bleed)
                                    .speed(spd)
                                    .range(0.0..=u.inches_to_unit(1.0))
                                    .suffix(sfx),
                            )
                            .changed()
                        {
                            draft.bleed_in = u.to_inches(bleed);
                        }
                    });

                    ui.add_space(8.0);
                    ui.label(RichText::new("SCALING & MARKS").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    ui.checkbox(&mut draft.fit_to_page, "Fit Artwork to Page");
                    if !draft.fit_to_page {
                        ui.horizontal(|ui| {
                            ui.label("Scale:");
                            ui.add(
                                egui::DragValue::new(&mut draft.scale_pct)
                                    .speed(1.0)
                                    .range(10.0..=400.0)
                                    .suffix("%"),
                            );
                        });
                    }
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut draft.center_horizontal, "Center H");
                        ui.checkbox(&mut draft.center_vertical, "Center V");
                        ui.checkbox(&mut draft.print_background, "Background");
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut draft.crop_marks, "Crop marks");
                        ui.checkbox(&mut draft.registration_marks, "Registration");
                        ui.checkbox(&mut draft.color_bars, "Color bars");
                    });
                    ui.horizontal(|ui| {
                        ui.checkbox(&mut draft.page_info_label, "Page info label");
                        ui.checkbox(
                            &mut draft.print_guides_slices,
                            "Print Guides & Slice Overlays",
                        );
                    });
                });

                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("PREVIEW").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    paint_sheet_preview(ui, p, &draft, doc_aspect, None);
                    let (pw, ph) = draft.printable_size_in();
                    ui.label(
                        RichText::new(format!("Printable: {pw:.2} × {ph:.2} in"))
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "page_setup",
                &[
                    DialogButtonSpec::new("Print…", Some(0), Some(Key::P), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("OK", Some(0), Some(Key::O), true, true),
                ],
            ) {
                Some(0) => {
                    app.page_setup = draft.clone();
                    app.open_print_dialog();
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    app.page_setup = draft.clone();
                    app.status = format!("Page Setup updated ({})", draft.paper.label());
                    close_now = true;
                }
                _ => {}
            }
        });
    app.show_page_setup_dialog = open && !close_now;
    if app.show_page_setup_dialog {
        store_draft(&app.ctx, draft_id, &draft);
    } else {
        clear_draft::<crate::app::PageSetupConfig>(&app.ctx, draft_id);
    }
}

/// Full Print dialog (File > Print…, Ctrl+P): printer selection, copies, page
/// range, color mode, duplex, quality, and multi-sheet poster tiling.
pub fn print_dialog(app: &mut FireCraft) {
    if !app.show_print_dialog {
        return;
    }
    let mut open = app.show_print_dialog;
    let mut close_now = app.ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut do_print = false;
    let mut open_page_setup = false;
    let mut refresh_printers = false;
    let mut open_printer_props = false;
    let p = app.palette;
    let page_count = app.doc().pages.len().max(1);
    let doc_aspect = {
        let pg = app.doc().page();
        (pg.width / pg.height.max(1.0)).clamp(0.15, 6.0)
    };
    let printers = app.installed_printers.clone();

    egui::Window::new("Print")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(620.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Print",
                "Configure printer, color, double-sided output, page range, or multi-sheet poster tiling.",
            );
            ui.horizontal(|ui| {
                ui.vertical(|ui| {
                    ui.set_min_width(385.0);
                    ui.label(RichText::new("PRINTER & COPIES").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    egui::Grid::new("print_dialog_main_grid")
                        .num_columns(2)
                        .spacing([10.0, 5.0])
                        .show(ui, |ui| {
                            ui.label("Printer:");
                            ui.horizontal(|ui| {
                                egui::ComboBox::from_id_salt("print_printer_combo")
                                    .width(210.0)
                                    .selected_text(app.print_config.printer_name.as_str())
                                    .show_ui(ui, |ui| {
                                        for name in &printers {
                                            if ui
                                                .selectable_label(
                                                    app.print_config.printer_name == *name,
                                                    name,
                                                )
                                                .clicked()
                                            {
                                                app.print_config.printer_name = name.clone();
                                            }
                                        }
                                    });
                                if ui.small_button("Refresh").clicked() {
                                    refresh_printers = true;
                                }
                                if ui
                                    .small_button("Properties…")
                                    .on_hover_text(
                                        "Open native OS printer preferences (paper type, tray, ICC profile, borderless, driver options)",
                                    )
                                    .clicked()
                                {
                                    open_printer_props = true;
                                }
                            });
                            ui.end_row();
                            ui.label("Copies:");
                            ui.horizontal(|ui| {
                                ui.add(
                                    egui::DragValue::new(&mut app.print_config.copies)
                                        .range(1..=99),
                                );
                                ui.checkbox(&mut app.print_config.collate, "Collate");
                            });
                            ui.end_row();
                            ui.label("Pages:");
                            ui.horizontal(|ui| {
                                ui.radio_value(
                                    &mut app.print_config.page_range,
                                    crate::app::PrintPageRange::Current,
                                    "Current",
                                );
                                ui.radio_value(
                                    &mut app.print_config.page_range,
                                    crate::app::PrintPageRange::All,
                                    format!("All ({page_count})"),
                                );
                                ui.radio_value(
                                    &mut app.print_config.page_range,
                                    crate::app::PrintPageRange::Custom,
                                    "Range",
                                );
                            });
                            ui.end_row();
                            if app.print_config.page_range == crate::app::PrintPageRange::Custom {
                                ui.label("Page Range:");
                                ui.add(
                                    egui::TextEdit::singleline(&mut app.print_config.custom_pages)
                                        .desired_width(140.0)
                                        .hint_text("e.g. 1-3, 5"),
                                );
                                ui.end_row();
                            }
                            ui.label("Color:");
                            egui::ComboBox::from_id_salt("print_color_combo")
                                .width(210.0)
                                .selected_text(app.print_config.color_mode.label())
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        crate::app::PrintColorMode::Color,
                                        crate::app::PrintColorMode::Grayscale,
                                        crate::app::PrintColorMode::BlackAndWhite,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.print_config.color_mode == mode,
                                                mode.label(),
                                            )
                                            .clicked()
                                        {
                                            app.print_config.color_mode = mode;
                                        }
                                    }
                                });
                            ui.end_row();
                            ui.label("Double-Sided:");
                            egui::ComboBox::from_id_salt("print_duplex_combo")
                                .width(210.0)
                                .selected_text(app.print_config.duplex.label())
                                .show_ui(ui, |ui| {
                                    for mode in [
                                        crate::app::PrintDuplexMode::Simplex,
                                        crate::app::PrintDuplexMode::LongEdge,
                                        crate::app::PrintDuplexMode::ShortEdge,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.print_config.duplex == mode,
                                                mode.label(),
                                            )
                                            .clicked()
                                        {
                                            app.print_config.duplex = mode;
                                        }
                                    }
                                });
                            ui.end_row();
                            ui.label("Quality:");
                            egui::ComboBox::from_id_salt("print_quality_combo")
                                .width(210.0)
                                .selected_text(app.print_config.quality.label())
                                .show_ui(ui, |ui| {
                                    for q in [
                                        crate::app::PrintQuality::Draft150,
                                        crate::app::PrintQuality::Normal300,
                                        crate::app::PrintQuality::High600,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.print_config.quality == q,
                                                q.label(),
                                            )
                                            .clicked()
                                        {
                                            app.print_config.quality = q;
                                        }
                                    }
                                });
                            ui.end_row();
                        });

                    ui.add_space(8.0);
                    ui.label(
                        RichText::new("MULTI-SHEET / POSTER TILING")
                            .small()
                            .strong()
                            .color(p.text_dim),
                    );
                    ui.add_space(3.0);
                    ui.checkbox(
                        &mut app.print_config.tile_enabled,
                        "Tile large artwork across multiple sheets of paper",
                    );
                    if app.print_config.tile_enabled {
                        ui.horizontal(|ui| {
                            ui.label("Columns:");
                            ui.add(
                                egui::DragValue::new(&mut app.print_config.tile_cols)
                                    .range(1..=12),
                            );
                            ui.label("Rows:");
                            ui.add(
                                egui::DragValue::new(&mut app.print_config.tile_rows)
                                    .range(1..=12),
                            );
                            ui.label("Overlap:");
                            ui.add(
                                egui::DragValue::new(&mut app.print_config.tile_overlap_in)
                                    .speed(0.05)
                                    .range(0.0..=1.0)
                                    .suffix(" in"),
                            );
                        });
                        ui.horizontal(|ui| {
                            ui.checkbox(&mut app.print_config.tile_cut_marks, "Cut marks");
                            ui.checkbox(&mut app.print_config.tile_labels, "Tile labels (R/C)");
                        });
                    }
                });

                ui.add_space(10.0);
                ui.vertical(|ui| {
                    ui.label(RichText::new("SHEET PREVIEW").small().strong().color(p.text_dim));
                    ui.add_space(3.0);
                    let tile_grid = app
                        .print_config
                        .tile_enabled
                        .then_some((app.print_config.tile_cols, app.print_config.tile_rows));
                    paint_sheet_preview(ui, p, &app.page_setup, doc_aspect, tile_grid);
                    ui.label(
                        RichText::new(app.page_setup.paper.label())
                            .small()
                            .color(p.text_dim),
                    );
                });
            });
            dialog_footer_rule(ui, p);
            match dialog_action_bar(
                ui,
                p,
                "print_dialog",
                &[
                    DialogButtonSpec::new("Page Setup…", Some(0), Some(Key::S), false, false),
                    DialogButtonSpec::new("Cancel", Some(0), Some(Key::C), false, false),
                    DialogButtonSpec::new("Print", Some(0), Some(Key::P), true, true),
                ],
            ) {
                Some(0) => {
                    open_page_setup = true;
                    close_now = true;
                }
                Some(1) => {
                    close_now = true;
                }
                Some(2) => {
                    do_print = true;
                    close_now = true;
                }
                _ => {}
            }
        });

    if refresh_printers {
        app.refresh_installed_printers();
    }
    if open_printer_props {
        open_system_printer_properties(app);
    }
    if open_page_setup {
        app.show_page_setup_dialog = true;
    }
    if do_print {
        app.print_document();
    }
    app.show_print_dialog = open && !close_now;
}

/// Opens the native OS printer preferences dialog for the currently selected
/// printer (paper type, tray, borderless, ICC color profile, driver options).
fn open_system_printer_properties(app: &mut FireCraft) {
    let printer = app.print_config.printer_name.trim().to_string();
    #[cfg(target_os = "windows")]
    {
        let use_specific = !printer.is_empty()
            && !printer.eq_ignore_ascii_case("Default")
            && !printer.eq_ignore_ascii_case("System Default");
        let spawned = if use_specific {
            std::process::Command::new("rundll32.exe")
                .args(["printui.dll,PrintUIEntry", "/e", "/n", &printer])
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
        } else {
            std::process::Command::new("control.exe")
                .arg("printers")
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn()
        };
        app.status = match spawned {
            Ok(_) if use_specific => format!("Opened Printer Properties for '{printer}'"),
            Ok(_) => "Opened Windows Printers & Scanners settings".to_string(),
            Err(err) => format!("Could not open Printer Properties: {err}"),
        };
    }
    #[cfg(target_os = "linux")]
    {
        let _ = printer;
        let spawned = std::process::Command::new("system-config-printer")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .or_else(|_| {
                std::process::Command::new("xdg-open")
                    .arg("http://localhost:631/printers")
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .spawn()
            });
        app.status = match spawned {
            Ok(_) => "Opened system printer settings".to_string(),
            Err(err) => format!("Could not open system printer settings: {err}"),
        };
    }
    #[cfg(target_os = "macos")]
    {
        let _ = printer;
        let spawned = std::process::Command::new("open")
            .arg("/System/Library/PreferencePanes/PrintAndScan.prefPane")
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn();
        app.status = match spawned {
            Ok(_) => "Opened macOS Printers & Scanners settings".to_string(),
            Err(err) => format!("Could not open Printers & Scanners: {err}"),
        };
    }
    #[cfg(target_arch = "wasm32")]
    {
        let _ = printer;
        app.status =
            "Click Print to open your browser's native Print dialog for driver & printer properties"
                .to_string();
    }
}

/// Image Size dialog (Modify > Canvas > Image Size…): scales objects proportionally and
/// optionally resamples bitmaps.
pub fn preferences_dialog(app: &mut FireCraft) {
    if !app.show_preferences_dialog {
        return;
    }
    let mut open = app.show_preferences_dialog;
    let mut close_now = false;
    let p = app.palette;
    egui::Window::new("Preferences")
        .open(&mut open)
        .collapsible(false)
        .resizable(true)
        .movable(true)
        .default_width(540.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&app.ctx.clone(), |ui| {
            dialog_header(
                ui,
                p,
                "Preferences",
                "Global workspace appearance, snapping, grid, rulers, and JSON config export/import.",
            );
            // Category tabs
            ui.horizontal(|ui| {
                for (idx, lbl) in [
                    (0, "General"),
                    (1, "Snapping"),
                    (2, "Grid"),
                    (3, "Rulers & Guides"),
                    (4, "Import / Export"),
                ] {
                    if ui.selectable_label(app.prefs_tab == idx, lbl).clicked() {
                        app.prefs_tab = idx;
                        if idx == 4 {
                            app.prefs_import_json = app.export_preferences_json();
                        }
                    }
                }
            });
            ui.separator();
            ui.add_space(4.0);

            match app.prefs_tab {
                1 => {
                    // Snapping tab
                    ui.checkbox(&mut app.prefs_draft_snap_grid, "Snap to Grid");
                    ui.checkbox(&mut app.prefs_draft_snap_guides, "Snap to Guides");
                    ui.checkbox(
                        &mut app.prefs_draft_snap_objects,
                        "Smart Guides (Snap to Objects)",
                    );
                    ui.checkbox(
                        &mut app.snap_to_canvas_center,
                        "Snap to Canvas Center & Edges",
                    );
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Snap Tolerance:");
                        ui.add(
                            egui::Slider::new(&mut app.snap_tolerance, 1.0..=24.0)
                                .suffix(" px"),
                        );
                    });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Enable All Snapping").clicked() {
                            app.prefs_draft_snap_grid = true;
                            app.prefs_draft_snap_guides = true;
                            app.prefs_draft_snap_objects = true;
                            app.snap_to_canvas_center = true;
                        }
                        if ui.button("Disable All Snapping").clicked() {
                            app.prefs_draft_snap_grid = false;
                            app.prefs_draft_snap_guides = false;
                            app.prefs_draft_snap_objects = false;
                            app.snap_to_canvas_center = false;
                        }
                    });
                }
                2 => {
                    // Grid tab
                    ui.checkbox(&mut app.show_grid, "Show Document Grid");
                    ui.checkbox(&mut app.prefs_draft_snap_grid, "Snap to Grid");
                    ui.add_space(6.0);
                    ui.horizontal(|ui| {
                        ui.label("Grid Spacing:");
                        ui.add(
                            egui::DragValue::new(&mut app.prefs_draft_grid)
                                .speed(1.0)
                                .range(2.0..=256.0)
                                .suffix(" px"),
                        );
                        ui.label("Subdivisions:");
                        ui.add(
                            egui::DragValue::new(&mut app.prefs_draft_grid_subdiv)
                                .speed(1.0)
                                .range(1..=16),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.label(RichText::new("Presets:").small().color(p.text_dim));
                        for sz in [8.0_f32, 10.0, 16.0, 20.0, 32.0, 64.0] {
                            if ui
                                .selectable_label(
                                    (app.prefs_draft_grid - sz).abs() < 0.5,
                                    format!("{sz:.0}px"),
                                )
                                .clicked()
                            {
                                app.prefs_draft_grid = sz;
                            }
                        }
                    });
                }
                3 => {
                    // Rulers & Guides tab
                    ui.checkbox(&mut app.show_rulers, "Show Rulers");
                    ui.checkbox(&mut app.show_guides, "Show Guides");
                    ui.checkbox(&mut app.prefs_draft_snap_guides, "Snap to Guides");
                    ui.add_space(6.0);
                    let (vc, hc) = {
                        let pg = app.doc().page();
                        (pg.guides_v.len(), pg.guides_h.len())
                    };
                    ui.label(
                        RichText::new(format!("Active page guides: {vc} vertical, {hc} horizontal"))
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Add Center Crosshair Guides").clicked() {
                            let pg = app.doc_mut().page_mut();
                            let cx = pg.width * 0.5;
                            let cy = pg.height * 0.5;
                            if !pg.guides_v.iter().any(|g| (*g - cx).abs() < 0.5) {
                                pg.guides_v.push(cx);
                            }
                            if !pg.guides_h.iter().any(|g| (*g - cy).abs() < 0.5) {
                                pg.guides_h.push(cy);
                            }
                            app.show_guides = true;
                        }
                        if ui.button("Clear All Guides").clicked() {
                            let pg = app.doc_mut().page_mut();
                            pg.guides_v.clear();
                            pg.guides_h.clear();
                        }
                    });
                }
                4 => {
                    // Import / Export & Portable FireCraft.config tab
                    let cfg_loc = app.portable_config_location();
                    egui::Frame::new()
                        .fill(p.panel_alt)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(8, 5))
                        .show(ui, |ui| {
                            ui.horizontal(|ui| {
                                ui.label(
                                    RichText::new("Portable Config:")
                                        .small()
                                        .strong()
                                        .color(p.accent),
                                );
                                ui.label(
                                    RichText::new(&cfg_loc)
                                        .small()
                                        .monospace()
                                        .color(p.text),
                                );
                            });
                            ui.horizontal(|ui| {
                                if ui.small_button("Save FireCraft.config").clicked() {
                                    match app.save_portable_config() {
                                        Ok(loc) => {
                                            app.status = format!("Saved {loc}");
                                        }
                                        Err(e) => {
                                            app.status = e;
                                        }
                                    }
                                }
                                if ui.small_button("Reload").clicked() {
                                    app.bootstrap_portable_config();
                                    app.prefs_import_json = app.export_preferences_json();
                                    app.status = "Reloaded FireCraft.config".to_string();
                                }
                                if ui
                                    .small_button("Delete & Reset")
                                    .on_hover_text(
                                        "Delete FireCraft.config and regenerate clean defaults",
                                    )
                                    .clicked()
                                {
                                    match app.delete_and_reset_portable_config() {
                                        Ok(loc) => {
                                            app.status =
                                                format!("Deleted and regenerated {loc}");
                                        }
                                        Err(e) => {
                                            app.status = e;
                                        }
                                    }
                                }
                            });
                        });
                    ui.add_space(4.0);
                    ui.label(
                        RichText::new("Export your FireCraft preferences as JSON or paste a saved JSON config to apply it globally.")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.add_space(4.0);
                    egui::ScrollArea::vertical()
                        .id_salt("prefs_json_scroll")
                        .max_height(140.0)
                        .show(ui, |ui| {
                            ui.add(
                                egui::TextEdit::multiline(&mut app.prefs_import_json)
                                    .font(egui::FontId::monospace(11.0))
                                    .desired_rows(8)
                                    .desired_width(f32::INFINITY)
                                    .code_editor(),
                            );
                        });
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Refresh Snapshot").clicked() {
                            app.prefs_import_json = app.export_preferences_json();
                        }
                        if ui.button("Copy JSON").clicked() {
                            let json = app.export_preferences_json();
                            app.prefs_import_json = json.clone();
                            app.ctx.copy_text(json);
                            app.status = "Copied preferences JSON to clipboard".to_string();
                        }
                        if ui.button("Import / Apply JSON").clicked() {
                            let raw = app.prefs_import_json.clone();
                            match app.import_preferences_json(&raw) {
                                Ok(()) => {
                                    let _ = app.save_portable_config();
                                    app.status = "Applied & saved imported preferences".to_string();
                                }
                                Err(err) => {
                                    app.status = format!("Preferences import failed: {err}");
                                }
                            }
                        }
                    });
                }
                _ => {
                    // General tab
                    egui::Grid::new("prefs_grid")
                        .num_columns(2)
                        .spacing([12.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("UI Theme:");
                            egui::ComboBox::from_id_salt("prefs_theme_combo")
                                .width(180.0)
                                .selected_text(app.prefs_draft_theme.label())
                                .show_ui(ui, |ui| {
                                    // Custom is not a picker option: it is
                                    // reached by applying a tweaked palette in
                                    // the Customize Theme dialog.
                                    for mode in [
                                        crate::theme::ThemeMode::Dark,
                                        crate::theme::ThemeMode::Light,
                                        crate::theme::ThemeMode::System,
                                    ] {
                                        if ui
                                            .selectable_label(
                                                app.prefs_draft_theme == mode,
                                                mode.label(),
                                            )
                                            .clicked()
                                        {
                                            app.prefs_draft_theme = mode;
                                        }
                                    }
                                });
                            ui.end_row();
                        });
                    ui.add_space(6.0);
                    ui.checkbox(
                        &mut app.prefs_draft_align_canvas,
                        "Align Selection Relative to Canvas",
                    );
                    ui.checkbox(&mut app.infinite_canvas, "Infinite Canvas (Show All)");
                    ui.checkbox(&mut app.show_edges, "Show Selection Edges (Ctrl+H)");
                    ui.checkbox(&mut app.show_tooltips, "Show Hover Tooltips");
                    ui.add_space(4.0);
                    ui.horizontal(|ui| {
                        if ui.button("Customize Theme Colors…").clicked() {
                            app.show_custom_theme_dialog = true;
                        }
                        if ui.button("Reset All Defaults").clicked() {
                            app.reset_preferences_defaults();
                        }
                    });
                }
            }

            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close_now = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "OK") {
                        app.set_theme(app.prefs_draft_theme);
                        app.grid_size = app.prefs_draft_grid.clamp(2.0, 256.0);
                        app.grid_subdivisions = app.prefs_draft_grid_subdiv.clamp(1, 16);
                        app.snap_to_grid = app.prefs_draft_snap_grid;
                        app.snap_to_guides = app.prefs_draft_snap_guides;
                        app.snap_to_objects = app.prefs_draft_snap_objects;
                        app.align_to_canvas = app.prefs_draft_align_canvas;
                        let _ = app.save_portable_config();
                        app.status = "Preferences saved to FireCraft.config".to_string();
                        close_now = true;
                    }
                });
            });
        });
    app.show_preferences_dialog = open && !close_now;
}

/// Interactive Image Preview dialog (File > Image Preview… / Ctrl+Shift+X).
pub fn image_preview_dialog(app: &mut FireCraft) {
    if !app.show_image_preview_dialog {
        return;
    }
    let mut open = app.show_image_preview_dialog;
    let mut close_now = false;
    let p = app.palette;
    let ctx = app.ctx.clone();
    egui::Window::new("Image Preview")
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .movable(true)
        .default_width(640.0)
        .movable(true)
        .pivot(egui::Align2::CENTER_CENTER)
        .default_pos(app.ctx.content_rect().center())
        .show(&ctx, |ui| {
            dialog_header(
                ui,
                p,
                "Image Preview & Export Settings",
                "Configure optimization format, quality, and export scale with live visual preview.",
            );
            let doc_w = app.doc().width.max(1.0);
            let doc_h = app.doc().height.max(1.0);
            let out_w = (doc_w * app.preview_draft_scale / 100.0).round().max(1.0) as u32;
            let out_h = (doc_h * app.preview_draft_scale / 100.0).round().max(1.0) as u32;

            // Build or reuse cached live raster preview texture for this dialog.
            let cache_key = (
                app.active_session,
                app.session().undo.len(),
                app.doc().page().layers.len(),
                app.doc()
                    .page()
                    .layers
                    .iter()
                    .map(|l| l.objects.len())
                    .sum::<usize>(),
                app.preview_draft_format.clone(),
                app.preview_draft_quality,
            );
            let key_id = egui::Id::unique("firecraft_img_preview_key");
            let tex_id = egui::Id::unique("firecraft_img_preview_tex");
            let needs_rebuild = ctx.data(|d| {
                d.get_temp::<(usize, usize, usize, usize, String, u8)>(key_id)
                    .as_ref()
                    != Some(&cache_key)
                    || d.get_temp::<egui::TextureHandle>(tex_id).is_none()
            });
            if needs_rebuild {
                let rgba = crate::formats::rasterize(app.doc());
                let (rw, rh) = rgba.dimensions();
                let color_img = egui::ColorImage::from_rgba_unmultiplied(
                    [rw as usize, rh as usize],
                    rgba.as_raw(),
                );
                let handle = ctx.load_texture(
                    "firecraft_image_preview_live",
                    color_img,
                    egui::TextureOptions::LINEAR,
                );
                ctx.data_mut(|d| {
                    d.insert_temp(key_id, cache_key);
                    d.insert_temp(tex_id, handle);
                });
            }
            let preview_handle = ctx.data(|d| d.get_temp::<egui::TextureHandle>(tex_id));

            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(14.0, 6.0);
                // Left column: Export controls & metrics
                ui.vertical(|ui| {
                    ui.set_min_width(245.0);
                    ui.set_max_width(245.0);
                    egui::Grid::new("image_preview_grid")
                        .num_columns(2)
                        .spacing([10.0, 8.0])
                        .show(ui, |ui| {
                            ui.label("Format:");
                            egui::ComboBox::from_id_salt("img_preview_format_combo")
                                .width(142.0)
                                .selected_text(&app.preview_draft_format)
                                .show_ui(ui, |ui| {
                                    for fmt in
                                        ["PNG32", "PNG24", "PNG8", "JPEG", "GIF", "WebP", "SVG"]
                                    {
                                        if ui
                                            .selectable_label(app.preview_draft_format == fmt, fmt)
                                            .clicked()
                                        {
                                            app.preview_draft_format = fmt.to_string();
                                        }
                                    }
                                });
                            ui.end_row();
                            ui.label("Quality:");
                            ui.add(
                                egui::Slider::new(&mut app.preview_draft_quality, 1..=100)
                                    .suffix("%"),
                            );
                            ui.end_row();
                            ui.label("Export Scale:");
                            ui.add(
                                egui::DragValue::new(&mut app.preview_draft_scale)
                                    .speed(1.0)
                                    .range(10.0..=400.0)
                                    .suffix("%"),
                            );
                            ui.end_row();
                        });
                    let est_kb = app.estimated_export_kb();
                    ui.add_space(10.0);
                    egui::Frame::new()
                        .fill(p.well)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(8, 6))
                        .show(ui, |ui| {
                            ui.set_min_width(226.0);
                            ui.label(
                                RichText::new(format!("Output: {out_w} × {out_h} px"))
                                    .small()
                                    .strong()
                                    .color(p.text),
                            );
                            ui.label(
                                RichText::new(format!(
                                    "Estimated Size ({}, {}%): ~{} KB",
                                    app.preview_draft_format, app.preview_draft_quality, est_kb
                                ))
                                .small()
                                .color(p.text_dim),
                            );
                        });
                });

                // Right column: Live CS6 visual preview pane over checkerboard
                ui.vertical(|ui| {
                    let preview_box = Vec2::new(340.0, 220.0);
                    egui::Frame::new()
                        .fill(p.well)
                        .stroke(egui::Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::same(6))
                        .show(ui, |ui| {
                            let (rect, _resp) =
                                ui.allocate_exact_size(preview_box, egui::Sense::hover());
                            // Draw transparency checkerboard behind preview
                            let tile = 8.0_f32;
                            let painter = ui.painter().with_clip_rect(rect);
                            let cols = (rect.width() / tile).ceil() as usize;
                            let rows = (rect.height() / tile).ceil() as usize;
                            for r in 0..rows {
                                for c in 0..cols {
                                    let col = if (r + c).is_multiple_of(2) {
                                        Color32::from_gray(58)
                                    } else {
                                        Color32::from_gray(44)
                                    };
                                    let cell = egui::Rect::from_min_size(
                                        egui::pos2(
                                            rect.left() + c as f32 * tile,
                                            rect.top() + r as f32 * tile,
                                        ),
                                        Vec2::splat(tile),
                                    );
                                    painter.rect_filled(cell, 0.0, col);
                                }
                            }
                            if let Some(handle) = &preview_handle {
                                let scale = (rect.width() / doc_w)
                                    .min(rect.height() / doc_h)
                                    .min(1.0);
                                let disp = Vec2::new(doc_w * scale, doc_h * scale);
                                let img_rect = egui::Rect::from_center_size(rect.center(), disp);
                                painter.image(
                                    handle.id(),
                                    img_rect,
                                    egui::Rect::from_min_max(
                                        egui::pos2(0.0, 0.0),
                                        egui::pos2(1.0, 1.0),
                                    ),
                                    Color32::WHITE,
                                );
                            }
                        });
                    ui.label(
                        RichText::new(format!(
                            "Live Preview · {} ({}%)",
                            app.preview_draft_format, app.preview_draft_quality
                        ))
                        .small()
                        .color(p.text_dim),
                    );
                });
            });
            dialog_footer_rule(ui, p);
            ui.horizontal(|ui| {
                if ui.button("Cancel").clicked() {
                    close_now = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if primary_button(ui, p, "Export…") {
                        app.doc_mut().optimize.format = app.preview_draft_format.clone();
                        app.doc_mut().optimize.quality = app.preview_draft_quality;
                        app.begin_file_dialog(crate::app::FileMode::Export);
                        close_now = true;
                    }
                    if ui.button("Apply").clicked() {
                        app.doc_mut().optimize.format = app.preview_draft_format.clone();
                        app.doc_mut().optimize.quality = app.preview_draft_quality;
                        app.view_mode = crate::app::CanvasViewMode::TwoUp;
                        app.status = format!(
                            "Image Preview updated ({} @ {}%)",
                            app.doc().optimize.format,
                            app.doc().optimize.quality
                        );
                        close_now = true;
                    }
                });
            });
        });
    app.show_image_preview_dialog = open && !close_now;
}

#[cfg(test)]
mod tests {
    use super::{html_setup_dialog, page_setup_dialog};
    use crate::app::FireCraft;
    use eframe::egui::{self, Vec2};

    fn press_key(app: &mut FireCraft, key: egui::Key) {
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
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let ctx = app.ctx.clone();
        let mut output = ctx.run_ui(input, |_| match key {
            egui::Key::Escape if app.show_html_setup_dialog => html_setup_dialog(app),
            egui::Key::Escape if app.show_page_setup_dialog => page_setup_dialog(app),
            _ => html_setup_dialog(app),
        });
        output.textures_delta.clear();
    }

    #[test]
    fn escape_closes_html_setup_without_changing_export_preferences() {
        let mut app = FireCraft::new(None);
        let original = app.html_setup.clone();
        app.show_html_setup_dialog = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.show_html_setup_dialog);
        assert_eq!(app.html_setup.style, original.style);
        assert_eq!(app.html_setup.extension, original.extension);
        assert_eq!(app.html_setup.include_slices, original.include_slices);
        assert_eq!(app.html_setup.center_in_browser, original.center_in_browser);
        assert_eq!(
            app.html_setup.include_viewport_meta,
            original.include_viewport_meta
        );
        assert_eq!(app.html_setup.export_doc_bg, original.export_doc_bg);
    }

    #[test]
    fn escape_closes_page_setup_without_changing_print_preferences() {
        let mut app = FireCraft::new(None);
        let original = app.page_setup.clone();
        app.show_page_setup_dialog = true;

        press_key(&mut app, egui::Key::Escape);

        assert!(!app.show_page_setup_dialog);
        assert_eq!(app.page_setup.paper, original.paper);
        assert_eq!(app.page_setup.landscape, original.landscape);
        assert_eq!(app.page_setup.margin_in, original.margin_in);
        assert_eq!(app.page_setup.fit_to_page, original.fit_to_page);
        assert_eq!(app.page_setup.scale_pct, original.scale_pct);
        assert_eq!(
            app.page_setup.print_guides_slices,
            original.print_guides_slices
        );
    }

    #[test]
    fn staged_drafts_shadow_live_settings_until_cleared() {
        let ctx = egui::Context::default();
        let id = egui::Id::unique("staged_draft_test");
        let live = crate::app::PageSetupConfig::default();

        let mut draft = super::draft_or_init(&ctx, id, &live);
        assert_eq!(draft.margin_in, live.margin_in);
        draft.margin_in = 2.0;
        super::store_draft(&ctx, id, &draft);

        // The next frame reads the staged value; the live settings are untouched.
        assert_eq!(super::draft_or_init(&ctx, id, &live).margin_in, 2.0);
        assert_eq!(live.margin_in, 0.5);

        // Cancel/close discards the draft.
        super::clear_draft::<crate::app::PageSetupConfig>(&ctx, id);
        assert_eq!(super::draft_or_init(&ctx, id, &live).margin_in, 0.5);
    }

    #[test]
    fn dialog_action_bar_supports_arrow_navigation_and_mnemonic_hotkeys() {
        let mut app = FireCraft::new(None);
        app.show_html_setup_dialog = true;
        // ArrowRight moves focus from Preview (0) -> Cancel (1), then Enter closes without OK status.
        press_key(&mut app, egui::Key::ArrowRight);
        assert!(app.show_html_setup_dialog);
        press_key(&mut app, egui::Key::Enter);
        assert!(!app.show_html_setup_dialog);

        // Plain mnemonic 'O' triggers OK.
        app.show_html_setup_dialog = true;
        press_key(&mut app, egui::Key::O);
        assert!(!app.show_html_setup_dialog);
        assert_eq!(app.status, "Updated HTML Setup options");
    }
}
