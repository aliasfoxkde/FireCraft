//! Pure polygon operations shared by canvas rendering and picking.
//!
//! `triangulate_simple_polygon` returns triangle indices into the caller's original point slice.
//! It ignores duplicate closing points and redundant forward collinear anchors. Degenerate and
//! self-intersecting contours return `None`; callers should keep their editable outline but not
//! invent a filled silhouette.

use eframe::egui::Vec2;
use std::cell::RefCell;
use std::sync::Arc;

use crate::doc::PathHandles;

/// Snaps `target` onto the nearest 45° ray (0°, 45°, 90°, 135°, 180°, 225°, 270°, 315°)
/// radiating from `anchor`, preserving the distance between them.
pub(crate) fn snap_angle_45(anchor: Vec2, target: Vec2) -> Vec2 {
    let d = target - anchor;
    let len = d.length();
    if len <= 0.01 {
        return target;
    }
    let step = std::f32::consts::FRAC_PI_4;
    let ang = (d.y.atan2(d.x) / step).round() * step;
    anchor + Vec2::new(ang.cos() * len, ang.sin() * len)
}

pub(crate) fn snap_optional_45(
    anchor: Option<Vec2>,
    target: Option<Vec2>,
    shift: bool,
) -> Option<Vec2> {
    if shift && let (Some(prev), Some(cur)) = (anchor, target) {
        Some(snap_angle_45(prev, cur))
    } else {
        target
    }
}

pub(crate) fn pen_preview_points(
    nodes: &[Vec2],
    handles: &[PathHandles],
    cursor: Option<Vec2>,
    tolerance: f32,
) -> Vec<Vec2> {
    let Some(cursor) = cursor else {
        return flatten_path(nodes, handles, false, tolerance);
    };
    let mut preview_nodes = nodes.to_vec();
    preview_nodes.push(cursor);
    let mut preview_handles: Vec<_> = handles.iter().take(nodes.len()).copied().collect();
    preview_handles.resize(preview_nodes.len(), PathHandles::default());
    flatten_path(&preview_nodes, &preview_handles, false, tolerance)
}

/// Flatten a path's cubic Bézier segments into a pixel-tolerant polyline. Missing handle entries
/// represent legacy sharp anchors. This is the shared geometry path for raster painting and hit
/// testing; SVG export keeps the original cubic commands.
pub(crate) fn flatten_path(
    points: &[Vec2],
    handles: &[PathHandles],
    closed: bool,
    tolerance: f32,
) -> Vec<Vec2> {
    if points.is_empty() {
        return Vec::new();
    }
    if points.len() == 1 {
        return points.to_vec();
    }

    let mut flattened = Vec::new();
    flattened.push(points[0]);
    let segment_count = if closed {
        points.len()
    } else {
        points.len() - 1
    };
    let tolerance = if tolerance.is_finite() {
        tolerance.max(0.01)
    } else {
        0.5
    };

    for index in 0..segment_count {
        let next = (index + 1) % points.len();
        let start = points[index];
        let end = points[next];
        let start_handles = handles.get(index).copied().unwrap_or_default();
        let end_handles = handles.get(next).copied().unwrap_or_default();
        flatten_cubic(
            start,
            start + start_handles.outgoing,
            end + end_handles.incoming,
            end,
            tolerance,
            0,
            &mut flattened,
        );
    }

    if closed
        && flattened.len() > 1
        && (flattened[0] - *flattened.last().expect("nonempty path")).length_sq() <= 1.0e-8
    {
        flattened.pop();
    }
    flattened
}

fn flatten_cubic(
    start: Vec2,
    control1: Vec2,
    control2: Vec2,
    end: Vec2,
    tolerance: f32,
    depth: u8,
    output: &mut Vec<Vec2>,
) {
    if depth >= 12
        || (point_line_distance(control1, start, end)
            .max(point_line_distance(control2, start, end))
            <= tolerance)
    {
        output.push(end);
        return;
    }

    let p01 = (start + control1) * 0.5;
    let p12 = (control1 + control2) * 0.5;
    let p23 = (control2 + end) * 0.5;
    let p012 = (p01 + p12) * 0.5;
    let p123 = (p12 + p23) * 0.5;
    let midpoint = (p012 + p123) * 0.5;
    flatten_cubic(start, p01, p012, midpoint, tolerance, depth + 1, output);
    flatten_cubic(midpoint, p123, p23, end, tolerance, depth + 1, output);
}

fn point_line_distance(point: Vec2, start: Vec2, end: Vec2) -> f32 {
    let chord = end - start;
    let length = chord.length();
    if length <= f32::EPSILON {
        (point - start).length()
    } else {
        let cross = chord.x * (start.y - point.y) - (start.x - point.x) * chord.y;
        cross.abs() / length
    }
}

const MIN_GEOMETRY_SCALE: f32 = 1.0;
const RELATIVE_DISTANCE_EPSILON: f32 = 1.0e-6;
const RELATIVE_AREA_EPSILON: f32 = 1.0e-7;

#[derive(Clone, Debug, Default)]
pub(crate) struct PathTriangulationCache {
    entry: RefCell<Option<CachedTriangulation>>,
}

