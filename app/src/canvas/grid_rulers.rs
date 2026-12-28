use super::*;
use eframe::egui::{RichText, Ui};

/// Returns `(major_step_px, optional_subdivision_step_px, show_1px_pixel_grid)`
/// in canvas pixels for the given grid step and zoom factor.
pub(super) fn grid_steps(step: f32, zoom: f32, subdivisions: u32) -> (f32, Option<f32>, bool) {
    let z = zoom.max(0.01);
    let major = crate::geometry::effective_grid_step(step, z);
    let major_screen = major * z;
    let subdivisions = subdivisions.max(1);
    let sub = if major_screen >= 64.0 && major >= 2.0 && subdivisions > 1 {
        Some(major / subdivisions as f32)
    } else {
        None
    };
    let pixel_grid = z >= 6.0;
    (major, sub, pixel_grid)
}

pub(super) fn draw_grid(
    painter: &Painter,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    step: f32,
    subdivisions: u32,
    stroke: Color32,
) {
    let z = zoom.max(0.01);
    let (major_step, sub_step, show_pixel_grid) = grid_steps(step, z, subdivisions);
    let clip = painter.with_clip_rect(rect);

    let draw_lines = |canvas_step: f32, stroke: Stroke, skip_every: Option<i64>| {
        let screen_step = canvas_step * z;
        if screen_step < 4.0 {
            return;
        }
        let first_x = ((rect.left() - origin.x) / screen_step).floor() as i64;
        let last_x = ((rect.right() - origin.x) / screen_step).ceil() as i64;
        let first_y = ((rect.top() - origin.y) / screen_step).floor() as i64;
        let last_y = ((rect.bottom() - origin.y) / screen_step).ceil() as i64;
        for i in first_x..=last_x {
            if skip_every.is_some_and(|m| i.rem_euclid(m) == 0) {
                continue;
            }
            let x = origin.x + i as f32 * screen_step;
            if x < rect.left() - 0.5 || x > rect.right() + 0.5 {
                continue;
            }
            clip.vline(x, rect.top()..=rect.bottom(), stroke);
        }
        for i in first_y..=last_y {
            if skip_every.is_some_and(|m| i.rem_euclid(m) == 0) {
                continue;
            }
            let y = origin.y + i as f32 * screen_step;
            if y < rect.top() - 0.5 || y > rect.bottom() + 0.5 {
                continue;
            }
            clip.hline(rect.left()..=rect.right(), y, stroke);
        }
    };

    if show_pixel_grid {
        let px_line = Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 126, 138, 28));
        draw_lines(1.0, px_line, None);
    }
    if let Some(sub) = sub_step {
        let sub_line = Stroke::new(1.0, stroke.gamma_multiply(0.18));
        let subdivisions = i64::from(subdivisions.max(1));
        draw_lines(sub, sub_line, Some(subdivisions));
    }
    let major_line = Stroke::new(1.0, stroke.gamma_multiply(0.3));
    draw_lines(major_step, major_line, None);
}

pub(super) fn smart_guide_intersections(lines: &[(Vec2, Vec2)]) -> Vec<Vec2> {
    let mut xs: Vec<f32> = Vec::new();
    let mut ys: Vec<f32> = Vec::new();
    for &(a, b) in lines {
        if (a.x - b.x).abs() < 0.01 {
            if !xs.iter().any(|&x| (x - a.x).abs() < 0.01) {
                xs.push(a.x);
            }
        } else if (a.y - b.y).abs() < 0.01 && !ys.iter().any(|&y| (y - a.y).abs() < 0.01) {
            ys.push(a.y);
        }
    }
    let mut pts = Vec::with_capacity(xs.len() * ys.len());
    for &x in &xs {
        for &y in &ys {
            pts.push(Vec2::new(x, y));
        }
    }
    pts
}

