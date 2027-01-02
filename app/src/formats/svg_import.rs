use super::extract_firecraft_payload;
use super::fw_adapter;
use super::svg_paths::parse_svg_path_data;
use crate::doc::{Document, GradientFill, GradientKind, Obj, Shape};
use eframe::egui::{Color32, Vec2};
use std::collections::HashMap;
use std::path::Path;

pub(super) fn open_raster_bytes(path: &Path, bytes: &[u8]) -> Result<Document, String> {
    if looks_like_svg(bytes) {
        let text =
            std::str::from_utf8(bytes).map_err(|e| format!("SVG file is not valid UTF-8: {e}"))?;
        let mut doc = parse_svg_str(text);
        doc.name = path
            .file_name()
            .and_then(|n| n.to_str())
            .filter(|n| !n.is_empty() && *n != "Dropped image")
            .unwrap_or("Vector.svg")
            .to_string();
        return Ok(doc);
    }
    // Captured when a `.fw.png`'s native tree fails to decode, so the flat
    // raster fallback can tell the user why the document is not editable.
    let mut native_decode_error: Option<String> = None;
    match fw_adapter::detect_format(path, bytes) {
        fw_adapter::DetectedFormat::FireCraftJsonPng => {
            // A malformed payload falls back to the flattened raster (the
            // documented behaviour); a well-formed payload from a newer
            // schema is refused instead, because falling back would drop
            // every layer.
            if let Some(payload) = extract_firecraft_payload(bytes)
                && let Ok(mut value) = serde_json::from_slice::<serde_json::Value>(&payload)
            {
                let version = value
                    .get(super::DOCUMENT_SCHEMA_KEY)
                    .and_then(serde_json::Value::as_u64)
                    .unwrap_or(0);
                if version > u64::from(super::DOCUMENT_SCHEMA_VERSION) {
                    return Err(format!(
                        "This .fw.png was saved by a newer FireCraft (document schema {version}, \
                         this build reads {}). Update FireCraft to open it.",
                        super::DOCUMENT_SCHEMA_VERSION
                    ));
                }
                // A recorded marker is what lets a later save reuse the
                // native tree instead of regenerating it.
                let trusted_tree = value
                    .get(super::fw_adapter::NATIVE_MKTS_MARKER_KEY)
                    .is_some();
                if let Some(object) = value.as_object_mut() {
                    object.remove(super::DOCUMENT_SCHEMA_KEY);
                    // Freshness metadata describes the native tree beside
                    // this payload; it is not document content.
                    object.remove(super::fw_adapter::NATIVE_MKTS_MARKER_KEY);
                }
                if let Ok(mut doc) = serde_json::from_value::<Document>(value) {
                    fw_adapter::validate_document_bounds(&doc)?;
                    doc.file_path = Some(path.to_path_buf());
                    doc.dirty = false;
                    doc.name = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .unwrap_or(&doc.name)
                        .to_string();
                    doc.current_page = doc.current_page.min(doc.pages.len().saturating_sub(1));
                    fw_adapter::attach_native_source(&mut doc, bytes, trusted_tree);
                    return Ok(doc);
                }
            }
        }
        fw_adapter::DetectedFormat::NativeFireworksPng => {
            // A decode failure falls back to the flattened raster (the PNG
            // IDAT is still a valid composite image); a hard error would
            // leave the user unable to open the file at all. This mirrors
            // the documented behaviour of the FireCraft JSON path above.
            // The reason is kept so the shell can tell the user the file
            // opened as a flat bitmap instead of an editable document.
            match fw_adapter::open_fireworks_bytes(path, bytes) {
                Ok(doc) => return Ok(doc),
                Err(reason) => native_decode_error = Some(reason),
            }
        }
        fw_adapter::DetectedFormat::Svg => {
            let text = std::str::from_utf8(bytes)
                .map_err(|e| format!("SVG file is not valid UTF-8: {e}"))?;
            let mut doc = parse_svg_str(text);
            doc.name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Vector.svg")
                .to_string();
            return Ok(doc);
        }
        fw_adapter::DetectedFormat::PlainRaster => {}
    }
    // A malformed layered payload or an undecodable native tree falls back to
    // the flattened raster, but a valid native tree is tried before that.
    if fw_adapter::is_fireworks_bytes(bytes) {
        match fw_adapter::open_fireworks_bytes(path, bytes) {
            Ok(doc) => return Ok(doc),
            Err(reason) => {
                native_decode_error.get_or_insert(reason);
            }
        }
    }
    // Use bounded decode to prevent freeze on large images.
    let (w, h, pixels) = crate::app::decode_bounded_rgba_image(bytes)
        .ok_or_else(|| "Image too large or invalid".to_string())?;
    let rgba = image::RgbaImage::from_raw(w, h, pixels)
        .ok_or_else(|| "Could not construct image from decoded pixels".to_string())?;
    let mut doc = Document::new(w as f32, h as f32);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Imported")
        .to_string();
    doc.name = name;
    if let Some(reason) = native_decode_error {
        doc.import_warning = Some(format!(
            "Opened as a flat bitmap: the editable Fireworks layers could not be decoded ({reason}). \
             Re-save from Adobe Fireworks, or import the flattened image as-is."
        ));
    }
    let mut obj = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(0.0, 0.0),
            pixels: rgba.into_raw().into(),
            size: Vec2::new(w as f32, h as f32),
            pixel_size: Vec2::new(w as f32, h as f32),
        },
        None,
        None,
    );
    obj.name = "Bitmap".to_string();
    doc.page_mut().layers[0].objects.push(obj);
    doc.page_mut().sync_state();
    Ok(doc)
}

