//! Shared test helpers for AT-10 audit tests.
use super::super::*;
use crate::doc::Shape;
use eframe::egui::{Pos2, Vec2, Modifiers, Key};

const W: f32 = 1360.0;
const H: f32 = 860.0;

fn bitmap_alpha(harness: &Harness) -> (u64, u8) {
    let mut sum = 0u64;
    let mut max = 0u8;
    for obj in harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
    {
        if let Shape::Bitmap { pixels, .. } = &obj.kind {
            for alpha in pixels.as_chunks::<4>().0.iter().map(|px| px[3]) {
                sum += u64::from(alpha);
                max = max.max(alpha);
            }
        }
    }
    (sum, max)
}


fn bitmap_rgb(harness: &Harness) -> u64 {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|px| u64::from(px[0]) + u64::from(px[1]) + u64::from(px[2]))
                    .sum::<u64>(),
            ),
            _ => None,
        })
        .sum()
}


fn bitmap_red(harness: &Harness) -> u64 {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .map(|px| u64::from(px[0]))
                    .sum::<u64>(),
            ),
            _ => None,
        })
        .sum()
}


fn bitmap_distinct_red(harness: &Harness) -> usize {
    let mut values = std::collections::BTreeSet::new();
    for obj in harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
    {
        if let Shape::Bitmap { pixels, .. } = &obj.kind {
            for px in pixels.as_chunks::<4>().0 {
                values.insert(px[0]);
            }
        }
    }
    values.len()
}


fn bitmap_rgb_vec(harness: &Harness) -> Vec<u8> {
    harness
        .app
        .doc()
        .page()
        .layers
        .iter()
        .flat_map(|layer| layer.objects.iter())
        .filter_map(|obj| match &obj.kind {
            Shape::Bitmap { pixels, .. } => Some(
                pixels
                    .as_chunks::<4>()
                    .0
                    .iter()
                    .flat_map(|px| px[..3].to_vec())
                    .collect::<Vec<u8>>(),
            ),
            _ => None,
        })
        .flatten()
        .collect()
}


fn object_bounds(h: &Harness) -> (Vec2, Vec2) {
    h.app
        .selected_object()
        .expect("object selected")
        .bounds()
        .expect("the object has bounds")
}

/// Screen position of a document point, by probing the app's own mapping.
fn screen_of(h: &mut Harness, target: Vec2, probe: Pos2) -> Pos2 {
    h.frame(W, H, vec![egui::Event::PointerMoved(probe)]);
    let doc_at_probe = h.app.cursor_doc_pos.expect("pointer over the canvas");
    let zoom = h.app.doc().zoom;
    let origin = probe.to_vec2() - doc_at_probe * zoom;
    Pos2::new(origin.x + target.x * zoom, origin.y + target.y * zoom)
}


fn key_event(key: egui::Key, pressed: bool, modifiers: Modifiers) -> egui::Event {
    egui::Event::Key {
        key,
        physical_key: None,
        pressed,
        repeat: false,
        modifiers,
    }
}


