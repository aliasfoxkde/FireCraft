//! Gradient editor popover and color stop controls for the Properties panel.

use super::*;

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
pub fn show_gradient_editor_popover(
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

        // Toggle Gradient fill via CS6 fill-mode bar (▤)
        click_text(&ctx, &mut app, "▤");
        assert!(app.selected_object().unwrap().gradient.is_some());

        // Toggle Texture fill via CS6 fill-mode bar (▦)
        click_text(&ctx, &mut app, "▦");
        let after_tex = app.selected_object().unwrap();
        assert_eq!(after_tex.fill_texture, crate::doc::FillTexture::Grain);
        assert!(after_tex.fill_texture_amount > 0.0);

        // Toggle Stroke Position Inside (▣) and Outside (▢)
        click_text(&ctx, &mut app, "▣");
        assert_eq!(
            app.selected_object().unwrap().stroke_position,
            crate::doc::StrokePosition::Inside
        );
        click_text(&ctx, &mut app, "▢");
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
}