/// Reads an SVG file into editable vector objects.
pub fn open_svg(path: &Path) -> Result<Document, String> {
    let text =
        std::fs::read_to_string(path).map_err(|e| format!("Could not read the file: {e}"))?;
    let mut doc = parse_svg_str(&text);
    doc.name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Vector.svg")
        .to_string();
    Ok(doc)
}

pub fn looks_like_svg(bytes: &[u8]) -> bool {
    let Ok(text) = std::str::from_utf8(&bytes[..bytes.len().min(2048)]) else {
        return false;
    };
    let trimmed = text.trim_start_matches(|c: char| c.is_whitespace() || c == '\u{feff}');
    trimmed.starts_with("<svg")
        || (trimmed.starts_with("<?xml") && text.to_ascii_lowercase().contains("<svg"))
}

#[derive(Clone, Copy)]
struct SvgAffine([f32; 6]);

impl SvgAffine {
    fn identity() -> Self {
        Self([1.0, 0.0, 0.0, 1.0, 0.0, 0.0])
    }

    fn mul(self, rhs: Self) -> Self {
        let [a1, b1, c1, d1, e1, f1] = self.0;
        let [a2, b2, c2, d2, e2, f2] = rhs.0;
        Self([
            a1 * a2 + c1 * b2,
            b1 * a2 + d1 * b2,
            a1 * c2 + c1 * d2,
            b1 * c2 + d1 * d2,
            a1 * e2 + c1 * f2 + e1,
            b1 * e2 + d1 * f2 + f1,
        ])
    }

    fn apply(self, p: Vec2) -> Vec2 {
        let [a, b, c, d, e, f] = self.0;
        Vec2::new(a * p.x + c * p.y + e, b * p.x + d * p.y + f)
    }

    fn apply_vec(self, v: Vec2) -> Vec2 {
        let [a, b, c, d, _, _] = self.0;
        Vec2::new(a * v.x + c * v.y, b * v.x + d * v.y)
    }

    /// Extract rotation angle from the affine matrix (assuming uniform scale).
    /// Returns rotation in radians, or 0.0 if the matrix has no rotation component.
    fn rotation_rad(self) -> f32 {
        let [a, b, _, _, _, _] = self.0;
        // For a rotation matrix: a = cos(θ), b = sin(θ)
        // For uniform scale + rotation: a = s*cos(θ), b = s*sin(θ)
        // atan2(b, a) gives us the rotation angle regardless of uniform scale
        let angle = b.atan2(a);
        // Only return rotation if it's significant (> 0.001 radians ≈ 0.057 degrees)
        if angle.abs() > 0.001 { angle } else { 0.0 }
    }
}

#[derive(Clone)]
struct SvgState {
    xf: SvgAffine,
    fill: Option<Color32>,
    fill_grad_id: Option<String>,
    fill_explicit: bool,
    stroke: Option<Color32>,
    stroke_width: f32,
    opacity: f32,
}

impl Default for SvgState {
    fn default() -> Self {
        Self {
            xf: SvgAffine::identity(),
            fill: Some(Color32::BLACK),
            fill_grad_id: None,
            fill_explicit: false,
            stroke: None,
            stroke_width: 1.0,
            opacity: 1.0,
        }
    }
}

#[derive(Clone)]
struct SvgRawGradientDef {
    kind: GradientKind,
    x1: Option<f32>,
    y1: Option<f32>,
    x2: Option<f32>,
    y2: Option<f32>,
    cx: Option<f32>,
    cy: Option<f32>,
    r: Option<f32>,
    fx: Option<f32>,
    fy: Option<f32>,
    user_space: Option<bool>,
    href: Option<String>,
    stops: Vec<(f32, Color32)>,
    firecraft_color_stops: Option<Vec<(f32, Color32)>>,
    firecraft_opacity_stops: Option<Vec<(f32, f32)>>,
}

#[derive(Clone)]
struct SvgGradientDef {
    kind: GradientKind,
    x1: f32,
    y1: f32,
    x2: f32,
    y2: f32,
    fx: Option<f32>,
    fy: Option<f32>,
    user_space: bool,
    stops: Vec<(f32, Color32)>,
    firecraft_color_stops: Option<Vec<(f32, Color32)>>,
    firecraft_opacity_stops: Option<Vec<(f32, f32)>>,
}

fn parse_firecraft_color_stops(value: &str) -> Option<Vec<(f32, Color32)>> {
    let mut stops = Vec::new();
    for record in value.split(';') {
        let mut values = record.split(',');
        let offset = values.next()?.parse::<f32>().ok()?;
        let red = values.next()?.parse::<u8>().ok()?;
        let green = values.next()?.parse::<u8>().ok()?;
        let blue = values.next()?.parse::<u8>().ok()?;
        let alpha = values.next()?.parse::<u8>().ok()?;
        if values.next().is_some() || !offset.is_finite() {
            return None;
        }
        stops.push((
            offset.clamp(0.0, 1.0),
            Color32::from_rgba_unmultiplied(red, green, blue, alpha),
        ));
        if stops.len() > crate::doc::MAX_GRADIENT_STOPS {
            return None;
        }
    }
    (stops.len() >= 2).then_some(stops)
}

fn parse_firecraft_opacity_stops(value: &str) -> Option<Vec<(f32, f32)>> {
    let mut stops = Vec::new();
    for record in value.split(';') {
        let mut values = record.split(',');
        let offset = values.next()?.parse::<f32>().ok()?;
        let opacity = values.next()?.parse::<f32>().ok()?;
        if values.next().is_some() || !offset.is_finite() || !opacity.is_finite() {
            return None;
        }
        stops.push((offset.clamp(0.0, 1.0), opacity.clamp(0.0, 1.0)));
        if stops.len() > crate::doc::MAX_OPACITY_STOPS {
            return None;
        }
    }
    (stops.len() >= 2).then_some(stops)
}

