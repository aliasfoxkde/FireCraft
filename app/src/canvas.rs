//! The canvas viewport: page rendering, checkerboard transparency, live effects,
//! web slices & hotspots, 8-handle transform boxes, subselection nodes, rulers, grid and guides.

use crate::app::{CanvasViewMode, DragKind, FireCraft, PreviewOverlayMode, Tool};
use crate::constants;
use crate::doc::{Obj, Shape};
use crate::geometry::{point_in_polygon, triangulate_simple_polygon};
use crate::icons;
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, TextureHandle, Vec2, pos2,
};
use render::{gradient_handle_points, paint_solid_mesh, to_screen};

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

    let ruler_size = ruler_thickness(app, rect.width());
    let content_rect = if app.show_rulers {
        Rect::from_min_max(
            pos2(
                (rect.left() + ruler_size).min(rect.right()),
                (rect.top() + ruler_size).min(rect.bottom()),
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
    let origin: Vec2 = (content_rect.center() - page_size / 2.0 + viewport_offset).to_vec2();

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
                app.grid_subdivisions,
                app.palette.stroke,
            );
        }
    }
    if app.show_guides && app.view_mode == CanvasViewMode::Original {
        draw_guides(&painter, content_rect, origin, zoom, app);
    }
    if app.view_mode == CanvasViewMode::Original && !app.smart_guides_lines.is_empty() {
        draw_smart_guides(&painter, content_rect, origin, zoom, app);
    }
    for (vp_rect, badge_label) in &badges {
        paint_viewport_badge(&painter, *vp_rect, badge_label);
    }
    draw_preview_overlay(ui, &painter, app, content_rect);
    let drag_shape_id = egui::Id::unique("dragging_auto_shape");
    if let Some(drag_kind) = ui
        .ctx()
        .data(|d| d.get_temp::<crate::doc::AutoShapeKind>(drag_shape_id))
    {
        if let Some(ptr) = ui.ctx().pointer_latest_pos() {
            let badge_rect =
                Rect::from_min_size(ptr + Vec2::new(12.0, 12.0), Vec2::new(128.0, 24.0));
            ui.ctx()
                .layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::unique("auto_shape_drag_ghost"),
                ))
                .rect_filled(badge_rect, 4.0, app.palette.panel_alt);
            ui.ctx()
                .layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::unique("auto_shape_drag_ghost"),
                ))
                .rect_stroke(
                    badge_rect,
                    4.0,
                    Stroke::new(1.0, app.palette.accent),
                    egui::StrokeKind::Inside,
                );
            ui.ctx()
                .layer_painter(egui::LayerId::new(
                    egui::Order::Tooltip,
                    egui::Id::unique("auto_shape_drag_ghost"),
                ))
                .text(
                    badge_rect.center(),
                    egui::Align2::CENTER_CENTER,
                    format!("Drop {}", drag_kind.label()),
                    FontId::proportional(11.0),
                    app.palette.text,
                );
            if !ui.input(|i| i.pointer.any_down()) {
                if content_rect.contains(ptr) {
                    let doc_pt = (ptr - origin) / zoom.max(0.01);
                    app.insert_auto_shape_at(drag_kind, Vec2::new(doc_pt.x, doc_pt.y));
                }
                ui.ctx()
                    .data_mut(|d| d.remove::<crate::doc::AutoShapeKind>(drag_shape_id));
            }
        } else if !ui.input(|i| i.pointer.any_down()) {
            ui.ctx()
                .data_mut(|d| d.remove::<crate::doc::AutoShapeKind>(drag_shape_id));
        }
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
            ruler_size,
        );
        let corner = Rect::from_min_size(rect.min, Vec2::splat(ruler_size));
        let corner_resp = ui
            .interact(
                corner,
                ui.make_persistent_id("ruler_unit_corner"),
                Sense::click(),
            )
            .on_hover_text("Click to cycle Ruler Units (px / in / cm / mm)");
        corner_resp
            .widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Ruler units"));
        if corner_resp.clicked() {
            let all = crate::app::RulerUnit::ALL;
            let cur = all.iter().position(|&u| u == app.ruler_unit).unwrap_or(0);
            app.ruler_unit = all[(cur + 1) % all.len()];
            app.status = format!("Ruler units: {}", app.ruler_unit.label());
        }
    }

    let guide_consumed = if app.view_mode == CanvasViewMode::Original {
        handle_ruler_and_guide_interactions(
            ui,
            &painter,
            rect,
            content_rect,
            origin,
            zoom,
            ruler_size,
            app,
        )
    } else {
        false
    };
    if guide_consumed {
        return;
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
    let preview_blocking_rects = if app.show_canvas_preview {
        let base_w = 240.0_f32.min(content_rect.width() * 0.4);
        let base_h = 150.0_f32.min(content_rect.height() * 0.4);
        if base_w >= 60.0 && base_h >= 40.0 {
            vec![
                preview_box_rect(content_rect, base_w, base_h, false),
                preview_box_rect(content_rect, base_w, base_h, true),
            ]
        } else {
            Vec::new()
        }
    } else {
        Vec::new()
    };
    let press_origin_over_canvas = press_origin
        .map(|o| {
            rect.contains(o)
                && !floating_rects.iter().any(|r| r.contains(o))
                && !preview_blocking_rects.iter().any(|r| r.contains(o))
                && !press_above_canvas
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
    // Releasing outside the canvas (over a dock, a dialog or another
    // window) must still end an active gesture. Otherwise the stale drag is
    // cancelled later, restoring the pre-drag snapshot as if the move or
    // resize never happened.
    if released && app.drag.is_some() && !over_canvas {
        let pos = app.drag.as_ref().map(|d| d.current).unwrap_or_default();
        if app.tool == Tool::Path {
            app.pen_end_active_handle_drag();
        } else {
            app.on_pointer_up(pos, shift);
        }
    }
    let mut cursor_overlay = None;
    if over_canvas {
        // Match render_viewport: always map pointer coordinates inside
        // `content_rect` (inset by the 22px rulers when shown), not outer `rect`,
        // otherwise every canvas hit-test is offset by (-11px, -11px).
        let pointer_pane_rect = match app.view_mode {
            CanvasViewMode::TwoUp => {
                let half_w = content_rect.width() * 0.5;
                if pointer_pos.x >= content_rect.min.x + half_w {
                    Rect::from_min_size(
                        pos2(content_rect.min.x + half_w + 1.0, content_rect.min.y),
                        Vec2::new(half_w - 1.0, content_rect.height()),
                    )
                } else {
                    Rect::from_min_size(
                        content_rect.min,
                        Vec2::new(half_w - 1.0, content_rect.height()),
                    )
                }
            }
            CanvasViewMode::FourUp => {
                let half_w = content_rect.width() * 0.5;
                let half_h = content_rect.height() * 0.5;
                let right = pointer_pos.x >= content_rect.min.x + half_w;
                let bottom = pointer_pos.y >= content_rect.min.y + half_h;
                match (right, bottom) {
                    (false, false) => {
                        Rect::from_min_size(content_rect.min, Vec2::new(half_w - 1.0, half_h - 1.0))
                    }
                    (true, false) => Rect::from_min_size(
                        pos2(content_rect.min.x + half_w + 1.0, content_rect.min.y),
                        Vec2::new(half_w - 1.0, half_h - 1.0),
                    ),
                    (false, true) => Rect::from_min_size(
                        pos2(content_rect.min.x, content_rect.min.y + half_h + 1.0),
                        Vec2::new(half_w - 1.0, half_h - 1.0),
                    ),
                    (true, true) => Rect::from_min_size(
                        pos2(
                            content_rect.min.x + half_w + 1.0,
                            content_rect.min.y + half_h + 1.0,
                        ),
                        Vec2::new(half_w - 1.0, half_h - 1.0),
                    ),
                }
            }
            CanvasViewMode::Original | CanvasViewMode::Preview => content_rect,
        };
        let pointer_origin: Vec2 =
            (pointer_pane_rect.center() - page_size / 2.0 + viewport_offset).to_vec2();
        let doc_pos: Vec2 = (pointer_pos - pointer_origin.to_pos2()) / zoom;
        app.cursor_doc_pos = Some(doc_pos);
        ui.ctx().set_cursor_image(None);

        let hand_mode_active =
            app.tool == Tool::Hand || middle_down || space_down || app.alt_hand_pan;
        if hand_mode_active {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        } else if app.drag.as_ref().is_some_and(|d| {
            matches!(
                d.kind,
                DragKind::GradientStart
                    | DragKind::GradientEnd
                    | DragKind::GradientBar
                    | DragKind::Rotate
            )
        }) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grabbing);
            if app
                .drag
                .as_ref()
                .is_some_and(|drag| drag.kind == DragKind::Rotate)
            {
                cursor_overlay = Some(crate::cursor::CursorOverlay::Rotate);
            }
        } else if let Some(h) = app.drag.as_ref().and_then(|d| match d.kind {
            DragKind::Resize(idx) => Some(idx),
            _ => None,
        }) {
            ui.ctx().set_cursor_icon(resize_handle_cursor(h));
            cursor_overlay = Some(crate::cursor::CursorOverlay::Resize(h));
        } else if (matches!(
            app.tool,
            Tool::Select | Tool::Scale | Tool::Subselect | Tool::Gradient
        ) && hit_test_gradient_handle(app, doc_pos).is_some())
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Grab);
        } else if matches!(app.tool, Tool::Select | Tool::Scale | Tool::Mirror)
            && hit_test_rotate_handle(app, doc_pos)
        {
            #[cfg(not(target_arch = "wasm32"))]
            ui.ctx()
                .set_cursor_image(Some(crate::cursor::rotation_image()));
            #[cfg(target_arch = "wasm32")]
            {
                ui.ctx().set_cursor_image(None);
                cursor_overlay = Some(crate::cursor::CursorOverlay::Rotate);
            }
        } else if matches!(app.tool, Tool::Select | Tool::Scale | Tool::Mirror)
            && let Some(h) = hit_test_handle(app, doc_pos)
        {
            ui.ctx().set_cursor_icon(resize_handle_cursor(h));
        } else if (matches!(app.tool, Tool::Select | Tool::Scale | Tool::Mirror)
            && hit_test_auto_handle(app, doc_pos).is_some())
            || hit_test_slice_behavior_handle(app, doc_pos)
        {
            ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
        } else if app.tool == Tool::Select {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Default);
        } else if app.tool == Tool::Subselect {
            #[cfg(not(target_arch = "wasm32"))]
            ui.ctx().set_cursor_image(crate::cursor::image(app.tool));
            #[cfg(target_arch = "wasm32")]
            {
                ui.ctx().set_cursor_image(None);
                cursor_overlay = Some(crate::cursor::CursorOverlay::Subselect);
            }
        } else if matches!(
            app.tool,
            Tool::Path
                | Tool::Marquee
                | Tool::OvalMarquee
                | Tool::Lasso
                | Tool::PolygonLasso
                | Tool::Wand
                | Tool::Crop
                | Tool::Picker
                | Tool::Fill
        ) {
            ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
        } else if app.tool == Tool::Stamp {
            // Crosshair while picking the clone source, then a paint cursor.
            ui.ctx().set_cursor_icon(if app.stamp_source.is_some() {
                egui::CursorIcon::Default
            } else {
                egui::CursorIcon::Crosshair
            });
        }

        #[cfg(target_arch = "wasm32")]
        if cursor_overlay.is_some() {
            ui.ctx().set_cursor_icon(egui::CursorIcon::None);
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
                    // symmetric Bézier handle; Shift constrains to 45°/90° from the last anchor.
                    let target = if shift && let Some(prev) = app.pen_nodes.last().copied() {
                        let d = doc_pos - prev;
                        let angle = d.y.atan2(d.x);
                        let snapped = (angle / std::f32::consts::FRAC_PI_4).round()
                            * std::f32::consts::FRAC_PI_4;
                        let len = d.length();
                        prev + Vec2::new(snapped.cos() * len, snapped.sin() * len)
                    } else {
                        doc_pos
                    };
                    let previous_count = app.pen_nodes.len();
                    app.pen_add_node(target);
                    app.pen_drag_anchor = if app.pen_nodes.len() > previous_count {
                        Some(app.pen_nodes.len() - 1)
                    } else {
                        None
                    };
                } else if hit_test_slice_behavior_handle(app, doc_pos) {
                    // Fireworks CS6: clicking the center (+) behavior handle on a selected
                    // Hotspot or Web Slice opens its interactive Behavior / Link menu.
                    app.context_menu_pos = Some(pointer_pos);
                } else if app.tool == Tool::PolygonLasso {
                    if canvas_resp.double_clicked() {
                        app.finish_polygon_lasso(shift);
                    } else {
                        app.polygon_lasso_add_node(doc_pos, shift);
                    }
                } else {
                    app.on_pointer_down(doc_pos, pointer_pos.to_vec2(), alt, ctrl, shift);
                }
            }
            if canvas_resp.double_clicked() {
                if app.tool == Tool::Path && !app.pen_nodes.is_empty() {
                    // Double-click finishes the open Pen contour cleanly (egui fires
                    // `double_clicked()` on mouse-up, not on the `pressed` frame).
                    app.pen_drag_anchor = None;
                    app.finish_pen_path(false);
                } else if let Some((li, oi)) = hit_test(app, doc_pos)
                    && matches!(
                        app.doc().page().layers[li].objects[oi].kind,
                        Shape::Text { .. }
                    )
                {
                    app.selected_layer = li;
                    app.select_single(Some(oi));
                    app.bottom_tab = 0;
                    app.inline_text_edit_obj = Some(oi);
                    app.inline_text_edit_just_opened = true;
                }
            }
            if secondary_clicked || canvas_resp.secondary_clicked() {
                if app.tool == Tool::Path && !app.pen_nodes.is_empty() {
                    app.finish_pen_path(false);
                } else if app.tool == Tool::PolygonLasso && !app.polygon_lasso_nodes.is_empty() {
                    app.finish_polygon_lasso(shift);
                } else if matches!(
                    app.tool,
                    Tool::Zoom | Tool::Hand | Tool::Stamp | Tool::Picker | Tool::Crop
                ) || (matches!(
                    app.tool,
                    Tool::Marquee
                        | Tool::OvalMarquee
                        | Tool::Lasso
                        | Tool::PolygonLasso
                        | Tool::Wand
                ) && app.bitmap_selection.is_some())
                {
                    // Tool-specific context menus preserve current selection (e.g. so Zoom's
                    // "Fit Selection" and Marquee's pixel operations stay enabled).
                    app.context_menu_pos = Some(pointer_pos);
                } else {
                    // CS6 context-menu pick: right-click selects hit object or clears selection on empty canvas.
                    if let Some((li, oi)) = hit_test(app, doc_pos) {
                        app.bottom_tab = 0;
                        if app.selected_layer != li || !app.is_selected(oi) {
                            app.selected_layer = li;
                            app.select_single(Some(oi));
                        }
                    } else {
                        app.clear_selection();
                    }
                    app.context_menu_pos = Some(pointer_pos);
                }
            }
            if app.tool == Tool::PolygonLasso && !app.polygon_lasso_nodes.is_empty() {
                if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
                    app.finish_polygon_lasso(shift);
                } else if ui.input(|i| i.key_pressed(egui::Key::Backspace)) {
                    app.polygon_lasso_pop_node();
                } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    app.cancel_active_gesture();
                }
            }
            if app.drag.is_some() && ui.input(|i| !i.focused || i.key_pressed(egui::Key::Escape)) {
                app.cancel_active_gesture();
            }
            if down && dragged {
                if app.tool == Tool::Path {
                    app.pen_update_active_handle(doc_pos);
                } else if app
                    .drag
                    .as_ref()
                    .is_some_and(|d| matches!(d.kind, DragKind::Paint | DragKind::Lasso))
                {
                    let mut samples: Vec<Vec2> = ui.input(|i| {
                        i.events
                            .iter()
                            .filter_map(|ev| match ev {
                                egui::Event::PointerMoved(p) => {
                                    Some((*p - pointer_origin.to_pos2()) / zoom)
                                }
                                _ => None,
                            })
                            .collect()
                    });
                    if samples.is_empty() {
                        samples.push(doc_pos);
                    }
                    for sample in samples {
                        app.on_pointer_drag(sample, shift);
                    }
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
                    app.doc_mut().pan = new_origin.to_vec2()
                        - (content_rect.center() - new_page_size / 2.0).to_vec2();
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
                let dark = Stroke::new(2.0, Color32::from_rgba_unmultiplied(15, 23, 42, 210));
                let light = Stroke::new(1.2, Color32::WHITE);
                if app.tool == Tool::OvalMarquee {
                    painter.add(egui::Shape::ellipse_filled(
                        sel.center(),
                        sel.size() * 0.5,
                        app.palette.selection.gamma_multiply(0.14),
                    ));
                    painter.add(egui::Shape::ellipse_stroke(
                        sel.center(),
                        sel.size() * 0.5,
                        dark,
                    ));
                    painter.add(egui::Shape::ellipse_stroke(
                        sel.center(),
                        sel.size() * 0.5,
                        Stroke::new(1.1, Color32::from_rgb(125, 211, 252)),
                    ));
                } else {
                    painter.rect_filled(sel, 0.0, app.palette.selection.gamma_multiply(0.14));
                    painter.rect_stroke(sel, 0.0, dark, egui::StrokeKind::Middle);
                    painter.add(egui::Shape::dashed_line(
                        &[
                            sel.left_top(),
                            sel.right_top(),
                            sel.right_bottom(),
                            sel.left_bottom(),
                            sel.left_top(),
                        ],
                        light,
                        5.0,
                        4.0,
                    ));
                }
                let dw = (drag.current.x - drag.start.x).abs();
                let dh = (drag.current.y - drag.start.y).abs();
                if dw > 2.0 || dh > 2.0 {
                    let badge_pos = pos2(sel.right() + 6.0, sel.bottom() + 4.0);
                    let text = format!("{:.0} × {:.0} px", dw, dh);
                    let galley =
                        painter.layout_no_wrap(text, FontId::proportional(11.0), Color32::WHITE);
                    let bg = Rect::from_min_size(
                        badge_pos - Vec2::new(4.0, 2.0),
                        galley.size() + Vec2::new(8.0, 4.0),
                    );
                    painter.rect_filled(bg, 3.0, Color32::from_rgba_unmultiplied(15, 23, 42, 220));
                    painter.galley(badge_pos, galley, Color32::WHITE);
                }
            }
            DragKind::Lasso if drag.path.len() > 1 => {
                let pts: Vec<Pos2> = drag
                    .path
                    .iter()
                    .map(|p| to_screen(origin, zoom, *p))
                    .collect();
                let dark = Stroke::new(2.2, Color32::from_rgba_unmultiplied(15, 23, 42, 210));
                let light = Stroke::new(1.3, Color32::WHITE);
                painter.add(egui::Shape::line(pts.clone(), dark));
                painter.add(egui::Shape::dashed_line(&pts, light, 5.0, 4.0));
                if let (Some(&first), Some(&last)) = (pts.first(), pts.last()) {
                    painter.add(egui::Shape::dashed_line(
                        &[last, first],
                        Stroke::new(1.2, app.palette.selection),
                        4.0,
                        4.0,
                    ));
                    painter.circle_filled(first, 4.0, Color32::WHITE);
                    painter.circle_stroke(first, 4.5, Stroke::new(1.6, app.palette.selection));
                    painter.circle_filled(last, 3.0, app.palette.selection);
                    let badge_pos = pos2(last.x + 10.0, last.y + 8.0);
                    let text = format!("Lasso · {} pts", pts.len());
                    let galley =
                        painter.layout_no_wrap(text, FontId::proportional(11.0), Color32::WHITE);
                    let bg = Rect::from_min_size(
                        badge_pos - Vec2::new(4.0, 2.0),
                        galley.size() + Vec2::new(8.0, 4.0),
                    );
                    painter.rect_filled(bg, 3.0, Color32::from_rgba_unmultiplied(15, 23, 42, 220));
                    painter.galley(badge_pos, galley, Color32::WHITE);
                }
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
            DragKind::Distort(corner)
                if drag.orig_bounds.is_some()
                    && app
                        .selected_object()
                        .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. })) =>
            {
                // Live mesh preview while a raster handle is dragged; the pixels
                // are warped once on release.
                let edge = ((drag.path.len() as f32).sqrt().round() as usize).saturating_sub(1);
                if edge > 0 && (edge + 1) * (edge + 1) == drag.path.len() {
                    let mut handles = drag.path.clone();
                    if let Some(slot) = handles.get_mut(corner) {
                        *slot = drag.current;
                    }
                    for row in 0..=edge {
                        let start = row * (edge + 1);
                        let pts: Vec<Pos2> = handles[start..start + edge + 1]
                            .iter()
                            .map(|point| to_screen(origin, zoom, *point))
                            .collect();
                        painter.add(egui::Shape::line(
                            pts,
                            Stroke::new(1.0, app.palette.selection),
                        ));
                    }
                    for col in 0..=edge {
                        let pts: Vec<Pos2> = handles
                            .iter()
                            .skip(col)
                            .step_by(edge + 1)
                            .map(|point| to_screen(origin, zoom, *point))
                            .collect();
                        painter.add(egui::Shape::line(
                            pts,
                            Stroke::new(1.0, app.palette.selection),
                        ));
                    }
                }
            }
            DragKind::Paint if !drag.path.is_empty() => {
                if matches!(
                    app.tool,
                    Tool::Blur
                        | Tool::Sharpen
                        | Tool::Dodge
                        | Tool::Burn
                        | Tool::Smudge
                        | Tool::Stamp
                        | Tool::Freeform
                        | Tool::ReshapeArea
                        | Tool::PathScrubberAdd
                        | Tool::PathScrubberSub
                ) {
                    // Retouch & path-sculpt tools mutate live under the cursor — draw only
                    // the brush footprint ring, never a painted line overlay.
                    if let Some(cur) = drag.path.last() {
                        let c = to_screen(origin, zoom, *cur);
                        let doc_r = match app.tool {
                            Tool::Freeform => (app.brush_size * 1.6).max(16.0),
                            Tool::ReshapeArea => (app.brush_size * 2.5).max(24.0),
                            _ => app.brush_size * 0.5,
                        };
                        let r = (doc_r * zoom).max(3.0);
                        painter.circle_stroke(
                            c,
                            r + 0.8,
                            Stroke::new(1.5, Color32::from_rgba_unmultiplied(15, 23, 42, 210)),
                        );
                        painter.circle_stroke(c, r, Stroke::new(1.0, Color32::WHITE));
                    }
                } else if drag.path.len() > 1 {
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
                    } else if matches!(
                        app.tool,
                        Tool::Brush | Tool::Pencil | Tool::VectorPath | Tool::RedrawPath
                    ) {
                        let preview_color = if app.tool == Tool::Brush {
                            app.fill.gamma_multiply(app.brush_opacity.clamp(0.05, 1.0))
                        } else if app.tool == Tool::RedrawPath {
                            app.palette.selection
                        } else if matches!(app.tool, Tool::VectorPath | Tool::Pencil) {
                            app.stroke
                        } else {
                            app.fill
                        };
                        let stroke_w = if app.tool == Tool::RedrawPath {
                            1.5
                        } else {
                            (app.brush_size * zoom).max(1.0)
                        };
                        painter.add(egui::Shape::line(pts, Stroke::new(stroke_w, preview_color)));
                    }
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

    // Live hover footprint ring for Freeform, Reshape Area, and Path Scrubber tools.
    if app.drag.is_none()
        && matches!(
            app.tool,
            Tool::Freeform | Tool::ReshapeArea | Tool::PathScrubberAdd | Tool::PathScrubberSub
        )
        && let Some(dp) = app.cursor_doc_pos
    {
        let c = to_screen(origin, zoom, dp);
        let doc_r = match app.tool {
            Tool::Freeform => (app.brush_size * 1.6).max(16.0),
            Tool::ReshapeArea => (app.brush_size * 2.5).max(24.0),
            _ => (app.brush_size * 0.5).max(8.0),
        };
        let r = (doc_r * zoom).max(4.0);
        painter.circle_stroke(
            c,
            r + 0.8,
            Stroke::new(1.4, Color32::from_rgba_unmultiplied(15, 23, 42, 180)),
        );
        painter.circle_stroke(c, r, Stroke::new(1.0, app.palette.selection));
    }

    // Live Eyedropper color loupe & Paint Bucket target indicator when hovering canvas.
    if matches!(app.tool, Tool::Picker | Tool::Fill)
        && let Some(dp) = app.cursor_doc_pos
        && let Some(cp) = ui.ctx().pointer_hover_pos().filter(|p| rect.contains(*p))
    {
        if app.tool == Tool::Picker {
            let (sampled, _) = app.sample_color_at(dp);
            let hex = crate::colors::hex_of(sampled);
            let badge_pos = pos2(cp.x + 14.0, cp.y + 12.0);
            let galley = painter.layout_no_wrap(
                format!("{hex}  (Shift = Stroke)"),
                FontId::proportional(11.0),
                Color32::WHITE,
            );
            let bg = Rect::from_min_size(
                badge_pos - Vec2::new(4.0, 3.0),
                Vec2::new(
                    18.0 + galley.size().x + 8.0,
                    galley.size().y.max(14.0) + 6.0,
                ),
            );
            painter.rect_filled(bg, 3.0, Color32::from_rgba_unmultiplied(15, 23, 42, 225));
            painter.rect_stroke(
                bg,
                3.0,
                Stroke::new(1.0, app.palette.stroke),
                egui::StrokeKind::Inside,
            );
            let sw_rect = Rect::from_min_size(
                pos2(bg.left() + 4.0, bg.center().y - 6.0),
                Vec2::splat(12.0),
            );
            painter.rect_filled(sw_rect, 1.5, sampled);
            painter.rect_stroke(
                sw_rect,
                1.5,
                Stroke::new(1.0, Color32::WHITE),
                egui::StrokeKind::Middle,
            );
            painter.galley(
                pos2(sw_rect.right() + 5.0, bg.center().y - galley.size().y * 0.5),
                galley,
                Color32::WHITE,
            );
        } else if app.tool == Tool::Fill {
            if let Some((li, oi)) = hit_test(app, dp)
                && let Some((lo, hi)) = app.doc().page().layers[li].objects[oi].bounds()
            {
                let r =
                    Rect::from_min_max(to_screen(origin, zoom, lo), to_screen(origin, zoom, hi));
                painter.add(egui::Shape::dashed_line(
                    &[
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                        r.left_top(),
                    ],
                    Stroke::new(1.3, app.palette.accent),
                    5.0,
                    3.0,
                ));
            }
            let sw_rect = Rect::from_min_size(pos2(cp.x + 12.0, cp.y + 12.0), Vec2::splat(13.0));
            painter.rect_filled(sw_rect, 2.0, app.fill);
            painter.rect_stroke(
                sw_rect,
                2.0,
                Stroke::new(1.2, Color32::WHITE),
                egui::StrokeKind::Middle,
            );
        }
    }

    // Polygon Lasso live preview: vertices, dual-contrast marching-ants segments,
    // rubber-band line to cursor, and close-loop snap ring on vertex 0.
    if app.tool == Tool::PolygonLasso && !app.polygon_lasso_nodes.is_empty() {
        let spts: Vec<Pos2> = app
            .polygon_lasso_nodes
            .iter()
            .map(|p| to_screen(origin, zoom, *p))
            .collect();
        let dark = Stroke::new(2.2, Color32::from_rgba_unmultiplied(15, 23, 42, 215));
        let light = Stroke::new(1.3, Color32::WHITE);
        if spts.len() >= 2 {
            painter.add(egui::Shape::line(spts.clone(), dark));
            painter.add(egui::Shape::dashed_line(&spts, light, 5.0, 4.0));
        }
        let cursor_screen = ui
            .ctx()
            .pointer_hover_pos()
            .filter(|pos| rect.contains(*pos));
        let hovering_close =
            spts.len() >= 3 && cursor_screen.is_some_and(|cp| (cp - spts[0]).length() <= 12.0);
        if let (Some(&last), Some(cp)) = (spts.last(), cursor_screen) {
            let target = if hovering_close { spts[0] } else { cp };
            painter.add(egui::Shape::dashed_line(
                &[last, target],
                Stroke::new(1.4, app.palette.selection),
                5.0,
                4.0,
            ));
            let hint = if hovering_close {
                "Click to close loop".to_string()
            } else if spts.len() >= 3 {
                format!("{} pts · click start / dbl-click / Enter", spts.len())
            } else {
                format!("{} pt(s) · click to add", spts.len())
            };
            let badge_pos = pos2(cp.x + 12.0, cp.y + 10.0);
            let galley = painter.layout_no_wrap(hint, FontId::proportional(11.0), Color32::WHITE);
            let bg = Rect::from_min_size(
                badge_pos - Vec2::new(4.0, 2.0),
                galley.size() + Vec2::new(8.0, 4.0),
            );
            painter.rect_filled(bg, 3.0, Color32::from_rgba_unmultiplied(15, 23, 42, 220));
            painter.galley(badge_pos, galley, Color32::WHITE);
        }
        for (i, &sp) in spts.iter().enumerate() {
            if i == 0 {
                let ring_r = if hovering_close { 7.5 } else { 5.0 };
                let ring_col = if hovering_close {
                    Color32::from_rgb(34, 197, 94)
                } else {
                    app.palette.selection
                };
                painter.circle_filled(sp, 3.8, Color32::WHITE);
                painter.circle_stroke(sp, ring_r, Stroke::new(1.8, ring_col));
            } else {
                painter.circle_filled(sp, 3.2, Color32::WHITE);
                painter.circle_stroke(sp, 3.5, Stroke::new(1.4, app.palette.selection));
            }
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
        let close_ready = app.pen_nodes.len() >= 3
            && app
                .cursor_doc_pos
                .is_some_and(|c| (app.pen_nodes[0] - c).length() <= 14.0 / zoom.max(0.1));
        for (i, point) in app.pen_nodes.iter().enumerate() {
            let sp = to_screen(origin, zoom, *point);
            if i == 0 && close_ready {
                painter.circle_stroke(sp, 8.0, Stroke::new(1.6, app.palette.selection));
            }
            let r = Rect::from_center_size(sp, Vec2::splat(if i == 0 { 7.0 } else { 5.0 }));
            painter.rect_filled(
                r,
                1.0,
                if i == 0 && close_ready {
                    app.palette.selection
                } else {
                    app.palette.accent
                },
            );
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

    if let Some(bsel) = &app.bitmap_selection {
        let dark = Stroke::new(2.0, Color32::from_rgba_unmultiplied(15, 23, 42, 210));
        let light = Stroke::new(1.2, Color32::WHITE);
        match &bsel.outline {
            crate::app::BitmapSelectionOutline::Rect { min, max } => {
                let r = Rect::from_min_max(
                    to_screen(origin, zoom, *min),
                    to_screen(origin, zoom, *max),
                );
                painter.rect_stroke(r, 0.0, dark, egui::StrokeKind::Middle);
                painter.add(egui::Shape::dashed_line(
                    &[
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                        r.left_top(),
                    ],
                    light,
                    4.0,
                    4.0,
                ));
            }
            crate::app::BitmapSelectionOutline::Oval { min, max } => {
                let r = Rect::from_min_max(
                    to_screen(origin, zoom, *min),
                    to_screen(origin, zoom, *max),
                );
                painter.add(egui::Shape::ellipse_stroke(
                    r.center(),
                    r.size() * 0.5,
                    dark,
                ));
                painter.add(egui::Shape::ellipse_stroke(
                    r.center(),
                    r.size() * 0.5,
                    Stroke::new(1.1, Color32::from_rgb(125, 211, 252)),
                ));
            }
            crate::app::BitmapSelectionOutline::Lasso(pts) if pts.len() >= 2 => {
                let mut spts: Vec<Pos2> = pts.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                if let Some(&first) = spts.first() {
                    spts.push(first);
                }
                painter.add(egui::Shape::line(spts.clone(), dark));
                painter.add(egui::Shape::dashed_line(&spts, light, 4.0, 4.0));
            }
            crate::app::BitmapSelectionOutline::PixelBounds { min, max } => {
                let r = Rect::from_min_max(
                    to_screen(origin, zoom, *min),
                    to_screen(origin, zoom, *max),
                );
                painter.rect_stroke(r, 0.0, dark, egui::StrokeKind::Middle);
                painter.add(egui::Shape::dashed_line(
                    &[
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                        r.left_top(),
                    ],
                    light,
                    4.0,
                    4.0,
                ));
            }
            _ => {}
        }
    }

    inline_text_editor(ui, app, origin, zoom);
    canvas_context_menu(ui, app);

    #[cfg(target_arch = "wasm32")]
    if let Some(cursor) = cursor_overlay {
        crate::cursor::paint_overlay(&painter.with_clip_rect(rect), pointer_pos, cursor);
    }

    #[cfg(not(target_arch = "wasm32"))]
    let _ = cursor_overlay;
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

/// Lightweight built-in spell-check & duplicate-word scanner for the floating Text toolbar.
fn find_text_spelling_issues(text: &str) -> Vec<(String, String)> {
    const COMMON_TYPOS: &[(&str, &str)] = &[
        ("teh", "the"),
        ("recieve", "receive"),
        ("seperate", "separate"),
        ("occured", "occurred"),
        ("untill", "until"),
        ("wich", "which"),
        ("thier", "their"),
        ("definately", "definitely"),
        ("accomodate", "accommodate"),
        ("wierd", "weird"),
        ("alot", "a lot"),
        ("dont", "don't"),
        ("cant", "can't"),
        ("wont", "won't"),
        ("didnt", "didn't"),
        ("doesnt", "doesn't"),
        ("isnt", "isn't"),
        ("arent", "aren't"),
        ("wasnt", "wasn't"),
        ("werent", "werent"),
        ("shouldnt", "shouldn't"),
        ("wouldnt", "wouldn't"),
        ("couldnt", "couldn't"),
        ("havent", "haven't"),
        ("hasnt", "hasn't"),
        ("youre", "you're"),
        ("theyre", "they're"),
        ("adress", "address"),
        ("becuase", "because"),
        ("beleive", "believe"),
        ("calender", "calendar"),
        ("commited", "committed"),
        ("concious", "conscious"),
        ("enviroment", "environment"),
        ("goverment", "government"),
        ("independant", "independent"),
        ("neccessary", "necessary"),
        ("occurence", "occurrence"),
        ("persistant", "persistent"),
        ("publically", "publicly"),
        ("recomend", "recommend"),
        ("refered", "referred"),
        ("sucessful", "successful"),
        ("tommorow", "tomorrow"),
        ("truely", "truly"),
    ];
    let mut issues = Vec::new();
    let mut prev_lower = String::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphabetic() && c != '\'');
        if word.is_empty() {
            continue;
        }
        let lower = word.to_ascii_lowercase();
        if !prev_lower.is_empty() && lower == prev_lower {
            let dup = format!("{word} {word}");
            if !issues.iter().any(|(w, _)| w == &dup) {
                issues.push((dup, word.to_string()));
            }
        }
        for &(typo, fix) in COMMON_TYPOS {
            if lower == typo && fix != typo && !issues.iter().any(|(w, _)| w == word) {
                issues.push((word.to_string(), fix.to_string()));
            }
        }
        prev_lower = lower;
    }
    issues
}

fn inline_text_editor(ui: &mut egui::Ui, app: &mut FireCraft, origin: Vec2, zoom: f32) {
    let inline_active = app.inline_text_edit_obj.is_some();
    let obj_idx = if let Some(i) = app.inline_text_edit_obj {
        i
    } else if matches!(
        app.tool,
        Tool::Text | Tool::VerticalText | Tool::TextOnPath | Tool::AreaText
    ) && let Some(sel) = app.selected
        && app
            .doc()
            .page()
            .layers
            .get(app.selected_layer)
            .and_then(|l| l.objects.get(sel))
            .is_some_and(|o| matches!(o.kind, Shape::Text { .. }))
    {
        sel
    } else {
        return;
    };
    let layer = app.selected_layer;
    let Some((
        at,
        mut text,
        mut size,
        mut font,
        mut bold,
        mut italic,
        mut underline,
        mut align,
        mut fill,
    )) = app
        .doc()
        .page()
        .layers
        .get(layer)
        .and_then(|l| l.objects.get(obj_idx))
        .and_then(|o| match &o.kind {
            Shape::Text {
                at,
                text,
                size,
                font_family,
                bold,
                italic,
            } => Some((
                *at,
                text.clone(),
                *size,
                font_family.clone(),
                *bold,
                *italic,
                o.text_style.underline,
                o.text_style.align,
                o.fill.unwrap_or(app.fill),
            )),
            _ => None,
        })
    else {
        app.inline_text_edit_obj = None;
        return;
    };

    let p = app.palette;
    let text_h = (size * zoom).clamp(11.0, 72.0);
    let line_count = text.split('\n').count().max(1);
    let screen_pos = to_screen(origin, zoom, at);
    let area_pos = pos2(screen_pos.x, screen_pos.y - text_h * line_count as f32);
    let mut finish = inline_active
        && ui.input(|i| {
            i.key_pressed(egui::Key::Escape)
                || (i.modifiers.ctrl && i.key_pressed(egui::Key::Enter))
        });

    // Floating Text Formatting & Spell-Check Toolbar anchored above the text field.
    let screen = ui.ctx().content_rect();
    let bar_pos = pos2(
        area_pos.x.clamp(
            screen.left() + 8.0,
            (screen.right() - 420.0).max(screen.left() + 8.0),
        ),
        (area_pos.y - 34.0).clamp(
            screen.top() + 28.0,
            (screen.bottom() - 42.0).max(screen.top() + 28.0),
        ),
    );
    let issues = find_text_spelling_issues(&text);
    let mut fix_single: Option<(String, String)> = None;
    let mut fix_all = false;
    let toolbar_resp = egui::Area::new(ui.make_persistent_id(("floating_text_toolbar", obj_idx)))
        .fixed_pos(bar_pos)
        .order(egui::Order::Foreground)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.accent.gamma_multiply(0.85)))
                .shadow(egui::Shadow {
                    offset: [1, 3],
                    blur: 8,
                    spread: 0,
                    color: Color32::from_black_alpha(100),
                })
                .corner_radius(3.0)
                .inner_margin(egui::Margin::symmetric(6, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        egui::ComboBox::from_id_salt(("flt_text_font", obj_idx))
                            .width(86.0)
                            .selected_text(font.clone())
                            .show_ui(ui, |ui| {
                                for fam in ["Proportional", "Monospace", "Sans", "Serif"] {
                                    if ui.selectable_label(font == fam, fam).clicked() {
                                        font = fam.to_string();
                                    }
                                }
                            });
                        ui.add(
                            egui::DragValue::new(&mut size)
                                .range(8.0..=240.0)
                                .speed(0.5)
                                .suffix("px"),
                        );
                        if ui
                            .selectable_label(bold, egui::RichText::new("B").strong())
                            .on_hover_text("Bold")
                            .clicked()
                        {
                            bold = !bold;
                        }
                        if ui
                            .selectable_label(italic, egui::RichText::new("I").italics())
                            .on_hover_text("Italic")
                            .clicked()
                        {
                            italic = !italic;
                        }
                        if ui
                            .selectable_label(underline, egui::RichText::new("U").underline())
                            .on_hover_text("Underline")
                            .clicked()
                        {
                            underline = !underline;
                        }
                        ui.separator();
                        for (a, lbl, tip) in [
                            (crate::doc::TextAlign::Left, "L", "Align Left"),
                            (crate::doc::TextAlign::Center, "C", "Align Center"),
                            (crate::doc::TextAlign::Right, "R", "Align Right"),
                        ] {
                            if ui
                                .selectable_label(align == a, lbl)
                                .on_hover_text(tip)
                                .clicked()
                            {
                                align = a;
                            }
                        }
                        ui.separator();
                        let mut rgb = [fill.r(), fill.g(), fill.b()];
                        if ui.color_edit_button_srgb(&mut rgb).changed() {
                            fill = Color32::from_rgb(rgb[0], rgb[1], rgb[2]);
                        }
                        ui.separator();
                        // Spell-check dropdown button
                        let spell_lbl = if issues.is_empty() {
                            egui::RichText::new("ABC✓")
                                .small()
                                .color(Color32::from_rgb(90, 200, 120))
                        } else {
                            egui::RichText::new(format!("ABC {}", issues.len()))
                                .small()
                                .strong()
                                .color(Color32::from_rgb(245, 175, 55))
                        };
                        ui.menu_button(spell_lbl, |ui| {
                            ui.set_min_width(190.0);
                            if issues.is_empty() {
                                ui.label(
                                    egui::RichText::new("No spelling issues detected.")
                                        .small()
                                        .color(p.text_dim),
                                );
                            } else {
                                ui.label(
                                    egui::RichText::new(format!(
                                        "{} spelling suggestion(s)",
                                        issues.len()
                                    ))
                                    .small()
                                    .strong()
                                    .color(p.accent),
                                );
                                ui.separator();
                                for (bad, good) in &issues {
                                    if ui.button(format!("Fix \"{bad}\" → \"{good}\"")).clicked()
                                    {
                                        fix_single = Some((bad.clone(), good.clone()));
                                        ui.close();
                                    }
                                }
                                ui.separator();
                                if ui.button("Fix All").clicked() {
                                    fix_all = true;
                                    ui.close();
                                }
                            }
                        });
                        if inline_active && ui.small_button("Done").clicked() {
                            finish = true;
                        }
                    });
                });
        });

    if let Some((bad, good)) = fix_single {
        text = text.replacen(&bad, &good, 1);
    } else if fix_all {
        for (bad, good) in &issues {
            text = text.replace(bad, good);
        }
    }

    let just_opened = app.inline_text_edit_just_opened;
    let editor_rect = if inline_active {
        let area_resp = egui::Area::new(ui.make_persistent_id(("inline_text_edit", obj_idx)))
            .fixed_pos(area_pos)
            .order(egui::Order::Foreground)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(Color32::TRANSPARENT)
                    .stroke(Stroke::new(1.0, app.palette.accent.gamma_multiply(0.8)))
                    .inner_margin(egui::Margin::same(0))
                    .show(ui, |ui| {
                        let font_id = if font.eq_ignore_ascii_case("Monospace") {
                            FontId::monospace(text_h)
                        } else {
                            FontId::proportional(text_h)
                        };
                        let te = egui::TextEdit::multiline(&mut text)
                            .font(font_id)
                            .text_color(fill)
                            .hint_text("Type text…")
                            .frame(egui::Frame::NONE)
                            .desired_width(260.0)
                            .desired_rows(1);
                        let resp = ui.add(te);
                        resp.widget_info(|| {
                            egui::WidgetInfo::labeled(egui::Role::TextInput, true, "Canvas text")
                        });
                        if just_opened && !resp.has_focus() {
                            // Grab focus the moment the editor opens so typed
                            // text lands immediately, even with the pointer
                            // over the canvas.
                            resp.request_focus();
                        } else if !resp.has_focus()
                            && !egui::Popup::is_any_open(ui.ctx())
                            && !ui.input(|input| {
                                input.pointer.hover_pos().is_some_and(|pointer| {
                                    toolbar_resp.response.rect.expand(10.0).contains(pointer)
                                })
                            })
                        {
                            resp.request_focus();
                        }
                        resp
                    })
                    .inner
            });
        Some(area_resp.response.rect)
    } else {
        None
    };
    if just_opened {
        app.inline_text_edit_just_opened = false;
    }

    if let Some(obj) = app
        .doc_mut()
        .page_mut()
        .layers
        .get_mut(layer)
        .and_then(|l| l.objects.get_mut(obj_idx))
    {
        if let Shape::Text {
            text: t,
            size: s,
            font_family: f,
            bold: b,
            italic: it,
            ..
        } = &mut obj.kind
        {
            *t = text.clone();
            *s = size;
            *f = font;
            *b = bold;
            *it = italic;
        }
        obj.text_style.underline = underline;
        obj.text_style.align = align;
        obj.fill = Some(fill);
        if !text.trim().is_empty() {
            obj.name = text.clone();
        }
    }

    if inline_active {
        let in_toolbar = ui.input(|i| {
            i.pointer
                .interact_pos()
                .is_some_and(|pt| toolbar_resp.response.rect.expand(10.0).contains(pt))
        });
        let popup_open = ui.ctx().egui_is_using_pointer() || egui::Popup::is_any_open(ui.ctx());
        let clicked_outside = !in_toolbar
            && !popup_open
            && ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|pt| editor_rect.is_none_or(|r| !r.expand(6.0).contains(pt)))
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
    let zoom = if matches!(
        app.view_mode,
        CanvasViewMode::TwoUp | CanvasViewMode::FourUp
    ) {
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
                FontId::proportional(11.0),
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
            FontId::proportional(11.0),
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

/// Corner canvas preview overlay (Window ▸ Canvas Preview): a miniature of the document,
/// a user-chosen reference image, or a sketch/tracing preset. Hovering the box zooms it
/// by 50%, anchored to the top-right corner.
fn draw_preview_overlay(ui: &egui::Ui, painter: &Painter, app: &mut FireCraft, content_rect: Rect) {
    if !app.show_canvas_preview {
        return;
    }
    let base_w = 240.0_f32.min(content_rect.width() * 0.4);
    let base_h = 150.0_f32.min(content_rect.height() * 0.4);
    if base_w < 60.0 || base_h < 40.0 {
        return;
    }
    let idle_rect = preview_box_rect(content_rect, base_w, base_h, false);
    let expanded_rect = preview_box_rect(content_rect, base_w, base_h, true);
    let hovered = ui.input(|i| {
        i.pointer
            .hover_pos()
            .is_some_and(|p| idle_rect.contains(p) || expanded_rect.contains(p))
    });
    let box_rect = preview_box_rect(content_rect, base_w, base_h, hovered);
    let header_h = 22.0;
    let p = app.palette;
    painter.rect_filled(box_rect, 4.0, p.panel.gamma_multiply(0.94));
    painter.rect_stroke(
        box_rect,
        4.0,
        Stroke::new(1.0, p.accent.gamma_multiply(0.7)),
        egui::StrokeKind::Inside,
    );
    let header_rect = Rect::from_min_size(box_rect.min, Vec2::new(box_rect.width(), header_h));
    painter.rect_filled(header_rect, 4.0, p.panel_alt.gamma_multiply(0.96));
    let font = FontId::proportional(11.0);
    let mut label = format!("Preview · {}", app.preview_overlay_mode.label());
    if hovered {
        label.push_str(" · 150%");
    }
    let label = elide_to_width(painter, &label, &font, box_rect.width() - 12.0);
    painter.text(
        pos2(box_rect.left() + 6.0, header_rect.center().y),
        Align2::LEFT_CENTER,
        label,
        font,
        p.text,
    );
    let content = Rect::from_min_max(pos2(box_rect.left(), header_rect.bottom()), box_rect.max);
    let clip = painter.with_clip_rect(content);
    match app.preview_overlay_mode {
        PreviewOverlayMode::Overview => {
            let page = app.doc().page();
            let (pw, ph) = (page.width.max(1.0), page.height.max(1.0));
            let zoom = (content.width() / pw).min(content.height() / ph);
            let page_size = Vec2::new(pw * zoom, ph * zoom);
            let origin = content.center().to_vec2() - page_size / 2.0;
            clip.rect_filled(
                Rect::from_min_size(origin.to_pos2(), page_size),
                0.0,
                if page.transparent_bg {
                    p.paper
                } else {
                    page.bg_color
                },
            );
            draw_page(&clip, app, origin, zoom, false, false);
        }
        PreviewOverlayMode::Reference => match &app.preview_reference_tex {
            Some(tex) => {
                let (rw, rh) = (tex.resolution()[0] as f32, tex.resolution()[1] as f32);
                let zoom = (content.width() / rw.max(1.0)).min(content.height() / rh.max(1.0));
                let dst = Rect::from_center_size(content.center(), Vec2::new(rw * zoom, rh * zoom));
                clip.image(
                    tex.id(),
                    dst,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            None => {
                clip.text(
                    content.center(),
                    Align2::CENTER_CENTER,
                    "No reference image — Window ▸ Set Reference Image…",
                    FontId::proportional(11.0),
                    p.text_dim,
                );
            }
        },
        PreviewOverlayMode::Sketch => {
            if let Some(tex) = &app.preview_reference_tex {
                let (rw, rh) = (tex.resolution()[0] as f32, tex.resolution()[1] as f32);
                let zoom = (content.width() / rw.max(1.0)).min(content.height() / rh.max(1.0));
                let dst = Rect::from_center_size(content.center(), Vec2::new(rw * zoom, rh * zoom));
                clip.image(
                    tex.id(),
                    dst,
                    Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                    Color32::WHITE,
                );
            }
            clip.rect_filled(content, 0.0, p.paper.gamma_multiply(0.30));
            let step = 20.0;
            let grid_stroke = Stroke::new(0.5, p.stroke.gamma_multiply(0.3));
            let mut y = content.top() + step;
            while y < content.bottom() {
                clip.hline(content.left()..=content.right(), y, grid_stroke);
                y += step;
            }
            let mut x = content.left() + step;
            while x < content.right() {
                clip.vline(x, content.top()..=content.bottom(), grid_stroke);
                x += step;
            }
        }
    }
}

/// The preview box rect, anchored to the top-right corner of `content_rect`.
pub(crate) fn preview_box_rect(
    content_rect: Rect,
    base_w: f32,
    base_h: f32,
    hovered: bool,
) -> Rect {
    let scale = if hovered { 1.5 } else { 1.0 };
    let w = base_w * scale;
    let h = base_h * scale;
    let top_right = pos2(content_rect.right() - 10.0, content_rect.top() + 10.0);
    Rect::from_min_size(pos2(top_right.x - w, top_right.y), Vec2::new(w, h))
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
                let path_points = crate::geometry::flatten_path(
                    points,
                    handles,
                    *closed,
                    (0.5 / zoom.max(0.1)).clamp(0.05, 3.0),
                );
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
                    if obj.path_holes.is_empty() {
                        if let Some(triangles) = triangulate_simple_polygon(&scaled_points) {
                            paint_solid_mesh(painter, &pts, &triangles, color);
                        }
                    } else if let Some((merged, triangles)) =
                        crate::geometry::triangulate_polygon_with_holes(
                            &scaled_points,
                            &obj.path_holes,
                        )
                    {
                        let mpts: Vec<Pos2> = merged
                            .iter()
                            .map(|point| to_screen(origin, zoom, *point) + offset)
                            .collect();
                        paint_solid_mesh(painter, &mpts, &triangles, color);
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
            let family = if app
                .font_catalog
                .custom_bytes
                .contains_key(font_family.as_str())
            {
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
                paint_silhouette(painter, app, ch, origin, zoom, color, expand_screen, offset);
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

#[path = "canvas/grid_rulers.rs"]
mod grid_rulers;
mod render;
use grid_rulers::*;

#[path = "canvas/draw_obj.rs"]
mod draw_obj;
use draw_obj::draw_obj;

fn draw_page(
    painter: &Painter,
    app: &mut FireCraft,
    origin: Vec2,
    zoom: f32,
    preview_mode: bool,
    god_view: bool,
) {
    let doc = app.doc().clone();
    let selection_count = if preview_mode {
        0
    } else {
        app.selected_object_count()
    };
    let single_selection = selection_count <= 1;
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
                    draw_obj(
                        painter,
                        app,
                        obj,
                        origin,
                        zoom,
                        0.22,
                        (0, oi),
                        true,
                        single_selection,
                    );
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
        // A sublayer inherits its ancestors' visibility.
        let effective_visible = crate::doc::layer_effective_visible(&doc.page().layers, li);
        if !effective_visible && !god_view {
            continue;
        }
        if layer.is_web_layer && !god_view && (preview_mode || !app.show_slices) {
            continue;
        }
        // Hidden layers remain inspectable in god view, but at low opacity so visible content
        // still dominates. This is a view-only treatment and never mutates the document.
        let layer_alpha = layer.opacity * if effective_visible { 1.0 } else { 0.28 };
        for (oi, obj) in layer.objects.iter().enumerate() {
            if !obj.visible && !god_view {
                continue;
            }
            if has_blend && !layer.is_web_layer {
                if !preview_mode && app.selected_layer == li && app.is_selected(oi) {
                    draw_obj(
                        painter,
                        app,
                        obj,
                        origin,
                        zoom,
                        0.0,
                        (li, oi),
                        preview_mode,
                        single_selection,
                    );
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
                single_selection,
            );
        }
    }

    if !preview_mode
        && matches!(app.tool, Tool::Select | Tool::Scale | Tool::Mirror)
        && selection_count > 1
        && let Some((lo, hi)) = app.selected_bounds()
    {
        draw_transform_box(painter, app, origin, zoom, lo, hi, true);
    }

    // View > Edges (Ctrl+H): outline every visible object's bounds.
    if !preview_mode && app.show_edges {
        let edge_stroke = Stroke::new(1.0, app.palette.selection);
        for layer in &doc.page().layers {
            if !layer.visible {
                continue;
            }
            for obj in &layer.objects {
                if !obj.visible {
                    continue;
                }
                if let Some((lo, hi)) = obj.bounds() {
                    let a = to_screen(origin, zoom, lo);
                    let b = to_screen(origin, zoom, hi);
                    painter.rect_stroke(
                        Rect::from_min_max(a.min(b), a.max(b)),
                        0.0,
                        edge_stroke,
                        egui::StrokeKind::Middle,
                    );
                }
            }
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

pub(crate) fn mask_rgba_alpha(content: &mut [u8], mask: &[u8], luminance: bool, invert: bool) {
    let (content_pixels, _) = content.as_chunks_mut::<4>();
    let (mask_pixels, _) = mask.as_chunks::<4>();
    for (pixel, mask_pixel) in content_pixels.iter_mut().zip(mask_pixels) {
        let alpha = mask_pixel[3] as f32 / 255.0;
        let mut factor = if luminance {
            let brightness = (0.299 * mask_pixel[0] as f32
                + 0.587 * mask_pixel[1] as f32
                + 0.114 * mask_pixel[2] as f32)
                / 255.0;
            alpha * brightness
        } else {
            alpha
        };
        if invert {
            factor = 1.0 - factor;
        }
        pixel[3] = (pixel[3] as f32 * factor).round().clamp(0.0, 255.0) as u8;
    }
}

fn draw_transform_box(
    painter: &egui::Painter,
    app: &FireCraft,
    origin: Vec2,
    zoom: f32,
    lo: Vec2,
    hi: Vec2,
    draw_bounds_outline: bool,
) {
    let a = to_screen(origin, zoom, lo);
    let b = to_screen(origin, zoom, hi);
    let selection = Rect::from_min_max(a.min(b), a.max(b));
    let color = app.palette.selection;
    if draw_bounds_outline {
        painter.rect_stroke(
            selection,
            0.0,
            Stroke::new(1.0, color),
            egui::StrokeKind::Middle,
        );
    }
    for handle in selection_handles(selection) {
        let rect = Rect::from_center_size(handle, Vec2::splat(6.0));
        painter.rect_filled(rect, 0.0, Color32::WHITE);
        painter.rect_stroke(rect, 0.0, Stroke::new(1.2, color), egui::StrokeKind::Middle);
    }
    let top_mid = pos2(selection.center().x, selection.top());
    let rotate_knob = pos2(selection.center().x, selection.top() - 22.0);
    let rotating = app
        .drag
        .as_ref()
        .is_some_and(|drag| drag.kind == DragKind::Rotate);
    let knob_color = if rotating { app.palette.accent } else { color };
    painter.line_segment([top_mid, rotate_knob], Stroke::new(1.1, knob_color));
    painter.circle_filled(rotate_knob, 5.0, Color32::WHITE);
    painter.circle_stroke(rotate_knob, 5.0, Stroke::new(1.4, knob_color));
    painter.circle_filled(rotate_knob, 1.6, knob_color);
    if rotating {
        let c = selection.center();
        let arm = 6.0;
        painter.line_segment(
            [pos2(c.x - arm, c.y), pos2(c.x + arm, c.y)],
            Stroke::new(1.2, app.palette.accent),
        );
        painter.line_segment(
            [pos2(c.x, c.y - arm), pos2(c.x, c.y + arm)],
            Stroke::new(1.2, app.palette.accent),
        );
        let degrees = ((app.rotate_last_angle - app.rotate_start_angle + std::f32::consts::PI)
            .rem_euclid(std::f32::consts::TAU)
            - std::f32::consts::PI)
            .to_degrees();
        let pill = Rect::from_min_size(
            pos2(rotate_knob.x + 10.0, rotate_knob.y - 9.0),
            Vec2::new(46.0, 18.0),
        );
        painter.rect_filled(pill, 3.0, Color32::from_black_alpha(190));
        painter.text(
            pill.center(),
            Align2::CENTER_CENTER,
            format!("{degrees:.1}°"),
            FontId::proportional(11.0),
            Color32::WHITE,
        );
    }
}

/// Paints an inset contour stroke matching `obj`'s actual silhouette (ellipse,
/// rounded rect, polygon/star, or closed path) for Inner Shadow and Inner Glow.
fn paint_inset_contour(
    painter: &Painter,
    obj: &Obj,
    base_rect: Rect,
    origin: Vec2,
    zoom: f32,
    band_w: f32,
    color: Color32,
) {
    match &obj.kind {
        Shape::Ellipse { .. } => {
            let rx = (base_rect.width() * 0.5 - band_w * 0.5).max(1.0);
            let ry = (base_rect.height() * 0.5 - band_w * 0.5).max(1.0);
            let c = base_rect.center();
            let pts: Vec<Pos2> = (0..48)
                .map(|i| {
                    let a = i as f32 / 48.0 * std::f32::consts::TAU;
                    pos2(c.x + rx * a.cos(), c.y + ry * a.sin())
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, Stroke::new(band_w, color)));
        }
        Shape::Rect { corner_radius, .. } => {
            let max_cr = base_rect.width().min(base_rect.height()) * 0.5;
            let cr = (*corner_radius * zoom).clamp(0.0, max_cr);
            painter.rect_stroke(
                base_rect,
                cr,
                Stroke::new(band_w, color),
                egui::StrokeKind::Inside,
            );
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let verts = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
            if verts.len() >= 3 {
                let inset_pts: Vec<Pos2> = verts
                    .iter()
                    .map(|&pt| {
                        let dir = (*center - pt).normalized();
                        to_screen(origin, zoom, pt + dir * (band_w * 0.5 / zoom.max(0.1)))
                    })
                    .collect();
                painter.add(egui::Shape::closed_line(
                    inset_pts,
                    Stroke::new(band_w, color),
                ));
            }
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let flat = crate::geometry::flatten_path(points, handles, *closed, 1.0);
            if *closed && flat.len() >= 3 {
                let c = flat.iter().copied().fold(Vec2::ZERO, |acc, p| acc + p) / flat.len() as f32;
                let inset_pts: Vec<Pos2> = flat
                    .iter()
                    .map(|&pt| {
                        let dir = (c - pt).normalized();
                        to_screen(origin, zoom, pt + dir * (band_w * 0.5 / zoom.max(0.1)))
                    })
                    .collect();
                painter.add(egui::Shape::closed_line(
                    inset_pts,
                    Stroke::new(band_w, color),
                ));
            } else if flat.len() >= 2 {
                let pts: Vec<Pos2> = flat.iter().map(|&pt| to_screen(origin, zoom, pt)).collect();
                painter.add(egui::Shape::line(pts, Stroke::new(band_w, color)));
            }
        }
        Shape::Line { .. } => {}
        _ => {
            painter.rect_stroke(
                base_rect,
                0.0,
                Stroke::new(band_w, color),
                egui::StrokeKind::Inside,
            );
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash)]
struct FillTextureCacheKey {
    texture: crate::doc::FillTexture,
    amount_bucket: u8,
    transparent: bool,
    dark_fill: bool,
}

fn fill_is_dark(obj: &Obj) -> bool {
    let sample = if let Some(g) = obj.gradient.as_ref() {
        g.sample(Vec2::splat(0.5))
    } else if let Some(c) = obj.fill {
        c
    } else {
        return false;
    };
    let luma =
        (0.299 * sample.r() as f32 + 0.587 * sample.g() as f32 + 0.114 * sample.b() as f32) / 255.0;
    luma < 0.38
}

/// GPU-accelerated, pixel-perfect UV-mapped procedural fill texture renderer.
/// Uses the exact triangulated shape mesh (`Rect`, `Ellipse`, `Polygon`, `Path`
/// with holes) so textures never bleed outside rounded corners, curves, stars,
/// or holes, and scales cleanly in world space with zoom.
fn paint_fill_texture_mesh(
    painter: &Painter,
    origin: Vec2,
    zoom: f32,
    points: &[Pos2],
    triangles: &[[usize; 3]],
    obj: &Obj,
    alpha: f32,
) {
    if obj.fill_texture == crate::doc::FillTexture::None
        || obj.fill_texture_amount <= 0.0
        || points.is_empty()
        || triangles.is_empty()
    {
        return;
    }
    let alpha_u8 = (alpha.clamp(0.0, 1.0) * 255.0).round() as u8;
    if alpha_u8 == 0 {
        return;
    }
    let amount_bucket = (obj.fill_texture_amount.clamp(0.0, 100.0) / 5.0).round() as u8;
    if amount_bucket == 0 {
        return;
    }
    let key = FillTextureCacheKey {
        texture: obj.fill_texture,
        amount_bucket,
        transparent: obj.fill_texture_transparent,
        dark_fill: fill_is_dark(obj),
    };
    let cache_id = egui::Id::unique("firecraft_fill_texture_tile_cache");
    let ctx = painter.ctx().clone();
    // Never call `ctx.load_texture(...)` inside `ctx.data_mut(...)`: `egui::Context`
    // holds a `parking_lot::RwLock` during `data_mut`, and re-entering the context
    // inside the closure panics on single-threaded `wasm32` (`Parking not supported`).
    let cached_tex_id = ctx.data(|d| {
        d.get_temp::<std::collections::HashMap<FillTextureCacheKey, egui::TextureHandle>>(cache_id)
            .and_then(|map| map.get(&key).map(|h| h.id()))
    });
    let tex_id = if let Some(id) = cached_tex_id {
        id
    } else {
        let img = crate::textures::build_texture_tile(
            key.texture,
            f32::from(key.amount_bucket) * 5.0,
            key.transparent,
            key.dark_fill,
        );
        let opts = egui::TextureOptions {
            wrap_mode: egui::TextureWrapMode::Repeat,
            ..egui::TextureOptions::LINEAR
        };
        let handle = ctx.load_texture(
            format!(
                "fc_fill_tex_{:?}_{}_{}_{}",
                key.texture, key.amount_bucket, key.transparent, key.dark_fill
            ),
            img,
            opts,
        );
        let id = handle.id();
        ctx.data_mut(|d| {
            let map = d.get_temp_mut_or_default::<std::collections::HashMap<
                FillTextureCacheKey,
                egui::TextureHandle,
            >>(cache_id);
            if map.len() > 64 {
                map.clear();
            }
            map.insert(key, handle);
        });
        id
    };

    let inv_tile = 1.0 / (crate::textures::TEXTURE_TILE_SIZE_F * zoom.max(0.01));
    let angle_rad = -obj.fill_texture_angle.to_radians();
    let (sin_a, cos_a) = angle_rad.sin_cos();
    let mut center_acc = Vec2::ZERO;
    if !points.is_empty() && obj.fill_texture_angle.abs() > 1e-4 {
        for &p in points {
            center_acc += p.to_vec2();
        }
        center_acc /= points.len() as f32;
    }
    let uv_origin = if obj.fill_texture_angle.abs() > 1e-4 {
        center_acc
    } else {
        origin
    };
    let tint = Color32::from_white_alpha(alpha_u8);
    let mut mesh = egui::Mesh::with_texture(tex_id);
    mesh.vertices.reserve(points.len());
    for &p in points {
        let dx = p.x - uv_origin.x;
        let dy = p.y - uv_origin.y;
        let (rx, ry) = if obj.fill_texture_angle.abs() > 1e-4 {
            (dx * cos_a - dy * sin_a, dx * sin_a + dy * cos_a)
        } else {
            (dx, dy)
        };
        let uv = pos2(rx * inv_tile, ry * inv_tile);
        mesh.vertices.push(egui::epaint::Vertex {
            pos: p,
            uv,
            color: tint,
        });
    }
    mesh.indices.reserve(triangles.len() * 3);
    for &[a, b, c] in triangles {
        if a < points.len() && b < points.len() && c < points.len() {
            mesh.indices.push(a as u32);
            mesh.indices.push(b as u32);
            mesh.indices.push(c as u32);
        }
    }
    if !mesh.indices.is_empty() {
        painter.add(egui::Shape::mesh(mesh));
    }
}

fn paint_styled_polyline(
    painter: &Painter,
    pts: &[Pos2],
    closed: bool,
    sw: f32,
    color: Color32,
    style: crate::doc::StrokeStyle,
    edge: f32,
) {
    if pts.len() < 2 {
        return;
    }
    let draw_stroke = Stroke::new(
        if style == crate::doc::StrokeStyle::Calligraphy {
            (sw * 1.35).max(1.5)
        } else {
            sw
        },
        color,
    );
    if matches!(
        style,
        crate::doc::StrokeStyle::Dashed | crate::doc::StrokeStyle::Dotted
    ) {
        let (dash_len, gap_len) = if style == crate::doc::StrokeStyle::Dashed {
            ((sw * 3.5).max(6.0), (sw * 2.2).max(4.0))
        } else {
            (sw.max(1.5), (sw * 2.2).max(3.5))
        };
        let period = dash_len + gap_len;
        let seg_count = if closed { pts.len() } else { pts.len() - 1 };
        let mut phase = 0.0_f32;
        for i in 0..seg_count {
            let a = pts[i];
            let b = pts[(i + 1) % pts.len()];
            let delta = b - a;
            let len = delta.length();
            if len < 0.01 {
                continue;
            }
            let dir = delta / len;
            let mut dist = 0.0_f32;
            while dist < len {
                let in_period = phase % period;
                if in_period < dash_len {
                    let seg_end = (dist + (dash_len - in_period)).min(len);
                    let p0 = a + dir * dist;
                    let p1 = a + dir * seg_end;
                    painter.line_segment([p0, p1], draw_stroke);
                    phase += seg_end - dist;
                    dist = seg_end;
                } else {
                    let skip = (period - in_period).min(len - dist);
                    phase += skip;
                    dist += skip;
                }
            }
        }
        return;
    }
    if matches!(
        style,
        crate::doc::StrokeStyle::BasicSoft | crate::doc::StrokeStyle::PixelSoft
    ) || edge > 0.0
    {
        let soft = ((edge / 100.0).max(0.35) * sw * 1.4).max(1.5);
        let halo = Color32::from_rgba_unmultiplied(
            color.r(),
            color.g(),
            color.b(),
            ((color.a() as f32) * 0.28) as u8,
        );
        if closed {
            painter.add(egui::Shape::closed_line(
                pts.to_vec(),
                Stroke::new(sw + soft, halo),
            ));
        } else {
            painter.add(egui::Shape::line(
                pts.to_vec(),
                Stroke::new(sw + soft, halo),
            ));
        }
    }
    if closed {
        painter.add(egui::Shape::closed_line(pts.to_vec(), draw_stroke));
    } else {
        painter.add(egui::Shape::line(pts.to_vec(), draw_stroke));
    }
}

/// True when `doc_pos` is over the center `(+)` behavior handle of a selected Hotspot or Slice.
pub fn hit_test_slice_behavior_handle(app: &FireCraft, doc_pos: Vec2) -> bool {
    if !app.show_slices || !app.show_slice_overlay {
        return false;
    }
    let Some(obj) = app.selected_object() else {
        return false;
    };
    let Shape::Slice { min, max, .. } = obj.kind else {
        return false;
    };
    let center = (min + max) * 0.5;
    let tol = 8.0 / app.doc().zoom.max(0.1);
    (doc_pos - center).length() <= tol
}

#[path = "canvas/hit_test.rs"]
pub mod hit_test;
pub use hit_test::*;

#[path = "canvas/context_menu.rs"]
mod context_menu;
use context_menu::canvas_context_menu;

pub fn tool_button(
    ui: &mut egui::Ui,
    icon: icons::Icon,
    active: bool,
    tip: &str,
) -> egui::Response {
    let size = egui::vec2(26.0, 26.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::selected(egui::Role::Button, true, active, tip));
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
#[path = "canvas/tests.rs"]
mod tests;
