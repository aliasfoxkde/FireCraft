//! Color Palette panel body (Selector | Mixers | Blender).

use super::*;
use crate::theme::Palette;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum HarmonyMode {
    All,
    Complementary,
    Analogous,
    Triadic,
    SplitComp,
    Tetradic,
}

impl HarmonyMode {
    const ALL: [HarmonyMode; 6] = [
        HarmonyMode::All,
        HarmonyMode::Complementary,
        HarmonyMode::Analogous,
        HarmonyMode::Triadic,
        HarmonyMode::SplitComp,
        HarmonyMode::Tetradic,
    ];

    fn label(self) -> &'static str {
        match self {
            HarmonyMode::All => "Balanced",
            HarmonyMode::Complementary => "Complementary",
            HarmonyMode::Analogous => "Analogous",
            HarmonyMode::Triadic => "Triadic",
            HarmonyMode::SplitComp => "Split-Comp",
            HarmonyMode::Tetradic => "Tetradic",
        }
    }

    fn offsets(self) -> &'static [(&'static str, f32)] {
        match self {
            HarmonyMode::All => &[
                ("Comp 180°", 180.0),
                ("Analog -30°", -30.0),
                ("Analog +30°", 30.0),
                ("Triad -120°", -120.0),
                ("Triad +120°", 120.0),
            ],
            HarmonyMode::Complementary => &[
                ("Base", 0.0),
                ("Comp 180°", 180.0),
                ("Comp -15°", 165.0),
                ("Comp +15°", 195.0),
            ],
            HarmonyMode::Analogous => &[
                ("Analog -60°", -60.0),
                ("Analog -30°", -30.0),
                ("Base", 0.0),
                ("Analog +30°", 30.0),
                ("Analog +60°", 60.0),
            ],
            HarmonyMode::Triadic => &[
                ("Base", 0.0),
                ("Triad +120°", 120.0),
                ("Triad +240°", 240.0),
            ],
            HarmonyMode::SplitComp => &[
                ("Base", 0.0),
                ("Split +150°", 150.0),
                ("Split +210°", 210.0),
            ],
            HarmonyMode::Tetradic => &[
                ("Base", 0.0),
                ("Tetra +90°", 90.0),
                ("Tetra +180°", 180.0),
                ("Tetra +270°", 270.0),
            ],
        }
    }
}

pub fn color_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
    // No nested ScrollArea: the panel-group body already scrolls as one
    // clean viewport.
    color_panel_inner(ui, app, p);
}

fn target_stroke_id() -> egui::Id {
    egui::Id::unique("palette_edit_stroke_target")
}

fn harmony_mode_id() -> egui::Id {
    egui::Id::unique("palette_harmony_mode")
}

fn active_color(app: &FireCraft, edit_stroke: bool) -> Color32 {
    if edit_stroke { app.stroke } else { app.fill }
}

fn apply_active_color(app: &mut FireCraft, edit_stroke: bool, color: Color32) {
    if edit_stroke {
        app.stroke = color;
        app.set_selected_stroke(Some(color));
    } else {
        app.fill = color;
        app.set_selected_fill(Some(color));
    }
}

fn apply_opposite_color(app: &mut FireCraft, edit_stroke: bool, color: Color32) {
    apply_active_color(app, !edit_stroke, color);
}

/// Draw a compact icon button with crisp framing and no glyph clipping.
fn action_icon_button(ui: &mut Ui, p: Palette, icon: icons::Icon, tip: &str) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(20.0, 18.0), Sense::click());
    let bg = if resp.is_pointer_button_down_on() {
        p.well
    } else if resp.hovered() {
        p.stroke
    } else {
        p.panel_alt
    };
    let border = if resp.hovered() { p.accent } else { p.stroke };
    ui.painter().rect_filled(rect, 2.0, bg);
    ui.painter().rect_stroke(
        rect,
        2.0,
        Stroke::new(1.0, border),
        egui::StrokeKind::Inside,
    );
    let icon_rect = rect.shrink(3.0);
    icons::draw(ui.painter(), icon_rect, icon, p.text, 1.0);
    resp.on_hover_text(tip)
}

