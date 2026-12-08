//! The canvas viewport: page rendering, checkerboard transparency, live effects,
//! web slices & hotspots, 8-handle transform boxes, subselection nodes, rulers, grid and guides.

use crate::app::{CanvasViewMode, DragKind, FireCraft, Tool};
use crate::constants;
use crate::doc::{GradientFill, LiveEffect, Obj, Shape};
use crate::geometry::{point_in_polygon, triangulate_simple_polygon};
use crate::icons;
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, TextureHandle, Vec2, pos2,
};

/// Shorten `text` with an ellipsis so it fits `max_w` at `font`. Used for slice URL tabs,
/// which otherwise paint a 400 px bar across the artwork.
fn elide_to_width(painter: &egui::Painter, text: &str, font: &FontId, max_w: f32) -> String {
    let width = |s: &str| {
        painter
            .layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    if width(text) <= max_w {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate = format!("{}…", chars.iter().collect::<String>());
        if width(&candidate) <= max_w {
            return candidate;
        }
    }
    "…".to_string()
}

pub fn show(ui: &mut egui::Ui, app: &mut FireCraft) {
    let rect = ui.available_rect_before_wrap();
    let canvas_resp = ui.allocate_rect(rect, Sense::click_and_drag());
    if std::mem::take(&mut app.focus_canvas) {
        canvas_resp.request_focus();
    }
    let painter = ui.painter().clone();
    painter.rect_filled(rect, 0.0, app.palette.canvas_pad);

    app.canvas_size = rect.size();
    if std::mem::take(&mut app.pending_fit) {
        app.apply_fit_from_canvas();
    }

    let content_rect = if app.show_rulers {
        Rect::from_min_max(
            pos2(
                (rect.left() + 22.0).min(rect.right()),
                (rect.top() + 22.0).min(rect.bottom()),
            ),
            rect.max,
        )
    } else {
        rect
    };
    let mut badges: Vec<(Rect, String)> = Vec::new();

    match app.view_mode {
        CanvasViewMode::TwoUp => {
            let half_w = content_rect.width() * 0.5;
            let left_rect = Rect::from_min_size(
                content_rect.min,
                Vec2::new(half_w - 1.0, content_rect.height()),
            );
            let right_rect = Rect::from_min_size(
                pos2(content_rect.min.x + half_w + 1.0, content_rect.min.y),
                Vec2::new(half_w - 1.0, content_rect.height()),
            );
            let right_badge = format!(
                "Preview ({} · ~{} KB)",
                app.doc().optimize.format,
                app.estimated_export_kb()
            );
            render_viewport(&painter, left_rect, app, false, "");
            render_viewport(&painter, right_rect, app, true, "");
            badges.push((left_rect, "Original (PNG32)".to_string()));
            badges.push((right_rect, right_badge));
            painter.vline(
                content_rect.min.x + half_w,
                content_rect.top()..=content_rect.bottom(),
                Stroke::new(2.0, app.palette.stroke),
            );
        }
        CanvasViewMode::FourUp => {
            let half_w = content_rect.width() * 0.5;
            let half_h = content_rect.height() * 0.5;
            let q1 = Rect::from_min_size(content_rect.min, Vec2::new(half_w - 1.0, half_h - 1.0));
            let q2 = Rect::from_min_size(
                pos2(content_rect.min.x + half_w + 1.0, content_rect.min.y),
                Vec2::new(half_w - 1.0, half_h - 1.0),
            );
            let q3 = Rect::from_min_size(
                pos2(content_rect.min.x, content_rect.min.y + half_h + 1.0),
                Vec2::new(half_w - 1.0, half_h - 1.0),
            );
            let q4 = Rect::from_min_size(
                pos2(
                    content_rect.min.x + half_w + 1.0,
                    content_rect.min.y + half_h + 1.0,
                ),
                Vec2::new(half_w - 1.0, half_h - 1.0),
            );
            let kb = app.estimated_export_kb();
            render_viewport(&painter, q1, app, false, "");
            render_viewport(&painter, q2, app, true, "");
            render_viewport(&painter, q3, app, true, "");
            render_viewport(&painter, q4, app, true, "");
            badges.push((q1, "Original".to_string()));
            badges.push((q2, format!("{} ({kb} KB)", app.doc_mut().optimize.format)));
            badges.push((q3, format!("GIF Web216 ({} KB)", (kb / 2).max(2))));
            badges.push((q4, format!("JPEG 60% ({} KB)", (kb / 3).max(1))));
            painter.vline(
                content_rect.min.x + half_w,
                content_rect.top()..=content_rect.bottom(),
                Stroke::new(1.5, app.palette.stroke),
            );
            painter.hline(
                content_rect.left()..=content_rect.right(),
                content_rect.min.y + half_h,
                Stroke::new(1.5, app.palette.stroke),
            );
        }
        CanvasViewMode::Original | CanvasViewMode::Preview => {
            let is_preview = app.view_mode == CanvasViewMode::Preview;
            render_viewport(&painter, content_rect, app, is_preview, "");
            if is_preview {
                badges.push((
                    content_rect,
                    format!(
                        "Preview: {} · ~{} KB",
                        app.doc().optimize.format,
                        app.estimated_export_kb()
                    ),
                ));
            }
        }
    }

    let zoom = app.doc().zoom;
    let page = app.doc().page();
    let page_size = Vec2::new(page.width * zoom, page.height * zoom);
    let viewport_offset = app.doc().pan;
    let origin: Vec2 = (rect.center() - page_size / 2.0 + viewport_offset).to_vec2();

    if app.show_grid && app.view_mode == CanvasViewMode::Original {
        let grid_clip = if app.infinite_canvas {
            content_rect
        } else {
            let page_rect = Rect::from_min_size(origin.to_pos2(), page_size);
            content_rect.intersect(page_rect)
        };
        if grid_clip.width() > 0.0 && grid_clip.height() > 0.0 {
            draw_grid(
                &painter,
                grid_clip,
                origin,
                zoom,
                app.grid_size,
                app.palette.stroke,
            );
        }
    }
    if app.show_guides && app.view_mode == CanvasViewMode::Original {
        draw_guides(&painter, content_rect, origin, zoom, app);
    }
    for (vp_rect, badge_label) in &badges {
        paint_viewport_badge(&painter, *vp_rect, badge_label);
    }
    if app.show_rulers {
        draw_rulers(
            &painter,
            rect,
            origin,
            zoom,
            app.palette,
            app.ruler_unit,
            app.doc().dpi as f32,
        );
        let corner = Rect::from_min_size(rect.min, Vec2::splat(16.0));
        if ui
            .interact(
                corner,
                ui.make_persistent_id("ruler_unit_corner"),
                Sense::click(),
            )
            .on_hover_text("Click to cycle Ruler Units (px / in / cm / mm)")
            .clicked()
        {
            let all = crate::app::RulerUnit::ALL;
            let cur = all.iter().position(|&u| u == app.ruler_unit).unwrap_or(0);
            app.ruler_unit = all[(cur + 1) % all.len()];
            app.status = format!("Ruler units: {}", app.ruler_unit.label());
        }
    }

    let pointer = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.is_decidedly_dragging(),
            i.pointer.primary_released(),
            i.pointer.secondary_clicked(),
            i.pointer.button_down(egui::PointerButton::Middle),
            i.pointer.delta(),
            i.pointer
                .interact_pos()
                .or_else(|| i.pointer.latest_pos())
                .unwrap_or(Pos2::ZERO),
            i.modifiers.alt,
            i.modifiers.ctrl,
            i.modifiers.shift,
            i.key_down(egui::Key::Space),
            i.smooth_scroll_delta(),
            i.zoom_delta(),
        )
    });
    let (
        pressed,
        down,
        dragged,
        released,
        secondary_clicked,
        middle_down,
        pointer_delta,
        pointer_pos,
        alt,
        ctrl,
        shift,
        space_down,
        scroll_vec,
        egui_zoom_delta,
    ) = pointer;

    if !alt {
        app.alt_hand_pan = false;
    }

    // A native child viewport may deliver a press inside this canvas before egui marks the
    // canvas response hovered. The event is already scoped to this viewport, so its local bounds
    // are sufficient to begin the gesture; app.drag then keeps routing the active drag.
    // A press that originated on a floating window or any chrome over the canvas must not
    // select or move canvas objects underneath while the pointer travels over it.
    let press_origin = ui.input(|i| i.pointer.press_origin());
    // A press that originated on a floating window, dialog, or popup must not select or move
    // canvas objects underneath while the pointer travels over it.
    let mut floating_rects: Vec<egui::Rect> = app.floating_window_rects.clone();
    floating_rects.extend(app.floating_group_rects());
    let canvas_layer = canvas_resp.layer_id;
    let pointer_above_canvas = ui
        .ctx()
        .layer_id_at(pointer_pos)
        .is_some_and(|id| id != canvas_layer);
    let press_above_canvas = press_origin
        .and_then(|o| ui.ctx().layer_id_at(o))
        .is_some_and(|id| id != canvas_layer);
    let egui_dragging_widget = ui.ctx().dragged_id().is_some_and(|id| id != canvas_resp.id)
        && app.drag.is_none()
        && app.pen_drag_anchor.is_none();
    let press_origin_over_canvas = press_origin
        .map(|o| {
            rect.contains(o) && !floating_rects.iter().any(|r| r.contains(o)) && !press_above_canvas
        })
        .unwrap_or(false);
    let gesture_allowed = !pressed || press_origin_over_canvas;
    let canvas_pointer_active =
        canvas_resp.hovered() || app.drag.is_some() || (pressed && press_origin_over_canvas);
    let pen_handle_drag_active = app.tool == Tool::Path && app.pen_drag_anchor.is_some();
    let over_floating_window = (floating_rects.iter().any(|r| r.contains(pointer_pos))
        || pointer_above_canvas)
        && app.drag.is_none()
        && !pen_handle_drag_active;
    let over_canvas = (gesture_allowed
        && ((canvas_pointer_active && rect.contains(pointer_pos)) || pen_handle_drag_active))
        && !over_floating_window
        && !egui_dragging_widget
        && app.context_menu_pos.is_none()
        && !app.show_welcome
        && app.dragging_panel.is_none()
        && app.dragging_group.is_none()
        && app.active_menu.is_none();
    if over_canvas {
        let pointer_pane_rect = match app.view_mode {
            CanvasViewMode::TwoUp => {
                let half_w = rect.width() * 0.5;
                if pointer_pos.x >= rect.min.x + half_w {
                    Rect::from_min_size(
                        pos2(rect.min.x + half_w + 1.0, rect.min.y),
                        Vec2::new(half_w - 1.0, rect.height()),
                    )
                } else {
                    Rect::from_min_size(rect.min, Vec2::new(half_w - 1.0, rect.height()))
                }
            }
            CanvasViewMode::FourUp => {
                let half_w = rect.width() * 0.5;
                let half_h = rect.height() * 0.5;
                let right = pointer_pos.x >= rect.min.x + half_w;
                let bottom = pointer_pos.y >= rect.min.y + half_h;
                match (right, bottom) {
                    (false, false) => {
                        Rect::from_min_size(rect.min, Vec2::new(half_w - 1.0, half_h - 1.0))
                    }
                    (true, false) => Rect::from_min_size(
                        pos2(rect.min.x + half_w + 1.0, rect.min.y),
                        Vec2::new(half_w - 1.0, half_h - 1.0),
                    ),
                    (false, true) => Rect::from_min_size(
                        pos2(rect.min.x, rect.min.y + half_h + 1.0),
                        Vec2::new(half_w - 1.0, half_h - 1.0),
                    ),
                    (true, true) => Rect::from_min_size(
                        pos2(rect.min.x + half_w + 1.0, rect.min.y + half_h + 1.0),
                        Vec2::new(half_w - 1.0, half_h - 1.0),
                    ),
                }
            }
            CanvasViewMode::Original | CanvasViewMode::Preview => rect,
        };
        let pointer_origin: Vec2 =
            (pointer_pane_rect.center() - page_size / 2.0 + viewport_offset).to_vec2();
        let doc_pos: Vec2 = (pointer_pos - pointer_origin.to_pos2()) / zoom;
        app.cursor_doc_pos = Some(doc_pos);

        let hand_mode_active =
            app.tool == Tool::Hand || middle_down || space_down || app.alt_hand_pan;
        if hand_mode_active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        } else if app.tool == Tool::Path {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        }

        // Direct 2D Hand panning via Middle-Mouse drag, Space+drag, Hand Tool drag, or Alt+Scroll Hand mode
        if (middle_down
            || (space_down && down)
            || (app.tool == Tool::Hand && down)
            || app.alt_hand_pan)
            && pointer_delta.length_sq() > 0.01
        {
            app.doc_mut().pan += pointer_delta;
            ui.ctx().request_repaint();
        } else {
            if pressed {
                app.context_menu_pos = None;
                if app.inline_text_edit_obj.is_some() {
                    app.inline_text_edit_obj = None;
                } else if app.tool == Tool::Path {
                    // Pen anchors are placed on press. Dragging from the anchor pulls a
                    // symmetric Bézier handle; a double-click commits the open contour.
                    if canvas_resp.double_clicked() {
                        app.finish_pen_path(false);
                    } else {
                        let previous_count = app.pen_nodes.len();
                        app.pen_add_node(doc_pos);
                        app.pen_drag_anchor = if app.pen_nodes.len() > previous_count {
                            Some(app.pen_nodes.len() - 1)
                        } else {
                            None
                        };
                    }
                } else {
                    app.on_pointer_down(doc_pos, pointer_pos.to_vec2(), alt, ctrl, shift);
                }
            }
            if canvas_resp.double_clicked()
                && let Some((li, oi)) = hit_test(app, doc_pos)
                && matches!(
                    app.doc().page().layers[li].objects[oi].kind,
                    Shape::Text { .. }
                )
            {
                app.selected_layer = li;
                app.select_single(Some(oi));
                app.inline_text_edit_obj = Some(oi);
            }
            if secondary_clicked || canvas_resp.secondary_clicked() {
                if app.tool == Tool::Path && !app.pen_nodes.is_empty() {
                    app.finish_pen_path(false);
                } else {
                    // CS6 context-menu pick: if right-click hits an unselected object, select it first
                    if let Some((li, oi)) = hit_test(app, doc_pos)
                        && (app.selected_layer != li || !app.is_selected(oi))
                    {
                        app.selected_layer = li;
                        app.select_single(Some(oi));
                    }
                    app.context_menu_pos = Some(pointer_pos);
                }
            }
            if app.drag.is_some()
                && ui.input(|i| !i.focused || i.key_pressed(egui::Key::Escape))
            {
                app.cancel_active_gesture();
            }
            if down && dragged {
                if app.tool == Tool::Path {
                    app.pen_update_active_handle(doc_pos);
                } else {
                    app.on_pointer_drag(doc_pos, shift);
                }
            }
            if released {
                if app.tool == Tool::Path {
                    app.pen_end_active_handle_drag();
                } else {
                    app.on_pointer_up(doc_pos, shift);
                }
            }
        }

        // Mouse wheel handling:
        // - Ctrl + Scroll: Zoom in and out anchored at mouse cursor
        // - Alt + Scroll: Activate Hand pan mode (move around freely while Alt is held)
        // - Shift + Scroll: Scroll horizontally (left/right) when zoomed in enough to work
        // - Normal Scroll: Scroll vertically (up/down) when zoomed in enough to move around
        let wheel_delta = if scroll_vec.y.abs() >= scroll_vec.x.abs() {
            scroll_vec.y
        } else {
            scroll_vec.x
        };
        let has_egui_zoom = (egui_zoom_delta - 1.0).abs() > 0.001;
        if has_egui_zoom || scroll_vec.length_sq() > 0.05 {
            if ctrl || has_egui_zoom {
                let before = doc_pos;
                let factor = if has_egui_zoom {
                    egui_zoom_delta
                } else if wheel_delta > 0.0 {
                    1.12
                } else {
                    1.0 / 1.12
                };
                app.doc_mut().zoom =
                    (app.doc().zoom * factor).clamp(constants::ZOOM_MIN, constants::ZOOM_MAX);
                let new_page_size = Vec2::new(
                    app.doc().page().width * app.doc().zoom,
                    app.doc().page().height * app.doc().zoom,
                );
                if !app.infinite_canvas
                    && new_page_size.x <= rect.width() - 48.0
                    && new_page_size.y <= rect.height() - 48.0
                {
                    // Gently ease pan toward center when zoomed out smaller than viewport.
                    // God view keeps the user's chosen position instead of snapping back.
                    app.doc_mut().pan *= 0.45;
                    if app.doc().pan.length() < 2.0 {
                        app.doc_mut().pan = Vec2::ZERO;
                    }
                } else {
                    let new_origin = pointer_pos - before * app.doc().zoom;
                    app.doc_mut().pan =
                        new_origin.to_vec2() - (rect.center() - new_page_size / 2.0).to_vec2();
                }
                app.status = format!("Zoom: {:.0}% (Ctrl+Scroll)", app.doc().zoom * 100.0);
            } else if alt {
                app.alt_hand_pan = true;
                ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
                app.doc_mut().pan += Vec2::new(scroll_vec.x, scroll_vec.y) * 1.25;
                app.status =
                    "Hand Pan active (move mouse while holding Alt, or middle-drag to pan)"
                        .to_string();
            } else if shift {
                let cur_page_w = app.doc().page().width * app.doc().zoom;
                let can_scroll_h = cur_page_w > rect.width() - 64.0
                    || app.doc().pan.x.abs() > 1.0
                    || app.infinite_canvas;
                if can_scroll_h {
                    let max_pan_x = if app.infinite_canvas {
                        100_000.0
                    } else {
                        ((cur_page_w - rect.width() * 0.55) * 0.5 + 140.0).max(60.0)
                    };
                    app.doc_mut().pan.x =
                        (app.doc().pan.x + wheel_delta * 1.4).clamp(-max_pan_x, max_pan_x);
                    app.status = format!(
                        "Horizontal scroll: X {:+.0} px (Shift+Scroll)",
                        -app.doc().pan.x
                    );
                } else {
                    app.doc_mut().pan.x = 0.0;
                    app.status =
                        "Canvas fits horizontally — Ctrl+Scroll to zoom in before horizontal scrolling"
                            .to_string();
                }
            } else {
                let cur_page_w = app.doc().page().width * app.doc().zoom;
                let cur_page_h = app.doc().page().height * app.doc().zoom;
                let can_scroll_v = cur_page_h > rect.height() - 64.0
                    || app.doc().pan.y.abs() > 1.0
                    || app.infinite_canvas;
                let can_scroll_h = cur_page_w > rect.width() - 64.0
                    || app.doc().pan.x.abs() > 1.0
                    || app.infinite_canvas;
                if can_scroll_v {
                    let max_pan_y = if app.infinite_canvas {
                        100_000.0
                    } else {
                        ((cur_page_h - rect.height() * 0.55) * 0.5 + 140.0).max(60.0)
                    };
                    app.doc_mut().pan.y =
                        (app.doc().pan.y + scroll_vec.y * 1.4).clamp(-max_pan_y, max_pan_y);
                } else {
                    app.doc_mut().pan.y = 0.0;
                }
                if can_scroll_h && scroll_vec.x.abs() > 0.1 {
                    let max_pan_x = if app.infinite_canvas {
                        100_000.0
                    } else {
                        ((cur_page_w - rect.width() * 0.55) * 0.5 + 140.0).max(60.0)
                    };
                    app.doc_mut().pan.x =
                        (app.doc().pan.x + scroll_vec.x * 1.4).clamp(-max_pan_x, max_pan_x);
                }
                if !can_scroll_v && !can_scroll_h {
                    app.status =
                        "Canvas fits in window — use Ctrl+Scroll to zoom in/out, or Alt+Scroll for Hand pan"
                            .to_string();
                }
            }
            ui.ctx().request_repaint();
        }
    } else {
        app.cursor_doc_pos = None;
    }

    if let Some(drag) = &app.drag {
        match drag.kind {
            DragKind::Marquee => {
                let a = (origin + drag.start * zoom).to_pos2();
                let b = (origin + drag.current * zoom).to_pos2();
                let sel = Rect::from_min_max(a.min(b), a.max(b));
                if app.tool == Tool::OvalMarquee {
                    painter.add(egui::Shape::ellipse_filled(
                        sel.center(),
                        sel.size() * 0.5,
                        app.palette.selection.gamma_multiply(0.15),
                    ));
                    painter.add(egui::Shape::ellipse_stroke(
                        sel.center(),
                        sel.size() * 0.5,
                        Stroke::new(1.0, app.palette.selection),
                    ));
                } else {
                    painter.rect_filled(sel, 0.0, app.palette.selection.gamma_multiply(0.15));
                    painter.rect_stroke(
                        sel,
                        0.0,
                        Stroke::new(1.0, app.palette.selection),
                        egui::StrokeKind::Middle,
                    );
                }
            }
            DragKind::Lasso if drag.path.len() > 1 => {
                let pts: Vec<Pos2> = drag
                    .path
                    .iter()
                    .map(|p| to_screen(origin, zoom, *p))
                    .collect();
                if pts.len() >= 3 {
                    painter.add(egui::Shape::convex_polygon(
                        pts.clone(),
                        app.palette.selection.gamma_multiply(0.14),
                        Stroke::NONE,
                    ));
                }
                painter.add(egui::Shape::closed_line(
                    pts,
                    Stroke::new(1.2, app.palette.selection),
                ));
            }
            DragKind::Create => {
                let a = (origin + drag.start * zoom).to_pos2();
                let b = (origin + drag.current * zoom).to_pos2();
                let sel = Rect::from_min_max(a.min(b), a.max(b));
                match app.tool {
                    Tool::Rectangle | Tool::RoundedRect | Tool::Gradient => {
                        let cr = if app.tool == Tool::RoundedRect {
                            12.0 * zoom
                        } else {
                            0.0
                        };
                        painter.rect_stroke(
                            sel,
                            cr,
                            Stroke::new(1.2, app.palette.selection),
                            egui::StrokeKind::Middle,
                        );
                    }
                    Tool::Ellipse => {
                        painter.add(egui::Shape::ellipse_stroke(
                            sel.center(),
                            sel.size() * 0.5,
                            Stroke::new(1.2, app.palette.selection),
                        ));
                    }
                    Tool::Line => {
                        painter.line_segment([a, b], Stroke::new(1.5, app.palette.selection));
                    }
                    Tool::Polygon | Tool::Star => {
                        let center = (drag.start + drag.current) * 0.5;
                        let radius = ((drag.current - drag.start).length() * 0.5).max(2.0);
                        let inner = if app.tool == Tool::Star {
                            app.star_ratio
                        } else {
                            1.0
                        };
                        let pts: Vec<Pos2> =
                            Obj::polygon_vertices(center, radius, app.polygon_sides, inner, 0.0)
                                .into_iter()
                                .map(|p| to_screen(origin, zoom, p))
                                .collect();
                        painter.add(egui::Shape::closed_line(
                            pts,
                            Stroke::new(1.2, app.palette.selection),
                        ));
                    }
                    Tool::Slice | Tool::Hotspot => {
                        let (col, border) = if app.tool == Tool::Slice {
                            (app.palette.slice_overlay, Color32::from_rgb(0, 230, 120))
                        } else {
                            (app.palette.hotspot_overlay, Color32::from_rgb(0, 195, 255))
                        };
                        painter.rect_filled(sel, 0.0, col);
                        painter.rect_stroke(
                            sel,
                            0.0,
                            Stroke::new(1.2, border),
                            egui::StrokeKind::Middle,
                        );
                    }
                    _ => {}
                }
            }
            DragKind::Paint if drag.path.len() > 1 => {
                let pts: Vec<Pos2> = drag
                    .path
                    .iter()
                    .map(|p| to_screen(origin, zoom, *p))
                    .collect();
                if app.tool == Tool::Eraser {
                    let preview_color = Color32::from_rgba_unmultiplied(245, 245, 245, 110);
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new((app.brush_size * zoom).max(1.0), preview_color),
                    ));
                    if let Some(cur) = drag.path.last() {
                        let c = to_screen(origin, zoom, *cur);
                        let r = (app.brush_size * 0.5 * zoom).max(2.0);
                        match app.eraser_shape {
                            crate::app::BrushShape::Round => {
                                painter.circle_stroke(
                                    c,
                                    r,
                                    Stroke::new(1.0, Color32::from_rgb(240, 240, 240)),
                                );
                            }
                            crate::app::BrushShape::Square => {
                                painter.rect_stroke(
                                    Rect::from_center_size(c, Vec2::splat(r * 2.0)),
                                    0.0,
                                    Stroke::new(1.0, Color32::from_rgb(240, 240, 240)),
                                    egui::StrokeKind::Middle,
                                );
                            }
                        }
                    }
                } else {
                    let preview_color = if app.tool == Tool::Brush {
                        app.fill.gamma_multiply(app.brush_opacity.clamp(0.05, 1.0))
                    } else {
                        app.fill
                    };
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new((app.brush_size * zoom).max(1.0), preview_color),
                    ));
                }
            }
            DragKind::KnifeCut => {
                let a = to_screen(origin, zoom, drag.start);
                let b = to_screen(origin, zoom, drag.current);
                painter.line_segment([a, b], Stroke::new(1.5, Color32::from_rgb(255, 90, 90)));
                painter.circle_filled(a, 3.0, Color32::from_rgb(255, 90, 90));
                painter.circle_filled(b, 3.0, Color32::from_rgb(255, 90, 90));
            }
            _ => {}
        }
    }

    // In-progress Pen contour: placed anchors, rubber-band segment to the pointer, and a
    // highlighted first anchor that closes the path when clicked.
    if app.tool == Tool::Path && !app.pen_nodes.is_empty() {
        let preview_points = pen_preview_points(
            &app.pen_nodes,
            &app.pen_handles,
            app.cursor_doc_pos,
            0.5 / zoom.max(0.01),
        );
        if preview_points.len() > 1 {
            let pts: Vec<Pos2> = preview_points
                .iter()
                .map(|p| to_screen(origin, zoom, *p))
                .collect();
            painter.add(egui::Shape::line(pts, Stroke::new(1.2, app.palette.accent)));
        }
        for (i, point) in app.pen_nodes.iter().enumerate() {
            let sp = to_screen(origin, zoom, *point);
            let r = Rect::from_center_size(sp, Vec2::splat(if i == 0 { 7.0 } else { 5.0 }));
            painter.rect_filled(r, 1.0, app.palette.accent);
            painter.rect_stroke(
                r,
                1.0,
                Stroke::new(1.0, Color32::WHITE),
                egui::StrokeKind::Middle,
            );
        }
        if let Some(index) = app.pen_drag_anchor
            && let (Some(anchor), Some(handle)) =
                (app.pen_nodes.get(index), app.pen_handles.get(index))
            && handle.outgoing.length_sq() > f32::EPSILON
        {
            let anchor_screen = to_screen(origin, zoom, *anchor);
            let control_screen = to_screen(origin, zoom, *anchor + handle.outgoing);
            painter.line_segment(
                [anchor_screen, control_screen],
                Stroke::new(1.0, app.palette.selection),
            );
            let handle_rect = Rect::from_center_size(control_screen, Vec2::splat(6.0));
            painter.rect_filled(handle_rect, 0.0, app.palette.panel);
            painter.rect_stroke(
                handle_rect,
                0.0,
                Stroke::new(1.0, app.palette.selection),
                egui::StrokeKind::Middle,
            );
        }
    }

    inline_text_editor(ui, app, origin, zoom);
    canvas_context_menu(ui, app);
}

