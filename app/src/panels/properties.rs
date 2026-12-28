//! Properties Inspector panel body.

mod symbol;
pub use symbol::symbol_properties_panel;

#[path = "properties/gradient.rs"]
mod gradient;
pub use gradient::show_gradient_editor_popover;

#[path = "properties/body.rs"]
mod body;
pub(super) use body::properties_body;

#[path = "properties/tool_controls.rs"]
mod tool_controls;
use tool_controls::draw_tool_controls;

#[path = "properties/document_inspector.rs"]
mod document_inspector;
use document_inspector::draw_document_inspector;

#[path = "properties/stroke_shape_column.rs"]
mod stroke_shape_column;
use stroke_shape_column::draw_stroke_shape_column;

use super::*;

fn live_filter_context_menu(
    ui: &mut Ui,
    app: &mut FireCraft,
    effect_index: usize,
    effect_count: usize,
    effect: &LiveEffect,
    remove_index: &mut Option<usize>,
    move_op: &mut Option<(usize, usize)>,
) {
    let enabled = effect.is_enabled();
    if ui.button("Edit Properties…").clicked() {
        app.selected_effect_idx = Some(effect_index);
        ui.ctx().data_mut(|d| {
            d.insert_temp(
                egui::Id::unique("firecraft_open_effect_dialog_idx"),
                effect_index,
            );
        });
        ui.close();
    }
    if ui
        .button(if enabled {
            "Disable Filter"
        } else {
            "Enable Filter"
        })
        .clicked()
    {
        app.toggle_live_effect(effect_index, !enabled);
        ui.close();
    }
    if ui.button("Duplicate Filter").clicked() {
        app.add_live_effect(effect.clone());
        ui.close();
    }
    ui.separator();
    if ui
        .add_enabled(effect_index > 0, egui::Button::new("Move Up"))
        .clicked()
    {
        *move_op = Some((effect_index, effect_index - 1));
        ui.close();
    }
    if ui
        .add_enabled(
            effect_index + 1 < effect_count,
            egui::Button::new("Move Down"),
        )
        .clicked()
    {
        *move_op = Some((effect_index, effect_index + 1));
        ui.close();
    }
    ui.separator();
    if ui.button("Enable All Filters").clicked() {
        for i in 0..effect_count {
            app.toggle_live_effect(i, true);
        }
        ui.close();
    }
    if ui.button("Disable All Filters").clicked() {
        for i in 0..effect_count {
            app.toggle_live_effect(i, false);
        }
        ui.close();
    }
    if ui.button("Clear All Filters").clicked() {
        while app.selected_object().is_some_and(|o| !o.effects.is_empty()) {
            app.remove_live_effect(0);
        }
        ui.close();
    }
    ui.separator();
    if ui.button("Remove Filter").clicked() {
        *remove_index = Some(effect_index);
        ui.close();
    }
}