#[derive(Clone, Debug)]
struct CachedTriangulation {
    point_bits: Vec<[u32; 2]>,
    triangles: Option<Arc<[[usize; 3]]>>,
}

impl PartialEq for PathTriangulationCache {
    // This derived cache is not part of an object's document or equality semantics.
    fn eq(&self, _other: &Self) -> bool {
        true
    }
}

impl PathTriangulationCache {
    pub(crate) fn triangulate(&self, points: &[Vec2]) -> Option<Arc<[[usize; 3]]>> {
        let mut entry = self.entry.borrow_mut();
        if let Some(cached) = entry.as_ref()
            && cached.point_bits.len() == points.len()
            && cached.point_bits.iter().zip(points).all(|(cached, point)| {
                cached[0] == point.x.to_bits() && cached[1] == point.y.to_bits()
            })
        {
            return cached.triangles.clone();
        }

        let triangles = triangulate_simple_polygon(points).map(Arc::<[[usize; 3]]>::from);
        *entry = Some(CachedTriangulation {
            point_bits: points
                .iter()
                .map(|point| [point.x.to_bits(), point.y.to_bits()])
                .collect(),
            triangles: triangles.clone(),
        });
        triangles
    }
}

pub(crate) fn triangulate_simple_polygon(points: &[Vec2]) -> Option<Vec<[usize; 3]>> {
    if points.len() < 3
        || points
            .iter()
            .any(|point| !point.x.is_finite() || !point.y.is_finite())
    {
        return None;
    }

    let (min_x, max_x) = points
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |range, p| {
            (range.0.min(p.x), range.1.max(p.x))
        });
    let (min_y, max_y) = points
        .iter()
        .fold((f32::INFINITY, f32::NEG_INFINITY), |range, p| {
            (range.0.min(p.y), range.1.max(p.y))
        });
    let scale = (max_x - min_x).max(max_y - min_y).max(MIN_GEOMETRY_SCALE);
    let distance_epsilon = scale * RELATIVE_DISTANCE_EPSILON;
    let distance_epsilon_sq = distance_epsilon * distance_epsilon;
    let area_epsilon = scale * scale * RELATIVE_AREA_EPSILON;

    let mut polygon: Vec<usize> = Vec::with_capacity(points.len());
    for (index, point) in points.iter().enumerate() {
        if polygon
            .last()
            .is_none_or(|&previous| (points[previous] - *point).length_sq() > distance_epsilon_sq)
        {
            polygon.push(index);
        }
    }
    while polygon.len() > 1
        && polygon
            .first()
            .zip(polygon.last())
            .is_some_and(|(&first, &last)| {
                (points[first] - points[last]).length_sq() <= distance_epsilon_sq
            })
    {
        polygon.pop();
    }

    // Remove forward collinear anchors: they do not change the filled contour but can prevent
    // an otherwise valid ear from being found when the point lies on a candidate diagonal.
    loop {
        if polygon.len() <= 3 {
            break;
        }
        let mut removed = false;
        for current_index in 0..polygon.len() {
            let previous = points[polygon[(current_index + polygon.len() - 1) % polygon.len()]];
            let current = points[polygon[current_index]];
            let next = points[polygon[(current_index + 1) % polygon.len()]];
            let incoming = current - previous;
            let outgoing = next - current;
            if cross_2d(incoming, outgoing).abs() <= area_epsilon
                && incoming.dot(outgoing) >= -distance_epsilon_sq
            {
                polygon.remove(current_index);
                removed = true;
                break;
            }
        }
        if !removed {
            break;
        }
    }

    if polygon.len() < 3 {
        return None;
    }

    let twice_area: f32 = (0..polygon.len())
        .map(|index| {
            let a = points[polygon[index]];
            let b = points[polygon[(index + 1) % polygon.len()]];
            a.x * b.y - b.x * a.y
        })
        .sum();
    if twice_area.abs() <= area_epsilon {
        return None;
    }
    let orientation = twice_area.signum();

    // A self-intersecting contour has no single simple-polygon interior. Leave it unfilled rather
    // than silently painting a convex hull or an arbitrary subset of the bow-tie.
    for first in 0..polygon.len() {
        let first_next = (first + 1) % polygon.len();
        for second in first + 1..polygon.len() {
            let second_next = (second + 1) % polygon.len();
            if first_next == second || second_next == first {
                continue;
            }
            if segments_intersect(
                points[polygon[first]],
                points[polygon[first_next]],
                points[polygon[second]],
                points[polygon[second_next]],
                area_epsilon,
                distance_epsilon,
            ) {
                return None;
            }
        }
    }

    let mut remaining = polygon;
    let mut triangles = Vec::with_capacity(remaining.len() - 2);
    let max_attempts = remaining.len().saturating_mul(remaining.len());
    let mut attempts = 0;
    while remaining.len() > 3 {
        let mut ear = None;
        for current_index in 0..remaining.len() {
            let previous_index = (current_index + remaining.len() - 1) % remaining.len();
            let next_index = (current_index + 1) % remaining.len();
            let a = points[remaining[previous_index]];
            let b = points[remaining[current_index]];
            let c = points[remaining[next_index]];
            if cross_2d(b - a, c - b) * orientation <= area_epsilon {
                continue;
            }
            if remaining
                .iter()
                .enumerate()
                .any(|(candidate_index, &candidate)| {
                    candidate_index != previous_index
                        && candidate_index != current_index
                        && candidate_index != next_index
                        && point_in_triangle(points[candidate], a, b, c, orientation, area_epsilon)
                })
            {
                continue;
            }
            ear = Some((
                current_index,
                [
                    remaining[previous_index],
                    remaining[current_index],
                    remaining[next_index],
                ],
            ));
            break;
        }

        let (current_index, triangle) = ear?;
        triangles.push(triangle);
        remaining.remove(current_index);
        attempts += 1;
        if attempts > max_attempts {
            return None;
        }
    }
    triangles.push([remaining[0], remaining[1], remaining[2]]);
    Some(triangles)
}

