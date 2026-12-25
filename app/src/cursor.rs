//! Classic high-contrast Pointer and Subselection cursors.

#[cfg(not(target_arch = "wasm32"))]
use crate::app::Tool;
#[cfg(not(target_arch = "wasm32"))]
use eframe::egui::CustomCursorImage;
#[cfg(any(target_arch = "wasm32", test))]
use eframe::egui::{Color32, Painter, Pos2, Shape as EguiShape, Stroke, Vec2};
use std::sync::{Arc, OnceLock};

#[cfg(not(target_arch = "wasm32"))]
const SIZE: [u16; 2] = [16, 21];
const OUTLINE: [(f32, f32); 7] = [
    (0.5, 0.5),
    (0.5, 17.0),
    (4.0, 13.5),
    (7.0, 20.5),
    (10.0, 19.0),
    (7.0, 12.0),
    (14.0, 12.0),
];
const INNER: [(f32, f32); 7] = [
    (2.0, 3.0),
    (2.0, 13.5),
    (4.5, 11.0),
    (7.5, 18.5),
    (8.5, 18.0),
    (5.5, 10.0),
    (11.0, 10.0),
];
#[cfg(not(target_arch = "wasm32"))]
const ROTATE_ARROW: [(f32, f32); 3] = [(17.5, 2.5), (12.5, 4.0), (16.5, 8.0)];

#[cfg_attr(not(target_arch = "wasm32"), allow(dead_code))]
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum CursorOverlay {
    #[allow(dead_code)]
    Pointer,
    Subselect,
    Resize(usize),
    Rotate,
}

#[cfg(not(target_arch = "wasm32"))]
pub fn image(tool: Tool) -> Option<CustomCursorImage> {
    static POINTER: OnceLock<CustomCursorImage> = OnceLock::new();
    static SUBSELECT: OnceLock<CustomCursorImage> = OnceLock::new();
    let cursor = match tool {
        Tool::Select => POINTER.get_or_init(|| create(false)),
        Tool::Subselect => SUBSELECT.get_or_init(|| create(true)),
        _ => return None,
    };
    Some(cursor.clone())
}

#[cfg(not(target_arch = "wasm32"))]
pub fn rotation_image() -> CustomCursorImage {
    static ROTATION: OnceLock<CustomCursorImage> = OnceLock::new();
    ROTATION.get_or_init(create_rotation).clone()
}