impl SvgGradientDef {
    fn to_gradient_fill(&self, obj_bounds: Option<(Vec2, Vec2)>, xf: SvgAffine) -> GradientFill {
        let mut list = self
            .firecraft_color_stops
            .clone()
            .unwrap_or_else(|| self.stops.clone());
        if list.is_empty() {
            list.push((0.0, Color32::BLACK));
            list.push((1.0, Color32::WHITE));
        } else if list.len() == 1 {
            list.push((1.0, list[0].1));
        }
        let mut g = GradientFill::with_stops(self.kind, &list);
        if let Some(opacity_stops) = &self.firecraft_opacity_stops {
            g = g.with_opacity_stops(opacity_stops);
        }
        if self.user_space
            && let Some((lo, hi)) = obj_bounds
        {
            let size = (hi - lo).max(Vec2::splat(1.0));
            let p1 = xf.apply(Vec2::new(self.x1, self.y1));
            let p2 = xf.apply(Vec2::new(self.x2, self.y2));
            g.start_pos = Vec2::new((p1.x - lo.x) / size.x, (p1.y - lo.y) / size.y);
            g.end_pos = Vec2::new((p2.x - lo.x) / size.x, (p2.y - lo.y) / size.y);
            if self.kind == GradientKind::Radial
                && let (Some(fx), Some(fy)) = (self.fx, self.fy)
            {
                let focal = xf.apply(Vec2::new(fx, fy));
                g.third_pos = Some(Vec2::new(
                    (focal.x - lo.x) / size.x,
                    (focal.y - lo.y) / size.y,
                ));
            }
        } else {
            g.start_pos = Vec2::new(self.x1, self.y1);
            g.end_pos = Vec2::new(self.x2, self.y2);
            if self.kind == GradientKind::Radial
                && let (Some(fx), Some(fy)) = (self.fx, self.fy)
            {
                g.third_pos = Some(Vec2::new(fx, fy));
            }
        }
        g
    }
}

fn resolve_gradient_defs(
    raw: &HashMap<String, SvgRawGradientDef>,
) -> HashMap<String, SvgGradientDef> {
    fn resolve_one(
        id: &str,
        raw: &HashMap<String, SvgRawGradientDef>,
        visiting: &mut Vec<String>,
    ) -> Option<SvgRawGradientDef> {
        if visiting.iter().any(|v| v == id) {
            return None;
        }
        let cur = raw.get(id)?.clone();
        visiting.push(id.to_string());
        let parent = cur
            .href
            .as_deref()
            .and_then(|pid| resolve_one(pid, raw, visiting));
        visiting.pop();
        let Some(p) = parent else {
            return Some(cur);
        };
        Some(SvgRawGradientDef {
            kind: cur.kind,
            x1: cur.x1.or(p.x1),
            y1: cur.y1.or(p.y1),
            x2: cur.x2.or(p.x2),
            y2: cur.y2.or(p.y2),
            cx: cur.cx.or(p.cx),
            cy: cur.cy.or(p.cy),
            r: cur.r.or(p.r),
            fx: cur.fx.or(p.fx),
            fy: cur.fy.or(p.fy),
            user_space: cur.user_space.or(p.user_space),
            href: None,
            firecraft_color_stops: cur.firecraft_color_stops.or(p.firecraft_color_stops),
            firecraft_opacity_stops: cur.firecraft_opacity_stops.or(p.firecraft_opacity_stops),
            stops: if cur.stops.is_empty() {
                p.stops
            } else {
                cur.stops
            },
        })
    }

    let mut out = HashMap::new();
    for id in raw.keys() {
        let mut visiting = Vec::new();
        if let Some(r) = resolve_one(id, raw, &mut visiting) {
            let user_space = r.user_space.unwrap_or(false);
            let (x1, y1, x2, y2) = if matches!(r.kind, GradientKind::Radial) {
                let cx = r.cx.unwrap_or(0.5);
                let cy = r.cy.unwrap_or(0.5);
                let rad = r.r.unwrap_or(0.5);
                (cx - rad, cy, cx + rad, cy)
            } else {
                (
                    r.x1.unwrap_or(0.0),
                    r.y1.unwrap_or(0.0),
                    r.x2.unwrap_or(1.0),
                    r.y2.unwrap_or(0.0),
                )
            };
            out.insert(
                id.clone(),
                SvgGradientDef {
                    kind: r.kind,
                    x1,
                    y1,
                    x2,
                    y2,
                    fx: r.fx,
                    fy: r.fy,
                    user_space,
                    stops: r.stops,
                    firecraft_color_stops: r.firecraft_color_stops,
                    firecraft_opacity_stops: r.firecraft_opacity_stops,
                },
            );
        }
    }
    out
}

fn opt_grad_coord(attrs: &HashMap<String, String>, key: &str, user_space: bool) -> Option<f32> {
    let raw = attrs.get(key)?;
    let t = raw.trim();
    if let Some(pct) = t.strip_suffix('%') {
        let v = pct.trim().parse::<f32>().ok()?;
        Some(if user_space { v } else { v / 100.0 })
    } else {
        t.parse::<f32>().ok()
    }
}

fn extract_href_id(attrs: &HashMap<String, String>) -> Option<String> {
    let raw = attrs.get("href").or_else(|| attrs.get("xlink:href"))?;
    let s = raw.trim();
    let id = s.strip_prefix('#').unwrap_or(s);
    if id.is_empty() {
        None
    } else {
        Some(id.to_string())
    }
}

fn extract_url_id(raw: &str) -> Option<&str> {
    let s = raw.trim();
    let inner = s.strip_prefix("url(")?.strip_suffix(')')?.trim();
    let inner = inner.trim_matches('"').trim_matches('\'');
    inner.strip_prefix('#').or(Some(inner))
}