pub(super) fn draw_smart_guides(
    painter: &Painter,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    app: &FireCraft,
) {
    if app.smart_guides_lines.is_empty() {
        return;
    }
    let clip = painter.with_clip_rect(rect);
    let guide_color = Color32::from_rgb(255, 56, 152);
    let guide_stroke = Stroke::new(1.2, guide_color);
    let halo_stroke = Stroke::new(2.4, Color32::from_rgba_unmultiplied(255, 255, 255, 140));
    let page = app.doc().page();
    let center = Vec2::new(page.width * 0.5, page.height * 0.5);

    for &(a, b) in &app.smart_guides_lines {
        let sa = to_screen(origin, zoom, a);
        let sb = to_screen(origin, zoom, b);
        clip.line_segment([sa, sb], guide_stroke);
    }

    let mut crosshairs = smart_guide_intersections(&app.smart_guides_lines);
    // If only one axis snapped to the exact canvas midpoint, still show a
    // subtle crosshair marker at the canvas center along that axis.
    if crosshairs.is_empty() {
        for &(a, b) in &app.smart_guides_lines {
            if (a.x - b.x).abs() < 0.01 && (a.x - center.x).abs() < 0.5 {
                crosshairs.push(center);
                break;
            }
            if (a.y - b.y).abs() < 0.01 && (a.y - center.y).abs() < 0.5 {
                crosshairs.push(center);
                break;
            }
        }
    }

    for pt in crosshairs {
        let c = to_screen(origin, zoom, pt);
        let arm = 9.0;
        let ring = 4.5;
        clip.line_segment([pos2(c.x - arm, c.y), pos2(c.x + arm, c.y)], halo_stroke);
        clip.line_segment([pos2(c.x, c.y - arm), pos2(c.x, c.y + arm)], halo_stroke);
        clip.circle_stroke(c, ring, halo_stroke);
        clip.line_segment([pos2(c.x - arm, c.y), pos2(c.x + arm, c.y)], guide_stroke);
        clip.line_segment([pos2(c.x, c.y - arm), pos2(c.x, c.y + arm)], guide_stroke);
        clip.circle_stroke(c, ring, guide_stroke);
    }
}

/// Ephemeral UI state for interactive ruler guide creation, dragging, hover highlight,
/// and right-click context menus. Stored in `egui::Context` temp data.
#[derive(Clone, Debug, Default)]
pub(super) struct GuideUiState {
    /// Currently dragged guide: `(is_horizontal, index, created_from_ruler, start_pos)`.
    pub dragging: Option<(bool, usize, bool, Pos2)>,
    /// Currently hovered guide: `(is_horizontal, index)`.
    pub hovered: Option<(bool, usize)>,
    /// Open right-click context menu on an existing guide: `(is_horizontal, index, anchor_pos)`.
    pub menu: Option<(bool, usize, Pos2)>,
    /// Open right-click context menu on a ruler strip: `(is_top_ruler, doc_coord, anchor_pos)`.
    pub ruler_menu: Option<(bool, f32, Pos2)>,
    /// Editable numeric coordinate buffer for the open guide context menu.
    pub menu_pos_buf: String,
    /// When true, existing guides cannot be dragged (still visible and snap targets).
    pub locked: bool,
}

