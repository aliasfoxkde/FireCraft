//! Object manipulation module: state, symbol, style, shape, slice, path operations.

mod path;
mod shape;
mod slice;
mod state;
mod style;
mod symbol;

use crate::app::FireCraft;
use crate::doc::Obj;

use super::*;
use crate::geometry_ops::*;

/// Binary dilation (`grow=true`) or erosion of a row-major mask by a
/// square radius, clamped at the edges.
pub fn dilate_mask(mask: &[bool], w: usize, h: usize, grow: bool, radius: usize) -> Vec<bool> {
    let mut out = vec![false; w * h];
    for y in 0..h as i32 {
        for x in 0..w as i32 {
            let mut acc = !grow;
            'outer: for dy in -(radius as i32)..=(radius as i32) {
                for dx in -(radius as i32)..=(radius as i32) {
                    let (nx, ny) = (x + dx, y + dy);
                    let inside = nx >= 0 && ny >= 0 && nx < w as i32 && ny < h as i32;
                    let v = inside && mask[ny as usize * w + nx as usize];
                    if grow && v {
                        acc = true;
                        break 'outer;
                    }
                    if !grow && !v {
                        acc = false;
                        break 'outer;
                    }
                }
            }
            out[y as usize * w + x as usize] = acc;
        }
    }
    out
}

/// Union bounds of a symbol definition's objects (its local origin/size).
pub fn symbol_union_bounds(objects: &[crate::doc::Obj]) -> Option<(egui::Vec2, egui::Vec2)> {
    let mut lo = egui::Vec2::splat(f32::INFINITY);
    let mut hi = egui::Vec2::splat(f32::NEG_INFINITY);
    let mut any = false;
    for obj in objects {
        if let Some((olo, ohi)) = obj.bounds() {
            lo = lo.min(olo);
            hi = hi.max(ohi);
            any = true;
        }
    }
    any.then_some((lo, hi))
}

pub fn text_orientation_label(orientation: u8) -> &'static str {
    match orientation {
        1 => "Vertical",
        2 => "Skew Vertical",
        3 => "Skew Horizontal",
        _ => "Rotate Around Path",
    }
}

fn apply_geo_boolean(
    a: &geo::MultiPolygon<f64>,
    b: &geo::MultiPolygon<f64>,
    op: &str,
) -> geo::MultiPolygon<f64> {
    use geo::BooleanOps;
    match op {
        "intersect" | "crop" => a.intersection(b),
        "join" => a.xor(b),
        "punch" => {
            let diff = a.difference(b);
            if multipolygon_to_regions(&diff).is_empty() {
                let rev = b.difference(a);
                if !multipolygon_to_regions(&rev).is_empty() {
                    return rev;
                }
            }
            diff
        }
        _ => a.union(b),
    }
}

/// Extract clean `(exterior, holes)` contours from a `geo::MultiPolygon<f64>`.
fn multipolygon_to_regions(mp: &geo::MultiPolygon<f64>) -> Vec<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
    let extract_ring = |ls: &geo::LineString<f64>| -> Option<Vec<Vec2>> {
        let mut pts: Vec<Vec2> =
            ls.0.iter()
                .map(|c| Vec2::new(c.x as f32, c.y as f32))
                .collect();
        if pts.len() > 1 && (pts[0] - *pts.last().unwrap_or(&pts[0])).length_sq() <= 1e-10 {
            pts.pop();
        }
        if pts.len() >= 3 && polygon_area(&pts).abs() >= 0.5 {
            Some(pts)
        } else {
            None
        }
    };
    let mut regions = Vec::new();
    for polygon in &mp.0 {
        let Some(ext) = extract_ring(polygon.exterior()) else {
            continue;
        };
        let holes: Vec<Vec<Vec2>> = polygon
            .interiors()
            .iter()
            .filter_map(extract_ring)
            .collect();
        regions.push((ext, holes));
    }
    regions
}

/// Perform a polygon boolean operation (union, intersect, punch, join) on two polygons.
/// Returns `None` if the result is not a single simple polygon (e.g., disjoint or holed).
#[allow(dead_code)] // Used by geometry tests; may be needed for path operations
pub fn polygon_boolean(a: &[Vec2], b: &[Vec2], op: &str) -> Option<Vec<Vec2>> {
    use geo::MultiPolygon;
    let pa = MultiPolygon::new(vec![build_oriented_polygon(a, &[])?]);
    let pb = MultiPolygon::new(vec![build_oriented_polygon(b, &[])?]);
    let result = apply_geo_boolean(&pa, &pb, op);
    let mut regions = multipolygon_to_regions(&result);
    if regions.len() == 1 && regions[0].1.is_empty() {
        Some(regions.remove(0).0)
    } else {
        None
    }
}

#[cfg(test)]
#[path = "../object_tests.rs"]
mod tests;