fn parse_svg_stop(attrs: &HashMap<String, String>) -> (f32, Color32) {
    let raw_off = attrs.get("offset").map(String::as_str).unwrap_or("0");
    let off = if let Some(pct) = raw_off.trim().strip_suffix('%') {
        pct.trim().parse::<f32>().unwrap_or(0.0) / 100.0
    } else {
        raw_off.trim().parse::<f32>().unwrap_or(0.0)
    }
    .clamp(0.0, 1.0);
    let base_col = attrs
        .get("stop-color")
        .and_then(|c| parse_svg_paint(c))
        .unwrap_or(Color32::BLACK);
    let stop_a = attrs
        .get("stop-opacity")
        .and_then(|s| {
            let t = s.trim();
            if let Some(pct) = t.strip_suffix('%') {
                pct.trim().parse::<f32>().ok().map(|v| v / 100.0)
            } else {
                t.parse::<f32>().ok()
            }
        })
        .unwrap_or(1.0)
        .clamp(0.0, 1.0);
    let a = ((base_col.a() as f32 / 255.0) * stop_a * 255.0)
        .round()
        .clamp(0.0, 255.0) as u8;
    (
        off,
        Color32::from_rgba_unmultiplied(base_col.r(), base_col.g(), base_col.b(), a),
    )
}

