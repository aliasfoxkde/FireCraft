//! Viewport transforms and rendering helpers for canvas drawing.

use crate::doc::{GradientFill, Obj};
use eframe::egui::{Color32, Mesh, Painter, Pos2, Rect, Vec2, pos2};

/// Converts document-space coordinates to screen-space coordinates.
#[allow(dead_code)]
pub fn to_screen(origin: Vec2, zoom: f32, p: Vec2) -> Pos2 {
    pos2(origin.x + p.x * zoom, origin.y + p.y * zoom)
}

/// Paints a solid-colored mesh from points and triangles.
pub fn paint_solid_mesh(
    painter: &Painter,
    points: &[Pos2],
    triangles: &[[usize; 3]],
    color: Color32,
) {
    if points.is_empty() || triangles.is_empty() {
        return;
    }
    let mut mesh = Mesh::default();
    for point in points {
        mesh.colored_vertex(*point, color);
    }
    for [a, b, c] in triangles {
        mesh.add_triangle(*a as u32, *b as u32, *c as u32);
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Subdivides a gradient mesh for smoother rendering.
#[allow(dead_code)]
pub fn subdivide_gradient_mesh(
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
#[allow(dead_code)]
    (pts, tris)
}

/// Paints a gradient mesh.
#[allow(dead_code)]
pub fn paint_gradient_mesh(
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
#[allow(dead_code)]
    }
    painter.add(egui::Shape::mesh(mesh));
}

/// Generates gradient fan triangles.
#[allow(dead_code)]
pub fn gradient_fan_triangles(point_count: usize) -> Vec<[usize; 3]> {
    (0..point_count)
        .map(|index| [0, index + 1, ((index + 1) % point_count) + 1])
        .collect()
}

/// Generates rounded rectangle gradient points.
#[allow(dead_code)]
pub fn rounded_rect_gradient_points(rect: Rect, radius: f32) -> Vec<Pos2> {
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
#[allow(dead_code)]
            ));
        }
    }
    points
}

/// Generates gradient handle points.
#[allow(dead_code)]
pub fn gradient_handle_points(obj: &Obj, gradient: &GradientFill) -> Option<(Vec2, Vec2)> {
    let (lo, hi) = obj.bounds()?;
    let size = hi - lo;
    Some((
        lo + Vec2::new(size.x * gradient.start_pos.x, size.y * gradient.start_pos.y),
        lo + Vec2::new(size.x * gradient.end_pos.x, size.y * gradient.end_pos.y),
    ))
}
#[allow(dead_code)]
pub fn paint_gradient(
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