/// Inline, popup-free color picker for Live Filter parameters so color edits
/// work reliably inside both the row `⚙` popover and the floating Filter
/// Properties window without nested egui popups collapsing the parent menu.
fn filter_color_picker_ui(
    ui: &mut Ui,
    p: crate::theme::Palette,
    widget_key: &str,
    label: &str,
    color: &mut Color32,
    effect_ctx: Option<(usize, bool)>,
) -> bool {
    let mut changed = false;
    let open_id = egui::Id::unique(("fc_filter_color_open", widget_key));
    let mut expanded = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(open_id).unwrap_or(false));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        ui.label(RichText::new(label).small().color(p.text_dim));
        let (swatch_r, swatch_resp) = ui.allocate_exact_size(Vec2::new(26.0, 18.0), Sense::click());
        paint_checkerboard(ui.painter(), swatch_r.shrink(1.0), 4.0);
        ui.painter().rect_filled(swatch_r.shrink(1.0), 1.5, *color);
        ui.painter().rect_stroke(
            swatch_r,
            2.0,
            Stroke::new(
                1.0,
                if expanded || swatch_resp.hovered() {
                    p.accent
                } else {
                    p.stroke
                },
            ),
            egui::StrokeKind::Inside,
        );
        if swatch_resp
            .on_hover_text("Click to expand/collapse inline color picker")
            .clicked()
        {
            expanded = !expanded;
        }
        ui.label(
            RichText::new(crate::colors::hex_of(*color))
                .small()
                .monospace()
                .color(p.text),
        );
        if ui
            .small_button(if expanded { "Hide" } else { "Pick" })
            .clicked()
        {
            expanded = !expanded;
        }
        let (eye_r, eye_resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
        ui.painter().rect_stroke(
            eye_r,
            2.0,
            Stroke::new(
                1.0,
                if eye_resp.hovered() {
                    p.accent
                } else {
                    p.stroke
                },
            ),
            egui::StrokeKind::Inside,
        );
        icons::draw(
            ui.painter(),
            eye_r.shrink(2.0),
            icons::Icon::Picker,
            if eye_resp.hovered() { p.accent } else { p.text },
            1.2,
        );
        if eye_resp
            .on_hover_text("Eyedropper (I) — sample color from canvas")
            .clicked()
        {
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::unique("firecraft_activate_eyedropper"), true);
                if let Some((effect_idx, secondary)) = effect_ctx {
                    d.insert_temp(
                        egui::Id::unique("firecraft_activate_eyedropper_target"),
                        format!("effect:{effect_idx}:{secondary}"),
                    );
                }
            });
        }
    });
    // Quick-pick swatches row
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
        for &preset in &[
            Color32::from_rgba_unmultiplied(0, 0, 0, color.a().max(160)),
            Color32::from_rgba_unmultiplied(15, 23, 42, color.a().max(180)),
            Color32::from_rgba_unmultiplied(255, 255, 255, color.a().max(180)),
            Color32::from_rgba_unmultiplied(239, 68, 68, color.a().max(180)),
            Color32::from_rgba_unmultiplied(245, 158, 11, color.a().max(180)),
            Color32::from_rgba_unmultiplied(16, 185, 129, color.a().max(180)),
            Color32::from_rgba_unmultiplied(59, 130, 246, color.a().max(180)),
            Color32::from_rgba_unmultiplied(139, 92, 246, color.a().max(180)),
        ] {
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(14.0), Sense::click());
            ui.painter().rect_filled(r, 2.0, preset);
            ui.painter().rect_stroke(
                r,
                2.0,
                Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                egui::StrokeKind::Inside,
            );
            if resp.clicked() {
                *color = preset;
                changed = true;
            }
        }
    });
    if expanded {
        egui::Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(3.0)
            .inner_margin(egui::Margin::same(6))
            .show(ui, |ui| {
                changed |= egui::color_picker::color_picker_color32(
                    ui,
                    color,
                    egui::color_picker::Alpha::OnlyBlend,
                );
            });
    }
    ui.ctx().data_mut(|d| d.insert_temp(open_id, expanded));
    changed
}

