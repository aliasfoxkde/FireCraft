//! Document-space hit testing and handle geometry (`CT-34`): keeps object,
//! resize, path-control, auto-shape, and gradient-handle hit testing decoupled
//! from `egui::Ui` rendering.

use crate::app::FireCraft;
use crate::doc::{GradientFill, Obj, Shape};
use eframe::egui::{Rect, Vec2};

/// The editable endpoint selected by the Gradient or Pointer tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientHandle {
    Start,
    End,
}

pub fn gradient_handle_positions(app: &FireCraft) -> Option<(Vec2, Vec2)> {
    let obj = app.selected_object()?;
    let gradient = obj.gradient.or_else(|| match &obj.kind {
        Shape::Gradient { from, to, .. } => Some(GradientFill::new(*from, *to)),
        _ => None,
    })?;
    super::gradient_handle_points(&obj, gradient)
}

pub fn hit_test_gradient_handle(app: &FireCraft, doc_pos: Vec2) -> Option<GradientHandle> {
    let (start, end) = gradient_handle_positions(app)?;
    let tolerance = 8.0 / app.doc().zoom.max(0.1);
    let start_distance = (start - doc_pos).length();
    let end_distance = (end - doc_pos).length();
    let start_hit = start_distance <= tolerance;
    let end_hit = end_distance <= tolerance;
    match (start_hit, end_hit) {
        (true, true) if start_distance <= end_distance => Some(GradientHandle::Start),
        (true, true) => Some(GradientHandle::End),
        (true, false) => Some(GradientHandle::Start),
        (false, true) => Some(GradientHandle::End),
        (false, false) => None,
    }
}

/// Check if `doc_pos` hits the CS6 amber diamond Auto Shape control handle.
pub fn hit_test_auto_handle(app: &FireCraft, doc_pos: Vec2) -> Option<usize> {
    let idx = app.selection.selected?;
    let obj = app
        .doc()
        .page()
        .layers
        .get(app.selection.layer)
        .and_then(|l| l.objects.get(idx))?;
    let (kind_id, h_pos) = super::auto_handle_for(obj)?;
    let tol = 9.0 / app.doc().zoom.max(0.1);
    if (h_pos - doc_pos).length() <= tol {
        Some(kind_id)
    } else {
        None
    }
}

/// Check if `doc_pos` hits one of the 8 resize handles of a selected object.
/// Handles are drawn for every selected object, so all of them are hit-testable;
/// returns the layer, object and handle index of the closest one.
pub fn hit_test_handle(app: &FireCraft, doc_pos: Vec2) -> Option<(usize, usize, usize)> {
    let tol = 7.0 / app.doc().zoom.max(0.1);
    let mut best: Option<((usize, usize), usize, f32)> = None;
    for (li, layer) in app.doc().page().layers.iter().enumerate() {
        for (oi, obj) in layer.objects.iter().enumerate() {
            let selected_here = (li == app.selection.layer && app.is_selected(oi))
                || app.selection.extra_layers.contains(&(li, oi));
            if !selected_here {
                continue;
            }
            let Some((lo, hi)) = obj.bounds() else {
                continue;
            };
            let sel = Rect::from_min_max(lo.to_pos2(), hi.to_pos2());
            // On a small object (e.g. one line of text) the corner tolerance
            // would cover the whole shape and make it impossible to grab the
            // body for a move; keep the handles within a quarter of the size.
            let tol = tol.min(sel.size().x.min(sel.size().y) * 0.25);
            for (i, h) in super::selection_handles(sel).iter().enumerate() {
                let distance = (h.to_vec2() - doc_pos).length();
                if distance <= tol && best.is_none_or(|(_, _, closest)| distance < closest) {
                    best = Some(((li, oi), i, distance));
                }
            }
        }
    }
    best.map(|((layer, object), handle, _)| (layer, object, handle))
}

/// Return the closest editable cubic control handle on the selected path. Incoming handles are
/// reported as `true`; outgoing handles are `false`.
pub fn hit_test_path_control_handle(app: &FireCraft, doc_pos: Vec2) -> Option<(usize, bool)> {
    let obj = app.selected_object()?;
    let Shape::Path {
        points, handles, ..
    } = &obj.kind
    else {
        return None;
    };
    let tolerance = 9.0 / app.doc().zoom.max(0.1);
    let mut best: Option<(usize, bool, f32)> = None;
    for (index, (anchor, handle)) in points.iter().zip(handles).enumerate() {
        for (incoming, offset) in [(true, handle.incoming), (false, handle.outgoing)] {
            if offset.length_sq() <= f32::EPSILON {
                continue;
            }
            let distance_sq = (*anchor + offset - doc_pos).length_sq();
            if distance_sq <= tolerance * tolerance
                && best.is_none_or(|(_, _, best_distance)| distance_sq < best_distance)
            {
                best = Some((index, incoming, distance_sq));
            }
        }
    }
    best.map(|(index, incoming, _)| (index, incoming))
}