/// Signed double area of a 2D ring (`> 0` for CCW in math coords).
fn signed_twice_area(ring: &[Vec2]) -> f32 {
    (0..ring.len())
        .map(|i| {
            let a = ring[i];
            let b = ring[(i + 1) % ring.len()];
            a.x * b.y - b.x * a.y
        })
        .sum()
}

/// Remove consecutive duplicate vertices (including wrap-around).
fn clean_ring(ring: &[Vec2]) -> Vec<Vec2> {
    let mut out: Vec<Vec2> = Vec::with_capacity(ring.len());
    for &p in ring {
        if out.last().is_none_or(|prev| (*prev - p).length_sq() > 1e-8) {
            out.push(p);
        }
    }
    while out.len() > 2
        && out
            .first()
            .zip(out.last())
            .is_some_and(|(a, b)| (*a - *b).length_sq() <= 1e-8)
    {
        out.pop();
    }
    out
}

/// Triangulate a closed polygon that may contain one or more interior holes.
///
/// Uses Eberly's mutually-visible bridge elimination (sorting holes by rightmost
/// vertex X descending so each `+X` ray hits only the current outer contour) and
/// ear-clips the merged contour. Returns `(merged_vertices, triangle_indices)`.
pub(crate) fn triangulate_polygon_with_holes(
    exterior: &[Vec2],
    holes: &[Vec<Vec2>],
) -> Option<(Vec<Vec2>, Vec<[usize; 3]>)> {
    if holes.is_empty() {
        let tris = triangulate_simple_polygon(exterior)?;
        return Some((exterior.to_vec(), tris));
    }

    let mut outer = clean_ring(exterior);
    if outer.len() < 3 {
        return None;
    }
    if signed_twice_area(&outer) < 0.0 {
        outer.reverse();
    }

    let mut clean_holes: Vec<(f32, usize, Vec<Vec2>)> = Vec::with_capacity(holes.len());
    for hole in holes {
        let mut h = clean_ring(hole);
        if h.len() < 3 || signed_twice_area(&h).abs() <= 1e-6 {
            continue;
        }
        // Holes must wind opposite to the CCW outer ring.
        if signed_twice_area(&h) > 0.0 {
            h.reverse();
        }
        let mut max_i = 0usize;
        for (i, p) in h.iter().enumerate().skip(1) {
            if p.x > h[max_i].x || (p.x == h[max_i].x && p.y > h[max_i].y) {
                max_i = i;
            }
        }
        clean_holes.push((h[max_i].x, max_i, h));
    }
    if clean_holes.is_empty() {
        let tris = triangulate_simple_polygon(&outer)?;
        return Some((outer, tris));
    }

    // Process rightmost holes first so the +X ray from each hole's rightmost vertex
    // cannot intersect any remaining unprocessed hole.
    clean_holes.sort_by(|a, b| b.0.total_cmp(&a.0));

    for (_, max_i, hole) in clean_holes {
        let m = hole[max_i];
        let n = outer.len();
        let mut best_x = f32::INFINITY;
        let mut best_edge: Option<(usize, usize)> = None;
        for i in 0..n {
            let j = (i + 1) % n;
            let a = outer[i];
            let b = outer[j];
            // Only edges that cross or touch y = m.y with upward/downward span.
            let min_y = a.y.min(b.y);
            let max_y = a.y.max(b.y);
            if m.y < min_y - 1e-6 || m.y > max_y + 1e-6 {
                continue;
            }
            if (b.y - a.y).abs() <= 1e-6 {
                // Horizontal edge at y == m.y: check endpoints to the right of m.
                for &x_cand in &[a.x, b.x] {
                    if x_cand >= m.x - 1e-6 && x_cand < best_x {
                        best_x = x_cand;
                        best_edge = Some((i, j));
                    }
                }
                continue;
            }
            // Avoid double-counting shared vertices: half-open [min_y, max_y).
            let t = (m.y - a.y) / (b.y - a.y);
            if !(-1e-6..=1.0 + 1e-6).contains(&t) {
                continue;
            }
            let ix = a.x + t * (b.x - a.x);
            if ix >= m.x - 1e-6 && ix < best_x {
                best_x = ix;
                best_edge = Some((i, j));
            }
        }
        let (ei, ej) = best_edge?;
        let inter = Vec2::new(best_x, m.y);
        let mut bridge_idx = if (outer[ei] - inter).length_sq() <= 1e-6 {
            ei
        } else if (outer[ej] - inter).length_sq() <= 1e-6 {
            ej
        } else if outer[ei].x >= outer[ej].x {
            ei
        } else {
            ej
        };

        // If any reflex vertex of `outer` lies inside triangle (m, inter, outer[bridge_idx]),
        // pick the one minimizing the angle to the +X ray (breaking ties by distance to m).
        let p_cand = outer[bridge_idx];
        let tri_area = cross_2d(inter - m, p_cand - m);
        if tri_area.abs() > 1e-6 {
            let tri_orient = tri_area.signum();
            let mut best_angle = f32::INFINITY;
            let mut best_dist_sq = f32::INFINITY;
            for k in 0..n {
                if k == bridge_idx {
                    continue;
                }
                let prev = outer[(k + n - 1) % n];
                let curr = outer[k];
                let next = outer[(k + 1) % n];
                // Reflex vertex of CCW outer ring has cross(curr - prev, next - curr) < 0.
                if cross_2d(curr - prev, next - curr) >= 1e-6 {
                    continue;
                }
                if (curr - m).length_sq() <= 1e-8
                    || (curr - inter).length_sq() <= 1e-8
                    || (curr - p_cand).length_sq() <= 1e-8
                {
                    continue;
                }
                if point_in_triangle(curr, m, inter, p_cand, tri_orient, 1e-6) {
                    let d = curr - m;
                    let dist_sq = d.length_sq();
                    let angle = d.y.abs().atan2(d.x.max(1e-6));
                    if angle < best_angle - 1e-6
                        || ((angle - best_angle).abs() <= 1e-6 && dist_sq < best_dist_sq)
                    {
                        best_angle = angle;
                        best_dist_sq = dist_sq;
                        bridge_idx = k;
                    }
                }
            }
        }

        // Splice hole into `outer` at `bridge_idx`:
        // outer[0..=bridge_idx], hole[max_i..], hole[..max_i], hole[max_i], outer[bridge_idx..]
        let mut merged = Vec::with_capacity(outer.len() + hole.len() + 2);
        merged.extend_from_slice(&outer[..=bridge_idx]);
        for offset in 0..hole.len() {
            merged.push(hole[(max_i + offset) % hole.len()]);
        }
        merged.push(hole[max_i]);
        merged.extend_from_slice(&outer[bridge_idx..]);
        outer = merged;
    }

    // Ear-clip the merged (hole-bridged) CCW ring. Coincident bridge vertices are allowed,
    // so skip point-in-triangle tests against vertices sharing coordinates with (a, b, c).
    let scale = outer
        .iter()
        .fold(1.0_f32, |acc, p| acc.max(p.x.abs()).max(p.y.abs()));
    let area_eps = 1e-5 * scale * scale;
    let mut remaining: Vec<usize> = (0..outer.len()).collect();
    let mut triangles = Vec::with_capacity(remaining.len().saturating_sub(2));
    let max_attempts = remaining.len().saturating_mul(remaining.len()).max(16);
    let mut attempts = 0usize;
    while remaining.len() > 3 {
        let mut ear = None;
        let len = remaining.len();
        for cur in 0..len {
            let prev = (cur + len - 1) % len;
            let next = (cur + 1) % len;
            let a = outer[remaining[prev]];
            let b = outer[remaining[cur]];
            let c = outer[remaining[next]];
            if cross_2d(b - a, c - b) <= area_eps {
                continue;
            }
            let blocked = remaining.iter().enumerate().any(|(ci, &v_idx)| {
                if ci == prev || ci == cur || ci == next {
                    return false;
                }
                let p = outer[v_idx];
                if (p - a).length_sq() <= 1e-8
                    || (p - b).length_sq() <= 1e-8
                    || (p - c).length_sq() <= 1e-8
                {
                    return false;
                }
                point_in_triangle(p, a, b, c, 1.0, area_eps)
            });
            if !blocked {
                ear = Some((cur, [remaining[prev], remaining[cur], remaining[next]]));
                break;
            }
        }
        if let Some((cur, tri)) = ear {
            triangles.push(tri);
            remaining.remove(cur);
        } else {
            // Degenerate collinear bridge vertex fallback: drop a zero-area vertex if present.
            let mut dropped = false;
            for cur in 0..len {
                let prev = (cur + len - 1) % len;
                let next = (cur + 1) % len;
                let a = outer[remaining[prev]];
                let b = outer[remaining[cur]];
                let c = outer[remaining[next]];
                if cross_2d(b - a, c - b).abs() <= area_eps {
                    remaining.remove(cur);
                    dropped = true;
                    break;
                }
            }
            if !dropped {
                return None;
            }
        }
        attempts += 1;
        if attempts > max_attempts {
            return None;
        }
    }
    if remaining.len() == 3 {
        let a = outer[remaining[0]];
        let b = outer[remaining[1]];
        let c = outer[remaining[2]];
        if cross_2d(b - a, c - b).abs() > area_eps {
            triangles.push([remaining[0], remaining[1], remaining[2]]);
        }
    }
    if triangles.is_empty() {
        return None;
    }
    Some((outer, triangles))
}