/// Clean, full-width flat popup menu row with a fixed-width checkmark gutter,
/// subtle hover fill, and optional danger tint.
fn guide_menu_row(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    label: &str,
    checked: Option<bool>,
    enabled: bool,
    danger: bool,
) -> bool {
    let width = ui.available_width().max(196.0);
    let (row_rect, resp) = ui.allocate_exact_size(
        Vec2::new(width, 22.0),
        if enabled {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    let danger_fg = Color32::from_rgb(245, 118, 118);
    if enabled && resp.hovered() {
        let bg = if danger {
            Color32::from_rgba_unmultiplied(220, 68, 68, 48)
        } else {
            palette.accent.gamma_multiply(0.22)
        };
        ui.painter().rect_filled(row_rect, 3.0, bg);
    }
    let fg = if !enabled {
        palette.text_dim.gamma_multiply(0.5)
    } else if danger {
        danger_fg
    } else {
        palette.text
    };
    if checked == Some(true) {
        ui.painter().text(
            pos2(row_rect.left() + 11.0, row_rect.center().y),
            Align2::CENTER_CENTER,
            "✓",
            FontId::proportional(11.5),
            palette.accent,
        );
    }
    let text_x = if checked.is_some() {
        row_rect.left() + 24.0
    } else {
        row_rect.left() + 10.0
    };
    ui.painter().text(
        pos2(text_x, row_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        fg,
    );
    enabled && resp.clicked()
}

const GUIDE_HIT_PX: f32 = 5.0;

pub(super) fn hit_test_guide(
    content_rect: Rect,
    origin: Vec2,
    zoom: f32,
    guides_h: &[f32],
    guides_v: &[f32],
    pointer: Pos2,
) -> Option<(bool, usize)> {
    if !content_rect.contains(pointer) {
        return None;
    }
    let mut best: Option<(f32, bool, usize)> = None;
    for (idx, &gy) in guides_h.iter().enumerate() {
        let y = origin.y + gy * zoom;
        let dist = (y - pointer.y).abs();
        if dist <= GUIDE_HIT_PX && best.is_none_or(|(bd, ..)| dist < bd) {
            best = Some((dist, true, idx));
        }
    }
    for (idx, &gx) in guides_v.iter().enumerate() {
        let x = origin.x + gx * zoom;
        let dist = (x - pointer.x).abs();
        if dist <= GUIDE_HIT_PX && best.is_none_or(|(bd, ..)| dist < bd) {
            best = Some((dist, false, idx));
        }
    }
    best.map(|(_, is_h, idx)| (is_h, idx))
}

/// Returns `Some(true)` if `pos` is on the horizontal top ruler strip (excluding corner),
/// `Some(false)` if on the vertical left ruler strip (excluding corner), or `None`.
pub(super) fn hit_test_ruler_strip(rect: Rect, ruler: f32, pos: Pos2) -> Option<bool> {
    let h_strip = Rect::from_min_max(
        pos2(rect.left() + ruler, rect.top()),
        pos2(rect.right(), rect.top() + ruler),
    );
    if h_strip.contains(pos) {
        return Some(true);
    }
    let v_strip = Rect::from_min_max(
        pos2(rect.left(), rect.top() + ruler),
        pos2(rect.left() + ruler, rect.bottom()),
    );
    if v_strip.contains(pos) {
        return Some(false);
    }
    None
}

pub(super) fn draw_guides(painter: &Painter, rect: Rect, origin: Vec2, zoom: f32, app: &FireCraft) {
    let state: GuideUiState = painter
        .ctx()
        .data(|d| d.get_temp::<GuideUiState>(egui::Id::unique("firecraft_ruler_guide_state")))
        .unwrap_or_default();
    let base_color = if state.locked {
        app.palette.guide.gamma_multiply(0.75)
    } else {
        app.palette.guide
    };
    let active_color = app.palette.accent;
    let stroke = Stroke::new(1.0, base_color);
    let active_stroke = Stroke::new(1.8, active_color);
    let halo_stroke = Stroke::new(3.2, active_color.gamma_multiply(0.28));
    let clip = painter.with_clip_rect(rect);

    for (idx, &gy) in app.doc().page().guides_h.iter().enumerate() {
        let y = origin.y + gy * zoom;
        if y >= rect.top() && y <= rect.bottom() {
            let is_active = state.hovered == Some((true, idx))
                || state.dragging.is_some_and(|(h, di, ..)| h && di == idx);
            if is_active {
                clip.hline(rect.left()..=rect.right(), y, halo_stroke);
                clip.hline(rect.left()..=rect.right(), y, active_stroke);
            } else {
                clip.hline(rect.left()..=rect.right(), y, stroke);
            }
        }
    }
    for (idx, &gx) in app.doc().page().guides_v.iter().enumerate() {
        let x = origin.x + gx * zoom;
        if x >= rect.left() && x <= rect.right() {
            let is_active = state.hovered == Some((false, idx))
                || state.dragging.is_some_and(|(h, di, ..)| !h && di == idx);
            if is_active {
                clip.vline(x, rect.top()..=rect.bottom(), halo_stroke);
                clip.vline(x, rect.top()..=rect.bottom(), active_stroke);
            } else {
                clip.vline(x, rect.top()..=rect.bottom(), stroke);
            }
        }
    }
}

/// Handles click/drag creation from rulers, hover/move/adjust of existing guides,
/// dragging back onto a ruler to delete, and right-click context menu.
/// Returns `true` when the pointer gesture was consumed by ruler/guide interaction.
#[allow(clippy::too_many_arguments)]
pub(super) fn handle_ruler_and_guide_interactions(
    ui: &mut Ui,
    painter: &Painter,
    rect: Rect,
    content_rect: Rect,
    origin: Vec2,
    zoom: f32,
    ruler_size: f32,
    app: &mut FireCraft,
) -> bool {
    let ctx = ui.ctx().clone();
    let state_id = egui::Id::unique("firecraft_ruler_guide_state");
    let mut state: GuideUiState = ctx
        .data(|d| d.get_temp::<GuideUiState>(state_id))
        .unwrap_or_default();

    let (pressed, down, released, secondary_clicked, shift, pointer_pos) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.primary_released(),
            i.pointer.secondary_clicked(),
            i.modifiers.shift,
            i.pointer
                .interact_pos()
                .or_else(|| i.pointer.latest_pos())
                .unwrap_or(Pos2::ZERO),
        )
    });

    let blocked = app.context_menu_pos.is_some()
        || app.show_welcome
        || app.active_menu.is_some()
        || app.dragging_panel.is_some()
        || app.dragging_group.is_some();

    let mut consumed = false;
    let mut opened_ruler_menu_now = false;
    let mut opened_guide_menu_now = false;

    // 1. Continue an active guide drag (either newly created from a ruler or adjusting an existing guide).
    if let Some((is_h, idx, from_ruler, start_pos)) = state.dragging {
        consumed = true;
        let doc_val = if is_h {
            (pointer_pos.y - origin.y) / zoom.max(0.01)
        } else {
            (pointer_pos.x - origin.x) / zoom.max(0.01)
        };
        let snapped_val = if shift {
            (doc_val / 10.0).round() * 10.0
        } else if app.snap_to_grid && app.grid_size >= 1.0 {
            let g = app.grid_size;
            let nearest = (doc_val / g).round() * g;
            if (nearest - doc_val).abs() <= app.snap_tolerance / zoom.max(0.01) {
                nearest
            } else {
                doc_val.round()
            }
        } else {
            doc_val.round()
        };

        let over_ruler = if is_h {
            pointer_pos.y < content_rect.top()
        } else {
            pointer_pos.x < content_rect.left()
        };

        if down {
            ctx.set_cursor_icon(if is_h {
                egui::CursorIcon::ResizeVertical
            } else {
                egui::CursorIcon::ResizeHorizontal
            });
            let page = app.doc_mut().page_mut();
            let list = if is_h {
                &mut page.guides_h
            } else {
                &mut page.guides_v
            };
            if let Some(slot) = list.get_mut(idx) {
                *slot = snapped_val;
            }
            // Live coordinate tooltip near pointer
            let badge_text = if over_ruler && !from_ruler {
                "Release on ruler to remove guide".to_string()
            } else if is_h {
                format!("Y: {:.0} px", snapped_val)
            } else {
                format!("X: {:.0} px", snapped_val)
            };
            let badge_bg = if over_ruler && !from_ruler {
                Color32::from_rgb(185, 48, 48)
            } else {
                app.palette.panel_alt
            };
            let bp = pos2(pointer_pos.x + 12.0, pointer_pos.y + 12.0);
            let font = FontId::monospace(10.5);
            let galley = painter.layout_no_wrap(badge_text, font, app.palette.text);
            let badge_rect = Rect::from_min_size(bp, galley.size() + Vec2::new(10.0, 6.0));
            painter.rect_filled(badge_rect, 3.0, badge_bg);
            painter.rect_stroke(
                badge_rect,
                3.0,
                Stroke::new(1.0, app.palette.accent),
                egui::StrokeKind::Inside,
            );
            painter.galley(
                badge_rect.min + Vec2::new(5.0, 3.0),
                galley,
                app.palette.text,
            );
        }

        if released {
            let drag_dist = (pointer_pos - start_pos).length();
            if from_ruler && drag_dist < 4.0 && over_ruler {
                // Plain click on the ruler: place a visible guide centered on the canvas.
                let page_w = app.doc().page().width;
                let page_h = app.doc().page().height;
                let center_val = if is_h {
                    (page_h * 0.5).round()
                } else {
                    (page_w * 0.5).round()
                };
                let page = app.doc_mut().page_mut();
                let list = if is_h {
                    &mut page.guides_h
                } else {
                    &mut page.guides_v
                };
                if let Some(slot) = list.get_mut(idx) {
                    *slot = center_val;
                }
                app.status = if is_h {
                    format!(
                        "Added horizontal guide at Y = {center_val:.0} px (drag to move, right-click to remove)"
                    )
                } else {
                    format!(
                        "Added vertical guide at X = {center_val:.0} px (drag to move, right-click to remove)"
                    )
                };
            } else if over_ruler {
                // Dragged back onto the ruler: remove the guide cleanly (CS6 convention).
                let page = app.doc_mut().page_mut();
                let list = if is_h {
                    &mut page.guides_h
                } else {
                    &mut page.guides_v
                };
                if idx < list.len() {
                    list.remove(idx);
                }
                app.status = "Guide removed".to_string();
            } else {
                app.status = if is_h {
                    format!("Guide set to Y = {snapped_val:.0} px")
                } else {
                    format!("Guide set to X = {snapped_val:.0} px")
                };
            }
            state.dragging = None;
        }
    } else if !blocked {
        // 2. Hit-test rulers first for creating a new guide by clicking or dragging.
        let ruler_hit = if app.show_rulers {
            hit_test_ruler_strip(rect, ruler_size, pointer_pos)
        } else {
            None
        };
        let guide_hit = if app.show_guides && app.drag.is_none() && ruler_hit.is_none() {
            let page = app.doc().page();
            hit_test_guide(
                content_rect,
                origin,
                zoom,
                &page.guides_h,
                &page.guides_v,
                pointer_pos,
            )
        } else {
            None
        };

        state.hovered = guide_hit;

        if let Some(is_top_ruler) = ruler_hit {
            if secondary_clicked {
                // Right-clicking the top horizontal ruler places a VERTICAL guide at that exact X tick;
                // right-clicking the left vertical ruler places a HORIZONTAL guide at that exact Y tick.
                let doc_coord = if is_top_ruler {
                    ((pointer_pos.x - origin.x) / zoom.max(0.01)).round()
                } else {
                    ((pointer_pos.y - origin.y) / zoom.max(0.01)).round()
                };
                state.ruler_menu = Some((is_top_ruler, doc_coord, pointer_pos));
                state.menu = None;
                opened_ruler_menu_now = true;
                consumed = true;
            }
        } else if let Some((is_h, idx)) = guide_hit {
            if secondary_clicked {
                let cur_val = {
                    let page = app.doc().page();
                    if is_h {
                        page.guides_h.get(idx).copied().unwrap_or(0.0)
                    } else {
                        page.guides_v.get(idx).copied().unwrap_or(0.0)
                    }
                };
                state.menu = Some((is_h, idx, pointer_pos));
                state.ruler_menu = None;
                state.menu_pos_buf = format!("{cur_val:.0}");
                opened_guide_menu_now = true;
                consumed = true;
            } else if pressed && !state.locked {
                app.push_undo("Move Guide");
                state.dragging = Some((is_h, idx, false, pointer_pos));
                state.menu = None;
                state.ruler_menu = None;
                consumed = true;
            } else if !state.locked {
                ctx.set_cursor_icon(if is_h {
                    egui::CursorIcon::ResizeVertical
                } else {
                    egui::CursorIcon::ResizeHorizontal
                });
            }
        }
    }

    // 3. Right-click context menu on a ruler strip to add guides intentionally (no accidental left-click guides).
    if let Some((is_top_ruler, doc_coord, anchor)) = state.ruler_menu {
        let mut close_menu = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let p = app.palette;
        let has_guides =
            !app.doc().page().guides_h.is_empty() || !app.doc().page().guides_v.is_empty();
        let screen = ctx.content_rect();
        let safe_anchor = pos2(
            anchor
                .x
                .min((screen.right() - 232.0).max(screen.left() + 4.0)),
            anchor
                .y
                .min((screen.bottom() - 270.0).max(screen.top() + 4.0)),
        );
        let area_resp = egui::Area::new(egui::Id::unique("firecraft_ruler_context_menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(safe_anchor)
            .show(&ctx, |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(4.0)
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: Color32::from_black_alpha(135),
                    })
                    .inner_margin(egui::Margin::symmetric(6, 7))
                    .show(ui, |ui| {
                        ui.set_min_width(214.0);
                        ui.set_max_width(226.0);
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(if is_top_ruler {
                                    format!("TOP RULER  ·  X: {doc_coord:.0} px")
                                } else {
                                    format!("LEFT RULER  ·  Y: {doc_coord:.0} px")
                                })
                                .small()
                                .strong()
                                .color(p.accent),
                            );
                        });
                        ui.add_space(2.0);
                        ui.separator();

                        if is_top_ruler {
                            if guide_menu_row(
                                ui,
                                p,
                                &format!("Add Vertical Guide at {doc_coord:.0} px"),
                                None,
                                true,
                                false,
                            ) {
                                app.push_undo("Add Vertical Guide");
                                app.show_guides = true;
                                app.doc_mut().page_mut().guides_v.push(doc_coord);
                                app.status =
                                    format!("Added vertical guide at X = {doc_coord:.0} px");
                                close_menu = true;
                            }
                            if guide_menu_row(
                                ui,
                                p,
                                "Add Horizontal Guide (Center)",
                                None,
                                true,
                                false,
                            ) {
                                app.push_undo("Add Horizontal Guide");
                                app.show_guides = true;
                                let cy = (app.doc().page().height * 0.5).round();
                                app.doc_mut().page_mut().guides_h.push(cy);
                                app.status = format!("Added horizontal guide at Y = {cy:.0} px");
                                close_menu = true;
                            }
                        } else {
                            if guide_menu_row(
                                ui,
                                p,
                                &format!("Add Horizontal Guide at {doc_coord:.0} px"),
                                None,
                                true,
                                false,
                            ) {
                                app.push_undo("Add Horizontal Guide");
                                app.show_guides = true;
                                app.doc_mut().page_mut().guides_h.push(doc_coord);
                                app.status =
                                    format!("Added horizontal guide at Y = {doc_coord:.0} px");
                                close_menu = true;
                            }
                            if guide_menu_row(
                                ui,
                                p,
                                "Add Vertical Guide (Center)",
                                None,
                                true,
                                false,
                            ) {
                                app.push_undo("Add Vertical Guide");
                                app.show_guides = true;
                                let cx = (app.doc().page().width * 0.5).round();
                                app.doc_mut().page_mut().guides_v.push(cx);
                                app.status = format!("Added vertical guide at X = {cx:.0} px");
                                close_menu = true;
                            }
                        }

                        ui.separator();
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.label(RichText::new("Units:").small().color(p.text_dim));
                            for unit in crate::app::RulerUnit::ALL {
                                let selected = app.ruler_unit == unit;
                                if ui.selectable_label(selected, unit.short_code()).clicked() {
                                    app.ruler_unit = unit;
                                    app.status = format!("Ruler units: {}", unit.label());
                                    close_menu = true;
                                }
                            }
                        });
                        ui.separator();

                        if guide_menu_row(ui, p, "Show Guides", Some(app.show_guides), true, false)
                        {
                            app.show_guides = !app.show_guides;
                            close_menu = true;
                        }
                        if guide_menu_row(ui, p, "Lock Guides", Some(state.locked), true, false) {
                            state.locked = !state.locked;
                            app.status = if state.locked {
                                "Guides locked".to_string()
                            } else {
                                "Guides unlocked".to_string()
                            };
                            close_menu = true;
                        }
                        if guide_menu_row(
                            ui,
                            p,
                            "Snap to Guides",
                            Some(app.snap_to_guides),
                            true,
                            false,
                        ) {
                            app.snap_to_guides = !app.snap_to_guides;
                            app.status = if app.snap_to_guides {
                                "Snap to Guides enabled".to_string()
                            } else {
                                "Snap to Guides disabled".to_string()
                            };
                            close_menu = true;
                        }
                        ui.separator();
                        if guide_menu_row(ui, p, "Clear All Guides", None, has_guides, true) {
                            app.push_undo("Clear All Guides");
                            let page = app.doc_mut().page_mut();
                            page.guides_h.clear();
                            page.guides_v.clear();
                            app.status = "Cleared all guides".to_string();
                            close_menu = true;
                        }
                    });
            });
        if !opened_ruler_menu_now
            && (pressed || secondary_clicked)
            && !area_resp.response.rect.contains(pointer_pos)
        {
            close_menu = true;
        }
        if close_menu {
            state.ruler_menu = None;
        }
    }

    // 4. Right-click context menu on an existing guide (clean flat menu layout).
    if let Some((is_h, idx, anchor)) = state.menu {
        let mut close_menu = ctx.input(|i| i.key_pressed(egui::Key::Escape));
        let p = app.palette;
        let has_other_guides =
            app.doc().page().guides_h.len() + app.doc().page().guides_v.len() > 0;
        let screen = ctx.content_rect();
        let safe_anchor = pos2(
            anchor
                .x
                .min((screen.right() - 224.0).max(screen.left() + 4.0)),
            anchor
                .y
                .min((screen.bottom() - 250.0).max(screen.top() + 4.0)),
        );
        let area_resp = egui::Area::new(egui::Id::unique("firecraft_guide_context_menu"))
            .order(egui::Order::Foreground)
            .fixed_pos(safe_anchor)
            .show(&ctx, |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(4.0)
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: Color32::from_black_alpha(135),
                    })
                    .inner_margin(egui::Margin::symmetric(6, 7))
                    .show(ui, |ui| {
                        ui.set_min_width(208.0);
                        ui.set_max_width(220.0);
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(if is_h {
                                    "HORIZONTAL GUIDE"
                                } else {
                                    "VERTICAL GUIDE"
                                })
                                .small()
                                .strong()
                                .color(p.accent),
                            );
                        });
                        ui.add_space(2.0);
                        ui.horizontal(|ui| {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(if is_h { "Y" } else { "X" })
                                    .small()
                                    .strong()
                                    .color(p.text_dim),
                            );
                            let te = ui.add(
                                egui::TextEdit::singleline(&mut state.menu_pos_buf)
                                    .desired_width(74.0)
                                    .font(egui::TextStyle::Small),
                            );
                            ui.label(RichText::new("px").small().color(p.text_dim));
                            let enter =
                                te.lost_focus() && ui.input(|i| i.key_pressed(egui::Key::Enter));
                            if (ui.small_button("Apply").clicked() || enter)
                                && let Ok(v) = state.menu_pos_buf.trim().parse::<f32>()
                                && v.is_finite()
                            {
                                app.push_undo("Adjust Guide");
                                let page = app.doc_mut().page_mut();
                                let list = if is_h {
                                    &mut page.guides_h
                                } else {
                                    &mut page.guides_v
                                };
                                if let Some(slot) = list.get_mut(idx) {
                                    *slot = v;
                                }
                                app.status = if is_h {
                                    format!("Moved horizontal guide to Y = {v:.0} px")
                                } else {
                                    format!("Moved vertical guide to X = {v:.0} px")
                                };
                                close_menu = true;
                            }
                        });
                        ui.add_space(2.0);
                        ui.separator();

                        if guide_menu_row(ui, p, "Center on Canvas", None, true, false) {
                            app.push_undo("Center Guide");
                            let page_w = app.doc().page().width;
                            let page_h = app.doc().page().height;
                            let val = if is_h {
                                (page_h * 0.5).round()
                            } else {
                                (page_w * 0.5).round()
                            };
                            let page = app.doc_mut().page_mut();
                            let list = if is_h {
                                &mut page.guides_h
                            } else {
                                &mut page.guides_v
                            };
                            if let Some(slot) = list.get_mut(idx) {
                                *slot = val;
                            }
                            app.status = if is_h {
                                format!("Centered horizontal guide at Y = {val:.0} px")
                            } else {
                                format!("Centered vertical guide at X = {val:.0} px")
                            };
                            close_menu = true;
                        }
                        if guide_menu_row(ui, p, "Duplicate (+20 px)", None, true, false) {
                            app.push_undo("Duplicate Guide");
                            let page = app.doc_mut().page_mut();
                            let list = if is_h {
                                &mut page.guides_h
                            } else {
                                &mut page.guides_v
                            };
                            if let Some(&val) = list.get(idx) {
                                let next = val + 20.0;
                                list.push(next);
                                app.status = format!("Duplicated guide at {next:.0} px");
                            }
                            close_menu = true;
                        }
                        ui.separator();
                        if guide_menu_row(ui, p, "Lock Guides", Some(state.locked), true, false) {
                            state.locked = !state.locked;
                            app.status = if state.locked {
                                "Guides locked".to_string()
                            } else {
                                "Guides unlocked".to_string()
                            };
                            close_menu = true;
                        }
                        if guide_menu_row(
                            ui,
                            p,
                            "Snap to Guides",
                            Some(app.snap_to_guides),
                            true,
                            false,
                        ) {
                            app.snap_to_guides = !app.snap_to_guides;
                            app.status = if app.snap_to_guides {
                                "Snap to Guides enabled".to_string()
                            } else {
                                "Snap to Guides disabled".to_string()
                            };
                            close_menu = true;
                        }
                        ui.separator();
                        if guide_menu_row(ui, p, "Remove Guide", None, true, true) {
                            app.push_undo("Remove Guide");
                            let page = app.doc_mut().page_mut();
                            let list = if is_h {
                                &mut page.guides_h
                            } else {
                                &mut page.guides_v
                            };
                            if idx < list.len() {
                                list.remove(idx);
                            }
                            app.status = "Guide removed".to_string();
                            close_menu = true;
                        }
                        if guide_menu_row(ui, p, "Clear All Guides", None, has_other_guides, true) {
                            app.push_undo("Clear All Guides");
                            let page = app.doc_mut().page_mut();
                            page.guides_h.clear();
                            page.guides_v.clear();
                            app.status = "Cleared all guides".to_string();
                            close_menu = true;
                        }
                    });
            });
        if !opened_guide_menu_now
            && (pressed || secondary_clicked)
            && !area_resp.response.rect.contains(pointer_pos)
        {
            close_menu = true;
        }
        if close_menu {
            state.menu = None;
        }
    }

    ctx.data_mut(|d| d.insert_temp(state_id, state));
    consumed
}

