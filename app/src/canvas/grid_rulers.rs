use super::*;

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

pub(super) fn draw_guides(painter: &Painter, rect: Rect, origin: Vec2, zoom: f32, app: &FireCraft) {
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