/// Draw a subtle underline tab button so nested tab rows do not visually compete.
fn underline_tab(ui: &mut Ui, p: Palette, label: &str, selected: bool) -> egui::Response {
    let text = RichText::new(label)
        .small()
        .color(if selected { p.text } else { p.text_dim });
    let resp = ui.selectable_label(selected, text);
    let rect = resp.rect;
    if selected {
        let bar = Rect::from_min_max(
            pos2(rect.left() + 2.0, rect.bottom() - 2.0),
            pos2(rect.right() - 2.0, rect.bottom()),
        );
        ui.painter().rect_filled(bar, 1.0, p.accent);
    }
    resp
}

/// Draw a compact segmented pill button for the HLS/HSV/CMYK/RGB model switcher.
fn model_chip(ui: &mut Ui, p: Palette, label: &str, selected: bool) -> egui::Response {
    ui.selectable_label(
        selected,
        RichText::new(label)
            .small()
            .color(if selected { p.text } else { p.text_dim }),
    )
}

/// Draw a checkerboard-backed swatch so translucent colors stay legible.
fn paint_target_swatch(
    painter: &egui::Painter,
    rect: Rect,
    color: Color32,
    active: bool,
    hovered: bool,
    p: crate::theme::Palette,
) {
    let radius = 2.0;
    let gutter_bg = if p.is_dark() {
        Color32::from_rgb(24, 24, 28)
    } else {
        Color32::from_gray(244)
    };
    painter.rect_filled(rect, radius, gutter_bg);
    let well = rect.shrink(2.0);
    paint_checker_swatch(painter, well, color);
    if color.a() == 0 {
        painter.line_segment(
            [
                pos2(well.left() + 1.0, well.bottom() - 1.0),
                pos2(well.right() - 1.0, well.top() + 1.0),
            ],
            Stroke::new(1.5, Color32::from_rgb(220, 38, 38)),
        );
    }
    let border = if active {
        Stroke::new(1.5, p.accent)
    } else if hovered {
        Stroke::new(1.0, p.text_dim)
    } else {
        Stroke::new(1.0, p.stroke)
    };
    painter.rect_stroke(rect, radius, border, egui::StrokeKind::Inside);
}

fn paint_checker_swatch(painter: &egui::Painter, rect: Rect, color: Color32) {
    if color.a() < 255 {
        let cell = 4.0;
        let cols = (rect.width() / cell).ceil() as i32;
        let rows = (rect.height() / cell).ceil() as i32;
        for ry in 0..rows {
            for rx in 0..cols {
                let c = if (rx + ry) % 2 == 0 {
                    Color32::from_gray(205)
                } else {
                    Color32::from_gray(145)
                };
                let r = Rect::from_min_max(
                    pos2(
                        rect.left() + rx as f32 * cell,
                        rect.top() + ry as f32 * cell,
                    ),
                    pos2(
                        (rect.left() + (rx + 1) as f32 * cell).min(rect.right()),
                        (rect.top() + (ry + 1) as f32 * cell).min(rect.bottom()),
                    ),
                );
                painter.rect_filled(r, 0.0, c);
            }
        }
    }
    painter.rect_filled(rect, 0.0, color);
}

