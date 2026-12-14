//! Canvas pointer & wheel gesture dispatch: hand-pan, pen tool, selection drags,
//! and zoom/scroll wheel handling. Extracted from `canvas::show` so the input
//! routing lives in one place.

use super::{CanvasViewMode, FireCraft, Tool, hit_test};
use crate::constants;
use crate::doc::Shape;
use eframe::egui::{self, Pos2, Rect, Vec2, pos2};

/// Everything `show` computes before dispatching gestures.
pub struct GestureContext<'a> {
    pub ui: &'a egui::Ui,
    pub app: &'a mut FireCraft,
    pub rect: Rect,
    pub canvas_resp: egui::Response,
    pub zoom: f32,
    pub page_size: Vec2,
    pub viewport_offset: Vec2,
    pub pressed: bool,
    pub down: bool,
    pub dragged: bool,
    pub released: bool,
    pub secondary_clicked: bool,
    pub middle_down: bool,
    pub pointer_delta: Vec2,
    pub pointer_pos: Pos2,
    pub alt: bool,
    pub ctrl: bool,
    pub shift: bool,
    pub space_down: bool,
    pub scroll_vec: Vec2,
    pub egui_zoom_delta: f32,
    pub over_canvas: bool,
}

pub fn dispatch_gestures(ctx: GestureContext<'_>) {
    let GestureContext {
        ui,
        app,
        rect,
        canvas_resp,
        zoom,
        page_size,
        viewport_offset,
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
        over_canvas,
    } = ctx;
    if !over_canvas {
        app.cursor_doc_pos = None;
        return;
    }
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

    let hand_mode_active = app.tool == Tool::Hand || middle_down || space_down || app.alt_hand_pan;
    if hand_mode_active {
        ui.ctx().set_cursor_icon(egui::CursorIcon::PointingHand);
    } else if app.tool == Tool::Path {
        ui.ctx().set_cursor_icon(egui::CursorIcon::Crosshair);
    }

    // Direct 2D Hand panning via Middle-Mouse drag, Space+drag, Hand Tool drag, or Alt+Scroll Hand mode
    if (middle_down || (space_down && down) || (app.tool == Tool::Hand && down) || app.alt_hand_pan)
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
                // CS6 context-menu pick: right-click selects hit object or clears selection on empty canvas.
                if let Some((li, oi)) = hit_test(app, doc_pos) {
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
        if app.drag.is_some() && ui.input(|i| !i.focused || i.key_pressed(egui::Key::Escape)) {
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
                "Hand Pan active (move mouse while holding Alt, or middle-drag to pan)".to_string();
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
}
