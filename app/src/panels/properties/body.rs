//! Properties panel body: the main inspector UI for the selected object.

use super::*;

pub fn properties_body(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    if draw_tool_controls(ui, app, p) {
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

                            if ui
                                .add(
                                    egui::Button::new(RichText::new("⊘").small())
                                        .selected(is_none)
                                        .min_size(Vec2::new(20.0, 18.0)),
                                )
                                .on_hover_text("No Fill")
                                .clicked()
                            {
                                app.set_selected_fill(None);
                                app.set_selected_gradient(None);
                                ui.ctx().data_mut(|d| d.insert_temp(grad_pop_id, false));
                            }
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("■").small())
                                        .selected(is_solid)
                                        .min_size(Vec2::new(20.0, 18.0)),
                                )
                                .on_hover_text("Solid Fill")
                                .clicked()
                            {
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
                            let grad_btn = ui
                                .add(
                                    egui::Button::new(RichText::new("▤").small())
                                        .selected(is_grad)
                                        .min_size(Vec2::new(20.0, 18.0)),
                                )
                                .on_hover_text("Gradient Fill (click again or use swatch to edit)");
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
                            if ui
                                .add(
                                    egui::Button::new(RichText::new("▦").small())
                                        .selected(is_tex)
                                        .min_size(Vec2::new(20.0, 18.0)),
                                )
                                .on_hover_text("Texture / Pattern Fill")
                                .clicked()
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

                        // Row 2: Edge (Hard / Anti-Alias / Feather) + Feather Radius
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            ui.add_sized(
                                [46.0, 18.0],
                                egui::Label::new(RichText::new("Edge:").small().color(p.text_dim)),
                            );
                            let mut cur_edge = obj.fill_edge;
                            let mut cur_feather = obj.fill_feather;
                            let mut edge_changed = false;
                            egui::ComboBox::from_id_salt("prop_fill_edge")
                                .width(82.0)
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

                        // Row 3: Texture dropdown + Amount % + Transparent
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                            ui.add_sized(
                                [46.0, 18.0],
                                egui::Label::new(
                                    RichText::new("Texture:").small().color(p.text_dim),
                                ),
                            );
                            let mut cur_tex = obj.fill_texture;
                            let mut cur_amt = obj.fill_texture_amount;
                            let mut cur_trans = obj.fill_texture_transparent;
                            let mut tex_changed = false;
                            egui::ComboBox::from_id_salt("prop_fill_texture")
                                .width(82.0)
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
                                .on_hover_text("Texture intensity");
                            if amt_resp.drag_started() || amt_resp.gained_focus() {
                                app.push_undo("Edit Fill Texture");
                            }
                            if amt_resp.changed() {
                                tex_changed = true;
                            }
                            if ui
                                .add_enabled(
                                    cur_tex != crate::doc::FillTexture::None,
                                    egui::Checkbox::new(
                                        &mut cur_trans,
                                        RichText::new("Transp.").small(),
                                    ),
                                )
                                .on_hover_text("Transparent texture overlay")
                                .changed()
                            {
                                tex_changed = true;
                            }
                            if tex_changed {
                                app.set_selected_fill_texture(cur_tex, cur_amt, cur_trans);
                            }
                            if cur_tex != crate::doc::FillTexture::None {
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
                            }
                        });

                        // Row 4: Compact Gradient summary bar + Floating Fireworks Gradient Editor trigger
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
                                    Vec2::new(88.0, 16.0),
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
                                    .on_hover_text("Open floating Gradient Editor (color & opacity stops)")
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
                    });

                    ui.separator();
                }

                draw_stroke_shape_column(ui, app, p, &obj, is_bitmap_or_slice);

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
                                            if ui
                                                .selectable_label(
                                                    obj.blend_mode == mode,
                                                    mode.label(),
                                                )
                                                .clicked()
                                            {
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
                                        color: Color32::from_black_alpha(150),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Outer Glow").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 6.0,
                                        color: Color32::from_rgba_unmultiplied(232, 163, 61, 180),
                                        inner: false,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Glow").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 6.0,
                                        color: Color32::from_rgba_unmultiplied(255, 255, 255, 160),
                                        inner: true,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Shadow").clicked() {
                                    app.add_live_effect(LiveEffect::InnerShadow {
                                        distance: 4.0,
                                        blur: 4.0,
                                        color: Color32::from_black_alpha(140),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Solid Shadow").clicked() {
                                    app.add_live_effect(LiveEffect::SolidShadow {
                                        distance: 6.0,
                                        angle_deg: 45.0,
                                        color: Color32::from_black_alpha(200),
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
                                        color: Color32::from_black_alpha(175),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Shadow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::InnerShadow {
                                        distance: 5.0,
                                        blur: 6.0,
                                        color: Color32::from_black_alpha(165),
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Outer Glow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 10.0,
                                        color: Color32::from_rgba_unmultiplied(255, 232, 140, 190),
                                        inner: false,
                                        enabled: true,
                                    });
                                    ui.close();
                                }
                                if ui.button("Inner Glow (PS)").clicked() {
                                    app.add_live_effect(LiveEffect::Glow {
                                        radius: 8.0,
                                        color: Color32::from_rgba_unmultiplied(255, 255, 255, 175),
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
                                                                if edit_live_effect_ui(
                                                                    ui,
                                                                    p,
                                                                    &mut edited,
                                                                    Some(ei),
                                                                ) {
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
                            let window_response = egui::Window::new(format!("{} Properties", cur_eff.label()))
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
                                    changed |= edit_live_effect_ui(ui, p, &mut edited, Some(dlg_ei));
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
                            if let Some(response) = window_response {
                                if ui.ctx().input(|i| i.pointer.primary_pressed()) {
                                    if let Some(click_pos) = ui.ctx().input(|i| i.pointer.latest_pos()) {
                                        if !response.inner_rect.contains(click_pos) {
                                            open = false;
                                        }
                                    }
                                }
                            }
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
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                    // Row 1: 5 Combine Path vector icon buttons + Combine menu
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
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
                                        if resp.hovered() { p.selection } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Inside,
                                );
                                icons::draw_path(ui.painter(), btn_r.shrink(2.0), icon, p.text);
                            }
                            if resp.on_hover_text(tip).clicked() {
                                app.combine_paths_op(op);
                            }
                        }
                        ui.menu_button("Combine", |ui| {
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

                    // Row 2: CS6 Style dropdown ("No Style" + active library styles) + Save/Clear Style
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 0.0);
                        let style_text = obj.style_name.as_deref().unwrap_or("No Style");
                        let presets: Vec<crate::doc::StylePreset> =
                            if app.style_library == crate::doc::StyleLibrary::CurrentDocument {
                                app.doc().styles.clone()
                            } else {
                                crate::doc::StylePreset::library_styles(app.style_library)
                            };
                        egui::ComboBox::from_id_salt("prop_quick_style")
                            .width(126.0)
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

                    // Row 3: Quick Transform & Canvas Align bar
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                        if ui
                            .add(
                                egui::Button::new(RichText::new("⇄").small())
                                    .min_size(Vec2::new(22.0, 18.0)),
                            )
                            .on_hover_text("Flip Horizontal")
                            .clicked()
                        {
                            app.flip_horizontal();
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("⇅").small())
                                    .min_size(Vec2::new(22.0, 18.0)),
                            )
                            .on_hover_text("Flip Vertical")
                            .clicked()
                        {
                            app.flip_vertical();
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("↻").small())
                                    .min_size(Vec2::new(22.0, 18.0)),
                            )
                            .on_hover_text("Rotate 90° CW")
                            .clicked()
                        {
                            app.rotate_90();
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("◫").small())
                                    .min_size(Vec2::new(22.0, 18.0)),
                            )
                            .on_hover_text("Align Horizontal Center to Canvas")
                            .clicked()
                        {
                            app.align_selected_to_canvas("center_x");
                        }
                        if ui
                            .add(
                                egui::Button::new(RichText::new("⊟").small())
                                    .min_size(Vec2::new(22.0, 18.0)),
                            )
                            .on_hover_text("Align Vertical Center to Canvas")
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
            draw_document_inspector(ui, app, p);
        }
    }
}
