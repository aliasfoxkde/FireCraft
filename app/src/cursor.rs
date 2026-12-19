//! Classic high-contrast Pointer and Subselection cursors.

use crate::app::Tool;
use eframe::egui::CustomCursorImage;
use std::sync::{Arc, OnceLock};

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
const ROTATE_ARROW: [(f32, f32); 3] = [(17.5, 2.5), (12.5, 4.0), (16.5, 8.0)];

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

pub fn rotation_image() -> CustomCursorImage {
    static ROTATION: OnceLock<CustomCursorImage> = OnceLock::new();
    ROTATION.get_or_init(create_rotation).clone()
}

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
            } else if inside(point, &OUTLINE) {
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
}