/// Join style used when offsetting a polygon.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum OffsetJoin {
    /// Miter join with a limit relative to the offset distance.
    Miter(f32),
    Round,
}

/// Grid step actually drawn: the configured step is doubled until a cell is at
/// least 10 screen pixels, so snapping must use the same value to line up.
pub(crate) fn effective_grid_step(step: f32, zoom: f32) -> f32 {
    let zoom = zoom.max(0.01);
    let mut screen = step.max(4.0) * zoom;
    while screen < 10.0 {
        screen *= 2.0;
    }
    screen / zoom
}

/// Rounds every interior corner of a polyline with a tangent circular arc,
/// approximated by `segments` chords. Endpoints are preserved; collinear or
/// too-short corners pass through unchanged.
pub(crate) fn fillet_polyline(points: &[Vec2], radius: f32, segments: usize) -> Vec<Vec2> {
    if points.len() < 3 || radius <= 0.0 || segments == 0 {
        return points.to_vec();
    }
    let mut out = Vec::with_capacity(points.len() * (segments + 1));
    out.push(points[0]);
    for i in 1..points.len() - 1 {
        let prev = points[i - 1];
        let cur = points[i];
        let next = points[i + 1];
        let to_prev = prev - cur;
        let to_next = next - cur;
        let len_prev = to_prev.length();
        let len_next = to_next.length();
        if len_prev < 1e-4 || len_next < 1e-4 {
            out.push(cur);
            continue;
        }
        let a = to_prev / len_prev;
        let b = to_next / len_next;
        let theta = a.dot(b).clamp(-1.0, 1.0).acos();
        if theta < 1e-3 || (std::f32::consts::PI - theta).abs() < 1e-3 {
            out.push(cur);
            continue;
        }
        let trim = (radius / (theta / 2.0).tan())
            .min(len_prev / 2.0)
            .min(len_next / 2.0);
        if trim <= 0.05 {
            out.push(cur);
            continue;
        }
        let start = cur + a * trim;
        let end = cur + b * trim;
        let bisector = (a + b).normalized();
        let center = cur + bisector * (trim / (theta / 2.0).sin());
        let v0 = start - center;
        let mut delta = end.angle() - v0.angle();
        while delta > std::f32::consts::PI {
            delta -= std::f32::consts::TAU;
        }
        while delta < -std::f32::consts::PI {
            delta += std::f32::consts::TAU;
        }
        let v0_angle = v0.angle();
        for k in 0..=segments {
            let angle = v0_angle + delta * (k as f32 / segments as f32);
            out.push(center + Vec2::angled(angle) * v0.length());
        }
    }
    out.push(points[points.len() - 1]);
    out
}