pub fn parse_svg_str(text: &str) -> Document {
    let mut doc = Document::new(800.0, 600.0);
    let mut explicit_size = false;
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    let tokens = svg_tokens(text);

    // Pass 1: collect all gradient and mask definitions so forward references
    // and href/xlink:href inheritance chains resolve regardless of order.
    let mut raw_gradients: HashMap<String, SvgRawGradientDef> = HashMap::new();
    let mut masks: HashMap<String, String> = HashMap::new();
    let mut active_grad_id: Option<String> = None;
    let mut active_mask_id: Option<String> = None;
    for token in &tokens {
        match token {
            SvgToken::Close(tag) => {
                if tag == "lineargradient" || tag == "radialgradient" {
                    active_grad_id = None;
                } else if tag == "mask" {
                    active_mask_id = None;
                }
            }
            SvgToken::Open {
                tag,
                attrs,
                self_closing,
                ..
            } => {
                let mut attrs = attrs.clone();
                merge_style_attr(&mut attrs);
                if tag == "lineargradient" || tag == "radialgradient" {
                    if let Some(id) = attrs.get("id").cloned() {
                        let is_radial = tag == "radialgradient";
                        let user_space = attrs
                            .get("gradientunits")
                            .map(|u| u.eq_ignore_ascii_case("userSpaceOnUse"));
                        let us = user_space.unwrap_or(false);
                        raw_gradients.insert(
                            id.clone(),
                            SvgRawGradientDef {
                                kind: if is_radial {
                                    GradientKind::Radial
                                } else {
                                    GradientKind::Linear
                                },
                                x1: opt_grad_coord(&attrs, "x1", us),
                                y1: opt_grad_coord(&attrs, "y1", us),
                                x2: opt_grad_coord(&attrs, "x2", us),
                                y2: opt_grad_coord(&attrs, "y2", us),
                                cx: opt_grad_coord(&attrs, "cx", us),
                                cy: opt_grad_coord(&attrs, "cy", us),
                                r: opt_grad_coord(&attrs, "r", us),
                                fx: opt_grad_coord(&attrs, "fx", us),
                                fy: opt_grad_coord(&attrs, "fy", us),
                                user_space,
                                href: extract_href_id(&attrs),
                                stops: Vec::new(),
                                firecraft_color_stops: attrs
                                    .get("data-firecraft-color-stops")
                                    .and_then(|value| parse_firecraft_color_stops(value)),
                                firecraft_opacity_stops: attrs
                                    .get("data-firecraft-opacity-stops")
                                    .and_then(|value| parse_firecraft_opacity_stops(value)),
                            },
                        );
                        if !*self_closing {
                            active_grad_id = Some(id);
                        }
                    }
                } else if tag == "stop" {
                    if let Some(gid) = active_grad_id.as_ref()
                        && let Some(gdef) = raw_gradients.get_mut(gid)
                    {
                        gdef.stops.push(parse_svg_stop(&attrs));
                    }
                } else if tag == "mask" {
                    if let Some(id) = attrs.get("id").cloned()
                        && !*self_closing
                    {
                        active_mask_id = Some(id);
                    }
                } else if let Some(mid) = active_mask_id.as_ref()
                    && let Some(fill_raw) = attrs.get("fill")
                    && let Some(gid) = extract_url_id(fill_raw)
                {
                    masks.insert(mid.clone(), gid.to_string());
                }
            }
        }
    }
    let gradients = resolve_gradient_defs(&raw_gradients);

    // Pass 2: emit drawable objects using resolved definitions.
    let mut stack: Vec<SvgState> = vec![SvgState::default()];
    let mut defs_depth = 0usize;
    let mut mask_depth = 0usize;

    for token in tokens {
        match token {
            SvgToken::Close(tag) => {
                if tag == "mask" {
                    mask_depth = mask_depth.saturating_sub(1);
                } else if tag == "defs" || tag == "clippath" {
                    defs_depth = defs_depth.saturating_sub(1);
                } else if (tag == "g" || tag == "svg")
                    && defs_depth == 0
                    && mask_depth == 0
                    && stack.len() > 1
                {
                    stack.pop();
                }
            }
            SvgToken::Open {
                tag,
                mut attrs,
                self_closing,
                text_body,
            } => {
                merge_style_attr(&mut attrs);
                if tag == "svg" {
                    let mut sw = num(&attrs, "width");
                    let mut sh = num(&attrs, "height");
                    let mut root_xf = SvgAffine::identity();
                    if let Some(vb) = attrs.get("viewbox") {
                        let nums: Vec<f32> = vb
                            .split(|c: char| c == ',' || c.is_whitespace())
                            .filter(|s| !s.is_empty())
                            .filter_map(|s| s.parse::<f32>().ok())
                            .collect();
                        if nums.len() >= 4 && nums[2] > 0.0 && nums[3] > 0.0 {
                            if sw <= 0.0 || sh <= 0.0 {
                                sw = nums[2];
                                sh = nums[3];
                            }
                            let sx = sw / nums[2];
                            let sy = sh / nums[3];
                            root_xf = SvgAffine([sx, 0.0, 0.0, sy, -nums[0] * sx, -nums[1] * sy]);
                        }
                    }
                    if sw > 0.0 && sh > 0.0 {
                        doc.width = sw;
                        doc.height = sh;
                        doc.page_mut().width = sw;
                        doc.page_mut().height = sh;
                        explicit_size = true;
                    }
                    if !self_closing {
                        let mut next = stack.last().cloned().unwrap_or_default();
                        next.xf = next.xf.mul(root_xf);
                        stack.push(next);
                    }
                    continue;
                }

                if tag == "defs" || tag == "clippath" {
                    if !self_closing {
                        defs_depth += 1;
                    }
                    continue;
                }

                if tag == "mask" {
                    if !self_closing {
                        mask_depth += 1;
                    }
                    continue;
                }

                if tag == "lineargradient" || tag == "radialgradient" || tag == "stop" {
                    continue;
                }

                if defs_depth > 0 || mask_depth > 0 {
                    continue;
                }

                let mut cur = stack.last().cloned().unwrap_or_default();
                if let Some(tf) = attrs.get("transform") {
                    cur.xf = cur.xf.mul(parse_svg_transform(tf));
                }
                if let Some(fill_raw) = attrs.get("fill") {
                    if let Some(gid) = extract_url_id(fill_raw) {
                        cur.fill_grad_id = Some(gid.to_string());
                        cur.fill_explicit = true;
                    } else {
                        cur.fill = parse_svg_paint(fill_raw);
                        cur.fill_grad_id = None;
                        cur.fill_explicit = true;
                    }
                }
                let mask_grad_id = attrs
                    .get("mask")
                    .and_then(|m| extract_url_id(m))
                    .and_then(|mid| masks.get(mid))
                    .cloned();
                if let Some(stroke_raw) = attrs.get("stroke") {
                    cur.stroke = parse_svg_paint(stroke_raw);
                }
                if attrs.contains_key("stroke-width") {
                    cur.stroke_width = num_or(&attrs, "stroke-width", cur.stroke_width);
                }
                if attrs.contains_key("opacity") {
                    cur.opacity = (cur.opacity * num_or(&attrs, "opacity", 1.0)).clamp(0.0, 1.0);
                }

                if tag == "g" {
                    if !self_closing {
                        stack.push(cur);
                    }
                    continue;
                }

                let xf = cur.xf;
                let fill_col = cur.fill;
                let fill_grad_id = cur.fill_grad_id;
                let stroke_col = cur.stroke;
                let sw = cur.stroke_width.max(0.5);
                let opacity = cur.opacity;

                let mut push_obj = |mut o: Obj| {
                    o.opacity = opacity;
                    // Extract rotation from the transform matrix and set it on the object.
                    // This preserves rotation when importing SVG files with transform="rotate(...)".
                    let rotation = xf.rotation_rad();
                    if rotation.abs() > 0.001 {
                        o.rotation_rad = rotation;
                    }
                    if let Some(mgid) = mask_grad_id.as_ref()
                        && let Some(mgdef) = gradients.get(mgid)
                        && let Some((first_m, last_m)) = mgdef.stops.first().zip(mgdef.stops.last())
                    {
                        let a0 = first_m.1.a() as f32 / 255.0;
                        let a1 = last_m.1.a() as f32 / 255.0;
                        let avg_a = ((a0 + a1) * 0.5).clamp(0.0, 1.0);
                        o.opacity *= avg_a;
                    }
                    if let Some(gid) = fill_grad_id.as_ref()
                        && let Some(gdef) = gradients.get(gid)
                    {
                        let bounds = o.bounds();
                        let mut gfill = gdef.to_gradient_fill(bounds, xf);
                        o.fill = Some(gfill.start);
                        gfill.normalize_stops();
                        if let Shape::Group { children } = &mut o.kind {
                            for child in children.iter_mut() {
                                child.fill = Some(gfill.start);
                                child.gradient = Some(gfill.clone());
                            }
                        }
                        o.gradient = Some(gfill);
                    }
                    if let Some((lo, hi)) = o.bounds() {
                        max_x = max_x.max(lo.x).max(hi.x);
                        max_y = max_y.max(lo.y).max(hi.y);
                    }
                    doc.page_mut().layers[0].objects.push(o);
                };

                match tag.as_str() {
                    "rect" => {
                        let x = num(&attrs, "x");
                        let y = num(&attrs, "y");
                        let w = num(&attrs, "width");
                        let h = num(&attrs, "height");
                        let rx = num(&attrs, "rx").max(num(&attrs, "ry"));
                        let p0 = xf.apply(Vec2::new(x, y));
                        let p1 = xf.apply(Vec2::new(x + w, y + h));
                        let mut o = Obj::new(
                            Shape::Rect {
                                min: p0.min(p1),
                                max: p0.max(p1),
                                corner_radius: rx,
                                filled: fill_col.is_some(),
                            },
                            fill_col,
                            stroke_col,
                        );
                        o.width = sw;
                        push_obj(o);
                    }
                    "ellipse" => {
                        let cx = num(&attrs, "cx");
                        let cy = num(&attrs, "cy");
                        let rx = num(&attrs, "rx");
                        let ry = num(&attrs, "ry");
                        let center = xf.apply(Vec2::new(cx, cy));
                        let edge_x = xf.apply_vec(Vec2::new(rx, 0.0)).length();
                        let edge_y = xf.apply_vec(Vec2::new(0.0, ry)).length();
                        let mut o = Obj::new(
                            Shape::Ellipse {
                                center,
                                radius: Vec2::new(edge_x, edge_y),
                                filled: fill_col.is_some(),
                            },
                            fill_col,
                            stroke_col,
                        );
                        o.width = sw;
                        push_obj(o);
                    }
                    "circle" => {
                        let cx = num(&attrs, "cx");
                        let cy = num(&attrs, "cy");
                        let r = num(&attrs, "r");
                        let center = xf.apply(Vec2::new(cx, cy));
                        let edge_x = xf.apply_vec(Vec2::new(r, 0.0)).length();
                        let edge_y = xf.apply_vec(Vec2::new(0.0, r)).length();
                        let mut o = Obj::new(
                            Shape::Ellipse {
                                center,
                                radius: Vec2::new(edge_x, edge_y),
                                filled: fill_col.is_some(),
                            },
                            fill_col,
                            stroke_col,
                        );
                        o.width = sw;
                        push_obj(o);
                    }
                    "line" => {
                        let x1 = num(&attrs, "x1");
                        let y1 = num(&attrs, "y1");
                        let x2 = num(&attrs, "x2");
                        let y2 = num(&attrs, "y2");
                        let mut o = Obj::new(
                            Shape::Line {
                                a: xf.apply(Vec2::new(x1, y1)),
                                b: xf.apply(Vec2::new(x2, y2)),
                            },
                            None,
                            stroke_col.or(fill_col),
                        );
                        o.width = sw;
                        push_obj(o);
                    }
                    "polygon" | "polyline" => {
                        let pts: Vec<Vec2> = attrs
                            .get("points")
                            .map(|p| parse_points(p))
                            .unwrap_or_default()
                            .into_iter()
                            .map(|p| xf.apply(p))
                            .collect();
                        if !pts.is_empty() {
                            let mut o = Obj::new(
                                Shape::Path {
                                    points: pts,
                                    closed: tag == "polygon",
                                    handles: vec![],
                                },
                                fill_col,
                                stroke_col,
                            );
                            o.width = sw;
                            push_obj(o);
                        }
                    }
                    "path" => {
                        if let Some(d) = attrs.get("d") {
                            let subpaths = parse_svg_path_data(d);
                            let mut objs: Vec<Obj> = Vec::new();
                            for (pts, handles, closed) in subpaths {
                                if pts.len() < 2 {
                                    continue;
                                }
                                let tpts: Vec<Vec2> =
                                    pts.into_iter().map(|p| xf.apply(p)).collect();
                                let thandles: Vec<crate::doc::PathHandles> = handles
                                    .into_iter()
                                    .map(|h| crate::doc::PathHandles {
                                        incoming: xf.apply_vec(h.incoming),
                                        outgoing: xf.apply_vec(h.outgoing),
                                    })
                                    .collect();
                                let mut o = Obj::new(
                                    Shape::Path {
                                        points: tpts,
                                        closed,
                                        handles: thandles,
                                    },
                                    fill_col,
                                    stroke_col,
                                );
                                o.width = sw;
                                o.opacity = opacity;
                                objs.push(o);
                            }
                            if objs.len() == 1 {
                                if let Some(single) = objs.into_iter().next() {
                                    push_obj(single);
                                }
                            } else if objs.len() > 1 {
                                let mut grp = Obj::new(Shape::Group { children: objs }, None, None);
                                grp.name = attrs
                                    .get("id")
                                    .cloned()
                                    .unwrap_or_else(|| "Compound Path".to_string());
                                push_obj(grp);
                            }
                        }
                    }
                    "text" => {
                        let content = text_body.trim();
                        if !content.is_empty() {
                            let x = num(&attrs, "x");
                            let y = num(&attrs, "y");
                            let size = num_or(&attrs, "font-size", 24.0).max(6.0);
                            let mut o = Obj::new(
                                Shape::Text {
                                    at: xf.apply(Vec2::new(x, y)),
                                    text: content.to_string(),
                                    size,
                                    bold: attrs
                                        .get("font-weight")
                                        .is_some_and(|w| w == "bold" || w == "700"),
                                    italic: attrs.get("font-style").is_some_and(|s| s == "italic"),
                                    font_family: attrs
                                        .get("font-family")
                                        .cloned()
                                        .unwrap_or_else(|| "Sans-Serif".to_string()),
                                },
                                fill_col.or(Some(Color32::BLACK)),
                                stroke_col,
                            );
                            o.width = sw;
                            push_obj(o);
                        }
                    }
                    _ => {}
                }
            }
        }
    }
    if !explicit_size && max_x > 0.0 && max_y > 0.0 {
        doc.width = max_x.ceil().max(64.0);
        doc.height = max_y.ceil().max(64.0);
        doc.page_mut().width = doc.width;
        doc.page_mut().height = doc.height;
    }
    doc.page_mut().sync_state();
    doc
}

