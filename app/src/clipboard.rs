//! Versioned, bounded FireCraft object clipboard interchange.

use serde::{Deserialize, Serialize};

use crate::doc::{Obj, SymbolDef};

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
pub(crate) const FIRECRAFT_CLIPBOARD_MIME: &str = "application/x-firecraft-objects+json";
const MAX_PAYLOAD_BYTES: usize = 32 * 1024 * 1024;
const MAX_OBJECTS: usize = 4096;
const MAX_NESTED_OBJECTS: usize = 16_384;
const MAX_DEPTH: usize = 64;
const MAX_BITMAP_BYTES: usize = 128 * 1024 * 1024;

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Payload {
    version: u16,
    objects: Vec<Obj>,
    symbols: Vec<SymbolDef>,
}

pub(crate) fn encode(objects: &[Obj], symbols: &[SymbolDef]) -> Option<Vec<u8>> {
    if objects.is_empty() || objects.len() > MAX_OBJECTS {
        return None;
    }
    let payload = Payload {
        version: 1,
        objects: objects.to_vec(),
        symbols: symbols.to_vec(),
    };
    let bytes = serde_json::to_vec(&payload).ok()?;
    (bytes.len() <= MAX_PAYLOAD_BYTES).then_some(bytes)
}

#[derive(Deserialize)]
struct BrowserWireBundle {
    private: Option<String>,
    svg: Option<String>,
    png: Option<String>,
}

type DecodedBrowserBundle = (Option<Vec<u8>>, Option<String>, Option<Vec<u8>>);

pub(crate) fn decode_browser_bundle(value: &str) -> Option<DecodedBrowserBundle> {
    let json = value.strip_prefix("FIRECRAFT_BUNDLE:")?;
    if json.len() > MAX_PAYLOAD_BYTES.saturating_mul(3) {
        return None;
    }
    let bundle: BrowserWireBundle = serde_json::from_str(json).ok()?;
    let private = bundle
        .private
        .and_then(|v| base64::Engine::decode(&base64::engine::general_purpose::STANDARD, v).ok());
    let svg = bundle.svg.filter(|v| v.len() <= MAX_PAYLOAD_BYTES);
    let png = bundle
        .png
        .and_then(|v| base64::Engine::decode(&base64::engine::general_purpose::STANDARD, v).ok());
    if private
        .as_ref()
        .is_some_and(|v| v.len() > MAX_PAYLOAD_BYTES)
        || png.as_ref().is_some_and(|v| v.len() > MAX_PAYLOAD_BYTES)
    {
        return None;
    }
    Some((private, svg, png))
}

#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn publish_native(payload: &[u8], svg: &str, png: &[u8]) -> bool {
    use clipboard_rs::common::RustImage;
    use clipboard_rs::{Clipboard, ClipboardContent, ClipboardContext, RustImageData};
    let Ok(image) = RustImageData::from_bytes(png) else {
        return false;
    };
    let Ok(context) = ClipboardContext::new() else {
        return false;
    };
    context
        .set(vec![
            ClipboardContent::Other(FIRECRAFT_CLIPBOARD_MIME.to_string(), payload.to_vec()),
            ClipboardContent::Other("image/svg+xml".to_string(), svg.as_bytes().to_vec()),
            ClipboardContent::Other("image/png".to_string(), png.to_vec()),
            ClipboardContent::Image(image),
        ])
        .is_ok()
}

#[cfg(all(not(target_arch = "wasm32"), not(test)))]
pub(crate) fn read_native_structured() -> (Option<Vec<u8>>, Option<String>) {
    use clipboard_rs::{Clipboard, ClipboardContext};
    let Ok(context) = ClipboardContext::new() else {
        return (None, None);
    };
    let mut payload = context.get_buffer(FIRECRAFT_CLIPBOARD_MIME).ok();
    let mut svg = context
        .get_buffer("image/svg+xml")
        .ok()
        .and_then(|bytes| String::from_utf8(bytes).ok());
    // Browser instances publish editable shapes as a `FIRECRAFT_BUNDLE:` text
    // payload because browsers restrict custom MIME types. Decode that bundle
    // here so Browser -> Desktop paste preserves vector shapes instead of
    // falling back to a flattened bitmap PNG.
    if payload.is_none()
        && let Ok(text) = context.get_text()
        && text.starts_with("FIRECRAFT_BUNDLE:")
        && let Some((bundle_private, bundle_svg, _bundle_png)) = decode_browser_bundle(&text)
    {
        if bundle_private.is_some() {
            payload = bundle_private;
        }
        if svg.is_none() {
            svg = bundle_svg;
        }
    }
    (payload, svg)
}

