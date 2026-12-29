//! Document-space hit testing and handle geometry (`CT-34`): keeps object,
//! resize, path-control, auto-shape, and gradient-handle hit testing decoupled
//! from `egui::Ui` rendering.

use crate::app::FireCraft;
use crate::doc::{GradientFill, Obj, Shape};
use eframe::egui::{Pos2, Rect, Vec2, pos2};

/// Returns the 8 resize handle positions (4 corners + 4 edge midpoints) for a selection rect.
#[allow(dead_code)]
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

/// Returns the position of the rotation handle (top-center, offset above the selection).
#[allow(dead_code)]
pub fn rotate_handle_pos(sel: Rect, zoom: f32) -> Pos2 {
    pos2(sel.center().x, sel.top() - 22.0 / zoom.max(0.1))
}
/// Returns the cursor icon for a resize handle index.
#[allow(dead_code)]
pub fn resize_handle_cursor(handle_idx: usize) -> egui::CursorIcon {
    match handle_idx {
        0 | 4 => egui::CursorIcon::ResizeNwSe,
        2 | 6 => egui::CursorIcon::ResizeNeSw,
        1 | 5 => egui::CursorIcon::ResizeVertical,
        3 | 7 => egui::CursorIcon::ResizeHorizontal,
        _ => egui::CursorIcon::Default,
    }
}
/// Returns the auto-shape control handle index and position for an object, if it has one.
/// Index 0 = rectangle corner radius, 1 = polygon star inner radius, 2 = smart shape.
#[allow(dead_code)]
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

/// The editable endpoint (or connecting bar) selected by the Gradient or Pointer tool.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GradientHandle {
    Start,
    End,
    Bar,
}

pub fn gradient_handle_positions(app: &FireCraft) -> Option<(Vec2, Vec2)> {
    let obj = app.selected_object()?;
    let fallback_gradient = match &obj.kind {
        Shape::Gradient { from, to, .. } => Some(GradientFill::new(*from, *to)),
        _ => None,
    };
    let gradient = obj.gradient.as_ref().or(fallback_gradient.as_ref())?;
    super::gradient_handle_points(&obj, gradient)
}

pub fn hit_test_gradient_handle(app: &FireCraft, doc_pos: Vec2) -> Option<GradientHandle> {
    hit_test_gradient_handle_for_pointer(app, doc_pos, false)
}

pub fn hit_test_gradient_handle_for_pointer(
    app: &FireCraft,
    doc_pos: Vec2,
    touch: bool,
) -> Option<GradientHandle> {
    let (start, end) = gradient_handle_positions(app)?;
    let zoom = app.doc().zoom.max(0.1);
    let tolerance = (if touch { 18.0 } else { 12.0 }) / zoom;
    let start_distance = (start - doc_pos).length();
    let end_distance = (end - doc_pos).length();
    let start_hit = start_distance <= tolerance;
    let end_hit = end_distance <= tolerance;
    match (start_hit, end_hit) {
        (true, true) if start_distance <= end_distance => Some(GradientHandle::Start),
        (true, true) => Some(GradientHandle::End),
        (true, false) => Some(GradientHandle::Start),
        (false, true) => Some(GradientHandle::End),
        (false, false) => {
            // Also allow grabbing the gradient direction bar itself to shift the axis.
            let ab = end - start;
            let len_sq = ab.length_sq();
            if len_sq > f32::EPSILON {
                let t = ((doc_pos - start).dot(ab) / len_sq).clamp(0.0, 1.0);
                let proj = start + ab * t;
                if (doc_pos - proj).length() <= (if touch { 12.0 } else { 7.0 }) / zoom {
                    return Some(GradientHandle::Bar);
                }
            }
            None
        }
    }
}

/// Check if `doc_pos` hits the CS6 amber diamond Auto Shape control handle.
pub fn hit_test_auto_handle(app: &FireCraft, doc_pos: Vec2) -> Option<usize> {
    hit_test_auto_handle_for_pointer(app, doc_pos, false)
}

pub fn hit_test_auto_handle_for_pointer(
    app: &FireCraft,
    doc_pos: Vec2,
    touch: bool,
) -> Option<usize> {
    let idx = app.selected?;
    let obj = app
        .doc()
        .page()
        .layers
        .get(app.selected_layer)
        .and_then(|l| l.objects.get(idx))?;
    let (kind_id, h_pos) = super::auto_handle_for(obj)?;
    let tol = (if touch { 16.0 } else { 9.0 }) / app.doc().zoom.max(0.1);
    if (h_pos - doc_pos).length() <= tol {
        Some(kind_id)
    } else {
        None
    }
}

/// Check if `doc_pos` hits the top-center rotation handle or an outer corner rotation zone
/// of the currently selected object.
pub fn hit_test_rotate_handle(app: &FireCraft, doc_pos: Vec2) -> bool {
    hit_test_rotate_handle_for_pointer(app, doc_pos, false)
}

pub fn hit_test_rotate_handle_for_pointer(app: &FireCraft, doc_pos: Vec2, touch: bool) -> bool {
    let Some((lo, hi)) = app.selected_bounds() else {
        return false;
    };
    let sel = Rect::from_min_max(lo.to_pos2(), hi.to_pos2());
    let zoom = app.doc().zoom.max(0.1);
    let knob = super::rotate_handle_pos(sel, zoom);
    if (knob.to_vec2() - doc_pos).length() <= (if touch { 16.0 } else { 10.0 }) / zoom {
        return true;
    }
    // Corner-hover rotation: hovering just outside any of the 4 selection corners
    // (outside the resize handle square and outside the selection box) activates rotation.
    if hit_test_handle_for_pointer(app, doc_pos, touch).is_some() || sel.contains(doc_pos.to_pos2())
    {
        return false;
    }
    let corner_tol = (if touch { 24.0 } else { 18.0 }) / zoom;
    let handles = super::selection_handles(sel);
    [handles[0], handles[2], handles[4], handles[6]]
        .iter()
        .any(|c| (c.to_vec2() - doc_pos).length() <= corner_tol)
}

