//! Boolean operations for vector objects.

use crate::geometry_ops::polygon_area;
use eframe::egui::Vec2;

pub fn apply_geo_boolean(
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

pub fn multipolygon_to_regions(mp: &geo::MultiPolygon<f64>) -> Vec<(Vec<Vec2>, Vec<Vec<Vec2>>)> {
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