pub(crate) fn decode(bytes: &[u8]) -> Option<(Vec<Obj>, Vec<SymbolDef>)> {
    if bytes.is_empty() || bytes.len() > MAX_PAYLOAD_BYTES {
        return None;
    }
    let value: serde_json::Value = serde_json::from_slice(bytes).ok()?;
    let mut expanded_bytes = 0usize;
    if !preflight_pixel_buffers(&value, 0, &mut expanded_bytes) {
        return None;
    }
    let payload: Payload = serde_json::from_value(value).ok()?;
    if payload.version != 1
        || payload.objects.is_empty()
        || payload.objects.len() > MAX_OBJECTS
        || payload.symbols.len() > MAX_OBJECTS
    {
        return None;
    }
    let mut count = 0usize;
    if payload
        .objects
        .iter()
        .any(|object| !validate_object(object, 0, &mut count))
        || payload
            .symbols
            .iter()
            .flat_map(|symbol| symbol.objects.iter())
            .any(|object| !validate_object(object, 0, &mut count))
    {
        return None;
    }
    let symbol_ids: std::collections::HashSet<_> = payload.symbols.iter().map(|s| s.id).collect();
    if symbol_ids.len() != payload.symbols.len()
        || payload
            .objects
            .iter()
            .any(|object| !valid_symbol_refs(object, &symbol_ids))
        || payload
            .symbols
            .iter()
            .flat_map(|symbol| &symbol.objects)
            .any(|object| !valid_symbol_refs(object, &symbol_ids))
    {
        return None;
    }
    Some((payload.objects, payload.symbols))
}

fn preflight_pixel_buffers(value: &serde_json::Value, depth: usize, expanded: &mut usize) -> bool {
    if depth > MAX_DEPTH + 8 {
        return false;
    }
    match value {
        serde_json::Value::String(text) if text.starts_with("fc:rle1:") => {
            let encoded = &text[8..];
            if !encoded.len().is_multiple_of(12) {
                return false;
            }
            let (records, remainder) = encoded.as_bytes().as_chunks::<12>();
            if !remainder.is_empty() {
                return false;
            }
            for record in records {
                let Ok(run_text) = std::str::from_utf8(&record[..4]) else {
                    return false;
                };
                let Ok(run) = usize::from_str_radix(run_text, 16) else {
                    return false;
                };
                if record[4..].iter().any(|byte| !byte.is_ascii_hexdigit()) {
                    return false;
                }
                *expanded = expanded.saturating_add(run.saturating_mul(4));
                if *expanded > MAX_BITMAP_BYTES {
                    return false;
                }
            }
            true
        }
        serde_json::Value::Array(values) => values
            .iter()
            .all(|value| preflight_pixel_buffers(value, depth + 1, expanded)),
        serde_json::Value::Object(values) => values
            .values()
            .all(|value| preflight_pixel_buffers(value, depth + 1, expanded)),
        _ => true,
    }
}

pub(crate) fn merge_symbols(
    existing: &mut Vec<SymbolDef>,
    objects: &mut [Obj],
    incoming: Vec<SymbolDef>,
) {
    let mut next_id = existing
        .iter()
        .map(|symbol| symbol.id)
        .max()
        .unwrap_or(0)
        .saturating_add(1);
    let mut remap = std::collections::HashMap::new();
    for symbol in &incoming {
        if let Some(current) = existing.iter().find(|current| *current == symbol) {
            remap.insert(symbol.id, current.id);
        } else {
            remap.insert(symbol.id, next_id);
            next_id = next_id.saturating_add(1);
        }
    }
    for mut symbol in incoming {
        let Some(new_id) = remap.get(&symbol.id).copied() else {
            continue;
        };
        if existing.iter().any(|current| current.id == new_id) {
            continue;
        }
        symbol.id = new_id;
        for object in &mut symbol.objects {
            remap_object_symbols(object, &remap);
        }
        existing.push(symbol);
    }
    for object in objects {
        remap_object_symbols(object, &remap);
    }
}