enum SvgToken {
    Open {
        tag: String,
        attrs: std::collections::HashMap<String, String>,
        self_closing: bool,
        text_body: String,
    },
    Close(String),
}

fn svg_tokens(text: &str) -> Vec<SvgToken> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'<' {
            if text[i..].starts_with("<!--") {
                i = match text[i..].find("-->") {
                    Some(end) => i + end + 3,
                    None => break,
                };
                continue;
            }
            let end = match text[i..].find('>') {
                Some(e) => i + e,
                None => break,
            };
            let raw_chunk = text[i + 1..end].trim();
            i = end + 1;
            if raw_chunk.is_empty() || raw_chunk.starts_with('?') || raw_chunk.starts_with('!') {
                continue;
            }
            if let Some(rest) = raw_chunk.strip_prefix('/') {
                let name: String = rest
                    .trim()
                    .chars()
                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':')
                    .collect();
                if !name.is_empty() {
                    out.push(SvgToken::Close(name.to_ascii_lowercase()));
                }
                continue;
            }
            let self_closing = raw_chunk.ends_with('/');
            let chunk = raw_chunk.trim_end_matches('/').trim();
            let name: String = chunk
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '-' || *c == ':')
                .collect();
            if name.is_empty() {
                continue;
            }
            let tag = name.to_ascii_lowercase();
            let mut text_body = String::new();
            if tag == "text"
                && !self_closing
                && let Some(close_rel) = text[i..].find("</")
            {
                text_body = text[i..i + close_rel].to_string();
            }
            out.push(SvgToken::Open {
                tag,
                attrs: parse_attrs(chunk),
                self_closing,
                text_body,
            });
        } else {
            i += 1;
        }
    }
    out
}