/// Compact ruler thickness (14 px) in Mobile/Tablet modes or narrow viewports;
/// classic 22 px CS6 ruler on desktop.
pub(super) fn ruler_thickness(app: &FireCraft, viewport_w: f32) -> f32 {
    if matches!(app.workspace_preset, "Mobile Mode" | "Tablet Mode") || viewport_w < 900.0 {
        14.0
    } else {
        22.0
    }
}

#[allow(clippy::too_many_arguments)]
pub(super) fn draw_rulers(
    painter: &Painter,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    palette: crate::theme::Palette,
    unit: crate::app::RulerUnit,
    dpi: f32,
    ruler: f32,
) {
    let strip_h = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.right(), rect.top() + ruler),
    );
    let strip_v = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.left() + ruler, rect.bottom()),
    );
    painter.rect_filled(strip_h, 0.0, palette.panel);
    painter.rect_filled(strip_v, 0.0, palette.panel);

    let px_per_unit = unit.px_per_unit(dpi);
    let candidates: &[f32] = match unit {
        crate::app::RulerUnit::Pixels => &[10.0, 25.0, 50.0, 100.0, 250.0, 500.0, 1000.0],
        crate::app::RulerUnit::Inches => &[0.25, 0.5, 1.0, 2.0, 5.0, 10.0, 25.0],
        crate::app::RulerUnit::Centimeters => &[0.5, 1.0, 2.0, 5.0, 10.0, 25.0, 50.0],
        crate::app::RulerUnit::Millimeters => &[5.0, 10.0, 25.0, 50.0, 100.0, 250.0, 500.0],
    };
    let unit_step = candidates
        .iter()
        .copied()
        .find(|&c| c * px_per_unit * zoom >= 42.0)
        .unwrap_or(*candidates.last().unwrap_or(&100.0));
    let step_px = unit_step * px_per_unit;
    let subs = unit.subdivisions();
    let major_line = Stroke::new(0.8, palette.text_dim);
    let minor_line = Stroke::new(0.5, palette.text_dim.gamma_multiply(0.55));

    let fmt_val = |v: f32| -> String {
        if (v - v.round()).abs() < 0.01 {
            format!("{:.0}", v.round())
        } else {
            format!("{v:.2}")
                .trim_end_matches('0')
                .trim_end_matches('.')
                .to_string()
        }
    };

    let h_painter = painter.with_clip_rect(strip_h);
    let start_x = ((rect.left() - origin.x) / (step_px * zoom)).floor() as i64;
    let end_x = ((rect.right() - origin.x) / (step_px * zoom)).ceil() as i64;
    for i in start_x..=end_x {
        let x = origin.x + i as f32 * step_px * zoom;
        if x >= strip_h.left() + ruler && x <= strip_h.right() {
            h_painter.vline(x, strip_h.top()..=strip_h.bottom(), major_line);
            let label = fmt_val(i as f32 * unit_step);
            // Skip tick labels that would clip against the right edge of the ruler strip.
            if x + 2.0 + (label.len() as f32 * 5.2) <= strip_h.right() - 2.0 {
                h_painter.text(
                    pos2(x + 2.0, strip_h.top() + 1.0),
                    Align2::LEFT_TOP,
                    label,
                    FontId::proportional(if ruler < 18.0 { 7.0 } else { 8.5 }),
                    palette.text_dim,
                );
            }
        }
        // Fractional sub-ticks
        if step_px * zoom >= 24.0 {
            for s in 1..subs {
                let sx = origin.x + (i as f32 + s as f32 / subs as f32) * step_px * zoom;
                if sx < strip_h.left() + ruler || sx > strip_h.right() {
                    continue;
                }
                let tick_h = if s * 2 == subs {
                    if ruler < 18.0 { 5.5 } else { 9.0 }
                } else if subs == 8 && s % 2 == 0 {
                    if ruler < 18.0 { 4.0 } else { 6.5 }
                } else if ruler < 18.0 {
                    2.5
                } else {
                    4.0
                };
                h_painter.vline(
                    sx,
                    (strip_h.bottom() - tick_h)..=strip_h.bottom(),
                    minor_line,
                );
            }
        }
    }

    let v_painter = painter.with_clip_rect(strip_v);
    let start_y = ((rect.top() - origin.y) / (step_px * zoom)).floor() as i64;
    let end_y = ((rect.bottom() - origin.y) / (step_px * zoom)).ceil() as i64;
    for i in start_y..=end_y {
        let y = origin.y + i as f32 * step_px * zoom;
        if y >= strip_v.top() + ruler && y <= strip_v.bottom() {
            v_painter.hline(strip_v.left()..=strip_v.right(), y, major_line);
            if y + 10.0 <= strip_v.bottom() - 2.0 {
                v_painter.text(
                    pos2(strip_v.left() + 1.5, y + 1.0),
                    Align2::LEFT_TOP,
                    fmt_val(i as f32 * unit_step),
                    FontId::proportional(if ruler < 18.0 { 6.5 } else { 8.0 }),
                    palette.text_dim,
                );
            }
        }
        if step_px * zoom >= 24.0 {
            for s in 1..subs {
                let sy = origin.y + (i as f32 + s as f32 / subs as f32) * step_px * zoom;
                if sy < strip_v.top() + ruler || sy > strip_v.bottom() {
                    continue;
                }
                let tick_w = if s * 2 == subs {
                    if ruler < 18.0 { 5.5 } else { 9.0 }
                } else if subs == 8 && s % 2 == 0 {
                    if ruler < 18.0 { 4.0 } else { 6.5 }
                } else if ruler < 18.0 {
                    2.5
                } else {
                    4.0
                };
                painter.hline((strip_v.right() - tick_w)..=strip_v.right(), sy, minor_line);
            }
        }
    }

    // Top-left corner unit badge
    let corner = Rect::from_min_size(rect.min, Vec2::splat(ruler));
    painter.rect_filled(corner, 0.0, palette.panel_alt);
    painter.rect_stroke(
        corner,
        0.0,
        Stroke::new(1.0, palette.stroke),
        egui::StrokeKind::Inside,
    );
    painter.text(
        corner.center(),
        Align2::CENTER_CENTER,
        unit.short_code(),
        FontId::proportional(if ruler < 18.0 { 7.0 } else { 8.5 }),
        palette.accent,
    );
}