fn remap_object_symbols(object: &mut Obj, remap: &std::collections::HashMap<usize, usize>) {
    match &mut object.kind {
        crate::doc::Shape::SymbolInstance { symbol_id, .. } => {
            if let Some(new_id) = remap.get(symbol_id) {
                *symbol_id = *new_id;
            }
        }
        crate::doc::Shape::Group { children } => {
            for child in children {
                remap_object_symbols(child, remap);
            }
        }
        _ => {}
    }
}

fn validate_object(object: &Obj, depth: usize, count: &mut usize) -> bool {
    *count = count.saturating_add(1);
    if depth > MAX_DEPTH || *count > MAX_NESTED_OBJECTS {
        return false;
    }
    if !object.width.is_finite()
        || !object.opacity.is_finite()
        || !object.stroke_edge.is_finite()
        || !object.fill_feather.is_finite()
        || !object.fill_texture_amount.is_finite()
        || !object.rotation_rad.is_finite()
    {
        return false;
    }
    if let Some(gradient) = &object.gradient
        && (!gradient.start_pos.is_finite()
            || !gradient.end_pos.is_finite()
            || gradient.third_pos.is_some_and(|point| !point.is_finite())
            || gradient.stop_count as usize > crate::doc::MAX_GRADIENT_STOPS
            || gradient.opacity_stop_count as usize > crate::doc::MAX_OPACITY_STOPS
            || (0..gradient.active_stop_count())
                .any(|index| !gradient.stop_at(index).offset.is_finite())
            || (0..gradient.active_opacity_stop_count()).any(|index| {
                let stop = gradient.opacity_stop_at(index);
                !stop.offset.is_finite() || !stop.opacity.is_finite()
            }))
    {
        return false;
    }
    if object
        .path_holes
        .iter()
        .flatten()
        .any(|point| !point.is_finite())
        || object
            .effects
            .iter()
            .any(|effect| !valid_live_effect(effect))
    {
        return false;
    }
    match &object.kind {
        crate::doc::Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            if !min.is_finite() || !max.is_finite() || !corner_radius.is_finite() {
                return false;
            }
        }
        crate::doc::Shape::Ellipse { center, radius, .. } => {
            if !center.is_finite() || !radius.is_finite() {
                return false;
            }
        }
        crate::doc::Shape::Line { a, b } => {
            if !a.is_finite() || !b.is_finite() {
                return false;
            }
        }
        crate::doc::Shape::Polygon {
            center,
            radius,
            star_inner,
            angle_rad,
            ..
        } => {
            if !center.is_finite()
                || !radius.is_finite()
                || !star_inner.is_finite()
                || !angle_rad.is_finite()
            {
                return false;
            }
        }
        crate::doc::Shape::Path {
            points, handles, ..
        } => {
            if points.iter().any(|point| !point.is_finite())
                || handles
                    .iter()
                    .any(|handle| !handle.incoming.is_finite() || !handle.outgoing.is_finite())
            {
                return false;
            }
        }
        crate::doc::Shape::Text { at, text, size, .. } => {
            if !at.is_finite() || !size.is_finite() || text.len() > MAX_PAYLOAD_BYTES / 2 {
                return false;
            }
        }
        crate::doc::Shape::Gradient { min, max, .. } => {
            if !min.is_finite() || !max.is_finite() {
                return false;
            }
        }
        crate::doc::Shape::Bitmap {
            pixels,
            at,
            size,
            pixel_size,
            ..
        } => {
            let dimensions = pixel_size.x.round() * pixel_size.y.round();
            let expected = (dimensions as usize).saturating_mul(4);
            if !size.is_finite()
                || !at.is_finite()
                || !pixel_size.is_finite()
                || size.x <= 0.0
                || size.y <= 0.0
                || pixel_size.x <= 0.0
                || pixel_size.y <= 0.0
                || dimensions > 64_000_000.0
                || expected > MAX_BITMAP_BYTES
                || pixels.len() != expected
            {
                return false;
            }
        }
        crate::doc::Shape::Slice {
            min,
            max,
            url,
            alt,
            target,
            format,
            ..
        } => {
            if !min.is_finite()
                || !max.is_finite()
                || url.len() > 16_384
                || alt.len() > 16_384
                || target.len() > 16_384
                || format.len() > 256
            {
                return false;
            }
        }
        crate::doc::Shape::SymbolInstance {
            at, scale, size, ..
        } => {
            if !at.is_finite() || !scale.is_finite() || !size.is_finite() {
                return false;
            }
        }
        crate::doc::Shape::Group { children } => {
            if children
                .iter()
                .any(|child| !validate_object(child, depth + 1, count))
            {
                return false;
            }
        }
    }
    true
}