fn merge_style_attr(attrs: &mut std::collections::HashMap<String, String>) {
    let Some(style) = attrs.get("style").cloned() else {
        return;
    };
    for decl in style.split(';') {
        if let Some((k, v)) = decl.split_once(':') {
            let key = k.trim().to_ascii_lowercase();
            let val = v.trim().to_string();
            if !key.is_empty() && !attrs.contains_key(&key) {
                attrs.insert(key, val);
            }
        }
    }
}

fn parse_svg_paint(raw: &str) -> Option<Color32> {
    let s = raw.trim();
    if s.is_empty() || s.eq_ignore_ascii_case("none") || s.eq_ignore_ascii_case("transparent") {
        return None;
    }
    if let Some(hex) = crate::colors::from_hex(s) {
        return Some(hex);
    }
    if let Some(rest) = s.strip_prefix('#')
        && rest.len() == 3
    {
        let b = rest.as_bytes();
        let hex6 = format!(
            "#{}{}{}{}{}{}",
            b[0] as char, b[0] as char, b[1] as char, b[1] as char, b[2] as char, b[2] as char
        );
        return crate::colors::from_hex(&hex6);
    }
    if let Some(inner) = s
        .strip_prefix("rgb(")
        .or_else(|| s.strip_prefix("rgba("))
        .and_then(|r| r.strip_suffix(')'))
    {
        let parts: Vec<f32> = inner
            .split(',')
            .filter_map(|p| p.trim().parse::<f32>().ok())
            .collect();
        if parts.len() >= 3 {
            let a = parts
                .get(3)
                .map(|a| (a.clamp(0.0, 1.0) * 255.0).round() as u8)
                .unwrap_or(255);
            return Some(Color32::from_rgba_unmultiplied(
                parts[0].clamp(0.0, 255.0) as u8,
                parts[1].clamp(0.0, 255.0) as u8,
                parts[2].clamp(0.0, 255.0) as u8,
                a,
            ));
        }
    }
    match s.to_ascii_lowercase().as_str() {
        "black" => Some(Color32::BLACK),
        "white" => Some(Color32::WHITE),
        "red" => Some(Color32::from_rgb(255, 0, 0)),
        "green" => Some(Color32::from_rgb(0, 128, 0)),
        "lime" => Some(Color32::from_rgb(0, 255, 0)),
        "blue" => Some(Color32::from_rgb(0, 0, 255)),
        "yellow" => Some(Color32::from_rgb(255, 255, 0)),
        "cyan" | "aqua" => Some(Color32::from_rgb(0, 255, 255)),
        "magenta" | "fuchsia" => Some(Color32::from_rgb(255, 0, 255)),
        "orange" => Some(Color32::from_rgb(255, 165, 0)),
        "purple" => Some(Color32::from_rgb(128, 0, 128)),
        "pink" => Some(Color32::from_rgb(255, 192, 203)),
        "gray" | "grey" => Some(Color32::from_rgb(128, 128, 128)),
        "silver" => Some(Color32::from_rgb(192, 192, 192)),
        "navy" => Some(Color32::from_rgb(0, 0, 128)),
        "teal" => Some(Color32::from_rgb(0, 128, 128)),
        "maroon" => Some(Color32::from_rgb(128, 0, 0)),
        "olive" => Some(Color32::from_rgb(128, 128, 0)),
        _ => None,
    }
}

fn parse_svg_transform(raw: &str) -> SvgAffine {
    let mut out = SvgAffine::identity();
    let mut rest = raw.trim();
    while let Some(open) = rest.find('(') {
        let name = rest[..open].trim().to_ascii_lowercase();
        let Some(close) = rest[open + 1..].find(')') else {
            break;
        };
        let args_str = &rest[open + 1..open + 1 + close];
        let args: Vec<f32> = args_str
            .split(|c: char| c == ',' || c.is_whitespace())
            .filter(|s| !s.is_empty())
            .filter_map(|s| s.parse::<f32>().ok())
            .collect();
        let step = match name.as_str() {
            "translate" if !args.is_empty() => SvgAffine([
                1.0,
                0.0,
                0.0,
                1.0,
                args[0],
                args.get(1).copied().unwrap_or(0.0),
            ]),
            "scale" if !args.is_empty() => {
                let sx = args[0];
                let sy = args.get(1).copied().unwrap_or(sx);
                SvgAffine([sx, 0.0, 0.0, sy, 0.0, 0.0])
            }
            "rotate" if !args.is_empty() => {
                let rad = args[0].to_radians();
                let (s, c) = rad.sin_cos();
                if args.len() >= 3 {
                    let cx = args[1];
                    let cy = args[2];
                    SvgAffine([1.0, 0.0, 0.0, 1.0, cx, cy])
                        .mul(SvgAffine([c, s, -s, c, 0.0, 0.0]))
                        .mul(SvgAffine([1.0, 0.0, 0.0, 1.0, -cx, -cy]))
                } else {
                    SvgAffine([c, s, -s, c, 0.0, 0.0])
                }
            }
            "matrix" if args.len() >= 6 => {
                SvgAffine([args[0], args[1], args[2], args[3], args[4], args[5]])
            }
            _ => SvgAffine::identity(),
        };
        out = out.mul(step);
        rest = rest[open + 1 + close + 1..].trim_start();
    }
    out
}

