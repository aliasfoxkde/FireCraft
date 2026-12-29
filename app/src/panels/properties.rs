//! Properties Inspector panel body.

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
    effect_idx: usize,
    secondary: bool,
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
            .small_button(if expanded { "▾" } else { "▸" })
            .on_hover_text(if expanded {
                "Hide color picker"
            } else {
                "Expand color picker"
            })
            .clicked()
        {
            expanded = !expanded;
        }
        let (eye_r, eye_resp) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
        ui.painter().rect_filled(eye_r, 2.5, p.panel_alt);
        ui.painter().rect_stroke(
            eye_r,
            2.5,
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
            .on_hover_text("Eyedropper (I) — sample color from canvas for this filter")
            .clicked()
        {
            let sec_flag = u8::from(secondary);
            ui.ctx().data_mut(|d| {
                d.insert_temp(egui::Id::unique("firecraft_activate_eyedropper"), true);
                d.insert_temp(
                    egui::Id::unique("firecraft_activate_eyedropper_target"),
                    format!("effect:{effect_idx}:{sec_flag}"),
                );
            });
        }
    });
    // Quick-pick swatches row (opaque by default so clicking a swatch gives a solid color).
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        for &(swatch_name, preset) in &[
            ("Black", Color32::BLACK),
            ("Slate", Color32::from_rgb(15, 23, 42)),
            ("White", Color32::WHITE),
            ("Red", Color32::from_rgb(239, 68, 68)),
            ("Amber", Color32::from_rgb(245, 158, 11)),
            ("Emerald", Color32::from_rgb(16, 185, 129)),
            ("Blue", Color32::from_rgb(59, 130, 246)),
            ("Violet", Color32::from_rgb(139, 92, 246)),
        ] {
            let (r, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
            ui.painter().rect_filled(r, 2.5, preset);
            let is_match = color.r() == preset.r()
                && color.g() == preset.g()
                && color.b() == preset.b()
                && color.a() == 255;
            ui.painter().rect_stroke(
                r,
                2.5,
                Stroke::new(
                    if is_match { 1.5 } else { 1.0 },
                    if is_match || resp.hovered() {
                        p.accent
                    } else {
                        p.stroke
                    },
                ),
                egui::StrokeKind::Inside,
            );
            if resp.on_hover_text(swatch_name).clicked() {
                *color = preset;
                changed = true;
            }
        }
    });
    if expanded {
        egui::Frame::new()
            .fill(p.well)
            .stroke(Stroke::new(1.0, p.stroke))
            .corner_radius(4.0)
            .inner_margin(egui::Margin::same(8))
            .show(ui, |ui| {
                const FIELD_H: f32 = 122.0;
                const BAR_W: f32 = 15.0;
                let mut hsva = egui::ecolor::Hsva::from(*color);

                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(7.0, 0.0);

                    // 1) Saturation / Value square with large live-color thumb
                    let (sv_rect, sv_resp) =
                        ui.allocate_exact_size(Vec2::splat(FIELD_H), Sense::click_and_drag());
                    if (sv_resp.clicked() || sv_resp.dragged())
                        && let Some(pos) = sv_resp.interact_pointer_pos()
                    {
                        hsva.s = ((pos.x - sv_rect.left()) / sv_rect.width()).clamp(0.0, 1.0);
                        hsva.v = (1.0 - (pos.y - sv_rect.top()) / sv_rect.height()).clamp(0.0, 1.0);
                        *color = Color32::from(hsva);
                        changed = true;
                    }
                    let hue_rgb = Color32::from(egui::ecolor::Hsva::new(hsva.h, 1.0, 1.0, 1.0));
                    {
                        let mut mesh = egui::Mesh::default();
                        let base = mesh.vertices.len() as u32;
                        mesh.colored_vertex(sv_rect.left_top(), Color32::WHITE);
                        mesh.colored_vertex(sv_rect.right_top(), hue_rgb);
                        mesh.colored_vertex(sv_rect.left_bottom(), Color32::BLACK);
                        mesh.colored_vertex(sv_rect.right_bottom(), Color32::BLACK);
                        mesh.add_triangle(base, base + 1, base + 2);
                        mesh.add_triangle(base + 1, base + 3, base + 2);
                        ui.painter().add(mesh);
                        ui.painter().rect_stroke(
                            sv_rect,
                            2.0,
                            Stroke::new(1.0, p.stroke),
                            egui::StrokeKind::Inside,
                        );
                        let marker = egui::pos2(
                            sv_rect.left() + hsva.s * sv_rect.width(),
                            sv_rect.top() + (1.0 - hsva.v) * sv_rect.height(),
                        );
                        let opaque_cur = Color32::from_rgb(color.r(), color.g(), color.b());
                        ui.painter().circle_filled(marker, 7.0, opaque_cur);
                        ui.painter()
                            .circle_stroke(marker, 7.5, Stroke::new(1.5, Color32::WHITE));
                    }

                    // 2) Vertical Hue spectrum strip
                    let (h_rect, h_resp) =
                        ui.allocate_exact_size(Vec2::new(BAR_W, FIELD_H), Sense::click_and_drag());
                    if (h_resp.clicked() || h_resp.dragged())
                        && let Some(pos) = h_resp.interact_pointer_pos()
                    {
                        hsva.h = (1.0 - (pos.y - h_rect.top()) / h_rect.height()).clamp(0.0, 1.0);
                        *color = Color32::from(hsva);
                        changed = true;
                    }
                    {
                        let stops = [
                            (0.0_f32, Color32::from_rgb(255, 0, 0)),
                            (1.0 / 6.0, Color32::from_rgb(255, 0, 255)),
                            (2.0 / 6.0, Color32::from_rgb(0, 0, 255)),
                            (3.0 / 6.0, Color32::from_rgb(0, 255, 255)),
                            (4.0 / 6.0, Color32::from_rgb(0, 255, 0)),
                            (5.0 / 6.0, Color32::from_rgb(255, 255, 0)),
                            (1.0, Color32::from_rgb(255, 0, 0)),
                        ];
                        let mut mesh = egui::Mesh::default();
                        for i in 0..stops.len() - 1 {
                            let (t0, c0) = stops[i];
                            let (t1, c1) = stops[i + 1];
                            let y0 = h_rect.top() + t0 * h_rect.height();
                            let y1 = h_rect.top() + t1 * h_rect.height();
                            let b = mesh.vertices.len() as u32;
                            mesh.colored_vertex(egui::pos2(h_rect.left(), y0), c0);
                            mesh.colored_vertex(egui::pos2(h_rect.right(), y0), c0);
                            mesh.colored_vertex(egui::pos2(h_rect.left(), y1), c1);
                            mesh.colored_vertex(egui::pos2(h_rect.right(), y1), c1);
                            mesh.add_triangle(b, b + 1, b + 2);
                            mesh.add_triangle(b + 1, b + 3, b + 2);
                        }
                        ui.painter().add(mesh);
                        ui.painter().rect_stroke(
                            h_rect,
                            2.0,
                            Stroke::new(1.0, p.stroke),
                            egui::StrokeKind::Inside,
                        );
                        let hy = h_rect.top() + (1.0 - hsva.h) * h_rect.height();
                        let tri = vec![
                            egui::pos2(h_rect.right() - 5.0, hy),
                            egui::pos2(h_rect.right() + 4.0, hy - 4.5),
                            egui::pos2(h_rect.right() + 4.0, hy + 4.5),
                        ];
                        ui.painter().add(egui::Shape::convex_polygon(
                            tri,
                            p.accent,
                            Stroke::new(1.0, Color32::WHITE),
                        ));
                    }

                    // 3) Vertical Opacity (Alpha) checkerboard strip
                    let (a_rect, a_resp) =
                        ui.allocate_exact_size(Vec2::new(BAR_W, FIELD_H), Sense::click_and_drag());
                    if (a_resp.clicked() || a_resp.dragged())
                        && let Some(pos) = a_resp.interact_pointer_pos()
                    {
                        let na = (1.0 - (pos.y - a_rect.top()) / a_rect.height()).clamp(0.0, 1.0);
                        *color = Color32::from_rgba_unmultiplied(
                            color.r(),
                            color.g(),
                            color.b(),
                            (na * 255.0).round() as u8,
                        );
                        changed = true;
                    }
                    {
                        paint_checkerboard(ui.painter(), a_rect, 4.0);
                        let top_c =
                            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 255);
                        let bot_c =
                            Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), 0);
                        let mut mesh = egui::Mesh::default();
                        let b = mesh.vertices.len() as u32;
                        mesh.colored_vertex(a_rect.left_top(), top_c);
                        mesh.colored_vertex(a_rect.right_top(), top_c);
                        mesh.colored_vertex(a_rect.left_bottom(), bot_c);
                        mesh.colored_vertex(a_rect.right_bottom(), bot_c);
                        mesh.add_triangle(b, b + 1, b + 2);
                        mesh.add_triangle(b + 1, b + 3, b + 2);
                        ui.painter().add(mesh);
                        ui.painter().rect_stroke(
                            a_rect,
                            2.0,
                            Stroke::new(1.0, p.stroke),
                            egui::StrokeKind::Inside,
                        );
                        let ay = a_rect.top() + (1.0 - color.a() as f32 / 255.0) * a_rect.height();
                        let tri = vec![
                            egui::pos2(a_rect.right() - 5.0, ay),
                            egui::pos2(a_rect.right() + 4.0, ay - 4.5),
                            egui::pos2(a_rect.right() + 4.0, ay + 4.5),
                        ];
                        ui.painter().add(egui::Shape::convex_polygon(
                            tri,
                            p.accent,
                            Stroke::new(1.0, Color32::WHITE),
                        ));
                    }

                    // 4) Stacked dark pill R / G / B / A / U8 controls
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 4.0);
                        let mut r = color.r();
                        let mut g = color.g();
                        let mut b = color.b();
                        let mut a = color.a();
                        let mut rgba_changed = false;
                        for (lbl, val) in
                            [("R", &mut r), ("G", &mut g), ("B", &mut b), ("A", &mut a)]
                        {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                                ui.add_sized(
                                    [12.0, 20.0],
                                    egui::Label::new(
                                        RichText::new(lbl).small().monospace().color(p.text_dim),
                                    ),
                                );
                                rgba_changed |= ui
                                    .add_sized(
                                        [42.0, 20.0],
                                        egui::DragValue::new(val)
                                            .range(0..=255)
                                            .speed(1.0)
                                            .clamp_existing_to_range(true),
                                    )
                                    .changed();
                            });
                        }
                        if rgba_changed {
                            *color = Color32::from_rgba_unmultiplied(r, g, b, a);
                            changed = true;
                        }
                        ui.add_sized(
                            [57.0, 20.0],
                            egui::Button::new(RichText::new("U8").small().color(p.text_dim))
                                .fill(p.panel_alt)
                                .stroke(Stroke::new(1.0, p.stroke)),
                        )
                        .on_hover_text("8-bit per channel RGBA (0–255)");
                    });
                });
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
    effect_idx: usize,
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
            changed |=
                filter_color_picker_ui(ui, p, "solid_shadow", "Color:", color, effect_idx, false);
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
            changed |=
                filter_color_picker_ui(ui, p, "drop_shadow", "Color:", color, effect_idx, false);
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
            changed |=
                filter_color_picker_ui(ui, p, "inner_shadow", "Color:", color, effect_idx, false);
        }
        LiveEffect::Glow { radius, color, .. } => {
            changed |= ui
                .add(egui::Slider::new(radius, 0.0..=60.0).text("Radius"))
                .changed();
            changed |= filter_color_picker_ui(ui, p, "glow", "Color:", color, effect_idx, false);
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
                effect_idx,
                false,
            );
            changed |=
                filter_color_picker_ui(ui, p, "bevel_sh", "Shadow:", shadow, effect_idx, true);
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
        LiveEffect::ColorFill { color, opacity, .. } => {
            changed |=
                filter_color_picker_ui(ui, p, "color_fill", "Color:", color, effect_idx, false);
            changed |= ui
                .add(
                    egui::Slider::new(opacity, 0.0..=1.0)
                        .text("Opacity")
                        .custom_formatter(|v, _| format!("{:.0}%", v * 100.0)),
                )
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

fn properties_body(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    if matches!(
        app.tool,
        Tool::Eraser
            | Tool::Wand
            | Tool::Stamp
            | Tool::Blur
            | Tool::Sharpen
            | Tool::Dodge
            | Tool::Burn
            | Tool::Smudge
            | Tool::Picker
            | Tool::Fill
            | Tool::Polygon
            | Tool::Star
    ) {
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
            if app.tool == Tool::Eraser {
                ui.label(RichText::new("Eraser:").small().strong().color(p.accent));
                if ui
                    .selectable_label(!app.eraser_magic_mode, RichText::new("Brush").small())
                    .clicked()
                {
                    app.eraser_magic_mode = false;
                }
                if ui
                    .selectable_label(app.eraser_magic_mode, RichText::new("Magic Eraser").small())
                    .clicked()
                {
                    app.eraser_magic_mode = true;
                }
                ui.separator();
                if app.eraser_magic_mode {
                    ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                    let mut tol = app.wand_tolerance as u32;
                    if ui.add(egui::Slider::new(&mut tol, 0..=255)).changed() {
                        app.wand_tolerance = tol as u8;
                    }
                    ui.checkbox(
                        &mut app.wand_contiguous,
                        RichText::new("Contiguous").small(),
                    );
                    ui.checkbox(
                        &mut app.magic_eraser_preview,
                        RichText::new("Preview").small(),
                    );
                    ui.label(RichText::new("Feather:").small().color(p.text_dim));
                    let mut feather = app.magic_eraser_feather as u32;
                    if ui.add(egui::Slider::new(&mut feather, 0..=10)).changed() {
                        app.magic_eraser_feather = feather as u8;
                    }
                    ui.label(RichText::new("Filter:").small().color(p.text_dim));
                    let mut filter = app.magic_eraser_filter as u32;
                    if ui.add(egui::Slider::new(&mut filter, 0..=5)).changed() {
                        app.magic_eraser_filter = filter as u8;
                    }
                } else {
                    ui.label(RichText::new("Size:").small().color(p.text_dim));
                    ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=128.0).suffix(" px"));
                    ui.label(RichText::new("Edge:").small().color(p.text_dim));
                    let mut edge_pct = (app.eraser_feather * 100.0).round();
                    if ui
                        .add(egui::Slider::new(&mut edge_pct, 0.0..=100.0).suffix("%"))
                        .changed()
                    {
                        app.eraser_feather = (edge_pct / 100.0).clamp(0.0, 1.0);
                    }
                }
            } else if app.tool == Tool::Stamp {
                ui.label(
                    RichText::new("Rubber Stamp:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Size:").small().color(p.text_dim));
                ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=128.0).suffix(" px"));
                ui.label(RichText::new("Edge:").small().color(p.text_dim));
                let mut edge_pct = (app.brush_feather * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut edge_pct, 0.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.brush_feather = (edge_pct / 100.0).clamp(0.0, 1.0);
                }
                ui.label(RichText::new("Intensity:").small().color(p.text_dim));
                let mut int_pct = (app.brush_opacity * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut int_pct, 5.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.brush_opacity = (int_pct / 100.0).clamp(0.05, 1.0);
                }
                ui.checkbox(
                    &mut app.stamp_aligned,
                    RichText::new("Source Aligned").small(),
                )
                .on_hover_text("Keep the clone source offset aligned across separate strokes");
                ui.separator();
                if let Some(src) = app.stamp_source {
                    ui.label(
                        RichText::new(format!("Source: ({:.0}, {:.0})", src.x, src.y))
                            .small()
                            .color(p.text_dim),
                    );
                    if ui
                        .small_button("Reset Source")
                        .on_hover_text("Clear clone source (or Alt+Click canvas to pick a new one)")
                        .clicked()
                    {
                        app.stamp_source = None;
                        app.stamp_offset = None;
                        app.status =
                            "Rubber Stamp source cleared — click canvas to pick source".to_string();
                    }
                } else {
                    ui.label(
                        RichText::new("Click (or Alt+Click) canvas to set clone source")
                            .small()
                            .color(p.text_dim),
                    );
                }
            } else if matches!(
                app.tool,
                Tool::Blur | Tool::Sharpen | Tool::Dodge | Tool::Burn | Tool::Smudge
            ) {
                ui.label(
                    RichText::new(format!("{}:", app.tool.name()))
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Size:").small().color(p.text_dim));
                ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=128.0).suffix(" px"));
                ui.label(RichText::new("Edge:").small().color(p.text_dim));
                let mut edge_pct = (app.eraser_feather * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut edge_pct, 0.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.eraser_feather = (edge_pct / 100.0).clamp(0.0, 1.0);
                }
                ui.label(RichText::new("Intensity:").small().color(p.text_dim));
                let mut int_pct = (app.brush_opacity * 100.0).round();
                if ui
                    .add(egui::Slider::new(&mut int_pct, 5.0..=100.0).suffix("%"))
                    .changed()
                {
                    app.brush_opacity = (int_pct / 100.0).clamp(0.05, 1.0);
                }
            } else if app.tool == Tool::Picker {
                ui.label(
                    RichText::new("Eyedropper:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Fill:").small().color(p.text_dim));
                let mut fc = app.fill;
                if cs6_color_button(ui, "prop_picker_fill", p, &mut fc, None) {
                    app.fill = fc;
                }
                ui.label(
                    RichText::new(crate::colors::hex_of(app.fill))
                        .small()
                        .monospace(),
                );
                ui.label(RichText::new("Stroke:").small().color(p.text_dim));
                let mut sc = app.stroke;
                if cs6_color_button(ui, "prop_picker_stroke", p, &mut sc, None) {
                    app.stroke = sc;
                }
                ui.label(
                    RichText::new("Click any pixel/shape to sample Fill · Shift+Click for Stroke")
                        .small()
                        .color(p.text_dim),
                );
            } else if app.tool == Tool::Fill {
                ui.label(
                    RichText::new("Paint Bucket:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Color:").small().color(p.text_dim));
                let mut fc = app.fill;
                if cs6_color_button(ui, "prop_bucket_fill", p, &mut fc, None) {
                    app.fill = fc;
                }
                ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                let mut tol = app.wand_tolerance as u32;
                if ui.add(egui::Slider::new(&mut tol, 0..=255)).changed() {
                    app.wand_tolerance = tol as u8;
                }
                ui.checkbox(
                    &mut app.wand_contiguous,
                    RichText::new("Contiguous").small(),
                );
                ui.label(
                    RichText::new("Click any shape or bitmap region to fill")
                        .small()
                        .color(p.text_dim),
                );
            } else if matches!(app.tool, Tool::Polygon | Tool::Star) {
                ui.label(
                    RichText::new(if app.tool == Tool::Star {
                        "Star:"
                    } else {
                        "Polygon:"
                    })
                    .small()
                    .strong()
                    .color(p.accent),
                );
                if ui
                    .selectable_label(app.tool == Tool::Polygon, "Polygon")
                    .clicked()
                {
                    app.set_tool(Tool::Polygon);
                }
                if ui
                    .selectable_label(app.tool == Tool::Star, "Star")
                    .clicked()
                {
                    app.set_tool(Tool::Star);
                }
                ui.label(RichText::new("Sides:").small().color(p.text_dim));
                if ui
                    .small_button("−")
                    .on_hover_text("Fewer sides/points")
                    .clicked()
                    && app.polygon_sides > 3
                {
                    app.polygon_sides -= 1;
                }
                ui.add(egui::DragValue::new(&mut app.polygon_sides).range(3..=100));
                if ui
                    .small_button("+")
                    .on_hover_text("More sides/points")
                    .clicked()
                    && app.polygon_sides < 100
                {
                    app.polygon_sides += 1;
                }
                if app.tool == Tool::Star {
                    ui.label(RichText::new("Inner:").small().color(p.text_dim));
                    let mut pct = (app.star_ratio * 100.0).clamp(10.0, 95.0);
                    if ui
                        .add(egui::Slider::new(&mut pct, 10.0..=95.0).suffix("%"))
                        .changed()
                    {
                        app.star_ratio = (pct / 100.0).clamp(0.10, 0.95);
                    }
                }
            } else {
                ui.label(
                    RichText::new("Magic Wand:")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.label(RichText::new("Tolerance:").small().color(p.text_dim));
                let mut tol = app.wand_tolerance as u32;
                if ui.add(egui::Slider::new(&mut tol, 0..=255)).changed() {
                    app.wand_tolerance = tol as u8;
                }
                ui.checkbox(
                    &mut app.wand_contiguous,
                    RichText::new("Contiguous").small(),
                );
                if app.bitmap_selection.is_some()
                    && ui
                        .small_button("Erase Selected Pixels")
                        .on_hover_text("Clear selected bitmap pixels to transparent")
                        .clicked()
                {
                    app.delete_selected();
                }
            }
        });
        ui.separator();
    }
    if app.selected_set.len() + app.selected_extra_layers.len() >= 2 {
        let primary = app.selected_object();
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(8.0, 4.0);
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                ui.label(
                    RichText::new(format!("{} Objects Selected", app.selected_set.len()))
                        .strong()
                        .color(p.selection),
                );
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                    if ui.small_button("Group (Ctrl+G)").clicked() {
                        app.group_selected();
                    }
                    if ui.small_button("Duplicate").clicked() {
                        app.duplicate_selected();
                    }
                    if ui.small_button("Delete").clicked() {
                        app.delete_selected();
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                ui.label(RichText::new("Align Selection:").small().color(p.text_dim));
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                    for (mode, lbl) in [
                        ("left", "Left"),
                        ("center_x", "Center H"),
                        ("right", "Right"),
                        ("top", "Top"),
                        ("center_y", "Center V"),
                        ("bottom", "Bottom"),
                    ] {
                        if ui.small_button(lbl).clicked() {
                            app.align_selected_to_canvas(mode);
                        }
                    }
                });
            });
            ui.separator();
            ui.vertical(|ui| {
                ui.label(
                    RichText::new("Selection Appearance:")
                        .small()
                        .color(p.text_dim),
                );
                ui.horizontal(|ui| {
                    let mut fill = primary.as_ref().and_then(|o| o.fill).unwrap_or(app.fill);
                    let mut has_fill = primary.as_ref().is_some_and(|o| o.fill.is_some());
                    if cs6_color_button(ui, "multi_sel_fill", p, &mut fill, Some(&mut has_fill)) {
                        if has_fill {
                            app.fill = fill;
                            app.set_selected_fill(Some(fill));
                        } else {
                            app.set_selected_fill(None);
                        }
                    }
                    let mut stroke = primary
                        .as_ref()
                        .and_then(|o| o.stroke)
                        .unwrap_or(app.stroke);
                    let mut has_stroke = primary.as_ref().is_some_and(|o| o.stroke.is_some());
                    if cs6_color_button(
                        ui,
                        "multi_sel_stroke",
                        p,
                        &mut stroke,
                        Some(&mut has_stroke),
                    ) {
                        if has_stroke {
                            app.stroke = stroke;
                            app.set_selected_stroke(Some(stroke));
                        } else {
                            app.set_selected_stroke(None);
                        }
                    }
                    let mut opacity = primary.as_ref().map(|o| o.opacity * 100.0).unwrap_or(100.0);
                    let opacity_resp = ui
                        .add(
                            egui::DragValue::new(&mut opacity)
                                .range(0.0..=100.0)
                                .suffix("%"),
                        )
                        .on_hover_text("Opacity for all selected objects");
                    if opacity_resp.drag_started() || opacity_resp.gained_focus() {
                        app.push_undo("Edit Opacity");
                    }
                    if opacity_resp.changed() {
                        app.set_selected_opacity(opacity / 100.0);
                    }
                    if ui.small_button("+ Shadow").clicked() {
                        app.add_live_effect(LiveEffect::DropShadow {
                            distance: 5.0,
                            angle_deg: 45.0,
                            blur: 5.0,
                            color: Color32::from_black_alpha(150),
                            enabled: true,
                        });
                    }
                });
            });
        });
        return;
    }
    let obj: Option<Obj> = app.selected_object();
    match obj {
        Some(obj) => {
            if matches!(app.tool, Tool::Freeform | Tool::ReshapeArea) {
                draw_freeform_tool_controls(ui, app, p, true);
                ui.separator();
            }
            let is_bitmap_or_slice = matches!(obj.kind, Shape::Bitmap { .. } | Shape::Slice { .. });
            egui::ScrollArea::horizontal()
                .id_salt("prop_inspector_hscroll")
                .auto_shrink([false, false])
                .show(ui, |ui| {
            ui.horizontal_top(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);

                // ── Column 1: CS6 Identity (Checkerboard Thumbnail + Type/Name) & 2×2 W/H X/Y + Lock ──
                ui.vertical(|ui| {
                    ui.horizontal(|ui| {
                        let (thumb_r, _) =
                            ui.allocate_exact_size(Vec2::new(32.0, 32.0), Sense::hover());
                        // CS6 checkerboard preview well
                        let cell = 4.0;
                        let cols = (thumb_r.width() / cell).ceil() as i32;
                        let rows = (thumb_r.height() / cell).ceil() as i32;
                        for r in 0..rows {
                            for c in 0..cols {
                                let light = (r + c) % 2 == 0;
                                let cr = egui::Rect::from_min_size(
                                    egui::pos2(
                                        thumb_r.left() + c as f32 * cell,
                                        thumb_r.top() + r as f32 * cell,
                                    ),
                                    Vec2::splat(cell),
                                )
                                .intersect(thumb_r);
                                ui.painter().rect_filled(
                                    cr,
                                    0.0,
                                    if light {
                                        Color32::from_gray(220)
                                    } else {
                                        Color32::from_gray(184)
                                    },
                                );
                            }
                        }
                        ui.painter().rect_stroke(
                            thumb_r,
                            0.0,
                            Stroke::new(1.0, p.stroke),
                            egui::StrokeKind::Middle,
                        );
                        let thumb_ic = match obj.kind {
                            Shape::Polygon { .. } => icons::Icon::Star,
                            Shape::Ellipse { .. } => icons::Icon::Ellipse,
                            Shape::Line { .. } => icons::Icon::Line,
                            Shape::Path { .. } => icons::Icon::Pen,
                            Shape::Text { .. } => icons::Icon::Text,
                            Shape::Slice { .. } => icons::Icon::Slice,
                            Shape::Group { .. } => icons::Icon::Group,
                            _ => icons::Icon::Rectangle,
                        };
                        icons::draw(
                            ui.painter(),
                            thumb_r.shrink(4.0),
                            thumb_ic,
                            obj.fill.unwrap_or(p.accent),
                            1.2,
                        );

                        ui.vertical(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                            ui.label(
                                RichText::new(obj.type_label())
                                    .small()
                                    .strong()
                                    .color(p.text),
                            );
                            let mut name = obj.name.clone();
                            let name_resp =
                                ui.add(TextEdit::singleline(&mut name).desired_width(96.0));
                            if name_resp.gained_focus() {
                                app.push_undo("Rename Object");
                            }
                            if name_resp.changed() {
                                app.set_selected_name(name);
                            }
                        });
                    });

                    if let Some((lo, hi)) = obj.bounds() {
                        let orig_w = (hi.x - lo.x).max(1.0);
                        let orig_h = (hi.y - lo.y).max(1.0);
                        let mut x = lo.x;
                        let mut y = lo.y;
                        let mut w = orig_w;
                        let mut h = orig_h;
                        let mut w_changed = false;
                        let mut h_changed = false;
                        let mut pos_changed = false;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                            // Fireworks CS6 crisp aspect-ratio bracket + lock toggle (no emoji)
                            let (lock_r, lock_btn) = ui.allocate_exact_size(
                                Vec2::new(16.0, 38.0),
                                Sense::click(),
                            );
                            let lp = ui.painter();
                            let br_col = if app.prop_aspect_lock {
                                p.accent
                            } else if lock_btn.hovered() {
                                p.text
                            } else {
                                p.text_dim
                            };
                            let lx = lock_r.center().x;
                            // Top bracket arm to W, bottom bracket arm to H
                            lp.line_segment(
                                [
                                    egui::pos2(lock_r.right() - 1.0, lock_r.top() + 8.0),
                                    egui::pos2(lx, lock_r.top() + 8.0),
                                ],
                                Stroke::new(1.1, br_col),
                            );
                            lp.line_segment(
                                [
                                    egui::pos2(lx, lock_r.top() + 8.0),
                                    egui::pos2(lx, lock_r.bottom() - 8.0),
                                ],
                                Stroke::new(1.1, br_col),
                            );
                            lp.line_segment(
                                [
                                    egui::pos2(lx, lock_r.bottom() - 8.0),
                                    egui::pos2(lock_r.right() - 1.0, lock_r.bottom() - 8.0),
                                ],
                                Stroke::new(1.1, br_col),
                            );
                            let knot = egui::Rect::from_center_size(
                                lock_r.center(),
                                Vec2::splat(7.0),
                            );
                            lp.rect_filled(
                                knot,
                                1.5,
                                if app.prop_aspect_lock { p.accent } else { p.well },
                            );
                            lp.rect_stroke(
                                knot,
                                1.5,
                                Stroke::new(1.0, br_col),
                                egui::StrokeKind::Inside,
                            );
                            if lock_btn
                                .on_hover_text(if app.prop_aspect_lock {
                                    "Aspect ratio locked (click to unlock)"
                                } else {
                                    "Constrain Width/Height aspect ratio"
                                })
                                .clicked()
                            {
                                app.prop_aspect_lock = !app.prop_aspect_lock;
                            }
                            Grid::new("prop_wh_xy_grid")
                                .num_columns(4)
                                .min_col_width(14.0)
                                .spacing([3.0, 3.0])
                                .show(ui, |ui| {
                                    ui.label(RichText::new("W:").small().color(p.text_dim));
                                    let w_resp = ui.add_sized(
                                        [44.0, 18.0],
                                        egui::DragValue::new(&mut w)
                                            .speed(1.0)
                                            .range(1.0..=16384.0),
                                    );
                                    if w_resp.drag_started() || w_resp.gained_focus() {
                                        app.push_undo("Resize Object");
                                    }
                                    w_changed = w_resp.changed();
                                    ui.label(RichText::new("X:").small().color(p.text_dim));
                                    let x_resp = ui.add_sized(
                                        [44.0, 18.0],
                                        egui::DragValue::new(&mut x).speed(1.0),
                                    );
                                    if x_resp.drag_started() || x_resp.gained_focus() {
                                        app.push_undo("Move Object");
                                    }
                                    pos_changed |= x_resp.changed();
                                    ui.end_row();

                                    ui.label(RichText::new("H:").small().color(p.text_dim));
                                    let h_resp = ui.add_sized(
                                        [44.0, 18.0],
                                        egui::DragValue::new(&mut h)
                                            .speed(1.0)
                                            .range(1.0..=16384.0),
                                    );
                                    if h_resp.drag_started() || h_resp.gained_focus() {
                                        app.push_undo("Resize Object");
                                    }
                                    h_changed = h_resp.changed();
                                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                                    let y_resp = ui.add_sized(
                                        [44.0, 18.0],
                                        egui::DragValue::new(&mut y).speed(1.0),
                                    );
                                    if y_resp.drag_started() || y_resp.gained_focus() {
                                        app.push_undo("Move Object");
                                    }
                                    pos_changed |= y_resp.changed();
                                    ui.end_row();
                                });
                        });
                        if w_changed && app.prop_aspect_lock {
                            h = (w * (orig_h / orig_w)).max(1.0);
                        } else if h_changed && app.prop_aspect_lock {
                            w = (h * (orig_w / orig_h)).max(1.0);
                        }
                        if w_changed || h_changed || pos_changed {
                            app.set_selected_bounds(Vec2::new(x, y), Vec2::new(x + w, y + h));
                        }
                    }
                });

                ui.separator();

                // ── Column 2: CS6 Fill (Swatch + 4 Fill Mode buttons, Edge + Feather, Texture + Amount + Transparent) ──
                if !is_bitmap_or_slice {
                    ui.vertical(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                        // Row 1: Fill swatch + 4 CS6 Fill Mode toggles [None] [Solid] [Gradient] [Pattern/Texture]
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                            let (fill_ic_r, _) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            icons::draw(
                                ui.painter(),
                                fill_ic_r.shrink(1.0),
                                icons::Icon::Fill,
                                p.text_dim,
                                1.1,
                            );
                            let grad_pop_id = egui::Id::unique("prop_gradient_editor_open");
                            let grad_anchor_id = egui::Id::unique("prop_gradient_editor_anchor");
                            let mut grad_pop_open =
                                ui.ctx().data(|d| d.get_temp::<bool>(grad_pop_id).unwrap_or(false));
                            let is_none = obj.fill.is_none() && obj.gradient.is_none();
                            let is_grad = obj.gradient.is_some();
                            let is_tex = !is_none
                                && !is_grad
                                && obj.fill_texture != crate::doc::FillTexture::None;
                            let is_solid = !is_none && !is_grad && !is_tex;

                            if let Some(g) = obj.gradient.as_ref() {
                                // Fireworks CS6 gradient swatch button — opens the floating Gradient Editor
                                let (sw_rect, sw_resp) = ui.allocate_exact_size(
                                    Vec2::new(26.0, 18.0),
                                    Sense::click(),
                                );
                                let sw_painter = ui.painter();
                                paint_checkerboard(sw_painter, sw_rect.shrink(1.0), 4.0);
                                let segs = 12usize;
                                let inner = sw_rect.shrink(1.0);
                                for s in 0..segs {
                                    let t0 = s as f32 / segs as f32;
                                    let t1 = (s + 1) as f32 / segs as f32;
                                    let seg_r = egui::Rect::from_min_max(
                                        egui::pos2(inner.left() + inner.width() * t0, inner.top()),
                                        egui::pos2(inner.left() + inner.width() * t1, inner.bottom()),
                                    );
                                    sw_painter.rect_filled(seg_r, 0.0, g.sample_t((t0 + t1) * 0.5));
                                }
                                sw_painter.rect_stroke(
                                    sw_rect,
                                    2.0,
                                    Stroke::new(
                                        1.0,
                                        if grad_pop_open || sw_resp.hovered() {
                                            p.accent
                                        } else {
                                            p.stroke
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                // Corner dropdown indicator
                                let tri = vec![
                                    egui::pos2(sw_rect.right() - 6.0, sw_rect.bottom() - 2.0),
                                    egui::pos2(sw_rect.right() - 2.0, sw_rect.bottom() - 2.0),
                                    egui::pos2(sw_rect.right() - 2.0, sw_rect.bottom() - 6.0),
                                ];
                                sw_painter.add(egui::Shape::convex_polygon(
                                    tri,
                                    p.text,
                                    Stroke::NONE,
                                ));
                                if sw_resp
                                    .on_hover_text("Click to open Gradient Editor")
                                    .clicked()
                                {
                                    grad_pop_open = !grad_pop_open;
                                    ui.ctx().data_mut(|d| {
                                        d.insert_temp(grad_pop_id, grad_pop_open);
                                        d.insert_temp(
                                            grad_anchor_id,
                                            egui::pos2(sw_rect.left(), sw_rect.top()),
                                        );
                                    });
                                }
                            } else {
                                let mut fc = obj.fill.unwrap_or(app.fill);
                                let mut has_fill = obj.fill.is_some();
                                if cs6_color_button(
                                    ui,
                                    "prop_obj_fill_swatch",
                                    p,
                                    &mut fc,
                                    Some(&mut has_fill),
                                ) {
                                    if has_fill {
                                        app.fill = fc;
                                        app.set_selected_fill(Some(fc));
                                    } else {
                                        app.set_selected_fill(None);
                                    }
                                }
                            }

                            ui.add_space(6.0);
                            // Crisp custom-painted CS6 Fill Type segmented buttons: None / Solid / Gradient / Pattern
                            let draw_fill_type_btn =
                                |ui: &mut Ui, selected: bool, kind: u8, tip: &str| {
                                    let (r, resp) = ui
                                        .allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
                                    #[cfg(test)]
                                    ui.ctx().data_mut(|d| {
                                        d.insert_temp(
                                            egui::Id::unique(("prop_fill_type_btn_rect", kind)),
                                            r,
                                        );
                                    });
                                    resp.widget_info(|| {
                                        egui::WidgetInfo::selected(
                                            egui::Role::Button,
                                            true,
                                            selected,
                                            tip,
                                        )
                                    });
                                    if ui.is_rect_visible(r) {
                                        let painter = ui.painter();
                                        let bg = if selected {
                                            p.accent.gamma_multiply(0.28)
                                        } else if resp.hovered() {
                                            p.well
                                        } else {
                                            p.panel_alt
                                        };
                                        let border = if selected || resp.hovered() {
                                            p.accent
                                        } else {
                                            p.stroke
                                        };
                                        painter.rect_filled(r, 2.0, bg);
                                        painter.rect_stroke(
                                            r,
                                            2.0,
                                            Stroke::new(1.0, border),
                                            egui::StrokeKind::Inside,
                                        );
                                        let box_r = r.shrink(4.5);
                                        match kind {
                                            0 => {
                                                // No Fill: crisp white/light box with red diagonal slash
                                                painter.rect_stroke(
                                                    box_r,
                                                    0.5,
                                                    Stroke::new(1.0, p.text_dim),
                                                    egui::StrokeKind::Inside,
                                                );
                                                painter.line_segment(
                                                    [box_r.left_bottom(), box_r.right_top()],
                                                    Stroke::new(1.6, Color32::from_rgb(225, 72, 72)),
                                                );
                                            }
                                            1 => {
                                                // Solid Fill: clean filled square
                                                painter.rect_filled(
                                                    box_r,
                                                    0.5,
                                                    if selected { Color32::WHITE } else { p.text },
                                                );
                                            }
                                            2 => {
                                                // Gradient Fill: smooth 5-band left-to-right tonal ramp
                                                let bands = 5;
                                                let bw = box_r.width() / bands as f32;
                                                for b in 0..bands {
                                                    let t = b as f32 / (bands - 1) as f32;
                                                    let alpha = 0.18 + t * 0.82;
                                                    let br = Rect::from_min_size(
                                                        egui::pos2(
                                                            box_r.left() + b as f32 * bw,
                                                            box_r.top(),
                                                        ),
                                                        Vec2::new(bw + 0.5, box_r.height()),
                                                    );
                                                    painter.rect_filled(
                                                        br,
                                                        0.0,
                                                        p.text.gamma_multiply(alpha),
                                                    );
                                                }
                                                painter.rect_stroke(
                                                    box_r,
                                                    0.5,
                                                    Stroke::new(1.0, p.text_dim),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }
                                            _ => {
                                                // Pattern / Texture Fill: crisp 3x3 checkerboard
                                                let cell = box_r.width() / 3.0;
                                                for row in 0..3 {
                                                    for col in 0..3 {
                                                        let c = if (row + col) % 2 == 0 {
                                                            p.text
                                                        } else {
                                                            p.text.gamma_multiply(0.20)
                                                        };
                                                        let cr = Rect::from_min_size(
                                                            egui::pos2(
                                                                box_r.left() + col as f32 * cell,
                                                                box_r.top() + row as f32 * cell,
                                                            ),
                                                            Vec2::splat(cell),
                                                        );
                                                        painter.rect_filled(cr, 0.0, c);
                                                    }
                                                }
                                                painter.rect_stroke(
                                                    box_r,
                                                    0.5,
                                                    Stroke::new(1.0, p.text_dim),
                                                    egui::StrokeKind::Inside,
                                                );
                                            }
                                        }
                                    }
                                    resp.on_hover_text(tip)
                                };

                            if draw_fill_type_btn(ui, is_none, 0, "No Fill").clicked() {
                                app.set_selected_fill(None);
                                app.set_selected_gradient(None);
                                ui.ctx().data_mut(|d| d.insert_temp(grad_pop_id, false));
                            }
                            if draw_fill_type_btn(ui, is_solid, 1, "Solid Fill").clicked() {
                                app.set_selected_gradient(None);
                                ui.ctx().data_mut(|d| d.insert_temp(grad_pop_id, false));
                                if obj.fill.is_none() {
                                    app.set_selected_fill(Some(app.fill));
                                }
                                if obj.fill_texture != crate::doc::FillTexture::None {
                                    app.set_selected_fill_texture(
                                        crate::doc::FillTexture::None,
                                        0.0,
                                        false,
                                    );
                                }
                            }
                            let grad_btn = draw_fill_type_btn(
                                ui,
                                is_grad,
                                2,
                                "Gradient Fill (click again or use swatch to edit)",
                            );
                            if grad_btn.clicked() {
                                if obj.gradient.is_none() {
                                    let start = obj.fill.unwrap_or(app.fill);
                                    let end = obj.stroke.unwrap_or(app.stroke);
                                    app.selected_gradient_stop = 0;
                                    app.set_selected_gradient(Some(GradientFill::new(start, end)));
                                } else {
                                    grad_pop_open = !grad_pop_open;
                                    ui.ctx().data_mut(|d| {
                                        d.insert_temp(grad_pop_id, grad_pop_open);
                                        d.insert_temp(
                                            grad_anchor_id,
                                            egui::pos2(
                                                grad_btn.rect.left() - 40.0,
                                                grad_btn.rect.top(),
                                            ),
                                        );
                                    });
                                }
                            }
                            if draw_fill_type_btn(ui, is_tex, 3, "Texture / Pattern Fill").clicked()
                            {
                                if obj.fill.is_none() {
                                    app.set_selected_fill(Some(app.fill));
                                }
                                app.set_selected_gradient(None);
                                let next_tex = if obj.fill_texture == crate::doc::FillTexture::None
                                {
                                    crate::doc::FillTexture::Grain
                                } else {
                                    obj.fill_texture
                                };
                                let next_amt = if obj.fill_texture_amount <= 0.0 {
                                    50.0
                                } else {
                                    obj.fill_texture_amount
                                };
                                app.set_selected_fill_texture(
                                    next_tex,
                                    next_amt,
                                    obj.fill_texture_transparent,
                                );
                            }
                        });

                        // Row 2: Gradient controls directly beneath Fill Type (when active)
                        if let Some(mut g) = obj.gradient.clone() {
                            g.normalize_stops();
                            g.normalize_opacity_stops();
                            let stop_count = g.active_stop_count();
                            app.selected_gradient_stop =
                                app.selected_gradient_stop.min(stop_count.saturating_sub(1));
                            let mut grad_changed = false;
                            let grad_pop_id = egui::Id::unique("prop_gradient_editor_open");
                            let grad_anchor_id = egui::Id::unique("prop_gradient_editor_anchor");
                            let mut grad_pop_open =
                                ui.ctx().data(|d| d.get_temp::<bool>(grad_pop_id).unwrap_or(false));

                            let bar_row = ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                                ui.add_sized(
                                    [50.0, 18.0],
                                    egui::Label::new(
                                        RichText::new("Grad:").small().color(p.text_dim),
                                    ),
                                );
                                egui::ComboBox::from_id_salt("prop_grad_kind")
                                    .width(74.0)
                                    .selected_text(g.kind.label())
                                    .show_ui(ui, |ui| {
                                        for kind in crate::doc::GradientKind::all() {
                                            if ui
                                                .selectable_label(g.kind == kind, kind.label())
                                                .clicked()
                                            {
                                                g.kind = kind;
                                                grad_changed = true;
                                            }
                                        }
                                    });
                                // Clickable checkerboard-backed live gradient bar
                                let (ramp_rect, ramp_resp) = ui.allocate_exact_size(
                                    Vec2::new(82.0, 16.0),
                                    egui::Sense::click(),
                                );
                                let painter = ui.painter();
                                paint_checkerboard(painter, ramp_rect.shrink(1.0), 4.0);
                                let segs = 28usize;
                                let inner = ramp_rect.shrink(1.0);
                                for s in 0..segs {
                                    let t0 = s as f32 / segs as f32;
                                    let t1 = (s + 1) as f32 / segs as f32;
                                    let col = g.sample_t((t0 + t1) * 0.5);
                                    let seg_r = egui::Rect::from_min_max(
                                        egui::pos2(
                                            inner.left() + inner.width() * t0,
                                            inner.top(),
                                        ),
                                        egui::pos2(
                                            inner.left() + inner.width() * t1,
                                            inner.bottom(),
                                        ),
                                    );
                                    painter.rect_filled(seg_r, 0.0, col);
                                }
                                painter.rect_stroke(
                                    ramp_rect,
                                    2.0,
                                    egui::Stroke::new(
                                        1.0,
                                        if grad_pop_open || ramp_resp.hovered() {
                                            p.accent
                                        } else {
                                            p.stroke
                                        },
                                    ),
                                    egui::StrokeKind::Middle,
                                );
                                if ramp_resp
                                    .on_hover_text("Click to open multi-stop Gradient Editor")
                                    .clicked()
                                {
                                    grad_pop_open = !grad_pop_open;
                                    ui.ctx().data_mut(|d| {
                                        d.insert_temp(grad_pop_id, grad_pop_open);
                                        d.insert_temp(
                                            grad_anchor_id,
                                            egui::pos2(ramp_rect.left() - 60.0, ramp_rect.top()),
                                        );
                                    });
                                }
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Edit").small())
                                            .selected(grad_pop_open)
                                            .min_size(Vec2::new(30.0, 16.0)),
                                    )
                                    .on_hover_text(
                                        "Open floating Gradient Editor (color & opacity stops)",
                                    )
                                    .clicked()
                                {
                                    grad_pop_open = !grad_pop_open;
                                    ui.ctx().data_mut(|d| {
                                        d.insert_temp(grad_pop_id, grad_pop_open);
                                        d.insert_temp(
                                            grad_anchor_id,
                                            egui::pos2(ramp_rect.left() - 60.0, ramp_rect.top()),
                                        );
                                    });
                                }
                                if ui
                                    .small_button("⇄")
                                    .on_hover_text("Reverse gradient stops")
                                    .clicked()
                                {
                                    g.reverse();
                                    grad_changed = true;
                                }
                            });

                            if grad_pop_open {
                                let anchor = ui
                                    .ctx()
                                    .data(|d| d.get_temp::<egui::Pos2>(grad_anchor_id))
                                    .unwrap_or_else(|| {
                                        egui::pos2(
                                            bar_row.response.rect.left(),
                                            bar_row.response.rect.top(),
                                        )
                                    });
                                let (pop_changed, keep_open) = show_gradient_editor_popover(
                                    ui.ctx(),
                                    p,
                                    anchor,
                                    &mut g,
                                    &mut app.selected_gradient_stop,
                                );
                                if pop_changed {
                                    grad_changed = true;
                                }
                                if !keep_open {
                                    ui.ctx().data_mut(|d| d.insert_temp(grad_pop_id, false));
                                }
                            }

                            if grad_changed {
                                app.set_selected_gradient(Some(g));
                            }
                        }

                        // Row 3: Edge (Hard / Anti-Alias / Feather) + Feather Radius
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(48.0, 18.0),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new("Edge:").small().color(p.text_dim));
                                },
                            );
                            let mut cur_edge = obj.fill_edge;
                            let mut cur_feather = obj.fill_feather;
                            let mut edge_changed = false;
                            egui::ComboBox::from_id_salt("prop_fill_edge")
                                .width(92.0)
                                .selected_text(cur_edge.label())
                                .show_ui(ui, |ui| {
                                    for edge in crate::doc::FillEdge::ALL {
                                        if ui
                                            .selectable_label(cur_edge == edge, edge.label())
                                            .clicked()
                                        {
                                            cur_edge = edge;
                                            if edge == crate::doc::FillEdge::Feather
                                                && cur_feather <= 0.0
                                            {
                                                cur_feather = 10.0;
                                            }
                                            edge_changed = true;
                                        }
                                    }
                                });
                            let feather_resp = ui
                                .add_enabled(
                                    cur_edge == crate::doc::FillEdge::Feather,
                                    egui::DragValue::new(&mut cur_feather)
                                        .speed(0.5)
                                        .range(0.0..=100.0)
                                        .suffix(" px"),
                                )
                                .on_hover_text("Feather radius");
                            if feather_resp.drag_started() || feather_resp.gained_focus() {
                                app.push_undo("Edit Fill Feather");
                            }
                            if feather_resp.changed() {
                                edge_changed = true;
                            }
                            if edge_changed {
                                app.set_selected_fill_edge(cur_edge, cur_feather);
                            }
                        });

                        // Row 4: Texture dropdown + Intensity % (aligned with Edge row above)
                        let mut active_tex = obj.fill_texture;
                        let mut cur_tex = obj.fill_texture;
                        let mut cur_amt = obj.fill_texture_amount;
                        let mut cur_trans = obj.fill_texture_transparent;
                        let mut tex_changed = false;
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            ui.allocate_ui_with_layout(
                                Vec2::new(48.0, 18.0),
                                egui::Layout::right_to_left(egui::Align::Center),
                                |ui| {
                                    ui.label(RichText::new("Texture:").small().color(p.text_dim));
                                },
                            );
                            egui::ComboBox::from_id_salt("prop_fill_texture")
                                .width(92.0)
                                .height(360.0)
                                .selected_text(cur_tex.label())
                                .show_ui(ui, |ui| {
                                    ui.set_min_width(160.0);
                                    if ui
                                        .selectable_label(
                                            cur_tex == crate::doc::FillTexture::None,
                                            "None",
                                        )
                                        .clicked()
                                    {
                                        cur_tex = crate::doc::FillTexture::None;
                                        tex_changed = true;
                                    }
                                    for &(cat_name, items) in crate::doc::FillTexture::CATEGORIES {
                                        ui.separator();
                                        ui.label(
                                            RichText::new(cat_name)
                                                .small()
                                                .strong()
                                                .color(p.accent),
                                        );
                                        for &tex in items {
                                            if ui
                                                .selectable_label(cur_tex == tex, tex.label())
                                                .clicked()
                                            {
                                                cur_tex = tex;
                                                if cur_amt <= 0.0 {
                                                    cur_amt = 50.0;
                                                }
                                                tex_changed = true;
                                            }
                                        }
                                    }
                                });
                            let amt_resp = ui
                                .add_enabled(
                                    cur_tex != crate::doc::FillTexture::None,
                                    egui::DragValue::new(&mut cur_amt)
                                        .speed(1.0)
                                        .range(0.0..=100.0)
                                        .suffix("%"),
                                )
                                .on_hover_text("Texture amount / intensity (0% to 100%)");
                            if amt_resp.drag_started() || amt_resp.gained_focus() {
                                app.push_undo("Edit Fill Texture");
                            }
                            if amt_resp.changed() {
                                tex_changed = true;
                            }
                        });
                        // Row 4b: Full "Transparent" checkbox aligned directly beneath the Texture dropdown (CS6 layout)
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            ui.add_space(52.0);
                            if ui
                                .add_enabled(
                                    cur_tex != crate::doc::FillTexture::None,
                                    egui::Checkbox::new(
                                        &mut cur_trans,
                                        RichText::new("Transparent").small(),
                                    ),
                                )
                                .on_hover_text("Transparent texture alpha knockout")
                                .changed()
                            {
                                tex_changed = true;
                            }
                        });
                        if tex_changed {
                            active_tex = cur_tex;
                            app.set_selected_fill_texture(cur_tex, cur_amt, cur_trans);
                        }

                        // Row 5: Texture Coordinate Space (Object bbox vs Global canvas), Scale & Angle
                        if active_tex != crate::doc::FillTexture::None {
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                                ui.add_space(50.0);
                                let local = obj.fill_texture_local;
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Obj").small())
                                            .selected(local)
                                            .min_size(Vec2::new(28.0, 18.0)),
                                    )
                                    .on_hover_text(
                                        "Object Space: anchor texture to this object's bounding box",
                                    )
                                    .clicked()
                                    && !local
                                {
                                    app.set_selected_fill_texture_local(true);
                                }
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("Global").small())
                                            .selected(!local)
                                            .min_size(Vec2::new(38.0, 18.0)),
                                    )
                                    .on_hover_text(
                                        "Global Space: anchor texture to the document canvas origin",
                                    )
                                    .clicked()
                                    && local
                                {
                                    app.set_selected_fill_texture_local(false);
                                }
                                ui.add_space(3.0);
                                let mut cur_scale = obj.fill_texture_scale;
                                let scale_resp = ui
                                    .add(
                                        egui::DragValue::new(&mut cur_scale)
                                            .speed(2.0)
                                            .range(10.0..=400.0)
                                            .suffix("%"),
                                    )
                                    .on_hover_text("Texture tile scale (10% to 400%)");
                                if scale_resp.drag_started() || scale_resp.gained_focus() {
                                    app.push_undo("Edit Texture Scale");
                                }
                                if scale_resp.changed() {
                                    app.set_selected_fill_texture_scale(cur_scale);
                                }
                                let mut cur_angle = obj.fill_texture_angle;
                                let angle_resp = ui
                                    .add(
                                        egui::DragValue::new(&mut cur_angle)
                                            .speed(1.0)
                                            .range(-180.0..=180.0)
                                            .suffix("°"),
                                    )
                                    .on_hover_text("Texture angle / orientation (-180° to 180°)");
                                if angle_resp.drag_started() || angle_resp.gained_focus() {
                                    app.push_undo("Edit Texture Angle");
                                }
                                if angle_resp.changed() {
                                    app.set_selected_fill_texture_angle(cur_angle);
                                }
                            });
                        }
                    });

                    ui.separator();
                }

                // ── Column 3: CS6 Stroke (Swatch, Tip Size, Stroke Style, Inside/Center/Outside, Edge) & Shape Params ──
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                    if !is_bitmap_or_slice {
                        // Row 1: Fireworks CS6 Pencil icon + Stroke swatch + Width + Stroke Category/Style
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                            let (stroke_ic_r, stroke_ic_resp) =
                                ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                            icons::draw(
                                ui.painter(),
                                stroke_ic_r.shrink(1.0),
                                icons::Icon::Pencil,
                                p.text_dim,
                                1.1,
                            );
                            stroke_ic_resp.on_hover_text("Stroke Color");
                            let mut sc = obj.stroke.unwrap_or(app.stroke);
                            let mut has_stroke = obj.stroke.is_some();
                            if cs6_color_button(
                                ui,
                                "prop_obj_stroke_swatch",
                                p,
                                &mut sc,
                                Some(&mut has_stroke),
                            ) {
                                if has_stroke {
                                    app.stroke = sc;
                                    app.set_selected_stroke(Some(sc));
                                } else {
                                    app.set_selected_stroke(None);
                                }
                            }
                            let mut width = obj.width;
                            let w_resp = ui
                                .add(
                                    egui::DragValue::new(&mut width)
                                        .speed(0.5)
                                        .range(0.0..=64.0)
                                        .suffix(" px"),
                                )
                                .on_hover_text("Stroke Tip Size");
                            if w_resp.drag_started() || w_resp.gained_focus() {
                                app.push_undo("Edit Stroke Width");
                            }
                            if w_resp.changed() {
                                app.set_selected_width(width);
                            }
                            let style_label = if obj.stroke.is_none() || obj.width <= 0.0 {
                                "None"
                            } else {
                                obj.stroke_style.label()
                            };
                            egui::ComboBox::from_id_salt("prop_stroke_style")
                                .width(84.0)
                                .selected_text(style_label)
                                .show_ui(ui, |ui| {
                                    if ui
                                        .selectable_label(obj.stroke.is_none(), "None")
                                        .clicked()
                                    {
                                        app.set_selected_stroke(None);
                                    }
                                    ui.separator();
                                    for st in crate::doc::StrokeStyle::ALL {
                                        if ui
                                            .selectable_label(
                                                obj.stroke.is_some() && obj.stroke_style == st,
                                                st.label(),
                                            )
                                            .clicked()
                                        {
                                            if obj.stroke.is_none() {
                                                app.set_selected_stroke(Some(app.stroke));
                                            }
                                            if obj.width <= 0.0 {
                                                app.set_selected_width(1.0);
                                            }
                                            app.set_selected_stroke_style(st);
                                        }
                                    }
                                });
                        });

                        // Row 2: Custom-painted CS6 Stroke Position [Inside] [Center] [Outside] + Stroke Edge softness
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                            for (pos, mode, tip) in [
                                (crate::doc::StrokePosition::Inside, 0u8, "Stroke Inside Path"),
                                (
                                    crate::doc::StrokePosition::Center,
                                    1u8,
                                    "Stroke Centered on Path",
                                ),
                                (
                                    crate::doc::StrokePosition::Outside,
                                    2u8,
                                    "Stroke Outside Path",
                                ),
                            ] {
                                let selected = obj.stroke_position == pos;
                                let (r, resp) =
                                    ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
                                #[cfg(test)]
                                ui.ctx().data_mut(|d| {
                                    d.insert_temp(
                                        egui::Id::unique(("prop_stroke_pos_btn_rect", mode)),
                                        r,
                                    );
                                });
                                resp.widget_info(|| {
                                    egui::WidgetInfo::selected(
                                        egui::Role::Button,
                                        true,
                                        selected,
                                        tip,
                                    )
                                });
                                if ui.is_rect_visible(r) {
                                    let painter = ui.painter();
                                    let bg = if selected {
                                        p.accent.gamma_multiply(0.28)
                                    } else if resp.hovered() {
                                        p.well
                                    } else {
                                        p.panel_alt
                                    };
                                    let border = if selected || resp.hovered() {
                                        p.accent
                                    } else {
                                        p.stroke
                                    };
                                    painter.rect_filled(r, 2.0, bg);
                                    painter.rect_stroke(
                                        r,
                                        2.0,
                                        Stroke::new(1.0, border),
                                        egui::StrokeKind::Inside,
                                    );
                                    let path_r = r.shrink(5.5);
                                    let fg = if selected { Color32::WHITE } else { p.text };
                                    match mode {
                                        0 => {
                                            // Inside: thick stroke inside path box
                                            painter.rect_stroke(
                                                path_r,
                                                0.0,
                                                Stroke::new(2.2, fg),
                                                egui::StrokeKind::Inside,
                                            );
                                            painter.rect_stroke(
                                                path_r,
                                                0.0,
                                                Stroke::new(0.9, p.text_dim),
                                                egui::StrokeKind::Outside,
                                            );
                                        }
                                        1 => {
                                            // Center: thick stroke straddling path box
                                            painter.rect_stroke(
                                                path_r,
                                                0.0,
                                                Stroke::new(2.2, fg),
                                                egui::StrokeKind::Middle,
                                            );
                                        }
                                        _ => {
                                            // Outside: thick stroke outside inner path box
                                            painter.rect_stroke(
                                                path_r.shrink(1.0),
                                                0.0,
                                                Stroke::new(2.2, fg),
                                                egui::StrokeKind::Outside,
                                            );
                                            painter.rect_stroke(
                                                path_r.shrink(1.0),
                                                0.0,
                                                Stroke::new(0.9, p.text_dim),
                                                egui::StrokeKind::Inside,
                                            );
                                        }
                                    }
                                }
                                if resp.on_hover_text(tip).clicked() {
                                    app.set_selected_stroke_position(pos);
                                }
                            }
                            ui.add_space(6.0);
                            ui.label(RichText::new("Edge:").small().color(p.text_dim));
                            let mut s_edge = obj.stroke_edge;
                            let se_resp = ui
                                .add(
                                    egui::DragValue::new(&mut s_edge)
                                        .speed(1.0)
                                        .range(0.0..=100.0)
                                        .suffix("%"),
                                )
                                .on_hover_text("Stroke edge softness");
                            if se_resp.drag_started() || se_resp.gained_focus() {
                                app.push_undo("Edit Stroke Edge");
                            }
                            if se_resp.changed() {
                                app.set_selected_stroke_edge(s_edge);
                            }
                        });
                    }

                    // Row 3: Shape-specific parameters (Roundness, Smart Shape, Polygon/Star, Text, Slice, Group, etc.)
                    ui.horizontal_wrapped(|ui| {
                        if let Some(mut smart) = obj.smart_shape {
                            let mut changed = false;
                            let mut do_convert = false;
                            egui::Frame::new()
                                .fill(p.panel_alt)
                                .stroke(Stroke::new(1.0, p.stroke))
                                .corner_radius(3.0)
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(5.0, 3.0);
                                    ui.horizontal(|ui| {
                                        ui.label(
                                            RichText::new(format!("◆ {}", smart.kind.label()))
                                                .small()
                                                .strong()
                                                .color(p.accent),
                                        );
                                        ui.add_space(4.0);
                                        if ui
                                            .small_button("Reset")
                                            .on_hover_text("Reset shape parameters to defaults")
                                            .clicked()
                                        {
                                            let def = crate::doc::SmartShapeParams::default_for(
                                                smart.kind,
                                                smart.center,
                                            );
                                            smart.param1 = def.param1;
                                            smart.param2 = def.param2;
                                            changed = true;
                                        }
                                        if ui
                                            .small_button("Convert to Path")
                                            .on_hover_text(
                                                "Convert Smart Shape to editable Bezier Vector Path",
                                            )
                                            .clicked()
                                        {
                                            do_convert = true;
                                        }
                                    });
                                    ui.horizontal_wrapped(|ui| {
                                        changed |= smart_shape_controls_ui(ui, &mut smart, p);
                                    });
                                });
                            if do_convert {
                                app.convert_selected_to_path();
                                return;
                            }
                            if changed {
                                app.update_selected_smart_shape(smart);
                            }
                            return;
                        }
                        match &obj.kind {
                            Shape::Rect {
                                min,
                                max,
                                corner_radius,
                                ..
                            } => {
                                let unit_id = ui.make_persistent_id("prop_rect_roundness_pct");
                                let mut as_pct =
                                    ui.ctx().data(|d| d.get_temp::<bool>(unit_id).unwrap_or(false));
                                let max_r = ((max.x - min.x).abs().min((max.y - min.y).abs()) * 0.5)
                                    .max(1.0);
                                ui.label(RichText::new("Roundness:").small().color(p.text_dim));
                                let mut disp = if as_pct {
                                    (*corner_radius / max_r * 100.0).clamp(0.0, 100.0)
                                } else {
                                    *corner_radius
                                };
                                let cr_resp = ui.add_sized(
                                    [48.0, 18.0],
                                    egui::DragValue::new(&mut disp)
                                        .speed(1.0)
                                        .range(if as_pct { 0.0..=100.0 } else { 0.0..=240.0 }),
                                );
                                if cr_resp.drag_started() || cr_resp.gained_focus() {
                                    app.push_undo("Adjust Corner Radius");
                                }
                                if cr_resp.changed() {
                                    let new_px = if as_pct {
                                        (disp / 100.0) * max_r
                                    } else {
                                        disp
                                    };
                                    app.set_selected_corner_radius(new_px);
                                }
                                egui::ComboBox::from_id_salt("prop_roundness_unit")
                                    .width(42.0)
                                    .selected_text(if as_pct { "%" } else { "px" })
                                    .show_ui(ui, |ui| {
                                        if ui.selectable_label(!as_pct, "px").clicked() {
                                            as_pct = false;
                                        }
                                        if ui.selectable_label(as_pct, "%").clicked() {
                                            as_pct = true;
                                        }
                                    });
                                ui.ctx().data_mut(|d| d.insert_temp(unit_id, as_pct));
                            }
                            Shape::Polygon {
                                sides,
                                star_inner,
                                angle_rad,
                                ..
                            } => {
                                let mut s = *sides;
                                let mut inner = *star_inner;
                                let is_star = inner < 0.99;
                                if ui.selectable_label(!is_star, "Polygon").clicked() {
                                    app.push_undo("Switch to Polygon");
                                    app.set_selected_polygon_params(s, 1.0);
                                }
                                if ui.selectable_label(is_star, "Star").clicked() {
                                    app.push_undo("Switch to Star");
                                    app.set_selected_polygon_params(
                                        s,
                                        app.star_ratio.clamp(0.15, 0.85),
                                    );
                                }
                                ui.label(RichText::new("Sides:").small().color(p.text_dim));
                                if ui.small_button("−").on_hover_text("Fewer sides/points").clicked()
                                    && s > 3
                                {
                                    app.push_undo("Adjust Sides");
                                    app.set_selected_polygon_params(s - 1, inner);
                                }
                                let s_resp = ui.add(egui::DragValue::new(&mut s).range(3..=100));
                                if s_resp.drag_started() || s_resp.gained_focus() {
                                    app.push_undo("Adjust Smart Shape");
                                }
                                if s_resp.changed() {
                                    app.set_selected_polygon_params(s, inner);
                                }
                                if ui.small_button("+").on_hover_text("More sides/points").clicked()
                                    && s < 100
                                {
                                    app.push_undo("Adjust Sides");
                                    app.set_selected_polygon_params(s + 1, inner);
                                }
                                ui.label(RichText::new("Inner:").small().color(p.text_dim));
                                let mut pct = (inner * 100.0).clamp(10.0, 100.0);
                                let ratio_resp = ui.add(
                                    egui::Slider::new(&mut pct, 10.0..=100.0).suffix("%"),
                                );
                                if ratio_resp.drag_started() || ratio_resp.gained_focus() {
                                    app.push_undo("Adjust Star Pointiness");
                                }
                                if ratio_resp.changed() {
                                    inner = (pct / 100.0).clamp(0.10, 1.0);
                                    app.set_selected_polygon_params(s, inner);
                                }
                                ui.label(RichText::new("Angle:").small().color(p.text_dim));
                                let mut deg = angle_rad.to_degrees();
                                let ang_resp = ui.add(
                                    egui::DragValue::new(&mut deg)
                                        .range(-180.0..=180.0)
                                        .speed(1.0)
                                        .suffix("°"),
                                );
                                if ang_resp.drag_started() || ang_resp.gained_focus() {
                                    app.push_undo("Rotate Polygon/Star");
                                }
                                if ang_resp.changed() {
                                    app.set_selected_polygon_angle(deg);
                                }
                                if ui.small_button("Convert to Path").clicked() {
                                    app.convert_selected_to_path();
                                }
                            }
                            Shape::Text {
                                text,
                                size,
                                bold,
                                italic,
                                font_family,
                                ..
                            } => {
                                if ui
                                    .small_button(format!(
                                        "✎ Edit Text ({} chars)",
                                        text.chars().count()
                                    ))
                                    .on_hover_text(
                                        "Edit text inline on the canvas (double-click text)",
                                    )
                                    .clicked()
                                {
                                    app.tool = Tool::Text;
                                    app.focus_canvas = true;
                                    app.status = "Text tool active — click text on canvas to edit"
                                        .to_string();
                                }
                                let mut sz = *size;
                                let size_resp = ui.add(
                                    egui::DragValue::new(&mut sz)
                                        .range(6.0..=240.0)
                                        .suffix(" pt"),
                                );
                                if size_resp.drag_started() || size_resp.gained_focus() {
                                    app.push_undo("Text Size");
                                }
                                if size_resp.changed() {
                                    app.set_selected_text_size(sz);
                                }
                                let mut family = font_family.clone();
                                let all_families = app.font_catalog.family_names();
                                egui::ComboBox::from_id_salt("prop_text_font")
                                    .width(106.0)
                                    .selected_text(family.as_str())
                                    .show_ui(ui, |ui| {
                                        ui.horizontal(|ui| {
                                            ui.add(
                                                TextEdit::singleline(
                                                    &mut app.font_catalog.search_query,
                                                )
                                                .hint_text("Filter fonts…")
                                                .desired_width(110.0),
                                            );
                                            if ui
                                                .small_button("↻")
                                                .on_hover_text("Reload OS System Fonts")
                                                .clicked()
                                            {
                                                app.reload_system_fonts();
                                            }
                                        });
                                        ui.separator();
                                        let q = app.font_catalog.search_query.to_ascii_lowercase();
                                        egui::ScrollArea::vertical().max_height(240.0).show(
                                            ui,
                                            |ui| {
                                                for fam in &all_families {
                                                    if !q.is_empty()
                                                        && !fam.to_ascii_lowercase().contains(&q)
                                                    {
                                                        continue;
                                                    }
                                                    let tag = app
                                                        .font_catalog
                                                        .entries
                                                        .get(fam)
                                                        .map(|e| e.origin.label())
                                                        .unwrap_or("");
                                                    let label =
                                                        if tag.is_empty() || tag == "Built-in" {
                                                            fam.clone()
                                                        } else {
                                                            format!("{fam}  ({tag})")
                                                        };
                                                    if ui
                                                        .selectable_label(family == *fam, label)
                                                        .clicked()
                                                    {
                                                        family = fam.clone();
                                                        app.set_selected_font_family(fam);
                                                    }
                                                }
                                            },
                                        );
                                        ui.separator();
                                        ui.label(
                                            RichText::new(format!(
                                                "{} loaded · {} OS fonts",
                                                app.font_catalog.loaded_count(),
                                                app.font_catalog.system_count()
                                            ))
                                            .small()
                                            .color(p.text_dim),
                                        );
                                    });
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("B").strong())
                                            .selected(*bold),
                                    )
                                    .on_hover_text("Toggle Bold (Ctrl+B)")
                                    .clicked()
                                {
                                    app.toggle_selected_text_bold();
                                }
                                if ui
                                    .add(
                                        egui::Button::new(RichText::new("I").italics())
                                            .selected(*italic),
                                    )
                                    .on_hover_text("Toggle Italic (Ctrl+I)")
                                    .clicked()
                                {
                                    app.toggle_selected_text_italic();
                                }
                                if ui
                                    .selectable_label(
                                        obj.text_style.underline,
                                        RichText::new("U").underline(),
                                    )
                                    .on_hover_text("Underline")
                                    .clicked()
                                {
                                    app.toggle_selected_text_underline();
                                }
                                for (align, glyph, tip) in [
                                    (crate::doc::TextAlign::Left, "◧", "Align Left"),
                                    (crate::doc::TextAlign::Center, "◫", "Align Center"),
                                    (crate::doc::TextAlign::Right, "◨", "Align Right"),
                                ] {
                                    if ui
                                        .selectable_label(obj.text_style.align == align, glyph)
                                        .on_hover_text(tip)
                                        .clicked()
                                    {
                                        app.set_selected_text_align(align);
                                    }
                                }
                            }
                            Shape::Slice {
                                url,
                                alt,
                                target,
                                format,
                                is_hotspot,
                                hotspot_shape,
                                ..
                            } => {
                                let mut u_edit = url.clone();
                                let mut a_edit = alt.clone();
                                let mut t_edit = target.clone();
                                let mut f_edit = match format.as_str() {
                                    "PNG 32" => "PNG32".to_string(),
                                    "PNG 24" => "PNG24".to_string(),
                                    "PNG 8" => "PNG8".to_string(),
                                    "" => "PNG32".to_string(),
                                    _ => format.clone(),
                                };
                                let mut sl_changed = false;
                                if *is_hotspot {
                                    ui.label(RichText::new("Shape:").small().color(p.text_dim));
                                    egui::ComboBox::from_id_salt("prop_hotspot_shape")
                                        .width(86.0)
                                        .selected_text(hotspot_shape.label())
                                        .show_ui(ui, |ui| {
                                            for hs in crate::doc::HotspotShape::ALL {
                                                if ui
                                                    .selectable_label(
                                                        *hotspot_shape == hs,
                                                        hs.label(),
                                                    )
                                                    .clicked()
                                                {
                                                    app.set_selected_hotspot_shape(hs);
                                                }
                                            }
                                        });
                                } else {
                                    ui.label(RichText::new("Export:").small().color(p.text_dim));
                                    let display_fmt = match f_edit.as_str() {
                                        "PNG32" => "PNG 32",
                                        "PNG24" => "PNG 24",
                                        "PNG8" => "PNG 8",
                                        other => other,
                                    };
                                    egui::ComboBox::from_id_salt("prop_slice_format")
                                        .width(86.0)
                                        .selected_text(display_fmt)
                                        .show_ui(ui, |ui| {
                                            for (val, lbl) in [
                                                ("PNG32", "PNG 32"),
                                                ("PNG24", "PNG 24"),
                                                ("PNG8", "PNG 8"),
                                                ("JPEG", "JPEG"),
                                                ("GIF", "GIF"),
                                                ("WebP", "WebP"),
                                                ("SVG", "SVG"),
                                            ] {
                                                if ui.selectable_label(f_edit == val, lbl).clicked()
                                                {
                                                    app.push_undo("Change Slice Format");
                                                    f_edit = val.to_string();
                                                    sl_changed = true;
                                                }
                                            }
                                        });
                                }
                                ui.label(RichText::new("Link:").small().color(p.text_dim));
                                let u_resp =
                                    ui.add(TextEdit::singleline(&mut u_edit).desired_width(120.0));
                                if u_resp.gained_focus() {
                                    app.push_undo("Edit Slice Link");
                                }
                                sl_changed |= u_resp.changed();
                                ui.label(RichText::new("Alt:").small().color(p.text_dim));
                                let a_resp =
                                    ui.add(TextEdit::singleline(&mut a_edit).desired_width(84.0));
                                if a_resp.gained_focus() {
                                    app.push_undo("Edit Slice Alt");
                                }
                                sl_changed |= a_resp.changed();
                                ui.label(RichText::new("Target:").small().color(p.text_dim));
                                egui::ComboBox::from_id_salt("prop_slice_target")
                                    .width(68.0)
                                    .selected_text(if t_edit.is_empty() {
                                        "(None)"
                                    } else {
                                        t_edit.as_str()
                                    })
                                    .show_ui(ui, |ui| {
                                        for (val, lbl) in [
                                            ("", "(None)"),
                                            ("_self", "_self"),
                                            ("_blank", "_blank"),
                                            ("_parent", "_parent"),
                                            ("_top", "_top"),
                                        ] {
                                            if ui.selectable_label(t_edit == val, lbl).clicked() {
                                                app.push_undo("Change Slice Target");
                                                t_edit = val.to_string();
                                                sl_changed = true;
                                            }
                                        }
                                    });
                                if ui.small_button("Behaviors…").clicked() {
                                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                                }
                                if sl_changed {
                                    app.set_selected_slice_details(u_edit, a_edit, t_edit, f_edit);
                                }
                            }
                            Shape::Gradient { radial, .. } => {
                                let mut r = *radial;
                                if ui.checkbox(&mut r, "Radial Gradient").changed() {
                                    app.set_selected_gradient_radial(r);
                                }
                            }
                            Shape::Group { children } => {
                                ui.label(
                                    RichText::new(format!("Group ({} members)", children.len()))
                                        .small()
                                        .color(p.text_dim),
                                );
                                if ui.small_button("Ungroup (Ctrl+Shift+G)").clicked() {
                                    app.ungroup_selected();
                                }
                            }
                            _ => {}
                        };
                    });
                    if !is_bitmap_or_slice && !matches!(obj.kind, Shape::Group { .. }) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            ui.menu_button("Edit Stroke", |ui| {
                                ui.set_min_width(210.0);
                                ui.label(
                                    RichText::new("Stroke Options")
                                        .small()
                                        .strong()
                                        .color(p.text),
                                );
                                ui.separator();
                                let mut sw = obj.width;
                                if ui
                                    .add(
                                        egui::Slider::new(&mut sw, 0.0..=64.0)
                                            .text("Tip Size")
                                            .suffix(" px"),
                                    )
                                    .changed()
                                {
                                    app.set_selected_width(sw);
                                }
                                let mut se = obj.stroke_edge;
                                if ui
                                    .add(
                                        egui::Slider::new(&mut se, 0.0..=100.0)
                                            .text("Edge Softness")
                                            .suffix("%"),
                                    )
                                    .changed()
                                {
                                    app.set_selected_stroke_edge(se);
                                }
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Position:").small().color(p.text_dim));
                                    for (pos, lbl) in [
                                        (crate::doc::StrokePosition::Inside, "Inside"),
                                        (crate::doc::StrokePosition::Center, "Center"),
                                        (crate::doc::StrokePosition::Outside, "Outside"),
                                    ] {
                                        if ui
                                            .selectable_label(obj.stroke_position == pos, lbl)
                                            .clicked()
                                        {
                                            app.set_selected_stroke_position(pos);
                                        }
                                    }
                                });
                                ui.separator();
                                if ui.button("Remove Stroke").clicked() {
                                    app.set_selected_stroke(None);
                                    ui.close();
                                }
                            });
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(format!("Layer {}", app.selected_layer + 1))
                                    .small()
                                    .color(p.text_dim),
                            );
                        });
                    }

                    if matches!(obj.kind, Shape::Bitmap { .. }) {
                        let mut insets = obj.nine_slice.unwrap_or([0.0; 4]);
                        let mut responses = Vec::new();
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("9-slice:").small().color(p.text_dim));
                            for (index, label) in ["L", "T", "R", "B"].iter().enumerate() {
                                responses.push(
                                    ui.add(
                                        egui::DragValue::new(&mut insets[index])
                                            .speed(1.0)
                                            .range(0.0..=512.0)
                                            .prefix(format!("{label} ")),
                                    )
                                    .on_hover_text("Inset in source pixels"),
                                );
                            }
                        });
                        if responses
                            .iter()
                            .any(|r| r.drag_started() || r.gained_focus())
                        {
                            app.push_undo("9-Slice Insets");
                        }
                        if responses.iter().any(|r| r.changed()) {
                            app.set_selected_nine_slice(if insets.iter().all(|v| *v <= 0.0) {
                                None
                            } else {
                                Some(insets)
                            });
                            app.doc_mut().dirty = true;
                        }
                        ui.horizontal(|ui| {
                            if ui
                                .small_button("img2svg Studio…")
                                .on_hover_text(
                                    "Open the interactive img2svg Raster-to-Vector vectorizer window",
                                )
                                .clicked()
                            {
                                app.show_img2svg_studio = true;
                            }
                            if ui
                                .small_button("Quick Trace")
                                .on_hover_text("Immediately trace this bitmap with current img2svg settings")
                                .clicked()
                            {
                                let opts = app.img2svg_options;
                                app.trace_selected_bitmap_to_vector(opts);
                            }
                        });
                    }
                    if app.tool == Tool::Distort {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new("Distort grid:").small().color(p.text_dim));
                            ui.add(egui::DragValue::new(&mut app.distort_grid).range(1..=4));
                        });
                    }
                });

                ui.separator();

                // ── Column 4: CS6 Opacity + Blend Mode (top) & Recessed Live Filters Box (bottom) ──
                ui.vertical(|ui| {
                    const COL4_W: f32 = 250.0;
                    ui.set_min_width(COL4_W);
                    ui.set_max_width(COL4_W);
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    ui.horizontal(|ui| {
                        ui.set_min_width(COL4_W);
                        ui.set_max_width(COL4_W);
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        // Fireworks CS6 checkerboard opacity icon
                        let (op_ic_r, op_ic_resp) =
                            ui.allocate_exact_size(Vec2::splat(14.0), Sense::hover());
                        paint_checkerboard(ui.painter(), op_ic_r.shrink(1.0), 3.5);
                        ui.painter().rect_stroke(
                            op_ic_r,
                            1.5,
                            Stroke::new(1.0, p.stroke),
                            egui::StrokeKind::Inside,
                        );
                        op_ic_resp.on_hover_text("Object Opacity");
                        let mut op = obj.opacity * 100.0;
                        let op_resp = ui
                            .add_sized(
                                Vec2::new(46.0, 18.0),
                                egui::DragValue::new(&mut op)
                                    .speed(1.0)
                                    .range(0.0..=100.0)
                                    .suffix("%"),
                            )
                            .on_hover_text("Object Opacity (0%–100%)");
                        if op_resp.drag_started() || op_resp.gained_focus() {
                            app.push_undo("Edit Opacity");
                        }
                        if op_resp.changed() {
                            app.set_selected_opacity(op / 100.0);
                        }
                        if !matches!(obj.kind, Shape::Slice { .. }) {
                            let combo_id = egui::Id::unique("prop_blend_mode");
                            let was_open_id = egui::Id::unique("prop_blend_mode_was_open");
                            let is_open_now = egui::Popup::is_id_open(ui.ctx(), combo_id);
                            let was_open = ui
                                .ctx()
                                .data(|d| d.get_temp::<bool>(was_open_id).unwrap_or(false));
                            let scroll_to_active = is_open_now && !was_open;
                            ui.ctx()
                                .data_mut(|d| d.insert_temp(was_open_id, is_open_now));
                            egui::ComboBox::from_id_salt("prop_blend_mode")
                                .width(120.0)
                                .height(320.0)
                                .selected_text(obj.blend_mode.label())
                                .show_ui(ui, |ui| {
                                    ui.set_min_width(156.0);
                                    for (gi, group) in BlendMode::GROUPS.iter().enumerate() {
                                        if gi > 0 {
                                            ui.separator();
                                        }
                                        for &mode in *group {
                                            let is_selected = obj.blend_mode == mode;
                                            let resp =
                                                ui.selectable_label(is_selected, mode.label());
                                            if is_selected && scroll_to_active {
                                                resp.scroll_to_me(Some(egui::Align::Center));
                                            }
                                            if resp.clicked() {
                                                app.set_selected_blend_mode(mode);
                                            }
                                        }
                                    }
                                });
                        }
                        let add_resp = ui.menu_button(" + ", |ui| {
                            if ui.button("None").clicked() {
                                while !obj.effects.is_empty() && app.selected_object().is_some_and(|o| !o.effects.is_empty()) {
                                    app.remove_live_effect(0);
                                }
                                ui.close();
                            }
                            ui.menu_button("Options", |ui| {
                                if ui.button("Clear All Filters").clicked() {
                                    while app.selected_object().is_some_and(|o| !o.effects.is_empty()) {
                                        app.remove_live_effect(0);
                                    }
                                    ui.close();
                                }
                                if ui.button("Enable All Filters").clicked() {
                                    for i in 0..obj.effects.len() {
                                        app.toggle_live_effect(i, true);
                                    }
                                    ui.close();
                                }
                                if ui.button("Disable All Filters").clicked() {
                                    for i in 0..obj.effects.len() {
                                        app.toggle_live_effect(i, false);
                                    }
                                    ui.close();
                                }
                            });
                            ui.separator();
                            ui.menu_button("Adjust Color", |ui| {
                                if ui.button("Auto Levels").clicked() {
                                    app.add_live_effect(LiveEffect::Levels {
                                        black: 12.0,
                                        white: 242.0,
                                        gamma: 1.05,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Brightness/Contrast").clicked() {
                                    app.add_live_effect(LiveEffect::ColorAdjust {
                                        brightness: 8.0,
                                        contrast: 12.0,
                                        saturation: 0.0,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Color Fill").clicked() {
                                    app.add_live_effect(LiveEffect::ColorFill {
                                        color: Color32::from_rgb(235, 64, 52),
                                        opacity: 1.0,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Curves").clicked() {
                                    app.add_live_effect(LiveEffect::Curves {
                                        points: vec![(0.0, 0.0), (0.5, 0.58), (1.0, 1.0)],
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Hue/Saturation").clicked() {
                                    app.add_live_effect(LiveEffect::ColorAdjust {
                                        brightness: 0.0,
                                        contrast: 0.0,
                                        saturation: 25.0,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Invert").clicked() {
                                    app.add_live_effect(LiveEffect::Curves {
                                        points: vec![(0.0, 1.0), (1.0, 0.0)],
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Levels").clicked() {
                                    app.add_live_effect(LiveEffect::Levels {
                                        black: 0.0,
                                        white: 255.0,
                                        gamma: 1.0,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                            });
                            ui.menu_button("Bevel and Emboss", |ui| {
                                if ui.button("Inner Bevel").clicked() {
                                    app.add_live_effect(LiveEffect::Bevel {
                                        width: 3.0,
                                        highlight: Color32::from_white_alpha(200),
                                        shadow: Color32::from_black_alpha(150),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Outer Bevel").clicked() {
                                    app.add_live_effect(LiveEffect::Bevel {
                                        width: 4.0,
                                        highlight: Color32::from_white_alpha(180),
                                        shadow: Color32::from_black_alpha(165),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Raised Emboss").clicked() {
                                    app.add_live_effect(LiveEffect::Bevel {
                                        width: 2.5,
                                        highlight: Color32::from_white_alpha(220),
                                        shadow: Color32::from_black_alpha(140),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inset Emboss").clicked() {
                                    app.add_live_effect(LiveEffect::Bevel {
                                        width: 2.5,
                                        highlight: Color32::from_black_alpha(160),
                                        shadow: Color32::from_white_alpha(190),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                            });
                            ui.menu_button("Blur", |ui| {
                                if ui.button("Blur").clicked() {
                                    app.add_live_effect(LiveEffect::GaussianBlur {
                                        radius: 1.5,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Blur More").clicked() {
                                    app.add_live_effect(LiveEffect::GaussianBlur {
                                        radius: 3.5,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Gaussian Blur").clicked() {
                                    app.add_live_effect(LiveEffect::GaussianBlur {
                                        radius: 4.0,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Motion Blur").clicked() {
                                    app.add_live_effect(LiveEffect::MotionBlur {
                                        length: 12.0,
                                        angle_deg: 0.0,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                            });
                            ui.menu_button("Noise", |ui| {
                                if ui.button("Add Noise").clicked() {
                                    app.add_live_effect(LiveEffect::AddNoise {
                                        amount: 0.25,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Remove Noise (Median)").clicked() {
                                    app.add_live_effect(LiveEffect::Median { enabled: true });
                                    ui.close();
                                }
                            });
                            ui.menu_button("Other", |ui| {
                                if ui.button("Convert to Alpha").clicked() {
                                    app.add_live_effect(LiveEffect::ConvertToAlpha { enabled: true });
                                    ui.close();
                                }
                                if ui.button("Find Edges").clicked() {
                                    app.add_live_effect(LiveEffect::FindEdges { enabled: true });
                                    ui.close();
                                }
                            });
                            ui.menu_button("Shadow and Glow", |ui| {
                                if ui.button("Drop Shadow").clicked() {
                                    app.add_live_effect(LiveEffect::DropShadow {
                                        distance: 5.0,
                                        angle_deg: 45.0,
                                        blur: 5.0,
                                        color: Color32::BLACK,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Outer Glow").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 6.0,
                                        color: Color32::from_rgb(232, 163, 61),
                                        inner: false,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Glow").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 6.0,
                                        color: Color32::WHITE,
                                        inner: true,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Shadow").clicked() {
                                    app.add_live_effect(LiveEffect::InnerShadow {
                                        distance: 4.0,
                                        blur: 4.0,
                                        color: Color32::BLACK,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Solid Shadow").clicked() {
                                    app.add_live_effect(LiveEffect::SolidShadow {
                                        distance: 6.0,
                                        angle_deg: 45.0,
                                        color: Color32::BLACK,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                            });
                            ui.menu_button("Sharpen", |ui| {
                                if ui.button("Sharpen").clicked() {
                                    app.add_live_effect(LiveEffect::Sharpen {
                                        amount: 0.75,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Sharpen More").clicked() {
                                    app.add_live_effect(LiveEffect::Sharpen {
                                        amount: 1.5,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Unsharp Mask").clicked() {
                                    app.add_live_effect(LiveEffect::Sharpen {
                                        amount: 2.2,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                            });
                            ui.separator();
                            ui.menu_button("Photoshop Live Effects", |ui| {
                                if ui.button("Drop Shadow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::DropShadow {
                                        distance: 7.0,
                                        angle_deg: 120.0,
                                        blur: 8.0,
                                        color: Color32::BLACK,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Shadow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::InnerShadow {
                                        distance: 5.0,
                                        blur: 6.0,
                                        color: Color32::BLACK,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Outer Glow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 10.0,
                                        color: Color32::from_rgb(255, 232, 140),
                                        inner: false,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Glow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 8.0,
                                        color: Color32::WHITE,
                                        inner: true,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Bevel & Emboss (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::Bevel {
                                        width: 4.0,
                                        highlight: Color32::from_white_alpha(210),
                                        shadow: Color32::from_black_alpha(175),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                            });
                        });
                        // Paint Fireworks CS6 bottom-right flyout corner triangle on `+` button.
                        {
                            let br = add_resp.response.rect.right_bottom();
                            ui.painter().add(egui::Shape::convex_polygon(
                                vec![
                                    egui::pos2(br.x - 5.5, br.y - 1.5),
                                    egui::pos2(br.x - 1.5, br.y - 1.5),
                                    egui::pos2(br.x - 1.5, br.y - 5.5),
                                ],
                                p.text_dim,
                                Stroke::NONE,
                            ));
                        }
                        add_resp.response.on_hover_text("Add Live Filter");
                        let target_remove = app
                            .selected_effect_idx
                            .filter(|&i| i < obj.effects.len())
                            .or_else(|| obj.effects.len().checked_sub(1));
                        if ui
                            .add_enabled(
                                target_remove.is_some(),
                                egui::Button::new(" − ").min_size(Vec2::new(22.0, 18.0)),
                            )
                            .on_hover_text("Remove selected live filter")
                            .clicked()
                            && let Some(ri) = target_remove
                        {
                            app.remove_live_effect(ri);
                        }
                    });
                    egui::Frame::new()
                        .fill(p.well)
                        .stroke(Stroke::new(1.0, p.stroke))
                        .corner_radius(3.0)
                        .inner_margin(egui::Margin::symmetric(4, 3))
                        .show(ui, |ui| {
                            const FILTER_BOX_W: f32 = 242.0;
                            ui.set_min_width(FILTER_BOX_W);
                            ui.set_max_width(FILTER_BOX_W);
                            egui::ScrollArea::vertical()
                                .id_salt("prop_filters_list_scroll")
                                .max_width(FILTER_BOX_W)
                                .max_height((ui.available_height() - 12.0).max(40.0))
                                .auto_shrink([false, false])
                                .show(ui, |ui| {
                                    ui.set_min_width(FILTER_BOX_W - 6.0);
                                    ui.set_max_width(FILTER_BOX_W - 6.0);
                                    if obj.effects.is_empty() {
                                        ui.label(
                                            RichText::new("No live filters applied")
                                                .small()
                                                .color(p.text_dim),
                                        );
                                    } else {
                                        let mut remove_idx: Option<usize> = None;
                                        let mut move_op: Option<(usize, usize)> = None;
                                        let drag_id = ui.make_persistent_id("prop_filter_drag_idx");
                                        let mut dragging_from: Option<usize> =
                                            ui.ctx().data(|d| d.get_temp(drag_id));
                                        let pointer_pos = ui.ctx().pointer_interact_pos();
                                        let pointer_down = ui.input(|i| i.pointer.any_down());
                                        let pointer_released =
                                            ui.input(|i| i.pointer.any_released());
                                        let eff_count = obj.effects.len();
                                        let mut row_rects: Vec<egui::Rect> =
                                            Vec::with_capacity(eff_count);
                                        for (ei, eff) in obj.effects.iter().enumerate() {
                                            let is_sel_eff = app.selected_effect_idx == Some(ei);
                                            let is_dragging_this = dragging_from == Some(ei);
                                            let row_fill = if is_dragging_this {
                                                p.accent.gamma_multiply(0.18)
                                            } else if is_sel_eff {
                                                p.selection.gamma_multiply(0.24)
                                            } else {
                                                Color32::TRANSPARENT
                                            };
                                            let row_stroke = if is_dragging_this {
                                                Stroke::new(1.0, p.accent.gamma_multiply(0.75))
                                            } else {
                                                Stroke::NONE
                                            };
                                            let row_frame = egui::Frame::new()
                                                .fill(row_fill)
                                                .stroke(row_stroke)
                                                .corner_radius(2.0)
                                                .inner_margin(egui::Margin::symmetric(2, 1));
                                            let row_hit = ui.interact(
                                                Rect::from_min_size(
                                                    ui.cursor().min,
                                                    Vec2::new(FILTER_BOX_W - 12.0, 20.0),
                                                ),
                                                ui.make_persistent_id(("filter-row-hit", ei)),
                                                Sense::click(),
                                            );
                                            let row_resp = row_frame.show(ui, |ui| {
                                                ui.set_min_width(FILTER_BOX_W - 12.0);
                                                ui.set_max_width(FILTER_BOX_W - 12.0);
                                                ui.horizontal(|ui| {
                                                    ui.spacing_mut().item_spacing =
                                                        Vec2::new(3.0, 0.0);
                                                    // Crisp 3-bar drag grip handle on the left
                                                    let (grip_rect, grip) = ui.allocate_exact_size(
                                                        Vec2::new(14.0, 18.0),
                                                        Sense::click_and_drag(),
                                                    );
                                                    let grip_col = if is_dragging_this
                                                        || grip.hovered()
                                                    {
                                                        p.accent
                                                    } else {
                                                        p.text_dim
                                                    };
                                                    let gp = ui.painter();
                                                    let cx = grip_rect.center().x;
                                                    let cy = grip_rect.center().y;
                                                    for dy in [-3.5_f32, 0.0, 3.5] {
                                                        gp.line_segment(
                                                            [
                                                                egui::pos2(cx - 4.0, cy + dy),
                                                                egui::pos2(cx + 4.0, cy + dy),
                                                            ],
                                                            Stroke::new(1.25, grip_col),
                                                        );
                                                    }
                                                    if grip.dragged() || is_dragging_this {
                                                        ui.ctx().set_cursor_icon(
                                                            egui::CursorIcon::Grabbing,
                                                        );
                                                    } else if grip.hovered() {
                                                        ui.ctx().set_cursor_icon(
                                                            egui::CursorIcon::Grab,
                                                        );
                                                    }
                                                    let grip = grip.on_hover_text(
                                                        "Drag to reorder live filter",
                                                    );
                                                    if grip.drag_started() {
                                                        dragging_from = Some(ei);
                                                        app.selected_effect_idx = Some(ei);
                                                        ui.ctx().data_mut(|d| {
                                                            d.insert_temp(drag_id, ei);
                                                        });
                                                    }
                                                    let mut enabled = eff.is_enabled();
                                                    let label_color =
                                                        if enabled { p.text } else { p.text_dim };
                                                    let chk_resp = ui
                                                        .checkbox(&mut enabled, "")
                                                        .on_hover_text(if enabled {
                                                            "Disable filter"
                                                        } else {
                                                            "Enable filter"
                                                        });
                                                    if chk_resp.changed() {
                                                        app.selected_effect_idx = Some(ei);
                                                        app.toggle_live_effect(ei, enabled);
                                                    }
                                                    let lbl_resp = ui
                                                        .add(
                                                            egui::Label::new(
                                                                RichText::new(eff.label())
                                                                    .small()
                                                                    .color(label_color),
                                                            )
                                                            .sense(Sense::click()),
                                                        )
                                                        .on_hover_text(format!(
                                                            "{} — {} (double-click to edit, right-click for options)",
                                                            eff.label(),
                                                            eff.summary()
                                                        ));
                                                    if lbl_resp.clicked()
                                                        || lbl_resp.secondary_clicked()
                                                    {
                                                        app.selected_effect_idx = Some(ei);
                                                    }
                                                    if lbl_resp.double_clicked() {
                                                        app.selected_effect_idx = Some(ei);
                                                        ui.ctx().data_mut(|d| {
                                                            d.insert_temp(
                                                                egui::Id::unique(
                                                                    "firecraft_open_effect_dialog_idx",
                                                                ),
                                                                ei,
                                                            );
                                                        });
                                                    }
                                                    lbl_resp.context_menu(|ui| {
                                                        live_filter_context_menu(
                                                            ui,
                                                            app,
                                                            ei,
                                                            eff_count,
                                                            eff,
                                                            &mut remove_idx,
                                                            &mut move_op,
                                                        );
                                                    });
                                                    ui.with_layout(
                                                        egui::Layout::right_to_left(
                                                            egui::Align::Center,
                                                        ),
                                                        |ui| {
                                                            ui.spacing_mut().item_spacing =
                                                                Vec2::new(2.0, 0.0);
                                                            ui.menu_button("⚙", |ui| {
                                                                let mut edited = eff.clone();
                                                                if edit_live_effect_ui(ui, p, &mut edited, ei) {
                                                                    app.update_live_effect(ei, edited);
                                                                }
                                                            });
                                                        },
                                                    );
                                                });
                                            });
                                            if row_hit.clicked() || row_hit.secondary_clicked() {
                                                app.selected_effect_idx = Some(ei);
                                            }
                                            if row_hit.double_clicked() {
                                                app.selected_effect_idx = Some(ei);
                                                ui.ctx().data_mut(|d| {
                                                    d.insert_temp(
                                                        egui::Id::unique(
                                                            "firecraft_open_effect_dialog_idx",
                                                        ),
                                                        ei,
                                                    );
                                                });
                                            }
                                            row_hit.context_menu(|ui| {
                                                live_filter_context_menu(
                                                    ui,
                                                    app,
                                                    ei,
                                                    eff_count,
                                                    eff,
                                                    &mut remove_idx,
                                                    &mut move_op,
                                                );
                                            });
                                            row_rects.push(row_resp.response.rect);
                                        }
                                        // Visual drop-target indicator & pointer-release reorder
                                        if let Some(from) = dragging_from
                                            && let Some(ptr) = pointer_pos
                                            && !row_rects.is_empty()
                                        {
                                            let mut target = eff_count.saturating_sub(1);
                                            let mut line_y = row_rects[target].bottom();
                                            for (ri, r) in row_rects.iter().enumerate() {
                                                if ptr.y <= r.center().y {
                                                    target = ri;
                                                    line_y = r.top();
                                                    break;
                                                }
                                            }
                                            if target != from {
                                                let x0 = row_rects[0].left() + 2.0;
                                                let x1 = row_rects[0].right() - 2.0;
                                                let painter = ui.painter();
                                                painter.line_segment(
                                                    [egui::pos2(x0, line_y), egui::pos2(x1, line_y)],
                                                    Stroke::new(2.0, p.accent),
                                                );
                                                painter.circle_filled(
                                                    egui::pos2(x0, line_y),
                                                    2.5,
                                                    p.accent,
                                                );
                                                painter.circle_filled(
                                                    egui::pos2(x1, line_y),
                                                    2.5,
                                                    p.accent,
                                                );
                                            }
                                            if pointer_released || !pointer_down {
                                                if target != from {
                                                    move_op = Some((from, target));
                                                }
                                                ui.ctx().data_mut(|d| {
                                                    d.remove::<usize>(drag_id);
                                                });
                                            }
                                        } else if !pointer_down {
                                            ui.ctx().data_mut(|d| {
                                                d.remove::<usize>(drag_id);
                                            });
                                        }
                                        if let Some((from, to)) = move_op {
                                            app.move_live_effect(from, to);
                                            app.selected_effect_idx = Some(to);
                                        }
                                        if let Some(ri) = remove_idx {
                                            app.remove_live_effect(ri);
                                        }
                                    }
                                });
                        });
                    // Floating Fireworks CS6-style Filter Properties window opened by
                    // double-clicking any filter row.
                    let dlg_id = egui::Id::unique("firecraft_open_effect_dialog_idx");
                    if let Some(dlg_ei) = ui.ctx().data(|d| d.get_temp::<usize>(dlg_id)) {
                        if let Some(cur_eff) = obj.effects.get(dlg_ei).cloned() {
                            let mut open = !ui.input(|i| i.key_pressed(egui::Key::Escape));
                            let mut edited = cur_eff.clone();
                            let mut changed = false;
                            let mut preview = edited.is_enabled();
                            let screen = ui.ctx().content_rect();
                            let default_pos = egui::pos2(
                                (screen.right() - 560.0).max(screen.left() + 24.0),
                                (screen.bottom() - 370.0).max(screen.top() + 48.0),
                            );
                            egui::Window::new(format!("{} Properties", cur_eff.label()))
                                .id(ui.make_persistent_id("live_filter_props_window"))
                                .open(&mut open)
                                .collapsible(false)
                                .resizable(false)
                                .order(egui::Order::Foreground)
                                .default_pos(default_pos)
                                .constrain_to(screen)
                                .default_width(280.0)
                                .show(ui.ctx(), |ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 5.0);
                                    changed |= edit_live_effect_ui(ui, p, &mut edited, dlg_ei);
                                    ui.separator();
                                    ui.horizontal(|ui| {
                                        if ui.checkbox(&mut preview, "Preview").changed() {
                                            edited.set_enabled(preview);
                                            changed = true;
                                        }
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui.button("OK").clicked() {
                                                    ui.ctx()
                                                        .data_mut(|d| d.remove::<usize>(dlg_id));
                                                }
                                            },
                                        );
                                    });
                                });
                            if changed {
                                app.update_live_effect(dlg_ei, edited);
                            }
                            if !open {
                                ui.ctx().data_mut(|d| d.remove::<usize>(dlg_id));
                            }
                        } else {
                            ui.ctx().data_mut(|d| d.remove::<usize>(dlg_id));
                        }
                    }
                });

                ui.separator();

                // ── Column 5: CS6 Combine Paths, Quick Style Dropdown & Arrange/Transform ──
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                    // Row 1: PATH — 5 Combine Path vector icon buttons + Combine menu
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        ui.add_sized(
                            [42.0, 20.0],
                            egui::Label::new(
                                RichText::new("PATH")
                                    .size(9.5)
                                    .strong()
                                    .color(p.text_dim),
                            ),
                        );
                        for (op, icon, tip) in [
                            ("union", icons::PathIcon::Union, "Combine Paths: Union"),
                            (
                                "intersect",
                                icons::PathIcon::Intersect,
                                "Combine Paths: Intersect",
                            ),
                            ("punch", icons::PathIcon::Punch, "Combine Paths: Punch"),
                            ("crop", icons::PathIcon::Crop, "Combine Paths: Crop"),
                            ("join", icons::PathIcon::Join, "Combine Paths: Join"),
                        ] {
                            let (btn_r, resp) =
                                ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
                            if ui.is_rect_visible(btn_r) {
                                let bg = if resp.hovered() {
                                    p.well
                                } else {
                                    p.panel_alt
                                };
                                ui.painter().rect_filled(btn_r, 2.0, bg);
                                ui.painter().rect_stroke(
                                    btn_r,
                                    2.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                icons::draw_path(ui.painter(), btn_r.shrink(2.0), icon, p.text);
                            }
                            if resp.on_hover_text(tip).clicked() {
                                app.combine_paths_op(op);
                            }
                        }
                        ui.menu_button("⋯", |ui| {
                            for (op, label) in [
                                ("union", "Union"),
                                ("intersect", "Intersect"),
                                ("punch", "Punch"),
                                ("crop", "Crop"),
                                ("join", "Join"),
                                ("split", "Split"),
                            ] {
                                if ui.button(label).clicked() {
                                    app.combine_paths_op(op);
                                    ui.close();
                                }
                            }
                            ui.separator();
                            if ui.button("Convert to Path").clicked() {
                                app.convert_selected_to_path();
                                ui.close();
                            }
                        });
                    });

                    // Row 2: STYLE — dropdown ("No Style" + active library styles) + Save/Clear Style
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        ui.add_sized(
                            [42.0, 20.0],
                            egui::Label::new(
                                RichText::new("STYLE")
                                    .size(9.5)
                                    .strong()
                                    .color(p.text_dim),
                            ),
                        );
                        let style_text = obj.style_name.as_deref().unwrap_or("No Style");
                        let presets: Vec<crate::doc::StylePreset> =
                            if app.style_library == crate::doc::StyleLibrary::CurrentDocument {
                                app.doc().styles.clone()
                            } else {
                                crate::doc::StylePreset::library_styles(app.style_library)
                            };
                        egui::ComboBox::from_id_salt("prop_quick_style")
                            .width(124.0)
                            .selected_text(style_text)
                            .show_ui(ui, |ui| {
                                if ui
                                    .selectable_label(obj.style_name.is_none(), "No Style")
                                    .clicked()
                                {
                                    app.clear_selected_style();
                                }
                                ui.separator();
                                egui::ScrollArea::vertical()
                                    .max_height(220.0)
                                    .show(ui, |ui| {
                                        for preset in &presets {
                                            let active = obj.style_name.as_deref()
                                                == Some(preset.name.as_str());
                                            if ui
                                                .selectable_label(active, preset.name.as_str())
                                                .clicked()
                                            {
                                                app.apply_style_preset_value(preset);
                                            }
                                        }
                                    });
                            });
                        if ui
                            .small_button("+")
                            .on_hover_text("Save current appearance as a new Style preset")
                            .clicked()
                        {
                            app.save_selection_as_style();
                        }
                        if ui
                            .add_enabled(obj.style_name.is_some(), egui::Button::new("×").small())
                            .on_hover_text("Clear applied style")
                            .clicked()
                        {
                            app.clear_selected_style();
                        }
                    });

                    // Row 3: ALIGN — Quick Transform & Canvas Align bar with crisp vector icons
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        ui.add_sized(
                            [42.0, 20.0],
                            egui::Label::new(
                                RichText::new("ALIGN")
                                    .size(9.5)
                                    .strong()
                                    .color(p.text_dim),
                            ),
                        );
                        let draw_col5_btn = |ui: &mut Ui, tip: &str, paint_fn: &dyn Fn(&egui::Painter, Rect)| {
                            let (btn_r, resp) =
                                ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
                            if ui.is_rect_visible(btn_r) {
                                let bg = if resp.hovered() { p.well } else { p.panel_alt };
                                ui.painter().rect_filled(btn_r, 2.0, bg);
                                ui.painter().rect_stroke(
                                    btn_r,
                                    2.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                paint_fn(ui.painter(), btn_r.shrink(2.0));
                            }
                            resp.on_hover_text(tip)
                        };
                        if draw_col5_btn(ui, "Flip Horizontal", &|painter, r| {
                            icons::draw(painter, r, icons::Icon::FlipH, p.text, 1.1);
                        })
                        .clicked()
                        {
                            app.flip_horizontal();
                        }
                        if draw_col5_btn(ui, "Flip Vertical", &|painter, r| {
                            icons::draw(painter, r, icons::Icon::FlipV, p.text, 1.1);
                        })
                        .clicked()
                        {
                            app.flip_vertical();
                        }
                        if draw_col5_btn(ui, "Rotate 90° CW", &|painter, r| {
                            icons::draw(painter, r, icons::Icon::RotateCW, p.text, 1.1);
                        })
                        .clicked()
                        {
                            app.rotate_90();
                        }
                        if draw_col5_btn(
                            ui,
                            "Align Horizontal Center to Canvas",
                            &|painter, r| {
                                icons::draw_align(painter, r, icons::AlignIcon::AlignCenterH, p.text);
                            },
                        )
                        .clicked()
                        {
                            app.align_selected_to_canvas("center_x");
                        }
                        if draw_col5_btn(ui, "Align Vertical Center to Canvas", &|painter, r| {
                            icons::draw_align(painter, r, icons::AlignIcon::AlignCenterV, p.text);
                        })
                        .clicked()
                        {
                            app.align_selected_to_canvas("center_y");
                        }
                    });
                });
            });
            });
        }
        None => {
            // Document-level Properties Inspector when nothing is selected (exact CS6 layout from screenshot)
            ui.horizontal(|ui| {
                let page = app.doc().page();
                let pw = page.width.max(1.0);
                let ph = page.height.max(1.0);
                let (slot, slot_resp) =
                    ui.allocate_exact_size(Vec2::new(48.0, 38.0), Sense::hover());
                let painter = ui.painter();
                // Subtle dark/light mat behind the aspect-matched page preview
                painter.rect_filled(slot, 2.0, p.well);
                painter.rect_stroke(
                    slot,
                    2.0,
                    Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
                    egui::StrokeKind::Inside,
                );
                let inner = slot.shrink(3.0);
                let scale = (inner.width() / pw).min(inner.height() / ph);
                let thumb_size = Vec2::new((pw * scale).max(6.0), (ph * scale).max(6.0));
                let doc_thumb = Rect::from_center_size(slot.center(), thumb_size);

                if page.transparent_bg {
                    let cols = (doc_thumb.width() / 4.0).ceil().max(2.0) as usize;
                    let rows = (doc_thumb.height() / 4.0).ceil().max(2.0) as usize;
                    let cw = doc_thumb.width() / cols as f32;
                    let ch = doc_thumb.height() / rows as f32;
                    for ry in 0..rows {
                        for rx in 0..cols {
                            let c = if (rx + ry) % 2 == 0 {
                                Color32::from_gray(232)
                            } else {
                                Color32::from_gray(186)
                            };
                            painter.rect_filled(
                                Rect::from_min_size(
                                    pos2(
                                        doc_thumb.left() + rx as f32 * cw,
                                        doc_thumb.top() + ry as f32 * ch,
                                    ),
                                    Vec2::new(cw, ch),
                                ),
                                0.0,
                                c,
                            );
                        }
                    }
                } else {
                    painter.rect_filled(doc_thumb, 0.5, page.bg_color);
                }
                // Miniature live preview of visible canvas objects scaled into doc_thumb
                let clip_painter = painter.with_clip_rect(doc_thumb);
                for layer in &page.layers {
                    if !layer.visible {
                        continue;
                    }
                    for obj in &layer.objects {
                        if !obj.visible {
                            continue;
                        }
                        if let Some((lo, hi)) = obj.bounds() {
                            let r = Rect::from_min_max(
                                pos2(
                                    doc_thumb.left() + lo.x * scale,
                                    doc_thumb.top() + lo.y * scale,
                                ),
                                pos2(
                                    doc_thumb.left() + hi.x * scale,
                                    doc_thumb.top() + hi.y * scale,
                                ),
                            );
                            if let Some(fill) = obj.fill {
                                clip_painter.rect_filled(r, 0.0, fill);
                            }
                            if let Some(stroke) = obj.stroke {
                                clip_painter.rect_stroke(
                                    r,
                                    0.0,
                                    Stroke::new(0.8, stroke),
                                    egui::StrokeKind::Inside,
                                );
                            }
                        }
                    }
                }
                painter.rect_stroke(
                    doc_thumb,
                    0.5,
                    Stroke::new(1.0, p.stroke),
                    egui::StrokeKind::Inside,
                );
                let orientation = if (pw - ph).abs() <= 1.0 {
                    "Square"
                } else if pw > ph {
                    "Landscape"
                } else {
                    "Portrait"
                };
                slot_resp.on_hover_text(format!("{orientation} Canvas · {:.0} × {:.0} px", pw, ph));
                ui.vertical(|ui| {
                    ui.label(RichText::new("Document").small().strong().color(p.accent));
                    ui.label(RichText::new(&app.doc().name).small().color(p.text_dim));
                });
                ui.separator();
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
                    let label_w = 48.0;
                    let combo_w = (ui.available_width() - label_w - 12.0).clamp(160.0, 360.0);
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [label_w, 18.0],
                            egui::Label::new(RichText::new("Canvas:").small().color(p.text_dim)),
                        );
                        let mut bg_c = app.doc().page().bg_color;
                        let mut opaque_bg = !app.doc().page().transparent_bg;
                        if cs6_color_button(
                            ui,
                            "prop_canvas_bg_swatch",
                            p,
                            &mut bg_c,
                            Some(&mut opaque_bg),
                        ) {
                            app.push_undo("Canvas Background");
                            let page = app.doc_mut().page_mut();
                            page.bg_color = bg_c;
                            page.transparent_bg = !opaque_bg;
                        }
                        if ui.button("Canvas Size…").clicked() {
                            app.open_canvas_size_dialog();
                        }
                        if ui.button("Image Size…").clicked() {
                            app.open_image_size_dialog();
                        }
                        if ui.button("Fit Canvas").clicked() {
                            app.fit_canvas_to_contents();
                        }
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [label_w, 18.0],
                            egui::Label::new(RichText::new("Export:").small().color(p.text_dim)),
                        );
                        egui::ComboBox::from_id_salt("inspector_export_format_combo")
                            .width(combo_w)
                            .selected_text(app.doc().optimize.format.as_str())
                            .show_ui(ui, |ui| {
                                for fmt in [
                                    "PNG 32",
                                    "PNG 24",
                                    "PNG 8",
                                    "JPEG",
                                    "GIF",
                                    "Animated GIF",
                                    "WebP Lossless",
                                    "WebP Lossy",
                                    "AVIF",
                                    "HEIC",
                                    "SVG Vector",
                                    "ICO",
                                    "TIFF",
                                    "BMP",
                                ] {
                                    let active = app.doc().optimize.format == fmt;
                                    if ui.selectable_label(active, fmt).clicked() {
                                        app.doc_mut().optimize.format = fmt.to_string();
                                        app.status = format!("Export format set to {fmt}");
                                    }
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.add_sized(
                            [label_w, 18.0],
                            egui::Label::new(RichText::new("State:").small().color(p.text_dim)),
                        );
                        let state_count = app.doc().page().states.len().max(1);
                        let cur_state = app.doc().page().current_state.min(state_count - 1);
                        let cur_state_name = app
                            .doc()
                            .page()
                            .states
                            .get(cur_state)
                            .map(|s| s.name.clone())
                            .unwrap_or_else(|| format!("State {}", cur_state + 1));
                        egui::ComboBox::from_id_salt("inspector_state_combo")
                            .width(combo_w)
                            .selected_text(cur_state_name)
                            .show_ui(ui, |ui| {
                                for si in 0..state_count {
                                    let sname = app
                                        .doc()
                                        .page()
                                        .states
                                        .get(si)
                                        .map(|s| s.name.clone())
                                        .unwrap_or_else(|| format!("State {}", si + 1));
                                    if ui.selectable_label(cur_state == si, sname).clicked() {
                                        app.doc_mut().page_mut().select_state(si);
                                        app.clear_selection();
                                    }
                                }
                                ui.separator();
                                if ui.button("+ Add State").clicked() {
                                    app.add_state();
                                    ui.close();
                                }
                            });
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(label_w + 6.0);
                        let pg_count = app.doc().pages.len();
                        let layer_count = app.doc().page().layers.len();
                        ui.label(
                            RichText::new(format!(
                                "{:.0}×{:.0} px @ {} dpi  ·  {} {}  ·  {} {}",
                                app.doc().page().width,
                                app.doc().page().height,
                                app.doc().dpi,
                                pg_count,
                                if pg_count == 1 { "page" } else { "pages" },
                                layer_count,
                                if layer_count == 1 { "layer" } else { "layers" }
                            ))
                            .small()
                            .color(p.text_dim),
                        );
                    });
                });
                ui.separator();
                if matches!(
                    app.tool,
                    Tool::Brush
                        | Tool::Pencil
                        | Tool::Eraser
                        | Tool::Stamp
                        | Tool::Smudge
                        | Tool::Blur
                        | Tool::Sharpen
                        | Tool::Dodge
                        | Tool::Burn
                        | Tool::Freeform
                        | Tool::ReshapeArea
                ) {
                    ui.vertical(|ui| {
                        if app.tool == Tool::Brush {
                            draw_brush_properties_bar(ui, app, p);
                        } else {
                            ui.horizontal(|ui| {
                                let size_label = match app.tool {
                                    Tool::Eraser => "Eraser Size:",
                                    Tool::Stamp => "Stamp Size:",
                                    Tool::Freeform | Tool::ReshapeArea => "Tool Size:",
                                    _ => "Brush Size:",
                                };
                                ui.label(RichText::new(size_label).small().color(p.text_dim));
                                ui.add(
                                    egui::Slider::new(&mut app.brush_size, 1.0..=64.0)
                                        .suffix(" px"),
                                );
                            });
                            if app.tool == Tool::Eraser {
                                ui.horizontal(|ui| {
                                    ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                                    ui.label(RichText::new("Quick:").small().color(p.text_dim));
                                    for sz in [4.0_f32, 8.0, 16.0, 32.0, 64.0] {
                                        if ui
                                            .selectable_label(
                                                (app.brush_size - sz).abs() < 0.5,
                                                RichText::new(format!("{sz:.0}")).small(),
                                            )
                                            .clicked()
                                        {
                                            app.brush_size = sz;
                                        }
                                    }
                                });
                            }
                            if matches!(app.tool, Tool::Freeform | Tool::ReshapeArea) {
                                draw_freeform_tool_controls(ui, app, p, false);
                            }
                            if matches!(app.tool, Tool::Eraser | Tool::Stamp | Tool::Smudge) {
                                let feather = if app.tool == Tool::Eraser {
                                    &mut app.eraser_feather
                                } else {
                                    &mut app.brush_feather
                                };
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Feather:").small().color(p.text_dim));
                                    ui.add(
                                        egui::Slider::new(feather, 0.0..=1.0)
                                            .custom_formatter(|value, _| {
                                                format!("{:.0}%", value * 100.0)
                                            })
                                            .custom_parser(|text| {
                                                text.trim_end_matches('%')
                                                    .parse::<f64>()
                                                    .ok()
                                                    .map(|value| value / 100.0)
                                            }),
                                    );
                                });
                            }
                            if app.tool == Tool::Pencil {
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Smoothing:").small().color(p.text_dim));
                                    ui.add(
                                        egui::Slider::new(&mut app.stroke_smoothing, 0.0..=0.9)
                                            .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                            .custom_parser(|t| {
                                                t.trim_end_matches('%')
                                                    .parse::<f64>()
                                                    .ok()
                                                    .map(|v| v / 100.0)
                                            }),
                                    )
                                    .on_hover_text(
                                        "Smooths fast freehand Pencil strokes into clean curves",
                                    );
                                });
                            }
                            if matches!(
                                app.tool,
                                Tool::Eraser
                                    | Tool::Smudge
                                    | Tool::Blur
                                    | Tool::Sharpen
                                    | Tool::Dodge
                                    | Tool::Burn
                            ) {
                                let shape = if app.tool == Tool::Eraser {
                                    &mut app.eraser_shape
                                } else {
                                    &mut app.brush_shape
                                };
                                ui.horizontal(|ui| {
                                    ui.label(RichText::new("Tip Shape:").small().color(p.text_dim));
                                    ui.selectable_value(
                                        shape,
                                        crate::app::BrushShape::Round,
                                        "Round",
                                    );
                                    ui.selectable_value(
                                        shape,
                                        crate::app::BrushShape::Square,
                                        "Square",
                                    );
                                });
                            }
                        }
                        if app.tool == Tool::Stamp {
                            let hint = if let Some(src) = app.stamp_source {
                                format!(
                                    "Source: ({:.0}, {:.0}) — Alt+Click to resample",
                                    src.x, src.y
                                )
                            } else {
                                "Alt+Click on a bitmap to set clone source".to_string()
                            };
                            ui.label(RichText::new(hint).small().color(p.text_dim));
                        }
                    });
                }
            });
        }
    }
}

/// CS6 Symbol Properties tab in the bottom inspector dock — 2-column `Name | Value` grid.
pub fn symbol_properties_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let total_w = ui.available_width().max(260.0);
    let name_col_w = (total_w * 0.22).clamp(110.0, 200.0);
    let row_h = 18.0;

    let symbol_info = app.selected_object().and_then(|obj| {
        if let Shape::SymbolInstance { symbol_id, at, .. } = obj.kind {
            let (sym_name, sym_kind, count) = app
                .doc()
                .symbols
                .iter()
                .find(|s| s.id == symbol_id)
                .map(|s| (s.name.clone(), s.kind.clone(), s.objects.len()))
                .unwrap_or_else(|| (obj.name.clone(), "Graphic".to_string(), 0));
            let (w, h) = obj
                .bounds()
                .map(|(lo, hi)| (hi.x - lo.x, hi.y - lo.y))
                .unwrap_or((0.0, 0.0));
            Some((
                symbol_id,
                sym_name,
                sym_kind,
                count,
                obj.name.clone(),
                at,
                w,
                h,
                (obj.opacity * 100.0).round() as i32,
                obj.blend_mode.label().to_string(),
            ))
        } else {
            None
        }
    });

    // CS6 column header bar: `Name | Value` + quick actions on the right
    let (hdr_rect, _) = ui.allocate_exact_size(Vec2::new(total_w, 20.0), Sense::hover());
    let painter = ui.painter();
    painter.rect_filled(hdr_rect, 0.0, p.panel_alt);
    painter.rect_stroke(
        hdr_rect,
        0.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
    let div_x = hdr_rect.left() + name_col_w;
    painter.line_segment(
        [pos2(div_x, hdr_rect.top()), pos2(div_x, hdr_rect.bottom())],
        Stroke::new(1.0, p.stroke),
    );
    painter.text(
        pos2(hdr_rect.left() + 6.0, hdr_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Name",
        egui::FontId::proportional(11.0),
        p.text,
    );
    painter.text(
        pos2(div_x + 6.0, hdr_rect.center().y),
        egui::Align2::LEFT_CENTER,
        "Value",
        egui::FontId::proportional(11.0),
        p.text,
    );

    // Quick action buttons tucked cleanly on the right side of the header bar
    let btn_strip = egui::Rect::from_min_max(
        pos2(
            (div_x + 64.0).min(hdr_rect.right() - 10.0),
            hdr_rect.top() + 1.0,
        ),
        pos2(hdr_rect.right() - 4.0, hdr_rect.bottom() - 1.0),
    );
    let mut act_ui = ui.new_child(
        egui::UiBuilder::new()
            .max_rect(btn_strip)
            .layout(egui::Layout::right_to_left(egui::Align::Center)),
    );
    act_ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
    if let Some((symbol_id, ..)) = &symbol_info {
        let sid = *symbol_id;
        if act_ui.small_button("Document Library").clicked() {
            app.focus_or_open_panel(crate::app::PanelId::DocumentLibrary);
        }
        if act_ui.small_button("Place Instance").clicked() {
            app.place_symbol_instance(sid);
        }
    } else {
        if act_ui.small_button("New Button Symbol").clicked() {
            app.create_default_button_symbol();
        }
        if app.selected_object().is_some()
            && act_ui.small_button("Convert to Symbol… (F8)").clicked()
        {
            app.convert_selection_to_symbol();
        }
    }

    // CS6 striped 2-column table rows filling the inspector body
    let rows: Vec<(&str, String)> =
        if let Some((_sid, sym_name, sym_kind, count, inst_name, at, w, h, opacity_pct, blend)) =
            symbol_info
        {
            vec![
                ("Symbol Name", sym_name),
                ("Symbol Type", sym_kind),
                ("Instance Name", inst_name),
                ("Position", format!("X: {:.1} px, Y: {:.1} px", at.x, at.y)),
                ("Dimensions", format!("W: {:.1} px × H: {:.1} px", w, h)),
                ("Opacity", format!("{opacity_pct}%")),
                ("Blend Mode", blend),
                ("Objects", format!("{count} object(s)")),
            ]
        } else {
            Vec::new()
        };

    let min_visible_rows = 6usize;
    let total_rows = rows.len().max(min_visible_rows);
    let mut edited_instance_name: Option<String> = None;

    egui::ScrollArea::vertical()
        .id_salt("symbol_properties_grid_scroll")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            ui.spacing_mut().item_spacing = Vec2::ZERO;
            for i in 0..total_rows {
                let (row_rect, _) =
                    ui.allocate_exact_size(Vec2::new(total_w, row_h), Sense::hover());
                let bg = if i % 2 == 0 { p.well } else { p.panel };
                let rp = ui.painter();
                rp.rect_filled(row_rect, 0.0, bg);
                rp.line_segment(
                    [row_rect.left_bottom(), row_rect.right_bottom()],
                    Stroke::new(1.0, p.stroke.gamma_multiply(0.45)),
                );
                let col_x = row_rect.left() + name_col_w;
                rp.line_segment(
                    [pos2(col_x, row_rect.top()), pos2(col_x, row_rect.bottom())],
                    Stroke::new(1.0, p.stroke.gamma_multiply(0.6)),
                );
                if let Some((key, val)) = rows.get(i) {
                    rp.text(
                        pos2(row_rect.left() + 6.0, row_rect.center().y),
                        egui::Align2::LEFT_CENTER,
                        *key,
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    if *key == "Instance Name" {
                        let val_rect = egui::Rect::from_min_max(
                            pos2(col_x + 4.0, row_rect.top() + 1.0),
                            pos2(row_rect.right() - 4.0, row_rect.bottom() - 1.0),
                        );
                        let mut edit_ui = ui.new_child(egui::UiBuilder::new().max_rect(val_rect));
                        let mut buf = val.clone();
                        let resp = edit_ui.add(
                            egui::TextEdit::singleline(&mut buf)
                                .desired_width((val_rect.width() - 4.0).max(60.0))
                                .frame(egui::Frame::NONE)
                                .font(egui::FontId::proportional(11.0)),
                        );
                        if resp.changed() {
                            edited_instance_name = Some(buf);
                        }
                    } else {
                        rp.text(
                            pos2(col_x + 6.0, row_rect.center().y),
                            egui::Align2::LEFT_CENTER,
                            val,
                            egui::FontId::proportional(11.0),
                            p.text,
                        );
                    }
                }
            }
        });

    if let Some(new_name) = edited_instance_name {
        app.with_selected_mut(|obj| {
            obj.name = new_name;
        });
    }
}

/// Paint a fine transparency checkerboard inside `rect`.
pub fn paint_checkerboard(painter: &egui::Painter, rect: egui::Rect, tile: f32) {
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

#[derive(Clone, Copy, PartialEq, Eq)]
enum ActiveGradientTrack {
    Color,
    Opacity,
}

fn handle_color_stop_double_click(
    ctx: &egui::Context,
    gradient: &GradientFill,
    track: Rect,
    position: egui::Pos2,
    selected: &mut usize,
) -> bool {
    let t = ((position.x - track.left()) / track.width().max(1.0)).clamp(0.0, 1.0);
    let Some((index, distance)) = (0..gradient.active_stop_count())
        .map(|index| (index, (gradient.stop_at(index).offset - t).abs()))
        .min_by(|left, right| left.1.total_cmp(&right.1))
    else {
        return false;
    };
    if distance > 0.055 {
        return false;
    }
    *selected = index;
    ctx.data_mut(|data| {
        data.insert_temp(
            egui::Id::unique("firecraft_force_gradient_stop_color_open"),
            true,
        );
    });
    true
}

/// Adobe Fireworks CS6-style floating Gradient Editor popover with:
/// - Full 14-type gradient selector + Presets
/// - Top Opacity stops track (checkerboard icon, draggable ▼ pins, click-to-add, drag-off-to-delete)
/// - Wide checkerboard-backed live gradient preview bar
/// - Bottom Color stops track (color-wheel icon, draggable ▲ pins, click-to-add, drag-off-to-delete)
/// - Reverse, Stop Position %, Angle °, and Selected Stop Color / Opacity controls.
fn show_gradient_editor_popover(
    ctx: &egui::Context,
    p: crate::theme::Palette,
    anchor: egui::Pos2,
    g: &mut GradientFill,
    selected_color_stop: &mut usize,
) -> (bool, bool) {
    let mut changed = false;
    let picker_open_id = egui::Id::unique("firecraft_gradient_stop_picker_open");
    let picker_open = ctx.data(|data| data.get_temp::<bool>(picker_open_id).unwrap_or(false));
    let escape_pressed = ctx.input(|i| i.key_pressed(egui::Key::Escape));
    let mut keep_open = !escape_pressed || picker_open;

    let track_id = egui::Id::unique("prop_grad_active_track");
    let op_sel_id = egui::Id::unique("prop_grad_selected_opacity_stop");
    let color_drag_id = egui::Id::unique("prop_grad_dragging_color_stop");
    let op_drag_id = egui::Id::unique("prop_grad_dragging_opacity_stop");

    let mut active_track = ctx
        .data(|d| d.get_temp::<ActiveGradientTrack>(track_id))
        .unwrap_or(ActiveGradientTrack::Color);
    let mut selected_op_stop = ctx.data(|d| d.get_temp::<usize>(op_sel_id).unwrap_or(0));
    let mut dragging_color: Option<usize> = ctx.data(|d| d.get_temp(color_drag_id));
    let mut dragging_op: Option<usize> = ctx.data(|d| d.get_temp(op_drag_id));

    g.normalize_stops();
    g.normalize_opacity_stops();
    let color_count = g.active_stop_count();
    let op_count = g.active_opacity_stop_count();
    *selected_color_stop = (*selected_color_stop).min(color_count.saturating_sub(1));
    selected_op_stop = selected_op_stop.min(op_count.saturating_sub(1));

    let screen = ctx.content_rect();
    let pop_w = (screen.width() - 8.0).clamp(1.0, 276.0);
    let pop_h = (screen.height() - 8.0).clamp(1.0, 204.0);
    let pop_rect = crate::panels::bounded_popover_rect(
        egui::pos2(anchor.x + pop_w * 0.5, anchor.y - 10.0),
        Vec2::new(pop_w, pop_h),
        screen,
        true,
    );

    let cyan_active = Color32::from_rgb(34, 211, 238);

    egui::Area::new(egui::Id::unique("prop_gradient_editor_popover"))
        .order(egui::Order::Foreground)
        .fixed_pos(pop_rect.min)
        .constrain(true)
        .show(ctx, |ui| {
            egui::ScrollArea::both()
                .id_salt("gradient_editor_viewport")
                .max_width(pop_w)
                .max_height(pop_h)
                .auto_shrink([false, false])
                .show(ui, |ui| {
                    egui::Frame::popup(ui.style())
                        .fill(p.panel)
                        .stroke(Stroke::new(1.0, p.stroke))
                        .corner_radius(5.0)
                        .inner_margin(egui::Margin::same(10))
                        .show(ui, |ui| {
                            ui.set_width(pop_w - 20.0);
                            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);

                            // Header: Gradient type dropdown + Presets + Close
                            ui.horizontal(|ui| {
                                ui.label(RichText::new("Gradient:").small().strong().color(p.text));
                                egui::ComboBox::from_id_salt("pop_grad_kind")
                                    .width(108.0)
                                    .selected_text(g.kind.label())
                                    .show_ui(ui, |ui| {
                                        for kind in crate::doc::GradientKind::all() {
                                            if ui
                                                .selectable_label(g.kind == kind, kind.label())
                                                .clicked()
                                            {
                                                g.kind = kind;
                                                changed = true;
                                            }
                                        }
                                    });
                                ui.menu_button("Presets", |ui| {
                                    for (name, preset) in GradientFill::presets() {
                                        if ui.button(name).clicked() {
                                            let prev_start = g.start_pos;
                                            let prev_end = g.end_pos;
                                            *g = preset;
                                            g.start_pos = prev_start;
                                            g.end_pos = prev_end;
                                            *selected_color_stop = 0;
                                            selected_op_stop = 0;
                                            changed = true;
                                            ui.close();
                                        }
                                    }
                                });
                                ui.with_layout(
                                    egui::Layout::right_to_left(egui::Align::Center),
                                    |ui| {
                                        if ui
                                            .small_button("×")
                                            .on_hover_text("Close Gradient Editor (Esc)")
                                            .clicked()
                                        {
                                            keep_open = false;
                                        }
                                    },
                                );
                            });

                            let track_w = 228.0_f32;

                            // ── Track 1: Opacity Stops (▼ pins above gradient bar) ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                let (chk_r, _) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                                paint_checkerboard(ui.painter(), chk_r.shrink(1.0), 4.0);
                                ui.painter().rect_stroke(
                                    chk_r,
                                    1.5,
                                    Stroke::new(1.0, p.stroke),
                                    egui::StrokeKind::Inside,
                                );

                                let (op_track, op_resp) = ui.allocate_exact_size(
                                    Vec2::new(track_w, 18.0),
                                    Sense::click_and_drag(),
                                );
                                let op_painter = ui.painter();
                                let op_n = g.active_opacity_stop_count();
                                for oi in 0..op_n {
                                    let st = g.opacity_stop_at(oi);
                                    let px = op_track.left() + op_track.width() * st.offset;
                                    let is_sel = active_track == ActiveGradientTrack::Opacity
                                        && oi == selected_op_stop;
                                    let box_r = egui::Rect::from_min_max(
                                        egui::pos2(px - 5.5, op_track.top() + 1.0),
                                        egui::pos2(px + 5.5, op_track.top() + 11.0),
                                    );
                                    let shade =
                                        ((1.0 - st.opacity) * 235.0).round().clamp(0.0, 235.0)
                                            as u8;
                                    op_painter.rect_filled(box_r, 1.0, Color32::from_gray(shade));
                                    let outline = if is_sel { cyan_active } else { p.stroke };
                                    op_painter.rect_stroke(
                                        box_r,
                                        1.0,
                                        Stroke::new(if is_sel { 1.8 } else { 1.0 }, outline),
                                        egui::StrokeKind::Outside,
                                    );
                                    // Downward pointer tip ▼
                                    let tip = vec![
                                        egui::pos2(px - 4.0, box_r.bottom()),
                                        egui::pos2(px + 4.0, box_r.bottom()),
                                        egui::pos2(px, op_track.bottom() - 1.0),
                                    ];
                                    op_painter.add(egui::Shape::convex_polygon(
                                        tip,
                                        if is_sel { cyan_active } else { p.text_dim },
                                        Stroke::NONE,
                                    ));
                                }

                                if op_resp.drag_started()
                                    && let Some(pos) = op_resp.interact_pointer_pos()
                                {
                                    let t = ((pos.x - op_track.left()) / op_track.width().max(1.0))
                                        .clamp(0.0, 1.0);
                                    if let Some((idx, dist)) = (0..op_n)
                                        .map(|i| (i, (g.opacity_stop_at(i).offset - t).abs()))
                                        .min_by(|a, b| a.1.total_cmp(&b.1))
                                        && dist <= 0.06
                                    {
                                        active_track = ActiveGradientTrack::Opacity;
                                        selected_op_stop = idx;
                                        dragging_op = Some(idx);
                                    }
                                } else if op_resp.double_clicked()
                                    && let Some(pos) = op_resp.interact_pointer_pos()
                                {
                                    let t = ((pos.x - op_track.left()) / op_track.width().max(1.0))
                                        .clamp(0.0, 1.0);
                                    if let Some((idx, dist)) = (0..op_n)
                                        .map(|i| (i, (g.opacity_stop_at(i).offset - t).abs()))
                                        .min_by(|a, b| a.1.total_cmp(&b.1))
                                        && dist <= 0.055
                                    {
                                        active_track = ActiveGradientTrack::Opacity;
                                        selected_op_stop = idx;
                                    }
                                } else if op_resp.clicked()
                                    && let Some(pos) = op_resp.interact_pointer_pos()
                                {
                                    let t = ((pos.x - op_track.left()) / op_track.width().max(1.0))
                                        .clamp(0.0, 1.0);
                                    if let Some((idx, dist)) = (0..op_n)
                                        .map(|i| (i, (g.opacity_stop_at(i).offset - t).abs()))
                                        .min_by(|a, b| a.1.total_cmp(&b.1))
                                        && dist <= 0.055
                                    {
                                        active_track = ActiveGradientTrack::Opacity;
                                        selected_op_stop = idx;
                                    } else if op_n < crate::doc::MAX_OPACITY_STOPS {
                                        let sampled = g.sample_opacity_t(t);
                                        if let Some(new_i) = g.add_opacity_stop(t, sampled) {
                                            active_track = ActiveGradientTrack::Opacity;
                                            selected_op_stop = new_i;
                                            changed = true;
                                        }
                                    }
                                }

                                if let Some(d_idx) = dragging_op {
                                    if let Some(pos) = ctx.pointer_interact_pos() {
                                        if (pos.y - op_track.center().y).abs() > 30.0
                                            && g.active_opacity_stop_count() > 2
                                        {
                                            if g.remove_opacity_stop(d_idx) {
                                                selected_op_stop = selected_op_stop.min(
                                                    g.active_opacity_stop_count().saturating_sub(1),
                                                );
                                                dragging_op = None;
                                                changed = true;
                                            }
                                        } else {
                                            let t = ((pos.x - op_track.left())
                                                / op_track.width().max(1.0))
                                            .clamp(0.0, 1.0);
                                            let cur_op = g.opacity_stops[d_idx].opacity;
                                            g.opacity_stops[d_idx].offset = t;
                                            g.normalize_opacity_stops();
                                            let new_n = g.active_opacity_stop_count();
                                            if let Some(new_idx) =
                                                g.opacity_stops[..new_n].iter().position(|s| {
                                                    (s.offset - t).abs() < 1e-4
                                                        && (s.opacity - cur_op).abs() < 1e-4
                                                })
                                            {
                                                selected_op_stop = new_idx;
                                                dragging_op = Some(new_idx);
                                            }
                                            changed = true;
                                        }
                                    }
                                    if ctx.input(|i| !i.pointer.any_down()) {
                                        dragging_op = None;
                                    }
                                }
                                op_resp.on_hover_text(
                            "Opacity stops — click to add, drag pin to move, drag away to delete",
                        );
                            });

                            // ── Center: Wide Live Gradient Preview Bar (over checkerboard) ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                ui.add_space(16.0);
                                let (bar_rect, bar_resp) = ui
                                    .allocate_exact_size(Vec2::new(track_w, 24.0), Sense::click());
                                let bp = ui.painter();
                                let inner = bar_rect.shrink(1.0);
                                paint_checkerboard(bp, inner, 5.0);
                                let segs = 64usize;
                                for s in 0..segs {
                                    let t0 = s as f32 / segs as f32;
                                    let t1 = (s + 1) as f32 / segs as f32;
                                    let seg_r = egui::Rect::from_min_max(
                                        egui::pos2(inner.left() + inner.width() * t0, inner.top()),
                                        egui::pos2(
                                            inner.left() + inner.width() * t1,
                                            inner.bottom(),
                                        ),
                                    );
                                    bp.rect_filled(seg_r, 0.0, g.sample_t((t0 + t1) * 0.5));
                                }
                                bp.rect_stroke(
                                    bar_rect,
                                    2.0,
                                    Stroke::new(1.0, p.stroke),
                                    egui::StrokeKind::Inside,
                                );
                                let bar_resp =
                                    bar_resp.on_hover_text("Click preview bar to add a color stop");
                                if bar_resp.clicked()
                                    && let Some(pos) = bar_resp.interact_pointer_pos()
                                    && g.active_stop_count() < crate::doc::MAX_GRADIENT_STOPS
                                {
                                    let t = ((pos.x - bar_rect.left()) / bar_rect.width().max(1.0))
                                        .clamp(0.0, 1.0);
                                    let col = g.sample_color_t(t);
                                    if let Some(new_i) = g.add_stop(t, col) {
                                        active_track = ActiveGradientTrack::Color;
                                        *selected_color_stop = new_i;
                                        changed = true;
                                    }
                                }
                            });

                            // ── Track 2: Color Stops (▲ pins below gradient bar) ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                let (cw_r, cw_resp) =
                                    ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
                                let cw_stroke = if cw_resp.hovered() {
                                    p.accent
                                } else {
                                    p.stroke
                                };
                                paint_color_wheel_icon(ui.painter(), cw_r, cw_stroke);
                                if cw_resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .on_hover_text("Open color picker for selected color stop")
                                    .clicked()
                                {
                                    active_track = ActiveGradientTrack::Color;
                                    let force_open_id = egui::Id::unique(
                                        "firecraft_force_gradient_stop_color_open",
                                    );
                                    ctx.data_mut(|d| d.insert_temp(force_open_id, true));
                                }

                                let (col_track, col_resp) = ui.allocate_exact_size(
                                    Vec2::new(track_w, 18.0),
                                    Sense::click_and_drag(),
                                );
                                let cp = ui.painter();
                                let col_n = g.active_stop_count();
                                for ci in 0..col_n {
                                    let st = g.stop_at(ci);
                                    let px = col_track.left() + col_track.width() * st.offset;
                                    let is_sel = active_track == ActiveGradientTrack::Color
                                        && ci == *selected_color_stop;
                                    // Upward pointer tip ▲
                                    let tip = vec![
                                        egui::pos2(px, col_track.top() + 1.0),
                                        egui::pos2(px - 4.5, col_track.top() + 7.0),
                                        egui::pos2(px + 4.5, col_track.top() + 7.0),
                                    ];
                                    let outline = if is_sel { cyan_active } else { p.stroke };
                                    cp.add(egui::Shape::convex_polygon(
                                        tip,
                                        if is_sel { cyan_active } else { p.text_dim },
                                        Stroke::NONE,
                                    ));
                                    let box_r = egui::Rect::from_min_max(
                                        egui::pos2(px - 5.5, col_track.top() + 7.0),
                                        egui::pos2(px + 5.5, col_track.bottom() - 1.0),
                                    );
                                    cp.rect_filled(box_r, 1.0, st.color);
                                    cp.rect_stroke(
                                        box_r,
                                        1.0,
                                        Stroke::new(if is_sel { 1.8 } else { 1.0 }, outline),
                                        egui::StrokeKind::Outside,
                                    );
                                }

                                if col_resp.drag_started()
                                    && let Some(pos) = col_resp.interact_pointer_pos()
                                {
                                    let t = ((pos.x - col_track.left())
                                        / col_track.width().max(1.0))
                                    .clamp(0.0, 1.0);
                                    if let Some((idx, dist)) = (0..col_n)
                                        .map(|i| (i, (g.stop_at(i).offset - t).abs()))
                                        .min_by(|a, b| a.1.total_cmp(&b.1))
                                        && dist <= 0.06
                                    {
                                        active_track = ActiveGradientTrack::Color;
                                        *selected_color_stop = idx;
                                        dragging_color = Some(idx);
                                    }
                                } else if col_resp.double_clicked()
                                    && let Some(pos) = col_resp.interact_pointer_pos()
                                    && handle_color_stop_double_click(
                                        ui.ctx(),
                                        g,
                                        col_track,
                                        pos,
                                        selected_color_stop,
                                    )
                                {
                                    active_track = ActiveGradientTrack::Color;
                                } else if col_resp.clicked()
                                    && let Some(pos) = col_resp.interact_pointer_pos()
                                {
                                    let t = ((pos.x - col_track.left())
                                        / col_track.width().max(1.0))
                                    .clamp(0.0, 1.0);
                                    if let Some((idx, dist)) = (0..col_n)
                                        .map(|i| (i, (g.stop_at(i).offset - t).abs()))
                                        .min_by(|a, b| a.1.total_cmp(&b.1))
                                        && dist <= 0.055
                                    {
                                        active_track = ActiveGradientTrack::Color;
                                        *selected_color_stop = idx;
                                    } else if col_n < crate::doc::MAX_GRADIENT_STOPS {
                                        let sampled = g.sample_color_t(t);
                                        if let Some(new_i) = g.add_stop(t, sampled) {
                                            active_track = ActiveGradientTrack::Color;
                                            *selected_color_stop = new_i;
                                            changed = true;
                                        }
                                    }
                                }

                                if let Some(d_idx) = dragging_color {
                                    if let Some(pos) = ctx.pointer_interact_pos() {
                                        if (pos.y - col_track.center().y).abs() > 30.0
                                            && g.active_stop_count() > 2
                                        {
                                            if g.remove_stop(d_idx) {
                                                *selected_color_stop = (*selected_color_stop)
                                                    .min(g.active_stop_count().saturating_sub(1));
                                                dragging_color = None;
                                                changed = true;
                                            }
                                        } else {
                                            let t = ((pos.x - col_track.left())
                                                / col_track.width().max(1.0))
                                            .clamp(0.0, 1.0);
                                            let cur_col = g.stops[d_idx].color;
                                            g.stops[d_idx].offset = t;
                                            g.normalize_stops();
                                            let new_n = g.active_stop_count();
                                            if let Some(new_idx) =
                                                g.stops[..new_n].iter().position(|s| {
                                                    (s.offset - t).abs() < 1e-4
                                                        && s.color == cur_col
                                                })
                                            {
                                                *selected_color_stop = new_idx;
                                                dragging_color = Some(new_idx);
                                            }
                                            changed = true;
                                        }
                                    }
                                    if ctx.input(|i| !i.pointer.any_down()) {
                                        dragging_color = None;
                                    }
                                }
                                col_resp.on_hover_text(
                            "Color stops — click to add, drag pin to move, drag away to delete",
                        );
                            });

                            ui.separator();

                            // ── Row 3: Reverse | Position % | Angle ° (Fireworks CS6 bottom bar) ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
                                if ui
                                    .button(RichText::new("⇄").small())
                                    .on_hover_text("Reverse gradient color & opacity stops")
                                    .clicked()
                                {
                                    g.reverse();
                                    changed = true;
                                }

                                ui.label(RichText::new("↔").small().color(p.text_dim));
                                match active_track {
                                    ActiveGradientTrack::Color => {
                                        let idx = (*selected_color_stop)
                                            .min(g.active_stop_count().saturating_sub(1));
                                        let mut pct = (g.stops[idx].offset * 100.0).round();
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut pct)
                                                    .range(0.0..=100.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .on_hover_text("Selected color stop position")
                                            .changed()
                                        {
                                            let cur_col = g.stops[idx].color;
                                            let new_off = (pct / 100.0).clamp(0.0, 1.0);
                                            g.stops[idx].offset = new_off;
                                            g.normalize_stops();
                                            let new_n = g.active_stop_count();
                                            if let Some(ni) =
                                                g.stops[..new_n].iter().position(|s| {
                                                    (s.offset - new_off).abs() < 1e-4
                                                        && s.color == cur_col
                                                })
                                            {
                                                *selected_color_stop = ni;
                                            }
                                            changed = true;
                                        }
                                    }
                                    ActiveGradientTrack::Opacity => {
                                        let idx = selected_op_stop
                                            .min(g.active_opacity_stop_count().saturating_sub(1));
                                        let mut pct = (g.opacity_stops[idx].offset * 100.0).round();
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut pct)
                                                    .range(0.0..=100.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .on_hover_text("Selected opacity stop position")
                                            .changed()
                                        {
                                            let cur_op = g.opacity_stops[idx].opacity;
                                            let new_off = (pct / 100.0).clamp(0.0, 1.0);
                                            g.opacity_stops[idx].offset = new_off;
                                            g.normalize_opacity_stops();
                                            let new_n = g.active_opacity_stop_count();
                                            if let Some(ni) =
                                                g.opacity_stops[..new_n].iter().position(|s| {
                                                    (s.offset - new_off).abs() < 1e-4
                                                        && (s.opacity - cur_op).abs() < 1e-4
                                                })
                                            {
                                                selected_op_stop = ni;
                                            }
                                            changed = true;
                                        }
                                    }
                                }

                                ui.label(RichText::new("∠").small().color(p.text_dim));
                                let mut angle = g.angle_deg().round();
                                if ui
                                    .add(
                                        egui::DragValue::new(&mut angle)
                                            .range(0.0..=360.0)
                                            .speed(1.0)
                                            .suffix("°"),
                                    )
                                    .on_hover_text("Gradient direction angle")
                                    .changed()
                                {
                                    g.set_angle_deg(angle);
                                    changed = true;
                                }
                            });

                            // ── Row 4: Selected Stop Editor (Color swatch or Opacity slider + Add/Delete) ──
                            ui.horizontal(|ui| {
                                ui.spacing_mut().item_spacing = Vec2::new(5.0, 0.0);
                                match active_track {
                                    ActiveGradientTrack::Color => {
                                        let n = g.active_stop_count();
                                        let idx = (*selected_color_stop).min(n.saturating_sub(1));
                                        ui.label(
                                            RichText::new(format!("Stop {}/{}:", idx + 1, n))
                                                .small()
                                                .color(p.text_dim),
                                        );
                                        let mut col = g.stops[idx].color;
                                        if cs6_color_button(
                                            ui,
                                            "pop_grad_stop_col",
                                            p,
                                            &mut col,
                                            None,
                                        ) {
                                            g.stops[idx].color = col;
                                            g.normalize_stops();
                                            changed = true;
                                        }
                                        if ui
                                            .add_enabled(
                                                n < crate::doc::MAX_GRADIENT_STOPS,
                                                egui::Button::new(RichText::new("+").small()),
                                            )
                                            .on_hover_text("Add color stop")
                                            .clicked()
                                        {
                                            let cur = g.stop_at(idx);
                                            let next_off = if idx + 1 < n {
                                                (cur.offset + g.stop_at(idx + 1).offset) * 0.5
                                            } else {
                                                (cur.offset * 0.5).clamp(0.05, 0.95)
                                            };
                                            let sampled = g.sample_color_t(next_off);
                                            if let Some(ni) = g.add_stop(next_off, sampled) {
                                                *selected_color_stop = ni;
                                                changed = true;
                                            }
                                        }
                                        if ui
                                            .add_enabled(
                                                n > 2,
                                                egui::Button::new(RichText::new("−").small()),
                                            )
                                            .on_hover_text("Remove selected color stop")
                                            .clicked()
                                            && g.remove_stop(idx)
                                        {
                                            *selected_color_stop = (*selected_color_stop)
                                                .min(g.active_stop_count() - 1);
                                            changed = true;
                                        }
                                    }
                                    ActiveGradientTrack::Opacity => {
                                        let n = g.active_opacity_stop_count();
                                        let idx = selected_op_stop.min(n.saturating_sub(1));
                                        ui.label(
                                            RichText::new(format!("Opacity {}/{}:", idx + 1, n))
                                                .small()
                                                .color(p.text_dim),
                                        );
                                        let mut op_pct =
                                            (g.opacity_stops[idx].opacity * 100.0).round();
                                        if ui
                                            .add(
                                                egui::DragValue::new(&mut op_pct)
                                                    .range(0.0..=100.0)
                                                    .speed(1.0)
                                                    .suffix("%"),
                                            )
                                            .on_hover_text("Selected stop opacity")
                                            .changed()
                                        {
                                            g.opacity_stops[idx].opacity =
                                                (op_pct / 100.0).clamp(0.0, 1.0);
                                            changed = true;
                                        }
                                        if ui
                                            .add_enabled(
                                                n < crate::doc::MAX_OPACITY_STOPS,
                                                egui::Button::new(RichText::new("+").small()),
                                            )
                                            .on_hover_text("Add opacity stop")
                                            .clicked()
                                        {
                                            let cur = g.opacity_stop_at(idx);
                                            let next_off = if idx + 1 < n {
                                                (cur.offset + g.opacity_stop_at(idx + 1).offset)
                                                    * 0.5
                                            } else {
                                                (cur.offset * 0.5).clamp(0.05, 0.95)
                                            };
                                            let sampled = g.sample_opacity_t(next_off);
                                            if let Some(ni) = g.add_opacity_stop(next_off, sampled)
                                            {
                                                selected_op_stop = ni;
                                                changed = true;
                                            }
                                        }
                                        if ui
                                            .add_enabled(
                                                n > 2,
                                                egui::Button::new(RichText::new("−").small()),
                                            )
                                            .on_hover_text("Remove selected opacity stop")
                                            .clicked()
                                            && g.remove_opacity_stop(idx)
                                        {
                                            selected_op_stop = selected_op_stop
                                                .min(g.active_opacity_stop_count() - 1);
                                            changed = true;
                                        }
                                    }
                                }
                            });
                        });
                });
        });

    ctx.data_mut(|d| {
        d.insert_temp(track_id, active_track);
        d.insert_temp(op_sel_id, selected_op_stop);
        if let Some(c) = dragging_color {
            d.insert_temp(color_drag_id, c);
        } else {
            d.remove::<usize>(color_drag_id);
        }
        if let Some(o) = dragging_op {
            d.insert_temp(op_drag_id, o);
        } else {
            d.remove::<usize>(op_drag_id);
        }
    });

    (changed, keep_open)
}

pub(super) struct BrushPresetSpec {
    pub(super) name: &'static str,
    pub(super) desc: &'static str,
    size: f32,
    feather: f32,
    opacity: f32,
    flow: f32,
    spacing: f32,
    scatter: f32,
    angle_deg: f32,
    roundness: f32,
    smoothing: f32,
    shape: crate::app::BrushShape,
}

pub(super) const BRUSH_PRESETS: &[BrushPresetSpec] = &[
    BrushPresetSpec {
        name: "Soft Round",
        desc: "Smooth blended painting",
        size: 20.0,
        feather: 0.55,
        opacity: 1.0,
        flow: 0.85,
        spacing: 0.18,
        scatter: 0.0,
        angle_deg: 0.0,
        roundness: 1.0,
        smoothing: 0.35,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Hard Ink",
        desc: "Crisp clean linework",
        size: 8.0,
        feather: 0.0,
        opacity: 1.0,
        flow: 1.0,
        spacing: 0.10,
        scatter: 0.0,
        angle_deg: 0.0,
        roundness: 1.0,
        smoothing: 0.50,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Calligraphy",
        desc: "Angled flat nib stroke",
        size: 18.0,
        feather: 0.05,
        opacity: 1.0,
        flow: 0.95,
        spacing: 0.08,
        scatter: 0.0,
        angle_deg: 42.0,
        roundness: 0.25,
        smoothing: 0.55,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Charcoal",
        desc: "Textured scattered grain",
        size: 22.0,
        feather: 0.45,
        opacity: 0.9,
        flow: 0.45,
        spacing: 0.22,
        scatter: 0.65,
        angle_deg: 15.0,
        roundness: 0.6,
        smoothing: 0.25,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Airbrush",
        desc: "Soft wide spray buildup",
        size: 42.0,
        feather: 0.95,
        opacity: 0.75,
        flow: 0.18,
        spacing: 0.12,
        scatter: 0.35,
        angle_deg: 0.0,
        roundness: 1.0,
        smoothing: 0.40,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Dry Ink",
        desc: "Organic dry-nib texture",
        size: 12.0,
        feather: 0.10,
        opacity: 0.95,
        flow: 0.70,
        spacing: 0.16,
        scatter: 0.25,
        angle_deg: 10.0,
        roundness: 0.85,
        smoothing: 0.45,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Bristle Oil",
        desc: "Painterly flat bristle",
        size: 28.0,
        feather: 0.35,
        opacity: 0.92,
        flow: 0.55,
        spacing: 0.14,
        scatter: 0.45,
        angle_deg: 25.0,
        roundness: 0.45,
        smoothing: 0.35,
        shape: crate::app::BrushShape::Square,
    },
    BrushPresetSpec {
        name: "Watercolor",
        desc: "Translucent wet wash",
        size: 34.0,
        feather: 0.85,
        opacity: 0.45,
        flow: 0.22,
        spacing: 0.15,
        scatter: 0.30,
        angle_deg: 0.0,
        roundness: 0.95,
        smoothing: 0.50,
        shape: crate::app::BrushShape::Round,
    },
    BrushPresetSpec {
        name: "Pixel",
        desc: "Hard-edged pixel art",
        size: 4.0,
        feather: 0.0,
        opacity: 1.0,
        flow: 1.0,
        spacing: 0.10,
        scatter: 0.0,
        angle_deg: 0.0,
        roundness: 1.0,
        smoothing: 0.0,
        shape: crate::app::BrushShape::Square,
    },
    BrushPresetSpec {
        name: "Sketch",
        desc: "Light graphite pencil",
        size: 6.0,
        feather: 0.15,
        opacity: 0.70,
        flow: 0.60,
        spacing: 0.12,
        scatter: 0.18,
        angle_deg: 0.0,
        roundness: 0.80,
        smoothing: 0.40,
        shape: crate::app::BrushShape::Round,
    },
];

pub(super) fn apply_brush_preset(app: &mut FireCraft, preset: &BrushPresetSpec) {
    app.brush_preset_name = preset.name.to_string();
    app.brush_size = preset.size;
    app.brush_feather = preset.feather;
    app.brush_opacity = preset.opacity;
    app.brush_flow = preset.flow;
    app.brush_spacing = preset.spacing;
    app.brush_scatter = preset.scatter;
    app.brush_angle_deg = preset.angle_deg;
    app.brush_roundness = preset.roundness;
    app.stroke_smoothing = preset.smoothing;
    app.brush_shape = preset.shape;
    app.status = format!("Brush preset: {}", preset.name);
}

#[allow(clippy::too_many_arguments)]
fn paint_brush_stamp(
    painter: &egui::Painter,
    center: egui::Pos2,
    rx: f32,
    ry: f32,
    angle_rad: f32,
    shape: crate::app::BrushShape,
    feather: f32,
    color: Color32,
) {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    let rings = if feather > 0.04 { 4 } else { 1 };
    let cos_a = angle_rad.cos();
    let sin_a = angle_rad.sin();
    let rot = |dx: f32, dy: f32| {
        pos2(
            center.x + dx * cos_a - dy * sin_a,
            center.y + dx * sin_a + dy * cos_a,
        )
    };
    for ring in (0..rings).rev() {
        let t = ring as f32 / rings.max(1) as f32;
        let scale = if rings == 1 {
            1.0
        } else {
            (1.0 - feather * 0.55) + feather * 0.55 * (1.0 - t)
        };
        let layer_alpha = if rings == 1 {
            a
        } else {
            let falloff = (1.0 - t * 0.65).powi(2);
            ((a as f32 / rings as f32) * 1.45 * falloff)
                .round()
                .clamp(1.0, 255.0) as u8
        };
        let c = Color32::from_rgba_unmultiplied(r, g, b, layer_alpha);
        let sx = (rx * scale).max(0.8);
        let sy = (ry * scale).max(0.8);
        match shape {
            crate::app::BrushShape::Square => {
                let pts = vec![rot(-sx, -sy), rot(sx, -sy), rot(sx, sy), rot(-sx, sy)];
                painter.add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
            }
            crate::app::BrushShape::Round => {
                if (sx - sy).abs() <= 0.4 {
                    painter.circle_filled(center, sx, c);
                } else {
                    let segs = 18usize;
                    let pts: Vec<egui::Pos2> = (0..segs)
                        .map(|i| {
                            let th = (i as f32 / segs as f32) * std::f32::consts::TAU;
                            rot(th.cos() * sx, th.sin() * sy)
                        })
                        .collect();
                    painter.add(egui::Shape::convex_polygon(pts, c, Stroke::NONE));
                }
            }
        }
    }
}

/// Paints a live Brush Tip preview (exact shape, roundness, angle, feather falloff).
#[allow(clippy::too_many_arguments)]
fn paint_brush_tip_preview(
    painter: &egui::Painter,
    rect: Rect,
    shape: crate::app::BrushShape,
    size: f32,
    feather: f32,
    angle_deg: f32,
    roundness: f32,
    color: Color32,
    p: crate::theme::Palette,
) {
    paint_checkerboard(painter, rect.shrink(1.0), 5.0);
    let max_r = (rect.width().min(rect.height()) * 0.40).max(4.0);
    let rx = ((size / 64.0).clamp(0.18, 1.0) * max_r).max(3.0);
    let ry = (rx * roundness.clamp(0.1, 1.0)).max(1.6);
    paint_brush_stamp(
        painter,
        rect.center(),
        rx,
        ry,
        angle_deg.to_radians(),
        shape,
        feather,
        color,
    );
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
}

/// Paints a deterministic live S-curve stroke preview using the real brush parameters.
#[allow(clippy::too_many_arguments)]
fn paint_brush_stroke_preview(
    painter: &egui::Painter,
    rect: Rect,
    shape: crate::app::BrushShape,
    size: f32,
    feather: f32,
    opacity: f32,
    flow: f32,
    spacing: f32,
    scatter: f32,
    angle_deg: f32,
    roundness: f32,
    color: Color32,
    p: crate::theme::Palette,
) {
    painter.rect_filled(rect, 3.0, p.well);
    let clipped = painter.with_clip_rect(rect.shrink(1.5));
    let [r, g, b, _] = color.to_srgba_unmultiplied();
    let max_d = (rect.height() * 0.52).clamp(6.0, 22.0);
    let rx = ((size / 64.0).clamp(0.16, 1.0) * max_d * 0.5).max(1.8);
    let ry = (rx * roundness.clamp(0.1, 1.0)).max(1.0);
    let pad_x = (rx + 6.0).min(rect.width() * 0.16);
    let x0 = rect.left() + pad_x;
    let x1 = rect.right() - pad_x;
    let span_x = (x1 - x0).max(8.0);
    let cy = rect.center().y;
    let amp = (rect.height() * 0.24).max(3.0);
    let step_px = (rx * 2.0 * spacing.clamp(0.08, 1.8)).max(2.0);
    let count = ((span_x / step_px).ceil() as usize).clamp(8, 72);
    let dab_a = (opacity.clamp(0.08, 1.0) * flow.clamp(0.12, 1.0) * 255.0)
        .round()
        .clamp(12.0, 255.0) as u8;
    let dab_c = Color32::from_rgba_unmultiplied(r, g, b, dab_a);
    let ang = angle_deg.to_radians();
    for i in 0..=count {
        let t = i as f32 / count.max(1) as f32;
        let base_x = x0 + t * span_x;
        let base_y = cy + (t * std::f32::consts::TAU).sin() * amp * (1.0 - (t - 0.5).abs() * 0.5);
        // Deterministic pseudo-noise so scatter never flickers between frames.
        let jitter = ((i as f32 * 12.9898).sin() * 43_758.547).fract() - 0.5;
        let jitter_y = jitter * scatter.clamp(0.0, 2.0) * rx * 1.4;
        // Subtle start/end pressure taper so the stroke feels natural and alive.
        let taper = (t * 5.0).min(1.0).min(((1.0 - t) * 5.0).min(1.0));
        let scale = 0.65 + 0.35 * taper;
        paint_brush_stamp(
            &clipped,
            pos2(base_x, base_y + jitter_y),
            rx * scale,
            ry * scale,
            ang,
            shape,
            feather,
            dab_c,
        );
    }
    painter.rect_stroke(
        rect,
        3.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Inside,
    );
}

fn brush_preset_combobox(
    ui: &mut Ui,
    app: &mut FireCraft,
    p: crate::theme::Palette,
    id_salt: &str,
    width: f32,
) {
    let preview_col = app.fill;
    let cur_name = if app.brush_preset_name.is_empty() {
        "Soft Round".to_string()
    } else {
        app.brush_preset_name.clone()
    };
    egui::ComboBox::from_id_salt(id_salt)
        .width(width)
        .height(340.0)
        .selected_text(cur_name)
        .show_ui(ui, |ui| {
            ui.set_min_width(228.0);
            for preset in BRUSH_PRESETS {
                let selected = app.brush_preset_name == preset.name;
                let (row_r, resp) = ui.allocate_exact_size(Vec2::new(220.0, 28.0), Sense::click());
                if selected {
                    ui.painter()
                        .rect_filled(row_r, 3.0, p.selection.gamma_multiply(0.32));
                } else if resp.hovered() {
                    ui.painter().rect_filled(row_r, 3.0, p.well);
                }
                let thumb_r = Rect::from_min_size(
                    pos2(row_r.left() + 3.0, row_r.top() + 3.0),
                    Vec2::new(56.0, 22.0),
                );
                paint_brush_stroke_preview(
                    ui.painter(),
                    thumb_r,
                    preset.shape,
                    preset.size,
                    preset.feather,
                    preset.opacity,
                    preset.flow,
                    preset.spacing,
                    preset.scatter,
                    preset.angle_deg,
                    preset.roundness,
                    preview_col,
                    p,
                );
                ui.painter().text(
                    pos2(thumb_r.right() + 7.0, row_r.center().y - 5.0),
                    Align2::LEFT_CENTER,
                    preset.name,
                    FontId::proportional(11.5),
                    if selected { p.accent } else { p.text },
                );
                ui.painter().text(
                    pos2(thumb_r.right() + 7.0, row_r.center().y + 6.0),
                    Align2::LEFT_CENTER,
                    preset.desc,
                    FontId::proportional(9.5),
                    p.text_dim,
                );
                if resp
                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                    .clicked()
                {
                    apply_brush_preset(app, preset);
                    ui.close();
                }
            }
        });
}

fn percent_slider(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    p: crate::theme::Palette,
) {
    ui.horizontal(|ui| {
        ui.add_sized(
            Vec2::new(54.0, 16.0),
            egui::Label::new(RichText::new(label).small().color(p.text_dim)),
        );
        ui.add(
            egui::Slider::new(value, range)
                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                .custom_parser(|t| {
                    t.trim_end_matches('%')
                        .parse::<f64>()
                        .ok()
                        .map(|v| v / 100.0)
                }),
        );
    });
}

/// Compact 4-zone CS6-grade Paint Brush Properties bar (no vertical overflow, live
/// tip + stroke previews, thumbnail Preset dropdown, and quick Brush Studio button).
fn draw_brush_properties_bar(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let prev_slider_w = ui.spacing().slider_width;
    ui.spacing_mut().slider_width = 62.0;
    ui.horizontal_top(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
        // Zone 1: Live Tip Preview + Preset Dropdown + Stroke Preview
        ui.vertical(|ui| {
            ui.set_width(164.0);
            ui.spacing_mut().item_spacing = Vec2::new(5.0, 4.0);
            ui.horizontal(|ui| {
                let (tip_r, tip_resp) = ui.allocate_exact_size(Vec2::splat(40.0), Sense::click());
                paint_brush_tip_preview(
                    ui.painter(),
                    tip_r,
                    app.brush_shape,
                    app.brush_size,
                    app.brush_feather,
                    app.brush_angle_deg,
                    app.brush_roundness,
                    app.fill,
                    p,
                );
                if tip_resp
                    .on_hover_text("Click to open Brush Studio")
                    .clicked()
                {
                    app.show_brush_studio = true;
                }
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                    brush_preset_combobox(ui, app, p, "brush_props_preset_combo", 124.0);
                    if ui
                        .add(
                            egui::Button::new(RichText::new("Brush Studio…").small().color(p.text))
                                .min_size(Vec2::new(124.0, 18.0))
                                .fill(p.well)
                                .stroke(Stroke::new(1.0, p.accent.gamma_multiply(0.7))),
                        )
                        .on_hover_text("Open floating Brush Settings studio window")
                        .clicked()
                    {
                        app.show_brush_studio = !app.show_brush_studio;
                    }
                });
            });
            let (str_r, _) = ui.allocate_exact_size(Vec2::new(164.0, 26.0), Sense::hover());
            paint_brush_stroke_preview(
                ui.painter(),
                str_r,
                app.brush_shape,
                app.brush_size,
                app.brush_feather,
                app.brush_opacity,
                app.brush_flow,
                app.brush_spacing,
                app.brush_scatter,
                app.brush_angle_deg,
                app.brush_roundness,
                app.fill,
                p,
            );
        });

        ui.separator();

        // Zone 2: Size, Quick sizes, Feather, Tip Shape
        ui.vertical(|ui| {
            ui.set_width(152.0);
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(46.0, 16.0),
                    egui::Label::new(RichText::new("Size:").small().color(p.text_dim)),
                );
                ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=64.0).suffix(" px"));
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                ui.add_space(46.0);
                for sz in [4.0_f32, 8.0, 16.0, 32.0, 64.0] {
                    if ui
                        .selectable_label(
                            (app.brush_size - sz).abs() < 0.5,
                            RichText::new(format!("{sz:.0}")).small(),
                        )
                        .clicked()
                    {
                        app.brush_size = sz;
                    }
                }
            });
            percent_slider(ui, "Feather:", &mut app.brush_feather, 0.0..=1.0, p);
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(46.0, 16.0),
                    egui::Label::new(RichText::new("Tip:").small().color(p.text_dim)),
                );
                ui.selectable_value(
                    &mut app.brush_shape,
                    crate::app::BrushShape::Round,
                    RichText::new("Round").small(),
                );
                ui.selectable_value(
                    &mut app.brush_shape,
                    crate::app::BrushShape::Square,
                    RichText::new("Square").small(),
                );
            });
        });

        ui.separator();

        // Zone 3: Opacity, Flow, Smoothing
        ui.vertical(|ui| {
            ui.set_width(148.0);
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
            percent_slider(ui, "Opacity:", &mut app.brush_opacity, 0.05..=1.0, p);
            percent_slider(ui, "Flow:", &mut app.brush_flow, 0.05..=1.0, p);
            percent_slider(ui, "Smooth:", &mut app.stroke_smoothing, 0.0..=0.9, p);
        });

        ui.separator();

        // Zone 4: Spacing, Scatter, Angle, Roundness, Pressure
        ui.vertical(|ui| {
            ui.set_width(184.0);
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
            percent_slider(ui, "Spacing:", &mut app.brush_spacing, 0.05..=2.0, p);
            percent_slider(ui, "Scatter:", &mut app.brush_scatter, 0.0..=2.0, p);
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(54.0, 16.0),
                    egui::Label::new(RichText::new("Angle:").small().color(p.text_dim)),
                );
                ui.add(egui::Slider::new(&mut app.brush_angle_deg, 0.0..=360.0).suffix("°"));
            });
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(5.0, 0.0);
                ui.label(RichText::new("Pressure:").small().color(p.text_dim));
                ui.checkbox(&mut app.brush_pressure_size, RichText::new("Sz").small())
                    .on_hover_text("Scale brush size with pen/stylus pressure");
                ui.checkbox(&mut app.brush_pressure_opacity, RichText::new("Op").small())
                    .on_hover_text("Modulate brush opacity with pen/stylus pressure");
                ui.checkbox(&mut app.brush_pressure_flow, RichText::new("Fl").small())
                    .on_hover_text("Modulate brush flow with pen/stylus pressure");
            });
        });
    });
    ui.spacing_mut().slider_width = prev_slider_w;
}

/// Floating `Brush Settings` studio window opened from Brush Properties or `Window -> Brush Settings…`.
#[allow(dead_code)]
pub fn brush_studio_window(app: &mut FireCraft) {
    if !app.show_brush_studio {
        return;
    }
    let p = app.palette;
    let mut open = app.show_brush_studio;
    let screen = app.ctx.content_rect();
    let default_pos = egui::pos2(
        (screen.left() + 88.0).max(16.0),
        (screen.top() + 88.0).max(48.0),
    );
    let default_w = 376.0_f32.min((screen.width() - 24.0).max(300.0));
    egui::Window::new("Brush Settings")
        .id(egui::Id::unique("firecraft_brush_studio_window"))
        .open(&mut open)
        .collapsible(false)
        .resizable(false)
        .default_pos(default_pos)
        .constrain_to(screen)
        .fixed_size(Vec2::new(default_w, 0.0))
        .max_size(Vec2::new(default_w, (screen.height() - 48.0).max(240.0)))
        .show(&app.ctx.clone(), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 6.0);
            // Hero live Tip + Stroke preview banner
            ui.horizontal(|ui| {
                let (tip_r, _) = ui.allocate_exact_size(Vec2::splat(64.0), Sense::hover());
                paint_brush_tip_preview(
                    ui.painter(),
                    tip_r,
                    app.brush_shape,
                    app.brush_size,
                    app.brush_feather,
                    app.brush_angle_deg,
                    app.brush_roundness,
                    app.fill,
                    p,
                );
                let stroke_w = (ui.available_width()).clamp(180.0, 296.0);
                let (str_r, _) = ui.allocate_exact_size(Vec2::new(stroke_w, 64.0), Sense::hover());
                paint_brush_stroke_preview(
                    ui.painter(),
                    str_r,
                    app.brush_shape,
                    app.brush_size,
                    app.brush_feather,
                    app.brush_opacity,
                    app.brush_flow,
                    app.brush_spacing,
                    app.brush_scatter,
                    app.brush_angle_deg,
                    app.brush_roundness,
                    app.fill,
                    p,
                );
            });

            // Preset dropdown + Reset
            ui.horizontal(|ui| {
                ui.label(RichText::new("Preset:").small().strong().color(p.text));
                brush_preset_combobox(ui, app, p, "brush_studio_preset_combo", 218.0);
                if ui.small_button("Reset").clicked()
                    && let Some(spec) = BRUSH_PRESETS
                        .iter()
                        .find(|b| b.name == app.brush_preset_name)
                        .or_else(|| BRUSH_PRESETS.first())
                {
                    apply_brush_preset(app, spec);
                }
            });

            // 2-column Preset Thumbnail Gallery
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(3.0)
                .inner_margin(egui::Margin::same(6))
                .show(ui, |ui| {
                    ui.label(
                        RichText::new("PRESET GALLERY")
                            .size(10.0)
                            .strong()
                            .color(p.text_dim),
                    );
                    egui::Grid::new("brush_studio_gallery_grid")
                        .num_columns(2)
                        .spacing([6.0, 5.0])
                        .show(ui, |ui| {
                            for (idx, preset) in BRUSH_PRESETS.iter().enumerate() {
                                let selected = app.brush_preset_name == preset.name;
                                let (card_r, resp) =
                                    ui.allocate_exact_size(Vec2::new(166.0, 34.0), Sense::click());
                                ui.painter().rect_filled(
                                    card_r,
                                    3.0,
                                    if selected {
                                        p.selection.gamma_multiply(0.30)
                                    } else {
                                        p.well
                                    },
                                );
                                ui.painter().rect_stroke(
                                    card_r,
                                    3.0,
                                    Stroke::new(
                                        if selected { 1.4 } else { 1.0 },
                                        if selected || resp.hovered() {
                                            p.accent
                                        } else {
                                            p.stroke
                                        },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                let thumb_r = Rect::from_min_size(
                                    pos2(card_r.left() + 4.0, card_r.top() + 5.0),
                                    Vec2::new(52.0, 24.0),
                                );
                                paint_brush_stroke_preview(
                                    ui.painter(),
                                    thumb_r,
                                    preset.shape,
                                    preset.size,
                                    preset.feather,
                                    preset.opacity,
                                    preset.flow,
                                    preset.spacing,
                                    preset.scatter,
                                    preset.angle_deg,
                                    preset.roundness,
                                    app.fill,
                                    p,
                                );
                                ui.painter().text(
                                    pos2(thumb_r.right() + 6.0, card_r.center().y - 5.0),
                                    Align2::LEFT_CENTER,
                                    preset.name,
                                    FontId::proportional(11.0),
                                    if selected { Color32::WHITE } else { p.text },
                                );
                                ui.painter().text(
                                    pos2(thumb_r.right() + 6.0, card_r.center().y + 6.0),
                                    Align2::LEFT_CENTER,
                                    preset.desc,
                                    FontId::proportional(9.0),
                                    p.text_dim,
                                );
                                if resp
                                    .on_hover_cursor(egui::CursorIcon::PointingHand)
                                    .clicked()
                                {
                                    apply_brush_preset(app, preset);
                                }
                                if idx % 2 == 1 {
                                    ui.end_row();
                                }
                            }
                        });
                });

            let prev_sw = ui.spacing().slider_width;
            ui.spacing_mut().slider_width = 180.0;

            ui.label(
                RichText::new("TIP GEOMETRY")
                    .size(10.0)
                    .strong()
                    .color(p.text_dim),
            );
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(72.0, 16.0),
                    egui::Label::new(RichText::new("Size:").small().color(p.text_dim)),
                );
                ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=64.0).suffix(" px"));
            });
            ui.horizontal(|ui| {
                ui.add_space(72.0);
                for sz in [4.0_f32, 8.0, 16.0, 32.0, 64.0] {
                    if ui
                        .selectable_label(
                            (app.brush_size - sz).abs() < 0.5,
                            RichText::new(format!("{sz:.0}")).small(),
                        )
                        .clicked()
                    {
                        app.brush_size = sz;
                    }
                }
            });
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(72.0, 16.0),
                    egui::Label::new(RichText::new("Tip Shape:").small().color(p.text_dim)),
                );
                ui.selectable_value(&mut app.brush_shape, crate::app::BrushShape::Round, "Round");
                ui.selectable_value(
                    &mut app.brush_shape,
                    crate::app::BrushShape::Square,
                    "Square",
                );
            });
            percent_slider(ui, "Roundness:", &mut app.brush_roundness, 0.1..=1.0, p);
            ui.horizontal(|ui| {
                ui.add_sized(
                    Vec2::new(72.0, 16.0),
                    egui::Label::new(RichText::new("Angle:").small().color(p.text_dim)),
                );
                ui.add(egui::Slider::new(&mut app.brush_angle_deg, 0.0..=360.0).suffix("°"));
            });
            percent_slider(ui, "Feather:", &mut app.brush_feather, 0.0..=1.0, p);

            ui.separator();
            ui.label(
                RichText::new("PAINT & STROKE")
                    .size(10.0)
                    .strong()
                    .color(p.text_dim),
            );
            percent_slider(ui, "Opacity:", &mut app.brush_opacity, 0.05..=1.0, p);
            percent_slider(ui, "Flow:", &mut app.brush_flow, 0.05..=1.0, p);
            percent_slider(ui, "Smoothing:", &mut app.stroke_smoothing, 0.0..=0.9, p);
            percent_slider(ui, "Spacing:", &mut app.brush_spacing, 0.05..=2.0, p);
            percent_slider(ui, "Scatter:", &mut app.brush_scatter, 0.0..=2.0, p);

            ui.separator();
            ui.label(
                RichText::new("STYLUS PRESSURE")
                    .size(10.0)
                    .strong()
                    .color(p.text_dim),
            );
            ui.horizontal(|ui| {
                ui.checkbox(&mut app.brush_pressure_size, "Size");
                ui.checkbox(&mut app.brush_pressure_opacity, "Opacity");
                ui.checkbox(&mut app.brush_pressure_flow, "Flow");
            });

            ui.spacing_mut().slider_width = prev_sw;
            ui.separator();
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!("Active: {}", app.brush_preset_name))
                        .small()
                        .color(p.text_dim),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.button("Done").clicked() {
                        app.show_brush_studio = false;
                    }
                });
            });
        });
    if !open {
        app.show_brush_studio = false;
    }
}