/// Offsets a closed polygon by `delta` with miter joins (test convenience; the
/// app uses [`offset_polygon_join`] with an explicit join style).
#[cfg(test)]
pub(crate) fn offset_polygon(points: &[Vec2], delta: f32) -> Vec<Vec2> {
    offset_polygon_join(points, delta, OffsetJoin::Miter(4.0))
}

/// Intersection parameters `(t, u)` of segments `a..b` and `c..d`, if they cross.
fn segment_intersection(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<(f32, f32)> {
    let r = b - a;
    let s = d - c;
    let denom = r.x * s.y - r.y * s.x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let diff = c - a;
    let t = (diff.x * s.y - diff.y * s.x) / denom;
    let u = (diff.x * r.y - diff.y * r.x) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some((t, u))
    } else {
        None
    }
}

/// Chains segments that share endpoints into the longest closed loop.
fn longest_loop(mut segments: Vec<(Vec2, Vec2)>) -> Vec<Vec2> {
    const EPSILON: f32 = 0.75;
    let area = |points: &[Vec2]| -> f32 {
        let mut sum = 0.0;
        for index in 0..points.len() {
            let a = points[index];
            let b = points[(index + 1) % points.len()];
            sum += a.x * b.y - b.x * a.y;
        }
        (sum * 0.5).abs()
    };
    let mut best: Vec<Vec2> = Vec::new();
    let mut best_area = 0.0_f32;
    while let Some((start, end)) = segments.pop() {
        let mut chain = vec![start, end];
        let mut tail = end;
        loop {
            let mut found = None;
            for index in (0..segments.len()).rev() {
                let (a, b) = segments[index];
                if (a - tail).length() <= EPSILON {
                    found = Some((index, b));
                    break;
                }
                if (b - tail).length() <= EPSILON {
                    found = Some((index, a));
                    break;
                }
            }
            let Some((index, next)) = found else {
                break;
            };
            segments.remove(index);
            chain.push(next);
            tail = next;
            if (tail - chain[0]).length() <= EPSILON {
                break;
            }
        }
        if (tail - chain[0]).length() <= EPSILON {
            chain.pop();
            let candidate_area = area(&chain);
            if chain.len() >= 3 && candidate_area > best_area {
                best_area = candidate_area;
                best = chain;
            }
        }
    }
    best
}