/// Draw a smooth GPU-interpolated saturation/value gradient field.
fn paint_smooth_sv_field(painter: &egui::Painter, rect: Rect, hue: f32) {
    let cols = 16usize;
    let rows = 12usize;
    let mut mesh = egui::Mesh::default();
    mesh.reserve_vertices((cols + 1) * (rows + 1));
    mesh.reserve_triangles(cols * rows * 2);
    for iy in 0..=rows {
        let v = 1.0 - iy as f32 / rows as f32;
        for ix in 0..=cols {
            let s = ix as f32 / cols as f32;
            let c = colors::hsv_to_rgb(colors::Hsv { h: hue, s, v });
            let pt = pos2(
                rect.left() + rect.width() * ix as f32 / cols as f32,
                rect.top() + rect.height() * iy as f32 / rows as f32,
            );
            mesh.colored_vertex(pt, c);
        }
    }
    let stride = (cols + 1) as u32;
    for iy in 0..rows as u32 {
        for ix in 0..cols as u32 {
            let a = iy * stride + ix;
            let b = a + 1;
            let c = a + stride;
            let d = c + 1;
            mesh.add_triangle(a, b, d);
            mesh.add_triangle(a, d, c);
        }
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Draw a smooth GPU-interpolated vertical hue strip.
fn paint_smooth_hue_bar(painter: &egui::Painter, rect: Rect) {
    let stops = 6usize;
    let mut mesh = egui::Mesh::default();
    mesh.reserve_vertices((stops + 1) * 2);
    mesh.reserve_triangles(stops * 2);
    for i in 0..=stops {
        let t = i as f32 / stops as f32;
        let c = colors::hsv_to_rgb(colors::Hsv {
            h: (t * 360.0).min(359.9),
            s: 1.0,
            v: 1.0,
        });
        let y = rect.top() + rect.height() * t;
        mesh.colored_vertex(pos2(rect.left(), y), c);
        mesh.colored_vertex(pos2(rect.right(), y), c);
    }
    for i in 0..stops as u32 {
        let a = i * 2;
        let b = a + 1;
        let c = a + 2;
        let d = a + 3;
        mesh.add_triangle(a, b, d);
        mesh.add_triangle(a, d, c);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Render a compact channel slider with a live color gradient track and aligned numeric readout.
fn gradient_slider_row(
    ui: &mut Ui,
    p: Palette,
    label: &str,
    value: &mut f32,
    range: std::ops::RangeInclusive<f32>,
    suffix: &str,
    track_stops: impl Fn(f32) -> Color32,
) -> bool {
    let (min, max) = (*range.start(), *range.end());
    let mut changed = false;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        ui.add_sized(
            Vec2::new(12.0, 18.0),
            egui::Label::new(RichText::new(label).small().strong().color(p.text_dim)),
        );
        let val_w = 38.0;
        let track_w = (ui.available_width() - val_w - 6.0).max(48.0);
        let (track_outer, resp) =
            ui.allocate_exact_size(Vec2::new(track_w, 18.0), Sense::click_and_drag());
        let bar = Rect::from_center_size(track_outer.center(), Vec2::new(track_w, 10.0));

        // Smooth multi-stop gradient track mesh
        let segs = 12usize;
        let mut mesh = egui::Mesh::default();
        mesh.reserve_vertices((segs + 1) * 2);
        mesh.reserve_triangles(segs * 2);
        for i in 0..=segs {
            let t = i as f32 / segs as f32;
            let c = track_stops(t);
            let x = bar.left() + bar.width() * t;
            mesh.colored_vertex(pos2(x, bar.top()), c);
            mesh.colored_vertex(pos2(x, bar.bottom()), c);
        }
        for i in 0..segs as u32 {
            let a = i * 2;
            mesh.add_triangle(a, a + 1, a + 3);
            mesh.add_triangle(a, a + 3, a + 2);
        }
        ui.painter().add(egui::Shape::mesh(mesh));
        ui.painter().rect_stroke(
            bar,
            2.0,
            Stroke::new(1.0, p.stroke),
            egui::StrokeKind::Middle,
        );

        let range = (max - min).max(0.001);
        let t = ((*value - min) / range).clamp(0.0, 1.0);
        let tx = bar.left() + t * bar.width();
        let thumb = Rect::from_center_size(pos2(tx, bar.center().y), Vec2::new(6.0, 14.0));
        ui.painter().rect_filled(thumb, 1.5, p.panel);
        ui.painter().rect_stroke(
            thumb,
            1.5,
            Stroke::new(1.2, Color32::WHITE),
            egui::StrokeKind::Inside,
        );
        ui.painter().rect_stroke(
            thumb.expand(0.8),
            2.0,
            Stroke::new(1.0, Color32::BLACK.gamma_multiply(0.7)),
            egui::StrokeKind::Outside,
        );

        if (resp.clicked() || resp.dragged())
            && let Some(pos) = resp.interact_pointer_pos()
        {
            let nt = ((pos.x - bar.left()) / bar.width().max(1.0)).clamp(0.0, 1.0);
            let nv = min + nt * range;
            if (nv - *value).abs() > f32::EPSILON {
                *value = nv;
                changed = true;
            }
        }

        let mut disp = value.round();
        let dv_resp = ui.add_sized(
            Vec2::new(val_w, 18.0),
            egui::DragValue::new(&mut disp)
                .range(min..=max)
                .speed(1.0)
                .suffix(suffix),
        );
        if dv_resp.changed() {
            *value = disp.clamp(min, max);
            changed = true;
        }
    });
    changed
}

fn color_panel_inner(ui: &mut Ui, app: &mut FireCraft, p: Palette) {
    let mut edit_stroke = ui
        .ctx()
        .data(|d| d.get_temp::<bool>(target_stroke_id()).unwrap_or(false));

    // Row 1: Sub-tabs (Selector | Mixers | Blender) + No-Fill / Swap icons
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        for (i, label) in ["Selector", "Mixers", "Blender"].iter().enumerate() {
            if underline_tab(ui, p, label, app.color_subtab == i).clicked() {
                app.color_subtab = i;
            }
        }
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
            if action_icon_button(ui, p, icons::Icon::Swap, "Swap Fill & Stroke Colors (X)")
                .clicked()
            {
                std::mem::swap(&mut app.fill, &mut app.stroke);
            }
            let (tr_r, tr_resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
            let tp = ui.painter();
            tp.rect_filled(tr_r, 0.0, Color32::WHITE);
            tp.line_segment(
                [
                    pos2(tr_r.left() + 2.0, tr_r.bottom() - 2.0),
                    pos2(tr_r.right() - 2.0, tr_r.top() + 2.0),
                ],
                Stroke::new(1.6, Color32::from_rgb(220, 38, 38)),
            );
            tp.rect_stroke(
                tr_r,
                0.0,
                Stroke::new(
                    1.0,
                    if tr_resp.hovered() {
                        p.accent
                    } else {
                        p.stroke
                    },
                ),
                egui::StrokeKind::Middle,
            );
            if tr_resp
                .on_hover_cursor(egui::CursorIcon::PointingHand)
                .on_hover_text(if edit_stroke {
                    "Transparent / No Stroke"
                } else {
                    "Transparent / No Fill"
                })
                .clicked()
            {
                if edit_stroke {
                    app.stroke = Color32::TRANSPARENT;
                    app.set_selected_stroke(None);
                } else {
                    app.fill = Color32::TRANSPARENT;
                    app.set_selected_fill(None);
                }
            }
        });
    });

    // Row 2: Active target Stroke & Fill selectors + aligned hex inputs
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);

        // Stroke target chip
        let (st_ic_r, st_ic_resp) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), Sense::click());
        icons::draw(
            ui.painter(),
            Rect::from_center_size(st_ic_r.center(), Vec2::splat(13.0)),
            icons::Icon::Pencil,
            if edit_stroke { p.accent } else { p.text_dim },
            1.0,
        );
        let (st_sw, st_sw_resp) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
        paint_target_swatch(
            ui.painter(),
            st_sw,
            app.stroke,
            edit_stroke,
            st_sw_resp.hovered(),
            p,
        );
        if (st_ic_resp.clicked() || st_sw_resp.clicked()) && !edit_stroke {
            edit_stroke = true;
        }
        st_sw_resp.on_hover_text("Edit Stroke color");
        let st_hex_id = egui::Id::unique("palette_stroke_hex_buf");
        let mut st_hex = ui
            .ctx()
            .data(|d| d.get_temp::<String>(st_hex_id))
            .unwrap_or_else(|| colors::hex_of(app.stroke));
        let st_resp = ui.add(
            TextEdit::singleline(&mut st_hex)
                .id(st_hex_id)
                .desired_width(64.0)
                .font(FontId::monospace(11.0))
                .text_color(if edit_stroke { p.text } else { p.text_dim }),
        );
        if st_resp.has_focus() {
            if st_resp.changed() {
                edit_stroke = true;
                if let Some(c) = colors::from_hex(&st_hex) {
                    apply_active_color(app, true, c);
                }
            }
            ui.ctx().data_mut(|d| d.insert_temp(st_hex_id, st_hex));
        } else {
            if st_resp.lost_focus()
                && let Some(c) = colors::from_hex(&st_hex)
            {
                edit_stroke = true;
                apply_active_color(app, true, c);
            }
            ui.ctx().data_mut(|d| d.remove::<String>(st_hex_id));
        }

        ui.add_space(6.0);

        // Fill target chip
        let (fl_ic_r, fl_ic_resp) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), Sense::click());
        icons::draw(
            ui.painter(),
            Rect::from_center_size(fl_ic_r.center(), Vec2::splat(13.0)),
            icons::Icon::Fill,
            if !edit_stroke { p.accent } else { p.text_dim },
            1.0,
        );
        let (fl_sw, fl_sw_resp) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
        paint_target_swatch(
            ui.painter(),
            fl_sw,
            app.fill,
            !edit_stroke,
            fl_sw_resp.hovered(),
            p,
        );
        if (fl_ic_resp.clicked() || fl_sw_resp.clicked()) && edit_stroke {
            edit_stroke = false;
        }
        fl_sw_resp.on_hover_text("Edit Fill color");
        let fl_hex_id = egui::Id::unique("palette_fill_hex_buf");
        let mut fl_hex = ui
            .ctx()
            .data(|d| d.get_temp::<String>(fl_hex_id))
            .unwrap_or_else(|| colors::hex_of(app.fill));
        let fl_resp = ui.add(
            TextEdit::singleline(&mut fl_hex)
                .id(fl_hex_id)
                .desired_width(64.0)
                .font(FontId::monospace(11.0))
                .text_color(if !edit_stroke { p.text } else { p.text_dim }),
        );
        if fl_resp.has_focus() {
            if fl_resp.changed() {
                edit_stroke = false;
                if let Some(c) = colors::from_hex(&fl_hex) {
                    apply_active_color(app, false, c);
                }
            }
            ui.ctx().data_mut(|d| d.insert_temp(fl_hex_id, fl_hex));
        } else {
            if fl_resp.lost_focus()
                && let Some(c) = colors::from_hex(&fl_hex)
            {
                edit_stroke = false;
                apply_active_color(app, false, c);
            }
            ui.ctx().data_mut(|d| d.remove::<String>(fl_hex_id));
        }
    });

    ui.ctx()
        .data_mut(|d| d.insert_temp(target_stroke_id(), edit_stroke));

    if app.color_subtab == 1 {
        draw_mixers_tab(ui, app, p, edit_stroke);
        return;
    }

    if app.color_subtab == 2 {
        draw_blender_tab(ui, app, p);
        return;
    }

    // Selector tab: subtle color-model switcher
    let spaces = ["HLS", "HSV", "CMYK", "RGB"];
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
        for (i, name) in spaces.iter().enumerate() {
            if model_chip(ui, p, name, app.color_tab == i).clicked() {
                app.color_tab = i;
            }
        }
    });

    let cur = active_color(app, edit_stroke);
    let mut hsv = colors::rgb_to_hsv(cur);
    let mut field_changed = false;

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 0.0);
        // Smooth GPU-interpolated SV pad
        let field_h = 68.0;
        let field_w = 92.0;
        let (square, sq_resp) =
            ui.allocate_exact_size(Vec2::new(field_w, field_h), Sense::click_and_drag());
        paint_smooth_sv_field(ui.painter(), square, hsv.h);
        ui.painter().rect_stroke(
            square,
            1.0,
            Stroke::new(1.0, p.stroke),
            egui::StrokeKind::Middle,
        );
        let cur_pt = pos2(
            square.left() + hsv.s.clamp(0.0, 1.0) * square.width(),
            square.top() + (1.0 - hsv.v.clamp(0.0, 1.0)) * square.height(),
        );
        ui.painter()
            .circle_stroke(cur_pt, 4.0, Stroke::new(1.5, Color32::WHITE));
        ui.painter().circle_stroke(
            cur_pt,
            5.2,
            Stroke::new(1.0, Color32::BLACK.gamma_multiply(0.85)),
        );

        if (sq_resp.clicked() || sq_resp.dragged())
            && let Some(pos) = sq_resp.interact_pointer_pos()
        {
            hsv.s = ((pos.x - square.left()) / square.width()).clamp(0.0, 1.0);
            hsv.v = (1.0 - (pos.y - square.top()) / square.height()).clamp(0.0, 1.0);
            field_changed = true;
        }

        // Smooth vertical hue strip with crisp pointer markers
        let (bar, bar_resp) =
            ui.allocate_exact_size(Vec2::new(14.0, field_h), Sense::click_and_drag());
        paint_smooth_hue_bar(ui.painter(), bar);
        ui.painter().rect_stroke(
            bar,
            1.0,
            Stroke::new(1.0, p.stroke),
            egui::StrokeKind::Middle,
        );
        let hy = bar.top() + (hsv.h / 360.0).clamp(0.0, 1.0) * bar.height();
        ui.painter().line_segment(
            [pos2(bar.left() - 1.0, hy), pos2(bar.right() + 1.0, hy)],
            Stroke::new(2.0, Color32::WHITE),
        );
        ui.painter().line_segment(
            [pos2(bar.left() - 1.0, hy), pos2(bar.right() + 1.0, hy)],
            Stroke::new(0.8, Color32::BLACK),
        );
        if (bar_resp.clicked() || bar_resp.dragged())
            && let Some(pos) = bar_resp.interact_pointer_pos()
        {
            hsv.h = (((pos.y - bar.top()) / bar.height()).clamp(0.0, 1.0)) * 360.0;
            field_changed = true;
        }

        if field_changed {
            apply_active_color(app, edit_stroke, colors::hsv_to_rgb(hsv));
        }

        let cur = active_color(app, edit_stroke);
        let mut changed = false;
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(0.0, 3.0);
            match app.color_tab {
                0 => {
                    let mut hls = colors::rgb_to_hls(cur);
                    let mut l_pct = hls.l * 100.0;
                    let mut s_pct = hls.s * 100.0;
                    let (base_h, base_l, base_s) = (hls.h, hls.l, hls.s);
                    changed |=
                        gradient_slider_row(ui, p, "H", &mut hls.h, 0.0..=360.0, "°", |t| {
                            colors::hls_to_rgb(colors::Hls {
                                h: t * 360.0,
                                l: base_l.clamp(0.15, 0.85),
                                s: base_s.max(0.4),
                            })
                        });
                    changed |= gradient_slider_row(ui, p, "L", &mut l_pct, 0.0..=100.0, "%", |t| {
                        colors::hls_to_rgb(colors::Hls {
                            h: base_h,
                            l: t,
                            s: base_s,
                        })
                    });
                    changed |= gradient_slider_row(ui, p, "S", &mut s_pct, 0.0..=100.0, "%", |t| {
                        colors::hls_to_rgb(colors::Hls {
                            h: base_h,
                            l: base_l,
                            s: t,
                        })
                    });
                    if changed {
                        hls.l = l_pct / 100.0;
                        hls.s = s_pct / 100.0;
                        apply_active_color(app, edit_stroke, colors::hls_to_rgb(hls));
                    }
                }
                1 => {
                    let mut hsv = colors::rgb_to_hsv(cur);
                    let mut s_pct = hsv.s * 100.0;
                    let mut v_pct = hsv.v * 100.0;
                    let (base_h, base_s, base_v) = (hsv.h, hsv.s, hsv.v);
                    changed |=
                        gradient_slider_row(ui, p, "H", &mut hsv.h, 0.0..=360.0, "°", |t| {
                            colors::hsv_to_rgb(colors::Hsv {
                                h: t * 360.0,
                                s: 1.0,
                                v: 1.0,
                            })
                        });
                    changed |= gradient_slider_row(ui, p, "S", &mut s_pct, 0.0..=100.0, "%", |t| {
                        colors::hsv_to_rgb(colors::Hsv {
                            h: base_h,
                            s: t,
                            v: base_v.max(0.2),
                        })
                    });
                    changed |= gradient_slider_row(ui, p, "V", &mut v_pct, 0.0..=100.0, "%", |t| {
                        colors::hsv_to_rgb(colors::Hsv {
                            h: base_h,
                            s: base_s,
                            v: t,
                        })
                    });
                    if changed {
                        hsv.s = s_pct / 100.0;
                        hsv.v = v_pct / 100.0;
                        apply_active_color(app, edit_stroke, colors::hsv_to_rgb(hsv));
                    }
                }
                2 => {
                    let mut cmyk = colors::rgb_to_cmyk(cur);
                    let mut c_pct = cmyk.c * 100.0;
                    let mut m_pct = cmyk.m * 100.0;
                    let mut y_pct = cmyk.y * 100.0;
                    let mut k_pct = cmyk.k * 100.0;
                    let base = cmyk;
                    changed |= gradient_slider_row(ui, p, "C", &mut c_pct, 0.0..=100.0, "%", |t| {
                        colors::cmyk_to_rgb(colors::Cmyk { c: t, ..base })
                    });
                    changed |= gradient_slider_row(ui, p, "M", &mut m_pct, 0.0..=100.0, "%", |t| {
                        colors::cmyk_to_rgb(colors::Cmyk { m: t, ..base })
                    });
                    changed |= gradient_slider_row(ui, p, "Y", &mut y_pct, 0.0..=100.0, "%", |t| {
                        colors::cmyk_to_rgb(colors::Cmyk { y: t, ..base })
                    });
                    changed |= gradient_slider_row(ui, p, "K", &mut k_pct, 0.0..=100.0, "%", |t| {
                        colors::cmyk_to_rgb(colors::Cmyk { k: t, ..base })
                    });
                    if changed {
                        cmyk.c = c_pct / 100.0;
                        cmyk.m = m_pct / 100.0;
                        cmyk.y = y_pct / 100.0;
                        cmyk.k = k_pct / 100.0;
                        apply_active_color(app, edit_stroke, colors::cmyk_to_rgb(cmyk));
                    }
                }
                _ => {
                    let [rr, gg, bb, _] = cur.to_srgba_unmultiplied();
                    let (mut r, mut g, mut b) = (rr as f32, gg as f32, bb as f32);
                    changed |= gradient_slider_row(ui, p, "R", &mut r, 0.0..=255.0, "", |t| {
                        Color32::from_rgb((t * 255.0) as u8, gg, bb)
                    });
                    changed |= gradient_slider_row(ui, p, "G", &mut g, 0.0..=255.0, "", |t| {
                        Color32::from_rgb(rr, (t * 255.0) as u8, bb)
                    });
                    changed |= gradient_slider_row(ui, p, "B", &mut b, 0.0..=255.0, "", |t| {
                        Color32::from_rgb(rr, gg, (t * 255.0) as u8)
                    });
                    if changed {
                        apply_active_color(
                            app,
                            edit_stroke,
                            Color32::from_rgb(
                                r.round().clamp(0.0, 255.0) as u8,
                                g.round().clamp(0.0, 255.0) as u8,
                                b.round().clamp(0.0, 255.0) as u8,
                            ),
                        );
                    }
                }
            }
        });
    });

    ui.add_space(2.0);

    // Harmonies strip with mode picker + responsive swatches
    let mut mode = ui.ctx().data(|d| {
        d.get_temp::<HarmonyMode>(harmony_mode_id())
            .unwrap_or(HarmonyMode::All)
    });
    let base_hsv = colors::rgb_to_hsv(active_color(app, edit_stroke));
    let harmony_at = |delta_deg: f32| -> Color32 {
        colors::hsv_to_rgb(colors::Hsv {
            h: (base_hsv.h + delta_deg).rem_euclid(360.0),
            s: base_hsv.s.max(0.22),
            v: base_hsv.v.max(0.28),
        })
    };

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        egui::ComboBox::from_id_salt("palette_harmony_combo")
            .selected_text(RichText::new(mode.label()).small())
            .width(84.0)
            .show_ui(ui, |ui| {
                for m in HarmonyMode::ALL {
                    if ui.selectable_label(mode == m, m.label()).clicked() {
                        mode = m;
                    }
                }
            });
        let offsets = mode.offsets();
        let avail = ui.available_width().max(60.0);
        let gap = 3.0;
        let sw_w =
            ((avail - gap * (offsets.len() as f32 - 1.0)) / offsets.len() as f32).clamp(14.0, 22.0);
        for (kind, deg) in offsets {
            let c = harmony_at(*deg);
            let (sw_r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 18.0), Sense::click());
            ui.painter().rect_filled(sw_r, 2.0, c);
            ui.painter().rect_stroke(
                sw_r,
                2.0,
                Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                egui::StrokeKind::Inside,
            );
            if resp.clicked() {
                apply_active_color(app, edit_stroke, c);
            }
            if resp.secondary_clicked() {
                apply_opposite_color(app, edit_stroke, c);
            }
            let primary = if edit_stroke { "Stroke" } else { "Fill" };
            let secondary = if edit_stroke { "Fill" } else { "Stroke" };
            resp.on_hover_text(format!(
                "{kind}  {}\nLeft-click: {primary}  •  Right-click: {secondary}",
                colors::hex_of(c)
            ));
        }
    });
    ui.ctx()
        .data_mut(|d| d.insert_temp(harmony_mode_id(), mode));
}