fn pen_preview_points(
    nodes: &[Vec2],
    handles: &[crate::doc::PathHandles],
    cursor: Option<Vec2>,
    tolerance: f32,
) -> Vec<Vec2> {
    let Some(cursor) = cursor else {
        return crate::geometry::flatten_path(nodes, handles, false, tolerance);
    };

    let mut preview_nodes = nodes.to_vec();
    preview_nodes.push(cursor);
    let mut preview_handles: Vec<_> = handles.iter().take(nodes.len()).copied().collect();
    preview_handles.resize(preview_nodes.len(), crate::doc::PathHandles::default());
    crate::geometry::flatten_path(&preview_nodes, &preview_handles, false, tolerance)
}

fn inline_text_editor(ui: &mut egui::Ui, app: &mut FireCraft, origin: Vec2, zoom: f32) {
    let Some(obj_idx) = app.inline_text_edit_obj else {
        return;
    };
    let layer = app.selected_layer;
    let Some((at, mut text, size, fill)) = app
        .doc()
        .page()
        .layers
        .get(layer)
        .and_then(|l| l.objects.get(obj_idx))
        .and_then(|o| match &o.kind {
            Shape::Text { at, text, size, .. } => {
                Some((*at, text.clone(), *size, o.fill.unwrap_or(app.fill)))
            }
            _ => None,
        })
    else {
        app.inline_text_edit_obj = None;
        return;
    };

    let text_h = (size * zoom).clamp(11.0, 72.0);
    let line_count = text.split('\n').count().max(1);
    let screen_pos = to_screen(origin, zoom, at);
    let area_pos = pos2(screen_pos.x, screen_pos.y - text_h * line_count as f32);
    let mut finish = ui.input(|i| {
        i.key_pressed(egui::Key::Escape) || (i.modifiers.ctrl && i.key_pressed(egui::Key::Enter))
    });
    let area_resp = egui::Area::new(ui.make_persistent_id(("inline_text_edit", obj_idx)))
        .fixed_pos(area_pos)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(Color32::TRANSPARENT)
                .stroke(Stroke::new(1.0, app.palette.accent.gamma_multiply(0.8)))
                .inner_margin(egui::Margin::same(0))
                .show(ui, |ui| {
                    let te = egui::TextEdit::multiline(&mut text)
                        .font(FontId::proportional(text_h))
                        .text_color(fill)
                        .hint_text("Type text…")
                        .frame(egui::Frame::NONE)
                        .desired_width(260.0)
                        .desired_rows(1);
                    let resp = ui.add(te);
                    if !resp.has_focus() {
                        resp.request_focus();
                    }
                    resp
                })
                .inner
        });

    if let Some(obj) = app
        .doc_mut()
        .page_mut()
        .layers
        .get_mut(layer)
        .and_then(|l| l.objects.get_mut(obj_idx))
    {
        if let Shape::Text { text: t, .. } = &mut obj.kind {
            *t = text.clone();
        }
        if !text.trim().is_empty() {
            obj.name = text.clone();
        }
    }

    let clicked_outside = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !area_resp.response.rect.expand(6.0).contains(p))
    });
    if clicked_outside {
        finish = true;
    }

    if finish {
        if text.trim().is_empty()
            && let Some(l) = app.doc_mut().page_mut().layers.get_mut(layer)
            && obj_idx < l.objects.len()
        {
            l.objects.remove(obj_idx);
            app.clear_selection();
        }
        app.doc_mut().page_mut().sync_state();
        app.inline_text_edit_obj = None;
        app.set_tool(Tool::Select);
    }
}

fn ctx_menu_row(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
) -> bool {
    let width = ui.available_width().max(252.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
    if enabled && resp.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, p.selection.gamma_multiply(0.32));
        ui.painter().rect_stroke(
            rect,
            0.0,
            Stroke::new(1.0, p.selection),
            egui::StrokeKind::Inside,
        );
    }
    let fg = if enabled {
        p.text
    } else {
        p.text_dim.gamma_multiply(0.55)
    };
    ui.painter().text(
        pos2(rect.left() + 12.0, rect.center().y),
        Align2::LEFT_CENTER,
        label,
        FontId::proportional(11.5),
        fg,
    );
    if !shortcut.is_empty() {
        ui.painter().text(
            pos2(rect.right() - 10.0, rect.center().y),
            Align2::RIGHT_CENTER,
            shortcut,
            FontId::proportional(10.5),
            if enabled { p.text_dim } else { fg },
        );
    }
    enabled && resp.clicked()
}

