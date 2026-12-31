//! Color mixer panel: stroke/fill swatches with HSV wheel and hex entry.

use super::*;

pub(super) fn color_mixer_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    egui::ScrollArea::vertical()
        .id_salt("color_mixer_scroll")
        .auto_shrink([false, false])
        .max_height(ui.available_height())
        .show(ui, |ui| {
            color_mixer_panel_inner(ui, app, p);
        });
}

fn color_mixer_panel_inner(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let target_id = ui.make_persistent_id("color_mixer_target_fill");
    let hex_mode_id = ui.make_persistent_id("color_mixer_hex_mode");
    let mut target_fill = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(target_id).unwrap_or(true));
    let mut hex_mode = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(hex_mode_id).unwrap_or(false));

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
        // Left column: Stroke swatch, Fill swatch, and CS6 Default / None / Swap controls
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 4.0);
            let stroke_frame = egui::Frame::new()
                .fill(if !target_fill {
                    p.selection.gamma_multiply(0.22)
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(if !target_fill {
                    Stroke::new(1.0, p.accent)
                } else {
                    Stroke::NONE
                })
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(3, 2));
            stroke_frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ic_r, ic_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    icons::draw(
                        ui.painter(),
                        ic_r.shrink(1.0),
                        icons::Icon::Pencil,
                        p.text_dim,
                        1.1,
                    );
                    if ic_resp.on_hover_text("Edit Stroke Color").clicked() {
                        target_fill = false;
                    }
                    let mut stroke_c = app.stroke;
                    if cs6_color_button(ui, "mixer_stroke_swatch", p, &mut stroke_c, None) {
                        target_fill = false;
                        app.stroke = stroke_c;
                        app.set_selected_stroke(Some(stroke_c));
                    }
                    let st_hex_id = ui.make_persistent_id("mixer_stroke_hex");
                    let mut st_hex = ui
                        .ctx()
                        .data(|d| d.get_temp::<String>(st_hex_id))
                        .unwrap_or_else(|| colors::hex_of(app.stroke));
                    let st_resp = ui.add(
                        egui::TextEdit::singleline(&mut st_hex)
                            .desired_width(62.0)
                            .font(FontId::monospace(10.5)),
                    );
                    if st_resp.changed() {
                        if let Some(c) = colors::from_hex(&st_hex) {
                            target_fill = false;
                            app.stroke = c;
                            app.set_selected_stroke(Some(c));
                        }
                        ui.ctx().data_mut(|d| d.insert_temp(st_hex_id, st_hex));
                    } else if !st_resp.has_focus() {
                        ui.ctx().data_mut(|d| d.remove::<String>(st_hex_id));
                    }
                });
            });

            let fill_frame = egui::Frame::new()
                .fill(if target_fill {
                    p.selection.gamma_multiply(0.22)
                } else {
                    Color32::TRANSPARENT
                })
                .stroke(if target_fill {
                    Stroke::new(1.0, p.accent)
                } else {
                    Stroke::NONE
                })
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(3, 2));
            fill_frame.show(ui, |ui| {
                ui.horizontal(|ui| {
                    let (ic_r, ic_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                    icons::draw(
                        ui.painter(),
                        ic_r.shrink(1.0),
                        icons::Icon::Fill,
                        p.text_dim,
                        1.1,
                    );
                    if ic_resp.on_hover_text("Edit Fill Color").clicked() {
                        target_fill = true;
                    }
                    let mut fill_c = app.fill;
                    if cs6_color_button(ui, "mixer_fill_swatch", p, &mut fill_c, None) {
                        target_fill = true;
                        app.fill = fill_c;
                        app.set_selected_fill(Some(fill_c));
                    }
                    let fl_hex_id = ui.make_persistent_id("mixer_fill_hex");
                    let mut fl_hex = ui
                        .ctx()
                        .data(|d| d.get_temp::<String>(fl_hex_id))
                        .unwrap_or_else(|| colors::hex_of(app.fill));
                    let fl_resp = ui.add(
                        egui::TextEdit::singleline(&mut fl_hex)
                            .desired_width(62.0)
                            .font(FontId::monospace(10.5)),
                    );
                    if fl_resp.changed() {
                        if let Some(c) = colors::from_hex(&fl_hex) {
                            target_fill = true;
                            app.fill = c;
                            app.set_selected_fill(Some(c));
                        }
                        ui.ctx().data_mut(|d| d.insert_temp(fl_hex_id, fl_hex));
                    } else if !fl_resp.has_focus() {
                        ui.ctx().data_mut(|d| d.remove::<String>(fl_hex_id));
                    }
                });
            });

            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                if ui
                    .small_button("◧")
                    .on_hover_text("Default Colors (Black Stroke / White Fill)")
                    .clicked()
                {
                    app.stroke = Color32::BLACK;
                    app.fill = Color32::WHITE;
                    app.set_selected_fill(Some(app.fill));
                    app.set_selected_stroke(Some(app.stroke));
                }
                if ui
                    .small_button("⊘")
                    .on_hover_text("Set Active Target to Transparent / None")
                    .clicked()
                {
                    if target_fill {
                        app.set_selected_fill(None);
                    } else {
                        app.set_selected_stroke(None);
                    }
                }
                if ui
                    .small_button("⇄")
                    .on_hover_text("Swap Fill & Stroke Colors")
                    .clicked()
                {
                    std::mem::swap(&mut app.fill, &mut app.stroke);
                    app.set_selected_fill(Some(app.fill));
                    app.set_selected_stroke(Some(app.stroke));
                }
                if ui
                    .small_button(if hex_mode { "Hex" } else { "Dec" })
                    .on_hover_text("Toggle Hex / Decimal channel display")
                    .clicked()
                {
                    hex_mode = !hex_mode;
                }
            });
        });

        // Right column: R / G / B numeric/hex inputs + hex readout
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            let active_col = if target_fill { app.fill } else { app.stroke };
            let mut r = active_col.r() as i32;
            let mut g = active_col.g() as i32;
            let mut b = active_col.b() as i32;
            let mut changed = false;
            for (ch, label) in [(0usize, "R:"), (1, "G:"), (2, "B:")] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).small().color(p.text_dim));
                    let slider_w = (ui.available_width() - 56.0).max(40.0);
                    let (bar_r, bar_resp) =
                        ui.allocate_exact_size(Vec2::new(slider_w, 14.0), Sense::click_and_drag());
                    let cur = match ch {
                        0 => r,
                        1 => g,
                        _ => b,
                    };
                    let segs = 16usize;
                    let sw = bar_r.width() / segs as f32;
                    for s in 0..segs {
                        let v = ((s as f32 + 0.5) / segs as f32 * 255.0).round() as u8;
                        let col = match ch {
                            0 => Color32::from_rgb(v, g as u8, b as u8),
                            1 => Color32::from_rgb(r as u8, v, b as u8),
                            _ => Color32::from_rgb(r as u8, g as u8, v),
                        };
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                pos2(bar_r.left() + s as f32 * sw, bar_r.top() + 2.0),
                                Vec2::new(sw + 0.5, 10.0),
                            ),
                            0.0,
                            col,
                        );
                    }
                    ui.painter().rect_stroke(
                        Rect::from_min_size(
                            pos2(bar_r.left(), bar_r.top() + 2.0),
                            Vec2::new(bar_r.width(), 10.0),
                        ),
                        1.0,
                        Stroke::new(1.0, p.stroke),
                        egui::StrokeKind::Inside,
                    );
                    let knob_x = bar_r.left() + (cur.clamp(0, 255) as f32 / 255.0) * bar_r.width();
                    ui.painter().rect_filled(
                        Rect::from_center_size(
                            pos2(knob_x, bar_r.center().y),
                            Vec2::new(4.0, 14.0),
                        ),
                        1.0,
                        Color32::WHITE,
                    );
                    ui.painter().rect_stroke(
                        Rect::from_center_size(
                            pos2(knob_x, bar_r.center().y),
                            Vec2::new(4.0, 14.0),
                        ),
                        1.0,
                        Stroke::new(1.0, Color32::BLACK),
                        egui::StrokeKind::Outside,
                    );
                    if (bar_resp.clicked() || bar_resp.dragged())
                        && let Some(pos) = bar_resp.interact_pointer_pos()
                    {
                        let next = (((pos.x - bar_r.left()) / bar_r.width().max(1.0))
                            .clamp(0.0, 1.0)
                            * 255.0)
                            .round() as i32;
                        match ch {
                            0 => r = next,
                            1 => g = next,
                            _ => b = next,
                        }
                        changed = true;
                    }
                    let val = match ch {
                        0 => &mut r,
                        1 => &mut g,
                        _ => &mut b,
                    };
                    let resp = if hex_mode {
                        ui.add_sized(
                            Vec2::new(48.0, 18.0),
                            egui::DragValue::new(val)
                                .range(0..=255)
                                .custom_formatter(|v, _| format!("{:02X}", v.round() as u8)),
                        )
                    } else {
                        ui.add_sized(
                            Vec2::new(48.0, 18.0),
                            egui::DragValue::new(val).range(0..=255),
                        )
                    };
                    if resp.changed() {
                        changed = true;
                    }
                });
            }
            if changed {
                let c = Color32::from_rgb(r as u8, g as u8, b as u8);
                if target_fill {
                    app.fill = c;
                    app.set_selected_fill(Some(c));
                } else {
                    app.stroke = c;
                    app.set_selected_stroke(Some(c));
                }
            }
        });
    });

    ui.add_space(5.0);
    // Fireworks CS6 2D Color Spectrum Bar (Hue across X, Lightness top-to-bottom)
    let (bar_rect, bar_resp) = ui.allocate_exact_size(
        Vec2::new(ui.available_width().max(120.0), 28.0),
        Sense::click_and_drag(),
    );
    let painter = ui.painter();
    let cols = 36usize;
    let rows = 5usize;
    let cell_w = bar_rect.width() / cols as f32;
    let cell_h = bar_rect.height() / rows as f32;
    for ry in 0..rows {
        let v_frac = ry as f32 / (rows - 1) as f32;
        let (sat, val) = if v_frac < 0.5 {
            (0.25 + v_frac * 1.5, 1.0)
        } else {
            (1.0, (1.0 - (v_frac - 0.5) * 1.75).max(0.12))
        };
        for cx in 0..cols {
            let hue = cx as f32 / cols as f32;
            let c: Color32 = egui::ecolor::Hsva::new(hue, sat.clamp(0.0, 1.0), val, 1.0).into();
            let r = Rect::from_min_size(
                pos2(
                    bar_rect.left() + cx as f32 * cell_w,
                    bar_rect.top() + ry as f32 * cell_h,
                ),
                Vec2::new(cell_w + 0.5, cell_h + 0.5),
            );
            painter.rect_filled(r, 0.0, c);
        }
    }
    painter.rect_stroke(
        bar_rect,
        1.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
    if (bar_resp.clicked() || bar_resp.dragged())
        && let Some(pos) = bar_resp.interact_pointer_pos()
    {
        let tx = ((pos.x - bar_rect.left()) / bar_rect.width().max(1.0)).clamp(0.0, 1.0);
        let ty = ((pos.y - bar_rect.top()) / bar_rect.height().max(1.0)).clamp(0.0, 1.0);
        let (sat, val) = if ty < 0.5 {
            (0.25 + ty * 1.5, 1.0)
        } else {
            (1.0, (1.0 - (ty - 0.5) * 1.75).max(0.12))
        };
        let c: Color32 = egui::ecolor::Hsva::new(tx, sat.clamp(0.0, 1.0), val, 1.0).into();
        if target_fill {
            app.fill = c;
            app.set_selected_fill(Some(c));
        } else {
            app.stroke = c;
            app.set_selected_stroke(Some(c));
        }
    }

    ui.ctx().data_mut(|d| {
        d.insert_temp(target_id, target_fill);
        d.insert_temp(hex_mode_id, hex_mode);
    });
}