/// Clean, unit-formatted parametric controls for every `AutoShapeKind`.
pub(super) fn smart_shape_controls_ui(
    ui: &mut Ui,
    smart: &mut crate::doc::SmartShapeParams,
    p: crate::theme::Palette,
) -> bool {
    use crate::doc::AutoShapeKind;
    let mut changed = false;
    match smart.kind {
        AutoShapeKind::RoundedRect
        | AutoShapeKind::BeveledRect
        | AutoShapeKind::ChamferRect
        | AutoShapeKind::Capsule => {
            let max_r = smart.half_size.x.min(smart.half_size.y).max(1.0);
            ui.label(RichText::new("Corner:").small().color(p.text_dim));
            if ui.small_button("−").clicked() {
                smart.param1 = (smart.param1 - 4.0).clamp(0.0, max_r);
                changed = true;
            }
            changed |= ui
                .add(
                    egui::Slider::new(&mut smart.param1, 0.0..=max_r)
                        .fixed_decimals(0)
                        .suffix(" px"),
                )
                .changed();
            if ui.small_button("+").clicked() {
                smart.param1 = (smart.param1 + 4.0).clamp(0.0, max_r);
                changed = true;
            }
            if ui.small_button("Sharp").clicked() {
                smart.param1 = 0.0;
                changed = true;
            }
            if ui.small_button("Pill").clicked() {
                smart.param1 = max_r;
                changed = true;
            }
        }
        AutoShapeKind::ArrowLine | AutoShapeKind::MeasureTool => {
            ui.label(RichText::new("Size:").small().color(p.text_dim));
            changed |= ui
                .add(
                    egui::Slider::new(&mut smart.param1, 4.0..=48.0)
                        .fixed_decimals(0)
                        .suffix(" px"),
                )
                .changed();
        }
        AutoShapeKind::ConnectorLine => {
            ui.label(RichText::new("Bend:").small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(10.0, 90.0);
            if ui
                .add(
                    egui::Slider::new(&mut pct, 10.0..=90.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(0.1, 0.9);
                changed = true;
            }
        }
        AutoShapeKind::Gear => {
            let mut teeth = smart.param2.round().clamp(5.0, 24.0) as u32;
            ui.label(RichText::new("Teeth:").small().color(p.text_dim));
            if ui.small_button("−").clicked() && teeth > 5 {
                teeth -= 1;
                smart.param2 = teeth as f32;
                changed = true;
            }
            if ui
                .add(egui::DragValue::new(&mut teeth).range(5..=24))
                .changed()
            {
                smart.param2 = teeth as f32;
                changed = true;
            }
            if ui.small_button("+").clicked() && teeth < 24 {
                teeth += 1;
                smart.param2 = teeth as f32;
                changed = true;
            }
            ui.label(RichText::new("Depth:").small().color(p.text_dim));
            let mut depth_pct = ((1.0 - smart.param1) * 100.0).clamp(10.0, 45.0);
            if ui
                .add(
                    egui::Slider::new(&mut depth_pct, 10.0..=45.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (1.0 - depth_pct / 100.0).clamp(0.55, 0.90);
                changed = true;
            }
        }
        AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Burst => {
            let mut sides = smart.param2.round().clamp(3.0, 100.0) as u32;
            let is_star = smart.param1 < 0.99;
            if ui.selectable_label(!is_star, "Polygon").clicked() {
                smart.param1 = 1.0;
                changed = true;
            }
            if ui.selectable_label(is_star, "Star").clicked() {
                smart.param1 = 0.48;
                changed = true;
            }
            ui.label(RichText::new("Sides:").small().color(p.text_dim));
            if ui.small_button("−").clicked() && sides > 3 {
                sides -= 1;
                smart.param2 = sides as f32;
                changed = true;
            }
            if ui
                .add(egui::DragValue::new(&mut sides).range(3..=100))
                .changed()
            {
                smart.param2 = sides as f32;
                changed = true;
            }
            if ui.small_button("+").clicked() && sides < 100 {
                sides += 1;
                smart.param2 = sides as f32;
                changed = true;
            }
            ui.label(RichText::new("Inner:").small().color(p.text_dim));
            let mut inner_pct = (smart.param1 * 100.0).clamp(10.0, 100.0);
            if ui
                .add(
                    egui::Slider::new(&mut inner_pct, 10.0..=100.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (inner_pct / 100.0).clamp(0.10, 1.0);
                changed = true;
            }
        }
        AutoShapeKind::Pie => {
            ui.label(RichText::new("Sweep:").small().color(p.text_dim));
            changed |= ui
                .add(
                    egui::Slider::new(&mut smart.param1, 5.0..=360.0)
                        .fixed_decimals(0)
                        .suffix("°"),
                )
                .changed();
            for deg in [90.0_f32, 180.0, 270.0, 360.0] {
                if ui.small_button(format!("{deg:.0}°")).clicked() {
                    smart.param1 = deg;
                    changed = true;
                }
            }
            ui.label(RichText::new("Start:").small().color(p.text_dim));
            changed |= ui
                .add(
                    egui::Slider::new(&mut smart.param2, -180.0..=180.0)
                        .fixed_decimals(0)
                        .suffix("°"),
                )
                .changed();
        }
        AutoShapeKind::Donut => {
            ui.label(RichText::new("Hole:").small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(12.0, 88.0);
            if ui
                .add(
                    egui::Slider::new(&mut pct, 12.0..=88.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(0.12, 0.88);
                changed = true;
            }
            for (lbl, v) in [("Thin", 0.78), ("Med", 0.55), ("Thick", 0.30)] {
                if ui.small_button(lbl).clicked() {
                    smart.param1 = v;
                    changed = true;
                }
            }
        }
        AutoShapeKind::Spiral => {
            ui.label(RichText::new("Turns:").small().color(p.text_dim));
            if ui.small_button("−").clicked() {
                smart.param1 = (smart.param1 - 0.5).clamp(1.0, 8.0);
                changed = true;
            }
            changed |= ui
                .add(egui::Slider::new(&mut smart.param1, 1.0..=8.0).fixed_decimals(1))
                .changed();
            if ui.small_button("+").clicked() {
                smart.param1 = (smart.param1 + 0.5).clamp(1.0, 8.0);
                changed = true;
            }
        }
        AutoShapeKind::Wave => {
            let mut cycles = smart.param1.round().clamp(1.0, 6.0) as u32;
            ui.label(RichText::new("Cycles:").small().color(p.text_dim));
            if ui
                .add(egui::DragValue::new(&mut cycles).range(1..=6))
                .changed()
            {
                smart.param1 = cycles as f32;
                changed = true;
            }
            ui.label(RichText::new("Amp:").small().color(p.text_dim));
            let mut amp = (smart.param2 * 100.0).clamp(20.0, 100.0);
            if ui
                .add(
                    egui::Slider::new(&mut amp, 20.0..=100.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param2 = (amp / 100.0).clamp(0.2, 1.0);
                changed = true;
            }
        }
        AutoShapeKind::Ruler => {
            let mut ticks = smart.param1.round().clamp(4.0, 24.0) as u32;
            ui.label(RichText::new("Ticks:").small().color(p.text_dim));
            if ui
                .add(egui::DragValue::new(&mut ticks).range(4..=24))
                .changed()
            {
                smart.param1 = ticks as f32;
                changed = true;
            }
            ui.label(RichText::new("Depth:").small().color(p.text_dim));
            let mut depth = (smart.param2 * 100.0).clamp(20.0, 85.0);
            if ui
                .add(
                    egui::Slider::new(&mut depth, 20.0..=85.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param2 = (depth / 100.0).clamp(0.2, 0.85);
                changed = true;
            }
        }
        AutoShapeKind::Clock => {
            let mut hour = smart.param1.round().clamp(1.0, 12.0) as u32;
            let mut min = smart.param2.round().clamp(0.0, 59.0) as u32;
            ui.label(RichText::new("Hour:").small().color(p.text_dim));
            if ui
                .add(egui::DragValue::new(&mut hour).range(1..=12))
                .changed()
            {
                smart.param1 = hour as f32;
                changed = true;
            }
            ui.label(RichText::new("Min:").small().color(p.text_dim));
            if ui
                .add(egui::DragValue::new(&mut min).range(0..=59))
                .changed()
            {
                smart.param2 = min as f32;
                changed = true;
            }
        }
        AutoShapeKind::Pinwheel => {
            let mut blades = smart.param2.round().clamp(3.0, 12.0) as u32;
            ui.label(RichText::new("Blades:").small().color(p.text_dim));
            if ui
                .add(egui::DragValue::new(&mut blades).range(3..=12))
                .changed()
            {
                smart.param2 = blades as f32;
                changed = true;
            }
            ui.label(RichText::new("Sweep:").small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(20.0, 85.0);
            if ui
                .add(
                    egui::Slider::new(&mut pct, 20.0..=85.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(0.2, 0.85);
                changed = true;
            }
        }
        AutoShapeKind::Thinking => {
            let mut puffs = smart.param2.round().clamp(6.0, 16.0) as u32;
            ui.label(RichText::new("Puffs:").small().color(p.text_dim));
            if ui
                .add(egui::DragValue::new(&mut puffs).range(6..=16))
                .changed()
            {
                smart.param2 = puffs as f32;
                changed = true;
            }
            ui.label(RichText::new("Fluff:").small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(6.0, 32.0);
            if ui
                .add(
                    egui::Slider::new(&mut pct, 6.0..=32.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(0.06, 0.32);
                changed = true;
            }
        }
        AutoShapeKind::Fire => {
            ui.label(RichText::new("Sway:").small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(-40.0, 40.0);
            if ui
                .add(
                    egui::Slider::new(&mut pct, -40.0..=40.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(-0.4, 0.4);
                changed = true;
            }
        }
        AutoShapeKind::Infinity => {
            ui.label(RichText::new("Loop Height:").small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(8.0, 42.0);
            if ui
                .add(
                    egui::Slider::new(&mut pct, 8.0..=42.0)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(0.08, 0.42);
                changed = true;
            }
        }
        AutoShapeKind::Callout | AutoShapeKind::SpeechOval => {
            ui.label(RichText::new("Tail X:").small().color(p.text_dim));
            changed |= ui
                .add(
                    egui::Slider::new(&mut smart.param1, -80.0..=80.0)
                        .fixed_decimals(0)
                        .suffix(" px"),
                )
                .changed();
            ui.label(RichText::new("Y:").small().color(p.text_dim));
            changed |= ui
                .add(
                    egui::Slider::new(&mut smart.param2, -80.0..=90.0)
                        .fixed_decimals(0)
                        .suffix(" px"),
                )
                .changed();
        }
        AutoShapeKind::Arrow
        | AutoShapeKind::Cross
        | AutoShapeKind::LShape
        | AutoShapeKind::Crescent
        | AutoShapeKind::Heart
        | AutoShapeKind::Cube
        | AutoShapeKind::Cylinder
        | AutoShapeKind::Frame
        | AutoShapeKind::Diamond
        | AutoShapeKind::Trapezoid
        | AutoShapeKind::Shield
        | AutoShapeKind::Ribbon
        | AutoShapeKind::Lightning => {
            let (lbl, lo, hi) = match smart.kind {
                AutoShapeKind::Arrow => ("Head:", 15.0, 75.0),
                AutoShapeKind::Cross | AutoShapeKind::LShape => ("Arm:", 15.0, 78.0),
                AutoShapeKind::Crescent => ("Arc:", 18.0, 78.0),
                AutoShapeKind::Heart => ("Cleft:", 20.0, 85.0),
                AutoShapeKind::Cube => ("Depth:", 15.0, 45.0),
                AutoShapeKind::Cylinder => ("Cap:", 12.0, 35.0),
                AutoShapeKind::Frame => ("Border:", 12.0, 45.0),
                AutoShapeKind::Diamond => ("Waist:", 20.0, 80.0),
                AutoShapeKind::Trapezoid => ("Taper:", 0.0, 75.0),
                AutoShapeKind::Shield => ("Curve:", 20.0, 75.0),
                AutoShapeKind::Ribbon => ("Notch:", 8.0, 45.0),
                _ => ("Width:", 20.0, 75.0),
            };
            ui.label(RichText::new(lbl).small().color(p.text_dim));
            let mut pct = (smart.param1 * 100.0).clamp(lo, hi);
            if ui
                .add(
                    egui::Slider::new(&mut pct, lo..=hi)
                        .fixed_decimals(0)
                        .suffix("%"),
                )
                .changed()
            {
                smart.param1 = (pct / 100.0).clamp(lo / 100.0, hi / 100.0);
                changed = true;
            }
        }
    }
    changed
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::unwrap_used, clippy::panic)]
mod tests {
    use super::*;
    use eframe::egui::{Event, Modifiers, Pos2, RawInput, Rect};

    const WIDTH: f32 = 1600.0;
    const HEIGHT: f32 = 640.0;

    fn input_sized(events: Vec<Event>, height: f32) -> RawInput {
        RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(WIDTH, height))),
            events,
            time: Some(3.0),
            ..Default::default()
        }
    }

    fn frame(
        ctx: &egui::Context,
        app: &mut FireCraft,
        events: Vec<Event>,
    ) -> Vec<egui::epaint::ClippedShape> {
        frame_sized(ctx, app, events, HEIGHT)
    }

    fn frame_sized(
        ctx: &egui::Context,
        app: &mut FireCraft,
        events: Vec<Event>,
        height: f32,
    ) -> Vec<egui::epaint::ClippedShape> {
        let mut output = ctx.run_ui(input_sized(events, height), |ui| properties_panel(ui, app));
        output.textures_delta.clear();
        output.shapes
    }

    fn text_center(shape: &egui::Shape, text: &str) -> Option<Pos2> {
        match shape {
            egui::Shape::Text(glyphs) if glyphs.galley.job.text == text => {
                Some(glyphs.visual_bounding_rect().center())
            }
            egui::Shape::Vec(shapes) => shapes.iter().find_map(|shape| text_center(shape, text)),
            _ => None,
        }
    }

    fn shape_contains_text(shape: &egui::Shape, expected: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.text() == expected,
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .any(|shape| shape_contains_text(shape, expected)),
            _ => false,
        }
    }

    fn click_text(ctx: &egui::Context, app: &mut FireCraft, text: &str) {
        let shapes = frame(ctx, app, Vec::new());
        let pos = shapes
            .iter()
            .find_map(|clipped| text_center(&clipped.shape, text))
            .unwrap_or_else(|| panic!("could not find {text:?} in the properties panel"));
        frame(ctx, app, vec![Event::PointerMoved(pos)]);
        frame(
            ctx,
            app,
            vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Primary,
                pressed: true,
                modifiers: Modifiers::NONE,
            }],
        );
        frame(
            ctx,
            app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
    }

    fn app_with_object(kind: Shape) -> FireCraft {
        let mut app = FireCraft::new(None);
        app.doc_mut().page_mut().layers[0].objects.push(Obj::new(
            kind,
            Some(Color32::LIGHT_BLUE),
            Some(Color32::BLACK),
        ));
        app.select_single(Some(0));
        app
    }

    fn rectangle() -> Shape {
        Shape::Rect {
            min: Vec2::new(20.0, 30.0),
            max: Vec2::new(140.0, 110.0),
            corner_radius: 12.0,
            filled: true,
        }
    }

    #[test]
    fn document_inspector_paints_brush_settings_and_opens_canvas_size_dialog() {
        let mut app = FireCraft::new(None);
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        for tool in [Tool::Brush, Tool::Pencil, Tool::Eraser] {
            app.tool = tool;
            assert!(!frame(&ctx, &mut app, Vec::new()).is_empty());
        }

        click_text(&ctx, &mut app, "Canvas Size…");
        assert!(app.show_canvas_size_dialog);
    }

    #[test]
    fn selected_shape_variants_paint_their_specific_property_rows() {
        let examples = [
            rectangle(),
            Shape::Ellipse {
                center: Vec2::new(70.0, 60.0),
                radius: Vec2::new(50.0, 30.0),
                filled: true,
            },
            Shape::Line {
                a: Vec2::new(15.0, 20.0),
                b: Vec2::new(120.0, 90.0),
            },
            Shape::Polygon {
                center: Vec2::new(70.0, 60.0),
                radius: 50.0,
                sides: 5,
                star_inner: 0.45,
                angle_rad: 0.0,
            },
            Shape::Path {
                points: vec![Vec2::new(10.0, 10.0), Vec2::new(80.0, 50.0)],
                closed: false,
                handles: vec![],
            },
            Shape::Text {
                at: Vec2::new(20.0, 40.0),
                text: "Inspector sample".to_owned(),
                size: 22.0,
                bold: true,
                italic: false,
                font_family: "Sans-Serif".to_owned(),
            },
            Shape::Slice {
                min: Vec2::new(10.0, 20.0),
                max: Vec2::new(120.0, 90.0),
                url: "https://example.test".to_owned(),
                alt: "Example slice".to_owned(),
                target: "_blank".to_owned(),
                format: "png".to_owned(),
                is_hotspot: false,
                hotspot_shape: crate::doc::HotspotShape::Rectangle,
                behaviors: Vec::new(),
            },
            Shape::Gradient {
                min: Vec2::new(10.0, 10.0),
                max: Vec2::new(120.0, 90.0),
                from: Color32::WHITE,
                to: Color32::BLACK,
                radial: true,
            },
            Shape::Group {
                children: vec![Obj::new(rectangle(), Some(Color32::WHITE), None)],
            },
            Shape::Bitmap {
                at: Vec2::new(10.0, 20.0),
                pixels: vec![255, 0, 0, 255].into(),
                size: Vec2::new(1.0, 1.0),
                pixel_size: Vec2::new(1.0, 1.0),
            },
            Shape::SymbolInstance {
                symbol_id: 0,
                at: Vec2::new(10.0, 20.0),
                scale: Vec2::splat(1.0),
                size: Vec2::splat(64.0),
            },
        ];

        for kind in examples {
            let mut app = app_with_object(kind);
            let ctx = egui::Context::default();
            crate::icons::install_phosphor_font(&ctx);
            let shapes = frame(&ctx, &mut app, Vec::new());
            assert!(
                shapes.len() > 20,
                "selected {:?} painted too little",
                app.selected_object().unwrap().kind
            );
        }
    }

    #[test]
    fn gradient_and_live_filter_controls_update_the_selected_object() {
        let mut app = app_with_object(rectangle());
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        let click_rect = |ctx: &egui::Context, app: &mut FireCraft, id: egui::Id| {
            let _ = frame(ctx, app, Vec::new());
            let rect = ctx
                .data(|d| d.get_temp::<Rect>(id))
                .unwrap_or_else(|| panic!("missing recorded button rect for {id:?}"));
            let pos = rect.center();
            frame(ctx, app, vec![Event::PointerMoved(pos)]);
            frame(
                ctx,
                app,
                vec![Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                }],
            );
            frame(
                ctx,
                app,
                vec![
                    Event::PointerMoved(pos),
                    Event::PointerButton {
                        pos,
                        button: egui::PointerButton::Primary,
                        pressed: false,
                        modifiers: Modifiers::NONE,
                    },
                ],
            );
        };

        // Toggle Gradient fill via CS6 fill-mode bar
        click_rect(
            &ctx,
            &mut app,
            egui::Id::unique(("prop_fill_type_btn_rect", 2u8)),
        );
        assert!(app.selected_object().unwrap().gradient.is_some());

        // Toggle Texture fill via CS6 fill-mode bar
        click_rect(
            &ctx,
            &mut app,
            egui::Id::unique(("prop_fill_type_btn_rect", 3u8)),
        );
        let after_tex = app.selected_object().unwrap();
        assert_eq!(after_tex.fill_texture, crate::doc::FillTexture::Grain);
        assert!(after_tex.fill_texture_amount > 0.0);

        // Toggle Stroke Position Inside and Outside
        click_rect(
            &ctx,
            &mut app,
            egui::Id::unique(("prop_stroke_pos_btn_rect", 0u8)),
        );
        assert_eq!(
            app.selected_object().unwrap().stroke_position,
            crate::doc::StrokePosition::Inside
        );
        click_rect(
            &ctx,
            &mut app,
            egui::Id::unique(("prop_stroke_pos_btn_rect", 2u8)),
        );
        assert_eq!(
            app.selected_object().unwrap().stroke_position,
            crate::doc::StrokePosition::Outside
        );

        click_text(&ctx, &mut app, " + ");
        click_text(&ctx, &mut app, "Blur");
        click_text(&ctx, &mut app, "Gaussian Blur");
        let selected = app.selected_object().unwrap();
        assert!(matches!(
            selected.effects.as_slice(),
            [LiveEffect::GaussianBlur { enabled: true, .. }]
        ));

        click_text(&ctx, &mut app, "Gaussian Blur");
        assert_eq!(
            app.selected_effect_idx,
            Some(0),
            "clicking filter name selects the row without toggling its enabled state"
        );
        let selected = app.selected_object().unwrap();
        assert!(matches!(
            selected.effects.as_slice(),
            [LiveEffect::GaussianBlur { enabled: true, .. }]
        ));

        app.toggle_live_effect(0, false);
        let selected = app.selected_object().unwrap();
        assert!(matches!(
            selected.effects.as_slice(),
            [LiveEffect::GaussianBlur { enabled: false, .. }]
        ));

        click_text(&ctx, &mut app, " − ");
        assert!(app.selected_object().unwrap().effects.is_empty());
    }

    #[test]
    fn live_filter_list_expands_with_available_inspector_height() {
        let mut app = app_with_object(rectangle());
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        let empty_row_clip_bottom = |shapes: &[egui::epaint::ClippedShape]| {
            shapes
                .iter()
                .find_map(|clipped| match &clipped.shape {
                    egui::Shape::Text(text) if text.galley.text() == "No live filters applied" => {
                        Some(clipped.clip_rect.bottom())
                    }
                    _ => None,
                })
                .expect("empty Live Filters row should be visible")
        };
        let short = frame_sized(&ctx, &mut app, Vec::new(), 92.0);
        let short_bottom = empty_row_clip_bottom(&short);
        let default = frame_sized(&ctx, &mut app, Vec::new(), 176.0);
        let default_bottom = empty_row_clip_bottom(&default);
        let tall = frame_sized(&ctx, &mut app, Vec::new(), 340.0);
        let tall_bottom = empty_row_clip_bottom(&tall);

        assert!(
            short_bottom < default_bottom && default_bottom < tall_bottom,
            "filter viewport should grow with its inspector: {short_bottom}, {default_bottom}, {tall_bottom}"
        );
    }

    #[test]
    fn live_filter_context_click_selects_the_row_before_its_menu_opens() {
        let mut app = app_with_object(rectangle());
        app.add_live_effect(LiveEffect::GaussianBlur {
            radius: 2.0,
            enabled: true,
        });
        app.selected_effect_idx = None;
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        let shapes = frame(&ctx, &mut app, Vec::new());
        let pos = shapes
            .iter()
            .find_map(|clipped| text_center(&clipped.shape, "Gaussian Blur"))
            .expect("Live Filter row label is rendered");
        frame(
            &ctx,
            &mut app,
            vec![
                Event::PointerMoved(pos),
                Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Secondary,
                    pressed: true,
                    modifiers: Modifiers::NONE,
                },
            ],
        );
        frame(
            &ctx,
            &mut app,
            vec![Event::PointerButton {
                pos,
                button: egui::PointerButton::Secondary,
                pressed: false,
                modifiers: Modifiers::NONE,
            }],
        );
        let menu = frame(&ctx, &mut app, Vec::new());

        assert_eq!(app.selected_effect_idx, Some(0));
        assert!(
            menu.iter()
                .any(|shape| shape_contains_text(&shape.shape, "Edit Properties…"))
        );
        assert!(
            menu.iter()
                .any(|shape| shape_contains_text(&shape.shape, "Duplicate Filter"))
        );
        assert!(
            menu.iter()
                .any(|shape| shape_contains_text(&shape.shape, "Remove Filter"))
        );
    }

    #[test]
    fn multi_selection_group_button_creates_one_group_and_changes_inspector_mode() {
        let mut app = app_with_object(rectangle());
        app.doc_mut().page_mut().layers[0].objects.push(Obj::new(
            rectangle(),
            Some(Color32::LIGHT_BLUE),
            None,
        ));
        app.selected = Some(1);
        app.selected_set = vec![0, 1];
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        let selected = frame(&ctx, &mut app, Vec::new());
        assert!(!selected.is_empty());
        click_text(&ctx, &mut app, "Group (Ctrl+G)");

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 1);
        assert!(matches!(&objects[0].kind, Shape::Group { children } if children.len() == 2));
        assert_eq!(app.selected_set.len(), 1);
        let after_group = frame(&ctx, &mut app, Vec::new());
        assert!(!after_group.is_empty());
    }

    #[test]
    fn multi_selection_shows_align_and_appearance_controls() {
        let mut app = app_with_object(rectangle());
        app.doc_mut().page_mut().layers[0].objects.push(Obj::new(
            rectangle(),
            Some(Color32::LIGHT_BLUE),
            None,
        ));
        app.selected = Some(1);
        app.selected_set = vec![0, 1];
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        let shapes = frame(&ctx, &mut app, Vec::new());
        // Verify multi-selection header appears
        assert!(
            shapes
                .iter()
                .any(|s| shape_contains_text(&s.shape, "2 Objects Selected"))
        );
        // Verify align buttons appear
        assert!(shapes.iter().any(|s| shape_contains_text(&s.shape, "Left")));
        assert!(
            shapes
                .iter()
                .any(|s| shape_contains_text(&s.shape, "Center H"))
        );
        // Verify appearance controls appear
        assert!(
            shapes
                .iter()
                .any(|s| shape_contains_text(&s.shape, "Selection Appearance:"))
        );
    }

    #[test]
    fn multi_selection_align_left_moves_objects_to_same_x() {
        let mut app = app_with_object(rectangle());
        // Add second object offset 50px to the right so the two differ in x.
        let mut obj2 = Obj::new(rectangle(), Some(Color32::LIGHT_BLUE), None);
        if let Shape::Rect {
            ref mut min,
            ref mut max,
            ..
        } = obj2.kind
        {
            min.x += 50.0;
            max.x += 50.0;
        }
        app.doc_mut().page_mut().layers[0].objects.push(obj2);
        app.selected = Some(1);
        app.selected_set = vec![0, 1];
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        frame(&ctx, &mut app, Vec::new());
        click_text(&ctx, &mut app, "Left");

        // Verify both objects now share the same left edge (the selection minimum x).
        // With align_to_canvas off and two objects, "left" aligns to the selection
        // bounds (min x = 20.0), NOT the canvas edge (0.0). Asserting the exact
        // selection-minimum value pins the reference-frame contract: a regression
        // that aligned to the canvas would move both objects to x=0.0 instead.
        let objects = &app.doc().page().layers[0].objects;
        let mut xs: Vec<f32> = objects
            .iter()
            .filter_map(|o| {
                if let Shape::Rect { min, .. } = o.kind {
                    Some(min.x)
                } else {
                    None
                }
            })
            .collect();
        xs.sort_by(|a, b| a.partial_cmp(b).unwrap());
        assert_eq!(
            xs[0], xs[1],
            "Both objects should align to the same x position"
        );
        assert_eq!(
            xs[0], 20.0,
            "Align-left should use the selection bounds (min x = 20.0), not the canvas edge"
        );
    }

    #[test]
    fn multi_selection_to_single_selection_transition() {
        let mut app = app_with_object(rectangle());
        app.doc_mut().page_mut().layers[0].objects.push(Obj::new(
            rectangle(),
            Some(Color32::LIGHT_BLUE),
            None,
        ));
        app.selected = Some(1);
        app.selected_set = vec![0, 1];
        let ctx = egui::Context::default();
        crate::icons::install_phosphor_font(&ctx);

        // Verify multi-selection mode
        let multi_shapes = frame(&ctx, &mut app, Vec::new());
        assert!(
            multi_shapes
                .iter()
                .any(|s| shape_contains_text(&s.shape, "2 Objects Selected"))
        );

        // Deselect one object (simulate clicking on single object)
        app.selected = Some(0);
        app.selected_set = vec![0];

        // Verify transition to single-object mode
        let single_shapes = frame(&ctx, &mut app, Vec::new());
        assert!(
            !single_shapes
                .iter()
                .any(|s| shape_contains_text(&s.shape, "Objects Selected"))
        );
        // Single-object mode shows the object type label instead. `rectangle()` uses a
        // non-zero corner radius, so `Obj::type_label()` reports "Rounded Rect".
        assert!(
            single_shapes
                .iter()
                .any(|s| shape_contains_text(&s.shape, "Rounded Rect"))
        );
    }

    #[test]
    fn double_clicking_a_color_stop_selects_it_and_opens_its_color_editor() {
        let gradient = GradientFill::with_stops(
            crate::doc::GradientKind::Linear,
            &[
                (0.0, Color32::RED),
                (0.5, Color32::from_rgb(0, 230, 20)),
                (1.0, Color32::BLUE),
            ],
        );
        let mut selected = 0;
        let ctx = egui::Context::default();
        let track = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(228.0, 18.0));
        let pointer = Pos2::new(track.left() + track.width() * 0.5, track.center().y);
        let initial_count = gradient.active_stop_count();

        assert!(handle_color_stop_double_click(
            &ctx,
            &gradient,
            track,
            pointer,
            &mut selected
        ));
        assert_eq!(selected, 1);
        assert_eq!(gradient.active_stop_count(), initial_count);
        assert!(ctx.data(|data| {
            data.get_temp::<bool>(egui::Id::unique("firecraft_force_gradient_stop_color_open"))
                .unwrap_or(false)
        }));

        let mut color = Color32::from_rgb(0, 230, 20);
        let mut picker_open_id = None;
        let mut output = ctx.run_ui(input_sized(Vec::new(), HEIGHT), |ui| {
            picker_open_id = Some(ui.make_persistent_id(("pop_grad_stop_col", "open")));
            cs6_color_button(
                ui,
                "pop_grad_stop_col",
                crate::theme::DARK,
                &mut color,
                None,
            );
        });
        output.textures_delta.clear();
        assert!(
            picker_open_id
                .is_some_and(|id| { ctx.data(|data| data.get_temp::<bool>(id).unwrap_or(false)) }),
            "double-click request must open the actual CS6 color picker"
        );
        assert!(!ctx.data(|data| {
            data.get_temp::<bool>(egui::Id::unique("firecraft_force_gradient_stop_color_open"))
                .unwrap_or(false)
        }));

        let missed_ctx = egui::Context::default();
        let mut missed_selection = 0;
        assert!(!handle_color_stop_double_click(
            &missed_ctx,
            &gradient,
            track,
            Pos2::new(track.left() + track.width() * 0.25, track.center().y),
            &mut missed_selection
        ));
        assert_eq!(missed_selection, 0);
        assert!(!missed_ctx.data(|data| {
            data.get_temp::<bool>(egui::Id::unique("firecraft_force_gradient_stop_color_open"))
                .unwrap_or(false)
        }));
    }

    #[test]
    fn gradient_editor_scroll_viewport_remains_bounded_at_small_sizes() {
        for (width, height) in [(640.0, 360.0), (180.0, 120.0), (80.0, 56.0)] {
            let ctx = egui::Context::default();
            let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(width, height));
            let mut gradient = GradientFill::new(Color32::RED, Color32::BLUE);
            let mut selected = 0;
            let mut output = ctx.run_ui(
                RawInput {
                    screen_rect: Some(screen),
                    ..Default::default()
                },
                |ui| {
                    show_gradient_editor_popover(
                        ui.ctx(),
                        crate::theme::DARK,
                        Pos2::new(width * 0.5, height * 0.5),
                        &mut gradient,
                        &mut selected,
                    );
                },
            );
            output.textures_delta.clear();
            assert!(
                output
                    .shapes
                    .iter()
                    .all(|clipped| clipped.clip_rect == clipped.clip_rect.intersect(screen)),
                "popover paint clips to {width}×{height} viewport"
            );
            assert!(!output.shapes.is_empty());
        }
    }

    #[test]
    fn brush_studio_and_properties_bar_render_and_apply_presets() {
        let mut app = FireCraft::new(None);
        app.set_tool(Tool::Brush);
        app.show_brush_studio = true;
        apply_brush_preset(&mut app, &BRUSH_PRESETS[2]);
        assert_eq!(app.brush_preset_name, "Calligraphy");
        assert!((app.brush_angle_deg - 42.0).abs() < 0.01);
        assert!((app.brush_roundness - 0.25).abs() < 0.01);

        let ctx = egui::Context::default();
        let mut out = ctx.run_ui(
            RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 900.0))),
                ..Default::default()
            },
            |ui| {
                draw_brush_properties_bar(ui, &mut app, crate::theme::DARK);
            },
        );
        out.textures_delta.clear();
        assert!(!out.shapes.is_empty());
        brush_studio_window(&mut app);
    }
}
