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
            for (label, val) in [("R:", &mut r), ("G:", &mut g), ("B:", &mut b)] {
                ui.horizontal(|ui| {
                    ui.label(RichText::new(label).small().color(p.text_dim));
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
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(colors::hex_of(active_col))
                        .monospace()
                        .small(),
                );
                if ui
                    .small_button(if hex_mode { "Hex" } else { "Dec" })
                    .on_hover_text("Toggle Hex / Decimal channel display")
                    .clicked()
                {
                    hex_mode = !hex_mode;
                }
            });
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