#[cfg(any(target_arch = "wasm32", test))]
pub fn paint_overlay(painter: &Painter, position: Pos2, cursor: CursorOverlay) {
    match cursor {
        CursorOverlay::Pointer => paint_pointer(painter, position, false),
        CursorOverlay::Subselect => paint_pointer(painter, position, true),
        CursorOverlay::Resize(handle) => paint_resize(painter, position, handle),
        CursorOverlay::Rotate => paint_rotate(painter, position),
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn paint_pointer(painter: &Painter, position: Pos2, is_subselect: bool) {
    let context = painter.ctx();
    let layer = eframe::egui::LayerId::new(
        eframe::egui::Order::Tooltip,
        eframe::egui::Id::unique("firecraft_pointer_cursor"),
    );
    let mut mesh = (*cursor_mesh(is_subselect)).clone();
    mesh.translate(position.to_vec2());
    context
        .layer_painter(layer)
        .with_clip_rect(context.content_rect())
        .add(EguiShape::mesh(mesh));
}

#[cfg(any(target_arch = "wasm32", test))]
fn cursor_mesh(is_subselect: bool) -> Arc<egui::Mesh> {
    static POINTER: OnceLock<Arc<egui::Mesh>> = OnceLock::new();
    static SUBSELECT: OnceLock<Arc<egui::Mesh>> = OnceLock::new();
    let slot = if is_subselect { &SUBSELECT } else { &POINTER };
    slot.get_or_init(|| build_pointer_mesh(is_subselect))
        .clone()
}

#[cfg(any(target_arch = "wasm32", test))]
fn build_pointer_mesh(is_subselect: bool) -> Arc<egui::Mesh> {
    let (outline, fill) = if is_subselect {
        (
            Color32::from_rgb(20, 20, 22),
            Color32::from_rgb(250, 250, 250),
        )
    } else {
        (
            Color32::from_rgb(250, 250, 250),
            Color32::from_rgb(20, 20, 22),
        )
    };
    let mut mesh = egui::Mesh::default();
    append_polygon_mesh(&mut mesh, &OUTLINE, outline);
    append_polygon_mesh(&mut mesh, &INNER, fill);
    Arc::new(mesh)
}

#[cfg(any(target_arch = "wasm32", test))]
fn append_polygon_mesh(mesh: &mut egui::Mesh, polygon: &[(f32, f32)], color: Color32) {
    let points = polygon
        .iter()
        .map(|&(x, y)| Vec2::new(x, y))
        .collect::<Vec<_>>();
    if let Some(triangles) = crate::geometry::triangulate_simple_polygon(&points) {
        for [a, b, c] in triangles {
            let base = mesh.vertices.len() as u32;
            for index in [a, b, c] {
                mesh.colored_vertex(points[index].to_pos2(), color);
            }
            mesh.add_triangle(base, base + 1, base + 2);
        }
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn paint_resize(painter: &Painter, center: Pos2, handle: usize) {
    let direction = match handle {
        0 | 4 => Vec2::new(1.0, 1.0),
        2 | 6 => Vec2::new(1.0, -1.0),
        1 | 5 => Vec2::new(0.0, 1.0),
        3 | 7 => Vec2::new(1.0, 0.0),
        _ => return,
    }
    .normalized();
    let perpendicular = Vec2::new(-direction.y, direction.x);
    let start = center - direction * 8.0;
    let end = center + direction * 8.0;
    paint_contrast_line(painter, start, end);
    paint_arrow_head(painter, start, direction);
    paint_arrow_head(painter, end, -direction);
    for side in [-1.0, 1.0] {
        let offset = perpendicular * (side * 1.5);
        painter.line_segment(
            [
                center + offset - direction * 2.0,
                center + offset + direction * 2.0,
            ],
            Stroke::new(1.0, Color32::WHITE),
        );
    }
}

#[cfg(any(target_arch = "wasm32", test))]
fn paint_contrast_line(painter: &Painter, start: Pos2, end: Pos2) {
    painter.line_segment([start, end], Stroke::new(4.0, Color32::WHITE));
    painter.line_segment(
        [start, end],
        Stroke::new(1.8, Color32::from_rgb(20, 20, 22)),
    );
}

#[cfg(any(target_arch = "wasm32", test))]
fn paint_arrow_head(painter: &Painter, tip: Pos2, direction: Vec2) {
    let perpendicular = Vec2::new(-direction.y, direction.x);
    let base = tip + direction * 4.5;
    let points = vec![tip, base + perpendicular * 3.0, base - perpendicular * 3.0];
    painter.add(EguiShape::convex_polygon(
        points.clone(),
        Color32::from_rgb(20, 20, 22),
        Stroke::new(1.2, Color32::WHITE),
    ));
}

#[cfg(any(target_arch = "wasm32", test))]
fn paint_rotate(painter: &Painter, center: Pos2) {
    let radius = 7.0;
    let start_angle = 0.28;
    let end_angle = start_angle - std::f32::consts::TAU + 0.78;
    let arc: Vec<_> = (0..=20)
        .map(|step| {
            let angle = start_angle + (end_angle - start_angle) * step as f32 / 20.0;
            center + Vec2::new(angle.cos(), angle.sin()) * radius
        })
        .collect();
    painter.add(EguiShape::line(
        arc.clone(),
        Stroke::new(4.0, Color32::WHITE),
    ));
    painter.add(EguiShape::line(
        arc.clone(),
        Stroke::new(2.2, Color32::from_rgb(20, 20, 22)),
    ));
    painter.add(EguiShape::line(
        arc,
        Stroke::new(1.0, Color32::from_rgb(88, 176, 255)),
    ));

    // The arc runs toward decreasing angles, so its endpoint tangent is the
    // negative of the usual counterclockwise tangent.
    let tangent = Vec2::new(end_angle.sin(), -end_angle.cos()).normalized();
    let tip = center + Vec2::new(end_angle.cos(), end_angle.sin()) * radius;
    let base = tip - tangent * 4.0;
    let perpendicular = Vec2::new(-tangent.y, tangent.x);
    let arrow = vec![tip, base + perpendicular * 3.0, base - perpendicular * 3.0];
    painter.add(EguiShape::convex_polygon(
        arrow.clone(),
        Color32::from_rgb(20, 20, 22),
        Stroke::new(2.0, Color32::WHITE),
    ));
    painter.add(EguiShape::convex_polygon(
        arrow,
        Color32::TRANSPARENT,
        Stroke::new(1.0, Color32::from_rgb(88, 176, 255)),
    ));
}

#[cfg(not(target_arch = "wasm32"))]
fn create(is_subselect: bool) -> CustomCursorImage {
    let width = usize::from(SIZE[0]);
    let height = usize::from(SIZE[1]);
    let mut rgba = vec![0; width * height * 4];
    let (outline, fill) = if is_subselect {
        ([20, 20, 22, 255], [250, 250, 250, 255])
    } else {
        ([250, 250, 250, 255], [20, 20, 22, 255])
    };
    for y in 0..height {
        for x in 0..width {
            let point = (x as f32 + 0.5, y as f32 + 0.5);
            let color = if inside(point, &INNER) {
                Some(fill)
            } else if inside(point, &OUTLINE) || near_polygon_edge(point, &OUTLINE, 0.75) {
                Some(outline)
            } else {
                None
            };
            if let Some(color) = color {
                let offset = (y * width + x) * 4;
                rgba[offset..offset + 4].copy_from_slice(&color);
            }
        }
    }
    CustomCursorImage {
        rgba: Arc::from(rgba),
        size: SIZE,
        hotspot: [0, 0],
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn inside(point: (f32, f32), polygon: &[(f32, f32)]) -> bool {
    let mut contained = false;
    let mut previous = polygon.len() - 1;
    for current in 0..polygon.len() {
        let (x, y) = polygon[current];
        let (px, py) = polygon[previous];
        if (y > point.1) != (py > point.1) && point.0 < (px - x) * (point.1 - y) / (py - y) + x {
            contained = !contained;
        }
        previous = current;
    }
    contained
}

#[cfg(not(target_arch = "wasm32"))]
fn near_polygon_edge(point: (f32, f32), polygon: &[(f32, f32)], radius: f32) -> bool {
    let radius_sq = radius * radius;
    (0..polygon.len()).any(|index| {
        let start = polygon[index];
        let end = polygon[(index + 1) % polygon.len()];
        let edge = (end.0 - start.0, end.1 - start.1);
        let length_sq = edge.0 * edge.0 + edge.1 * edge.1;
        let relative = (point.0 - start.0, point.1 - start.1);
        let t = ((relative.0 * edge.0 + relative.1 * edge.1) / length_sq.max(f32::EPSILON))
            .clamp(0.0, 1.0);
        let delta = (
            point.0 - (start.0 + edge.0 * t),
            point.1 - (start.1 + edge.1 * t),
        );
        delta.0 * delta.0 + delta.1 * delta.1 <= radius_sq
    })
}

#[cfg(not(target_arch = "wasm32"))]
fn create_rotation() -> CustomCursorImage {
    let size = [20_u16, 20_u16];
    let mut rgba = vec![0; usize::from(size[0]) * usize::from(size[1]) * 4];
    let arrow_inner = [(16.0, 3.6), (13.8, 4.4), (15.8, 6.6)];
    for y in 0..usize::from(size[1]) {
        for x in 0..usize::from(size[0]) {
            let point = (x as f32 + 0.5, y as f32 + 0.5);
            let distance = ((point.0 - 10.0).powi(2) + (point.1 - 10.0).powi(2)).sqrt();
            let color = if inside(point, &ROTATE_ARROW) {
                Some([12, 12, 14, 255])
            } else if inside(point, &arrow_inner) || (distance - 7.0).abs() <= 0.8 {
                Some([88, 176, 255, 255])
            } else if (distance - 7.0).abs() <= 1.8 {
                Some([12, 12, 14, 255])
            } else {
                None
            };
            if let Some(color) = color {
                let offset = (y * usize::from(size[0]) + x) * 4;
                rgba[offset..offset + 4].copy_from_slice(&color);
            }
        }
    }
    CustomCursorImage {
        rgba: Arc::from(rgba),
        size,
        hotspot: [10, 10],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use eframe::egui::pos2;

    fn render_overlay(cursor: CursorOverlay) -> Vec<egui::epaint::ClippedShape> {
        let ctx = egui::Context::default();
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(100.0, 100.0),
                )),
                ..Default::default()
            },
            |ui| paint_overlay(ui.painter(), pos2(40.0, 40.0), cursor),
        );
        output.textures_delta.clear();
        output.shapes
    }

    #[test]
    fn pointer_and_subselection_cursors_have_distinct_high_contrast_fills() {
        let pointer = image(Tool::Select).expect("pointer cursor");
        let subselect = image(Tool::Subselect).expect("subselection cursor");
        assert_eq!(pointer.size, SIZE);
        assert_eq!(subselect.size, SIZE);
        assert_ne!(pointer.rgba, subselect.rgba);
        assert_eq!(pointer.hotspot, [0, 0]);
        assert_eq!(subselect.hotspot, [0, 0]);
        let rotation = rotation_image();
        assert_eq!(rotation.size, [20, 20]);
        assert_eq!(rotation.hotspot, [10, 10]);
    }

    #[test]
    fn cursor_overlays_render_distinct_selection_resize_and_rotation_shapes() {
        let pointer = render_overlay(CursorOverlay::Pointer);
        let subselect = render_overlay(CursorOverlay::Subselect);
        let resize = render_overlay(CursorOverlay::Resize(3));
        let rotate = render_overlay(CursorOverlay::Rotate);

        assert!(!pointer.is_empty());
        assert!(!subselect.is_empty());
        assert!(!resize.is_empty());
        assert!(!rotate.is_empty());
        assert_ne!(pointer, subselect);
        assert_ne!(resize, rotate);
    }

    #[test]
    fn wasm_cursor_tip_tracks_the_pointer_at_the_same_hotspot_as_native() {
        let pointer = image(Tool::Select).expect("native pointer cursor");
        let subselect = image(Tool::Subselect).expect("native Subselection cursor");
        assert_eq!(pointer.hotspot, [0, 0]);
        assert_eq!(subselect.hotspot, [0, 0]);
        assert!(pointer.rgba[3] > 0);
        assert!(subselect.rgba[3] > 0);

        let ctx = egui::Context::default();
        let position = pos2(137.25, 161.5);
        let canvas_clip = egui::Rect::from_min_max(pos2(64.0, 72.0), pos2(300.0, 260.0));
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(egui::Rect::from_min_size(
                    Pos2::ZERO,
                    Vec2::new(320.0, 280.0),
                )),
                ..Default::default()
            },
            |ui| {
                let clipped = ui.painter().with_clip_rect(canvas_clip);
                paint_overlay(&clipped, position, CursorOverlay::Subselect);
            },
        );
        output.textures_delta.clear();
        let (clip_rect, mesh) = output
            .shapes
            .iter()
            .find_map(|cs| match &cs.shape {
                EguiShape::Mesh(m) => Some((cs.clip_rect, m)),
                _ => None,
            })
            .expect("Subselect cursor mesh is emitted");
        let bounds = mesh.calc_bounds();
        assert_eq!(bounds.min, pos2(position.x + 0.5, position.y + 0.5));
        assert!(
            clip_rect.contains_rect(bounds),
            "Subselect cursor bounds {bounds:?} must stay inside clip_rect {clip_rect:?}"
        );
    }
}