/// Check if `doc_pos` hits one of the 8 resize handles of the currently selected object.
pub fn hit_test_handle(app: &FireCraft, doc_pos: Vec2) -> Option<usize> {
    hit_test_handle_for_pointer(app, doc_pos, false)
}

pub fn hit_test_handle_for_pointer(app: &FireCraft, doc_pos: Vec2, touch: bool) -> Option<usize> {
    let (lo, hi) = app.selected_bounds()?;
    let sel = Rect::from_min_max(lo.to_pos2(), hi.to_pos2());
    let tol = (if touch { 14.0 } else { 7.0 }) / app.doc().zoom.max(0.1);
    for (i, h) in super::selection_handles(sel).iter().enumerate() {
        if (h.to_vec2() - doc_pos).length() <= tol {
            return Some(i);
        }
    }
    None
}

/// Return the closest editable cubic control handle on the selected path. Incoming handles are
/// reported as `true`; outgoing handles are `false`.
pub fn hit_test_path_control_handle(app: &FireCraft, doc_pos: Vec2) -> Option<(usize, bool)> {
    hit_test_path_control_handle_for_pointer(app, doc_pos, false)
}

pub fn hit_test_path_control_handle_for_pointer(
    app: &FireCraft,
    doc_pos: Vec2,
    touch: bool,
) -> Option<(usize, bool)> {
    let obj = app.selected_subselect_object()?;
    let Shape::Path {
        points, handles, ..
    } = &obj.kind
    else {
        return None;
    };
    let tolerance = (if touch { 16.0 } else { 9.0 }) / app.doc().zoom.max(0.1);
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
    let zoom = doc.zoom.max(0.1);
    for (li, layer) in doc.page().layers.iter().enumerate().rev() {
        if !layer.visible || layer.locked {
            continue;
        }
        if layer.is_web_layer && !app.show_slices {
            continue;
        }
        for (oi, obj) in layer.objects.iter().enumerate().rev() {
            if !obj.visible || obj.locked {
                continue;
            }
            if hit_obj_with_zoom(obj, p, zoom) {
                return Some((li, oi));
            }
        }
    }
    None
}

pub(crate) fn hit_obj(obj: &Obj, p: Vec2) -> bool {
    hit_obj_with_zoom(obj, p, 1.0)
}

/// Recursively resolve the deepest visible, unlocked child index path inside a `Shape::Group`
/// under `p` so Subselection can edit grouped paths/objects directly without ungrouping.
pub fn hit_test_group_child(obj: &Obj, p: Vec2, zoom: f32) -> Vec<usize> {
    let mut path = Vec::new();
    let mut cur = obj;
    while let Shape::Group { children } = &cur.kind {
        let Some((ci, child)) = children
            .iter()
            .enumerate()
            .rev()
            .find(|(_, c)| c.visible && !c.locked && hit_obj_with_zoom(c, p, zoom))
        else {
            break;
        };
        path.push(ci);
        cur = child;
    }
    path
}

fn hit_obj_with_zoom(obj: &Obj, p: Vec2, zoom: f32) -> bool {
    let p = if obj.rotation_rad.abs() > 1e-6 {
        if let Some((lo, hi)) = obj.unrotated_bounds() {
            let c = (lo + hi) * 0.5;
            let d = p - c;
            let (sin_a, cos_a) = (-obj.rotation_rad).sin_cos();
            c + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a)
        } else {
            p
        }
    } else {
        p
    };
    let stroke_tol = (8.0 / zoom.max(0.1)).max(obj.width * 0.5 + 3.0);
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
                return (*a - p).length() <= stroke_tol;
            }
            let t = ((p - *a).dot(dir) / len2).clamp(0.0, 1.0);
            let proj = *a + dir * t;
            (proj - p).length() <= stroke_tol
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let path_points = crate::geometry::flatten_path(points, handles, *closed, 0.5);
            if *closed
                && (obj.fill.is_some_and(|color| color.a() > 0) || obj.gradient.is_some())
                && super::point_in_polygon(&path_points, p)
                && !obj
                    .path_holes
                    .iter()
                    .any(|hole| super::point_in_polygon(hole, p))
            {
                return true;
            }
            let hit_ring_stroke = |ring: &[Vec2], is_closed: bool| -> bool {
                let seg_count = if is_closed {
                    ring.len()
                } else {
                    ring.len().saturating_sub(1)
                };
                for index in 0..seg_count {
                    let a = ring[index];
                    let b = ring[(index + 1) % ring.len()];
                    let dir = b - a;
                    let len2 = dir.length_sq();
                    if len2 <= f32::EPSILON {
                        continue;
                    }
                    let t = ((p - a).dot(dir) / len2).clamp(0.0, 1.0);
                    let proj = a + dir * t;
                    if (proj - p).length() <= stroke_tol {
                        return true;
                    }
                }
                false
            };
            if hit_ring_stroke(&path_points, *closed) {
                return true;
            }
            obj.path_holes
                .iter()
                .any(|hole| hit_ring_stroke(hole, true))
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