/// Drops the parts of an offset that fell on the wrong side of the source
/// contour - outside it for an inset, inside it for an outset. Offset segments
/// are split at their self-intersections and at the source boundary, filtered,
/// then re-chained into the longest closed loop.
pub(crate) fn clip_offset_to_source(
    source: &[Vec2],
    offset: &[Vec2],
    keep_inside: bool,
) -> Vec<Vec2> {
    if offset.len() < 3 || source.len() < 3 {
        return Vec::new();
    }
    let count = offset.len();
    let source_count = source.len();
    let mut segments: Vec<(Vec2, Vec2)> = Vec::new();
    for index in 0..count {
        let a = offset[index];
        let b = offset[(index + 1) % count];
        if (b - a).length() <= f32::EPSILON {
            continue;
        }
        let mut cuts: Vec<f32> = vec![0.0, 1.0];
        for other in 0..count {
            if other == index || (other + 1) % count == index || other == (index + 1) % count {
                continue;
            }
            if let Some((t, _)) =
                segment_intersection(a, b, offset[other], offset[(other + 1) % count])
            {
                cuts.push(t);
            }
        }
        for other in 0..source_count {
            if let Some((t, _)) =
                segment_intersection(a, b, source[other], source[(other + 1) % source_count])
            {
                cuts.push(t);
            }
        }
        cuts.retain(|t| (0.0..=1.0).contains(t));
        cuts.sort_by(f32::total_cmp);
        cuts.dedup_by(|x, y| (*x - *y).abs() < 1e-4);
        for pair in cuts.windows(2) {
            let mid = (pair[0] + pair[1]) * 0.5;
            let point = a + (b - a) * mid;
            let inside = point_in_polygon(source, point);
            let keep = if keep_inside { inside } else { !inside };
            if keep {
                segments.push((a + (b - a) * pair[0], a + (b - a) * pair[1]));
            }
        }
    }
    longest_loop(segments)
}

/// Offsets an open polyline into a closed ribbon: one side offset by `delta`,
/// the other by `-delta`, joined at the endpoints.
pub(crate) fn offset_open_polyline(points: &[Vec2], delta: f32) -> Vec<Vec2> {
    if points.len() < 2 || delta.abs() < f32::EPSILON {
        return points.to_vec();
    }
    let mut out = offset_side(points, delta);
    let mut other = offset_side(points, -delta);
    other.reverse();
    out.extend(other);
    out
}

/// Offsets one side of an open polyline, mitering interior joints.
fn offset_side(points: &[Vec2], delta: f32) -> Vec<Vec2> {
    let count = points.len();
    let mut out = Vec::with_capacity(count);
    for index in 0..count {
        let curr = points[index];
        let prev = if index > 0 {
            Some(points[index - 1])
        } else {
            None
        };
        let next = if index + 1 < count {
            Some(points[index + 1])
        } else {
            None
        };
        let unit = |from: Vec2, to: Vec2| {
            let delta = to - from;
            delta / delta.length().max(f32::EPSILON)
        };
        let (in_dir, out_dir) = match (prev, next) {
            (Some(prev), Some(next)) => (unit(prev, curr), unit(curr, next)),
            (None, Some(next)) => {
                let dir = unit(curr, next);
                (dir, dir)
            }
            (Some(prev), None) => {
                let dir = unit(prev, curr);
                (dir, dir)
            }
            (None, None) => (Vec2::ZERO, Vec2::ZERO),
        };
        if in_dir == Vec2::ZERO && out_dir == Vec2::ZERO {
            out.push(curr);
            continue;
        }
        let in_normal = Vec2::new(in_dir.y, -in_dir.x);
        let out_normal = Vec2::new(out_dir.y, -out_dir.x);
        let p_in = curr + in_normal * delta;
        let p_out = curr + out_normal * delta;
        let denom = in_dir.x * out_dir.y - in_dir.y * out_dir.x;
        if denom.abs() < 1e-6 {
            out.push(p_out);
        } else {
            let diff = p_out - p_in;
            let t = (diff.x * out_dir.y - diff.y * out_dir.x) / denom;
            out.push(p_in + in_dir * t);
        }
    }
    out
}

pub(crate) fn offset_polygon_join(points: &[Vec2], delta: f32, join: OffsetJoin) -> Vec<Vec2> {
    let count = points.len();
    if count < 3 || delta.abs() < f32::EPSILON {
        return points.to_vec();
    }
    let mut area = 0.0;
    for index in 0..count {
        let a = points[index];
        let b = points[(index + 1) % count];
        area += a.x * b.y - b.x * a.y;
    }
    let orientation = if area >= 0.0 { 1.0 } else { -1.0 };
    let mut out = Vec::with_capacity(count * 2);
    for index in 0..count {
        let prev = points[(index + count - 1) % count];
        let curr = points[index];
        let next = points[(index + 1) % count];
        let in_delta = curr - prev;
        let out_delta = next - curr;
        let in_len = in_delta.length();
        let out_len = out_delta.length();
        if in_len <= f32::EPSILON || out_len <= f32::EPSILON {
            out.push(curr);
            continue;
        }
        let in_dir = in_delta / in_len;
        let out_dir = out_delta / out_len;
        // Screen space is Y-down: the right-hand normal points outward for
        // clockwise contours, so flip it for counter-clockwise ones.
        let in_normal = Vec2::new(in_dir.y, -in_dir.x) * orientation;
        let out_normal = Vec2::new(out_dir.y, -out_dir.x) * orientation;
        let p_in = curr + in_normal * delta;
        let p_out = curr + out_normal * delta;
        let cross = in_dir.x * out_dir.y - in_dir.y * out_dir.x;
        let denom = cross;
        let miter = if denom.abs() < 1e-6 {
            p_out
        } else {
            let diff = p_out - curr;
            let t = (diff.x * out_dir.y - diff.y * out_dir.x) / denom;
            curr + in_normal * delta + in_dir * t
        };
        // The join belongs on the convex side of the offset, which flips with
        // the offset direction: outset rounds convex corners, inset rounds
        // concave ones.
        let wants_join = cross * orientation * delta.signum() > 0.0;
        if !wants_join {
            out.push(miter);
            continue;
        }
        match join {
            OffsetJoin::Miter(limit) => {
                if (miter - curr).length() <= limit * delta.abs() {
                    out.push(miter);
                } else {
                    out.push(p_in);
                    out.push(p_out);
                }
            }
            OffsetJoin::Round => {
                let a0 = (p_in - curr).y.atan2((p_in - curr).x);
                let a1 = (p_out - curr).y.atan2((p_out - curr).x);
                let mut sweep = a1 - a0;
                while sweep > std::f32::consts::PI {
                    sweep -= std::f32::consts::TAU;
                }
                while sweep < -std::f32::consts::PI {
                    sweep += std::f32::consts::TAU;
                }
                let steps = ((sweep.abs() / 0.15).ceil() as usize).max(1);
                let radius = delta.abs();
                for step in 0..=steps {
                    let angle = a0 + sweep * step as f32 / steps as f32;
                    out.push(curr + Vec2::new(angle.cos(), angle.sin()) * radius);
                }
            }
        }
    }
    out
}

