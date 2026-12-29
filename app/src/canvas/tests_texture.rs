//! Texture fill clipping and raster coverage tests.

use super::*;

#[test]
fn texture_clip_rejects_corners_outside_shapes() {
    let bounds = Rect::from_min_max(pos2(0.0, 0.0), pos2(100.0, 100.0));

    // Rounded rect (corner radius 20): center inside, (2, 2) outside rounded corner.
    let rr = TextureClip::Rect(bounds, egui::CornerRadius::same(20));
    assert!(rr.contains(pos2(50.0, 50.0)));
    assert!(!rr.contains(pos2(2.0, 2.0)));
    let spans = rr.horizontal_spans(2.0, bounds);
    assert_eq!(spans.len(), 1);
    assert!(spans[0].0 > 10.0 && spans[0].1 < 90.0);

    // Ellipse centered at (50,50) radius (50,50): center inside, corner (5,5) outside.
    let el = TextureClip::Ellipse(pos2(50.0, 50.0), Vec2::splat(50.0));
    assert!(el.contains(pos2(50.0, 50.0)));
    assert!(!el.contains(pos2(5.0, 5.0)));

    // Diamond polygon: center inside, all 4 bounding-box corners strictly outside.
    let diamond = [
        pos2(50.0, 0.0),
        pos2(100.0, 50.0),
        pos2(50.0, 100.0),
        pos2(0.0, 50.0),
    ];
    let poly = TextureClip::Polygon(&diamond);
    assert!(poly.contains(pos2(50.0, 50.0)));
    for corner in [
        pos2(5.0, 5.0),
        pos2(95.0, 5.0),
        pos2(95.0, 95.0),
        pos2(5.0, 95.0),
    ] {
        assert!(
            !poly.contains(corner),
            "corner {corner:?} must be outside diamond"
        );
    }
    let mid_spans = poly.horizontal_spans(25.0, bounds);
    assert_eq!(mid_spans.len(), 1);
    assert!((mid_spans[0].0 - 25.0).abs() < 0.5 && (mid_spans[0].1 - 75.0).abs() < 0.5);
}

#[test]
fn textured_shape_draws_without_reentrant_context_lock() {
    let mut textured = Obj::new(
        Shape::Rect {
            min: Vec2::new(10.0, 10.0),
            max: Vec2::new(110.0, 90.0),
            corner_radius: 6.0,
            filled: true,
        },
        Some(Color32::from_rgb(48, 86, 168)),
        None,
    );
    textured.fill_texture = crate::doc::FillTexture::Hexagon;
    textured.fill_texture_amount = 55.0;

    let mut app = app_with_objects(vec![textured.clone()]);
    let ctx = egui::Context::default();
    let mut output = ctx.run_ui(
        egui::RawInput {
            screen_rect: Some(Rect::from_min_size(Pos2::ZERO, Vec2::new(240.0, 180.0))),
            ..Default::default()
        },
        |ui| {
            draw_obj(
                ui.painter(),
                &mut app,
                &textured,
                Vec2::ZERO,
                1.0,
                1.0,
                (0, 0),
                false,
                false,
            );
        },
    );
    let has_mesh = output
        .shapes
        .iter()
        .any(|cs| matches!(cs.shape, egui::Shape::Mesh(_)));
    assert!(
        has_mesh,
        "textured vector shape must emit a UV-mapped GPU mesh without deadlocking egui::Context"
    );
    output.textures_delta.clear();
}

#[test]
fn ruler_strip_hit_test_separates_horizontal_vertical_and_corner() {
    let rect = Rect::from_min_max(pos2(10.0, 20.0), pos2(510.0, 420.0));
    let ruler = 22.0;

    // Top-left corner unit badge must NOT create a guide.
    assert_eq!(hit_test_ruler_strip(rect, ruler, pos2(15.0, 25.0)), None);
    // Horizontal top ruler strip -> Some(true)
    assert_eq!(
        hit_test_ruler_strip(rect, ruler, pos2(120.0, 30.0)),
        Some(true)
    );
    // Vertical left ruler strip -> Some(false)
    assert_eq!(
        hit_test_ruler_strip(rect, ruler, pos2(18.0, 180.0)),
        Some(false)
    );
    // Canvas interior -> None
    assert_eq!(hit_test_ruler_strip(rect, ruler, pos2(150.0, 200.0)), None);
}

#[test]
fn guide_hit_test_and_snapping_work_for_both_axes() {
    let content = Rect::from_min_max(pos2(22.0, 22.0), pos2(522.0, 422.0));
    let origin = Vec2::new(22.0, 22.0);
    let zoom = 1.0;
    let guides_h = [120.0_f32];
    let guides_v = [240.0_f32];

    assert_eq!(
        hit_test_guide(
            content,
            origin,
            zoom,
            &guides_h,
            &guides_v,
            pos2(100.0, 145.0)
        ),
        Some((true, 0))
    );
    assert_eq!(
        hit_test_guide(
            content,
            origin,
            zoom,
            &guides_h,
            &guides_v,
            pos2(260.0, 80.0)
        ),
        Some((false, 0))
    );
    assert_eq!(
        hit_test_guide(
            content,
            origin,
            zoom,
            &guides_h,
            &guides_v,
            pos2(100.0, 300.0)
        ),
        None
    );

    let mut app = FireCraft::new(None);
    app.snap_to_grid = false;
    app.snap_to_guides = true;
    app.snap_tolerance = 6.0;
    app.doc_mut().page_mut().guides_h.push(120.0);
    app.doc_mut().page_mut().guides_v.push(240.0);

    let snapped = app.snap_pos(Vec2::new(243.0, 117.0));
    assert_eq!(snapped, Vec2::new(240.0, 120.0));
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
