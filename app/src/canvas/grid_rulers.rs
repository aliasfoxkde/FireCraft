use super::*;

/// Thickness of the ruler strips along the top and left canvas edges.
pub(super) const RULER_THICKNESS: f32 = 22.0;

pub(super) fn draw_grid(
    painter: &Painter,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    step: f32,
    subdivisions: u32,
    stroke: Color32,
) {
    let mut screen_step = step.max(4.0) * zoom.max(0.01);
    while screen_step < 10.0 {
        screen_step *= 2.0;
    }
    let subdivisions = subdivisions.max(1);
    let minor_step = screen_step / subdivisions as f32;
    let major = Stroke::new(1.0, stroke.gamma_multiply(0.8));
    let minor = Stroke::new(1.0, stroke.gamma_multiply(0.25));
    for (x, is_major) in grid_lines(
        rect.left(),
        rect.right(),
        origin.x,
        minor_step,
        subdivisions,
    ) {
        painter.vline(
            x,
            rect.top()..=rect.bottom(),
            if is_major { major } else { minor },
        );
    }
    for (y, is_major) in grid_lines(
        rect.top(),
        rect.bottom(),
        origin.y,
        minor_step,
        subdivisions,
    ) {
        painter.hline(
            rect.left()..=rect.right(),
            y,
            if is_major { major } else { minor },
        );
    }
}

/// The grid lines crossing `[min, max]` on one axis: their screen position and
/// whether the line is a cell boundary (every `subdivisions`-th line).
fn grid_lines(
    min: f32,
    max: f32,
    origin: f32,
    minor_step: f32,
    subdivisions: u32,
) -> Vec<(f32, bool)> {
    if !minor_step.is_finite() || minor_step <= 0.0 {
        return Vec::new();
    }
    let subdivisions = i64::from(subdivisions.max(1));
    let first = ((min - origin) / minor_step).floor() as i64;
    let last = ((max - origin) / minor_step).ceil() as i64;
    (first..=last)
        .map(|i| {
            (
                origin + i as f32 * minor_step,
                i.rem_euclid(subdivisions) == 0,
            )
        })
        .collect()
}

pub(super) fn draw_guides(painter: &Painter, rect: Rect, origin: Vec2, zoom: f32, app: &FireCraft) {
    let stroke = Stroke::new(1.0, app.host.palette.guide);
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

pub(super) fn draw_rulers(
    painter: &Painter,
    rect: Rect,
    origin: Vec2,
    zoom: f32,
    palette: crate::theme::Palette,
    unit: crate::app::RulerUnit,
    dpi: f32,
) {
    let strip_h = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.right(), rect.top() + RULER_THICKNESS),
    );
    let strip_v = Rect::from_min_max(
        pos2(rect.left(), rect.top()),
        pos2(rect.left() + RULER_THICKNESS, rect.bottom()),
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
        if x >= strip_h.left() + RULER_THICKNESS && x <= strip_h.right() {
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
                if sx < strip_h.left() + RULER_THICKNESS || sx > strip_h.right() {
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
        if y >= strip_v.top() + RULER_THICKNESS && y <= strip_v.bottom() {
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
                if sy < strip_v.top() + RULER_THICKNESS || sy > strip_v.bottom() {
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
    let corner = Rect::from_min_size(rect.min, Vec2::splat(RULER_THICKNESS));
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grid_lines_marks_every_subdivided_boundary_as_major() {
        let lines = grid_lines(0.0, 20.0, 0.0, 5.0, 4);
        let xs: Vec<f32> = lines.iter().map(|(x, _)| *x).collect();
        assert_eq!(xs, vec![0.0, 5.0, 10.0, 15.0, 20.0]);
        let majors: Vec<bool> = lines.iter().map(|(_, major)| *major).collect();
        assert_eq!(majors, vec![true, false, false, false, true]);
    }

    #[test]
    fn grid_lines_follow_the_origin_offset() {
        // Origin 3 with a 5 px minor step: lines at 3 + 5i, so 8, 13, 18, 23.
        let lines = grid_lines(10.0, 21.0, 3.0, 5.0, 2);
        let xs: Vec<f32> = lines.iter().map(|(x, _)| *x).collect();
        assert_eq!(xs, vec![8.0, 13.0, 18.0, 23.0]);
        // The range covers the line before and after the visible span so that
        // clipping never loses one; i = -1 is a minor line, i = 0 a boundary.
        let majors: Vec<bool> = lines.iter().map(|(_, major)| *major).collect();
        assert_eq!(majors, vec![false, true, false, true]);
    }

    #[test]
    fn grid_lines_is_empty_for_a_degenerate_step() {
        assert!(grid_lines(0.0, 10.0, 0.0, 0.0, 4).is_empty());
        assert!(grid_lines(0.0, 10.0, 0.0, f32::NAN, 4).is_empty());
    }
}
