//! Pure geometry helpers for path operations, curve math, and polygon simplification.
//!
//! These functions are stateless and operate on raw geometry data. They are used by
//! `app::object` for path manipulation, boolean operations, and shape conversion.

use egui::Vec2;
use crate::doc::{Shape, PathHandles, Obj};

pub fn segment_intersection(a1: Vec2, a2: Vec2, b1: Vec2, b2: Vec2) -> Option<Vec2> {
    let r = a2 - a1;
    let s = b2 - b1;
    let denom = r.x * s.y - r.y * s.x;
    if denom.abs() < 1e-6 {
        return None;
    }
    let diff = b1 - a1;
    let t = (diff.x * s.y - diff.y * s.x) / denom;
    let u = (diff.x * r.y - diff.y * r.x) / denom;
    if (0.0..=1.0).contains(&t) && (0.0..=1.0).contains(&u) {
        Some(a1 + r * t)
    } else {
        None
    }
}

pub fn eval_cubic(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let u = 1.0 - t;
    p0 * (u * u * u) + p1 * (3.0 * u * u * t) + p2 * (3.0 * u * t * t) + p3 * (t * t * t)
}

pub fn lerp_vec2(a: Vec2, b: Vec2, t: f32) -> Vec2 {
    a + (b - a) * t
}

pub type CubicSeg = (Vec2, Vec2, Vec2, Vec2);

pub fn split_cubic(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> (CubicSeg, CubicSeg) {
    let q0 = lerp_vec2(p0, p1, t);
    let q1 = lerp_vec2(p1, p2, t);
    let q2 = lerp_vec2(p2, p3, t);
    let r0 = lerp_vec2(q0, q1, t);
    let r1 = lerp_vec2(q1, q2, t);
    let s = lerp_vec2(r0, r1, t);
    ((p0, q0, r0, s), (s, r1, q2, p3))
}

pub fn shape_to_closed_cubic_path(kind: &Shape) -> Option<(Vec<Vec2>, Vec<PathHandles>)> {
    match kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            let cr = (*corner_radius)
                .min((hi.x - lo.x) * 0.5)
                .min((hi.y - lo.y) * 0.5);
            if cr > 0.5 {
                let k = 0.552_284_8 * cr;
                let pts = vec![
                    Vec2::new(lo.x + cr, lo.y),
                    Vec2::new(hi.x - cr, lo.y),
                    Vec2::new(hi.x, lo.y + cr),
                    Vec2::new(hi.x, hi.y - cr),
                    Vec2::new(hi.x - cr, hi.y),
                    Vec2::new(lo.x + cr, hi.y),
                    Vec2::new(lo.x, hi.y - cr),
                    Vec2::new(lo.x, lo.y + cr),
                ];
                let hdls = vec![
                    PathHandles {
                        incoming: Vec2::new(-k, 0.0),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(k, 0.0),
                    },
                    PathHandles {
                        incoming: Vec2::new(0.0, -k),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(0.0, k),
                    },
                    PathHandles {
                        incoming: Vec2::new(k, 0.0),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(-k, 0.0),
                    },
                    PathHandles {
                        incoming: Vec2::new(0.0, k),
                        outgoing: Vec2::ZERO,
                    },
                    PathHandles {
                        incoming: Vec2::ZERO,
                        outgoing: Vec2::new(0.0, -k),
                    },
                ];
                Some((pts, hdls))
            } else {
                Some((
                    vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                    vec![PathHandles::default(); 4],
                ))
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let rx = radius.x.abs();
            let ry = radius.y.abs();
            let kx = rx * 0.552_284_8;
            let ky = ry * 0.552_284_8;
            let pts = vec![
                *center + Vec2::new(0.0, -ry),
                *center + Vec2::new(rx, 0.0),
                *center + Vec2::new(0.0, ry),
                *center + Vec2::new(-rx, 0.0),
            ];
            let hdls = vec![
                PathHandles {
                    incoming: Vec2::new(-kx, 0.0),
                    outgoing: Vec2::new(kx, 0.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, -ky),
                    outgoing: Vec2::new(0.0, ky),
                },
                PathHandles {
                    incoming: Vec2::new(kx, 0.0),
                    outgoing: Vec2::new(-kx, 0.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, ky),
                    outgoing: Vec2::new(0.0, -ky),
                },
            ];
            Some((pts, hdls))
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
            let n = pts.len();
            Some((pts, vec![PathHandles::default(); n]))
        }
        Shape::Path {
            points,
            closed: true,
            handles,
        } => {
            let mut h = handles.clone();
            h.resize(points.len(), PathHandles::default());
            Some((points.clone(), h))
        }
        Shape::Gradient { min, max, .. } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            Some((
                vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                vec![PathHandles::default(); 4],
            ))
        }
        _ => None,
    }
}