pub(crate) fn point_in_polygon(points: &[Vec2], point: Vec2) -> bool {
    if points.len() < 3 {
        return false;
    }
    let bounds_scale = points
        .iter()
        .map(|vertex| (vertex.x - point.x).abs().max((vertex.y - point.y).abs()))
        .fold(MIN_GEOMETRY_SCALE, f32::max);
    let epsilon = bounds_scale * RELATIVE_DISTANCE_EPSILON;
    let mut inside = false;
    for index in 0..points.len() {
        let a = points[index];
        let b = points[(index + 1) % points.len()];
        if point_on_segment(point, a, b, epsilon * bounds_scale, epsilon) {
            return true;
        }
        if (a.y > point.y) != (b.y > point.y) {
            let intersection_x = (b.x - a.x) * (point.y - a.y) / (b.y - a.y) + a.x;
            if point.x < intersection_x {
                inside = !inside;
            }
        }
    }
    inside
}

fn cross_2d(a: Vec2, b: Vec2) -> f32 {
    a.x * b.y - a.y * b.x
}

fn point_in_triangle(
    point: Vec2,
    a: Vec2,
    b: Vec2,
    c: Vec2,
    orientation: f32,
    epsilon: f32,
) -> bool {
    cross_2d(b - a, point - a) * orientation >= -epsilon
        && cross_2d(c - b, point - b) * orientation >= -epsilon
        && cross_2d(a - c, point - c) * orientation >= -epsilon
}

fn point_on_segment(
    point: Vec2,
    a: Vec2,
    b: Vec2,
    area_epsilon: f32,
    distance_epsilon: f32,
) -> bool {
    cross_2d(b - a, point - a).abs() <= area_epsilon
        && (point - a).dot(point - b) <= distance_epsilon * distance_epsilon
}

fn segments_intersect(
    a: Vec2,
    b: Vec2,
    c: Vec2,
    d: Vec2,
    area_epsilon: f32,
    distance_epsilon: f32,
) -> bool {
    let ab_c = cross_2d(b - a, c - a);
    let ab_d = cross_2d(b - a, d - a);
    let cd_a = cross_2d(d - c, a - c);
    let cd_b = cross_2d(d - c, b - c);
    if ((ab_c > area_epsilon && ab_d < -area_epsilon)
        || (ab_c < -area_epsilon && ab_d > area_epsilon))
        && ((cd_a > area_epsilon && cd_b < -area_epsilon)
            || (cd_a < -area_epsilon && cd_b > area_epsilon))
    {
        return true;
    }
    point_on_segment(c, a, b, area_epsilon, distance_epsilon)
        || point_on_segment(d, a, b, area_epsilon, distance_epsilon)
        || point_on_segment(a, c, d, area_epsilon, distance_epsilon)
        || point_on_segment(b, c, d, area_epsilon, distance_epsilon)
}

#[cfg(test)]
mod tests {
    use super::{
        PathTriangulationCache, fillet_polyline, flatten_path, point_in_polygon, snap_angle_45,
        triangulate_simple_polygon,
    };
    use crate::doc::PathHandles;
    use eframe::egui::Vec2;
    use std::sync::Arc;

    #[test]
    fn snap_angle_45_constrains_to_cardinal_and_diagonal_rays() {
        let a = Vec2::new(10.0, 20.0);
        let horiz = snap_angle_45(a, Vec2::new(110.0, 28.0));
        assert!((horiz.y - 20.0).abs() < 0.01 && (horiz.x - 110.32).abs() < 0.1);
        let vert = snap_angle_45(a, Vec2::new(18.0, 120.0));
        assert!((vert.x - 10.0).abs() < 0.01 && (vert.y - 120.32).abs() < 0.1);
        let diag = snap_angle_45(a, Vec2::new(80.0, 82.0));
        assert!(((diag.x - a.x) - (diag.y - a.y)).abs() < 0.01);
    }

