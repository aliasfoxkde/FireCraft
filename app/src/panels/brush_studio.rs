//! Brush Settings studio window and CS6-grade brush preset system.
//!
//! Restored from the pre-2e7044a3 properties panel brush cluster. Provides the
//! floating "Brush Settings" window opened from `Window -> Brush Settings…` or
//! the Brush tool properties bar, with live tip/stroke previews, a preset
//! gallery, and full stylus pressure controls.

use super::*;

pub struct BrushPresetSpec {
    pub name: &'static str,
    pub desc: &'static str,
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

pub const BRUSH_PRESETS: &[BrushPresetSpec] = &[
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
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
        smoothing: 0.0,
        shape: crate::app::BrushShape::Round,
    },
];

pub fn apply_brush_preset(app: &mut FireCraft, preset: &BrushPresetSpec) {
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
/// Floating `Brush Settings` studio window opened from Brush Properties or `Window -> Brush Settings…`.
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