fn valid_live_effect(effect: &crate::doc::LiveEffect) -> bool {
    use crate::doc::LiveEffect;
    match effect {
        LiveEffect::DropShadow {
            distance,
            angle_deg,
            blur,
            ..
        } => [distance, angle_deg, blur].iter().all(|v| v.is_finite()),
        LiveEffect::SolidShadow {
            distance,
            angle_deg,
            ..
        } => [distance, angle_deg].iter().all(|v| v.is_finite()),
        LiveEffect::InnerShadow { distance, blur, .. } => {
            [distance, blur].iter().all(|v| v.is_finite())
        }
        LiveEffect::Glow { radius, .. } | LiveEffect::GaussianBlur { radius, .. } => {
            radius.is_finite()
        }
        LiveEffect::Bevel { width, .. } => width.is_finite(),
        LiveEffect::ColorAdjust {
            brightness,
            contrast,
            saturation,
            ..
        } => [brightness, contrast, saturation]
            .iter()
            .all(|v| v.is_finite()),
        LiveEffect::ColorFill { opacity, .. } => opacity.is_finite(),
        LiveEffect::Levels {
            black,
            white,
            gamma,
            ..
        } => [black, white, gamma].iter().all(|v| v.is_finite()),
        LiveEffect::Curves { points, .. } => {
            points.iter().all(|(x, y)| x.is_finite() && y.is_finite())
        }
        LiveEffect::AddNoise { amount, .. } | LiveEffect::Sharpen { amount, .. } => {
            amount.is_finite()
        }
        LiveEffect::MotionBlur {
            length, angle_deg, ..
        } => length.is_finite() && angle_deg.is_finite(),
        LiveEffect::TextOnPath { points, offset, .. } => {
            offset.is_finite() && points.iter().all(|point| point.is_finite())
        }
        LiveEffect::Median { .. }
        | LiveEffect::FindEdges { .. }
        | LiveEffect::ConvertToAlpha { .. }
        | LiveEffect::MaskGroup { .. } => true,
    }
}

