//! Glyph-level text rendering along a path.
//!
//! egui/epaint text shapes are axis aligned and cannot be rotated, so attached
//! text is drawn one glyph at a time: each glyph galley is tessellated into a
//! mesh, the mesh vertices are rotated around the glyph origin by the path
//! tangent, and the mesh is painted. The placement math is a pure function so it
//! can be unit tested without a UI.

use eframe::egui::{self, Color32, FontId, Painter, Pos2, Vec2};

/// Places `advances` sequentially along `polyline` (document/screen units),
/// returning each glyph's baseline position and tangent angle in radians.
/// Glyphs that would run past the end of the path are dropped.
pub fn glyph_placements(polyline: &[Vec2], advances: &[f32], offset: f32) -> Vec<(Vec2, f32)> {
    let mut placed = Vec::with_capacity(advances.len());
    let mut segments = Vec::new();
    let mut total = 0.0_f32;
    for pair in polyline.windows(2) {
        let delta = pair[1] - pair[0];
        let len = delta.length();
        if len > f32::EPSILON {
            segments.push((pair[0], delta / len, len));
            total += len;
        }
    }
    if segments.is_empty() {
        return placed;
    }
    let mut cursor = offset.clamp(0.0, total);
    for advance in advances {
        let mid = cursor + advance * 0.5;
        if mid > total {
            break;
        }
        let mut walked = 0.0_f32;
        for &(start, dir, len) in &segments {
            if mid <= walked + len {
                let pos = start + dir * (mid - walked);
                placed.push((pos, dir.y.atan2(dir.x)));
                break;
            }
            walked += len;
        }
        cursor += advance;
    }
    placed
}

/// Paints `text` glyph by glyph along `polyline` (document coordinates),
/// rotating each glyph to the path tangent.
#[allow(clippy::too_many_arguments)]
pub fn paint_text_on_path(
    ctx: &egui::Context,
    painter: &Painter,
    polyline: &[Vec2],
    origin: Vec2,
    zoom: f32,
    text: &str,
    font_id: FontId,
    color: Color32,
    offset: f32,
    orientation: u8,
) {
    let screen_polyline: Vec<Vec2> = polyline
        .iter()
        .map(|point| Vec2::new(origin.x + point.x * zoom, origin.y + point.y * zoom))
        .collect();
    let mut galleys = Vec::new();
    let mut advances = Vec::new();
    for ch in text.chars() {
        let galley = painter.layout_no_wrap(ch.to_string(), font_id.clone(), color);
        advances.push(galley.size().x);
        galleys.push(galley);
    }
    let pixels_per_point = ctx.pixels_per_point();
    let clip_rect = painter.clip_rect();
    for ((pos, angle), galley) in glyph_placements(&screen_polyline, &advances, offset)
        .into_iter()
        .zip(galleys)
    {
        let anchor = Pos2::new(pos.x, pos.y);
        let shape = egui::Shape::Text(egui::epaint::TextShape::new(anchor, galley, color));
        let clipped = vec![egui::epaint::ClippedShape {
            clip_rect,
            shape,
            transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
        }];
        for primitive in ctx.tessellate(clipped, pixels_per_point) {
            if let egui::epaint::Primitive::Mesh(mut mesh) = primitive.primitive {
                let (sin, cos) = angle.sin_cos();
                for vertex in &mut mesh.vertices {
                    let delta = vertex.pos - anchor;
                    // Decompose into tangent (along) / normal (across) space,
                    // then recompose per CS6 orientation mode: 0 rotate with
                    // the path, 1 keep glyphs vertical, 2 skew vertical
                    // (advance follows the path, glyphs stay upright),
                    // 3 skew horizontal (advance stays horizontal).
                    let along = delta.x * cos + delta.y * sin;
                    let across = -delta.x * sin + delta.y * cos;
                    vertex.pos = anchor
                        + match orientation {
                            1 => delta,
                            2 => Vec2::new(along * cos, across),
                            3 => Vec2::new(along, across * cos),
                            _ => Vec2::new(
                                delta.x * cos - delta.y * sin,
                                delta.x * sin + delta.y * cos,
                            ),
                        };
                }
                painter.add(egui::Shape::mesh(mesh));
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn placements_walk_a_straight_line_with_zero_angle() {
        let path = [Vec2::new(0.0, 0.0), Vec2::new(100.0, 0.0)];
        let placed = glyph_placements(&path, &[10.0, 10.0, 10.0], 0.0);
        assert_eq!(placed.len(), 3);
        assert!((placed[0].0.x - 5.0).abs() < 0.01);
        assert!((placed[2].0.x - 25.0).abs() < 0.01);
        for (_, angle) in &placed {
            assert!(angle.abs() < 0.01, "straight line must have a zero tangent");
        }
    }

    #[test]
    fn placements_follow_a_corner_tangent() {
        // Downward vertical segment in screen space (Y grows down).
        let path = [Vec2::new(0.0, 0.0), Vec2::new(0.0, 100.0)];
        let placed = glyph_placements(&path, &[10.0], 0.0);
        assert_eq!(placed.len(), 1);
        assert!((placed[0].1 - std::f32::consts::FRAC_PI_2).abs() < 0.01);
    }

    #[test]
    fn placements_clamp_offset_and_drop_glyphs_past_the_end() {
        let path = [Vec2::new(0.0, 0.0), Vec2::new(20.0, 0.0)];
        let placed = glyph_placements(&path, &[10.0, 10.0, 10.0], 15.0);
        assert_eq!(
            placed.len(),
            1,
            "only the glyph starting before the end fits"
        );
        assert!(placed[0].0.x >= 15.0);
    }

    #[test]
    fn placements_of_an_empty_path_are_empty() {
        assert!(glyph_placements(&[], &[10.0], 0.0).is_empty());
        assert!(glyph_placements(&[Vec2::ZERO], &[10.0], 0.0).is_empty());
    }
}
