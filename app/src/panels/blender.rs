//! Blender panel: a stroke→fill color ramp with adjustable step count, blend
//! mode, and click-to-apply. The former "Blender" sub-tab of the Color Palette
//! panel, expanded into its own docked panel.

use super::*;
use crate::doc::BlendMode;
use crate::formats::blend_channel;

const BLENDER_STEPS: [usize; 5] = [6, 12, 18, 24, 32];

fn blender_steps_id() -> egui::Id {
    egui::Id::unique("blender_steps")
}

fn blender_mode_id() -> egui::Id {
    egui::Id::unique("blender_mode")
}

fn blender_reverse_id() -> egui::Id {
    egui::Id::unique("blender_reverse")
}

/// Blend `src` over `dst` per channel using the given blend mode.
fn blend_pair(dst: Color32, src: Color32, mode: BlendMode) -> Color32 {
    let [dr, dg, db, da] = dst.to_srgba_unmultiplied();
    let [sr, sg, sb, _] = src.to_srgba_unmultiplied();
    let mix = |d: u8, s: u8| -> u8 {
        (blend_channel(d as f32 / 255.0, s as f32 / 255.0, mode) * 255.0).round() as u8
    };
    Color32::from_rgba_unmultiplied(mix(dr, sr), mix(dg, sg), mix(db, sb), da)
}