fn valid_symbol_refs(object: &Obj, ids: &std::collections::HashSet<usize>) -> bool {
    match &object.kind {
        crate::doc::Shape::SymbolInstance { symbol_id, .. } => ids.contains(symbol_id),
        crate::doc::Shape::Group { children } => {
            children.iter().all(|child| valid_symbol_refs(child, ids))
        }
        _ => true,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn native_test_gradient() -> crate::doc::GradientFill {
        let mut gradient = crate::doc::GradientFill::with_stops(
            crate::doc::GradientKind::Radial,
            &[
                (0.0, egui::Color32::RED),
                (0.37, egui::Color32::from_rgb(35, 180, 90)),
                (1.0, egui::Color32::BLUE),
            ],
        )
        .with_opacity_stops(&[(0.0, 1.0), (0.63, 0.42), (1.0, 0.78)]);
        gradient.start_pos = egui::Vec2::new(0.15, 0.2);
        gradient.end_pos = egui::Vec2::new(0.8, 0.65);
        gradient.third_pos = Some(egui::Vec2::new(0.3, 0.4));
        gradient.normalize_stops();
        gradient.normalize_opacity_stops();
        gradient
    }

    #[test]
    fn structured_clipboard_round_trip_keeps_gradient_settings() {
        let mut object = Obj::new(
            crate::doc::Shape::Rect {
                min: egui::Vec2::ZERO,
                max: egui::Vec2::new(80.0, 40.0),
                corner_radius: 0.0,
                filled: true,
            },
            None,
            None,
        );
        let mut gradient = crate::doc::GradientFill::new(egui::Color32::RED, egui::Color32::BLUE);
        gradient.kind = crate::doc::GradientKind::Radial;
        gradient.third_pos = Some(egui::Vec2::new(0.3, 0.4));
        gradient.opacity_stops[1].opacity = 0.42;
        object.gradient = Some(gradient.clone());
        let bytes = encode(&[object.clone()], &[]).expect("small payload serializes");
        let (objects, symbols) = decode(&bytes).expect("valid payload decodes");
        assert!(symbols.is_empty());
        assert_eq!(objects, vec![object]);
        assert_eq!(objects[0].gradient, Some(gradient));
    }

    #[test]
    fn structured_clipboard_rejects_wrong_version_and_oversized_input() {
        assert!(decode(br#"{"version":2,"objects":[],"symbols":[]}"#).is_none());
        assert!(decode(&vec![b' '; MAX_PAYLOAD_BYTES + 1]).is_none());
    }

    #[test]
    fn structured_clipboard_preserves_rotation_rad() {
        let mut object = Obj::new(
            crate::doc::Shape::Bitmap {
                at: egui::Vec2::new(100.0, 100.0),
                size: egui::Vec2::new(200.0, 100.0),
                pixel_size: egui::Vec2::new(2.0, 1.0),
                pixels: vec![255u8; 8].into(),
            },
            None,
            None,
        );
        object.rotation_rad = std::f32::consts::FRAC_PI_4;
        let bytes = encode(&[object.clone()], &[]).expect("small payload serializes");
        let (objects, _) = decode(&bytes).expect("valid payload decodes");
        assert_eq!(objects.len(), 1);
        assert!(
            (objects[0].rotation_rad - std::f32::consts::FRAC_PI_4).abs() < 0.001,
            "rotation_rad not preserved: expected {}, got {}",
            std::f32::consts::FRAC_PI_4,
            objects[0].rotation_rad
        );
    }

    #[cfg(not(target_arch = "wasm32"))]
    #[test]
    #[ignore = "requires an interactive native system clipboard"]
    fn native_clipboard_payload_reaches_a_separate_process() {
        use image::ImageEncoder as _;
        use std::process::Command;

        if std::env::var("FIRECRAFT_CLIPBOARD_CHILD").ok().as_deref() == Some("read") {
            use clipboard_rs::{Clipboard, ClipboardContext};
            let context = ClipboardContext::new().expect("native clipboard context");
            let bytes = context
                .get_buffer(FIRECRAFT_CLIPBOARD_MIME)
                .expect("private clipboard format");
            let (objects, symbols) = decode(&bytes).expect("private clipboard data validates");
            assert_eq!(symbols.len(), 0);
            assert_eq!(objects.len(), 1);
            assert_eq!(objects[0].gradient, Some(native_test_gradient()));
            assert!(context.get_buffer("image/svg+xml").is_ok());
            assert!(context.get_buffer("image/png").is_ok());
            return;
        }

        let mut object = Obj::new(
            crate::doc::Shape::Rect {
                min: egui::Vec2::ZERO,
                max: egui::Vec2::splat(32.0),
                corner_radius: 0.0,
                filled: true,
            },
            None,
            None,
        );
        object.gradient = Some(native_test_gradient());
        let payload = encode(&[object], &[]).expect("test payload");
        let mut png = Vec::new();
        image::codecs::png::PngEncoder::new(&mut png)
            .write_image(&[0, 0, 0, 255], 1, 1, image::ExtendedColorType::Rgba8)
            .expect("test PNG");
        assert!(publish_native(
            &payload,
            "<svg xmlns=\"http://www.w3.org/2000/svg\"/>",
            &png
        ));
        let output = Command::new(std::env::current_exe().expect("test executable"))
            .arg("--exact")
            .arg("clipboard::tests::native_clipboard_payload_reaches_a_separate_process")
            .arg("--ignored")
            .arg("--nocapture")
            .env("FIRECRAFT_CLIPBOARD_CHILD", "read")
            .output()
            .expect("spawn second FireCraft clipboard reader process");
        assert!(
            output.status.success(),
            "child process failed: {}",
            String::from_utf8_lossy(&output.stderr)
        );
    }
}