/// Shared Live Filter parameter editor used by both the row gear menu and the
/// floating `{Filter} Properties` window opened on double-click.
fn edit_live_effect_ui(
    ui: &mut Ui,
    p: crate::theme::Palette,
    edited: &mut LiveEffect,
    effect_idx: Option<usize>,
) -> bool {
    let mut changed = false;
    match edited {
        LiveEffect::SolidShadow {
            distance,
            angle_deg,
            color,
            ..
        } => {
            changed |= ui
                .add(egui::Slider::new(distance, 0.0..=80.0).text("Distance"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(angle_deg, 0.0..=360.0).text("Angle"))
                .changed();
            changed |= filter_color_picker_ui(
                ui,
                p,
                "solid_shadow",
                "Color:",
                color,
                effect_idx.map(|i| (i, false)),
            );
        }
        LiveEffect::DropShadow {
            distance,
            angle_deg,
            blur,
            color,
            ..
        } => {
            changed |= ui
                .add(egui::Slider::new(distance, 0.0..=80.0).text("Distance"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(angle_deg, 0.0..=360.0).text("Angle"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(blur, 0.0..=40.0).text("Blur"))
                .changed();
            changed |= filter_color_picker_ui(
                ui,
                p,
                "drop_shadow",
                "Color:",
                color,
                effect_idx.map(|i| (i, false)),
            );
        }
        LiveEffect::InnerShadow {
            distance,
            blur,
            color,
            ..
        } => {
            changed |= ui
                .add(egui::Slider::new(distance, 0.0..=80.0).text("Distance"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(blur, 0.0..=40.0).text("Blur"))
                .changed();
            changed |= filter_color_picker_ui(
                ui,
                p,
                "inner_shadow",
                "Color:",
                color,
                effect_idx.map(|i| (i, false)),
            );
        }
        LiveEffect::Glow { radius, color, .. } => {
            changed |= ui
                .add(egui::Slider::new(radius, 0.0..=60.0).text("Radius"))
                .changed();
            changed |= filter_color_picker_ui(
                ui,
                p,
                "glow",
                "Color:",
                color,
                effect_idx.map(|i| (i, false)),
            );
        }
        LiveEffect::Bevel {
            width,
            highlight,
            shadow,
            ..
        } => {
            changed |= ui
                .add(egui::Slider::new(width, 0.0..=30.0).text("Width"))
                .changed();
            changed |= filter_color_picker_ui(
                ui,
                p,
                "bevel_hi",
                "Highlight:",
                highlight,
                effect_idx.map(|i| (i, false)),
            );
            changed |= filter_color_picker_ui(
                ui,
                p,
                "bevel_sh",
                "Shadow:",
                shadow,
                effect_idx.map(|i| (i, true)),
            );
        }
        LiveEffect::GaussianBlur { radius, .. } => {
            changed |= ui
                .add(egui::Slider::new(radius, 0.0..=40.0).text("Radius"))
                .changed();
        }
        LiveEffect::AddNoise { amount, .. } => {
            changed |= ui
                .add(egui::Slider::new(amount, 0.0..=1.0).text("Amount"))
                .changed();
        }
        LiveEffect::Sharpen { amount, .. } => {
            changed |= ui
                .add(egui::Slider::new(amount, 0.0..=4.0).text("Amount"))
                .changed();
        }
        LiveEffect::MotionBlur {
            length, angle_deg, ..
        } => {
            changed |= ui
                .add(egui::Slider::new(length, 1.0..=64.0).text("Length"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(angle_deg, 0.0..=360.0).text("Angle"))
                .changed();
        }
        LiveEffect::Median { .. }
        | LiveEffect::FindEdges { .. }
        | LiveEffect::ConvertToAlpha { .. } => {
            ui.label(
                RichText::new("No adjustable parameters.")
                    .small()
                    .color(p.text_dim),
            );
        }
        LiveEffect::MaskGroup {
            enabled,
            luminance,
            invert,
        } => {
            changed |= ui
                .checkbox(enabled, "Mask group (top object masks the rest)")
                .changed();
            changed |= ui
                .checkbox(luminance, "Grayscale appearance")
                .on_hover_text("Use the mask's brightness instead of its alpha")
                .changed();
            changed |= ui.checkbox(invert, "Invert mask").changed();
        }
        LiveEffect::TextOnPath { offset, .. } => {
            changed |= ui
                .add(egui::Slider::new(offset, 0.0..=2000.0).text("Offset"))
                .changed();
        }
        LiveEffect::Curves { points, .. } => {
            ui.label(
                RichText::new("Tone curve (input → output)")
                    .small()
                    .color(p.text_dim),
            );
            let point_count = points.len();
            let mut remove = None;
            for (idx, (x, y)) in points.iter_mut().enumerate() {
                ui.horizontal(|ui| {
                    changed |= ui
                        .add(egui::DragValue::new(x).speed(0.01).range(0.0..=1.0))
                        .changed();
                    changed |= ui
                        .add(egui::DragValue::new(y).speed(0.01).range(0.0..=1.0))
                        .changed();
                    if point_count > 2 && ui.small_button("×").clicked() {
                        remove = Some(idx);
                    }
                });
            }
            if let Some(idx) = remove {
                points.remove(idx);
                changed = true;
            }
            if ui.small_button("+ Point").clicked() {
                points.push((0.5, 0.5));
                changed = true;
            }
        }
        LiveEffect::Levels {
            black,
            white,
            gamma,
            ..
        } => {
            changed |= ui
                .add(egui::Slider::new(black, 0.0..=254.0).text("Black"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(white, 0.0..=255.0).text("White"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(gamma, 0.1..=4.0).text("Gamma"))
                .changed();
        }
        LiveEffect::ColorAdjust {
            brightness,
            contrast,
            saturation,
            ..
        } => {
            changed |= ui
                .add(egui::Slider::new(brightness, -100.0..=100.0).text("Brightness"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(contrast, -100.0..=100.0).text("Contrast"))
                .changed();
            changed |= ui
                .add(egui::Slider::new(saturation, -100.0..=100.0).text("Saturation"))
                .changed();
        }
    }
    changed
}

fn draw_freeform_tool_controls(
    ui: &mut Ui,
    app: &mut FireCraft,
    p: crate::theme::Palette,
    include_size: bool,
) {
    if include_size {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Tool Size:").small().color(p.text_dim));
            ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=64.0).suffix(" px"));
            ui.label(RichText::new("Intensity:").small().color(p.text_dim));
            ui.add(
                egui::Slider::new(&mut app.freeform_strength, 0.1..=1.0)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                    .custom_parser(|text| {
                        text.trim_end_matches('%')
                            .parse::<f64>()
                            .ok()
                            .map(|v| v / 100.0)
                    }),
            );
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(RichText::new("Intensity:").small().color(p.text_dim));
            ui.add(
                egui::Slider::new(&mut app.freeform_strength, 0.1..=1.0)
                    .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                    .custom_parser(|text| {
                        text.trim_end_matches('%')
                            .parse::<f64>()
                            .ok()
                            .map(|v| v / 100.0)
                    }),
            );
        });
    }
}

/// The bottom Properties Inspector (CS6 bottom dock):
/// When an object is selected: Name, Type, editable X/Y/W/H, Fill, Stroke, Width, Opacity,
/// Corner Radius / Star Points / Text Font / Slice URL, plus Live Filters (+) stack.
/// When nothing is selected: Document Canvas Size, Background Color, Resolution, Fit Canvas.
pub fn properties_panel(ui: &mut Ui, app: &mut FireCraft) {
    // The inspector dock can be as short as 118 px; without a scroll area the second
    // property row was painted past the panel edge and vanished under the frame.
    egui::ScrollArea::both()
        .auto_shrink([false, false])
        .show(ui, |ui| properties_body(ui, app));
}

/// Paint a fine transparency checkerboard inside `rect`.
pub(super) fn paint_checkerboard(painter: &egui::Painter, rect: egui::Rect, tile: f32) {
    let tile = tile.max(3.0);
    let light = Color32::from_rgb(205, 205, 205);
    let dark = Color32::from_rgb(148, 148, 148);
    let cols = ((rect.width() / tile).ceil() as usize).min(128);
    let rows = ((rect.height() / tile).ceil() as usize).min(32);
    for r in 0..rows {
        let y0 = rect.top() + r as f32 * tile;
        let y1 = (y0 + tile).min(rect.bottom());
        for c in 0..cols {
            let x0 = rect.left() + c as f32 * tile;
            let x1 = (x0 + tile).min(rect.right());
            let col = if (r + c) % 2 == 0 { light } else { dark };
            painter.rect_filled(
                egui::Rect::from_min_max(egui::pos2(x0, y0), egui::pos2(x1, y1)),
                0.0,
                col,
            );
        }
    }
}

/// Paint a compact Fireworks-style color-wheel icon inside `rect`.
fn paint_color_wheel_icon(painter: &egui::Painter, rect: egui::Rect, border: Color32) {
    let center = rect.center();
    let radius = (rect.width().min(rect.height()) * 0.45).max(3.0);
    let slices = [
        Color32::from_rgb(239, 68, 68),
        Color32::from_rgb(245, 158, 11),
        Color32::from_rgb(234, 179, 8),
        Color32::from_rgb(34, 197, 94),
        Color32::from_rgb(59, 130, 246),
        Color32::from_rgb(168, 85, 247),
    ];
    let step = std::f32::consts::TAU / slices.len() as f32;
    for (i, &col) in slices.iter().enumerate() {
        let a0 = i as f32 * step;
        let a1 = a0 + step;
        let tri = vec![
            center,
            egui::pos2(center.x + radius * a0.cos(), center.y + radius * a0.sin()),
            egui::pos2(center.x + radius * a1.cos(), center.y + radius * a1.sin()),
        ];
        painter.add(egui::Shape::convex_polygon(tri, col, Stroke::NONE));
    }
    painter.circle_stroke(center, radius, Stroke::new(1.0, border));
}
