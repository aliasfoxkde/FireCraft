//! Transform box rendering: selection handles, rotation handle, and bounding box outline.

use super::*;

pub(crate) fn draw_transform_box(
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