pub fn blender_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);

    // Controls row: step count, blend mode, reverse.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.label(RichText::new("Steps").small().color(p.text_dim));
        let steps = ui
            .ctx()
            .data(|d| d.get_temp::<usize>(blender_steps_id()))
            .unwrap_or(12);
        egui::ComboBox::from_id_salt("blender_steps_combo")
            .selected_text(RichText::new(steps.to_string()).small())
            .width(48.0)
            .show_ui(ui, |ui| {
                for &n in &BLENDER_STEPS {
                    if ui.selectable_label(steps == n, n.to_string()).clicked() {
                        ui.ctx().data_mut(|d| d.insert_temp(blender_steps_id(), n));
                    }
                }
            });
        ui.add_space(4.0);
        ui.label(RichText::new("Mode").small().color(p.text_dim));
        let mode = ui
            .ctx()
            .data(|d| d.get_temp::<BlendMode>(blender_mode_id()))
            .unwrap_or(BlendMode::Normal);
        egui::ComboBox::from_id_salt("blender_mode_combo")
            .selected_text(RichText::new(blend_mode_label(mode)).small())
            .width(96.0)
            .show_ui(ui, |ui| {
                for &m in blend_mode_list() {
                    if ui
                        .selectable_label(mode == m, blend_mode_label(m))
                        .clicked()
                    {
                        ui.ctx().data_mut(|d| d.insert_temp(blender_mode_id(), m));
                    }
                }
            });
        let mut reverse = ui
            .ctx()
            .data(|d| d.get_temp::<bool>(blender_reverse_id()))
            .unwrap_or(false);
        if ui
            .checkbox(&mut reverse, RichText::new("Reverse").small())
            .changed()
        {
            ui.ctx()
                .data_mut(|d| d.insert_temp(blender_reverse_id(), reverse));
        }
    });

    // Endpoint swatches: stroke → fill.
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let (st, st_resp) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::click());
        ui.painter().rect_filled(st, 2.0, app.stroke);
        ui.painter().rect_stroke(
            st,
            2.0,
            Stroke::new(
                1.0,
                if st_resp.hovered() {
                    p.accent
                } else {
                    p.stroke
                },
            ),
            egui::StrokeKind::Inside,
        );
        let st_hex = colors::hex_of(app.stroke);
        st_resp.clone().on_hover_text(format!(
            "Stroke {st_hex}\nLeft-click: Fill  •  Right-click: Stroke"
        ));
        if st_resp.clicked() {
            app.fill = app.stroke;
            app.set_selected_fill(Some(app.stroke));
        }
        ui.label(RichText::new("→").small().color(p.text_dim));
        let (fl, fl_resp) = ui.allocate_exact_size(Vec2::new(18.0, 18.0), Sense::click());
        ui.painter().rect_filled(fl, 2.0, app.fill);
        ui.painter().rect_stroke(
            fl,
            2.0,
            Stroke::new(
                1.0,
                if fl_resp.hovered() {
                    p.accent
                } else {
                    p.stroke
                },
            ),
            egui::StrokeKind::Inside,
        );
        let fl_hex = colors::hex_of(app.fill);
        fl_resp.clone().on_hover_text(format!(
            "Fill {fl_hex}\nLeft-click: Fill  •  Right-click: Stroke"
        ));
        if fl_resp.clicked() {
            app.set_selected_fill(Some(app.fill));
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("LMB: Fill • RMB: Stroke")
                    .small()
                    .color(p.text_dim),
            );
        });
    });

    // The ramp itself.
    let steps = ui
        .ctx()
        .data(|d| d.get_temp::<usize>(blender_steps_id()))
        .unwrap_or(12);
    let mode = ui
        .ctx()
        .data(|d| d.get_temp::<BlendMode>(blender_mode_id()))
        .unwrap_or(BlendMode::Normal);
    let reverse = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(blender_reverse_id()))
        .unwrap_or(false);

    let avail = ui.available_width().max(120.0);
    let cell_w = ((avail - (steps as f32 - 1.0) * 2.0) / steps as f32).clamp(6.0, 24.0);
    let [sr, sg, sb, _] = app.stroke.to_srgba_unmultiplied();
    let [fr, fg, fb, _] = app.fill.to_srgba_unmultiplied();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        for step in 0..steps {
            let raw = step as f32 / (steps - 1).max(1) as f32;
            let t = if reverse { 1.0 - raw } else { raw };
            let base = Color32::from_rgb(
                (sr as f32 * (1.0 - t) + fr as f32 * t).round() as u8,
                (sg as f32 * (1.0 - t) + fg as f32 * t).round() as u8,
                (sb as f32 * (1.0 - t) + fb as f32 * t).round() as u8,
            );
            let c = if mode == BlendMode::Normal {
                base
            } else {
                blend_pair(base, base, mode)
            };
            let (cell, resp) = ui.allocate_exact_size(Vec2::new(cell_w, 68.0), Sense::click());
            ui.painter().rect_filled(cell, 2.0, c);
            ui.painter().rect_stroke(
                cell,
                2.0,
                Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                egui::StrokeKind::Inside,
            );
            if resp.clicked() {
                app.fill = c;
                app.set_selected_fill(Some(c));
            }
            if resp.secondary_clicked() {
                app.stroke = c;
                app.set_selected_stroke(Some(c));
            }
            let hex = colors::hex_of(c);
            resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, &hex));
            resp.on_hover_text(format!(
                "Step {}/{steps}  {hex}\nLeft-click: Fill  •  Right-click: Stroke",
                step + 1,
            ));
        }
    });
}

fn blend_mode_list() -> &'static [BlendMode] {
    &[
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
        BlendMode::ColorDodge,
        BlendMode::ColorBurn,
        BlendMode::Difference,
        BlendMode::Exclusion,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Color,
        BlendMode::Luminosity,
    ]
}

fn blend_mode_label(mode: BlendMode) -> &'static str {
    match mode {
        BlendMode::Normal => "Normal",
        BlendMode::Multiply => "Multiply",
        BlendMode::Screen => "Screen",
        BlendMode::Overlay => "Overlay",
        BlendMode::Darken => "Darken",
        BlendMode::Lighten => "Lighten",
        BlendMode::ColorDodge => "Color Dodge",
        BlendMode::ColorBurn => "Color Burn",
        BlendMode::Difference => "Difference",
        BlendMode::Exclusion => "Exclusion",
        BlendMode::Hue => "Hue",
        BlendMode::Saturation => "Saturation",
        BlendMode::Color => "Color",
        BlendMode::Luminosity => "Luminosity",
        _ => "Blend",
    }
}