/// Split a closed cubic Bézier contour against the half-plane defined by `(a, b)`, preserving
/// exact curve tangents along the kept arcs and closing with straight chords along the cut line.
pub fn clip_cubic_path_halfplane(
    points: &[Vec2],
    handles: &[PathHandles],
    a: Vec2,
    b: Vec2,
    keep_left: bool,
) -> (Vec<Vec2>, Vec<PathHandles>) {
    let n = points.len();
    if n < 3 {
        return (Vec::new(), Vec::new());
    }
    let dir = b - a;
    let len = dir.length().max(1.0);
    let side = |p: Vec2| -> f32 {
        let cross = (dir.x * (p.y - a.y) - dir.y * (p.x - a.x)) / len;
        if keep_left { cross } else { -cross }
    };

    // Subdivide any segment crossing the cut line into monotonic atomic cubic pieces.
    let mut pieces: Vec<(Vec2, Vec2, Vec2, Vec2)> = Vec::with_capacity(n + 4);
    for i in 0..n {
        let j = (i + 1) % n;
        let h0 = handles.get(i).copied().unwrap_or_default();
        let h1 = handles.get(j).copied().unwrap_or_default();
        let p0 = points[i];
        let p1 = p0 + h0.outgoing;
        let p3 = points[j];
        let p2 = p3 + h1.incoming;

        let mut roots = Vec::new();
        const SAMPLES: usize = 24;
        let mut t_prev = 0.0_f32;
        let mut d_prev = side(p0);
        for s in 1..=SAMPLES {
            let t_cur = s as f32 / SAMPLES as f32;
            let d_cur = side(eval_cubic(p0, p1, p2, p3, t_cur));
            if (d_prev > 1e-4 && d_cur < -1e-4) || (d_prev < -1e-4 && d_cur > 1e-4) {
                let mut lo = t_prev;
                let mut hi = t_cur;
                let mut d_lo = d_prev;
                for _ in 0..16 {
                    let mid = 0.5 * (lo + hi);
                    let d_mid = side(eval_cubic(p0, p1, p2, p3, mid));
                    if (d_lo > 0.0 && d_mid > 0.0) || (d_lo < 0.0 && d_mid < 0.0) {
                        lo = mid;
                        d_lo = d_mid;
                    } else {
                        hi = mid;
                    }
                }
                let t_root = 0.5 * (lo + hi);
                if t_root > 1e-3 && t_root < 1.0 - 1e-3 {
                    roots.push(t_root);
                }
            }
            t_prev = t_cur;
            d_prev = d_cur;
        }

        let mut cur = (p0, p1, p2, p3);
        let mut t_offset = 0.0_f32;
        for r in roots {
            let local_t = ((r - t_offset) / (1.0 - t_offset)).clamp(1e-4, 1.0 - 1e-4);
            let (first, rest) = split_cubic(cur.0, cur.1, cur.2, cur.3, local_t);
            pieces.push(first);
            cur = rest;
            t_offset = r;
        }
        pieces.push(cur);
    }

    // Keep pieces whose midpoint is on the kept side of the half-plane.
    let kept: Vec<(Vec2, Vec2, Vec2, Vec2)> = pieces
        .into_iter()
        .filter(|&(p0, p1, p2, p3)| side(eval_cubic(p0, p1, p2, p3, 0.5)) >= -1e-3)
        .collect();
    if kept.is_empty() {
        return (Vec::new(), Vec::new());
    }

    // Chain contiguous kept cubic pieces into a closed contour; gaps across the cut line become
    // straight chords (zero handles at those endpoints).
    let mut out_pts: Vec<Vec2> = Vec::with_capacity(kept.len() + 2);
    let mut out_hdls: Vec<PathHandles> = Vec::with_capacity(kept.len() + 2);
    for idx in 0..kept.len() {
        let (p0, p1, p2, p3) = kept[idx];
        let prev = kept[(idx + kept.len() - 1) % kept.len()];
        let prev_connected = (prev.3 - p0).length_sq() <= 0.25;

        if out_pts.is_empty() || !prev_connected {
            out_pts.push(p0);
            out_hdls.push(PathHandles {
                incoming: Vec2::ZERO,
                outgoing: p1 - p0,
            });
        } else if let Some(last_h) = out_hdls.last_mut() {
            last_h.outgoing = p1 - p0;
        }

        out_pts.push(p3);
        out_hdls.push(PathHandles {
            incoming: p2 - p3,
            outgoing: Vec2::ZERO,
        });
    }

    // Avoid duplicating the start point when the last segment closes cleanly back to out_pts[0].
    if out_pts.len() >= 2 && (out_pts[0] - out_pts[out_pts.len() - 1]).length_sq() <= 0.25 {
        let last_h = out_hdls.pop().unwrap_or_default();
        out_pts.pop();
        if let Some(first_h) = out_hdls.first_mut() {
            first_h.incoming = last_h.incoming;
        }
    }
    (out_pts, out_hdls)
}