    #[test]
    fn fillet_replaces_a_corner_with_a_tangent_arc() {
        let pts = [
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 0.0),
            Vec2::new(10.0, 10.0),
        ];
        let out = fillet_polyline(&pts, 2.0, 4);
        assert_eq!(out.first(), Some(&pts[0]));
        assert_eq!(out.last(), Some(&pts[2]));
        assert_eq!(out.len(), 7, "endpoint + 5 arc samples + endpoint");
        // Every arc sample lies on the circle centered at (8, 2) with radius 2.
        for point in &out[1..6] {
            let distance = (*point - Vec2::new(8.0, 2.0)).length();
            assert!(
                (distance - 2.0).abs() < 0.01,
                "point {point:?} is {distance} from the arc center"
            );
        }
        // Collinear input passes through untouched.
        let line = [Vec2::ZERO, Vec2::new(5.0, 0.0), Vec2::new(10.0, 0.0)];
        assert_eq!(fillet_polyline(&line, 2.0, 4), line.to_vec());
    }

    #[test]
    fn flatten_path_preserves_curves_and_keeps_legacy_sharp_segments() {
        let anchors = [Vec2::ZERO, Vec2::new(100.0, 0.0)];
        let handles = [
            PathHandles {
                outgoing: Vec2::new(0.0, 100.0),
                ..PathHandles::default()
            },
            PathHandles {
                incoming: Vec2::new(0.0, 100.0),
                ..PathHandles::default()
            },
        ];
        let curved = flatten_path(&anchors, &handles, false, 0.5);
        assert_eq!(curved.first(), Some(&anchors[0]));
        assert_eq!(curved.last(), Some(&anchors[1]));
        assert!(curved.len() > 8, "curve must be flattened adaptively");
        assert!(curved.iter().any(|point| point.y > 65.0));

        let legacy = flatten_path(&anchors, &[], false, 0.5);
        assert_eq!(
            legacy, anchors,
            "missing serialized handles remain straight"
        );
    }

    fn l_shape() -> Vec<Vec2> {
        vec![
            Vec2::new(10.0, 10.0),
            Vec2::new(50.0, 10.0),
            Vec2::new(50.0, 20.0),
            Vec2::new(20.0, 20.0),
            Vec2::new(20.0, 50.0),
            Vec2::new(10.0, 50.0),
        ]
    }

    fn area(points: &[Vec2], triangle: [usize; 3]) -> f32 {
        let [a, b, c] = triangle.map(|index| points[index]);
        cross(b - a, c - a).abs() * 0.5
    }

    fn cross(a: Vec2, b: Vec2) -> f32 {
        a.x * b.y - a.y * b.x
    }

    #[test]
    fn triangulates_concave_contour_and_keeps_notch_outside() {
        let points = l_shape();
        let triangles = triangulate_simple_polygon(&points).expect("simple L contour");
        assert_eq!(triangles.len(), points.len() - 2);
        let covered_area: f32 = triangles
            .iter()
            .copied()
            .map(|triangle| area(&points, triangle))
            .sum();
        assert!((covered_area - 700.0).abs() < 0.001);
        assert!(point_in_polygon(&points, Vec2::new(15.0, 15.0)));
        assert!(!point_in_polygon(&points, Vec2::new(40.0, 40.0)));
    }

    #[test]
    fn triangulation_handles_reversed_winding_and_redundant_anchors() {
        let mut reversed = l_shape();
        reversed.reverse();
        assert_eq!(
            triangulate_simple_polygon(&reversed).map(|triangles| triangles.len()),
            Some(4)
        );

        let redundant = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(2.0, 0.0),
            Vec2::new(4.0, 0.0),
            Vec2::new(4.0, 4.0),
            Vec2::new(0.0, 4.0),
            Vec2::new(0.0, 0.0),
        ];
        assert_eq!(
            triangulate_simple_polygon(&redundant).map(|triangles| triangles.len()),
            Some(2)
        );
    }

    #[test]
    fn degenerate_and_self_intersecting_contours_are_not_filled() {
        let line = vec![Vec2::ZERO, Vec2::new(1.0, 1.0), Vec2::splat(2.0)];
        assert!(triangulate_simple_polygon(&line).is_none());

        let bow_tie = vec![
            Vec2::new(0.0, 0.0),
            Vec2::new(10.0, 10.0),
            Vec2::new(0.0, 10.0),
            Vec2::new(10.0, 0.0),
        ];
        assert!(triangulate_simple_polygon(&bow_tie).is_none());
    }

    #[test]
    fn path_triangulation_cache_reuses_geometry_and_invalidates_after_edit() {
        let cache = PathTriangulationCache::default();
        let mut points = l_shape();
        let original = cache.triangulate(&points).expect("simple L contour");
        let reused = cache.triangulate(&points).expect("cached L contour");
        assert!(Arc::ptr_eq(&original, &reused));

        points[1].x += 10.0;
        let edited = cache.triangulate(&points).expect("edited simple L contour");
        assert!(!Arc::ptr_eq(&original, &edited));
    }
}
