//! The canvas viewport: page rendering, checkerboard transparency, live effects,
//! web slices & hotspots, 8-handle transform boxes, subselection nodes, rulers, grid and guides.

use crate::app::{CanvasViewMode, DragKind, FireCraft, PreviewOverlayMode, Tool};
use crate::constants;
use crate::doc::{GradientFill, LiveEffect, Obj, Shape};
use crate::geometry::{point_in_polygon, triangulate_simple_polygon};
use crate::icons;
use eframe::egui::{
    self, Align2, Color32, FontId, Painter, Pos2, Rect, Sense, Stroke, TextureHandle, Vec2, pos2,
};
use std::time::Duration;

#[derive(Clone, Copy)]
struct TouchContextHold {
    started_at: f64,
    start_pos: Pos2,
    triggered: bool,
}

fn touch_context_hold(
    ui: &egui::Ui,
    pointer_pos: Pos2,
    multi_touch: bool,
    allow_start: bool,
) -> Option<Pos2> {
    let hold_id = ui.make_persistent_id("canvas_touch_context_hold");
    let (time, start, ended, down) = ui.input(|input| {
        let start = input.events.iter().find_map(|event| match event {
            egui::Event::Touch {
                phase: egui::TouchPhase::Start,
                pos,
                ..
            } => Some(*pos),
            _ => None,
        });
        let ended = input.events.iter().any(|event| {
            matches!(
                event,
                egui::Event::Touch {
                    phase: egui::TouchPhase::End | egui::TouchPhase::Cancel,
                    ..
                }
            )
        });
        (input.time, start, ended, input.pointer.primary_down())
    });
    let mut hold = ui
        .ctx()
        .data(|data| data.get_temp::<TouchContextHold>(hold_id));
    if multi_touch || ended || !down {
        hold = None;
    } else if let Some(start_pos) = start.filter(|_| allow_start) {
        hold = Some(TouchContextHold {
            started_at: time,
            start_pos,
            triggered: false,
        });
        ui.ctx().request_repaint_after(Duration::from_millis(560));
    }
    let opened = if let Some(mut candidate) = hold {
        if (pointer_pos - candidate.start_pos).length() > 14.0 {
            hold = None;
            None
        } else if !candidate.triggered && time - candidate.started_at >= 0.55 {
            candidate.triggered = true;
            hold = Some(candidate);
            Some(candidate.start_pos)
        } else {
            hold = Some(candidate);
            None
        }
    } else {
        None
    };
    ui.ctx().data_mut(|data| {
        if let Some(candidate) = hold {
            data.insert_temp(hold_id, candidate);
        } else {
            data.remove::<TouchContextHold>(hold_id);
        }
    });
    opened
}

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
                app.grid_color,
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
        let multi_touch = i.multi_touch();
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.pointer.is_decidedly_dragging(),
            i.pointer.primary_released(),
            i.pointer.secondary_clicked(),
            i.pointer.button_down(egui::PointerButton::Middle),
            i.pointer.delta(),
            multi_touch
                .map(|gesture| gesture.center_pos)
                .or_else(|| i.pointer.interact_pos())
                .or_else(|| i.pointer.latest_pos())
                .unwrap_or(Pos2::ZERO),
            i.modifiers.alt,
            i.modifiers.ctrl,
            i.modifiers.shift,
            i.key_down(egui::Key::Space),
            i.smooth_scroll_delta(),
            i.zoom_delta(),
            multi_touch.map_or(Vec2::ZERO, |gesture| gesture.translation_delta),
            multi_touch.is_some(),
            i.events.iter().any(|event| {
                matches!(
                    event,
                    egui::Event::Touch {
                        phase: egui::TouchPhase::Start,
                        ..
                    }
                )
            }),
            multi_touch.map(|gesture| gesture.center_pos),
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
        multi_touch_delta,
        multi_touch_active,
        touch_pointer,
        multi_touch_center,
    ) = pointer;
    let pressed = pressed && !multi_touch_active;
    let down = down && !multi_touch_active;
    let released = released && !multi_touch_active;

    if multi_touch_active && (app.drag.is_some() || app.pen_drag_anchor.is_some()) {
        app.cancel_active_gesture();
    }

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
        } else if matches!(
            app.tool,
            Tool::Select | Tool::Scale | Tool::Mirror | Tool::Skew
        ) && hit_test_rotate_handle(app, doc_pos)
        {
            #[cfg(not(target_arch = "wasm32"))]
            ui.ctx()
                .set_cursor_image(Some(crate::cursor::rotation_image()));
            #[cfg(target_arch = "wasm32")]
            {
                ui.ctx().set_cursor_image(None);
                cursor_overlay = Some(crate::cursor::CursorOverlay::Rotate);
            }
        } else if app.tool == Tool::NineSlice
            && let Some(obj) = app.selected_object()
            && let Some((lo, hi)) = obj.bounds()
            && {
                let size = hi - lo;
                let ref_size = obj.bitmap_pixel_size().unwrap_or(size);
                let scale = Vec2::new(size.x / ref_size.x.max(1.0), size.y / ref_size.y.max(1.0));
                let insets = obj.nine_slice.unwrap_or([
                    ref_size.x * 0.25,
                    ref_size.y * 0.25,
                    ref_size.x * 0.25,
                    ref_size.y * 0.25,
                ]);
                let hit_tol = 10.0 / zoom.max(0.1);
                let near_v = ((doc_pos.x - (lo.x + insets[0] * scale.x)).abs() <= hit_tol
                    || (doc_pos.x - (hi.x - insets[2] * scale.x)).abs() <= hit_tol)
                    && doc_pos.y >= lo.y - hit_tol
                    && doc_pos.y <= hi.y + hit_tol;
                let near_h = ((doc_pos.y - (lo.y + insets[1] * scale.y)).abs() <= hit_tol
                    || (doc_pos.y - (hi.y - insets[3] * scale.y)).abs() <= hit_tol)
                    && doc_pos.x >= lo.x - hit_tol
                    && doc_pos.x <= hi.x + hit_tol;
                if near_v {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeHorizontal);
                    true
                } else if near_h {
                    ui.ctx().set_cursor_icon(egui::CursorIcon::ResizeVertical);
                    true
                } else {
                    false
                }
            }
        {
            // Cursor already set above for 9-slice guide hover.
        } else if matches!(
            app.tool,
            Tool::Select
                | Tool::Scale
                | Tool::Mirror
                | Tool::Skew
                | Tool::Distort
                | Tool::NineSlice
        ) && let Some(h) = hit_test_handle(app, doc_pos)
        {
            let icon = match app.tool {
                Tool::Skew => match h {
                    1 | 5 => egui::CursorIcon::ResizeHorizontal,
                    3 | 7 => egui::CursorIcon::ResizeVertical,
                    _ => egui::CursorIcon::Move,
                },
                Tool::Distort => egui::CursorIcon::Grab,
                _ => resize_handle_cursor(h),
            };
            ui.ctx().set_cursor_icon(icon);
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
                    if touch_pointer {
                        app.on_pointer_down_with_touch(
                            doc_pos,
                            pointer_pos.to_vec2(),
                            alt,
                            ctrl,
                            shift,
                            true,
                        );
                    } else {
                        app.on_pointer_down(doc_pos, pointer_pos.to_vec2(), alt, ctrl, shift);
                    }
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
            let touch_context_menu_pos = touch_context_hold(
                ui,
                pointer_pos,
                multi_touch_active,
                app.drag.as_ref().is_some_and(|drag| {
                    matches!(
                        drag.kind,
                        DragKind::Move | DragKind::Resize(_) | DragKind::Rotate | DragKind::Marquee
                    )
                }),
            );
            if let Some(menu_pos) = touch_context_menu_pos {
                app.cancel_active_gesture();
                app.context_menu_pos = Some(menu_pos);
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
                let before = multi_touch_center
                    .map(|center| (center - pointer_origin.to_pos2()) / zoom)
                    .unwrap_or(doc_pos);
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
        if multi_touch_active && multi_touch_delta.length_sq() > 0.01 {
            app.doc_mut().pan += multi_touch_delta;
            ui.ctx().request_repaint();
        }
    } else {
        app.cursor_doc_pos = None;
    }

    // Drag-and-drop OUT of Shapes panel onto the canvas (inserts a copy at the drop point
    // without removing the shape from the Shapes panel).
    if let Some(dragged_shape) = app.dragged_shape {
        let ptr_pos = ui.input(|i| i.pointer.latest_pos());
        let ptr_released = ui.input(|i| i.pointer.any_released() || !i.pointer.primary_down());
        if ptr_released {
            app.dragged_shape = None;
            if let Some(p) = ptr_pos
                && content_rect.contains(p)
            {
                let drop_doc = (p - origin.to_pos2()) / zoom.max(0.05);
                match dragged_shape {
                    crate::app::DraggedShape::Builtin(kind) => {
                        app.insert_auto_shape_at(kind, drop_doc);
                    }
                    crate::app::DraggedShape::Custom(idx) => {
                        app.insert_custom_shape_at(idx, Some(drop_doc));
                    }
                }
            }
        } else if let Some(p) = ptr_pos
            && content_rect.contains(p)
        {
            let col = app.palette.accent;
            painter.circle_stroke(p, 10.0, Stroke::new(1.5, col));
            painter.line_segment(
                [pos2(p.x - 14.0, p.y), pos2(p.x + 14.0, p.y)],
                Stroke::new(1.0, col),
            );
            painter.line_segment(
                [pos2(p.x, p.y - 14.0), pos2(p.x, p.y + 14.0)],
                Stroke::new(1.0, col),
            );
        }
    }

    // Drag-and-drop FROM canvas INTO the Shapes panel: save a reusable copy and snap the
    // canvas object back to its pre-drag position.
    if app.drag.as_ref().is_some_and(|d| d.kind == DragKind::Move)
        && let Some(shapes_rect) = app.shapes_panel_rect
        && let Some(p) = ui.input(|i| i.pointer.latest_pos())
        && shapes_rect.contains(p)
        && ui.input(|i| i.pointer.any_released())
    {
        let saved = app.add_selected_to_custom_shapes();
        app.cancel_active_gesture();
        if saved {
            app.status = "Saved dragged object to Shapes panel".to_string();
        }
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
                        let clip = painter.with_clip_rect(content_rect);
                        let r = (doc_r * zoom).max(3.0);
                        clip.circle_stroke(
                            c,
                            r + 0.8,
                            Stroke::new(1.5, Color32::from_rgba_unmultiplied(15, 23, 42, 210)),
                        );
                        clip.circle_stroke(c, r, Stroke::new(1.0, Color32::WHITE));
                    }
                } else if drag.path.len() > 1 {
                    let clip = painter.with_clip_rect(content_rect);
                    let pts: Vec<Pos2> = drag
                        .path
                        .iter()
                        .map(|p| to_screen(origin, zoom, *p))
                        .collect();
                    if app.tool == Tool::Eraser {
                        let preview_color = Color32::from_rgba_unmultiplied(245, 245, 245, 110);
                        clip.add(egui::Shape::line(
                            pts,
                            Stroke::new((app.brush_size * zoom).max(1.0), preview_color),
                        ));
                        if let Some(cur) = drag.path.last() {
                            let c = to_screen(origin, zoom, *cur);
                            let r = (app.brush_size * 0.5 * zoom).max(2.0);
                            match app.eraser_shape {
                                crate::app::BrushShape::Round => {
                                    clip.circle_stroke(
                                        c,
                                        r,
                                        Stroke::new(1.0, Color32::from_rgb(240, 240, 240)),
                                    );
                                }
                                crate::app::BrushShape::Square => {
                                    clip.rect_stroke(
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
                        // Smooth midpoint-quadratic preview matching the committed freehand curve.
                        let smooth_pts: Vec<Pos2> = if drag.path.len() >= 3 {
                            let mut out = Vec::with_capacity(drag.path.len() * 4);
                            let mut prev_mid = drag.path[0];
                            out.push(to_screen(origin, zoom, prev_mid));
                            for i in 1..(drag.path.len() - 1) {
                                let p1 = drag.path[i];
                                let p2 = drag.path[i + 1];
                                let next_mid = (p1 + p2) * 0.5;
                                for q in crate::app::FireCraft::quad_bezier_points(
                                    prev_mid, p1, next_mid, 3.0,
                                )
                                .into_iter()
                                .skip(1)
                                {
                                    out.push(to_screen(origin, zoom, q));
                                }
                                prev_mid = next_mid;
                            }
                            if let Some(last) = drag.path.last() {
                                out.push(to_screen(origin, zoom, *last));
                            }
                            out
                        } else {
                            pts
                        };
                        clip.add(egui::Shape::line(
                            smooth_pts,
                            Stroke::new(stroke_w, preview_color),
                        ));
                        // Live circular cursor ring at active brush tip during drag.
                        if let Some(cur) = drag.path.last() {
                            let c = to_screen(origin, zoom, *cur);
                            let r = (app.brush_size * 0.5 * zoom).max(2.0);
                            clip.circle_stroke(
                                c,
                                r + 0.8,
                                Stroke::new(1.2, Color32::from_rgba_unmultiplied(15, 23, 42, 180)),
                            );
                            clip.circle_stroke(c, r, Stroke::new(1.0, Color32::WHITE));
                        }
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

    // Live hover footprint ring for Brush, Pencil, Eraser, retouch, Freeform, Reshape Area, and Path Scrubber tools.
    if app.drag.is_none()
        && matches!(
            app.tool,
            Tool::Brush
                | Tool::Pencil
                | Tool::Eraser
                | Tool::Blur
                | Tool::Sharpen
                | Tool::Dodge
                | Tool::Burn
                | Tool::Smudge
                | Tool::Stamp
                | Tool::Freeform
                | Tool::ReshapeArea
                | Tool::PathScrubberAdd
                | Tool::PathScrubberSub
        )
        && let Some(dp) = app.cursor_doc_pos
    {
        let c = to_screen(origin, zoom, dp);
        let doc_r = match app.tool {
            Tool::Freeform => (app.brush_size * 1.6).max(16.0),
            Tool::ReshapeArea => (app.brush_size * 2.5).max(24.0),
            Tool::PathScrubberAdd | Tool::PathScrubberSub => (app.brush_size * 0.5).max(8.0),
            _ => app.brush_size * 0.5,
        };
        let clip = painter.with_clip_rect(content_rect);
        let r = (doc_r * zoom).max(2.5);
        let is_square =
            app.tool == Tool::Eraser && app.eraser_shape == crate::app::BrushShape::Square;
        if is_square {
            let sr = Rect::from_center_size(c, Vec2::splat(r * 2.0));
            clip.rect_stroke(
                sr.expand(0.8),
                0.0,
                Stroke::new(1.4, Color32::from_rgba_unmultiplied(15, 23, 42, 180)),
                egui::StrokeKind::Middle,
            );
            clip.rect_stroke(
                sr,
                0.0,
                Stroke::new(1.0, Color32::WHITE),
                egui::StrokeKind::Middle,
            );
        } else {
            clip.circle_stroke(
                c,
                r + 0.8,
                Stroke::new(1.4, Color32::from_rgba_unmultiplied(15, 23, 42, 180)),
            );
            clip.circle_stroke(c, r, Stroke::new(1.0, app.palette.selection));
        }
    }

    // Live Eyedropper color loupe & Paint Bucket target indicator when hovering canvas.
    if matches!(app.tool, Tool::Picker | Tool::Fill)
        && let Some(dp) = app.cursor_doc_pos
        && let Some(cp) = ui.ctx().pointer_hover_pos().filter(|p| rect.contains(*p))
    {
        if app.tool == Tool::Picker {
            let (sampled, _) = app.sample_color_at(dp);
            let [sr, sg, sb, _] = sampled.to_srgba_unmultiplied();
            let hex = crate::colors::hex_of(sampled);
            let hint = match app.pending_eyedropper {
                Some((crate::app::EyedropperTarget::SelectedFill, _)) => "Click to set Fill",
                Some((crate::app::EyedropperTarget::SelectedStroke, _)) => "Click to set Stroke",
                Some((crate::app::EyedropperTarget::CanvasBg, _)) => "Click to set Canvas BG",
                Some((crate::app::EyedropperTarget::GradientStop, _)) => {
                    "Click to set Gradient Stop"
                }
                Some((crate::app::EyedropperTarget::LiveEffectColor { .. }, _)) => {
                    "Click to set Filter"
                }
                None => "Shift = Stroke",
            };
            let badge_pos = pos2(cp.x + 14.0, cp.y + 12.0);
            let galley = painter.layout_no_wrap(
                format!("{hex}  ({hint})"),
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
            painter.rect_filled(sw_rect, 1.5, Color32::from_rgb(sr, sg, sb));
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

fn ctx_menu_row(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
) -> bool {
    ctx_menu_row_sized(ui, p, enabled, label, shortcut, 252.0)
}

fn ctx_submenu_row(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
) -> bool {
    ctx_menu_row_sized(ui, p, enabled, label, shortcut, 212.0)
}

fn ctx_menu_row_sized(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    enabled: bool,
    label: &str,
    shortcut: &str,
    min_width: f32,
) -> bool {
    // Size from the text, never from available_width(): inside an egui
    // submenu popup the available width is unconstrained, so rows used to
    // allocate thousands of pixels and stretch the flyout absurdly wide.
    let needed = 44.0
        + label.chars().count() as f32 * 6.1
        + if shortcut.is_empty() {
            0.0
        } else {
            shortcut.chars().count() as f32 * 6.4 + 8.0
        };
    let width = needed.clamp(min_width * 0.62, 300.0);
    let (rect, resp) = ui.allocate_exact_size(Vec2::new(width, 22.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, label));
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
            FontId::proportional(11.0),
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
    let is_slice = sel_obj.as_ref().is_some_and(|o| {
        matches!(
            o.kind,
            Shape::Slice {
                is_hotspot: false,
                ..
            }
        )
    });
    let is_hotspot = sel_obj.as_ref().is_some_and(|o| {
        matches!(
            o.kind,
            Shape::Slice {
                is_hotspot: true,
                ..
            }
        )
    });
    let cur_hotspot_shape = sel_obj.as_ref().and_then(|o| match o.kind {
        Shape::Slice {
            is_hotspot: true,
            hotspot_shape,
            ..
        } => Some(hotspot_shape),
        _ => None,
    });
    let is_path = sel_obj
        .as_ref()
        .is_some_and(|o| matches!(o.kind, Shape::Path { .. }));
    let is_locked = sel_obj.as_ref().is_some_and(|o| o.locked);

    let is_tool_zoom = matches!(app.tool, Tool::Zoom | Tool::Hand);
    let is_tool_bitmap_sel = matches!(
        app.tool,
        Tool::Marquee | Tool::OvalMarquee | Tool::Lasso | Tool::PolygonLasso | Tool::Wand
    ) && app.bitmap_selection.is_some();
    let is_tool_crop = app.tool == Tool::Crop;
    let is_tool_stamp = app.tool == Tool::Stamp;
    let is_tool_picker = app.tool == Tool::Picker;

    let p = app.palette;
    let screen = ui.ctx().content_rect();
    let est_h =
        if is_tool_zoom || is_tool_bitmap_sel || is_tool_crop || is_tool_stamp || is_tool_picker {
            240.0
        } else if !has_sel {
            380.0
        } else if is_hotspot || is_slice {
            360.0
        } else {
            520.0
        };
    let clamped_pos = pos2(
        menu_pos
            .x
            .clamp(screen.left() + 4.0, (screen.right() - 268.0).max(4.0)),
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
        ui.set_max_width(268.0);
        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
        ui.with_layout(egui::Layout::top_down_justified(egui::Align::Min), |ui| {
            if ctx_menu_row(ui, p, !app.session().undo.is_empty(), "Undo", "Ctrl+Z") {
                app.undo_action();
                close_menu = true;
            }
            if ctx_menu_row(ui, p, !app.session().redo.is_empty(), "Redo", "Ctrl+Y") {
                app.redo_action();
                close_menu = true;
            }
            ui.separator();
            if is_tool_zoom {
                // Exact Fireworks CS6 Zoom / Hand tool context menu
                if ctx_menu_row(ui, p, true, "Zoom In", "Ctrl+=") {
                    app.zoom_by(crate::constants::ZOOM_STEP);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Zoom Out", "Ctrl+-") {
                    app.zoom_by(1.0 / crate::constants::ZOOM_STEP);
                    close_menu = true;
                }
                ui.separator();
                ui.menu_button("  Magnification", |ui| {
                    let cur_pct = (app.doc().zoom * 100.0).round() as u32;
                    for pct in [25u32, 50, 66, 100, 150, 200, 400, 800, 1600] {
                        let prefix = if cur_pct == pct { "✓ " } else { "   " };
                        let sc = if pct == 100 { "Ctrl+1" } else { "" };
                        if ctx_submenu_row(ui, p, true, &format!("{prefix}{pct}%"), sc) {
                            app.set_zoom(pct as f32 / 100.0);
                            close_menu = true;
                            ui.close();
                        }
                    }
                });
                if ctx_menu_row(ui, p, has_sel, "Fit Selection", "Ctrl+Alt+0") {
                    app.fit_selection_in_window();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Fit All", "Ctrl+0") {
                    app.fit_in_window();
                    close_menu = true;
                }
            } else if is_tool_bitmap_sel {
                ui.label(
                    egui::RichText::new("  Bitmap Selection")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, true, "Select Inverse", "Ctrl+Shift+I") {
                    app.select_inverse();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Deselect", "Ctrl+D") {
                    app.bitmap_selection = None;
                    app.status = "Deselected bitmap marquee".to_string();
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Cut Pixels", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Copy Pixels", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Erase Selected Pixels", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Crop Bitmap to Selection", "") {
                    app.crop_selected_bitmap();
                    close_menu = true;
                }
            } else if is_tool_crop {
                ui.label(
                    egui::RichText::new("  Crop Tool")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, true, "Fit Canvas to Contents", "Ctrl+Alt+F") {
                    app.fit_canvas_to_contents();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Canvas Size…", "") {
                    app.open_canvas_size_dialog();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Image Size…", "") {
                    app.open_image_size_dialog();
                    close_menu = true;
                }
            } else if is_tool_stamp {
                ui.label(
                    egui::RichText::new("  Rubber Stamp")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(
                    ui,
                    p,
                    app.stamp_source.is_some(),
                    "Reset Clone Source",
                    "Alt+Click",
                ) {
                    app.stamp_source = None;
                    app.stamp_offset = None;
                    app.status =
                        "Rubber Stamp source cleared — click canvas to pick source".to_string();
                    close_menu = true;
                }
                let aligned_lbl = if app.stamp_aligned {
                    "✓ Source Aligned"
                } else {
                    "   Source Aligned"
                };
                if ctx_menu_row(ui, p, true, aligned_lbl, "") {
                    app.stamp_aligned = !app.stamp_aligned;
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(ui, p, true, "Increase Brush Size", "]") {
                    app.brush_size = (app.brush_size + 4.0).min(128.0);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Decrease Brush Size", "[") {
                    app.brush_size = (app.brush_size - 4.0).max(1.0);
                    close_menu = true;
                }
            } else if is_tool_picker {
                ui.label(
                    egui::RichText::new("  Eyedropper")
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, true, "Swap Fill & Stroke", "X") {
                    std::mem::swap(&mut app.fill, &mut app.stroke);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Default Colors (White / Black)", "D") {
                    app.fill = Color32::WHITE;
                    app.stroke = Color32::BLACK;
                    close_menu = true;
                }
            } else if has_sel && (is_hotspot || is_slice) {
                // Dedicated CS6 dynamic context menu for Hotspots and Web Slices
                let kind_title = if is_hotspot { "Hotspot" } else { "Web Slice" };
                ui.label(
                    egui::RichText::new(format!("  {kind_title}"))
                        .small()
                        .strong()
                        .color(p.accent),
                );
                ui.separator();
                if ctx_menu_row(ui, p, true, "Cut", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Copy", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Duplicate", "Ctrl+Alt+D") {
                    app.duplicate_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Delete", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                ui.separator();
                if let Some(Shape::Slice {
                    url,
                    alt,
                    target,
                    format,
                    ..
                }) = sel_obj.as_ref().map(|o| &o.kind)
                {
                    let mut u_edit = url.clone();
                    let mut a_edit = alt.clone();
                    let t_edit = target.clone();
                    let f_edit = format.clone();
                    let mut link_changed = false;
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Link:").small().color(p.text_dim));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut u_edit)
                                .hint_text("https://…")
                                .desired_width(184.0),
                        );
                        if r.gained_focus() {
                            app.push_undo("Edit Hotspot/Slice Link");
                        }
                        link_changed |= r.changed();
                    });
                    ui.horizontal(|ui| {
                        ui.add_space(6.0);
                        ui.label(egui::RichText::new("Alt:  ").small().color(p.text_dim));
                        let r = ui.add(
                            egui::TextEdit::singleline(&mut a_edit)
                                .hint_text("Alt / tooltip")
                                .desired_width(184.0),
                        );
                        if r.gained_focus() {
                            app.push_undo("Edit Hotspot/Slice Alt");
                        }
                        link_changed |= r.changed();
                    });
                    if link_changed {
                        app.set_selected_slice_details(u_edit, a_edit, t_edit, f_edit);
                    }
                    ui.separator();
                }
                if is_hotspot {
                    ui.menu_button("  Hotspot Shape", |ui| {
                        for hs in crate::doc::HotspotShape::ALL {
                            let prefix = if cur_hotspot_shape == Some(hs) {
                                "✓ "
                            } else {
                                "   "
                            };
                            if ctx_submenu_row(ui, p, true, &format!("{prefix}{}", hs.label()), "")
                            {
                                app.set_selected_hotspot_shape(hs);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                } else {
                    if ctx_menu_row(ui, p, true, "Export Slice (Optimize Panel)…", "") {
                        app.focus_or_open_panel(crate::app::PanelId::Optimize);
                        close_menu = true;
                    }
                }
                if ctx_menu_row(ui, p, true, "Add Swap Image Behavior…", "") {
                    app.add_selected_slice_behavior(crate::doc::WebBehavior {
                        event: "onMouseOver".to_string(),
                        action: "Swap Image".to_string(),
                        info: "State 2".to_string(),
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
                if ctx_menu_row(ui, p, true, "Add Status Bar Message…", "") {
                    app.add_selected_slice_behavior(crate::doc::WebBehavior {
                        event: "onMouseOver".to_string(),
                        action: "Set Text of Status Bar".to_string(),
                        info: "Ready".to_string(),
                    });
                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Assign URL…", "") {
                    app.focus_or_open_panel(crate::app::PanelId::Url);
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Behaviors Panel…", "Shift+F3") {
                    app.focus_or_open_panel(crate::app::PanelId::Behaviors);
                    close_menu = true;
                }
                ui.separator();
                if ctx_menu_row(
                    ui,
                    p,
                    true,
                    if app.show_slices {
                        "Hide Web Layer"
                    } else {
                        "Show Web Layer"
                    },
                    "2",
                ) {
                    app.show_slices = !app.show_slices;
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
            } else if has_sel {
                if ctx_menu_row(ui, p, true, "Cut", "Ctrl+X") {
                    app.cut_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Copy", "Ctrl+C") {
                    app.copy_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Paste", "Ctrl+V") {
                    app.paste();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Duplicate", "Ctrl+Alt+D") {
                    app.duplicate_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Clone", "Ctrl+Shift+D") {
                    app.clone_selected();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Delete", "Del") {
                    app.delete_selected();
                    close_menu = true;
                }
                if app.clipboard.is_some()
                    && ctx_menu_row(ui, p, true, "Paste Attributes", "Ctrl+Alt+Shift+V")
                {
                    app.paste_attributes();
                    close_menu = true;
                }
                ui.separator();
                if multi_sel && ctx_menu_row(ui, p, true, "Group", "Ctrl+G") {
                    app.group_selected();
                    close_menu = true;
                }
                if is_group && ctx_menu_row(ui, p, true, "Ungroup", "Ctrl+Shift+G") {
                    app.ungroup_selected();
                    close_menu = true;
                }
                ui.menu_button("  Arrange", |ui| {
                    if ctx_submenu_row(ui, p, true, "Bring to Front", "Ctrl+Shift+↑") {
                        app.reorder_selected(true);
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Bring Forward", "Ctrl+↑") {
                        app.reorder_selected_step(true);
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Send Backward", "Ctrl+↓") {
                        app.reorder_selected_step(false);
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Send to Back", "Ctrl+Shift+↓") {
                        app.reorder_selected(false);
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.menu_button("  Transform", |ui| {
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CW", "Ctrl+9") {
                        app.rotate_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CCW", "Ctrl+7") {
                        app.rotate_ccw_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Flip Horizontal", "") {
                        app.flip_horizontal();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Flip Vertical", "") {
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
                    if ctx_menu_row(ui, p, true, "Toggle Underline", "") {
                        app.toggle_selected_text_underline();
                        close_menu = true;
                    }
                } else if is_bitmap {
                    ui.menu_button("  Bitmap Filter", |ui| {
                        for (tool, lbl) in [
                            (Tool::Sharpen, "Sharpen Bitmap"),
                            (Tool::Blur, "Blur Bitmap"),
                            (Tool::Dodge, "Dodge (+15%)"),
                            (Tool::Burn, "Burn (-15%)"),
                        ] {
                            if ctx_submenu_row(ui, p, true, lbl, "") {
                                app.run_bitmap_filter(tool);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                    if ctx_menu_row(ui, p, true, "Crop Selected Bitmap", "") {
                        app.crop_selected_bitmap();
                        close_menu = true;
                    }
                }
                ui.separator();
                if is_path && ctx_menu_row(ui, p, true, "Edit Path Points (Subselect)", "A") {
                    app.set_tool(Tool::Subselect);
                    close_menu = true;
                }
                if !is_bitmap && ctx_menu_row(ui, p, !is_path, "Convert to Path", "") {
                    app.convert_selected_to_path();
                    close_menu = true;
                }
                if multi_sel || is_path {
                    ui.menu_button("  Combine Paths", |ui| {
                        for (op, lbl, needs_two) in [
                            ("union", "Union", true),
                            ("intersect", "Intersect", true),
                            ("punch", "Punch", true),
                            ("crop", "Crop", true),
                            ("join", "Join Endpoints", false),
                            ("split", "Split Path", false),
                        ] {
                            if ctx_submenu_row(ui, p, !needs_two || multi_sel, lbl, "") {
                                app.combine_paths_op(op);
                                close_menu = true;
                                ui.close();
                            }
                        }
                    });
                }
                ui.menu_button("  Align Selection", |ui| {
                    for (op, lbl) in [
                        ("left", "Align Left"),
                        ("center_x", "Align Horizontal Center"),
                        ("right", "Align Right"),
                        ("top", "Align Top"),
                        ("center_y", "Align Vertical Center"),
                        ("bottom", "Align Bottom"),
                    ] {
                        if ctx_submenu_row(ui, p, true, lbl, "") {
                            app.align_selected_to_canvas(op);
                            close_menu = true;
                            ui.close();
                        }
                    }
                });
                if ctx_menu_row(ui, p, true, "Flatten Selection", "Ctrl+Alt+Shift+Z") {
                    app.flatten_selected_to_bitmap();
                    close_menu = true;
                }
                if ctx_menu_row(ui, p, true, "Convert to Symbol…", "F8") {
                    app.convert_selection_to_symbol();
                    close_menu = true;
                }
                ui.menu_button("  Symbol / Slice / Export", |ui| {
                    if ctx_submenu_row(ui, p, true, "Snap To Pixel", "") {
                        app.snap_selected_to_pixel();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Add Live Drop Shadow", "") {
                        app.add_live_effect(LiveEffect::DropShadow {
                            distance: 5.0,
                            angle_deg: 45.0,
                            blur: 5.0,
                            color: Color32::BLACK,
                            enabled: true,
                        });
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Insert Web Slice", "") {
                        app.insert_slice(false);
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Copy Selection as SVG", "") {
                        app.copy_selected_svg();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Copy CSS Properties", "Ctrl+Shift+C") {
                        app.copy_selected_css();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Export as SVG (.svg)", "") {
                        app.export_selected_as("svg");
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Export as PNG (.png)", "") {
                        app.export_selected_as("png");
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Export as WebP (.webp)", "") {
                        app.export_selected_as("webp");
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Export as JPEG (.jpg)", "") {
                        app.export_selected_as("jpg");
                        close_menu = true;
                        ui.close();
                    }
                });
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
                let has_objects = app
                    .doc()
                    .page()
                    .layers
                    .iter()
                    .any(|l| !l.objects.is_empty());
                if ctx_menu_row(ui, p, true, "Paste", "Ctrl+V") {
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
                ui.menu_button("  Magnification", |ui| {
                    if ctx_submenu_row(ui, p, has_sel || has_objects, "Fit Selection", "Ctrl+0") {
                        app.fit_selection_in_window();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Fit All", "Ctrl+Alt+0") {
                        app.fit_in_window();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    let zoom_levels: &[(f32, &str, &str)] = &[
                        (0.06, "6%", ""),
                        (0.12, "12%", ""),
                        (0.25, "25%", ""),
                        (0.50, "50%", "Ctrl+5"),
                        (0.66, "66%", ""),
                        (1.00, "100%", "Ctrl+1"),
                        (1.50, "150%", ""),
                        (2.00, "200%", "Ctrl+2"),
                        (3.00, "300%", "Ctrl+3"),
                        (4.00, "400%", "Ctrl+4"),
                        (8.00, "800%", "Ctrl+8"),
                        (16.00, "1600%", "Ctrl+6"),
                        (32.00, "3200%", ""),
                        (64.00, "6400%", ""),
                    ];
                    for &(z, lbl, sc) in zoom_levels {
                        let active = (app.doc().zoom - z).abs() < 0.005;
                        let text = if active {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ctx_submenu_row(ui, p, true, &text, sc) {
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
                ui.menu_button("  Modify Canvas", |ui| {
                    if ctx_submenu_row(ui, p, true, "Image Size…", "") {
                        app.open_image_size_dialog();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Canvas Size…", "") {
                        app.open_canvas_size_dialog();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Canvas Color…", "") {
                        app.bottom_collapsed = false;
                        app.clear_selection();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Trim Canvas", "Ctrl+Alt+T") {
                        app.fit_canvas_to_contents();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Fit Canvas", "Ctrl+Alt+F") {
                        app.fit_canvas_to_contents();
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Rotate 180°", "") {
                        app.rotate_canvas_180();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CW", "") {
                        app.rotate_canvas_90();
                        close_menu = true;
                        ui.close();
                    }
                    if ctx_submenu_row(ui, p, true, "Rotate 90° CCW", "") {
                        app.rotate_canvas_ccw_90();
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
                ui.menu_button("  Toolbars", |ui| {
                    for (checked, lbl, sc, action) in [
                        (app.show_rulers, "Rulers", "Ctrl+Alt+R", 0u8),
                        (app.show_grid, "Grid", "Ctrl+Alt+G", 1u8),
                        (app.show_guides, "Guides", "Ctrl+;", 2u8),
                    ] {
                        let text = if checked {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ctx_submenu_row(ui, p, true, &text, sc) {
                            match action {
                                0 => app.show_rulers = !app.show_rulers,
                                1 => app.show_grid = !app.show_grid,
                                _ => app.show_guides = !app.show_guides,
                            }
                            close_menu = true;
                            ui.close();
                        }
                    }
                    ui.separator();
                    if ctx_submenu_row(ui, p, true, "Load FireCraft Demo", "") {
                        app.load_demo_showcase();
                        close_menu = true;
                        ui.close();
                    }
                });
                ui.menu_button("  Panels", |ui| {
                    use crate::app::PanelId;
                    let tools_lbl = if !app.tools_collapsed {
                        "✓ Tools"
                    } else {
                        "  Tools"
                    };
                    if ctx_submenu_row(ui, p, true, tools_lbl, "Ctrl+F2") {
                        app.tools_collapsed = !app.tools_collapsed;
                        close_menu = true;
                        ui.close();
                    }
                    let props_lbl = if !app.bottom_collapsed {
                        "✓ Properties"
                    } else {
                        "  Properties"
                    };
                    if ctx_submenu_row(ui, p, true, props_lbl, "Ctrl+F3") {
                        app.bottom_collapsed = !app.bottom_collapsed;
                        close_menu = true;
                        ui.close();
                    }
                    ui.separator();
                    for (pid, lbl, sc) in [
                        (PanelId::Optimize, "Optimize", "F6"),
                        (PanelId::Layers, "Layers", "F2"),
                        (PanelId::States, "States", "Shift+F2"),
                        (PanelId::History, "History", "Shift+F10"),
                        (PanelId::AutoShapes, "Auto Shapes", ""),
                        (PanelId::Styles, "Styles", "Ctrl+F11"),
                        (PanelId::CommonLibrary, "Library", "F7"),
                        (PanelId::Url, "URL", "Alt+Shift+F10"),
                        (PanelId::ColorMixer, "Color Mixer", "Shift+F9"),
                        (PanelId::Swatches, "Swatches", "Ctrl+F9"),
                        (PanelId::Info, "Info", "Alt+Shift+F12"),
                        (PanelId::Behaviors, "Behaviors", "Shift+F3"),
                    ] {
                        let open = app.is_panel_visible(pid);
                        let text = if open {
                            format!("✓ {lbl}")
                        } else {
                            format!("  {lbl}")
                        };
                        if ctx_submenu_row(ui, p, true, &text, sc) {
                            app.toggle_panel_visibility(pid);
                            close_menu = true;
                            ui.close();
                        }
                    }
                    let find_lbl = if app.show_find_replace {
                        "✓ Find and Replace"
                    } else {
                        "  Find and Replace"
                    };
                    if ctx_submenu_row(ui, p, true, find_lbl, "Ctrl+F") {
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
                        "Exit Application Full Screen"
                    } else {
                        "Application Full Screen"
                    },
                    "F11",
                ) {
                    app.toggle_window_fullscreen();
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

/// Returns the screen-space extrusion vectors of enabled `SolidShadow` effects
/// that appear above `eff_idx` in the filter stack, so a later `DropShadow` casts
/// around the combined `[object + SolidShadow]` silhouette instead of only the object.
fn preceding_solid_shadows(effects: &[LiveEffect], eff_idx: usize, zoom: f32) -> Vec<Vec2> {
    effects[..eff_idx]
        .iter()
        .filter_map(|e| match e {
            LiveEffect::SolidShadow {
                distance,
                angle_deg,
                enabled: true,
                ..
            } => {
                let rad = angle_deg.to_radians();
                Some(Vec2::new(distance * rad.cos(), distance * rad.sin()) * zoom)
            }
            _ => None,
        })
        .collect()
}

/// Computes the signed area of a screen-space polygon (positive = CW in +Y-down coordinates).
fn polygon_signed_area(pts: &[Pos2]) -> f32 {
    if pts.len() < 3 {
        return 0.0;
    }
    let mut sum = 0.0_f32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        sum += a.x * b.y - b.x * a.y;
    }
    sum * 0.5
}

/// Returns `true` when all consecutive edge turns share the same sign.
fn polygon_is_convex(pts: &[Pos2]) -> bool {
    if pts.len() < 3 {
        return false;
    }
    let mut sign = 0.0_f32;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        let c = pts[(i + 2) % pts.len()];
        let ab = b - a;
        let bc = c - b;
        let cross = ab.x * bc.y - ab.y * bc.x;
        if cross.abs() < 1e-4 {
            continue;
        }
        if sign == 0.0 {
            sign = cross;
        } else if sign * cross < 0.0 {
            return false;
        }
    }
    true
}

/// Extracts exact screen-space polygon vertices for vector shapes that can be
/// geometrically extruded along a `SolidShadow` or `DropShadow` vector without
/// discrete step stamping.
fn shape_screen_polygon(
    origin: Vec2,
    zoom: f32,
    obj: &Obj,
    expand_screen: f32,
) -> Option<Vec<Pos2>> {
    let expand_doc = expand_screen / zoom.max(0.01);
    match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } if *corner_radius <= 0.5 => {
            let a = to_screen(origin, zoom, *min);
            let b = to_screen(origin, zoom, *max);
            let r = Rect::from_min_max(a.min(b), a.max(b)).expand(expand_screen);
            Some(vec![
                r.left_top(),
                r.right_top(),
                r.right_bottom(),
                r.left_bottom(),
            ])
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
            .map(|p| to_screen(origin, zoom, p))
            .collect();
            (pts.len() >= 3).then_some(pts)
        }
        Shape::Path {
            points,
            closed: true,
            handles,
        } if points.len() > 2 && obj.path_holes.is_empty() => {
            let path_points = crate::geometry::flatten_path(
                points,
                handles,
                true,
                (0.5 / zoom.max(0.1)).clamp(0.05, 3.0),
            );
            let center = obj
                .bounds()
                .map(|(lo, hi)| (lo + hi) * 0.5)
                .unwrap_or_default();
            let pts: Vec<Pos2> = path_points
                .iter()
                .map(|p| {
                    let dir = *p - center;
                    to_screen(origin, zoom, *p + dir.normalized() * expand_doc)
                })
                .collect();
            (pts.len() >= 3).then_some(pts)
        }
        _ => None,
    }
}

/// Paints an exact geometric extrusion of `pts` along `d` with zero discrete
/// stepping and zero sawtooth artifacts at any zoom level.
///
/// When `outer_only` is `true` and `pts` is convex, only the non-overlapping
/// outward-facing extrusion quads are drawn so semi-transparent shadows keep
/// uniform opacity with no interior fill bleed or stacking darkening.
fn paint_polygon_extrusion(
    painter: &Painter,
    pts: &[Pos2],
    d: Vec2,
    color: Color32,
    outer_only: bool,
) {
    if pts.len() < 3 {
        return;
    }
    let area = polygon_signed_area(pts);
    let convex = polygon_is_convex(pts);
    let draw_cap = !(outer_only && convex);
    if draw_cap {
        let shifted: Vec<Pos2> = pts.iter().map(|p| *p + d).collect();
        if convex {
            painter.add(egui::Shape::convex_polygon(shifted, color, Stroke::NONE));
        } else {
            let doc_pts: Vec<Vec2> = shifted.iter().map(|p| Vec2::new(p.x, p.y)).collect();
            if let Some(tris) = triangulate_simple_polygon(&doc_pts) {
                paint_solid_mesh(painter, &shifted, &tris, color);
            }
        }
    }
    let cw = area >= 0.0;
    for i in 0..pts.len() {
        let p0 = pts[i];
        let p1 = pts[(i + 1) % pts.len()];
        let edge = p1 - p0;
        let outward = if cw {
            Vec2::new(edge.y, -edge.x)
        } else {
            Vec2::new(-edge.y, edge.x)
        };
        if !convex || outward.dot(d) > 0.01 {
            let quad = if outward.dot(d) >= 0.0 {
                vec![p0, p1, p1 + d, p0 + d]
            } else {
                vec![p0, p0 + d, p1 + d, p1]
            };
            painter.add(egui::Shape::convex_polygon(quad, color, Stroke::NONE));
        }
    }
}

/// Computes the 6-vertex convex hull of an axis-aligned rectangle `r` and `r` translated by `d`.
fn rect_extrusion_hull(r: Rect, d: Vec2) -> Vec<Pos2> {
    let tl = r.left_top();
    let tr = r.right_top();
    let br = r.right_bottom();
    let bl = r.left_bottom();
    match (d.x >= 0.0, d.y >= 0.0) {
        (true, true) => vec![tl, tr, tr + d, br + d, bl + d, bl],
        (true, false) => vec![bl, tl, tl + d, tr + d, br + d, br],
        (false, true) => vec![tr, br, br + d, bl + d, tl + d, tl],
        (false, false) => vec![br, bl, bl + d, tl + d, tr + d, tr],
    }
}

/// Computes the effective opacity multiplier for a `SolidShadow` so semi-transparent
/// objects (whether via object `opacity` or fill alpha) keep their transparency
/// instead of rendering a 100% opaque extruded block underneath.
fn solid_shadow_alpha(obj: &Obj, obj_alpha: f32, shadow_color: Color32) -> f32 {
    let base = (shadow_color.a() as f32 / 255.0) * obj_alpha.clamp(0.0, 1.0);
    let fill_factor = match obj.fill {
        Some(f) => f.a() as f32 / 255.0,
        None => {
            if matches!(obj.kind, Shape::Bitmap { .. }) {
                1.0
            } else {
                0.0
            }
        }
    };
    (base * fill_factor).clamp(0.0, 1.0)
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
            let align = match obj.text_style.align {
                crate::doc::TextAlign::Left => Align2::LEFT_BOTTOM,
                crate::doc::TextAlign::Center => Align2::CENTER_BOTTOM,
                crate::doc::TextAlign::Right => Align2::RIGHT_BOTTOM,
            };
            let font_id = FontId::new((size * zoom).max(6.0), family);
            if expand_screen > 0.4 {
                // Fan blurred text shadow passes radially around `offset` so Drop Shadow
                // blur works cleanly on text instead of stamping a hard duplicate.
                let rad_r = expand_screen * 0.55;
                let ring_alpha = color.gamma_multiply(0.28);
                for i in 0..8 {
                    let ang = (i as f32 / 8.0) * std::f32::consts::TAU;
                    let dp = Vec2::new(ang.cos() * rad_r, ang.sin() * rad_r);
                    painter.text(p + dp, align, text, font_id.clone(), ring_alpha);
                }
            }
            painter.text(p, align, text, font_id, color);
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

/// Draws a vertical linear gradient in bands, clipping each band to `bounds`. The caller draws
/// the actual shape inside the clip, so rectangles, ellipses, polygons, and paths all get a
/// gradient that respects their silhouette.
#[cfg(test)]
#[allow(dead_code)]
fn paint_gradient(
    painter: &Painter,
    bounds: Rect,
    gradient: &GradientFill,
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
        let color = gradient.sample(Vec2::new(0.5, t)).gamma_multiply(alpha);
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

fn subdivide_gradient_mesh(
    points: &[Pos2],
    triangles: &[[usize; 3]],
    levels: u8,
) -> (Vec<Pos2>, Vec<[usize; 3]>) {
    let mut pts = points.to_vec();
    let mut tris = triangles.to_vec();
    for _ in 0..levels {
        let mut next_tris = Vec::with_capacity(tris.len() * 4);
        let mut edge_mid = std::collections::HashMap::<(usize, usize), usize>::new();
        let mut midpoint = |a: usize, b: usize, pts: &mut Vec<Pos2>| -> usize {
            let key = if a < b { (a, b) } else { (b, a) };
            if let Some(&idx) = edge_mid.get(&key) {
                return idx;
            }
            let p = pts[a].lerp(pts[b], 0.5);
            let idx = pts.len();
            pts.push(p);
            edge_mid.insert(key, idx);
            idx
        };
        for [a, b, c] in tris {
            let ab = midpoint(a, b, &mut pts);
            let bc = midpoint(b, c, &mut pts);
            let ca = midpoint(c, a, &mut pts);
            next_tris.push([a, ab, ca]);
            next_tris.push([ab, b, bc]);
            next_tris.push([ca, bc, c]);
            next_tris.push([ab, bc, ca]);
        }
        tris = next_tris;
    }
    (pts, tris)
}

fn paint_gradient_mesh(
    painter: &Painter,
    bounds: Rect,
    points: &[Pos2],
    triangles: &[[usize; 3]],
    gradient: &GradientFill,
    alpha: f32,
) {
    if points.is_empty() || triangles.is_empty() {
        return;
    }
    let needs_subdivision = gradient.active_stop_count() > 2
        || gradient.kind != crate::doc::GradientKind::Linear
        || gradient.has_opacity_variation();
    let levels = if !needs_subdivision {
        0
    } else if triangles.len() <= 8 {
        3
    } else if triangles.len() <= 32 {
        2
    } else if triangles.len() <= 96 {
        1
    } else {
        0
    };
    let subdivided;
    let (sample_points, sample_tris): (&[Pos2], &[[usize; 3]]) = if levels > 0 {
        subdivided = subdivide_gradient_mesh(points, triangles, levels);
        (&subdivided.0, &subdivided.1)
    } else {
        (points, triangles)
    };
    let width = bounds.width().max(f32::EPSILON);
    let height = bounds.height().max(f32::EPSILON);
    let mut mesh = egui::Mesh::default();
    for point in sample_points {
        let normalized = Vec2::new(
            (point.x - bounds.left()) / width,
            (point.y - bounds.top()) / height,
        );
        let color = gradient.sample(normalized).gamma_multiply(alpha);
        mesh.colored_vertex(*point, color);
    }
    for [a, b, c] in sample_tris {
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

fn gradient_handle_points(obj: &Obj, gradient: &GradientFill) -> Option<(Vec2, Vec2)> {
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

#[path = "canvas/grid_rulers.rs"]
mod grid_rulers;
pub mod render;
use grid_rulers::*;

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
        && matches!(
            app.tool,
            Tool::Select
                | Tool::Scale
                | Tool::Mirror
                | Tool::Skew
                | Tool::Distort
                | Tool::NineSlice
        )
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

pub fn to_screen(origin: Vec2, zoom: f32, p: Vec2) -> Pos2 {
    pos2(origin.x + p.x * zoom, origin.y + p.y * zoom)
}

/// Multiplies each pixel's alpha by the mask's alpha, leaving color channels
/// untouched. Shared by the mask-group compositing path.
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

    // Distinct, unmistakable handle visuals for Skew and Distort so users
    // immediately see which points to grab.
    if app.tool == Tool::Distort {
        let accent = Color32::from_rgb(245, 158, 11);
        painter.add(egui::Shape::dashed_line(
            &[
                selection.left_top(),
                selection.right_top(),
                selection.right_bottom(),
                selection.left_bottom(),
                selection.left_top(),
            ],
            Stroke::new(1.2, accent),
            5.0,
            3.0,
        ));
        // For bitmaps with a multi-cell distort grid, show the full mesh points;
        // for vectors, show the 4 corner diamond handles.
        let is_bitmap = app
            .selected_object()
            .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
        let grid_n = if is_bitmap {
            app.distort_grid.clamp(1, 4)
        } else {
            1
        };
        let draw_diamond = |pt: Pos2, radius: f32| {
            painter.add(egui::Shape::convex_polygon(
                vec![
                    pos2(pt.x, pt.y - radius),
                    pos2(pt.x + radius, pt.y),
                    pos2(pt.x, pt.y + radius),
                    pos2(pt.x - radius, pt.y),
                ],
                Color32::WHITE,
                Stroke::new(1.6, accent),
            ));
        };
        if grid_n > 1 {
            let mesh_stroke = Stroke::new(1.0, accent.gamma_multiply(0.55));
            for i in 1..grid_n {
                let t = i as f32 / grid_n as f32;
                let x = selection.left() + selection.width() * t;
                let y = selection.top() + selection.height() * t;
                painter.line_segment(
                    [pos2(x, selection.top()), pos2(x, selection.bottom())],
                    mesh_stroke,
                );
                painter.line_segment(
                    [pos2(selection.left(), y), pos2(selection.right(), y)],
                    mesh_stroke,
                );
            }
        }
        for row in 0..=grid_n {
            for col in 0..=grid_n {
                let pt = pos2(
                    selection.left() + selection.width() * col as f32 / grid_n as f32,
                    selection.top() + selection.height() * row as f32 / grid_n as f32,
                );
                let is_corner = (row == 0 || row == grid_n) && (col == 0 || col == grid_n);
                draw_diamond(pt, if is_corner { 5.5 } else { 4.2 });
            }
        }
        return;
    }

    if draw_bounds_outline {
        painter.rect_stroke(
            selection,
            0.0,
            Stroke::new(1.0, color),
            egui::StrokeKind::Middle,
        );
    }

    if app.tool == Tool::Skew {
        let skew_col = Color32::from_rgb(56, 189, 248);
        let handles = selection_handles(selection);
        for (idx, handle) in handles.into_iter().enumerate() {
            if matches!(idx, 1 | 3 | 5 | 7) {
                // Edge midpoint skew handles: wider cyan pills oriented along their shear axis
                let sz = if matches!(idx, 1 | 5) {
                    Vec2::new(12.0, 6.0)
                } else {
                    Vec2::new(6.0, 12.0)
                };
                let rect = Rect::from_center_size(handle, sz);
                painter.rect_filled(rect, 2.0, skew_col);
                painter.rect_stroke(
                    rect,
                    2.0,
                    Stroke::new(1.2, Color32::WHITE),
                    egui::StrokeKind::Middle,
                );
            } else {
                let rect = Rect::from_center_size(handle, Vec2::splat(7.0));
                painter.rect_filled(rect, 1.0, Color32::WHITE);
                painter.rect_stroke(
                    rect,
                    1.0,
                    Stroke::new(1.4, skew_col),
                    egui::StrokeKind::Middle,
                );
            }
        }
    } else {
        for handle in selection_handles(selection) {
            let rect = Rect::from_center_size(handle, Vec2::splat(6.0));
            painter.rect_filled(rect, 0.0, Color32::WHITE);
            painter.rect_stroke(rect, 0.0, Stroke::new(1.2, color), egui::StrokeKind::Middle);
        }
    }
    if app.tool == Tool::NineSlice {
        // 9-Slice Scaling uses the 8 outer resize handles + inner dashed guides (no rotate knob).
        return;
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
    single_selection: bool,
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
            if let LiveEffect::Levels {
                black,
                white,
                gamma,
                enabled: true,
            } = eff
            {
                c = Color32::from_rgba_unmultiplied(
                    LiveEffect::apply_levels_channel(c.r(), *black, *white, *gamma),
                    LiveEffect::apply_levels_channel(c.g(), *black, *white, *gamma),
                    LiveEffect::apply_levels_channel(c.b(), *black, *white, *gamma),
                    c.a(),
                );
            }
            if let LiveEffect::Curves {
                points,
                enabled: true,
            } = eff
            {
                let lut = LiveEffect::curves_lut(points);
                c = Color32::from_rgba_unmultiplied(
                    lut[c.r() as usize],
                    lut[c.g() as usize],
                    lut[c.b() as usize],
                    c.a(),
                );
            }
            if let LiveEffect::ConvertToAlpha { enabled: true } = eff {
                // Preview parity with the raster path: dark becomes opaque
                // black. (Noise/sharpen/find-edges/motion are raster-only
                // kernels; they apply in export and bitmap flattening.)
                let lum =
                    0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b());
                let a = ((255.0 - lum) * f32::from(c.a()) / 255.0).round() as u8;
                c = Color32::from_rgba_unmultiplied(0, 0, 0, a);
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

    // Draw Live Effects back-to-front (bottom of list furthest back, top of list closest
    // to the object) to match Adobe Fireworks CS6 filter stack ordering.
    if obj.bounds().is_some() {
        for (eff_idx, eff) in obj.effects.iter().enumerate().rev() {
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
                    let solid_exts = preceding_solid_shadows(&obj.effects, eff_idx, zoom);
                    if let Shape::Bitmap {
                        at,
                        pixels,
                        size,
                        pixel_size,
                    } = &obj.kind
                    {
                        if solid_exts.is_empty() {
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
                            let mut total_ext = Vec2::ZERO;
                            for ext in &solid_exts {
                                total_ext += *ext;
                            }
                            let steps = total_ext.length().ceil().clamp(1.0, 64.0) as usize;
                            let step_alpha = (alpha / (steps as f32).sqrt()).clamp(0.02, alpha);
                            for s in 0..=steps {
                                let t = s as f32 / steps as f32;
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
                                    step_alpha,
                                    offset + total_ext * t,
                                );
                            }
                        }
                    } else {
                        let steps = (*blur * 1.5).ceil().clamp(6.0, 12.0) as i32;
                        let weights: Vec<f32> = (1..=steps)
                            .map(|s| {
                                let t = (s - 1) as f32 / steps.max(1) as f32;
                                (1.0 - t * 0.85).powi(2)
                            })
                            .collect();
                        let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                        let rect_ext = if solid_exts.len() == 1 {
                            match &obj.kind {
                                Shape::Rect { min, max, .. } => {
                                    let a = to_screen(origin, zoom, *min) + offset;
                                    let b = to_screen(origin, zoom, *max) + offset;
                                    Some((Rect::from_min_max(a.min(b), a.max(b)), solid_exts[0]))
                                }
                                _ => None,
                            }
                        } else {
                            None
                        };
                        for idx in (0..steps as usize).rev() {
                            let s = idx + 1;
                            let expand = (s as f32 / steps as f32) * blur * zoom * 0.65;
                            let c = color.gamma_multiply((alpha * weights[idx] / w_sum) * 1.35);
                            if let Some((base_r, ext)) = rect_ext {
                                let hull = rect_extrusion_hull(base_r.expand(expand), ext);
                                painter.add(egui::Shape::convex_polygon(hull, c, Stroke::NONE));
                            } else if solid_exts.is_empty() {
                                paint_silhouette(
                                    painter, app, obj, origin, zoom, c, expand, offset,
                                );
                            } else if solid_exts.len() == 1
                                && let Some(base_pts) =
                                    shape_screen_polygon(origin, zoom, obj, expand)
                            {
                                let shifted: Vec<Pos2> =
                                    base_pts.into_iter().map(|p| p + offset).collect();
                                paint_polygon_extrusion(painter, &shifted, solid_exts[0], c, false);
                            } else {
                                // Fallback for non-polygon shapes (e.g. text) with preceding Solid Shadow(s):
                                // draw silhouettes along each preceding extrusion vector.
                                for ext in &solid_exts {
                                    let sub = (ext.length() / 6.0).ceil().clamp(1.0, 24.0) as usize;
                                    for j in 0..=sub {
                                        let t = j as f32 / sub as f32;
                                        paint_silhouette(
                                            painter,
                                            app,
                                            obj,
                                            origin,
                                            zoom,
                                            c,
                                            expand,
                                            offset + *ext * t,
                                        );
                                    }
                                }
                            }
                        }
                    }
                }
                LiveEffect::SolidShadow {
                    distance,
                    angle_deg,
                    color,
                    ..
                } => {
                    // Fireworks CS6 Solid Shadow extrudes continuously from the
                    // object edge out to `distance` along `angle_deg` (solid 3D block).
                    let target_a = solid_shadow_alpha(obj, alpha, *color);
                    if target_a > 0.004 {
                        let rad = angle_deg.to_radians();
                        let full_offset =
                            Vec2::new(distance * rad.cos(), distance * rad.sin()) * zoom;
                        let steps = full_offset.length().ceil().clamp(1.0, 256.0) as usize;
                        let step_a = if target_a >= 0.99 || steps <= 1 {
                            target_a
                        } else {
                            (1.0 - (1.0 - target_a).powf(1.0 / steps as f32)).clamp(0.0, 1.0)
                        };
                        let [sr, sg, sb, _] = color.to_srgba_unmultiplied();
                        let exact_c = Color32::from_rgba_unmultiplied(
                            sr,
                            sg,
                            sb,
                            (target_a * 255.0).round() as u8,
                        );
                        if let Shape::Bitmap {
                            at,
                            pixels,
                            size,
                            pixel_size,
                        } = &obj.kind
                        {
                            for s in (1..=steps).rev() {
                                let t = s as f32 / steps as f32;
                                paint_bitmap_alpha_shadow(
                                    painter,
                                    app,
                                    *at,
                                    pixels.as_slice(),
                                    *size,
                                    *pixel_size,
                                    origin,
                                    zoom,
                                    0.0,
                                    *color,
                                    step_a,
                                    full_offset * t,
                                );
                            }
                        } else if let Some(pts) = shape_screen_polygon(origin, zoom, obj, 0.0) {
                            // Exact geometric extrusion for rectangles, rotated rectangles
                            // (Shape::Path), polygons, and stars: zero sawtooth ridges at
                            // any zoom level and uniform alpha with no fake gradient fade.
                            paint_polygon_extrusion(
                                painter,
                                &pts,
                                full_offset,
                                exact_c,
                                target_a < 0.99,
                            );
                        } else {
                            let c = Color32::from_rgba_unmultiplied(
                                sr,
                                sg,
                                sb,
                                (step_a * 255.0).round() as u8,
                            );
                            for s in (1..=steps).rev() {
                                let t = s as f32 / steps as f32;
                                paint_silhouette(
                                    painter,
                                    app,
                                    obj,
                                    origin,
                                    zoom,
                                    c,
                                    0.0,
                                    full_offset * t,
                                );
                            }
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
                            paint_silhouette(
                                painter,
                                app,
                                obj,
                                origin,
                                zoom,
                                c,
                                expand,
                                Vec2::ZERO,
                            );
                        }
                    }
                }
                LiveEffect::GaussianBlur { radius, .. } => {
                    if let Some(blur_fill) = fill {
                        let steps = (*radius * 0.5).ceil().clamp(2.0, 5.0) as i32;
                        for s in (1..=steps).rev() {
                            let expand = (s as f32 / steps as f32) * radius * zoom * 0.45;
                            let c = blur_fill.gamma_multiply(0.22 / steps as f32);
                            paint_silhouette(
                                painter,
                                app,
                                obj,
                                origin,
                                zoom,
                                c,
                                expand,
                                Vec2::ZERO,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    let stroke_kind = match obj.stroke_position {
        crate::doc::StrokePosition::Inside => egui::StrokeKind::Inside,
        crate::doc::StrokePosition::Center => egui::StrokeKind::Middle,
        crate::doc::StrokePosition::Outside => egui::StrokeKind::Outside,
    };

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
            if obj.fill_edge == crate::doc::FillEdge::Feather
                && obj.fill_feather > 0.0
                && let Some(f) = fill
            {
                let feather_px = (obj.fill_feather * zoom).clamp(1.0, 48.0);
                for step in (1..=3).rev() {
                    let frac = step as f32 / 3.0;
                    let a_step = ((f.a() as f32) * (0.28 * (1.0 - frac * 0.65))) as u8;
                    let fc = Color32::from_rgba_unmultiplied(f.r(), f.g(), f.b(), a_step);
                    painter.rect_filled(r.expand(feather_px * frac * 0.5), cr, fc);
                }
            }
            if let Some(g) = obj.gradient.as_ref() {
                let points = rounded_rect_gradient_points(r, cr);
                let triangles = gradient_fan_triangles(points.len() - 1);
                paint_gradient_mesh(painter, r, &points, &triangles, g, alpha);
                paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
            } else if let Some(f) = fill {
                painter.rect_filled(r, cr, f);
                if obj.fill_texture != crate::doc::FillTexture::None
                    && obj.fill_texture_amount > 0.0
                {
                    let points = rounded_rect_gradient_points(r, cr);
                    let triangles = gradient_fan_triangles(points.len() - 1);
                    paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                if matches!(
                    obj.stroke_style,
                    crate::doc::StrokeStyle::Dashed | crate::doc::StrokeStyle::Dotted
                ) {
                    let inset = match obj.stroke_position {
                        crate::doc::StrokePosition::Inside => sw * 0.5,
                        crate::doc::StrokePosition::Center => 0.0,
                        crate::doc::StrokePosition::Outside => -sw * 0.5,
                    };
                    let sr = r.shrink(inset);
                    let pts = [
                        sr.left_top(),
                        sr.right_top(),
                        sr.right_bottom(),
                        sr.left_bottom(),
                    ];
                    paint_styled_polyline(
                        painter,
                        &pts,
                        true,
                        sw,
                        stroke,
                        obj.stroke_style,
                        obj.stroke_edge,
                    );
                } else {
                    if matches!(
                        obj.stroke_style,
                        crate::doc::StrokeStyle::BasicSoft | crate::doc::StrokeStyle::PixelSoft
                    ) || obj.stroke_edge > 0.0
                    {
                        let soft = ((obj.stroke_edge / 100.0).max(0.35) * sw * 1.4).max(1.5);
                        let halo = Color32::from_rgba_unmultiplied(
                            stroke.r(),
                            stroke.g(),
                            stroke.b(),
                            ((stroke.a() as f32) * 0.28) as u8,
                        );
                        painter.rect_stroke(r, cr, Stroke::new(sw + soft, halo), stroke_kind);
                    }
                    painter.rect_stroke(r, cr, Stroke::new(sw, stroke), stroke_kind);
                }
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let c = to_screen(origin, zoom, *center);
            let rr = Vec2::new(radius.x.abs() * zoom, radius.y.abs() * zoom);
            let bounds = Rect::from_center_size(c, rr * 2.0);
            if obj.fill_edge == crate::doc::FillEdge::Feather
                && obj.fill_feather > 0.0
                && let Some(f) = fill
            {
                let feather_px = (obj.fill_feather * zoom).clamp(1.0, 48.0);
                for step in (1..=3).rev() {
                    let frac = step as f32 / 3.0;
                    let a_step = ((f.a() as f32) * (0.28 * (1.0 - frac * 0.65))) as u8;
                    let fc = Color32::from_rgba_unmultiplied(f.r(), f.g(), f.b(), a_step);
                    let pad = feather_px * frac * 0.5;
                    painter.add(egui::Shape::ellipse_filled(c, rr + Vec2::splat(pad), fc));
                }
            }
            if let Some(g) = obj.gradient.as_ref() {
                let segments = 64;
                let mut points = Vec::with_capacity(segments + 1);
                points.push(c);
                points.extend((0..segments).map(|i| {
                    let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                    pos2(c.x + rr.x * angle.cos(), c.y + rr.y * angle.sin())
                }));
                let triangles = gradient_fan_triangles(segments);
                paint_gradient_mesh(painter, bounds, &points, &triangles, g, alpha);
                paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
            } else if let Some(f) = fill {
                painter.add(egui::Shape::ellipse_filled(c, rr, f));
                if obj.fill_texture != crate::doc::FillTexture::None
                    && obj.fill_texture_amount > 0.0
                {
                    let segments = 64;
                    let mut points = Vec::with_capacity(segments + 1);
                    points.push(c);
                    points.extend((0..segments).map(|i| {
                        let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                        pos2(c.x + rr.x * angle.cos(), c.y + rr.y * angle.sin())
                    }));
                    let triangles = gradient_fan_triangles(segments);
                    paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                let delta = match obj.stroke_position {
                    crate::doc::StrokePosition::Inside => -sw * 0.5,
                    crate::doc::StrokePosition::Center => 0.0,
                    crate::doc::StrokePosition::Outside => sw * 0.5,
                };
                let srr = Vec2::new((rr.x + delta).max(0.5), (rr.y + delta).max(0.5));
                if matches!(
                    obj.stroke_style,
                    crate::doc::StrokeStyle::Dashed | crate::doc::StrokeStyle::Dotted
                ) {
                    let segs = 48usize;
                    let pts: Vec<Pos2> = (0..segs)
                        .map(|i| {
                            let ang = std::f32::consts::TAU * i as f32 / segs as f32;
                            pos2(c.x + srr.x * ang.cos(), c.y + srr.y * ang.sin())
                        })
                        .collect();
                    paint_styled_polyline(
                        painter,
                        &pts,
                        true,
                        sw,
                        stroke,
                        obj.stroke_style,
                        obj.stroke_edge,
                    );
                } else {
                    if matches!(
                        obj.stroke_style,
                        crate::doc::StrokeStyle::BasicSoft | crate::doc::StrokeStyle::PixelSoft
                    ) || obj.stroke_edge > 0.0
                    {
                        let soft = ((obj.stroke_edge / 100.0).max(0.35) * sw * 1.4).max(1.5);
                        let halo = Color32::from_rgba_unmultiplied(
                            stroke.r(),
                            stroke.g(),
                            stroke.b(),
                            ((stroke.a() as f32) * 0.28) as u8,
                        );
                        painter.add(egui::Shape::ellipse_stroke(
                            c,
                            srr,
                            Stroke::new(sw + soft, halo),
                        ));
                    }
                    painter.add(egui::Shape::ellipse_stroke(c, srr, Stroke::new(sw, stroke)));
                }
            }
        }
        Shape::Line { a, b } => {
            let pts = [to_screen(origin, zoom, *a), to_screen(origin, zoom, *b)];
            paint_styled_polyline(
                painter,
                &pts,
                false,
                sw,
                stroke,
                obj.stroke_style,
                obj.stroke_edge,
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
            if let Some(g) = obj.gradient.as_ref() {
                let mut points = Vec::with_capacity(pts.len() + 1);
                points.push(center_screen);
                points.extend(pts.iter().copied());
                let triangles = gradient_fan_triangles(pts.len());
                paint_gradient_mesh(painter, bounds, &points, &triangles, g, alpha);
                paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
            } else if let Some(f) = fill {
                fill_polygon(painter, &pts, *star_inner, center_screen, f);
                if obj.fill_texture != crate::doc::FillTexture::None
                    && obj.fill_texture_amount > 0.0
                {
                    let mut points = Vec::with_capacity(pts.len() + 1);
                    points.push(center_screen);
                    points.extend(pts.iter().copied());
                    let triangles = gradient_fan_triangles(pts.len());
                    paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                paint_styled_polyline(
                    painter,
                    &pts,
                    true,
                    sw,
                    stroke,
                    obj.stroke_style,
                    obj.stroke_edge,
                );
            }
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
                let pts: Vec<Pos2> = path_points
                    .iter()
                    .map(|p| to_screen(origin, zoom, *p))
                    .collect();
                if *closed {
                    let bounds = Rect::from_points(&pts);
                    if obj.path_holes.is_empty() {
                        if let Some(triangles) =
                            obj.path_triangulation_cache.triangulate(&path_points)
                        {
                            if let Some(g) = obj.gradient.as_ref() {
                                paint_gradient_mesh(painter, bounds, &pts, &triangles, g, alpha);
                            } else if let Some(f) = fill {
                                paint_solid_mesh(painter, &pts, &triangles, f);
                            }
                            if obj.gradient.is_some() || fill.is_some() {
                                paint_fill_texture_mesh(
                                    painter, origin, zoom, &pts, &triangles, obj, alpha,
                                );
                            }
                        }
                    } else if let Some((merged, triangles)) =
                        crate::geometry::triangulate_polygon_with_holes(
                            &path_points,
                            &obj.path_holes,
                        )
                    {
                        let mpts: Vec<Pos2> =
                            merged.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                        if let Some(g) = obj.gradient.as_ref() {
                            paint_gradient_mesh(painter, bounds, &mpts, &triangles, g, alpha);
                        } else if let Some(f) = fill {
                            paint_solid_mesh(painter, &mpts, &triangles, f);
                        }
                        if obj.gradient.is_some() || fill.is_some() {
                            paint_fill_texture_mesh(
                                painter, origin, zoom, &mpts, &triangles, obj, alpha,
                            );
                        }
                    }
                    if obj.stroke.is_some() && obj.width > 0.0 {
                        paint_styled_polyline(
                            painter,
                            &pts,
                            true,
                            sw,
                            stroke,
                            obj.stroke_style,
                            obj.stroke_edge,
                        );
                    }
                    if obj.stroke.is_some() && obj.width > 0.0 {
                        paint_styled_polyline(
                            painter,
                            &pts,
                            true,
                            sw,
                            stroke,
                            obj.stroke_style,
                            obj.stroke_edge,
                        );
                        for hole in &obj.path_holes {
                            if hole.len() > 2 {
                                let hpts: Vec<Pos2> =
                                    hole.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                                paint_styled_polyline(
                                    painter,
                                    &hpts,
                                    true,
                                    sw,
                                    stroke,
                                    obj.stroke_style,
                                    obj.stroke_edge,
                                );
                            }
                        }
                    }
                } else {
                    paint_styled_polyline(
                        painter,
                        &pts,
                        false,
                        sw,
                        stroke,
                        obj.stroke_style,
                        obj.stroke_edge,
                    );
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
            let family = if app
                .font_catalog
                .custom_bytes
                .contains_key(font_family.as_str())
            {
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
            let path_attachment = obj.effects.iter().find_map(|effect| match effect {
                LiveEffect::TextOnPath {
                    points,
                    offset,
                    orientation,
                    enabled: true,
                } => Some((points.clone(), *offset, *orientation)),
                _ => None,
            });
            if let Some((points, offset, orientation)) = path_attachment {
                crate::text_on_path::paint_text_on_path(
                    &app.ctx,
                    painter,
                    &points,
                    origin,
                    zoom,
                    text,
                    font_id,
                    text_col,
                    offset,
                    orientation,
                );
            } else if obj.rotation_rad.abs() > 1e-6 {
                let galley = painter.layout_no_wrap(text.clone(), font_id, text_col);
                let anchor = text_align.anchor_size(p, galley.size()).min;
                let sc = obj
                    .unrotated_bounds()
                    .map(|(lo, hi)| to_screen(origin, zoom, (lo + hi) * 0.5))
                    .unwrap_or_else(|| anchor + galley.size() * 0.5);
                let shape =
                    egui::Shape::Text(egui::epaint::TextShape::new(anchor, galley, text_col));
                let clipped = vec![egui::epaint::ClippedShape {
                    clip_rect: painter.clip_rect(),
                    shape,
                    transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
                }];
                let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                for primitive in app.ctx.tessellate(clipped, app.ctx.pixels_per_point()) {
                    if let egui::epaint::Primitive::Mesh(mut mesh) = primitive.primitive {
                        for vertex in &mut mesh.vertices {
                            let d = vertex.pos - sc;
                            vertex.pos = sc
                                + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a);
                        }
                        painter.add(egui::Shape::mesh(mesh));
                    }
                }
            } else {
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
            if let Some(grad) = obj.gradient.as_ref() {
                let grid = 14usize;
                let mut pts = Vec::with_capacity((grid + 1) * (grid + 1));
                let mut tris = Vec::with_capacity(grid * grid * 2);
                for gy in 0..=grid {
                    let fy = gy as f32 / grid as f32;
                    for gx in 0..=grid {
                        let fx = gx as f32 / grid as f32;
                        pts.push(pos2(r.left() + r.width() * fx, r.top() + r.height() * fy));
                    }
                }
                for gy in 0..grid {
                    for gx in 0..grid {
                        let i0 = gy * (grid + 1) + gx;
                        let i1 = i0 + 1;
                        let i2 = i0 + (grid + 1);
                        let i3 = i2 + 1;
                        tris.push([i0, i1, i3]);
                        tris.push([i0, i3, i2]);
                    }
                }
                paint_gradient_mesh(painter, r, &pts, &tris, grad, alpha);
            } else if *radial {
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
            // Apply pixel-kernel live effects (blur, sharpen, noise, etc.) to the bitmap
            // before texture creation. The texture cache keys by pixel hash, so the
            // kernel computation happens once per unique (pixels, effects) combination.
            let has_pixel_effects = obj
                .effects
                .iter()
                .any(|e| e.is_enabled() && e.is_pixel_kernel());
            let mut effective_pixels = if has_pixel_effects {
                let w = dimensions.x.max(1.0) as usize;
                let mut buf = pixels.to_vec();
                LiveEffect::apply_pixel_effects(&mut buf, w as u32, &obj.effects);
                buf
            } else {
                pixels.to_vec()
            };
            // OCIO color management: map the working color space to the active
            // display/view transform. Memoized inside OcioState, so unchanged
            // bitmaps skip the CPU transform on subsequent frames.
            let w = dimensions.x.max(1.0) as u32;
            app.ocio.apply_display_transform(&mut effective_pixels, w);
            let tex = FireCraft::bitmap_texture(
                &app.ctx,
                &mut app.textures,
                &effective_pixels,
                dimensions,
            );
            if let Some(tex) = tex {
                let rect = Rect::from_min_size(
                    to_screen(origin, zoom, *at),
                    Vec2::new(size.x * zoom, size.y * zoom),
                );
                let tint = Color32::from_white_alpha((alpha * 255.0) as u8);
                if let Some(insets) = obj.nine_slice {
                    let (src_x, src_y) = Obj::nine_slice_splits(dimensions, insets);
                    let (dst_x, dst_y) = Obj::nine_slice_splits(*size, insets);
                    for j in 0..3 {
                        for i in 0..3 {
                            let uv = Rect::from_min_max(
                                pos2(src_x[i], src_y[j]),
                                pos2(src_x[i + 1], src_y[j + 1]),
                            );
                            let dst = Rect::from_min_max(
                                pos2(
                                    rect.left() + rect.width() * dst_x[i],
                                    rect.top() + rect.height() * dst_y[j],
                                ),
                                pos2(
                                    rect.left() + rect.width() * dst_x[i + 1],
                                    rect.top() + rect.height() * dst_y[j + 1],
                                ),
                            );
                            painter.image(tex.id(), dst, uv, tint);
                        }
                    }
                } else if obj.rotation_rad.abs() > 1e-6 {
                    let c = rect.center();
                    let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                    let rot_corner = |pt: Pos2| {
                        let d = pt - c;
                        c + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a)
                    };
                    let mut mesh = egui::Mesh::with_texture(tex.id());
                    let corners = [
                        (rot_corner(rect.left_top()), pos2(0.0, 0.0)),
                        (rot_corner(rect.right_top()), pos2(1.0, 0.0)),
                        (rot_corner(rect.right_bottom()), pos2(1.0, 1.0)),
                        (rot_corner(rect.left_bottom()), pos2(0.0, 1.0)),
                    ];
                    for (pos, uv) in corners {
                        mesh.vertices.push(egui::epaint::Vertex {
                            pos,
                            uv,
                            color: tint,
                        });
                    }
                    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
                    painter.add(egui::Shape::mesh(mesh));
                } else {
                    painter.image(
                        tex.id(),
                        rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        tint,
                    );
                }
            }
        }
        Shape::Slice {
            min,
            max,
            url,
            is_hotspot,
            ..
        } => {
            if !preview_mode && app.show_slices && app.show_slice_overlay {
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
                    let tab_font = FontId::proportional(11.0);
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
                        Vec2::new(pill_w, 15.0),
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
                    let hovered = app
                        .cursor_doc_pos
                        .is_some_and(|dp| (to_screen(origin, zoom, dp) - c).length() <= 8.0);
                    let ring_col = if hovered {
                        app.palette.accent
                    } else {
                        Color32::from_rgb(24, 28, 32)
                    };
                    painter.circle_filled(c, if hovered { 6.5 } else { 5.5 }, Color32::WHITE);
                    painter.circle_stroke(
                        c,
                        if hovered { 6.5 } else { 5.5 },
                        Stroke::new(if hovered { 1.6 } else { 1.0 }, ring_col),
                    );
                    painter.line_segment(
                        [pos2(c.x - 3.5, c.y), pos2(c.x + 3.5, c.y)],
                        Stroke::new(1.2, ring_col),
                    );
                    painter.line_segment(
                        [pos2(c.x, c.y - 3.5), pos2(c.x, c.y + 3.5)],
                        Stroke::new(1.2, ring_col),
                    );
                }
            }
        }
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
            size,
        } => {
            let a = to_screen(origin, zoom, *at);
            let b = to_screen(origin, zoom, *at + *size * *scale);
            let r = Rect::from_min_max(a.min(b), a.max(b));
            // Real rendering: rasterize the symbol definition (shared with
            // export) and paint it scaled into the instance rect. The
            // texture cache keys on pixel content, so orbiting edits to the
            // definition refresh automatically.
            let def_objects: Option<Vec<Obj>> = app
                .doc()
                .symbols
                .iter()
                .find(|def| &def.id == symbol_id)
                .filter(|def| !def.objects.is_empty())
                .map(|def| def.objects.clone());
            let all_symbols = app.doc().symbols.clone();
            let mut painted = false;
            if let Some(objects) = def_objects
                && let Some((lo, hi)) = crate::app::symbol_union_bounds(&objects)
                && hi.x > lo.x
                && hi.y > lo.y
            {
                let img = crate::formats::rasterize_selection(&objects, lo, hi, &all_symbols);
                let (iw, ih) = (img.width(), img.height());
                if iw > 0 && ih > 0 {
                    let raw = img.as_raw().clone();
                    if let Some(tex) = FireCraft::bitmap_texture(
                        &app.ctx.clone(),
                        &mut app.textures,
                        &raw,
                        Vec2::new(iw as f32, ih as f32),
                    ) {
                        painter.image(
                            tex.id(),
                            r,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE.gamma_multiply(alpha),
                        );
                        painted = true;
                    }
                }
            }
            if !painted {
                // Missing/empty definition: keep the labeled placeholder so
                // the instance stays visible and selectable.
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
                    FontId::proportional(11.0),
                    Color32::WHITE,
                );
            }
        }
        Shape::Group { children } => {
            let masked = obj
                .effects
                .iter()
                .any(|effect| matches!(effect, LiveEffect::MaskGroup { enabled: true, .. }));
            let mask_luminance = obj.effects.iter().any(|effect| {
                matches!(
                    effect,
                    LiveEffect::MaskGroup {
                        enabled: true,
                        luminance: true,
                        ..
                    }
                )
            });
            let mask_invert = obj.effects.iter().any(|effect| {
                matches!(
                    effect,
                    LiveEffect::MaskGroup {
                        enabled: true,
                        invert: true,
                        ..
                    }
                )
            });
            if masked && let Some((lo, hi)) = obj.bounds() {
                let size = (hi - lo).max(Vec2::splat(1.0));
                // Render at screen resolution so the masked preview stays crisp when
                // zoomed in; never below document resolution.
                let scale = zoom.clamp(1.0, 4.0);
                let buffer = (size * scale).ceil();
                let w = buffer.x.max(1.0) as usize;
                let h = buffer.y.max(1.0) as usize;
                // Bound the offscreen buffer; larger groups fall back to normal drawing.
                if w <= 8192 && h <= 8192 {
                    let mut content =
                        image::RgbaImage::from_pixel(w as u32, h as u32, image::Rgba([0, 0, 0, 0]));
                    let mut mask =
                        image::RgbaImage::from_pixel(w as u32, h as u32, image::Rgba([0, 0, 0, 0]));
                    let (mask_child, body) = match children.split_last() {
                        Some((last, rest)) => (Some(last), rest),
                        None => (None, children.as_slice()),
                    };
                    let scaled = |source: &Obj| {
                        let mut copy = source.clone();
                        if let Some((clo, chi)) = copy.bounds() {
                            copy.set_bounds((clo - lo) * scale, (chi - lo) * scale);
                        }
                        copy.width *= scale;
                        if let Shape::Text { size, .. } = &mut copy.kind {
                            *size *= scale;
                        }
                        for effect in copy.effects.iter_mut() {
                            match effect {
                                LiveEffect::DropShadow { distance, blur, .. }
                                | LiveEffect::InnerShadow { distance, blur, .. } => {
                                    *distance *= scale;
                                    *blur *= scale;
                                }
                                LiveEffect::SolidShadow { distance, .. } => {
                                    *distance *= scale;
                                }
                                LiveEffect::Glow { radius, .. }
                                | LiveEffect::GaussianBlur { radius, .. } => *radius *= scale,
                                LiveEffect::Bevel { width, .. } => *width *= scale,
                                _ => {}
                            }
                        }
                        copy
                    };
                    let mask_symbols = app.doc().symbols.clone();
                    for child in body {
                        crate::formats::draw_obj(&mut content, &scaled(child), 255, &mask_symbols);
                    }
                    if let Some(mask_child) = mask_child {
                        crate::formats::draw_obj(
                            &mut mask,
                            &scaled(mask_child),
                            255,
                            &mask_symbols,
                        );
                    }
                    mask_rgba_alpha(content.as_mut(), mask.as_raw(), mask_luminance, mask_invert);
                    if let Some(tex) = FireCraft::bitmap_texture(
                        &app.ctx,
                        &mut app.textures,
                        content.as_raw(),
                        Vec2::new(w as f32, h as f32),
                    ) {
                        let rect = Rect::from_min_size(to_screen(origin, zoom, lo), size * zoom);
                        painter.image(
                            tex.id(),
                            rect,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::from_white_alpha((alpha * 255.0) as u8),
                        );
                    }
                    return;
                }
            }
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
                    single_selection,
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
                    let max_band = base_rect.width().min(base_rect.height()) * 0.42;
                    if max_band < 1.0 {
                        continue;
                    }
                    let total_band = ((*distance + *blur * 0.75) * zoom).clamp(1.0, max_band);
                    let steps = 12usize;
                    let weights: Vec<f32> = (0..steps)
                        .map(|s| {
                            let t = s as f32 / (steps - 1).max(1) as f32;
                            (1.0 - t * 0.85).powi(2)
                        })
                        .collect();
                    let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                    for (s, &weight) in weights.iter().enumerate() {
                        let frac = (s + 1) as f32 / steps as f32;
                        let w = (total_band * frac).max(1.0);
                        let inset_c = color.gamma_multiply((alpha * 0.65 * weight / w_sum) * 1.4);
                        paint_inset_contour(painter, obj, base_rect, origin, zoom, w, inset_c);
                    }
                }
                LiveEffect::Glow {
                    radius,
                    color,
                    inner: true,
                    ..
                } => {
                    let max_band = base_rect.width().min(base_rect.height()) * 0.35;
                    if max_band < 1.0 {
                        continue;
                    }
                    let total_bw = (*radius * zoom * 0.85).clamp(1.0, max_band);
                    let steps = 10usize;
                    let weights: Vec<f32> = (0..steps)
                        .map(|s| {
                            let t = s as f32 / (steps - 1).max(1) as f32;
                            (1.0 - t * 0.85).powi(2)
                        })
                        .collect();
                    let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                    for (s, &weight) in weights.iter().enumerate() {
                        let frac = (s + 1) as f32 / steps as f32;
                        let bw = (total_bw * frac).max(1.0);
                        let glow_c = color.gamma_multiply((alpha * 0.55 * weight / w_sum) * 1.4);
                        paint_inset_contour(painter, obj, base_rect, origin, zoom, bw, glow_c);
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
                            let verts = Obj::polygon_vertices(
                                *center,
                                *radius,
                                *sides,
                                *star_inner,
                                *angle_rad,
                            );
                            for i in 0..verts.len() {
                                let v0 = to_screen(origin, zoom, verts[i]);
                                let v1 = to_screen(origin, zoom, verts[(i + 1) % verts.len()]);
                                let d = v1 - v0;
                                let col = if -d.y + d.x > 0.0 { hl } else { sh };
                                painter.line_segment([v0, v1], Stroke::new(bw, col));
                            }
                        }
                        Shape::Path {
                            points,
                            closed,
                            handles,
                        } => {
                            let flat = crate::geometry::flatten_path(points, handles, *closed, 1.5);
                            let seg_count = if *closed {
                                flat.len()
                            } else {
                                flat.len().saturating_sub(1)
                            };
                            if flat.len() >= 2 {
                                for i in 0..seg_count {
                                    let v0 = to_screen(origin, zoom, flat[i]);
                                    let v1 = to_screen(origin, zoom, flat[(i + 1) % flat.len()]);
                                    let d = v1 - v0;
                                    let col = if -d.y + d.x > 0.0 { hl } else { sh };
                                    painter.line_segment([v0, v1], Stroke::new(bw, col));
                                }
                            }
                        }
                        Shape::Rect { corner_radius, .. } if *corner_radius > 0.5 => {
                            let r = base_rect.shrink(bw * 0.5);
                            let cr = (*corner_radius * zoom - bw * 0.5)
                                .clamp(0.0, (r.width().min(r.height()) * 0.5).max(0.0));
                            let mut pts = Vec::with_capacity(36);
                            let corners = [
                                (
                                    pos2(r.right() - cr, r.top() + cr),
                                    -std::f32::consts::FRAC_PI_2,
                                ),
                                (pos2(r.right() - cr, r.bottom() - cr), 0.0),
                                (
                                    pos2(r.left() + cr, r.bottom() - cr),
                                    std::f32::consts::FRAC_PI_2,
                                ),
                                (pos2(r.left() + cr, r.top() + cr), std::f32::consts::PI),
                            ];
                            let arc_steps = 8usize;
                            for (center, start_a) in corners {
                                for s in 0..=arc_steps {
                                    let a = start_a
                                        + (s as f32 / arc_steps as f32)
                                            * std::f32::consts::FRAC_PI_2;
                                    pts.push(pos2(
                                        center.x + cr * a.cos(),
                                        center.y + cr * a.sin(),
                                    ));
                                }
                            }
                            for i in 0..pts.len() {
                                let v0 = pts[i];
                                let v1 = pts[(i + 1) % pts.len()];
                                let d = v1 - v0;
                                let col = if -d.y + d.x > 0.0 { hl } else { sh };
                                painter.line_segment([v0, v1], Stroke::new(bw, col));
                            }
                        }
                        Shape::Line { .. } => {}
                        _ => {
                            painter.line_segment(
                                [base_rect.left_top(), base_rect.right_top()],
                                Stroke::new(bw, hl),
                            );
                            painter.line_segment(
                                [base_rect.left_top(), base_rect.left_bottom()],
                                Stroke::new(bw, hl),
                            );
                            painter.line_segment(
                                [base_rect.left_bottom(), base_rect.right_bottom()],
                                Stroke::new(bw, sh),
                            );
                            painter.line_segment(
                                [base_rect.right_top(), base_rect.right_bottom()],
                                Stroke::new(bw, sh),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Selection highlight:
    // Pointer uses a contour-hugging outline. Scale, Skew, Distort, 9-Slice, and Mirror use a transform box.
    if !preview_mode
        && matches!(
            app.tool,
            Tool::Select
                | Tool::Scale
                | Tool::Mirror
                | Tool::Skew
                | Tool::Distort
                | Tool::NineSlice
        )
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
    {
        let sel_col = app.palette.selection;
        let sel_stroke = Stroke::new(1.2, sel_col);
        let draw_vertex_dot = |painter: &egui::Painter, pt: Pos2| {
            let dot = Rect::from_center_size(pt, Vec2::splat(5.0));
            painter.rect_filled(dot, 0.0, sel_col);
        };
        if app.tool == Tool::Select {
            match &obj.kind {
                Shape::Path {
                    points,
                    closed,
                    handles,
                } => {
                    let flat = crate::geometry::flatten_path(
                        points,
                        handles,
                        *closed,
                        0.5 / zoom.max(0.1),
                    );
                    let spts: Vec<Pos2> =
                        flat.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                    if spts.len() >= 2 {
                        if *closed {
                            painter.add(egui::Shape::closed_line(spts, sel_stroke));
                        } else {
                            painter.add(egui::Shape::line(spts, sel_stroke));
                        }
                    }
                    for &pt in points {
                        draw_vertex_dot(painter, to_screen(origin, zoom, pt));
                    }
                }
                Shape::Polygon {
                    center,
                    radius,
                    sides,
                    star_inner,
                    angle_rad,
                } => {
                    let verts =
                        Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
                    let spts: Vec<Pos2> =
                        verts.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                    if spts.len() >= 2 {
                        painter.add(egui::Shape::closed_line(spts.clone(), sel_stroke));
                    }
                    for sp in spts {
                        draw_vertex_dot(painter, sp);
                    }
                }
                Shape::Ellipse { center, radius, .. } => {
                    let c = to_screen(origin, zoom, *center);
                    let rr = Vec2::new(radius.x.abs() * zoom, radius.y.abs() * zoom);
                    painter.add(egui::Shape::ellipse_stroke(c, rr, sel_stroke));
                    for pt in [
                        pos2(c.x, c.y - rr.y),
                        pos2(c.x + rr.x, c.y),
                        pos2(c.x, c.y + rr.y),
                        pos2(c.x - rr.x, c.y),
                    ] {
                        draw_vertex_dot(painter, pt);
                    }
                }
                Shape::Line { a, b } => {
                    let sa = to_screen(origin, zoom, *a);
                    let sb = to_screen(origin, zoom, *b);
                    painter.line_segment([sa, sb], sel_stroke);
                    draw_vertex_dot(painter, sa);
                    draw_vertex_dot(painter, sb);
                }
                Shape::Rect {
                    min,
                    max,
                    corner_radius,
                    ..
                } => {
                    let a = to_screen(origin, zoom, *min);
                    let b = to_screen(origin, zoom, *max);
                    let r = Rect::from_min_max(a.min(b), a.max(b));
                    painter.rect_stroke(
                        r,
                        *corner_radius * zoom,
                        sel_stroke,
                        egui::StrokeKind::Middle,
                    );
                    for corner in [
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                    ] {
                        draw_vertex_dot(painter, corner);
                    }
                }
                _ => {
                    if obj.rotation_rad.abs() > 1e-6
                        && let Some((lo, hi)) = obj.unrotated_bounds()
                    {
                        let c = (lo + hi) * 0.5;
                        let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                        let rot_doc = |p: Vec2| {
                            let d = p - c;
                            c + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a)
                        };
                        let corners: Vec<Pos2> =
                            [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)]
                                .into_iter()
                                .map(|p| to_screen(origin, zoom, rot_doc(p)))
                                .collect();
                        painter.add(egui::Shape::closed_line(corners.clone(), sel_stroke));
                        for corner in corners {
                            draw_vertex_dot(painter, corner);
                        }
                    } else if let Some((lo, hi)) = obj.bounds() {
                        let a = to_screen(origin, zoom, lo);
                        let b = to_screen(origin, zoom, hi);
                        let sel = Rect::from_min_max(a.min(b), a.max(b));
                        painter.rect_stroke(sel, 0.0, sel_stroke, egui::StrokeKind::Middle);
                        for corner in [
                            sel.left_top(),
                            sel.right_top(),
                            sel.right_bottom(),
                            sel.left_bottom(),
                        ] {
                            draw_vertex_dot(painter, corner);
                        }
                    }
                }
            }
        }
        if single_selection && let Some((lo, hi)) = obj.bounds() {
            draw_transform_box(painter, app, origin, zoom, lo, hi, app.tool != Tool::Select);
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

    // 9-slice guides: draggable green dashed lines + edge grab tabs over ANY selected object
    // (both bitmaps and vector shapes/groups).
    if !preview_mode
        && app.tool == Tool::NineSlice
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
        && let Some((lo, hi)) = obj.bounds()
    {
        let size = hi - lo;
        let ref_size = obj.bitmap_pixel_size().unwrap_or(size);
        let scale = Vec2::new(size.x / ref_size.x.max(1.0), size.y / ref_size.y.max(1.0));
        let insets = obj.nine_slice.unwrap_or([
            ref_size.x / 3.0,
            ref_size.y / 3.0,
            ref_size.x / 3.0,
            ref_size.y / 3.0,
        ]);
        let a = to_screen(origin, zoom, lo);
        let b = to_screen(origin, zoom, hi);
        let guide_col = Color32::from_rgb(34, 197, 94);
        let xs = [
            (a.x + insets[0] * scale.x * zoom).clamp(a.x, b.x),
            (b.x - insets[2] * scale.x * zoom).clamp(a.x, b.x),
        ];
        let ys = [
            (a.y + insets[1] * scale.y * zoom).clamp(a.y, b.y),
            (b.y - insets[3] * scale.y * zoom).clamp(a.y, b.y),
        ];
        let stroke = Stroke::new(1.4, guide_col);
        for x in xs {
            painter.extend(egui::Shape::dashed_line(
                &[pos2(x, a.y - 6.0), pos2(x, b.y + 6.0)],
                stroke,
                5.0,
                3.0,
            ));
            for gy in [a.y - 6.0, b.y + 6.0] {
                let tab = Rect::from_center_size(pos2(x, gy), Vec2::new(6.0, 6.0));
                painter.rect_filled(tab, 1.0, guide_col);
                painter.rect_stroke(
                    tab,
                    1.0,
                    Stroke::new(1.0, Color32::WHITE),
                    egui::StrokeKind::Middle,
                );
            }
        }
        for y in ys {
            painter.extend(egui::Shape::dashed_line(
                &[pos2(a.x - 6.0, y), pos2(b.x + 6.0, y)],
                stroke,
                5.0,
                3.0,
            ));
            for gx in [a.x - 6.0, b.x + 6.0] {
                let tab = Rect::from_center_size(pos2(gx, y), Vec2::new(6.0, 6.0));
                painter.rect_filled(tab, 1.0, guide_col);
                painter.rect_stroke(
                    tab,
                    1.0,
                    Stroke::new(1.0, Color32::WHITE),
                    egui::StrokeKind::Middle,
                );
            }
        }
    }

    // Subselection tool (or Lasso / PolygonLasso when path anchor points are selected):
    // contour-hugging selection outline + draggable path/line anchor points
    if !preview_mode
        && (app.tool == Tool::Subselect
            || (matches!(app.tool, Tool::Lasso | Tool::PolygonLasso)
                && !app.selected_path_nodes.is_empty()))
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
    {
        let anchor_dot = |painter: &egui::Painter, sp: Pos2| {
            let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
            painter.rect_filled(nr, 1.0, Color32::WHITE);
            painter.rect_stroke(
                nr,
                1.0,
                Stroke::new(1.2, app.palette.selection),
                egui::StrokeKind::Middle,
            );
        };
        match obj
            .nested_child(&app.selected_group_path)
            .unwrap_or(obj)
            .kind
        {
            Shape::Path {
                ref points,
                closed,
                ref handles,
            } => {
                let tol = (0.5 / zoom.max(0.1)).clamp(0.05, 3.0);
                let flat = crate::geometry::flatten_path(points, handles, closed, tol);
                if flat.len() >= 2 {
                    let screen_pts: Vec<Pos2> =
                        flat.iter().map(|&p| to_screen(origin, zoom, p)).collect();
                    if closed {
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
                    let is_node_sel = app.selected_path_nodes.contains(&node_idx);
                    if is_node_sel {
                        for offset in [handle.incoming, handle.outgoing] {
                            if offset.length_sq() <= f32::EPSILON {
                                continue;
                            }
                            let control = to_screen(origin, zoom, *p + offset);
                            painter.line_segment(
                                [sp, control],
                                Stroke::new(1.0, app.palette.selection),
                            );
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
                    if is_node_sel {
                        let halo = Rect::from_center_size(sp, Vec2::splat(11.0));
                        painter.rect_stroke(
                            halo,
                            2.0,
                            Stroke::new(1.6, app.palette.accent),
                            egui::StrokeKind::Middle,
                        );
                        let nr = Rect::from_center_size(sp, Vec2::splat(8.0));
                        painter.rect_filled(nr, 1.0, app.palette.selection);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.4, Color32::WHITE),
                            egui::StrokeKind::Middle,
                        );
                    } else {
                        let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
                        painter.rect_filled(nr, 1.0, Color32::WHITE);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.2, app.palette.selection),
                            egui::StrokeKind::Middle,
                        );
                    }
                }
            }
            Shape::Line { a, b } => {
                let sa = to_screen(origin, zoom, a);
                let sb = to_screen(origin, zoom, b);
                painter.line_segment([sa, sb], Stroke::new(1.2, app.palette.selection));
                for (node_idx, sp) in [(0usize, sa), (1usize, sb)] {
                    if app.selected_path_nodes.contains(&node_idx) {
                        let halo = Rect::from_center_size(sp, Vec2::splat(11.0));
                        painter.rect_stroke(
                            halo,
                            2.0,
                            Stroke::new(1.6, app.palette.accent),
                            egui::StrokeKind::Middle,
                        );
                        let nr = Rect::from_center_size(sp, Vec2::splat(8.0));
                        painter.rect_filled(nr, 1.0, app.palette.selection);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.4, Color32::WHITE),
                            egui::StrokeKind::Middle,
                        );
                    } else {
                        let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
                        painter.rect_filled(nr, 1.0, Color32::WHITE);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.2, app.palette.selection),
                            egui::StrokeKind::Middle,
                        );
                    }
                }
            }
            _ => {
                let target_obj = obj.nested_child(&app.selected_group_path).unwrap_or(obj);
                if let Some((lo, hi)) = target_obj.bounds() {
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
                // Auto shapes have no explicit node arm above: show the anchors a
                // Subselect edit will grab so handles are visible before dragging.
                match &obj.kind {
                    Shape::Rect { min, max, .. } => {
                        let lo = min.min(*max);
                        let hi = min.max(*max);
                        for corner in [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)] {
                            anchor_dot(painter, to_screen(origin, zoom, corner));
                        }
                    }
                    Shape::Ellipse { center, radius, .. } => {
                        for offset in [
                            Vec2::new(0.0, -radius.y),
                            Vec2::new(radius.x, 0.0),
                            Vec2::new(0.0, radius.y),
                            Vec2::new(-radius.x, 0.0),
                        ] {
                            anchor_dot(painter, to_screen(origin, zoom, *center + offset));
                        }
                    }
                    Shape::Polygon {
                        center,
                        radius,
                        sides,
                        star_inner,
                        angle_rad,
                    } => {
                        for vertex in
                            Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad)
                        {
                            anchor_dot(painter, to_screen(origin, zoom, vertex));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let fallback_gradient = match &obj.kind {
        Shape::Gradient { from, to, .. } => Some(GradientFill::new(*from, *to)),
        _ => None,
    };
    let active_grad = obj.gradient.as_ref().or(fallback_gradient.as_ref());
    if !preview_mode
        && app.selected_layer == layer_index
        && app.is_selected(obj_index)
        && let Some(gradient) = active_grad
        && let Some((start, end)) = gradient_handle_points(obj, gradient)
    {
        let start_screen = to_screen(origin, zoom, start);
        let end_screen = to_screen(origin, zoom, end);
        let hovered_grad = app
            .cursor_doc_pos
            .and_then(|pos| hit_test_gradient_handle(app, pos));
        let active_drag_grad = app.drag.as_ref().map(|d| d.kind);
        let bar_hot = hovered_grad == Some(GradientHandle::Bar)
            || active_drag_grad == Some(DragKind::GradientBar);
        painter.line_segment(
            [start_screen, end_screen],
            Stroke::new(
                if bar_hot { 3.5 } else { 2.5 },
                Color32::BLACK.gamma_multiply(0.55),
            ),
        );
        painter.line_segment(
            [start_screen, end_screen],
            Stroke::new(
                if bar_hot { 2.2 } else { 1.5 },
                if bar_hot {
                    app.palette.selection
                } else {
                    app.palette.accent
                },
            ),
        );
        let stop_count = gradient.active_stop_count();
        for si in 1..stop_count.saturating_sub(1) {
            let stop = gradient.stop_at(si);
            let pt = start_screen.lerp(end_screen, stop.offset);
            painter.circle_filled(pt, 4.0, Color32::WHITE);
            painter.circle_filled(pt, 2.5, stop.color);
        }
        for (handle_kind, drag_kind, point, color) in [
            (
                GradientHandle::Start,
                DragKind::GradientStart,
                start_screen,
                gradient.start,
            ),
            (
                GradientHandle::End,
                DragKind::GradientEnd,
                end_screen,
                gradient.end,
            ),
        ] {
            let hot = hovered_grad == Some(handle_kind) || active_drag_grad == Some(drag_kind);
            let radius = if hot { 7.5 } else { 6.5 };
            if hot {
                painter.circle_stroke(point, radius + 2.5, Stroke::new(1.5, app.palette.selection));
            }
            painter.circle_filled(point, radius, Color32::WHITE);
            painter.circle_filled(point, radius - 2.0, color);
            painter.circle_stroke(
                point,
                radius,
                Stroke::new(
                    1.2,
                    if hot {
                        app.palette.selection
                    } else {
                        Color32::from_rgb(20, 22, 26)
                    },
                ),
            );
        }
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

pub fn rotate_handle_pos(sel: Rect, zoom: f32) -> Pos2 {
    pos2(sel.center().x, sel.top() - 22.0 / zoom.max(0.1))
}

fn resize_handle_cursor(handle_idx: usize) -> egui::CursorIcon {
    match handle_idx {
        0 | 4 => egui::CursorIcon::ResizeNwSe,
        2 | 6 => egui::CursorIcon::ResizeNeSw,
        1 | 5 => egui::CursorIcon::ResizeVertical,
        3 | 7 => egui::CursorIcon::ResizeHorizontal,
        _ => egui::CursorIcon::Default,
    }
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

#[cfg(test)]
#[allow(dead_code)]
enum TextureClip<'a> {
    Rect(Rect, egui::CornerRadius),
    Ellipse(Pos2, Vec2),
    Polygon(&'a [Pos2]),
}

#[cfg(test)]
#[allow(dead_code)]
impl TextureClip<'_> {
    fn contains(&self, p: Pos2) -> bool {
        match *self {
            TextureClip::Rect(r, cr) => {
                if !r.contains(p) {
                    return false;
                }
                let tl = f32::from(cr.nw);
                let tr = f32::from(cr.ne);
                let bl = f32::from(cr.sw);
                let br = f32::from(cr.se);
                if tl > 0.0 && p.x < r.left() + tl && p.y < r.top() + tl {
                    return (p - pos2(r.left() + tl, r.top() + tl)).length_sq() <= tl * tl;
                }
                if tr > 0.0 && p.x > r.right() - tr && p.y < r.top() + tr {
                    return (p - pos2(r.right() - tr, r.top() + tr)).length_sq() <= tr * tr;
                }
                if bl > 0.0 && p.x < r.left() + bl && p.y > r.bottom() - bl {
                    return (p - pos2(r.left() + bl, r.bottom() - bl)).length_sq() <= bl * bl;
                }
                if br > 0.0 && p.x > r.right() - br && p.y > r.bottom() - br {
                    return (p - pos2(r.right() - br, r.bottom() - br)).length_sq() <= br * br;
                }
                true
            }
            TextureClip::Ellipse(c, rr) => {
                if rr.x <= 0.0 || rr.y <= 0.0 {
                    return false;
                }
                let dx = (p.x - c.x) / rr.x;
                let dy = (p.y - c.y) / rr.y;
                dx * dx + dy * dy <= 1.0
            }
            TextureClip::Polygon(pts) => point_in_screen_polygon(p, pts),
        }
    }

    fn horizontal_spans(&self, y: f32, bounds: Rect) -> Vec<(f32, f32)> {
        match *self {
            TextureClip::Rect(r, cr) => {
                if y < r.top() || y > r.bottom() {
                    return Vec::new();
                }
                let mut left = r.left();
                let mut right = r.right();
                let tl = f32::from(cr.nw);
                let tr = f32::from(cr.ne);
                let bl = f32::from(cr.sw);
                let br = f32::from(cr.se);
                if tl > 0.0 && y < r.top() + tl {
                    let dy = (r.top() + tl) - y;
                    left = left.max(r.left() + tl - (tl * tl - dy * dy).max(0.0).sqrt());
                }
                if bl > 0.0 && y > r.bottom() - bl {
                    let dy = y - (r.bottom() - bl);
                    left = left.max(r.left() + bl - (bl * bl - dy * dy).max(0.0).sqrt());
                }
                if tr > 0.0 && y < r.top() + tr {
                    let dy = (r.top() + tr) - y;
                    right = right.min(r.right() - tr + (tr * tr - dy * dy).max(0.0).sqrt());
                }
                if br > 0.0 && y > r.bottom() - br {
                    let dy = y - (r.bottom() - br);
                    right = right.min(r.right() - br + (br * br - dy * dy).max(0.0).sqrt());
                }
                if right > left {
                    vec![(left, right)]
                } else {
                    Vec::new()
                }
            }
            TextureClip::Ellipse(c, rr) => {
                if rr.y <= 0.0 || rr.x <= 0.0 {
                    return Vec::new();
                }
                let dy = (y - c.y) / rr.y;
                if dy.abs() > 1.0 {
                    return Vec::new();
                }
                let hw = rr.x * (1.0 - dy * dy).max(0.0).sqrt();
                vec![(c.x - hw, c.x + hw)]
            }
            TextureClip::Polygon(pts) => {
                if pts.len() < 3 {
                    return Vec::new();
                }
                let mut xs = Vec::new();
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[j]);
                    if (a.y <= y && b.y > y) || (b.y <= y && a.y > y) {
                        let t = (y - a.y) / (b.y - a.y);
                        xs.push(a.x + t * (b.x - a.x));
                    }
                    j = i;
                }
                xs.sort_by(|a, b| a.total_cmp(b));
                let mut spans = Vec::new();
                for pair in xs.as_chunks::<2>().0 {
                    let l = pair[0].max(bounds.left());
                    let r = pair[1].min(bounds.right());
                    if r > l {
                        spans.push((l, r));
                    }
                }
                spans
            }
        }
    }

    fn vertical_spans(&self, x: f32, bounds: Rect) -> Vec<(f32, f32)> {
        match *self {
            TextureClip::Rect(r, cr) => {
                if x < r.left() || x > r.right() {
                    return Vec::new();
                }
                let mut top = r.top();
                let mut bottom = r.bottom();
                let tl = f32::from(cr.nw);
                let tr = f32::from(cr.ne);
                let bl = f32::from(cr.sw);
                let br = f32::from(cr.se);
                if tl > 0.0 && x < r.left() + tl {
                    let dx = (r.left() + tl) - x;
                    top = top.max(r.top() + tl - (tl * tl - dx * dx).max(0.0).sqrt());
                }
                if tr > 0.0 && x > r.right() - tr {
                    let dx = x - (r.right() - tr);
                    top = top.max(r.top() + tr - (tr * tr - dx * dx).max(0.0).sqrt());
                }
                if bl > 0.0 && x < r.left() + bl {
                    let dx = (r.left() + bl) - x;
                    bottom = bottom.min(r.bottom() - bl + (bl * bl - dx * dx).max(0.0).sqrt());
                }
                if br > 0.0 && x > r.right() - br {
                    let dx = x - (r.right() - br);
                    bottom = bottom.min(r.bottom() - br + (br * br - dx * dx).max(0.0).sqrt());
                }
                if bottom > top {
                    vec![(top, bottom)]
                } else {
                    Vec::new()
                }
            }
            TextureClip::Ellipse(c, rr) => {
                if rr.x <= 0.0 || rr.y <= 0.0 {
                    return Vec::new();
                }
                let dx = (x - c.x) / rr.x;
                if dx.abs() > 1.0 {
                    return Vec::new();
                }
                let hh = rr.y * (1.0 - dx * dx).max(0.0).sqrt();
                vec![(c.y - hh, c.y + hh)]
            }
            TextureClip::Polygon(pts) => {
                if pts.len() < 3 {
                    return Vec::new();
                }
                let mut ys = Vec::new();
                let mut j = pts.len() - 1;
                for i in 0..pts.len() {
                    let (a, b) = (pts[i], pts[j]);
                    if (a.x <= x && b.x > x) || (b.x <= x && a.x > x) {
                        let t = (x - a.x) / (b.x - a.x);
                        ys.push(a.y + t * (b.y - a.y));
                    }
                    j = i;
                }
                ys.sort_by(|a, b| a.total_cmp(b));
                let mut spans = Vec::new();
                for pair in ys.as_chunks::<2>().0 {
                    let t = pair[0].max(bounds.top());
                    let b = pair[1].min(bounds.bottom());
                    if b > t {
                        spans.push((t, b));
                    }
                }
                spans
            }
        }
    }
}

#[cfg(test)]
#[allow(dead_code)]
fn point_in_screen_polygon(p: Pos2, pts: &[Pos2]) -> bool {
    let mut inside = false;
    let mut j = pts.len().saturating_sub(1);
    for i in 0..pts.len() {
        let (a, b) = (pts[i], pts[j]);
        if (a.y > p.y) != (b.y > p.y) && p.x < (b.x - a.x) * (p.y - a.y) / (b.y - a.y) + a.x {
            inside = !inside;
        }
        j = i;
    }
    inside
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

    let scale_factor = (obj.fill_texture_scale.clamp(10.0, 400.0)) / 100.0;
    let inv_tile = 1.0 / (crate::textures::TEXTURE_TILE_SIZE_F * scale_factor * zoom.max(0.01));
    let angle_rad = -obj.fill_texture_angle.to_radians();
    let (sin_a, cos_a) = angle_rad.sin_cos();
    let mut center_acc = Vec2::ZERO;
    if obj.fill_texture_local && !points.is_empty() {
        for &p in points {
            center_acc += p.to_vec2();
        }
        center_acc /= points.len() as f32;
    }
    let uv_origin = if obj.fill_texture_local {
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

#[cfg(test)]
#[allow(dead_code)]
fn paint_fill_texture(
    painter: &Painter,
    bounds: Rect,
    obj: &Obj,
    zoom: f32,
    alpha: f32,
    clip: TextureClip<'_>,
) {
    if obj.fill_texture == crate::doc::FillTexture::None || obj.fill_texture_amount <= 0.0 {
        return;
    }
    if bounds.width() < 2.0 || bounds.height() < 2.0 {
        return;
    }
    let intensity = (obj.fill_texture_amount / 100.0).clamp(0.0, 1.0) * alpha;
    let a = (intensity
        * if obj.fill_texture_transparent {
            90.0
        } else {
            140.0
        }) as u8;
    if a == 0 {
        return;
    }
    let clipped = painter.with_clip_rect(bounds.intersect(painter.clip_rect()));
    let dark = Color32::from_rgba_unmultiplied(24, 24, 24, a);
    let light = Color32::from_rgba_unmultiplied(245, 245, 245, (a / 2).max(1));
    let step = (8.0 * zoom).clamp(4.0, 28.0);
    match obj.fill_texture {
        crate::doc::FillTexture::None => {}
        crate::doc::FillTexture::Lines => {
            let mut y = bounds.top() + step * 0.5;
            while y < bounds.bottom() {
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(1.0, dark));
                }
                y += step;
            }
        }
        crate::doc::FillTexture::Grid => {
            let minor = Color32::from_rgba_unmultiplied(24, 24, 24, (a as f32 * 0.45) as u8);
            let major = Color32::from_rgba_unmultiplied(24, 24, 24, (a as f32 * 0.75) as u8);
            let mut xi = 1usize;
            let mut x = bounds.left() + step;
            while x < bounds.right() {
                let col = if xi.is_multiple_of(4) { major } else { minor };
                let w = if xi.is_multiple_of(4) { 1.0 } else { 0.75 };
                for (t, b) in clip.vertical_spans(x, bounds) {
                    clipped.line_segment([pos2(x, t), pos2(x, b)], Stroke::new(w, col));
                }
                x += step;
                xi += 1;
            }
            let mut yi = 1usize;
            let mut y = bounds.top() + step;
            while y < bounds.bottom() {
                let col = if yi.is_multiple_of(4) { major } else { minor };
                let w = if yi.is_multiple_of(4) { 1.0 } else { 0.75 };
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(w, col));
                }
                y += step;
                yi += 1;
            }
        }
        crate::doc::FillTexture::Dots => {
            let r = (step * 0.16).clamp(1.0, 4.0);
            let mut y = bounds.top() + step * 0.5;
            while y < bounds.bottom() {
                let mut x = bounds.left() + step * 0.5;
                while x < bounds.right() {
                    let pt = pos2(x, y);
                    if clip.contains(pt) {
                        clipped.circle_filled(pt, r, dark);
                    }
                    x += step;
                }
                y += step;
            }
        }
        crate::doc::FillTexture::Grain | crate::doc::FillTexture::Parchment => {
            let mut row = 0usize;
            let mut y = bounds.top() + step * 0.35;
            let s = (step * 0.65).max(3.5);
            while y < bounds.bottom() {
                let offset = if row.is_multiple_of(2) { 0.0 } else { s * 0.5 };
                let mut x = bounds.left() + offset;
                while x < bounds.right() {
                    let pt = pos2(x, y);
                    if clip.contains(pt) {
                        let col = if (row + (x as usize)).is_multiple_of(3) {
                            light
                        } else {
                            dark
                        };
                        clipped.rect_filled(
                            Rect::from_center_size(pt, Vec2::splat((s * 0.28).max(1.2))),
                            0.0,
                            col,
                        );
                    }
                    x += s;
                }
                y += s;
                row += 1;
            }
        }
        crate::doc::FillTexture::Wood => {
            let mut y = bounds.top() + step * 0.5;
            let mut idx = 0usize;
            while y < bounds.bottom() {
                let segs = 24usize;
                let mut run: Vec<Pos2> = Vec::new();
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let px = bounds.left() + bounds.width() * t;
                    let wave =
                        (t * std::f32::consts::TAU * 1.5 + idx as f32 * 0.7).sin() * (step * 0.22);
                    let pt = pos2(px, y + wave);
                    if clip.contains(pt) {
                        run.push(pt);
                    } else if run.len() >= 2 {
                        clipped.add(egui::Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.1, dark),
                        ));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    clipped.add(egui::Shape::line(run, Stroke::new(1.1, dark)));
                }
                y += step * 0.85;
                idx += 1;
            }
        }
        crate::doc::FillTexture::Canvas => {
            let s = (step * 0.75).max(4.0);
            let mut y = bounds.top();
            while y < bounds.bottom() {
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(1.0, dark));
                }
                for (l, r) in clip.horizontal_spans(y + 1.0, bounds) {
                    clipped.line_segment(
                        [pos2(l, y + 1.0), pos2(r, y + 1.0)],
                        Stroke::new(0.8, light),
                    );
                }
                y += s;
            }
            let mut x = bounds.left();
            while x < bounds.right() {
                for (t, b) in clip.vertical_spans(x, bounds) {
                    clipped.line_segment([pos2(x, t), pos2(x, b)], Stroke::new(1.0, dark));
                }
                x += s;
            }
        }
        crate::doc::FillTexture::DiagonalLines => {
            let s = step.max(5.0);
            let span = bounds.width() + bounds.height();
            let mut offset = 0.0;
            while offset <= span {
                let segs = ((bounds.height() / 3.0).clamp(6.0, 64.0)) as usize;
                let mut run: Vec<Pos2> = Vec::new();
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let py = bounds.top() + bounds.height() * t;
                    let px = bounds.left() + offset - (py - bounds.top());
                    let pt = pos2(px, py);
                    if clip.contains(pt) {
                        run.push(pt);
                    } else if run.len() >= 2 {
                        clipped.add(egui::Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.0, dark),
                        ));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    clipped.add(egui::Shape::line(run, Stroke::new(1.0, dark)));
                }
                offset += s;
            }
        }
        crate::doc::FillTexture::Crosshatch => {
            let s = (step * 1.1).max(6.0);
            let span = bounds.width() + bounds.height();
            for dir in [-1.0_f32, 1.0_f32] {
                let mut offset = 0.0;
                while offset <= span {
                    let segs = ((bounds.height() / 3.5).clamp(6.0, 56.0)) as usize;
                    let mut run: Vec<Pos2> = Vec::new();
                    for i in 0..=segs {
                        let t = i as f32 / segs as f32;
                        let py = bounds.top() + bounds.height() * t;
                        let px = if dir < 0.0 {
                            bounds.left() + offset - (py - bounds.top())
                        } else {
                            bounds.left() + offset - (bounds.bottom() - py)
                        };
                        let pt = pos2(px, py);
                        if clip.contains(pt) {
                            run.push(pt);
                        } else if run.len() >= 2 {
                            clipped.add(egui::Shape::line(
                                std::mem::take(&mut run),
                                Stroke::new(0.85, dark),
                            ));
                        } else {
                            run.clear();
                        }
                    }
                    if run.len() >= 2 {
                        clipped.add(egui::Shape::line(run, Stroke::new(0.85, dark)));
                    }
                    offset += s;
                }
            }
        }
        crate::doc::FillTexture::Brick => {
            let bh = (step * 1.1).clamp(6.0, 22.0);
            let bw = bh * 2.0;
            let mut row = 0usize;
            let mut y = bounds.top();
            while y < bounds.bottom() {
                for (l, r) in clip.horizontal_spans(y, bounds) {
                    clipped.line_segment([pos2(l, y), pos2(r, y)], Stroke::new(0.9, dark));
                }
                let x_off = if row.is_multiple_of(2) { 0.0 } else { bw * 0.5 };
                let mut x = bounds.left() + x_off;
                while x < bounds.right() {
                    for (t, b) in clip.vertical_spans(x, bounds) {
                        let ct = t.max(y);
                        let cb = b.min(y + bh);
                        if cb > ct {
                            clipped
                                .line_segment([pos2(x, ct), pos2(x, cb)], Stroke::new(0.9, dark));
                        }
                    }
                    x += bw;
                }
                y += bh;
                row += 1;
            }
        }
        crate::doc::FillTexture::Hexagon => {
            let r = (step * 1.15).clamp(6.0, 20.0);
            let dx = r * 1.5;
            let dy = r * 3.0_f32.sqrt();
            let mut col = 0usize;
            let mut cx = bounds.left();
            while cx <= bounds.right() + r {
                let y_off = if col.is_multiple_of(2) { 0.0 } else { dy * 0.5 };
                let mut cy = bounds.top() + y_off;
                while cy <= bounds.bottom() + r {
                    let center = pos2(cx, cy);
                    if clip.contains(center) {
                        let verts: Vec<Pos2> = (0..=6)
                            .map(|i| {
                                let ang = (i as f32) * std::f32::consts::FRAC_PI_3;
                                pos2(cx + ang.cos() * r, cy + ang.sin() * r)
                            })
                            .collect();
                        clipped.add(egui::Shape::line(verts, Stroke::new(0.85, dark)));
                    }
                    cy += dy;
                }
                cx += dx;
                col += 1;
            }
        }
        crate::doc::FillTexture::Marble => {
            let s = (step * 1.25).clamp(7.0, 26.0);
            let mut row = 0usize;
            let mut y = bounds.top() + s * 0.5;
            while y < bounds.bottom() {
                let segs = 28usize;
                let mut run: Vec<Pos2> = Vec::new();
                for i in 0..=segs {
                    let t = i as f32 / segs as f32;
                    let px = bounds.left() + bounds.width() * t;
                    let vein = (t * std::f32::consts::TAU * 2.0 + row as f32 * 0.9).sin()
                        * (s * 0.35)
                        + (t * std::f32::consts::TAU * 5.0 + row as f32 * 1.7).cos() * (s * 0.14);
                    let pt = pos2(px, y + vein);
                    if clip.contains(pt) {
                        run.push(pt);
                    } else if run.len() >= 2 {
                        clipped.add(egui::Shape::line(
                            std::mem::take(&mut run),
                            Stroke::new(1.0, light),
                        ));
                    } else {
                        run.clear();
                    }
                }
                if run.len() >= 2 {
                    clipped.add(egui::Shape::line(run, Stroke::new(1.0, light)));
                }
                y += s;
                row += 1;
            }
        }
        crate::doc::FillTexture::Checker => {
            let s = (step * 0.85).clamp(4.0, 18.0);
            let mut row = 0usize;
            let mut y = bounds.top();
            while y < bounds.bottom() {
                let mut col = 0usize;
                let mut x = bounds.left();
                while x < bounds.right() {
                    if (row + col).is_multiple_of(2) {
                        let cell = Rect::from_min_size(pos2(x, y), Vec2::splat(s));
                        if clip.contains(cell.center()) {
                            clipped.rect_filled(cell, 0.0, dark);
                        }
                    }
                    x += s;
                    col += 1;
                }
                y += s;
                row += 1;
            }
        }
        _ => {}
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