fn canvas_context_menu(ui: &mut egui::Ui, app: &mut FireCraft) {
    let Some(menu_pos) = app.context_menu_pos else {
        return;
    };
    if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        app.context_menu_pos = None;
        return;
    }
    let sel_obj = app.selected_object();
    let has_sel = sel_obj.is_some();
    let multi_sel = app.selected_set.len() >= 2;
    let is_group = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Group { .. }));
    let is_text = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Text { .. }));
    let is_bitmap = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
    let is_slice = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Slice { .. }));
    let is_path = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Path { .. }));
    let is_locked = sel_obj.as_ref().is_some_and(|o| o.locked);

    let p = app.palette;
    let screen = ui.ctx().content_rect();
    let est_h = if has_sel { 520.0 } else { 440.0 };
    let clamped_pos = pos2(
        menu_pos
            .x
            .clamp(screen.left() + 4.0, (screen.right() - 260.0).max(4.0)),
        menu_pos
            .y
            .clamp(screen.top() + 4.0, (screen.bottom() - est_h).max(4.0)),
    );
    let mut close_menu = false;
    let mut is_open = true;
    let menu_info = egui::UiStackInfo::new(egui::UiKind::Menu).with_tag_value(
        egui::containers::menu::MenuConfig::MENU_CONFIG_TAG,
        egui::containers::menu::MenuConfig::new(),
    );
    egui::Popup::new(
        egui::Id::NULL.with("cs6_canvas_context_menu"),
        ui.ctx().clone(),
        clamped_pos,
        ui.layer_id(),
    )
    .kind(egui::PopupKind::Menu)
    .info(menu_info)
    .close_behavior(egui::PopupCloseBehavior::CloseOnClickOutside)
    .open_bool(&mut is_open)
    .frame(
        egui::Frame::menu(ui.style())
            .fill(p.panel)
            .stroke(Stroke::new(1.0, p.stroke))
            .inner_margin(egui::Margin::same(3)),
    )
    .show(|ui| {
        ui.set_min_width(256.0);
        ui.set_max_width(264.0);
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            if has_sel {
                if ctx_menu_row(ui, p, !app.session().undo.is_empty(), "Undo", "Ctrl+Z") {
                    app.undo_action();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, !app.session().redo.is_empty(), "Redo", "Ctrl+Y") {
                    app.redo_action();
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Cut", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Copy", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Copy CSS Properties", "Ctrl+Shift+C") {
                    app.copy_selected_css();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if app.clipboard.is_some()
                    && ctx_menu_row(ui, p, true, "Paste Attributes", "Ctrl+Alt+Shift+V")
                {
                    app.paste_attributes();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Duplicate", "Ctrl+D") {
                    app.duplicate_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Clone in Place", "Ctrl+Shift+D") {
                    app.clone_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Delete", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                ui.separator();
                if multi_sel && ctx_menu_row(ui, p, true, "Group Objects", "Ctrl+G") {
                    app.group_selected();
                    close_menu = true;
                }
                if is_group && ctx_menu_row(ui, p, true, "Ungroup", "Ctrl+Shift+G") {
                    app.ungroup_selected();
                    close_menu = true;
                }
                ui.menu_button("  Arrange  ▸", |ui| {
                    if ui.button("Bring to Front (Ctrl+Shift+↑)").clicked() {
                        app.reorder_selected(true);
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Bring Forward (Ctrl+↑)").clicked() {
                        app.reorder_selected_step(true);
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Send Backward (Ctrl+↓)").clicked() {
                        app.reorder_selected_step(false);
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Send to Back (Ctrl+Shift+↓)").clicked() {
                        app.reorder_selected(false);
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.menu_button("  Transform  ▸", |ui| {
                    if ui.button("Rotate 90° CW (Ctrl+9)").clicked() {
                        app.rotate_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Rotate 90° CCW (Ctrl+7)").clicked() {
                        app.rotate_ccw_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Flip Horizontal").clicked() {
                        app.flip_horizontal();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Flip Vertical").clicked() {
                        app.flip_vertical();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.separator();
                if is_text {
                    if ctx_menu_row(ui, p, true, "Toggle Bold", "Ctrl+B") {
                        app.toggle_selected_text_bold();
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Toggle Italic", "Ctrl+I") {
                        app.toggle_selected_text_italic();
                        close_menu = true;
                    }
                } else if is_bitmap {
                    ui.menu_button("  Bitmap Filter  ▸", |ui| {
                        for (tool, lbl) in [
                            (Tool::Sharpen, "Sharpen Bitmap"),
                            (Tool::Blur, "Blur Bitmap"),
                            (Tool::Dodge, "Dodge (+15%)"),
                            (Tool::Burn, "Burn (-15%)"),
                        ] {
                            if ui.button(lbl).clicked() {
                                app.run_bitmap_filter(tool);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                } else if is_slice {
                    if ctx_menu_row(ui, p, true, "Add Swap Image Behavior…", "") {
                        app.add_selected_slice_behavior(crate::doc::WebBehavior {
                            event: "onMouseOver".to_string(),
                            action: "Swap Image".to_string(),
                            info: "State 2".to_string(),
                        });
                        app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Add Status Bar Message…", "") {
                        app.add_selected_slice_behavior(crate::doc::WebBehavior {
                            event: "onMouseOver".to_string(),
                            action: "Set Text of Status Bar".to_string(),
                            info: "Ready".to_string(),
                        });
                        app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Add Pop-up Menu…", "") {
                        app.add_selected_slice_behavior(crate::doc::WebBehavior {
                            event: "onClick".to_string(),
                            action: "Pop-up Menu".to_string(),
                            info: "Nav Menu".to_string(),
                        });
                        app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Assign URL…", "") {
                        app.focus_or_open_panel(crate::app::PanelId::Url);
                        close_menu = true;
                    }
                    if ctx_menu_row(ui, p, true, "Attach Behavior…", "Shift+F3") {
                        app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                        close_menu = true;
                    }
                }
                ui.separator();
                if is_path && ctx_menu_row(ui, p, true, "Edit Path Points (Subselect)", "A") {
                    app.set_tool(Tool::Subselect);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, !is_path, "Convert to Path", "") {
                    app.convert_selected_to_path();
                    close_menu = true;
                }
                if multi_sel || is_path {
                    ui.menu_button("  Combine Paths  ▸", |ui| {
                        for (op, lbl, needs_two) in [
                            ("union", "Union", true),
                            ("intersect", "Intersect", true),
                            ("punch", "Punch", true),
                            ("crop", "Crop", true),
                            ("join", "Join Endpoints", false),
                            ("split", "Split Path", false),
                        ] {
                            if ui
                                .add_enabled(!needs_two || multi_sel, egui::Button::new(lbl))
                                .clicked()
                            {
                                app.combine_paths_op(op);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                }
                if multi_sel {
                    ui.menu_button("  Align Selection  ▸", |ui| {
                        for (op, lbl) in [
                            ("left", "Align Left"),
                            ("center_x", "Align Horizontal Center"),
                            ("right", "Align Right"),
                            ("top", "Align Top"),
                            ("center_y", "Align Vertical Center"),
                            ("bottom", "Align Bottom"),
                        ] {
                            if ui.button(lbl).clicked() {
                                app.align_selected_to_canvas(op);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                }
                if ctx_menu_row(ui, p, true, "Snap To Pixel", "") {
                    app.snap_selected_to_pixel();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Flatten Selection", "Ctrl+Alt+Shift+Z") {
                    app.flatten_selected_to_bitmap();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Convert to Symbol…", "F8") {
                    app.convert_selection_to_symbol();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Add Live Drop Shadow", "") {
                    app.add_live_effect(LiveEffect::DropShadow {
                        distance: 5.0,
                        angle_deg: 45.0,
                        blur: 5.0,
                        color: Color32::from_black_alpha(150),
                        enabled: true,
                    });
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Insert Web Slice", "") {
                    app.insert_slice(false);
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if is_locked {
                        "Unlock Selection"
                    } else {
                        "Lock Selection"
                    },
                    "Ctrl+L",
                ) {
                    app.toggle_lock_selection();
                    close_menu = true;
                }
            } else {
                let has_objects = app.doc().page().layers.iter().any(|l| !l.objects.is_empty());
                if ctx_menu_row(ui, p, app.clipboard.is_some(), "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if app.infinite_canvas {
                        "✓ Show All"
                    } else {
                        "Show All"
                    },
                    "Ctrl+Shift+L",
                ) {
                    app.infinite_canvas = !app.infinite_canvas;
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Magnification  ▸", |ui| {
                    if ui
                        .add_enabled(false, egui::Button::new("Fit Selection  (Ctrl+Alt+0)"))
                        .clicked()
                    {
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Fit All  (Ctrl+0)").clicked() {
                        app.fit_in_window();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    let zoom_levels: &[(f32, &str)] = &[
                        (0.06, "6%"),
                        (0.12, "12%"),
                        (0.25, "25%"),
                        (0.50, "50%  (Ctrl+5)"),
                        (0.66, "66%"),
                        (1.00, "100%  (Ctrl+1)"),
                        (1.50, "150%"),
                        (2.00, "200%  (Ctrl+2)"),
                        (3.00, "300%  (Ctrl+3)"),
                        (4.00, "400%  (Ctrl+4)"),
                        (8.00, "800%  (Ctrl+8)"),
                        (16.00, "1600%  (Ctrl+6)"),
                        (32.00, "3200%"),
                        (64.00, "6400%"),
                    ];
                    for &(z, lbl) in zoom_levels {
                        let active = (app.doc().zoom - z).abs() < 0.005;
                        let text = if active {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ui.button(text).clicked() {
                            app.set_zoom(z);
                            close_menu = true;
                            ui.close();
                        }
                    }
                });
                if ctx_menu_row(ui, p, has_objects, "Select All", "Ctrl+A") {
                    app.select_all();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, has_objects, "Flatten Layers", "Ctrl+Alt+E") {
                    app.select_all();
                    app.flatten_selected_to_bitmap();
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Modify Canvas  ▸", |ui| {
                    if ui.button("Image Size…").clicked() {
                        app.open_image_size_dialog();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Canvas Size…").clicked() {
                        app.open_canvas_size_dialog();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Canvas Color…").clicked() {
                        app.bottom_collapsed = false;
                        app.clear_selection();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Trim Canvas  (Ctrl+Alt+T)").clicked() {
                        app.fit_canvas_to_contents();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Fit Canvas  (Ctrl+Alt+F)").clicked() {
                        app.fit_canvas_to_contents();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Rotate 180°").clicked() {
                        app.select_all();
                        app.rotate_90();
                        app.rotate_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Rotate 90° CW").clicked() {
                        app.select_all();
                        app.rotate_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ui.button("Rotate 90° CCW").clicked() {
                        app.select_all();
                        app.rotate_ccw_90();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.separator();
                if ctx_menu_row(ui, p, true, "Insert New Button…", "Ctrl+Shift+F8") {
                    app.insert_common_library_item("Primary Button");
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Insert New Symbol…", "Ctrl+F8") {
                    app.insert_auto_shape(crate::doc::AutoShapeKind::RoundedRect);
                    app.convert_selection_to_symbol();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Insert Empty Bitmap", "") {
                    app.add_layer();
                    app.set_tool(Tool::Brush);
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Import…", "Ctrl+R") {
                    app.begin_file_dialog(crate::app::FileMode::Import);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Export…", "Ctrl+Shift+R") {
                    app.begin_file_dialog(crate::app::FileMode::Export);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Image Preview…", "Ctrl+Shift+X") {
                    app.open_image_preview_dialog();
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Toolbars  ▸", |ui| {
                    let rulers_lbl = if app.show_rulers {
                        "✓ Rulers  (Ctrl+Alt+R)"
                    } else {
                        "  Rulers  (Ctrl+Alt+R)"
                    };
                    if ui.button(rulers_lbl).clicked() {
                        app.show_rulers = !app.show_rulers;
                        close_menu = true;
                        ui.close();
                    }
                    let grid_lbl = if app.show_grid {
                        "✓ Grid  (Ctrl+Alt+G)"
                    } else {
                        "  Grid  (Ctrl+Alt+G)"
                    };
                    if ui.button(grid_lbl).clicked() {
                        app.show_grid = !app.show_grid;
                        close_menu = true;
                        ui.close();
                    }
                    let guides_lbl = if app.show_guides {
                        "✓ Guides  (Ctrl+;)"
                    } else {
                        "  Guides  (Ctrl+;)"
                    };
                    if ui.button(guides_lbl).clicked() {
                        app.show_guides = !app.show_guides;
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ui.button("Load FireCraft Demo").clicked() {
                        app.load_demo_showcase();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.menu_button("  Panels  ▸", |ui| {
                    use crate::app::PanelId;
                    let tools_lbl = if !app.tools_collapsed {
                        "✓ Tools  (Ctrl+F2)"
                    } else {
                        "  Tools  (Ctrl+F2)"
                    };
                    if ui.button(tools_lbl).clicked() {
                        app.tools_collapsed = !app.tools_collapsed;
                        close_menu = true;
                        ui.close();
                    }
                    let props_lbl = if !app.bottom_collapsed {
                        "✓ Properties  (Ctrl+F3)"
                    } else {
                        "  Properties  (Ctrl+F3)"
                    };
                    if ui.button(props_lbl).clicked() {
                        app.bottom_collapsed = !app.bottom_collapsed;
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    for (pid, lbl) in [
                        (PanelId::Optimize, "Optimize  (F6)"),
                        (PanelId::Layers, "Layers  (F2)"),
                        (PanelId::States, "States  (Shift+F2)"),
                        (PanelId::History, "History  (Shift+F10)"),
                    ] {
                        let open = app.is_panel_open(pid);
                        let text = if open {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ui.button(text).clicked() {
                            app.toggle_panel_visibility(pid);
                            close_menu = true;
                            ui.close();
                        }
                    }
                    ui.separator();
                    for (pid, lbl) in [
                        (PanelId::AutoShapes, "Auto Shapes"),
                        (PanelId::Styles, "Styles  (Ctrl+F11)"),
                        (PanelId::CommonLibrary, "Library  (F11)"),
                        (PanelId::Url, "URL  (Alt+Shift+F10)"),
                    ] {
                        let open = app.is_panel_open(pid);
                        let text = if open {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ui.button(text).clicked() {
                            app.toggle_panel_visibility(pid);
                            close_menu = true;
                            ui.close();
                        }
                    }
                    ui.separator();
                    for (pid, lbl) in [
                        (PanelId::ColorMixer, "Color Mixer  (Shift+F9)"),
                        (PanelId::Swatches, "Swatches  (Ctrl+F9)"),
                    ] {
                        let open = app.is_panel_open(pid);
                        let text = if open {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ui.button(text).clicked() {
                            app.toggle_panel_visibility(pid);
                            close_menu = true;
                            ui.close();
                        }
                    }
                    ui.separator();
                    for (pid, lbl) in [
                        (PanelId::Info, "Info  (Alt+Shift+F12)"),
                        (PanelId::Behaviors, "Behaviors  (Shift+F3)"),
                    ] {
                        let open = app.is_panel_open(pid);
                        let text = if open {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ui.button(text).clicked() {
                            app.toggle_panel_visibility(pid);
                            close_menu = true;
                            ui.close();
                        }
                    }
                    let find_lbl = if app.show_find_replace {
                        "✓ Find  (Ctrl+F)"
                    } else {
                        "  Find  (Ctrl+F)"
                    };
                    if ui.button(find_lbl).clicked() {
                        app.show_find_replace = !app.show_find_replace;
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.separator();
                if ctx_menu_row(ui, p, true, "Preferences…", "Ctrl+U") {
                    app.open_preferences_dialog();
                    close_menu = true;
                }
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if app.window_fullscreen {
                        "Exit Full Screen Mode"
                    } else {
                        "Full Screen Mode"
                    },
                    "",
                ) {
                    app.toggle_fullscreen(ui.ctx());
                    close_menu = true;
                }
            }
        });
    });

    if close_menu || !is_open {
        app.context_menu_pos = None;
    }
}

fn render_viewport(
    painter: &Painter,
    viewport_rect: Rect,
    app: &mut FireCraft,
    preview_mode: bool,
    badge: &str,
) {
    let clip_vp = painter.with_clip_rect(viewport_rect);
    let page = app.doc().page();
    let zoom = if matches!(app.view_mode, CanvasViewMode::TwoUp | CanvasViewMode::FourUp) {
        let fit_w = ((viewport_rect.width() - 24.0) / page.width.max(1.0)).max(0.05);
        let fit_h = ((viewport_rect.height() - 36.0) / page.height.max(1.0)).max(0.05);
        app.doc().zoom.min(fit_w).min(fit_h)
    } else {
        app.doc().zoom
    };
    // God view is an editing view: it deliberately exposes the whole object graph. Preview
    // remains an export-faithful rendering, so it never leaks out-of-page or hidden content.
    let god_view = app.infinite_canvas && !preview_mode;
    let page_size = Vec2::new(page.width * zoom, page.height * zoom);
    let header_reserve = if preview_mode || !matches!(app.view_mode, CanvasViewMode::Original) {
        26.0
    } else {
        0.0
    };
    let art_center = pos2(
        viewport_rect.center().x,
        viewport_rect.top() + header_reserve + (viewport_rect.height() - header_reserve) * 0.5,
    );
    let origin: Vec2 = (art_center - page_size / 2.0 + app.doc().pan).to_vec2();
    let page_rect = Rect::from_min_size(origin.to_pos2(), page_size);

    if god_view {
        // Extend the page surface to the entire viewport. Opaque pages fill with their own color;
        // transparent pages show the checkerboard everywhere. No page clip is applied, so every
        // object (including off-page and hidden elements) is visible while panning.
        if page.transparent_bg {
            draw_checkerboard(&clip_vp, viewport_rect);
        } else {
            clip_vp.rect_filled(viewport_rect, 0.0, page.bg_color);
        }
    } else {
        clip_vp.rect_filled(
            page_rect.translate(Vec2::new(4.0, 4.0)),
            0.0,
            Color32::from_black_alpha(95),
        );
        if page.transparent_bg {
            draw_checkerboard(&clip_vp, page_rect);
        } else {
            let bg = if preview_mode && !app.doc().optimize.transparency {
                app.doc().optimize.matte
            } else {
                page.bg_color
            };
            clip_vp.rect_filled(page_rect, 0.0, bg);
        }
    }

    let clip = if god_view {
        clip_vp.clone()
    } else {
        clip_vp.with_clip_rect(page_rect.intersect(viewport_rect))
    };
    draw_page(&clip, app, origin, zoom, preview_mode, god_view);
    if god_view {
        // Keep the page usable as an export artifact: dotted bounds, subtle page wash, and a
        // compact legend. The wash is a border only; the interior remains the page color.
        draw_dotted_rect(
            &clip_vp,
            page_rect,
            Stroke::new(1.4, app.palette.accent),
            7.0,
            4.0,
        );
        let label_pos = pos2(page_rect.left() + 2.0, page_rect.top() - 6.0);
        if label_pos.y > viewport_rect.top() + 10.0 {
            clip_vp.text(
                label_pos,
                Align2::LEFT_BOTTOM,
                "PAGE BOUNDS · flat exports crop here",
                FontId::proportional(10.0),
                app.palette.accent,
            );
        }
        let hidden = app.hidden_object_count();
        let legend = if hidden > 0 {
            format!("GOD VIEW · all layers · {hidden} hidden element(s) ghosted")
        } else {
            "GOD VIEW · all layers and off-page elements visible".to_string()
        };
        let legend_rect = Rect::from_min_size(
            pos2(viewport_rect.left() + 8.0, viewport_rect.bottom() - 26.0),
            Vec2::new(legend.chars().count() as f32 * 6.1 + 18.0, 19.0),
        );
        clip_vp.rect_filled(legend_rect, 3.0, Color32::from_black_alpha(165));
        clip_vp.rect_stroke(
            legend_rect,
            3.0,
            Stroke::new(1.0, app.palette.accent.gamma_multiply(0.8)),
            egui::StrokeKind::Inside,
        );
        clip_vp.text(
            legend_rect.center(),
            Align2::CENTER_CENTER,
            legend,
            FontId::proportional(10.0),
            app.palette.text,
        );
    } else {
        clip_vp.rect_stroke(
            page_rect,
            0.0,
            Stroke::new(1.0, app.palette.stroke),
            egui::StrokeKind::Middle,
        );
    }

    if !badge.is_empty() {
        paint_viewport_badge(&clip_vp, viewport_rect, badge);
    }
}

fn paint_viewport_badge(painter: &Painter, viewport_rect: Rect, badge: &str) {
    let clip_vp = painter.with_clip_rect(viewport_rect);
    let badge_font = FontId::proportional(11.0);
    let badge_text = elide_to_width(
        &clip_vp,
        badge,
        &badge_font,
        (viewport_rect.width() - 32.0).max(24.0),
    );
    let text_width = clip_vp
        .layout_no_wrap(badge_text.clone(), badge_font.clone(), Color32::WHITE)
        .size()
        .x;
    let badge_rect = Rect::from_min_size(
        pos2(viewport_rect.left() + 8.0, viewport_rect.top() + 8.0),
        Vec2::new(
            (text_width + 16.0).min((viewport_rect.width() - 16.0).max(0.0)),
            20.0,
        ),
    );
    clip_vp.rect_filled(badge_rect, 3.0, Color32::from_black_alpha(175));
    clip_vp.text(
        badge_rect.center(),
        Align2::CENTER_CENTER,
        badge_text,
        badge_font,
        Color32::WHITE,
    );
}

#[allow(clippy::too_many_arguments)]
fn paint_bitmap_alpha_shadow(
    painter: &Painter,
    app: &mut FireCraft,
    at: Vec2,
    pixels: &[u8],
    size: Vec2,
    pixel_size: Vec2,
    origin: Vec2,
    zoom: f32,
    blur: f32,
    color: Color32,
    alpha: f32,
    offset: Vec2,
) {
    let pw = (pixel_size.x.round() as u32).max(1);
    let ph = (pixel_size.y.round() as u32).max(1);
    if pixels.len() < (pw as usize).saturating_mul(ph as usize).saturating_mul(4) {
        return;
    }
    let pad = (blur.clamp(0.0, 64.0) * 2.5).ceil() as u32;
    let sw = pw.saturating_add(pad * 2).min(4096);
    let sh = ph.saturating_add(pad * 2).min(4096);
    let mut alpha_mask = image::GrayImage::new(sw, sh);
    for y in 0..ph.min(sh.saturating_sub(pad)) {
        for x in 0..pw.min(sw.saturating_sub(pad)) {
            let a = pixels[((y * pw + x) as usize) * 4 + 3];
            alpha_mask.put_pixel(x + pad, y + pad, image::Luma([a]));
        }
    }
    let blurred = if blur > 0.1 {
        image::imageops::blur(&alpha_mask, blur.clamp(0.1, 64.0))
    } else {
        alpha_mask
    };
    let mut shadow_rgba = vec![0u8; (sw as usize) * (sh as usize) * 4];
    let color_a = (f32::from(color.a()) / 255.0) * alpha.clamp(0.0, 1.0);
    for (i, luma) in blurred.as_raw().iter().enumerate() {
        let out_a = ((f32::from(*luma) * color_a).round() as u32).min(255) as u8;
        let base = i * 4;
        shadow_rgba[base] = color.r();
        shadow_rgba[base + 1] = color.g();
        shadow_rgba[base + 2] = color.b();
        shadow_rgba[base + 3] = out_a;
    }
    if let Some(tex) = FireCraft::bitmap_texture(
        &app.ctx,
        &mut app.textures,
        &shadow_rgba,
        Vec2::new(sw as f32, sh as f32),
    ) {
        let sx = size.x / pw as f32;
        let sy = size.y / ph as f32;
        let pad_doc = Vec2::new(pad as f32 * sx, pad as f32 * sy);
        let min_s = to_screen(origin, zoom, at - pad_doc) + offset;
        let max_s = to_screen(origin, zoom, at + size + pad_doc) + offset;
        painter.image(
            tex.id(),
            Rect::from_min_max(min_s, max_s),
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }
}

/// Paints a solid, optionally expanded silhouette of `obj` for shadows and glows. Expansion is
/// applied in document space so the falloff stays proportional at every zoom level.
#[allow(clippy::too_many_arguments)]
fn paint_silhouette(
    painter: &Painter,
    app: &FireCraft,
    obj: &Obj,
    origin: Vec2,
    zoom: f32,
    color: Color32,
    expand_screen: f32,
    offset: Vec2,
) {
    let expand_doc = expand_screen / zoom.max(0.01);
    match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let a = to_screen(origin, zoom, *min) + offset;
            let b = to_screen(origin, zoom, *max) + offset;
            let r = Rect::from_min_max(a.min(b), a.max(b)).expand(expand_screen);
            painter.rect_filled(r, (*corner_radius * zoom + expand_screen).max(0.0), color);
        }
        Shape::Ellipse { center, radius, .. } => {
            let c = to_screen(origin, zoom, *center) + offset;
            let rr = Vec2::new(
                (radius.x.abs() + expand_doc) * zoom,
                (radius.y.abs() + expand_doc) * zoom,
            );
            painter.add(egui::Shape::ellipse_filled(c, rr, color));
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<Pos2> = Obj::polygon_vertices(
                *center,
                *radius + expand_doc,
                *sides,
                *star_inner,
                *angle_rad,
            )
            .into_iter()
            .map(|p| to_screen(origin, zoom, p) + offset)
            .collect();
            let c = to_screen(origin, zoom, *center) + offset;
            fill_polygon(painter, &pts, *star_inner, c, color);
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            if points.len() > 1 {
                let path_points =
                    crate::geometry::flatten_path(points, handles, *closed, 0.5 / zoom.max(0.01));
                let bounds = obj.bounds();
                let center = bounds.map(|(lo, hi)| (lo + hi) * 0.5).unwrap_or_default();
                let scaled_points: Vec<Vec2> = path_points
                    .iter()
                    .map(|p| {
                        let dir = *p - center;
                        *p + dir.normalized() * expand_doc
                    })
                    .collect();
                let pts: Vec<Pos2> = scaled_points
                    .iter()
                    .map(|point| to_screen(origin, zoom, *point) + offset)
                    .collect();
                if *closed {
                    if let Some(triangles) = triangulate_simple_polygon(&scaled_points) {
                        paint_solid_mesh(painter, &pts, &triangles, color);
                    }
                } else {
                    painter.add(egui::Shape::line(
                        pts,
                        Stroke::new((obj.width * zoom + expand_screen * 2.0).max(1.0), color),
                    ));
                }
            }
        }
        Shape::Text {
            at,
            text,
            size,
            font_family,
            ..
        } => {
            let p = to_screen(origin, zoom, *at) + offset;
            let family = if app.font_catalog.custom_bytes.contains_key(font_family.as_str()) {
                egui::FontFamily::Name(std::sync::Arc::from(font_family.as_str()))
            } else {
                egui::FontFamily::Proportional
            };
            painter.text(
                p,
                Align2::LEFT_BOTTOM,
                text,
                FontId::new((size * zoom).max(6.0), family),
                color,
            );
        }
        Shape::Group { children } => {
            for ch in children {
                paint_silhouette(
                    painter,
                    app,
                    ch,
                    origin,
                    zoom,
                    color,
                    expand_screen,
                    offset,
                );
            }
        }
        _ => {
            if let Some((lo, hi)) = obj.bounds() {
                let a = to_screen(origin, zoom, lo) + offset;
                let b = to_screen(origin, zoom, hi) + offset;
                let r = Rect::from_min_max(a.min(b), a.max(b)).expand(expand_screen);
                painter.rect_filled(r, 0.0, color);
            }
        }
    }
}

fn fill_polygon(painter: &Painter, pts: &[Pos2], star_inner: f32, center: Pos2, color: Color32) {
    if (star_inner - 1.0).abs() <= 0.02 {
        painter.add(egui::Shape::convex_polygon(
            pts.to_vec(),
            color,
            Stroke::NONE,
        ));
    } else {
        // A star is concave. Painting each fan triangle as a separate antialiased shape leaves
        // thin background-colored seams from its center to the vertices. Keep the fan in one mesh
        // so adjacent triangles share exactly the same edge coverage.
        let mut mesh = egui::Mesh::default();
        mesh.colored_vertex(center, color);
        for point in pts {
            mesh.colored_vertex(*point, color);
        }
        for i in 0..pts.len() {
            mesh.add_triangle(0, i as u32 + 1, ((i + 1) % pts.len()) as u32 + 1);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
}

/// Draws a vertical linear gradient in bands, clipping each band to `bounds`. The caller draws
/// the actual shape inside the clip, so rectangles, ellipses, polygons, and paths all get a
/// gradient that respects their silhouette.
#[cfg(test)]
fn paint_gradient(
    painter: &Painter,
    bounds: Rect,
    gradient: GradientFill,
    alpha: f32,
    mut draw: impl FnMut(&Painter, Color32),
) {
    if bounds.height() <= 0.5 {
        draw(painter, gradient.start.gamma_multiply(alpha));
        return;
    }
    let steps = 32;
    let clip = painter.clip_rect();
    for i in 0..steps {
        let t = (i as f32 + 0.5) / steps as f32;
        let color = gradient
            .start
            .lerp_to_gamma(gradient.end, gradient.t_at(Vec2::new(0.5, t)))
            .gamma_multiply(alpha);
        let y0 = bounds.top() + bounds.height() * (i as f32 / steps as f32);
        let y1 = bounds.top() + bounds.height() * ((i + 1) as f32 / steps as f32) + 0.6;
        let band = Rect::from_min_max(
            pos2(bounds.left() - 1.0, y0),
            pos2(bounds.right() + 1.0, y1),
        );
        let clipped = painter.with_clip_rect(band.intersect(clip));
        draw(&clipped, color);
    }
}

fn paint_gradient_mesh(
    painter: &Painter,
    bounds: Rect,
    points: &[Pos2],
    triangles: &[[usize; 3]],
    gradient: GradientFill,
    alpha: f32,
) {
    if points.is_empty() || triangles.is_empty() {
        return;
    }
    let width = bounds.width().max(f32::EPSILON);
    let height = bounds.height().max(f32::EPSILON);
    let mut mesh = egui::Mesh::default();
    for point in points {
        let normalized = Vec2::new(
            (point.x - bounds.left()) / width,
            (point.y - bounds.top()) / height,
        );
        let color = gradient
            .start
            .lerp_to_gamma(gradient.end, gradient.t_at(normalized))
            .gamma_multiply(alpha);
        mesh.colored_vertex(*point, color);
    }
    for [a, b, c] in triangles {
        mesh.add_triangle(*a as u32, *b as u32, *c as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn paint_solid_mesh(painter: &Painter, points: &[Pos2], triangles: &[[usize; 3]], color: Color32) {
    if points.is_empty() || triangles.is_empty() {
        return;
    }
    let mut mesh = egui::Mesh::default();
    for point in points {
        mesh.colored_vertex(*point, color);
    }
    for [a, b, c] in triangles {
        mesh.add_triangle(*a as u32, *b as u32, *c as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
}

fn gradient_fan_triangles(point_count: usize) -> Vec<[usize; 3]> {
    (0..point_count)
        .map(|index| [0, index + 1, ((index + 1) % point_count) + 1])
        .collect()
}

fn rounded_rect_gradient_points(rect: Rect, radius: f32) -> Vec<Pos2> {
    let radius = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);
    if radius <= 0.5 {
        return vec![
            rect.center(),
            rect.left_top(),
            rect.right_top(),
            rect.right_bottom(),
            rect.left_bottom(),
        ];
    }
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -90.0_f32),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
        (pos2(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    let mut points = Vec::with_capacity(1 + corners.len() * 8);
    points.push(rect.center());
    let segments = 8;
    for (center, start_deg) in corners {
        for i in 0..segments {
            let angle = (start_deg + 90.0 * i as f32 / (segments - 1) as f32).to_radians();
            points.push(pos2(
                center.x + radius * angle.cos(),
                center.y + radius * angle.sin(),
            ));
        }
    }
    points
}

fn gradient_handle_points(obj: &Obj, gradient: GradientFill) -> Option<(Vec2, Vec2)> {
    let (lo, hi) = obj.bounds()?;
    let size = hi - lo;
    Some((
        lo + Vec2::new(size.x * gradient.start_pos.x, size.y * gradient.start_pos.y),
        lo + Vec2::new(size.x * gradient.end_pos.x, size.y * gradient.end_pos.y),
    ))
}

fn draw_dotted_rect(painter: &Painter, rect: Rect, stroke: Stroke, dash: f32, gap: f32) {
    let step = (dash + gap).max(2.0);
    let mut x = rect.left();
    while x < rect.right() {
        let x2 = (x + dash).min(rect.right());
        painter.line_segment([pos2(x, rect.top()), pos2(x2, rect.top())], stroke);
        painter.line_segment([pos2(x, rect.bottom()), pos2(x2, rect.bottom())], stroke);
        x += step;
    }
    let mut y = rect.top();
    while y < rect.bottom() {
        let y2 = (y + dash).min(rect.bottom());
        painter.line_segment([pos2(rect.left(), y), pos2(rect.left(), y2)], stroke);
        painter.line_segment([pos2(rect.right(), y), pos2(rect.right(), y2)], stroke);
        y += step;
    }
}

fn draw_checkerboard(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 0.0, Color32::from_rgb(245, 245, 245));
    let tile = 12.0_f32;
    let cols = (rect.width() / tile).ceil() as i32;
    let rows = (rect.height() / tile).ceil() as i32;
    let dark = Color32::from_rgb(212, 212, 212);
    for r in 0..rows.min(180) {
        for c in 0..cols.min(240) {
            if (r + c) % 2 == 1 {
                let cell = Rect::from_min_size(
                    pos2(rect.left() + c as f32 * tile, rect.top() + r as f32 * tile),
                    Vec2::splat(tile),
                )
                .intersect(rect);
                painter.rect_filled(cell, 0.0, dark);
            }
        }
    }
}

fn draw_grid(painter: &Painter, rect: Rect, origin: Vec2, zoom: f32, step: f32, _stroke: Color32) {
    let mut screen_step = step.max(4.0) * zoom.max(0.01);
    while screen_step < 10.0 {
        screen_step *= 2.0;
    }
    let first_x = ((rect.left() - origin.x) / screen_step).floor() as i64;
    let last_x = ((rect.right() - origin.x) / screen_step).ceil() as i64;
    let first_y = ((rect.top() - origin.y) / screen_step).floor() as i64;
    let last_y = ((rect.bottom() - origin.y) / screen_step).ceil() as i64;
    let line = Stroke::new(1.0, Color32::from_rgba_unmultiplied(120, 126, 138, 68));
    for i in first_x..=last_x {
        let x = origin.x + i as f32 * screen_step;
        painter.vline(x, rect.top()..=rect.bottom(), line);
    }
    for i in first_y..=last_y {
        let y = origin.y + i as f32 * screen_step;
        painter.hline(rect.left()..=rect.right(), y, line);
    }
}

fn draw_guides(painter: &Painter, rect: Rect, origin: Vec2, zoom: f32, app: &FireCraft) {
    let stroke = Stroke::new(1.0, app.palette.guide);
    for &gy in &app.doc().page().guides_h {
        let y = origin.y + gy * zoom;
        if y >= rect.top() && y <= rect.bottom() {
            painter.hline(rect.left()..=rect.right(), y, stroke);
        }
    }
    for &gx in &app.doc().page().guides_v {
        let x = origin.x + gx * zoom;
        if x >= rect.left() && x <= rect.right() {
            painter.vline(x, rect.top()..=rect.bottom(), stroke);
        }
    }
}

fn draw_rulers(
    painter: &Painter,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    palette: crate::theme::Palette,
    unit: crate::app::RulerUnit,
    dpi: f32,
) {
    const RULER: f32 = 16.0;
    let strip_h = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.right(), rect.top() + RULER),
    );
    let strip_v = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.left() + RULER, rect.bottom()),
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
        if x >= strip_h.left() + RULER && x <= strip_h.right() {
            h_painter.vline(x, strip_h.top()..=strip_h.bottom(), major_line);
            let label = fmt_val(i as f32 * unit_step);
            // Skip tick labels that would clip against the right edge of the ruler strip.
            if x + 2.0 + (label.len() as f32 * 5.2) <= strip_h.right() - 2.0 {
                h_painter.text(
                    pos2(x + 2.0, strip_h.top() + 1.0),
                    Align2::LEFT_TOP,
                    label,
                    FontId::proportional(8.5),
                    palette.text_dim,
                );
            }
        }
        // Fractional sub-ticks
        if step_px * zoom >= 24.0 {
            for s in 1..subs {
                let sx = origin.x + (i as f32 + s as f32 / subs as f32) * step_px * zoom;
                if sx < strip_h.left() + RULER || sx > strip_h.right() {
                    continue;
                }
                let tick_h = if s * 2 == subs {
                    9.0
                } else if subs == 8 && s % 2 == 0 {
                    6.5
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
        if y >= strip_v.top() + RULER && y <= strip_v.bottom() {
            v_painter.hline(strip_v.left()..=strip_v.right(), y, major_line);
            if y + 10.0 <= strip_v.bottom() - 2.0 {
                v_painter.text(
                    pos2(strip_v.left() + 2.0, y + 1.0),
                    Align2::LEFT_TOP,
                    fmt_val(i as f32 * unit_step),
                    FontId::proportional(8.0),
                    palette.text_dim,
                );
            }
        }
        if step_px * zoom >= 24.0 {
            for s in 1..subs {
                let sy = origin.y + (i as f32 + s as f32 / subs as f32) * step_px * zoom;
                if sy < strip_v.top() + RULER || sy > strip_v.bottom() {
                    continue;
                }
                let tick_w = if s * 2 == subs {
                    9.0
                } else if subs == 8 && s % 2 == 0 {
                    6.5
                } else {
                    4.0
                };
                painter.hline((strip_v.right() - tick_w)..=strip_v.right(), sy, minor_line);
            }
        }
    }

    // Top-left corner unit badge
    let corner = Rect::from_min_size(rect.min, Vec2::splat(RULER));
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
        FontId::proportional(8.5),
        palette.accent,
    );
}

fn draw_page(
    painter: &Painter,
    app: &mut FireCraft,
    origin: Vec2,
    zoom: f32,
    preview_mode: bool,
    god_view: bool,
) {
    let doc = app.doc().clone();
    if app.onion_skin && !preview_mode && doc.page().states.len() > 1 {
        let cur = doc.page().current_state;
        if cur > 0 {
            for layer in &doc.page().states[cur - 1].layers {
                if !layer.visible || layer.is_web_layer {
                    continue;
                }
                for (oi, obj) in layer.objects.iter().enumerate() {
                    if !obj.visible {
                        continue;
                    }
                    draw_obj(painter, app, obj, origin, zoom, 0.22, (0, oi), true);
                }
            }
        }
    }

    let has_blend = !god_view
        && doc.page().layers.iter().any(|l| {
            l.visible
                && !l.is_web_layer
                && (l.blend_mode != crate::doc::BlendMode::Normal
                    || l.objects
                        .iter()
                        .any(|o| o.visible && o.blend_mode != crate::doc::BlendMode::Normal))
        });
    if has_blend {
        let mut comp_doc = doc.clone();
        if !comp_doc.page().transparent_bg && preview_mode && !comp_doc.optimize.transparency {
            let matte = comp_doc.optimize.matte;
            comp_doc.page_mut().bg_color = matte;
        }
        let rgba = crate::formats::rasterize(&comp_doc);
        let (w, h) = rgba.dimensions();
        if let Some(tex) = FireCraft::bitmap_texture(
            &app.ctx,
            &mut app.textures,
            rgba.as_raw(),
            Vec2::new(w as f32, h as f32),
        ) {
            let page_rect = Rect::from_min_size(
                origin.to_pos2(),
                Vec2::new(doc.page().width * zoom, doc.page().height * zoom),
            );
            painter.image(
                tex.id(),
                page_rect,
                Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                Color32::WHITE,
            );
        }
    }

    for (li, layer) in doc.page().layers.iter().enumerate() {
        if !layer.visible && !god_view {
            continue;
        }
        if layer.is_web_layer && !god_view && (preview_mode || !app.show_slices) {
            continue;
        }
        // Hidden layers remain inspectable in god view, but at low opacity so visible content
        // still dominates. This is a view-only treatment and never mutates the document.
        let layer_alpha = layer.opacity * if layer.visible { 1.0 } else { 0.28 };
        for (oi, obj) in layer.objects.iter().enumerate() {
            if !obj.visible && !god_view {
                continue;
            }
            if has_blend && !layer.is_web_layer {
                if !preview_mode && app.selected_layer == li && app.is_selected(oi) {
                    draw_obj(painter, app, obj, origin, zoom, 0.0, (li, oi), preview_mode);
                }
                continue;
            }
            if app.inline_text_edit_obj == Some(oi) && li == app.selected_layer {
                continue;
            }
            let obj_alpha = if obj.visible { 1.0 } else { 0.30 };
            let alpha = (layer_alpha * obj.opacity * obj_alpha).clamp(0.0, 1.0);
            draw_obj(
                painter,
                app,
                obj,
                origin,
                zoom,
                alpha,
                (li, oi),
                preview_mode,
            );
        }
    }

    // CS6 full-canvas red slice guide grid lines extending to the canvas edges.
    if !preview_mode && app.show_slices {
        let canvas_rect = Rect::from_min_size(
            origin.to_pos2(),
            Vec2::new(doc.page().width * zoom, doc.page().height * zoom),
        );
        let guide_stroke = Stroke::new(1.0, Color32::from_rgba_unmultiplied(235, 65, 65, 190));
        for layer in &doc.page().layers {
            if !layer.visible {
                continue;
            }
            for obj in &layer.objects {
                if !obj.visible {
                    continue;
                }
                if let Shape::Slice {
                    min,
                    max,
                    is_hotspot: false,
                    ..
                } = &obj.kind
                {
                    let a = to_screen(origin, zoom, *min);
                    let b = to_screen(origin, zoom, *max);
                    let r = Rect::from_min_max(a.min(b), a.max(b));
                    for x in [r.left(), r.right()] {
                        if x >= canvas_rect.left() && x <= canvas_rect.right() {
                            painter.vline(
                                x,
                                canvas_rect.top()..=canvas_rect.bottom(),
                                guide_stroke,
                            );
                        }
                    }
                    for y in [r.top(), r.bottom()] {
                        if y >= canvas_rect.top() && y <= canvas_rect.bottom() {
                            painter.hline(
                                canvas_rect.left()..=canvas_rect.right(),
                                y,
                                guide_stroke,
                            );
                        }
                    }
                }
            }
        }
    }
}

pub fn to_screen(origin: Vec2, zoom: f32, p: Vec2) -> Pos2 {
    pos2(origin.x + p.x * zoom, origin.y + p.y * zoom)
}

#[allow(clippy::too_many_arguments)]
fn draw_obj(
    painter: &Painter,
    app: &mut FireCraft,
    obj: &Obj,
    origin: Vec2,
    zoom: f32,
    alpha: f32,
    key: (usize, usize),
    preview_mode: bool,
) {
    let (layer_index, obj_index) = key;
    let adjust_color = |mut c: Color32| -> Color32 {
        for eff in &obj.effects {
            if let LiveEffect::ColorAdjust {
                brightness,
                contrast,
                saturation,
                enabled: true,
            } = eff
            {
                let mut r = c.r() as f32 / 255.0;
                let mut g = c.g() as f32 / 255.0;
                let mut b = c.b() as f32 / 255.0;
                let lum = 0.299 * r + 0.587 * g + 0.114 * b;
                let sat = (1.0 + *saturation).max(0.0);
                r = lum + (r - lum) * sat;
                g = lum + (g - lum) * sat;
                b = lum + (b - lum) * sat;
                let con = (1.0 + *contrast).max(0.05);
                r = (r - 0.5) * con + 0.5 + *brightness;
                g = (g - 0.5) * con + 0.5 + *brightness;
                b = (b - 0.5) * con + 0.5 + *brightness;
                c = Color32::from_rgba_unmultiplied(
                    (r.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (g.clamp(0.0, 1.0) * 255.0).round() as u8,
                    (b.clamp(0.0, 1.0) * 255.0).round() as u8,
                    c.a(),
                );
            }
        }
        c
    };
    let fill = obj.fill.map(|c| adjust_color(c).gamma_multiply(alpha));
    let stroke = obj
        .stroke
        .map(|c| adjust_color(c).gamma_multiply(alpha))
        .unwrap_or(Color32::TRANSPARENT);
    let sw = (obj.width * zoom).max(0.6);

    // Draw Live Effects (Drop Shadow, Outer Glow) underneath the object, following the actual
    // silhouette instead of always painting a rectangle.
    if obj.bounds().is_some() {
        for eff in &obj.effects {
            if !eff.is_enabled() {
                continue;
            }
            match eff {
                LiveEffect::DropShadow {
                    distance,
                    angle_deg,
                    blur,
                    color,
                    ..
                } => {
                    let rad = angle_deg.to_radians();
                    let offset = Vec2::new(distance * rad.cos(), distance * rad.sin()) * zoom;
                    if let Shape::Bitmap {
                        at,
                        pixels,
                        size,
                        pixel_size,
                    } = &obj.kind
                    {
                        paint_bitmap_alpha_shadow(
                            painter,
                            app,
                            *at,
                            pixels.as_slice(),
                            *size,
                            *pixel_size,
                            origin,
                            zoom,
                            *blur,
                            *color,
                            alpha,
                            offset,
                        );
                    } else {
                        let steps = (*blur * 1.5).ceil().clamp(6.0, 12.0) as i32;
                        let weights: Vec<f32> = (1..=steps)
                            .map(|s| {
                                let t = (s - 1) as f32 / steps.max(1) as f32;
                                (1.0 - t * 0.85).powi(2)
                            })
                            .collect();
                        let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                        for idx in (0..steps as usize).rev() {
                            let s = idx + 1;
                            let expand = (s as f32 / steps as f32) * blur * zoom * 0.65;
                            let c = color.gamma_multiply((alpha * weights[idx] / w_sum) * 1.35);
                            paint_silhouette(painter, app, obj, origin, zoom, c, expand, offset);
                        }
                    }
                }
                LiveEffect::Glow {
                    radius,
                    color,
                    inner: false,
                    ..
                } => {
                    if let Shape::Bitmap {
                        at,
                        pixels,
                        size,
                        pixel_size,
                    } = &obj.kind
                    {
                        paint_bitmap_alpha_shadow(
                            painter,
                            app,
                            *at,
                            pixels.as_slice(),
                            *size,
                            *pixel_size,
                            origin,
                            zoom,
                            *radius,
                            *color,
                            alpha,
                            Vec2::ZERO,
                        );
                    } else {
                        let steps = 8;
                        for s in (1..=steps).rev() {
                            let expand = (s as f32 / steps as f32) * radius * zoom * 0.6;
                            let t = (s - 1) as f32 / steps as f32;
                            let c = color.gamma_multiply(alpha * 0.28 * (1.0 - t * 0.75).powi(2));
                            paint_silhouette(painter, app, obj, origin, zoom, c, expand, Vec2::ZERO);
                        }
                    }
                }
                LiveEffect::GaussianBlur { radius, .. } => {
                    if let Some(blur_fill) = fill {
                        let steps = (*radius * 0.5).ceil().clamp(2.0, 5.0) as i32;
                        for s in (1..=steps).rev() {
                            let expand = (s as f32 / steps as f32) * radius * zoom * 0.45;
                            let c = blur_fill.gamma_multiply(0.22 / steps as f32);
                            paint_silhouette(painter, app, obj, origin, zoom, c, expand, Vec2::ZERO);
                        }
                    }
                }
                _ => {}
            }
        }
    }

    match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let a = to_screen(origin, zoom, *min);
            let b = to_screen(origin, zoom, *max);
            let r = Rect::from_min_max(a.min(b), a.max(b));
            let cr = *corner_radius * zoom;
            if let Some(g) = obj.gradient {
                let points = rounded_rect_gradient_points(r, cr);
                let triangles = gradient_fan_triangles(points.len() - 1);
                paint_gradient_mesh(painter, r, &points, &triangles, g, alpha);
            } else if let Some(f) = fill {
                painter.rect_filled(r, cr, f);
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                painter.rect_stroke(r, cr, Stroke::new(sw, stroke), egui::StrokeKind::Middle);
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let c = to_screen(origin, zoom, *center);
            let rr = Vec2::new(radius.x.abs() * zoom, radius.y.abs() * zoom);
            let bounds = Rect::from_center_size(c, rr * 2.0);
            if let Some(g) = obj.gradient {
                let segments = 64;
                let mut points = Vec::with_capacity(segments + 1);
                points.push(c);
                points.extend((0..segments).map(|i| {
                    let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                    pos2(c.x + rr.x * angle.cos(), c.y + rr.y * angle.sin())
                }));
                let triangles = gradient_fan_triangles(segments);
                paint_gradient_mesh(painter, bounds, &points, &triangles, g, alpha);
            } else if let Some(f) = fill {
                painter.add(egui::Shape::ellipse_filled(c, rr, f));
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                painter.add(egui::Shape::ellipse_stroke(c, rr, Stroke::new(sw, stroke)));
            }
        }
        Shape::Line { a, b } => {
            painter.line_segment(
                [to_screen(origin, zoom, *a), to_screen(origin, zoom, *b)],
                Stroke::new(sw, stroke),
            );
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<Pos2> =
                Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad)
                    .into_iter()
                    .map(|p| to_screen(origin, zoom, p))
                    .collect();
            let center_screen = to_screen(origin, zoom, *center);
            let bounds = Rect::from_points(&pts);
            if let Some(g) = obj.gradient {
                let mut points = Vec::with_capacity(pts.len() + 1);
                points.push(center_screen);
                points.extend(pts.iter().copied());
                let triangles = gradient_fan_triangles(pts.len());
                paint_gradient_mesh(painter, bounds, &points, &triangles, g, alpha);
            } else if let Some(f) = fill {
                fill_polygon(painter, &pts, *star_inner, center_screen, f);
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                painter.add(egui::Shape::closed_line(pts, Stroke::new(sw, stroke)));
            }
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            if points.len() > 1 {
                let path_points =
                    crate::geometry::flatten_path(points, handles, *closed, 0.5 / zoom.max(0.01));
                let pts: Vec<Pos2> = path_points
                    .iter()
                    .map(|p| to_screen(origin, zoom, *p))
                    .collect();
                if *closed {
                    let bounds = Rect::from_points(&pts);
                    if let Some(triangles) = obj.path_triangulation_cache.triangulate(&path_points)
                    {
                        if let Some(g) = obj.gradient {
                            paint_gradient_mesh(painter, bounds, &pts, &triangles, g, alpha);
                        } else if let Some(f) = fill {
                            paint_solid_mesh(painter, &pts, &triangles, f);
                        }
                    }
                    if obj.stroke.is_some() && obj.width > 0.0 {
                        painter.add(egui::Shape::closed_line(pts, Stroke::new(sw, stroke)));
                    }
                } else {
                    painter.add(egui::Shape::line(pts, Stroke::new(sw, stroke)));
                }
            }
        }
        Shape::Text {
            at,
            text,
            size,
            font_family,
            ..
        } => {
            let p = to_screen(origin, zoom, *at);
            let family = if app.font_catalog.custom_bytes.contains_key(font_family.as_str()) {
                egui::FontFamily::Name(std::sync::Arc::from(font_family.as_str()))
            } else {
                egui::FontFamily::Proportional
            };
            let font_id = FontId::new((size * zoom).max(6.0), family);
            let text_align = match obj.text_style.align {
                crate::doc::TextAlign::Left => Align2::LEFT_BOTTOM,
                crate::doc::TextAlign::Center => Align2::CENTER_BOTTOM,
                crate::doc::TextAlign::Right => Align2::RIGHT_BOTTOM,
            };
            if obj.stroke.is_some() && stroke.a() > 0 && obj.width > 0.0 {
                let r = (obj.width * zoom * 0.5).clamp(0.75, 6.0);
                for k in 0..8 {
                    let ang = (k as f32) * std::f32::consts::TAU / 8.0;
                    let dp = Vec2::new(ang.cos() * r, ang.sin() * r);
                    painter.text(p + dp, text_align, text, font_id.clone(), stroke);
                }
            }
            let text_col = if let Some(fill_col) = fill {
                fill_col
            } else if obj.stroke.is_none() {
                Color32::BLACK
            } else {
                Color32::TRANSPARENT
            };
            let galley = painter.text(p, text_align, text, font_id, text_col);
            if obj.text_style.underline && !text.is_empty() {
                let y_line = galley.bottom() - (size * zoom * 0.08).max(1.0);
                let u_stroke = Stroke::new((size * zoom * 0.06).max(1.0), text_col);
                painter.line_segment(
                    [pos2(galley.left(), y_line), pos2(galley.right(), y_line)],
                    u_stroke,
                );
            }
        }
        Shape::Gradient {
            min,
            max,
            from,
            to,
            radial,
        } => {
            let a = to_screen(origin, zoom, *min);
            let b = to_screen(origin, zoom, *max);
            let r = Rect::from_min_max(a.min(b), a.max(b));
            if *radial {
                // Concentric circles must stay inside the object: without this clip a radial
                // gradient paints a disc over neighbouring objects and outside page bounds.
                let radial_painter = painter.with_clip_rect(r.intersect(painter.clip_rect()));
                // Fill the whole rect with the outer stop first; circles alone leave the
                // rectangle's corners unpainted and the page shows through them.
                radial_painter.rect_filled(r, 0.0, to.gamma_multiply(alpha));
                let steps = 24;
                let max_rad = r.width().min(r.height()) * 0.5;
                for i in (0..steps).rev() {
                    // t runs 1.0 → 0.0 so the outermost ring is exactly the outer stop and
                    // blends seamlessly into the rect fill (no visible disc edge).
                    let t = i as f32 / (steps - 1) as f32;
                    let radius = max_rad * (i + 1) as f32 / steps as f32;
                    let c = from.lerp_to_gamma(*to, t).gamma_multiply(alpha);
                    radial_painter.circle_filled(r.center(), radius, c);
                }
            } else {
                let steps = 48.max((r.height() as i32).min(128));
                for i in 0..steps {
                    let t = i as f32 / steps as f32;
                    let c = from.lerp_to_gamma(*to, t).gamma_multiply(alpha);
                    let y0 = r.top() + r.height() * t;
                    let y1 = r.top() + r.height() * ((i + 1) as f32 / steps as f32);
                    painter.rect_filled(
                        Rect::from_min_max(pos2(r.left(), y0), pos2(r.right(), y1 + 1.0)),
                        0.0,
                        c,
                    );
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                painter.rect_stroke(r, 0.0, Stroke::new(sw, stroke), egui::StrokeKind::Middle);
            }
        }
        Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } => {
            let dimensions = if pixel_size.x >= 1.0 && pixel_size.y >= 1.0 {
                *pixel_size
            } else {
                *size
            };
            let tex = FireCraft::bitmap_texture(&app.ctx, &mut app.textures, pixels, dimensions);
            if let Some(tex) = tex {
                let rect = Rect::from_min_size(
                    to_screen(origin, zoom, *at),
                    Vec2::new(size.x * zoom, size.y * zoom),
                );
                painter.image(
                    tex.id(),
                    rect,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::from_white_alpha((alpha * 255.0) as u8),
                );
            }
        }
        Shape::Slice {
            min,
            max,
            url,
            is_hotspot,
            ..
        } => {
            if !preview_mode && app.show_slices {
                let a = to_screen(origin, zoom, *min);
                let b = to_screen(origin, zoom, *max);
                let r = Rect::from_min_max(a.min(b), a.max(b));
                let overlay = if *is_hotspot {
                    app.palette.hotspot_overlay
                } else {
                    app.palette.slice_overlay
                };
                let border = if *is_hotspot {
                    Color32::from_rgb(0, 195, 255)
                } else {
                    Color32::from_rgb(0, 225, 110)
                };
                painter.rect_filled(r, 0.0, overlay);
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, border), egui::StrokeKind::Middle);
                if r.width() >= 40.0 && r.height() >= 18.0 {
                    let label = if url.is_empty() {
                        obj.name.as_str()
                    } else {
                        url.as_str()
                    };
                    let tab_font = FontId::proportional(9.5);
                    let label =
                        elide_to_width(painter, label, &tab_font, (r.width() - 12.0).max(24.0));
                    let galley = painter.layout_no_wrap(
                        label,
                        tab_font.clone(),
                        Color32::from_rgb(16, 24, 18),
                    );
                    let pill_w = (galley.size().x + 8.0).min(r.width() - 2.0);
                    let pill = Rect::from_min_size(
                        pos2(r.left() + 1.0, r.top() + 1.0),
                        Vec2::new(pill_w, 13.0),
                    );
                    let pill_bg = if *is_hotspot {
                        Color32::from_rgb(66, 184, 240)
                    } else {
                        Color32::from_rgb(98, 216, 90)
                    };
                    painter.rect_filled(pill, 0.0, pill_bg);
                    painter.galley(
                        pos2(pill.left() + 4.0, pill.top() + 1.5),
                        galley,
                        Color32::from_rgb(16, 24, 18),
                    );
                }
                if app.selected_layer == layer_index && app.is_selected(obj_index) {
                    let c = r.center();
                    painter.circle_filled(c, 5.5, Color32::WHITE);
                    painter.circle_stroke(c, 5.5, Stroke::new(1.0, Color32::from_rgb(24, 28, 32)));
                    painter.line_segment(
                        [pos2(c.x - 3.5, c.y), pos2(c.x + 3.5, c.y)],
                        Stroke::new(1.0, Color32::from_rgb(24, 28, 32)),
                    );
                    painter.line_segment(
                        [pos2(c.x, c.y - 3.5), pos2(c.x, c.y + 3.5)],
                        Stroke::new(1.0, Color32::from_rgb(24, 28, 32)),
                    );
                }
            }
        }
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
        } => {
            let a = to_screen(origin, zoom, *at);
            let s = Vec2::new(64.0 * scale.x * zoom, 64.0 * scale.y * zoom);
            let r = Rect::from_min_size(a, s);
            painter.rect_filled(r, 2.0, fill.unwrap_or(Color32::from_rgb(70, 130, 210)));
            painter.rect_stroke(
                r,
                2.0,
                Stroke::new(1.5, app.palette.accent),
                egui::StrokeKind::Middle,
            );
            painter.text(
                r.center(),
                Align2::CENTER_CENTER,
                format!("SYM #{}", symbol_id + 1),
                FontId::proportional(10.0),
                Color32::WHITE,
            );
        }
        Shape::Group { children } => {
            for (ci, ch) in children.iter().enumerate() {
                draw_obj(
                    painter,
                    app,
                    ch,
                    origin,
                    zoom,
                    alpha,
                    (layer_index, obj_index * 1000 + ci + 1),
                    preview_mode,
                );
            }
        }
    }

    // Draw Inner Bevel / Inner Shadow effects on top
    if let Some((lo, hi)) = obj.bounds() {
        let a = to_screen(origin, zoom, lo);
        let b = to_screen(origin, zoom, hi);
        let base_rect = Rect::from_min_max(a.min(b), a.max(b));
        for eff in &obj.effects {
            if !eff.is_enabled() {
                continue;
            }
            match eff {
                LiveEffect::InnerShadow {
                    distance,
                    blur,
                    color,
                    ..
                } => {
                    let band = ((*distance + *blur * 0.5) * zoom).clamp(1.0, base_rect.width().min(base_rect.height()) * 0.35);
                    let inset_c = color.gamma_multiply(alpha * 0.55);
                    match &obj.kind {
                        Shape::Ellipse { .. } => {
                            painter.circle_stroke(
                                base_rect.center(),
                                (base_rect.width().min(base_rect.height()) * 0.5 - band * 0.5).max(1.0),
                                Stroke::new(band, inset_c),
                            );
                        }
                        Shape::Rect { corner_radius, .. } => {
                            let cr = (*corner_radius * zoom).min(base_rect.width() * 0.5);
                            painter.rect_stroke(
                                base_rect.shrink(band * 0.5),
                                cr,
                                Stroke::new(band, inset_c),
                                egui::StrokeKind::Middle,
                            );
                        }
                        _ => {
                            painter.line_segment(
                                [base_rect.left_top(), base_rect.right_top()],
                                Stroke::new(band, inset_c),
                            );
                            painter.line_segment(
                                [base_rect.left_top(), base_rect.left_bottom()],
                                Stroke::new(band, inset_c),
                            );
                        }
                    }
                }
                LiveEffect::Glow {
                    radius,
                    color,
                    inner: true,
                    ..
                } => {
                    let bw = (*radius * zoom * 0.5).clamp(1.0, base_rect.width().min(base_rect.height()) * 0.3);
                    let glow_c = color.gamma_multiply(alpha * 0.45);
                    match &obj.kind {
                        Shape::Ellipse { .. } => {
                            painter.circle_stroke(
                                base_rect.center(),
                                (base_rect.width().min(base_rect.height()) * 0.5 - bw * 0.5).max(1.0),
                                Stroke::new(bw, glow_c),
                            );
                        }
                        Shape::Rect { corner_radius, .. } => {
                            let cr = (*corner_radius * zoom).min(base_rect.width() * 0.5);
                            painter.rect_stroke(
                                base_rect.shrink(bw * 0.5),
                                cr,
                                Stroke::new(bw, glow_c),
                                egui::StrokeKind::Middle,
                            );
                        }
                        _ => {
                            painter.rect_stroke(
                                base_rect.shrink(bw * 0.5),
                                0.0,
                                Stroke::new(bw, glow_c),
                                egui::StrokeKind::Middle,
                            );
                        }
                    }
                }
                LiveEffect::Bevel {
                    width,
                    highlight,
                    shadow,
                    ..
                } => {
                    let bw = (*width * zoom).max(1.0);
                    let hl = highlight.gamma_multiply(alpha);
                    let sh = shadow.gamma_multiply(alpha);
                    match &obj.kind {
                        Shape::Ellipse { .. } => {
                            let c = base_rect.center();
                            let rx = (base_rect.width() * 0.5 - bw * 0.5).max(1.0);
                            let ry = (base_rect.height() * 0.5 - bw * 0.5).max(1.0);
                            let segs = 24;
                            for i in 0..segs {
                                let t0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
                                let t1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
                                let p0 = pos2(c.x + rx * t0.cos(), c.y + ry * t0.sin());
                                let p1 = pos2(c.x + rx * t1.cos(), c.y + ry * t1.sin());
                                let mid = (t0 + t1) * 0.5;
                                let col = if mid.cos() + mid.sin() < 0.0 { hl } else { sh };
                                painter.line_segment([p0, p1], Stroke::new(bw, col));
                            }
                        }
                        Shape::Polygon {
                            center,
                            radius,
                            sides,
                            star_inner,
                            angle_rad,
                        } => {
                            let verts = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
                            for i in 0..verts.len() {
                                let v0 = to_screen(origin, zoom, verts[i]);
                                let v1 = to_screen(origin, zoom, verts[(i + 1) % verts.len()]);
                                let d = v1 - v0;
                                let col = if -d.y + d.x > 0.0 { hl } else { sh };
                                painter.line_segment([v0, v1], Stroke::new(bw, col));
                            }
                        }
                        _ => {
                            painter.line_segment([base_rect.left_top(), base_rect.right_top()], Stroke::new(bw, hl));
                            painter.line_segment([base_rect.left_top(), base_rect.left_bottom()], Stroke::new(bw, hl));
                            painter.line_segment([base_rect.left_bottom(), base_rect.right_bottom()], Stroke::new(bw, sh));
                            painter.line_segment([base_rect.right_top(), base_rect.right_bottom()], Stroke::new(bw, sh));
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Selection handles (8-point resize box for every selected object in `selected_set`)
    if !preview_mode
        && matches!(app.tool, Tool::Select | Tool::Scale)
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
    {
        if let Some((lo, hi)) = obj.bounds() {
            let a = to_screen(origin, zoom, lo);
            let b = to_screen(origin, zoom, hi);
            let sel = Rect::from_min_max(a.min(b), a.max(b));
            painter.rect_stroke(
                sel,
                0.0,
                Stroke::new(1.0, app.palette.selection),
                egui::StrokeKind::Middle,
            );
            for handle in selection_handles(sel) {
                let h_rect = Rect::from_center_size(handle, Vec2::splat(6.0));
                painter.rect_filled(h_rect, 0.0, Color32::WHITE);
                painter.rect_stroke(
                    h_rect,
                    0.0,
                    Stroke::new(1.2, app.palette.selection),
                    egui::StrokeKind::Middle,
                );
            }
        }
        if let Some((_, doc_h)) = auto_handle_for(obj) {
            let sh = to_screen(origin, zoom, doc_h);
            let r = 5.0;
            painter.add(egui::Shape::convex_polygon(
                vec![
                    pos2(sh.x, sh.y - r),
                    pos2(sh.x + r, sh.y),
                    pos2(sh.x, sh.y + r),
                    pos2(sh.x - r, sh.y),
                ],
                Color32::from_rgb(244, 178, 54),
                Stroke::new(1.2, Color32::from_rgb(32, 24, 12)),
            ));
        }
    }

    // Subselection tool: contour-hugging selection outline + draggable path/line anchor points
    if !preview_mode
        && app.tool == Tool::Subselect
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
    {
        match &obj.kind {
            Shape::Path {
                points,
                closed,
                handles,
            } => {
                let flat = crate::geometry::flatten_path(points, handles, *closed, 0.75);
                if flat.len() >= 2 {
                    let screen_pts: Vec<Pos2> =
                        flat.iter().map(|&p| to_screen(origin, zoom, p)).collect();
                    if *closed {
                        painter.add(egui::Shape::closed_line(
                            screen_pts,
                            Stroke::new(1.2, app.palette.selection),
                        ));
                    } else {
                        painter.add(egui::Shape::line(
                            screen_pts,
                            Stroke::new(1.2, app.palette.selection),
                        ));
                    }
                }
                for (node_idx, p) in points.iter().enumerate() {
                    let handle = handles.get(node_idx).copied().unwrap_or_default();
                    let sp = to_screen(origin, zoom, *p);
                    if app.selected_path_nodes.contains(&node_idx) {
                        for offset in [handle.incoming, handle.outgoing] {
                            if offset.length_sq() <= f32::EPSILON {
                                continue;
                            }
                            let control = to_screen(origin, zoom, *p + offset);
                            painter
                                .line_segment([sp, control], Stroke::new(1.0, app.palette.selection));
                            let hr = Rect::from_center_size(control, Vec2::splat(6.0));
                            painter.rect_filled(hr, 0.0, app.palette.panel);
                            painter.rect_stroke(
                                hr,
                                0.0,
                                Stroke::new(1.0, app.palette.selection),
                                egui::StrokeKind::Middle,
                            );
                        }
                    }
                    let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
                    let color = if app.selected_path_nodes.contains(&node_idx) {
                        app.palette.selection
                    } else {
                        Color32::WHITE
                    };
                    painter.rect_filled(nr, 1.0, color);
                    painter.rect_stroke(
                        nr,
                        1.0,
                        Stroke::new(1.2, app.palette.selection),
                        egui::StrokeKind::Middle,
                    );
                }
            }
            Shape::Line { a, b } => {
                let sa = to_screen(origin, zoom, *a);
                let sb = to_screen(origin, zoom, *b);
                painter.line_segment([sa, sb], Stroke::new(1.2, app.palette.selection));
                for (node_idx, sp) in [(0usize, sa), (1usize, sb)] {
                    let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
                    let color = if app.selected_path_nodes.contains(&node_idx) {
                        app.palette.selection
                    } else {
                        Color32::WHITE
                    };
                    painter.rect_filled(nr, 1.0, color);
                    painter.rect_stroke(
                        nr,
                        1.0,
                        Stroke::new(1.2, app.palette.selection),
                        egui::StrokeKind::Middle,
                    );
                }
            }
            _ => {
                if let Some((lo, hi)) = obj.bounds() {
                    let a = to_screen(origin, zoom, lo);
                    let b = to_screen(origin, zoom, hi);
                    let sel = Rect::from_min_max(a.min(b), a.max(b));
                    painter.rect_stroke(
                        sel,
                        0.0,
                        Stroke::new(1.0, app.palette.selection),
                        egui::StrokeKind::Middle,
                    );
                }
            }
        }
    }

    let active_grad = obj.gradient.or_else(|| match &obj.kind {
        Shape::Gradient { from, to, .. } => Some(GradientFill::new(*from, *to)),
        _ => None,
    });
    if !preview_mode
        && app.selected_layer == layer_index
        && app.is_selected(obj_index)
        && let Some(gradient) = active_grad
        && let Some((start, end)) = gradient_handle_points(obj, gradient)
    {
        let start_screen = to_screen(origin, zoom, start);
        let end_screen = to_screen(origin, zoom, end);
        painter.line_segment(
            [start_screen, end_screen],
            Stroke::new(2.0, Color32::BLACK.gamma_multiply(0.45)),
        );
        painter.line_segment(
            [start_screen, end_screen],
            Stroke::new(1.5, app.palette.accent),
        );
        for (point, color) in [(start_screen, gradient.start), (end_screen, gradient.end)] {
            painter.circle_filled(point, 6.0, Color32::WHITE);
            painter.circle_filled(point, 4.0, color);
            painter.circle_stroke(point, 6.0, Stroke::new(1.0, app.palette.text));
        }
    }
}

pub fn selection_handles(sel: Rect) -> [Pos2; 8] {
    [
        sel.left_top(),
        pos2(sel.center().x, sel.top()),
        sel.right_top(),
        pos2(sel.right(), sel.center().y),
        sel.right_bottom(),
        pos2(sel.center().x, sel.bottom()),
        sel.left_bottom(),
        pos2(sel.left(), sel.center().y),
    ]
}

pub fn auto_handle_for(obj: &Obj) -> Option<(usize, Vec2)> {
    if let Some(smart) = &obj.smart_shape {
        return Some((2, smart.handle_pos()));
    }
    match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            let x = lo.x + (*corner_radius).max(10.0).min((hi.x - lo.x) * 0.48);
            Some((0, Vec2::new(x, lo.y + 10.0)))
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let ang = *angle_rad + std::f32::consts::PI / (*sides).max(3) as f32;
            let r = *radius * *star_inner;
            Some((1, *center + Vec2::new(ang.cos(), ang.sin()) * r))
        }
        _ => None,
    }
}

#[path = "canvas/hit_test.rs"]
pub mod hit_test;
pub use hit_test::*;

pub fn tool_button(
    ui: &mut egui::Ui,
    icon: icons::Icon,
    active: bool,
    tip: &str,
) -> egui::Response {
    let size = egui::vec2(22.0, 22.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        let painter = ui.painter();
        if active {
            painter.rect_filled(rect, 0.0, ui.visuals().widgets.active.bg_fill);
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, ui.visuals().selection.stroke.color),
                egui::StrokeKind::Middle,
            );
        } else if response.hovered() {
            painter.rect_filled(rect, 0.0, ui.visuals().widgets.hovered.bg_fill);
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.0, ui.visuals().widgets.hovered.bg_stroke.color),
                egui::StrokeKind::Middle,
            );
        }
        let color = if active {
            Color32::WHITE
        } else {
            ui.visuals().text_color()
        };
        icons::draw(painter, rect, icon, color, 1.25);
    }
    response.on_hover_text(tip)
}

/// Bitmap texture identity follows pixel content, not a per-frame clone or mutable object slot.
pub type TextureCache = std::collections::HashMap<(u64, usize, usize), TextureHandle>;

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Document, Layer, Page, PathHandles};

    #[test]
    fn pen_preview_uses_the_last_anchor_outgoing_handle() {
        let nodes = [Vec2::ZERO, Vec2::new(100.0, 0.0)];
        let handles = [
            PathHandles::default(),
            PathHandles {
                incoming: Vec2::ZERO,
                outgoing: Vec2::new(0.0, 120.0),
            },
        ];

        let preview = pen_preview_points(&nodes, &handles, Some(Vec2::new(200.0, 0.0)), 0.25);

        assert!(
            preview.iter().any(|point| point.y > 20.0),
            "the live segment after a dragged tangent should curve before the next anchor is placed; got {preview:?}"
        );
    }

    fn app_with_objects(objects: Vec<Obj>) -> FireCraft {
        let mut app = FireCraft::new(None);
        let mut page = Page::new("Hit testing", 200.0, 200.0);
        page.layers = vec![Layer::new("Artwork"), Layer::web_layer()];
        page.layers[0].objects = objects;
        *app.doc_mut() = Document::new(200.0, 200.0);
        app.doc_mut().pages = vec![page];
        app.selected_layer = 0;
        app
    }

    fn rect(x0: f32, y0: f32, x1: f32, y1: f32) -> Obj {
        Obj::new(
            Shape::Rect {
                min: Vec2::new(x0, y0),
                max: Vec2::new(x1, y1),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::WHITE),
            None,
        )
    }

    fn render_bitmap_ids(app: &mut FireCraft) -> Vec<(Rect, egui::TextureId)> {
        let ctx = app.ctx.clone();
        let objects = app.doc().page().layers[0].objects.clone();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            for (index, object) in objects.iter().enumerate() {
                draw_obj(
                    ui.painter(),
                    app,
                    object,
                    Vec2::ZERO,
                    1.0,
                    1.0,
                    (0, index),
                    false,
                );
            }
        });
        let rendered = output
            .shapes
            .iter()
            .filter_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) => Some((mesh.calc_bounds(), mesh.texture_id)),
                _ => None,
            })
            .collect();
        output.textures_delta.clear();
        rendered
    }

    fn mesh_covers_point(mesh: &egui::Mesh, point: Pos2) -> bool {
        let cross = |a: Vec2, b: Vec2| a.x * b.y - a.y * b.x;
        let (triangles, _) = mesh.indices.as_chunks::<3>();
        triangles.iter().any(|&[a_index, b_index, c_index]| {
            let a = mesh.vertices[a_index as usize].pos;
            let b = mesh.vertices[b_index as usize].pos;
            let c = mesh.vertices[c_index as usize].pos;
            let ab = cross(b - a, point - a);
            let bc = cross(c - b, point - b);
            let ca = cross(a - c, point - c);
            (ab >= -0.001 && bc >= -0.001 && ca >= -0.001)
                || (ab <= 0.001 && bc <= 0.001 && ca <= 0.001)
        })
    }

    fn rendered_path_fill_mesh(object: Obj) -> egui::Mesh {
        let mut app = app_with_objects(vec![object.clone()]);
        let ctx = app.ctx.clone();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_obj(
                ui.painter(),
                &mut app,
                &object,
                Vec2::ZERO,
                1.0,
                1.0,
                (0, 0),
                false,
            );
        });
        let mesh = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) => Some(mesh.as_ref().clone()),
                _ => None,
            });
        output.textures_delta.clear();
        mesh.expect("closed paths with fills should render as a triangulated mesh")
    }

    fn concave_l_path(gradient: Option<GradientFill>) -> Obj {
        let mut object = Obj::new(
            Shape::Path {
                points: vec![
                    Vec2::new(10.0, 10.0),
                    Vec2::new(50.0, 10.0),
                    Vec2::new(50.0, 20.0),
                    Vec2::new(20.0, 20.0),
                    Vec2::new(20.0, 50.0),
                    Vec2::new(10.0, 50.0),
                ],
                closed: true,
                handles: vec![],
            },
            Some(Color32::from_rgb(230, 110, 30)),
            Some(Color32::BLACK),
        );
        object.gradient = gradient;
        object
    }

    #[test]
    fn concave_closed_path_solid_fill_leaves_the_notch_unpainted() {
        let mesh = rendered_path_fill_mesh(concave_l_path(None));
        assert!(mesh_covers_point(&mesh, pos2(15.0, 15.0)));
        assert!(
            !mesh_covers_point(&mesh, pos2(40.0, 40.0)),
            "the concave notch must remain transparent instead of being filled by a convex hull"
        );
    }

    #[test]
    fn concave_closed_path_gradient_leaves_the_notch_unpainted() {
        let gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
        let mesh = rendered_path_fill_mesh(concave_l_path(Some(gradient)));
        assert!(mesh_covers_point(&mesh, pos2(15.0, 15.0)));
        assert!(
            !mesh_covers_point(&mesh, pos2(40.0, 40.0)),
            "gradient triangles must follow the path contour and leave its notch transparent"
        );
    }

    #[test]
    fn concave_closed_path_hit_testing_ignores_the_empty_notch() {
        let app = app_with_objects(vec![concave_l_path(None)]);
        assert_eq!(hit_test(&app, Vec2::new(15.0, 15.0)), Some((0, 0)));
        assert_eq!(
            hit_test(&app, Vec2::new(40.0, 40.0)),
            None,
            "path hit testing must respect the contour instead of its rectangular bounds"
        );
    }

    #[test]
    fn coordinate_conversion_and_resize_handle_order_are_stable() {
        assert_eq!(
            to_screen(Vec2::new(10.0, 20.0), 2.0, Vec2::new(3.0, 4.0)),
            pos2(16.0, 28.0)
        );
        let handles = selection_handles(Rect::from_min_max(pos2(0.0, 0.0), pos2(20.0, 10.0)));
        assert_eq!(
            handles,
            [
                pos2(0.0, 0.0),
                pos2(10.0, 0.0),
                pos2(20.0, 0.0),
                pos2(20.0, 5.0),
                pos2(20.0, 10.0),
                pos2(10.0, 10.0),
                pos2(0.0, 10.0),
                pos2(0.0, 5.0),
            ]
        );
    }

    #[test]
    fn auto_shape_handles_are_specific_to_rectangles_and_polygons() {
        let rectangle = rect(10.0, 20.0, 110.0, 80.0);
        let (kind, point) = auto_handle_for(&rectangle).unwrap();
        assert_eq!(kind, 0);
        assert_eq!(point, Vec2::new(20.0, 30.0));

        let star = Obj::new(
            Shape::Polygon {
                center: Vec2::new(50.0, 50.0),
                radius: 20.0,
                sides: 5,
                star_inner: 0.5,
                angle_rad: 0.0,
            },
            None,
            None,
        );
        let (kind, point) = auto_handle_for(&star).unwrap();
        assert_eq!(kind, 1);
        assert!((point - Vec2::new(50.0, 50.0) - Vec2::new(0.5, 0.0) * 20.0).length() > 0.0);
        assert_eq!(
            auto_handle_for(&Obj::new(
                Shape::Line {
                    a: Vec2::ZERO,
                    b: Vec2::splat(1.0),
                },
                None,
                None
            )),
            None
        );
    }

    #[test]
    fn selected_star_uses_a_seamless_fill_mesh_without_transform_box_in_shape_tool() {
        let mut app = app_with_objects(vec![Obj::new(
            Shape::Polygon {
                center: Vec2::new(50.0, 50.0),
                radius: 30.0,
                sides: 5,
                star_inner: 0.45,
                angle_rad: 0.0,
            },
            Some(Color32::from_rgb(240, 120, 30)),
            None,
        )]);
        app.selected = Some(0);
        app.tool = Tool::Star;
        let star = app.doc().page().layers[0].objects[0].clone();
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_obj(
                ui.painter(),
                &mut app,
                &star,
                Vec2::ZERO,
                1.0,
                1.0,
                (0, 0),
                false,
            );
        });
        assert!(
            output
                .shapes
                .iter()
                .any(|clipped| matches!(clipped.shape, egui::Shape::Mesh(_))),
            "concave star fill must use one shared-edge triangle mesh"
        );
        assert!(
            output.shapes.iter().all(|clipped| !matches!(
                clipped.shape,
                egui::Shape::Rect(_) | egui::Shape::Circle(_)
            )),
            "drawing with the Star tool should not leave a selection box or handles"
        );
        output.textures_delta.clear();
    }

    #[test]
    fn gradient_fill_mesh_uses_its_editable_axis_endpoints() {
        let mut object = rect(0.0, 0.0, 100.0, 80.0);
        let mut gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
        gradient.start_pos = Vec2::new(0.0, 0.5);
        gradient.end_pos = Vec2::new(1.0, 0.5);
        object.gradient = Some(gradient);
        let mut app = app_with_objects(vec![object.clone()]);
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(egui::RawInput::default(), |ui| {
            draw_obj(
                ui.painter(),
                &mut app,
                &object,
                Vec2::ZERO,
                1.0,
                1.0,
                (0, 0),
                false,
            );
        });
        let mesh = output
            .shapes
            .iter()
            .find_map(|clipped| match &clipped.shape {
                egui::Shape::Mesh(mesh) => Some(mesh),
                _ => None,
            })
            .expect("gradient fills render through a colored mesh");
        let left = mesh
            .vertices
            .iter()
            .min_by(|a, b| a.pos.x.total_cmp(&b.pos.x))
            .unwrap();
        let right = mesh
            .vertices
            .iter()
            .max_by(|a, b| a.pos.x.total_cmp(&b.pos.x))
            .unwrap();
        assert_eq!(left.color, Color32::BLACK);
        assert_eq!(right.color, Color32::WHITE);
        assert!(
            mesh.vertices.len() >= 5,
            "rounded rectangle adds corner samples"
        );
        output.textures_delta.clear();
    }

    #[test]
    fn bitmap_rendering_keeps_each_image_texture_after_hotkey_reorder() {
        let bitmap = |at: Vec2, rgba: [u8; 4]| {
            Obj::new(
                Shape::Bitmap {
                    at,
                    pixels: rgba.to_vec().into(),
                    size: Vec2::splat(10.0),
                    pixel_size: Vec2::splat(1.0),
                },
                None,
                None,
            )
        };
        let mut app = app_with_objects(vec![
            bitmap(Vec2::new(5.0, 10.0), [255, 0, 0, 255]),
            bitmap(Vec2::new(40.0, 10.0), [0, 0, 255, 255]),
        ]);

        let before = render_bitmap_ids(&mut app);
        assert_eq!(before.len(), 2, "both bitmap objects should render");
        let red_texture = before
            .iter()
            .find(|(bounds, _)| bounds.min.x == 5.0)
            .expect("red bitmap should render at its original position")
            .1;
        let blue_texture = before
            .iter()
            .find(|(bounds, _)| bounds.min.x == 40.0)
            .expect("blue bitmap should render at its original position")
            .1;
        assert_ne!(red_texture, blue_texture);

        app.select_single(Some(0));
        app.reorder_selected_step(true);
        let after = render_bitmap_ids(&mut app);
        assert_eq!(
            after.len(),
            2,
            "both reordered bitmap objects should render"
        );
        assert_eq!(
            after
                .iter()
                .find(|(bounds, _)| bounds.min.x == 5.0)
                .expect("red bitmap should remain at its original position")
                .1,
            red_texture,
            "the red image must retain its texture after its object index changes"
        );
        assert_eq!(
            after
                .iter()
                .find(|(bounds, _)| bounds.min.x == 40.0)
                .expect("blue bitmap should remain at its original position")
                .1,
            blue_texture,
            "the blue image must retain its texture after its object index changes"
        );
    }

    #[test]
    fn bitmap_texture_identity_survives_duplicate_undo_redo_and_delete_add() {
        let bitmap = |at: Vec2, rgba: [u8; 4]| {
            Obj::new(
                Shape::Bitmap {
                    at,
                    pixels: rgba.to_vec().into(),
                    size: Vec2::splat(10.0),
                    pixel_size: Vec2::splat(1.0),
                },
                None,
                None,
            )
        };
        let mut app = app_with_objects(vec![
            bitmap(Vec2::new(5.0, 10.0), [255, 0, 0, 255]),
            bitmap(Vec2::new(40.0, 10.0), [0, 0, 255, 255]),
        ]);

        let initial = render_bitmap_ids(&mut app);
        let red = initial
            .iter()
            .find(|(bounds, _)| bounds.min.x == 5.0)
            .expect("red bitmap should render")
            .1;
        let blue = initial
            .iter()
            .find(|(bounds, _)| bounds.min.x == 40.0)
            .expect("blue bitmap should render")
            .1;
        assert_ne!(red, blue);

        app.select_single(Some(0));
        app.duplicate_selected();
        let duplicated = render_bitmap_ids(&mut app);
        assert_eq!(duplicated.len(), 3);
        assert_eq!(
            duplicated
                .iter()
                .find(|(bounds, _)| bounds.min.x == 19.0)
                .expect("duplicate should render at its translated position")
                .1,
            red,
            "a cloned bitmap should share the texture for identical pixel content"
        );
        assert_eq!(
            duplicated
                .iter()
                .find(|(bounds, _)| bounds.min.x == 40.0)
                .expect("blue bitmap should remain rendered")
                .1,
            blue
        );

        app.undo_action();
        let undone = render_bitmap_ids(&mut app);
        assert_eq!(undone.len(), 2, "undo should remove the duplicate");
        assert_ne!(
            undone
                .iter()
                .find(|(bounds, _)| bounds.min.x == 5.0)
                .expect("red bitmap should be restored")
                .1,
            undone
                .iter()
                .find(|(bounds, _)| bounds.min.x == 40.0)
                .expect("blue bitmap should be restored")
                .1
        );

        app.redo_action();
        let redone = render_bitmap_ids(&mut app);
        assert_eq!(redone.len(), 3, "redo should restore the duplicate");
        assert_eq!(
            redone
                .iter()
                .find(|(bounds, _)| bounds.min.x == 5.0)
                .expect("original red bitmap should return")
                .1,
            redone
                .iter()
                .find(|(bounds, _)| bounds.min.x == 19.0)
                .expect("duplicated red bitmap should return")
                .1,
            "redo must restore the same source pixels for both red objects"
        );

        app.select_single(Some(0));
        app.delete_selected();
        app.push_object(bitmap(Vec2::new(80.0, 10.0), [0, 255, 0, 255]));
        let replaced = render_bitmap_ids(&mut app);
        assert_eq!(replaced.len(), 3);
        assert_eq!(
            replaced
                .iter()
                .find(|(bounds, _)| bounds.min.x == 80.0)
                .expect("new green bitmap should render")
                .1,
            FireCraft::bitmap_texture(
                &app.ctx,
                &mut app.textures,
                &[0, 255, 0, 255],
                Vec2::splat(1.0),
            )
            .expect("green texture should be cacheable")
            .id(),
            "adding a new bitmap after deletion must render its own pixels"
        );
    }

    #[test]
    fn flattening_bitmaps_creates_a_new_rendered_texture_for_the_composite_pixels() {
        let bitmap = |at: Vec2, rgba: [u8; 4]| {
            Obj::new(
                Shape::Bitmap {
                    at,
                    pixels: rgba.to_vec().into(),
                    size: Vec2::splat(10.0),
                    pixel_size: Vec2::splat(1.0),
                },
                None,
                None,
            )
        };
        let mut app = app_with_objects(vec![
            bitmap(Vec2::new(5.0, 10.0), [255, 0, 0, 255]),
            bitmap(Vec2::new(40.0, 10.0), [0, 0, 255, 255]),
        ]);
        app.selected = Some(1);
        app.selected_set = vec![0, 1];

        let source_textures = render_bitmap_ids(&mut app);
        assert_eq!(source_textures.len(), 2);
        app.flatten_selected_to_bitmap();

        let objects = &app.doc().page().layers[0].objects;
        assert_eq!(objects.len(), 1, "flatten should replace selected bitmaps");
        let (pixels, pixel_size, at) = match &objects[0].kind {
            Shape::Bitmap {
                pixels,
                pixel_size,
                at,
                ..
            } => (pixels.clone(), *pixel_size, *at),
            _ => panic!("flattened selection should be a bitmap"),
        };
        let flattened_texture = render_bitmap_ids(&mut app);
        assert_eq!(flattened_texture.len(), 1, "composite bitmap should render");
        assert_eq!(flattened_texture[0].0.min.x, at.x);
        let expected_texture =
            FireCraft::bitmap_texture(&app.ctx, &mut app.textures, &pixels, pixel_size)
                .expect("flattened pixel data should produce a texture")
                .id();
        assert_eq!(
            flattened_texture[0].1, expected_texture,
            "the renderer must upload the flattened document pixels"
        );
        assert!(
            source_textures
                .iter()
                .all(|(_, source)| *source != flattened_texture[0].1),
            "the composite must not reuse either source image texture"
        );
    }

    #[test]
    fn hit_testing_obeys_topmost_order_visibility_locks_and_web_layer_toggle() {
        let mut back = rect(0.0, 0.0, 50.0, 50.0);
        back.name = "back".into();
        let mut top = rect(10.0, 10.0, 40.0, 40.0);
        top.name = "top".into();
        let mut app = app_with_objects(vec![back, top]);
        assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), Some((0, 1)));
        app.doc_mut().page_mut().layers[0].objects[1].visible = false;
        assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), Some((0, 0)));
        app.doc_mut().page_mut().layers[0].objects[0].locked = true;
        assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), None);

        let mut web = rect(0.0, 0.0, 50.0, 50.0);
        web.visible = true;
        app.doc_mut().page_mut().layers[1].objects.push(web);
        app.show_slices = false;
        assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), None);
        app.show_slices = true;
        assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), Some((1, 0)));
        app.doc_mut().page_mut().layers[1].locked = true;
        assert_eq!(hit_test(&app, Vec2::new(20.0, 20.0)), None);
    }

    #[test]
    fn hit_testing_covers_shape_geometry_and_nested_groups() {
        let cases = [
            (
                Shape::Ellipse {
                    center: Vec2::new(20.0, 20.0),
                    radius: Vec2::splat(10.0),
                    filled: true,
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Polygon {
                    center: Vec2::new(20.0, 20.0),
                    radius: 10.0,
                    sides: 5,
                    star_inner: 1.0,
                    angle_rad: 0.0,
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Line {
                    a: Vec2::new(0.0, 20.0),
                    b: Vec2::new(40.0, 20.0),
                },
                Vec2::new(20.0, 24.0),
            ),
            (
                Shape::Path {
                    points: vec![Vec2::new(0.0, 20.0), Vec2::new(40.0, 20.0)],
                    closed: false,
                    handles: vec![],
                },
                Vec2::new(20.0, 24.0),
            ),
            (
                Shape::Text {
                    at: Vec2::new(10.0, 30.0),
                    text: "abc".into(),
                    size: 12.0,
                    bold: false,
                    italic: false,
                    font_family: "sans-serif".into(),
                },
                Vec2::new(11.0, 25.0),
            ),
            (
                Shape::Bitmap {
                    at: Vec2::new(10.0, 10.0),
                    pixels: vec![].into(),
                    size: Vec2::splat(20.0),
                    pixel_size: Vec2::splat(20.0),
                },
                Vec2::new(15.0, 15.0),
            ),
            (
                Shape::SymbolInstance {
                    symbol_id: 0,
                    at: Vec2::new(10.0, 10.0),
                    scale: Vec2::splat(0.5),
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Gradient {
                    min: Vec2::new(10.0, 10.0),
                    max: Vec2::new(30.0, 30.0),
                    from: Color32::BLACK,
                    to: Color32::WHITE,
                    radial: false,
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Slice {
                    min: Vec2::new(10.0, 10.0),
                    max: Vec2::new(30.0, 30.0),
                    url: String::new(),
                    alt: String::new(),
                    target: String::new(),
                    format: String::new(),
                    is_hotspot: false,
                    hotspot_shape: crate::doc::HotspotShape::Rectangle,
                    behaviors: Vec::new(),
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Group {
                    children: vec![rect(10.0, 10.0, 30.0, 30.0)],
                },
                Vec2::new(20.0, 20.0),
            ),
        ];
        for (shape, point) in cases {
            let app = app_with_objects(vec![Obj::new(shape, None, None)]);
            assert_eq!(hit_test(&app, point), Some((0, 0)));
            assert_eq!(hit_test(&app, Vec2::new(190.0, 190.0)), None);
        }

        let closed_path = Obj::new(
            Shape::Path {
                points: vec![
                    Vec2::new(10.0, 10.0),
                    Vec2::new(30.0, 30.0),
                    Vec2::new(10.0, 30.0),
                ],
                closed: true,
                handles: vec![],
            },
            None,
            None,
        );
        let app = app_with_objects(vec![closed_path]);
        assert_eq!(hit_test(&app, Vec2::new(15.0, 25.0)), Some((0, 0)));
    }

    #[test]
    fn selected_object_resize_and_auto_shape_handles_use_zoom_adjusted_tolerance() {
        let mut app = app_with_objects(vec![rect(10.0, 10.0, 50.0, 50.0)]);
        app.selected = Some(0);
        app.doc_mut().zoom = 1.0;
        assert_eq!(hit_test_handle(&app, Vec2::new(10.0, 10.0)), Some(0));
        assert_eq!(hit_test_handle(&app, Vec2::new(100.0, 100.0)), None);
        assert_eq!(hit_test_auto_handle(&app, Vec2::new(20.0, 20.0)), Some(0));
        assert_eq!(hit_test_auto_handle(&app, Vec2::new(100.0, 100.0)), None);
        app.selected = None;
        assert_eq!(hit_test_handle(&app, Vec2::new(10.0, 10.0)), None);
        assert_eq!(hit_test_auto_handle(&app, Vec2::new(20.0, 20.0)), None);
    }

    #[test]
    fn hit_test_handles_degenerate_and_reversed_geometry_boundaries() {
        let shapes = [
            (
                Shape::Rect {
                    min: Vec2::new(30.0, 30.0),
                    max: Vec2::new(10.0, 10.0),
                    corner_radius: 0.0,
                    filled: true,
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Ellipse {
                    center: Vec2::new(20.0, 20.0),
                    radius: Vec2::ZERO,
                    filled: true,
                },
                Vec2::new(20.0, 20.0),
            ),
            (
                Shape::Line {
                    a: Vec2::new(20.0, 20.0),
                    b: Vec2::new(20.0, 20.0),
                },
                Vec2::new(24.0, 20.0),
            ),
            (
                Shape::Path {
                    points: vec![
                        Vec2::new(20.0, 20.0),
                        Vec2::new(20.0, 20.0),
                        Vec2::new(40.0, 20.0),
                    ],
                    closed: false,
                    handles: vec![],
                },
                Vec2::new(30.0, 20.0),
            ),
        ];
        for (shape, point) in shapes {
            let app = app_with_objects(vec![Obj::new(shape, None, None)]);
            assert_eq!(hit_test(&app, point), Some((0, 0)));
        }

        let app = app_with_objects(vec![Obj::new(
            Shape::Path {
                points: vec![Vec2::ZERO],
                closed: false,
                handles: vec![],
            },
            None,
            None,
        )]);
        assert_eq!(hit_test(&app, Vec2::ZERO), None);
    }

    #[test]
    fn canvas_paint_primitives_cover_grid_guides_rulers_and_gradient_edges() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        app.doc_mut().page_mut().guides_h = vec![10.0, 1_000.0];
        app.doc_mut().page_mut().guides_v = vec![20.0, -1_000.0];
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 240.0))),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let rect = ui.max_rect();
            let painter = ui.painter().clone();
            draw_checkerboard(&painter, rect);
            draw_grid(&painter, rect, Vec2::ZERO, 1.0, 20.0, Color32::GRAY);
            // A sub-8px screen grid is intentionally suppressed.
            draw_grid(&painter, rect, Vec2::ZERO, 0.1, 20.0, Color32::GRAY);
            draw_guides(&painter, rect, Vec2::ZERO, 1.0, &app);
            draw_rulers(
                &painter,
                rect,
                Vec2::ZERO,
                1.0,
                app.palette,
                crate::app::RulerUnit::Pixels,
                96.0,
            );
            draw_dotted_rect(
                &painter,
                Rect::from_min_max(pos2(20.0, 20.0), pos2(80.0, 80.0)),
                Stroke::new(1.0, Color32::WHITE),
                5.0,
                3.0,
            );
            let gradient = GradientFill::new(Color32::BLACK, Color32::WHITE);
            paint_gradient(
                &painter,
                Rect::from_min_max(pos2(100.0, 20.0), pos2(150.0, 80.0)),
                gradient,
                0.8,
                |p, color| {
                    p.rect_filled(
                        Rect::from_min_max(pos2(100.0, 20.0), pos2(150.0, 80.0)),
                        0.0,
                        color,
                    );
                },
            );
            // Very short gradients take the single-stop path rather than generating bands.
            paint_gradient(
                &painter,
                Rect::from_min_max(pos2(160.0, 20.0), pos2(180.0, 20.2)),
                gradient,
                1.0,
                |p, color| {
                    p.rect_filled(
                        Rect::from_min_size(pos2(160.0, 20.0), Vec2::new(20.0, 1.0)),
                        0.0,
                        color,
                    );
                },
            );
            fill_polygon(
                &painter,
                &[pos2(200.0, 20.0), pos2(240.0, 20.0), pos2(220.0, 60.0)],
                1.0,
                pos2(220.0, 40.0),
                Color32::RED,
            );
            fill_polygon(
                &painter,
                &[pos2(250.0, 20.0), pos2(290.0, 20.0), pos2(270.0, 60.0)],
                0.5,
                pos2(270.0, 40.0),
                Color32::BLUE,
            );
        });
        assert!(
            output.shapes.len() > 100,
            "expected overlays and gradient bands to paint"
        );
        output.textures_delta.clear();
    }

    #[test]
    fn preview_badge_elides_to_the_available_canvas_width() {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(220.0, 80.0))),
                ..Default::default()
            },
            |ui| {
                let font = FontId::proportional(11.0);
                let badge = elide_to_width(
                    ui.painter(),
                    "Preview: PNG · ~12345678901234567890 KB",
                    &font,
                    60.0,
                );
                let width = ui
                    .painter()
                    .layout_no_wrap(badge.clone(), font, Color32::WHITE)
                    .size()
                    .x;
                assert!(width <= 60.0);
                assert!(badge.ends_with('…'));
            },
        );
        output.textures_delta.clear();
    }
}