fn parse_attrs(chunk: &str) -> std::collections::HashMap<String, String> {
    let mut map = std::collections::HashMap::new();
    let bytes = chunk.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'=' {
            let mut key_end = i;
            while key_end > 0 && (bytes[key_end - 1] as char).is_whitespace() {
                key_end -= 1;
            }
            let key_start = key_end
                - chunk[..key_end]
                    .char_indices()
                    .rev()
                    .take_while(|(_, c)| c.is_ascii_alphanumeric() || *c == '-' || *c == ':')
                    .count();
            let key = chunk[key_start..key_end].to_ascii_lowercase();
            let mut value = String::new();
            let mut j = i + 1;
            while j < bytes.len() && (bytes[j] as char).is_whitespace() {
                j += 1;
            }
            if j < bytes.len() && (bytes[j] == b'"' || bytes[j] == b'\'') {
                let quote = bytes[j];
                j += 1;
                while j < bytes.len() && bytes[j] != quote {
                    value.push(bytes[j] as char);
                    j += 1;
                }
            }
            if !key.is_empty() {
                map.insert(key, value);
            }
            i = j;
        } else {
            i += 1;
        }
    }
    map
}
fn num(attrs: &std::collections::HashMap<String, String>, key: &str) -> f32 {
    num_or(attrs, key, 0.0)
}

fn num_or(attrs: &std::collections::HashMap<String, String>, key: &str, default: f32) -> f32 {
    attrs
        .get(key)
        .and_then(|v| v.trim().trim_end_matches("px").parse::<f32>().ok())
        .unwrap_or(default)
}

fn parse_points(text: &str) -> Vec<Vec2> {
    let numbers: Vec<f32> = text
        .split(|c: char| c == ',' || c.is_whitespace())
        .filter(|s| !s.is_empty())
        .filter_map(|s| s.parse::<f32>().ok())
        .collect();
    numbers
        .as_chunks::<2>()
        .0
        .iter()
        .map(|c| Vec2::new(c[0], c[1]))
        .collect()
}

#[cfg(test)]
mod firecraft_gradient_metadata_tests {
    use super::*;

    #[test]
    fn svg_tokenizer_preserves_firecraft_ramp_attributes() {
        let tokens = svg_tokens(
            r#"<linearGradient id="r" data-firecraft-color-stops="0.000000,1,2,3,4;1.000000,5,6,7,8" data-firecraft-opacity-stops="0.000000,0.250000;1.000000,0.750000"></linearGradient>"#,
        );
        let attrs = tokens
            .iter()
            .find_map(|token| match token {
                SvgToken::Open { tag, attrs, .. } if tag == "lineargradient" => Some(attrs),
                _ => None,
            })
            .expect("gradient token");
        assert_eq!(
            parse_firecraft_color_stops(
                attrs
                    .get("data-firecraft-color-stops")
                    .expect("private color ramp attribute")
            )
            .expect("valid private color ramp")[0],
            (0.0, Color32::from_rgba_unmultiplied(1, 2, 3, 4))
        );
        assert_eq!(
            parse_firecraft_opacity_stops(
                attrs
                    .get("data-firecraft-opacity-stops")
                    .expect("private opacity ramp attribute")
            )
            .expect("valid private opacity ramp")[1],
            (1.0, 0.75)
        );
    }
}

#[cfg(test)]
mod svg_rotation_tests {
    use super::*;

    #[test]
    fn svg_import_preserves_rotation_from_transform() {
        let svg = r#"<?xml version="1.0"?>
<svg width="200" height="200" xmlns="http://www.w3.org/2000/svg">
  <rect x="50" y="50" width="100" height="50" transform="rotate(45 100 75)" fill="red"/>
</svg>"#;
        let doc = parse_svg_str(svg);
        let obj = &doc.page().layers[0].objects[0];
        // 45 degrees = π/4 radians ≈ 0.785
        assert!(
            (obj.rotation_rad - std::f32::consts::FRAC_PI_4).abs() < 0.01,
            "rotation should be ~45°, got {}°",
            obj.rotation_rad.to_degrees()
        );
    }

    #[test]
    fn svg_import_preserves_90_degree_rotation() {
        let svg = r#"<?xml version="1.0"?>
<svg width="200" height="200" xmlns="http://www.w3.org/2000/svg">
  <rect x="50" y="50" width="100" height="50" transform="rotate(90 100 75)" fill="blue"/>
</svg>"#;
        let doc = parse_svg_str(svg);
        let obj = &doc.page().layers[0].objects[0];
        // 90 degrees = π/2 radians ≈ 1.571
        assert!(
            (obj.rotation_rad - std::f32::consts::FRAC_PI_2).abs() < 0.01,
            "rotation should be ~90°, got {}°",
            obj.rotation_rad.to_degrees()
        );
    }

    #[test]
    fn svg_import_without_rotation_has_zero_rotation() {
        let svg = r#"<?xml version="1.0"?>
<svg width="200" height="200" xmlns="http://www.w3.org/2000/svg">
  <rect x="50" y="50" width="100" height="50" fill="green"/>
</svg>"#;
        let doc = parse_svg_str(svg);
        let obj = &doc.page().layers[0].objects[0];
        assert!(
            obj.rotation_rad.abs() < 0.001,
            "rotation should be ~0°, got {}°",
            obj.rotation_rad.to_degrees()
        );
    }
}