pub fn clip_polygon_halfplane(poly: &[Vec2], a: Vec2, b: Vec2, keep_left: bool) -> Vec<Vec2> {
    if poly.len() < 3 {
        return Vec::new();
    }
    let side = |p: Vec2| -> f32 {
        let cross = (b.x - a.x) * (p.y - a.y) - (b.y - a.y) * (p.x - a.x);
        if keep_left { cross } else { -cross }
    };
    let mut out = Vec::with_capacity(poly.len() + 2);
    let Some(mut prev) = poly.last().copied() else {
        return Vec::new();
    };
    let mut prev_d = side(prev);
    for &cur in poly {
        let cur_d = side(cur);
        if cur_d >= -1e-4 {
            if prev_d < -1e-4 {
                let t = prev_d / (prev_d - cur_d);
                out.push(prev + (cur - prev) * t);
            }
            out.push(cur);
        } else if prev_d >= -1e-4 {
            let t = prev_d / (prev_d - cur_d);
            out.push(prev + (cur - prev) * t);
        }
        prev = cur;
        prev_d = cur_d;
    }
    out
}

/// Simplify a linear contour while keeping every retained anchor within the given
/// perpendicular-distance tolerance of the original polyline. Closed contours are split
/// at a farthest pair and simplified as two open chains so the seam remains stable.
pub fn simplify_polyline(points: &[Vec2], closed: bool, tolerance: f32) -> Vec<Vec2> {
    if points.len() <= if closed { 3 } else { 2 } {
        return points.to_vec();
    }
    if !closed {
        return simplify_open_polyline(points, tolerance);
    }

    let start = points[0];
    let split = points
        .iter()
        .enumerate()
        .skip(1)
        .max_by(|(_, a), (_, b)| {
            (**a - start)
                .length_sq()
                .total_cmp(&(**b - start).length_sq())
        })
        .map(|(index, _)| index)
        .unwrap_or(1);
    if split == 0 || split == points.len() - 1 {
        return points.to_vec();
    }

    let mut first = simplify_open_polyline(&points[..=split], tolerance);
    let mut second_chain = points[split..].to_vec();
    second_chain.push(start);
    let second = simplify_open_polyline(&second_chain, tolerance);
    first.extend(
        second
            .into_iter()
            .skip(1)
            .take_while(|point| *point != start),
    );
    if first.len() < 3 {
        points.to_vec()
    } else {
        first
    }
}

pub fn simplify_open_polyline(points: &[Vec2], tolerance: f32) -> Vec<Vec2> {
    if points.len() <= 2 {
        return points.to_vec();
    }
    let mut keep = vec![false; points.len()];
    keep[0] = true;
    keep[points.len() - 1] = true;
    let mut spans = vec![(0, points.len() - 1)];
    while let Some((first, last)) = spans.pop() {
        if last <= first + 1 {
            continue;
        }
        let a = points[first];
        let b = points[last];
        let direction = b - a;
        let length_sq = direction.length_sq();
        let mut farthest = (0usize, 0.0f32);
        for (index, point) in points.iter().enumerate().take(last).skip(first + 1) {
            let distance = if length_sq <= f32::EPSILON {
                (*point - a).length()
            } else {
                let t = ((*point - a).dot(direction) / length_sq).clamp(0.0, 1.0);
                (*point - (a + direction * t)).length()
            };
            if distance > farthest.1 {
                farthest = (index, distance);
            }
        }
        if farthest.1 > tolerance {
            keep[farthest.0] = true;
            spans.push((first, farthest.0));
            spans.push((farthest.0, last));
        }
    }
    points
        .iter()
        .zip(keep)
        .filter_map(|(point, keep)| keep.then_some(*point))
        .collect()
}

/// Compute the signed area of a polygon using the shoelace formula.
pub fn polygon_area(pts: &[Vec2]) -> f64 {
    let mut area = 0.0_f64;
    for i in 0..pts.len() {
        let a = pts[i];
        let b = pts[(i + 1) % pts.len()];
        area += (a.x as f64) * (b.y as f64) - (b.x as f64) * (a.y as f64);
    }
    area * 0.5
}

/// Build a consistently oriented `geo::Polygon` from an exterior ring and optional holes.
pub fn build_oriented_polygon(exterior: &[Vec2], holes: &[Vec<Vec2>]) -> Option<geo::Polygon<f64>> {
    use geo::{LineString, Orient, Polygon, orient::Direction};
    if exterior.len() < 3 || polygon_area(exterior).abs() < 0.5 {
        return None;
    }
    let to_ring = |pts: &[Vec2]| -> LineString<f64> {
        let mut coords: Vec<(f64, f64)> = pts.iter().map(|p| (p.x as f64, p.y as f64)).collect();
        if coords.first() != coords.last() {
            coords.push(coords[0]);
        }
        LineString::from(coords)
    };
    let interiors: Vec<LineString<f64>> = holes
        .iter()
        .filter(|h| h.len() >= 3 && polygon_area(h).abs() >= 0.5)
        .map(|h| to_ring(h))
        .collect();
    let poly = Polygon::new(to_ring(exterior), interiors);
    Some(poly.orient(Direction::Default))
}