pub fn hit_test(app: &FireCraft, p: Vec2) -> Option<(usize, usize)> {
    let doc = app.doc();
    for (li, layer) in doc.page().layers.iter().enumerate().rev() {
        if !layer.visible || layer.locked {
            continue;
        }
        if layer.is_web_layer && !app.canvas.show_slices {
            continue;
        }
        for (oi, obj) in layer.objects.iter().enumerate().rev() {
            if !obj.visible || obj.locked {
                continue;
            }
            if hit_obj(obj, p) {
                return Some((li, oi));
            }
        }
    }
    None
}

pub(crate) fn hit_obj(obj: &Obj, p: Vec2) -> bool {
    match &obj.kind {
        Shape::Rect { min, max, .. }
        | Shape::Gradient { min, max, .. }
        | Shape::Slice { min, max, .. } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            p.x >= lo.x && p.x <= hi.x && p.y >= lo.y && p.y <= hi.y
        }
        Shape::Ellipse { center, radius, .. } => {
            let rx = radius.x.abs().max(0.001);
            let ry = radius.y.abs().max(0.001);
            let dx = (p.x - center.x) / rx;
            let dy = (p.y - center.y) / ry;
            dx * dx + dy * dy <= 1.0
        }
        Shape::Polygon { center, radius, .. } => (p - *center).length() <= radius.max(4.0),
        Shape::Line { a, b } => {
            let dir = *b - *a;
            let len2 = dir.length_sq();
            if len2 <= f32::EPSILON {
                return (*a - p).length() < 6.0;
            }
            let t = ((p - *a).dot(dir) / len2).clamp(0.0, 1.0);
            let proj = *a + dir * t;
            (proj - p).length() < 6.0
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let path_points = crate::geometry::flatten_path(points, handles, *closed, 0.5);
            if *closed
                && (obj.fill.is_some_and(|color| color.a() > 0) || obj.gradient.is_some())
                && obj
                    .path_triangulation_cache
                    .triangulate(&path_points)
                    .is_some()
                && super::point_in_polygon(&path_points, p)
            {
                return true;
            }
            let segment_count = if *closed {
                path_points.len()
            } else {
                path_points.len().saturating_sub(1)
            };
            for index in 0..segment_count {
                let a = path_points[index];
                let b = path_points[(index + 1) % path_points.len()];
                let dir = b - a;
                let len2 = dir.length_sq();
                if len2 <= f32::EPSILON {
                    continue;
                }
                let t = ((p - a).dot(dir) / len2).clamp(0.0, 1.0);
                let proj = a + dir * t;
                if (proj - p).length() < 6.0 {
                    return true;
                }
            }
            false
        }
        Shape::Text { at, text, size, .. } => {
            let w = crate::doc::text_width(text, *size);
            p.x >= at.x && p.x <= at.x + w && p.y >= at.y - size * 1.2 && p.y <= at.y
        }
        Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } => {
            if p.x < at.x || p.x > at.x + size.x || p.y < at.y || p.y > at.y + size.y {
                return false;
            }
            let pw = (pixel_size.x.round() as i32).max(1);
            let ph = (pixel_size.y.round() as i32).max(1);
            let bytes = pixels.as_slice();
            if bytes.len() < (pw as usize).saturating_mul(ph as usize).saturating_mul(4) {
                return true;
            }
            let ux = ((p.x - at.x) / size.x.max(1.0) * pw as f32).floor() as i32;
            let uy = ((p.y - at.y) / size.y.max(1.0) * ph as f32).floor() as i32;
            // Check a 3px radius so thin brush/pencil strokes are easy to grab while
            // transparent areas of a full-canvas Paint Layer fall through to objects below.
            for dy in -2..=2 {
                for dx in -2..=2 {
                    let sx = ux + dx;
                    let sy = uy + dy;
                    if sx >= 0 && sx < pw && sy >= 0 && sy < ph {
                        let off = ((sy as usize) * (pw as usize) + (sx as usize)) * 4;
                        if bytes.get(off + 3).copied().unwrap_or(0) > 8 {
                            return true;
                        }
                    }
                }
            }
            false
        }
        Shape::SymbolInstance { at, scale, .. } => {
            let s = Vec2::new(64.0 * scale.x.abs(), 64.0 * scale.y.abs());
            p.x >= at.x && p.x <= at.x + s.x && p.y >= at.y && p.y <= at.y + s.y
        }
        Shape::Group { children } => children.iter().any(|ch| hit_obj(ch, p)),
    }
}