fn draw_mixers_tab(ui: &mut Ui, app: &mut FireCraft, p: Palette, edit_stroke: bool) {
    let original = active_color(app, edit_stroke);
    let mut col = original;
    let [rr, gg, bb, _] = col.to_srgba_unmultiplied();
    let (mut r, mut g, mut b) = (rr as f32, gg as f32, bb as f32);
    let mut changed = false;

    ui.label(
        RichText::new(if edit_stroke {
            "RGB & HSB — Editing Stroke"
        } else {
            "RGB & HSB — Editing Fill"
        })
        .small()
        .color(p.text_dim),
    );
    changed |= gradient_slider_row(ui, p, "R", &mut r, 0.0..=255.0, "", |t| {
        Color32::from_rgb((t * 255.0) as u8, gg, bb)
    });
    changed |= gradient_slider_row(ui, p, "G", &mut g, 0.0..=255.0, "", |t| {
        Color32::from_rgb(rr, (t * 255.0) as u8, bb)
    });
    changed |= gradient_slider_row(ui, p, "B", &mut b, 0.0..=255.0, "", |t| {
        Color32::from_rgb(rr, gg, (t * 255.0) as u8)
    });
    if changed {
        col = Color32::from_rgb(
            r.round().clamp(0.0, 255.0) as u8,
            g.round().clamp(0.0, 255.0) as u8,
            b.round().clamp(0.0, 255.0) as u8,
        );
    }

    ui.add_space(2.0);
    let mut hsv = colors::rgb_to_hsv(col);
    let (base_h, base_s, base_v) = (hsv.h, hsv.s, hsv.v);
    let (mut s_pct, mut v_pct) = (hsv.s * 100.0, hsv.v * 100.0);
    let mut changed_h = false;
    changed_h |= gradient_slider_row(ui, p, "H", &mut hsv.h, 0.0..=360.0, "°", |t| {
        colors::hsv_to_rgb(colors::Hsv {
            h: t * 360.0,
            s: 1.0,
            v: 1.0,
        })
    });
    changed_h |= gradient_slider_row(ui, p, "S", &mut s_pct, 0.0..=100.0, "%", |t| {
        colors::hsv_to_rgb(colors::Hsv {
            h: base_h,
            s: t,
            v: base_v.max(0.2),
        })
    });
    changed_h |= gradient_slider_row(ui, p, "B", &mut v_pct, 0.0..=100.0, "%", |t| {
        colors::hsv_to_rgb(colors::Hsv {
            h: base_h,
            s: base_s,
            v: t,
        })
    });
    if changed_h {
        hsv.s = (s_pct / 100.0).clamp(0.0, 1.0);
        hsv.v = (v_pct / 100.0).clamp(0.0, 1.0);
        col = colors::hsv_to_rgb(hsv);
    }

    if col != original {
        apply_active_color(app, edit_stroke, col);
    }
}

fn draw_blender_tab(ui: &mut Ui, app: &mut FireCraft, p: Palette) {
    ui.horizontal(|ui| {
        ui.label(
            RichText::new("Stroke → Fill Blend Ramp")
                .small()
                .color(p.text_dim),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            ui.label(
                RichText::new("LMB: Fill • RMB: Stroke")
                    .small()
                    .color(p.text_dim),
            );
        });
    });

    let steps = 12usize;
    let avail = ui.available_width().max(120.0);
    let cell_w = ((avail - (steps as f32 - 1.0) * 2.0) / steps as f32).clamp(8.0, 24.0);
    let [sr, sg, sb, _] = app.stroke.to_srgba_unmultiplied();
    let [fr, fg, fb, _] = app.fill.to_srgba_unmultiplied();

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        for step in 0..steps {
            let t = step as f32 / (steps - 1) as f32;
            let c = Color32::from_rgb(
                (sr as f32 * (1.0 - t) + fr as f32 * t).round() as u8,
                (sg as f32 * (1.0 - t) + fg as f32 * t).round() as u8,
                (sb as f32 * (1.0 - t) + fb as f32 * t).round() as u8,
            );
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
