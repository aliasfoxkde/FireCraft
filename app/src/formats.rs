//! Opening and saving files.
//!
//! Raster formats go through the `image` crate (PNG, JPEG, GIF, WebP, TIFF, BMP, ICO).
//! SVG and HTML5 (+ CSS/Slices/Hotspots) are generated natively so vectors and web overlays stay editable.

use crate::doc::{Document, GradientFill, LiveEffect, Obj, Shape};
use eframe::egui::{Color32, Vec2};
use std::path::Path;

#[path = "formats/fw_adapter.rs"]
pub mod fw_adapter;
#[path = "formats/raster_effects.rs"]
mod raster_effects;
#[path = "formats/raster_shapes.rs"]
mod raster_shapes;
#[path = "formats/svg_paths.rs"]
mod svg_paths;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Format {
    Png,
    Jpeg,
    Gif,
    WebP,
    Tiff,
    Bmp,
    Ico,
    Svg,
    Html,
    Mp4,
    Webm,
    Avif,
    Heic,
    Psd,
    Ai,
}

impl Format {
    /// Resolves a filename extension for an actual output operation.
    ///
    /// `from_path` intentionally defaults to PNG for UI display when a filename is empty. A save
    /// operation must not inherit that fallback, because an unknown extension would otherwise
    /// silently write PNG data under a misleading filename.
    pub fn from_output_path(path: &Path) -> Result<Format, String> {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        let format = match ext.as_str() {
            "png" => Format::Png,
            "jpg" | "jpeg" | "jpe" => Format::Jpeg,
            "gif" => Format::Gif,
            "webp" => Format::WebP,
            "tif" | "tiff" => Format::Tiff,
            "bmp" => Format::Bmp,
            "ico" => Format::Ico,
            "svg" => Format::Svg,
            "html" | "htm" => Format::Html,
            "mp4" | "mpeg" | "mpg" => Format::Mp4,
            "webm" => Format::Webm,
            "avif" | "avifs" => Format::Avif,
            "heic" | "heif" => Format::Heic,
            "psd" | "psb" => Format::Psd,
            "ai" => Format::Ai,
            _ => return Err(format!("Unsupported output extension: .{ext}")),
        };
        Ok(format)
    }

    pub fn from_path(path: &Path) -> Format {
        let ext = path
            .extension()
            .and_then(|e| e.to_str())
            .unwrap_or("")
            .to_ascii_lowercase();
        match ext.as_str() {
            "png" => Format::Png,
            "jpg" | "jpeg" | "jpe" => Format::Jpeg,
            "gif" => Format::Gif,
            "webp" => Format::WebP,
            "tif" | "tiff" => Format::Tiff,
            "bmp" => Format::Bmp,
            "ico" => Format::Ico,
            "svg" => Format::Svg,
            "html" | "htm" => Format::Html,
            "mp4" | "mpeg" | "mpg" => Format::Mp4,
            "webm" => Format::Webm,
            "avif" | "avifs" => Format::Avif,
            "heic" | "heif" => Format::Heic,
            "psd" | "psb" => Format::Psd,
            "ai" => Format::Ai,
            _ => Format::Png,
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Format::Png => "PNG",
            Format::Jpeg => "JPEG",
            Format::Gif => "GIF",
            Format::WebP => "WebP",
            Format::Tiff => "TIFF",
            Format::Bmp => "BMP",
            Format::Ico => "ICO",
            Format::Svg => "SVG",
            Format::Html => "HTML5",
            Format::Mp4 => "MP4",
            Format::Webm => "WebM",
            Format::Avif => "AVIF",
            Format::Heic => "HEIC",
            Format::Psd => "PSD",
            Format::Ai => "AI",
        }
    }

    /// Human-readable description of what the extension is best used for.
    pub fn purpose(self) -> &'static str {
        match self {
            Format::Png => {
                "PNG (.fw.png / .png) — lossless raster; .fw.png keeps live layers & pages"
            }
            Format::Jpeg => "JPEG (.jpg) — compressed photo raster (flattened, opaque)",
            Format::Gif => "GIF (.gif) — 256-color indexed web & animated raster",
            Format::WebP => "WebP (.webp) — modern web raster with transparency",
            Format::Tiff => "TIFF (.tiff) — lossless print & archival raster",
            Format::Bmp => "BMP (.bmp) — uncompressed Windows bitmap",
            Format::Ico => "ICO (.ico) — Windows app icon (auto-scaled ≤256×256)",
            Format::Svg => "SVG (.svg) — resolution-independent vector artwork",
            Format::Html => "HTML5 (.html) — exported web slices, links & table/CSS layout",
            Format::Mp4 => "MP4 (.mp4) — H.264/MPEG-4 animation export across page states",
            Format::Webm => "WebM (.webm) — VP9 animation export across page states",
            Format::Avif => "AVIF (.avif) — modern compressed image (decode roadmap)",
            Format::Heic => "HEIC (.heic) — Apple photo container (import)",
            Format::Psd => "PSD (.psd) — Photoshop layered document (import)",
            Format::Ai => "AI (.ai) — Adobe Illustrator vector/PDF (import)",
        }
    }

    pub fn extension(self) -> &'static str {
        match self {
            Format::Png => "png",
            Format::Jpeg => "jpg",
            Format::Gif => "gif",
            Format::WebP => "webp",
            Format::Tiff => "tiff",
            Format::Bmp => "bmp",
            Format::Ico => "ico",
            Format::Svg => "svg",
            Format::Html => "html",
            Format::Mp4 => "mp4",
            Format::Webm => "webm",
            Format::Avif => "avif",
            Format::Heic => "heic",
            Format::Psd => "psd",
            Format::Ai => "ai",
        }
    }

    pub fn writeable(self) -> bool {
        #[cfg(target_arch = "wasm32")]
        {
            !matches!(
                self,
                Format::Mp4 | Format::Webm | Format::Avif | Format::Heic | Format::Psd | Format::Ai
            )
        }
        #[cfg(not(target_arch = "wasm32"))]
        {
            !matches!(self, Format::Avif | Format::Heic | Format::Psd | Format::Ai)
        }
    }
    /// Formats the editor can actually encode, in dialog display order.
    pub const WRITEABLE: &'static [Format] = &[
        Format::Png,
        Format::Jpeg,
        Format::Gif,
        Format::WebP,
        Format::Tiff,
        Format::Bmp,
        Format::Ico,
        Format::Svg,
        Format::Html,
        #[cfg(not(target_arch = "wasm32"))]
        Format::Mp4,
        #[cfg(not(target_arch = "wasm32"))]
        Format::Webm,
    ];
}

pub fn open(path: &Path) -> Result<Document, String> {
    if Format::from_path(path) == Format::Svg {
        return open_svg(path);
    }
    let bytes = std::fs::read(path).map_err(|e| format!("Could not read the file: {e}"))?;
    open_bytes(path, &bytes)
}

/// Opens an image or FireCraft document supplied by a host, such as the browser file picker.
pub fn open_bytes(name: &Path, bytes: &[u8]) -> Result<Document, String> {
    let format = Format::from_path(name);
    match format {
        Format::Svg => {
            let text = std::str::from_utf8(bytes)
                .map_err(|e| format!("Could not read the SVG text: {e}"))?;
            let mut doc = parse_svg_str(text);
            doc.name = name
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("Vector.svg")
                .to_string();
            doc.file_path = None;
            doc.dirty = false;
            Ok(doc)
        }
        Format::Mp4 | Format::Webm | Format::Avif | Format::Heic | Format::Psd | Format::Ai => {
            Err(format!(
                "{} files need a format bridge decoder. Export to PNG or SVG from the source application and open that instead.",
                format.label()
            ))
        }
        _ => {
            let mut doc = open_raster_bytes(name, bytes)?;
            doc.file_path = None;
            Ok(doc)
        }
    }
}

fn open_raster_bytes(path: &Path, bytes: &[u8]) -> Result<Document, String> {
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
    match fw_adapter::detect_format(path, bytes) {
        fw_adapter::DetectedFormat::FireCraftJsonPng => {
            if let Some(payload) = extract_firecraft_payload(bytes)
                && let Ok(mut doc) = serde_json::from_slice::<Document>(&payload)
            {
                fw_adapter::validate_document_bounds(&doc)?;
                doc.file_path = Some(path.to_path_buf());
                doc.dirty = false;
                doc.name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or(&doc.name)
                    .to_string();
                doc.current_page = doc.current_page.min(doc.pages.len().saturating_sub(1));
                return Ok(doc);
            }
        }
        fw_adapter::DetectedFormat::NativeFireworksPng => {
            return fw_adapter::open_fireworks_bytes(path, bytes);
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
    let img =
        image::load_from_memory(bytes).map_err(|e| format!("Could not read the image: {e}"))?;
    let rgba = img.to_rgba8();
    let (w, h) = rgba.dimensions();
    let mut doc = Document::new(w as f32, h as f32);
    let name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Imported")
        .to_string();
    doc.name = name;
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
}

#[derive(Clone)]
struct SvgState {
    xf: SvgAffine,
    fill: Option<Color32>,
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
            fill_explicit: false,
            stroke: None,
            stroke_width: 1.0,
            opacity: 1.0,
        }
    }
}

pub fn parse_svg_str(text: &str) -> Document {
    let mut doc = Document::new(800.0, 600.0);
    let mut explicit_size = false;
    let mut max_x = 0.0f32;
    let mut max_y = 0.0f32;
    let mut stack: Vec<SvgState> = vec![SvgState::default()];

    for token in svg_tokens(text) {
        match token {
            SvgToken::Close(tag) => {
                if (tag == "g" || tag == "svg") && stack.len() > 1 {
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

                if matches!(
                    tag.as_str(),
                    "defs" | "lineargradient" | "radialgradient" | "clippath" | "mask"
                ) {
                    if !self_closing {
                        stack.push(stack.last().cloned().unwrap_or_default());
                    }
                    continue;
                }

                let mut cur = stack.last().cloned().unwrap_or_default();
                if let Some(tf) = attrs.get("transform") {
                    cur.xf = cur.xf.mul(parse_svg_transform(tf));
                }
                if let Some(fill_raw) = attrs.get("fill") {
                    cur.fill = parse_svg_paint(fill_raw);
                    cur.fill_explicit = true;
                }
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
                let stroke_col = cur.stroke;
                let sw = cur.stroke_width.max(0.5);
                let opacity = cur.opacity;

                let mut push_obj = |mut o: Obj| {
                    o.opacity = opacity;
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

fn parse_svg_path_data(d: &str) -> Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>, bool)> {
    struct PathScanner<'a> {
        bytes: &'a [u8],
        pos: usize,
    }
    impl<'a> PathScanner<'a> {
        fn skip_sep(&mut self) {
            while self.pos < self.bytes.len()
                && (self.bytes[self.pos].is_ascii_whitespace() || self.bytes[self.pos] == b',')
            {
                self.pos += 1;
            }
        }
        fn peek_cmd(&mut self) -> Option<char> {
            self.skip_sep();
            if self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_alphabetic() {
                Some(self.bytes[self.pos] as char)
            } else {
                None
            }
        }
        fn next_num(&mut self) -> Option<f32> {
            self.skip_sep();
            let start = self.pos;
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'+' || self.bytes[self.pos] == b'-')
            {
                self.pos += 1;
            }
            let mut saw_digit = false;
            let mut saw_dot = false;
            while self.pos < self.bytes.len() {
                let b = self.bytes[self.pos];
                if b.is_ascii_digit() {
                    saw_digit = true;
                    self.pos += 1;
                } else if b == b'.' && !saw_dot {
                    saw_dot = true;
                    self.pos += 1;
                } else {
                    break;
                }
            }
            if !saw_digit {
                self.pos = start;
                return None;
            }
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'e' || self.bytes[self.pos] == b'E')
            {
                let exp_save = self.pos;
                self.pos += 1;
                if self.pos < self.bytes.len()
                    && (self.bytes[self.pos] == b'+' || self.bytes[self.pos] == b'-')
                {
                    self.pos += 1;
                }
                let mut exp_digits = false;
                while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
                    exp_digits = true;
                    self.pos += 1;
                }
                if !exp_digits {
                    self.pos = exp_save;
                }
            }
            std::str::from_utf8(&self.bytes[start..self.pos])
                .ok()
                .and_then(|s| s.parse::<f32>().ok())
        }
        fn next_flag(&mut self) -> Option<bool> {
            self.skip_sep();
            if self.pos < self.bytes.len()
                && (self.bytes[self.pos] == b'0' || self.bytes[self.pos] == b'1')
            {
                let v = self.bytes[self.pos] == b'1';
                self.pos += 1;
                Some(v)
            } else {
                None
            }
        }
    }

    let mut scanner = PathScanner {
        bytes: d.as_bytes(),
        pos: 0,
    };
    let mut subpaths: Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>, bool)> = Vec::new();
    let mut pts: Vec<Vec2> = Vec::new();
    let mut handles: Vec<crate::doc::PathHandles> = Vec::new();
    let mut cur = Vec2::ZERO;
    let mut start = Vec2::ZERO;
    let mut prev_cubic_ctrl: Option<Vec2> = None;
    let mut prev_quad_ctrl: Option<Vec2> = None;
    let mut cmd = ' ';

    let flush_subpath =
        |pts: &mut Vec<Vec2>,
         handles: &mut Vec<crate::doc::PathHandles>,
         closed: bool,
         subpaths: &mut Vec<(Vec<Vec2>, Vec<crate::doc::PathHandles>, bool)>| {
            if pts.len() >= 2 {
                subpaths.push((std::mem::take(pts), std::mem::take(handles), closed));
            } else {
                pts.clear();
                handles.clear();
            }
        };

    loop {
        if let Some(c) = scanner.peek_cmd() {
            scanner.pos += 1;
            cmd = c;
            if matches!(cmd, 'Z' | 'z') {
                flush_subpath(&mut pts, &mut handles, true, &mut subpaths);
                cur = start;
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
                continue;
            }
        } else if matches!(cmd, ' ' | 'Z' | 'z') {
            break;
        }

        let rel = cmd.is_ascii_lowercase();
        let base = if rel { cur } else { Vec2::ZERO };
        match cmd {
            'M' | 'm' => {
                let (Some(x), Some(y)) = (scanner.next_num(), scanner.next_num()) else {
                    break;
                };
                flush_subpath(&mut pts, &mut handles, false, &mut subpaths);
                cur = base + Vec2::new(x, y);
                start = cur;
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
                cmd = if rel { 'l' } else { 'L' };
            }
            'L' | 'l' => {
                let (Some(x), Some(y)) = (scanner.next_num(), scanner.next_num()) else {
                    break;
                };
                cur = base + Vec2::new(x, y);
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            'H' | 'h' => {
                let Some(x) = scanner.next_num() else {
                    break;
                };
                cur.x = if rel { cur.x + x } else { x };
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            'V' | 'v' => {
                let Some(y) = scanner.next_num() else {
                    break;
                };
                cur.y = if rel { cur.y + y } else { y };
                pts.push(cur);
                handles.push(crate::doc::PathHandles::default());
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            'C' | 'c' => {
                let (Some(x1), Some(y1), Some(x2), Some(y2), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let c1 = base + Vec2::new(x1, y1);
                let c2 = base + Vec2::new(x2, y2);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = c1 - cur;
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: c2 - end,
                    outgoing: Vec2::ZERO,
                });
                prev_cubic_ctrl = Some(c2);
                prev_quad_ctrl = None;
                cur = end;
            }
            'S' | 's' => {
                let (Some(x2), Some(y2), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let c1 = prev_cubic_ctrl.map_or(cur, |pc| cur * 2.0 - pc);
                let c2 = base + Vec2::new(x2, y2);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = c1 - cur;
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: c2 - end,
                    outgoing: Vec2::ZERO,
                });
                prev_cubic_ctrl = Some(c2);
                prev_quad_ctrl = None;
                cur = end;
            }
            'Q' | 'q' => {
                let (Some(qx), Some(qy), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let q = base + Vec2::new(qx, qy);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = (q - cur) * (2.0 / 3.0);
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: (q - end) * (2.0 / 3.0),
                    outgoing: Vec2::ZERO,
                });
                prev_quad_ctrl = Some(q);
                prev_cubic_ctrl = None;
                cur = end;
            }
            'T' | 't' => {
                let (Some(x), Some(y)) = (scanner.next_num(), scanner.next_num()) else {
                    break;
                };
                let q = prev_quad_ctrl.map_or(cur, |pq| cur * 2.0 - pq);
                let end = base + Vec2::new(x, y);
                if let Some(last_h) = handles.last_mut() {
                    last_h.outgoing = (q - cur) * (2.0 / 3.0);
                }
                pts.push(end);
                handles.push(crate::doc::PathHandles {
                    incoming: (q - end) * (2.0 / 3.0),
                    outgoing: Vec2::ZERO,
                });
                prev_quad_ctrl = Some(q);
                prev_cubic_ctrl = None;
                cur = end;
            }
            'A' | 'a' => {
                let (Some(rx), Some(ry), Some(_rot), Some(large), Some(sweep), Some(x), Some(y)) = (
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_num(),
                    scanner.next_flag(),
                    scanner.next_flag(),
                    scanner.next_num(),
                    scanner.next_num(),
                ) else {
                    break;
                };
                let end = base + Vec2::new(x, y);
                let steps = 8usize;
                let mid_chord = (cur + end) * 0.5;
                let dir = end - cur;
                let perp = Vec2::new(-dir.y, dir.x).normalized();
                let sag = (rx.max(ry) * 0.25).min(dir.length() * 0.5);
                let sign = if large ^ sweep { -1.0 } else { 1.0 };
                let ctrl = mid_chord + perp * sag * sign;
                for s in 1..=steps {
                    let t = s as f32 / steps as f32;
                    let omt = 1.0 - t;
                    let p = cur * (omt * omt) + ctrl * (2.0 * omt * t) + end * (t * t);
                    pts.push(p);
                    handles.push(crate::doc::PathHandles::default());
                }
                cur = end;
                prev_cubic_ctrl = None;
                prev_quad_ctrl = None;
            }
            _ => break,
        }
    }
    flush_subpath(&mut pts, &mut handles, false, &mut subpaths);
    subpaths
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

/// Writes the document's objects as SVG.
pub fn export_svg(doc: &Document) -> String {
    let page = doc.page();
    let mut out = String::new();
    out.push_str(&format!(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"{}\" height=\"{}\" viewBox=\"0 0 {} {}\">\n",
        page.width, page.height, page.width, page.height
    ));
    if !page.transparent_bg {
        out.push_str(&format!(
            "  <rect width=\"100%\" height=\"100%\" fill=\"{}\"/>\n",
            crate::colors::hex_of(page.bg_color)
        ));
    }
    let mut next_svg_id = 0;
    for layer in &page.layers {
        if !layer.visible || layer.is_web_layer {
            continue;
        }
        out.push_str(&format!(
            "  <g id=\"{}\" opacity=\"{:.2}\">\n",
            layer.name.replace('"', ""),
            layer.opacity.clamp(0.0, 1.0)
        ));
        for obj in &layer.objects {
            if !obj.visible {
                continue;
            }
            out.push_str("    ");
            out.push_str(&obj_to_svg(obj, &mut next_svg_id));
            out.push('\n');
        }
        out.push_str("  </g>\n");
    }
    out.push_str("</svg>\n");
    out
}

fn object_gradient_svg(obj: &Obj, idx: usize) -> Option<(String, String)> {
    let gradient = obj.gradient?;
    if !matches!(
        &obj.kind,
        Shape::Rect { .. }
            | Shape::Ellipse { .. }
            | Shape::Polygon { .. }
            | Shape::Path { closed: true, .. }
            | Shape::Text { .. }
    ) {
        return None;
    }
    let (lo, hi) = obj.bounds()?;
    let size = hi - lo;
    let start = Vec2::new(
        lo.x + size.x * gradient.start_pos.x,
        lo.y + size.y * gradient.start_pos.y,
    );
    let end = Vec2::new(
        lo.x + size.x * gradient.end_pos.x,
        lo.y + size.y * gradient.end_pos.y,
    );
    let id = format!("obj_grad_{idx}");
    let (x1, y1, x2, y2, start_color, end_color) = if (end - start).length_sq() <= 1.0e-12 {
        let color = gradient.start.lerp_to_gamma(gradient.end, 0.5);
        (lo.x, lo.y, lo.x, hi.y, color, color)
    } else {
        (start.x, start.y, end.x, end.y, gradient.start, gradient.end)
    };
    let defs = format!(
        r#"<defs><linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{x1}" y1="{y1}" x2="{x2}" y2="{y2}"><stop offset="0%" stop-color="{}"/><stop offset="100%" stop-color="{}"/></linearGradient></defs>"#,
        crate::colors::hex_of(start_color),
        crate::colors::hex_of(end_color)
    );
    Some((defs, format!("url(#{id})")))
}

fn obj_to_svg(obj: &Obj, next_id: &mut usize) -> String {
    let idx = *next_id;
    *next_id += 1;
    let fallback_fill = obj
        .fill
        .map(crate::colors::hex_of)
        .unwrap_or_else(|| "none".to_string());
    let (gradient_defs, fill) =
        object_gradient_svg(obj, idx).unwrap_or_else(|| (String::new(), fallback_fill));
    let stroke = obj
        .stroke
        .map(crate::colors::hex_of)
        .unwrap_or_else(|| "none".to_string());
    let width = obj.width.max(0.1);
    let op = obj.opacity.clamp(0.0, 1.0);
    let shape_svg = match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            let rx_attr = if *corner_radius > 0.0 {
                format!(" rx=\"{corner_radius}\" ry=\"{corner_radius}\"")
            } else {
                String::new()
            };
            format!(
                "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\"{} fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
                lo.x,
                lo.y,
                (hi.x - lo.x).max(0.0),
                (hi.y - lo.y).max(0.0),
                rx_attr,
                fill,
                stroke,
                width,
                op
            )
        }
        Shape::Ellipse { center, radius, .. } => format!(
            "<ellipse cx=\"{}\" cy=\"{}\" rx=\"{}\" ry=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
            center.x,
            center.y,
            radius.x.abs(),
            radius.y.abs(),
            fill,
            stroke,
            width,
            op
        ),
        Shape::Line { a, b } => format!(
            "<line x1=\"{}\" y1=\"{}\" x2=\"{}\" y2=\"{}\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
            a.x, a.y, b.x, b.y, stroke, width, op
        ),
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<String> =
                Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad)
                    .iter()
                    .map(|p| format!("{:.1},{:.1}", p.x, p.y))
                    .collect();
            format!(
                "<polygon points=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
                pts.join(" "),
                fill,
                stroke,
                width,
                op
            )
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let fill_attr = if *closed { fill.as_str() } else { "none" };
            let has_curve = handles.iter().any(|handle| {
                handle.incoming.length_sq() > f32::EPSILON
                    || handle.outgoing.length_sq() > f32::EPSILON
            });
            if has_curve {
                format!(
                    "<path d=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
                    svg_paths::path_svg_data(points, handles, *closed),
                    fill_attr,
                    stroke,
                    width,
                    op
                )
            } else {
                let pts: Vec<String> = points.iter().map(|p| format!("{},{}", p.x, p.y)).collect();
                let tag = if *closed { "polygon" } else { "polyline" };
                format!(
                    "<{} points=\"{}\" fill=\"{}\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
                    tag,
                    pts.join(" "),
                    fill_attr,
                    stroke,
                    width,
                    op
                )
            }
        }
        Shape::Text {
            at,
            text,
            size,
            bold,
            italic,
            font_family,
        } => {
            let weight = if *bold { "bold" } else { "normal" };
            let style = if *italic { "italic" } else { "normal" };
            format!(
                "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" font-style=\"{}\" fill=\"{}\" opacity=\"{:.2}\">{}</text>",
                at.x,
                at.y,
                font_family,
                size,
                weight,
                style,
                fill,
                op,
                text.replace('&', "&amp;")
                    .replace('<', "&lt;")
                    .replace('>', "&gt;")
            )
        }
        Shape::Gradient {
            min,
            max,
            from,
            to,
            radial,
        } => {
            let lo = min.min(*max);
            let hi = min.max(*max);
            let gid = format!("grad_{idx}");
            let def = if *radial {
                format!(
                    "<radialGradient id=\"{gid}\"><stop offset=\"0%\" stop-color=\"{}\"/><stop offset=\"100%\" stop-color=\"{}\"/></radialGradient>",
                    crate::colors::hex_of(*from),
                    crate::colors::hex_of(*to)
                )
            } else {
                format!(
                    "<linearGradient id=\"{gid}\" x1=\"0\" y1=\"0\" x2=\"0\" y2=\"1\"><stop offset=\"0%\" stop-color=\"{}\"/><stop offset=\"100%\" stop-color=\"{}\"/></linearGradient>",
                    crate::colors::hex_of(*from),
                    crate::colors::hex_of(*to)
                )
            };
            format!(
                "<defs>{def}</defs><rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"url(#{gid})\"/>",
                lo.x,
                lo.y,
                (hi.x - lo.x).max(0.0),
                (hi.y - lo.y).max(0.0)
            )
        }
        Shape::Bitmap { at, size, .. } => format!(
            "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#cccccc\" stroke=\"#666666\"/>",
            at.x, at.y, size.x, size.y
        ),
        Shape::Slice { .. } | Shape::SymbolInstance { .. } => String::new(),
        Shape::Group { children } => {
            let mut g = String::from("<g>");
            for child in children {
                g.push_str(&obj_to_svg(child, next_id));
            }
            g.push_str("</g>");
            g
        }
    };
    format!("{gradient_defs}{shape_svg}")
}

/// Export the document as an HTML5 + CSS + inline SVG + Slice/Hotspot interactive web page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HtmlStyle {
    Html5,
    Xhtml1,
    CssGrid,
}

#[derive(Clone, Debug)]
pub struct HtmlExportOptions {
    pub style: HtmlStyle,
    pub extension: &'static str,
    pub include_slices: bool,
    pub center_in_browser: bool,
    pub include_viewport_meta: bool,
    pub export_doc_bg: bool,
}

impl Default for HtmlExportOptions {
    fn default() -> Self {
        Self {
            style: HtmlStyle::Html5,
            extension: ".html",
            include_slices: true,
            center_in_browser: true,
            include_viewport_meta: true,
            export_doc_bg: true,
        }
    }
}

pub fn export_html_with_options(doc: &Document, opts: &HtmlExportOptions) -> String {
    let page = doc.page();
    let svg = export_svg(doc);
    let mut hotspots = String::new();
    let mut has_behaviors = false;
    if opts.include_slices {
        for layer in &page.layers {
            for obj in &layer.objects {
                if let Shape::Slice {
                    min,
                    max,
                    url,
                    alt,
                    target,
                    hotspot_shape,
                    behaviors,
                    ..
                } = &obj.kind
                {
                    let lo = min.min(*max);
                    let hi = min.max(*max);
                    let href = if url.is_empty() { "#" } else { url.as_str() };
                    let tgt = if target.is_empty() {
                        "_self"
                    } else {
                        target.as_str()
                    };
                    let radius_css = if *hotspot_shape == crate::doc::HotspotShape::Circle {
                        "border-radius:50%;"
                    } else {
                        ""
                    };
                    let mut events_attr = String::new();
                    for b in behaviors {
                        has_behaviors = true;
                        let attr = if b.event.eq_ignore_ascii_case("onClick") {
                            "onclick"
                        } else {
                            "onmouseover"
                        };
                        let act = b.action.replace('"', "&quot;");
                        let info = b.info.replace('"', "&quot;");
                        events_attr
                            .push_str(&format!(" {attr}=\"fwBehavior(this,'{act}','{info}')\""));
                    }
                    hotspots.push_str(&format!(
                        "    <a class=\"fw-slice\" href=\"{}\" target=\"{}\" title=\"{}\" style=\"left:{:.0}px;top:{:.0}px;width:{:.0}px;height:{:.0}px;{}\"{}></a>\n",
                        href,
                        tgt,
                        alt.replace('"', "&quot;"),
                        lo.x,
                        lo.y,
                        (hi.x - lo.x).max(1.0),
                        (hi.y - lo.y).max(1.0),
                        radius_css,
                        events_attr
                    ));
                }
            }
        }
    }
    let behavior_script = if has_behaviors {
        "  <script>\n    function fwBehavior(el, action, info) {\n      if (action === 'Set Text of Status Bar') { window.status = info; }\n      else if (action === 'Swap Image' || action === 'Simple Rollover') { el.dataset.fwState = info; }\n      else if (action === 'Pop-up Menu') { el.setAttribute('aria-expanded', 'true'); }\n    }\n  </script>\n"
    } else {
        ""
    };
    let doctype = match opts.style {
        HtmlStyle::Xhtml1 => {
            "<!DOCTYPE html PUBLIC \"-//W3C//DTD XHTML 1.0 Transitional//EN\" \"http://www.w3.org/TR/xhtml1/DTD/xhtml1-transitional.dtd\">"
        }
        HtmlStyle::Html5 | HtmlStyle::CssGrid => "<!DOCTYPE html>",
    };
    let viewport = if opts.include_viewport_meta {
        "\n  <meta name=\"viewport\" content=\"width=device-width, initial-scale=1.0\">"
    } else {
        ""
    };
    let body_bg = if opts.export_doc_bg && !page.transparent_bg {
        format!(
            "rgb({},{},{})",
            page.bg_color.r(),
            page.bg_color.g(),
            page.bg_color.b()
        )
    } else {
        "#222".to_string()
    };
    let body_layout = if opts.center_in_browser {
        "display: flex; justify-content: center; padding: 24px;"
    } else {
        "padding: 12px;"
    };
    let stage_display = match opts.style {
        HtmlStyle::CssGrid => "display: grid; place-items: center;",
        HtmlStyle::Html5 | HtmlStyle::Xhtml1 => "",
    };
    format!(
        "{doctype}\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">{viewport}\n  <title>{}</title>\n  <style>\n    body {{ margin: 0; background: {body_bg}; {body_layout} font-family: sans-serif; }}\n    .fw-stage {{ position: relative; {stage_display} width: {:.0}px; height: {:.0}px; box-shadow: 0 8px 24px rgba(0,0,0,0.45); }}\n    .fw-slice {{ position: absolute; display: block; text-decoration: none; }}\n  </style>\n</head>\n<body>\n  <div class=\"fw-stage\">\n{}\n{}  </div>\n{behavior_script}</body>\n</html>\n",
        doc.name, page.width, page.height, svg, hotspots
    )
}

/// Generate CSS rules for the currently selected object or all slices on the page.
pub fn generate_css_for_object(obj: &Obj) -> String {
    let mut css = format!("/* {} ({}) */\n", obj.name, obj.type_label());
    let slug = crate::page::slugify(&obj.name);
    css.push_str(&format!(".{slug} {{\n  position: absolute;\n"));
    if let Some((lo, hi)) = obj.bounds() {
        css.push_str(&format!(
            "  left: {:.0}px;\n  top: {:.0}px;\n  width: {:.0}px;\n  height: {:.0}px;\n",
            lo.x,
            lo.y,
            (hi.x - lo.x).max(0.0),
            (hi.y - lo.y).max(0.0)
        ));
    }
    if let Some(fill) = obj.fill {
        css.push_str(&format!(
            "  background-color: {};\n",
            crate::colors::hex_of(fill)
        ));
    }
    if let Some(stroke) = obj.stroke
        && obj.width > 0.0
    {
        css.push_str(&format!(
            "  border: {:.0}px solid {};\n",
            obj.width.max(1.0),
            crate::colors::hex_of(stroke)
        ));
    }
    if let Shape::Rect { corner_radius, .. } = &obj.kind
        && *corner_radius > 0.0
    {
        css.push_str(&format!("  border-radius: {:.0}px;\n", corner_radius));
    }
    if matches!(&obj.kind, Shape::Ellipse { .. }) {
        css.push_str("  border-radius: 50%;\n");
    }
    if let Shape::Gradient {
        from, to, radial, ..
    } = &obj.kind
    {
        if *radial {
            css.push_str(&format!(
                "  background-image: radial-gradient({}, {});\n",
                crate::colors::hex_of(*from),
                crate::colors::hex_of(*to)
            ));
        } else {
            css.push_str(&format!(
                "  background-image: linear-gradient(180deg, {}, {});\n",
                crate::colors::hex_of(*from),
                crate::colors::hex_of(*to)
            ));
        }
    }
    if obj.opacity < 0.999 {
        css.push_str(&format!("  opacity: {:.2};\n", obj.opacity));
    }
    for eff in &obj.effects {
        if !eff.is_enabled() {
            continue;
        }
        match eff {
            LiveEffect::DropShadow {
                distance,
                angle_deg,
                blur,
                color,
                ..
            } => {
                let rad = angle_deg.to_radians();
                let dx = distance * rad.cos();
                let dy = distance * rad.sin();
                css.push_str(&format!(
                    "  box-shadow: {:.0}px {:.0}px {:.0}px rgba({},{},{},{:.2});\n",
                    dx,
                    dy,
                    blur,
                    color.r(),
                    color.g(),
                    color.b(),
                    color.a() as f32 / 255.0
                ));
            }
            LiveEffect::Glow {
                radius,
                color,
                inner,
                ..
            } => {
                let inset = if *inner { "inset " } else { "" };
                css.push_str(&format!(
                    "  box-shadow: {}0 0 {:.0}px {};\n",
                    inset,
                    radius,
                    crate::colors::hex_of(*color)
                ));
            }
            LiveEffect::GaussianBlur { radius, .. } => {
                css.push_str(&format!("  filter: blur({:.1}px);\n", radius));
            }
            _ => {}
        }
    }
    css.push_str("}\n");
    css
}

/// Renders the document's vector and bitmap objects into an RGBA buffer for raster export.
pub fn rasterize(doc: &Document) -> image::RgbaImage {
    let page = doc.page();
    let w = page.width.max(1.0) as u32;
    let h = page.height.max(1.0) as u32;
    let bg = if page.transparent_bg {
        image::Rgba::<u8>([0, 0, 0, 0])
    } else {
        image::Rgba::<u8>([
            page.bg_color.r(),
            page.bg_color.g(),
            page.bg_color.b(),
            page.bg_color.a(),
        ])
    };
    let mut img = image::RgbaImage::from_pixel(w, h, bg);
    for layer in &page.layers {
        if !layer.visible || layer.is_web_layer {
            continue;
        }
        for obj in &layer.objects {
            if !obj.visible {
                continue;
            }
            let combined_alpha =
                ((layer.opacity * obj.opacity).clamp(0.0, 1.0) * 255.0).round() as u8;
            let eff_mode = if obj.blend_mode != crate::doc::BlendMode::Normal {
                obj.blend_mode
            } else {
                layer.blend_mode
            };
            let has_color_adjust = obj
                .effects
                .iter()
                .any(|e| matches!(e, LiveEffect::ColorAdjust { enabled: true, .. }));
            if eff_mode == crate::doc::BlendMode::Normal && !has_color_adjust {
                draw_obj(&mut img, obj, combined_alpha);
            } else {
                let mut temp = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]));
                draw_obj(&mut temp, obj, combined_alpha);
                if has_color_adjust {
                    for eff in &obj.effects {
                        if let LiveEffect::ColorAdjust {
                            brightness,
                            contrast,
                            saturation,
                            enabled: true,
                        } = eff
                        {
                            for px in temp.pixels_mut() {
                                if px[3] == 0 {
                                    continue;
                                }
                                let mut r = px[0] as f32 / 255.0;
                                let mut g = px[1] as f32 / 255.0;
                                let mut b = px[2] as f32 / 255.0;
                                let lum = 0.299 * r + 0.587 * g + 0.114 * b;
                                let sat = (1.0 + *saturation).max(0.0);
                                r = lum + (r - lum) * sat;
                                g = lum + (g - lum) * sat;
                                b = lum + (b - lum) * sat;
                                let con = (1.0 + *contrast).max(0.05);
                                r = (r - 0.5) * con + 0.5 + *brightness;
                                g = (g - 0.5) * con + 0.5 + *brightness;
                                b = (b - 0.5) * con + 0.5 + *brightness;
                                px[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
                                px[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
                                px[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
                            }
                        }
                    }
                }
                for (dst, src) in img.pixels_mut().zip(temp.pixels()) {
                    if src[3] == 0 {
                        continue;
                    }
                    *dst = blend_with_mode(*dst, *src, eff_mode);
                }
            }
        }
    }
    img
}

fn blend_with_mode(
    dst: image::Rgba<u8>,
    src: image::Rgba<u8>,
    mode: crate::doc::BlendMode,
) -> image::Rgba<u8> {
    let sa = src[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return image::Rgba([0, 0, 0, 0]);
    }
    let ch = |dc: u8, sc: u8| -> u8 {
        let d = dc as f32 / 255.0;
        let s = sc as f32 / 255.0;
        let b = match mode {
            crate::doc::BlendMode::Normal => s,
            crate::doc::BlendMode::Multiply => d * s,
            crate::doc::BlendMode::Screen => 1.0 - (1.0 - d) * (1.0 - s),
            crate::doc::BlendMode::Overlay => {
                if d < 0.5 {
                    2.0 * d * s
                } else {
                    1.0 - 2.0 * (1.0 - d) * (1.0 - s)
                }
            }
            crate::doc::BlendMode::Darken => d.min(s),
            crate::doc::BlendMode::Lighten => d.max(s),
            crate::doc::BlendMode::Difference => (d - s).abs(),
        };
        let blended = (1.0 - da) * s + da * b;
        let comp = ((sa * blended + da * (1.0 - sa) * d) / out_a).clamp(0.0, 1.0);
        (comp * 255.0).round() as u8
    };
    image::Rgba([
        ch(dst[0], src[0]),
        ch(dst[1], src[1]),
        ch(dst[2], src[2]),
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ])
}

fn draw_obj(img: &mut image::RgbaImage, obj: &Obj, alpha: u8) {
    if alpha == 0 {
        return;
    }
    raster_effects::render_drop_shadows(img, obj, alpha);
    draw_obj_content(img, obj, alpha);
}

fn draw_obj_content(img: &mut image::RgbaImage, obj: &Obj, alpha: u8) {
    let to_px = |p: Vec2| -> (i32, i32) { (p.x.round() as i32, p.y.round() as i32) };
    let gradient_color = |gradient: GradientFill, x: f32, y: f32| {
        let normalized = obj.bounds().map_or(Vec2::splat(0.5), |(lo, hi)| {
            Vec2::new(
                (x - lo.x) / (hi.x - lo.x).abs().max(1.0),
                (y - lo.y) / (hi.y - lo.y).abs().max(1.0),
            )
        });
        let c = gradient.sample(normalized);
        let out_a = ((c.a() as f32 / 255.0) * alpha as f32).round() as u8;
        image::Rgba::<u8>([c.r(), c.g(), c.b(), out_a])
    };
    match &obj.kind {
        Shape::Rect { min, max, .. } => {
            let (x0, y0) = to_px(*min);
            let (x1, y1) = to_px(*max);
            let lo_x = x0.min(x1);
            let lo_y = y0.min(y1);
            let hi_x = x0.max(x1);
            let hi_y = y0.max(y1);
            for y in lo_y.max(0)..=hi_y.min(img.height() as i32 - 1) {
                for x in lo_x.max(0)..=hi_x.min(img.width() as i32 - 1) {
                    let color = match obj.gradient {
                        Some(g) => gradient_color(g, x as f32, y as f32),
                        None => obj
                            .fill
                            .map(|c| image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]))
                            .unwrap_or(image::Rgba::<u8>([0, 0, 0, 0])),
                    };
                    let old = img.get_pixel(x as u32, y as u32);
                    img.put_pixel(x as u32, y as u32, blend(*old, color));
                }
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let (cx, cy) = to_px(*center);
            let rx = radius.x.abs().max(1.0);
            let ry = radius.y.abs().max(1.0);
            for y in (cy - ry as i32).max(0)..=(cy + ry as i32).min(img.height() as i32 - 1) {
                for x in (cx - rx as i32).max(0)..=(cx + rx as i32).min(img.width() as i32 - 1) {
                    let dx = (x as f32 - cx as f32) / rx;
                    let dy = (y as f32 - cy as f32) / ry;
                    if dx * dx + dy * dy <= 1.0 {
                        let color = match obj.gradient {
                            Some(g) => gradient_color(g, x as f32, y as f32),
                            None => obj
                                .fill
                                .map(|c| image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]))
                                .unwrap_or(image::Rgba::<u8>([0, 0, 0, 0])),
                        };
                        let old = img.get_pixel(x as u32, y as u32);
                        img.put_pixel(x as u32, y as u32, blend(*old, color));
                    }
                }
            }
        }
        Shape::Line { a, b } => {
            if let Some(c) = obj.stroke.or(obj.fill) {
                let color = image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]);
                draw_line_px(img, to_px(*a), to_px(*b), color);
            }
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
            if obj.gradient.is_some() || obj.fill.is_some() {
                raster_shapes::fill_simple_polygon(img, &pts, |x, y| match obj.gradient {
                    Some(g) => gradient_color(g, x as f32, y as f32),
                    None => {
                        let c = obj.fill.expect("checked above");
                        image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha])
                    }
                });
            }
            if let Some(c) = obj.stroke {
                let color = image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]);
                for i in 0..pts.len() {
                    draw_line_px(img, to_px(pts[i]), to_px(pts[(i + 1) % pts.len()]), color);
                }
            }
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let path_points = crate::geometry::flatten_path(points, handles, *closed, 0.25);
            if *closed && (obj.gradient.is_some() || obj.fill.is_some()) {
                raster_shapes::fill_simple_polygon(img, &path_points, |x, y| match obj.gradient {
                    Some(g) => gradient_color(g, x as f32, y as f32),
                    None => {
                        let c = obj.fill.expect("checked above");
                        image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha])
                    }
                });
            }
            if let Some(c) = obj.stroke {
                let color = image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]);
                for w in path_points.windows(2) {
                    draw_line_px(img, to_px(w[0]), to_px(w[1]), color);
                }
                if *closed && path_points.len() > 2 {
                    draw_line_px(
                        img,
                        to_px(path_points[path_points.len() - 1]),
                        to_px(path_points[0]),
                        color,
                    );
                }
            }
        }
        Shape::Text { at, text, size, .. } => {
            if let Some(c) = obj.fill {
                let color = image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]);
                let (bx, by) = to_px(*at);
                let px_scale = (size / 7.0).max(1.0);
                let adv = (6.0 * px_scale).round() as i32;
                let top_y = by - (7.0 * px_scale).round() as i32;
                for (ci, ch) in text.chars().enumerate() {
                    let rows = glyph_5x7(ch);
                    let gx0 = bx + ci as i32 * adv;
                    for (ry, row_bits) in rows.iter().enumerate() {
                        for rx in 0..5 {
                            if (row_bits >> (4 - rx)) & 1 == 1 {
                                let x0 = gx0 + (rx as f32 * px_scale).floor() as i32;
                                let y0 = top_y + (ry as f32 * px_scale).floor() as i32;
                                let x1 = gx0 + ((rx + 1) as f32 * px_scale).ceil() as i32;
                                let y1 = top_y + ((ry + 1) as f32 * px_scale).ceil() as i32;
                                for py in y0..y1 {
                                    for px in x0..x1 {
                                        if px >= 0
                                            && py >= 0
                                            && px < img.width() as i32
                                            && py < img.height() as i32
                                        {
                                            let old = img.get_pixel(px as u32, py as u32);
                                            img.put_pixel(px as u32, py as u32, blend(*old, color));
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Shape::Gradient {
            min, max, from, to, ..
        } => {
            let (x0, y0) = to_px(*min);
            let (x1, y1) = to_px(*max);
            let lo_x = x0.min(x1);
            let hi_x = x0.max(x1);
            let lo_y = y0.min(y1);
            let hi_y = y0.max(y1);
            let span = (hi_y - lo_y).max(1);
            for y in lo_y.max(0)..=hi_y.min(img.height() as i32 - 1) {
                let t = ((y - lo_y) as f32 / span as f32).clamp(0.0, 1.0);
                let c = from.lerp_to_gamma(*to, t);
                let color = image::Rgba::<u8>([c.r(), c.g(), c.b(), alpha]);
                for x in lo_x.max(0)..=hi_x.min(img.width() as i32 - 1) {
                    let old = img.get_pixel(x as u32, y as u32);
                    img.put_pixel(x as u32, y as u32, blend(*old, color));
                }
            }
        }
        Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } => {
            let source_size = if pixel_size.x >= 1.0 && pixel_size.y >= 1.0 {
                *pixel_size
            } else {
                *size
            };
            let src = image::RgbaImage::from_raw(
                source_size.x.max(1.0) as u32,
                source_size.y.max(1.0) as u32,
                pixels.to_vec(),
            )
            .unwrap_or_else(|| image::RgbaImage::new(1, 1));
            let display_size = (
                size.x.max(1.0).round() as u32,
                size.y.max(1.0).round() as u32,
            );
            let rendered = if src.dimensions() == display_size {
                src
            } else {
                image::imageops::resize(
                    &src,
                    display_size.0,
                    display_size.1,
                    image::imageops::FilterType::Triangle,
                )
            };
            let (ox, oy) = to_px(*at);
            for y in 0..rendered.height() as i32 {
                for x in 0..rendered.width() as i32 {
                    let px = ox + x;
                    let py = oy + y;
                    if px >= 0 && py >= 0 && px < img.width() as i32 && py < img.height() as i32 {
                        let mut p = *rendered.get_pixel(x as u32, y as u32);
                        p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                        let old = img.get_pixel(px as u32, py as u32);
                        img.put_pixel(px as u32, py as u32, blend(*old, p));
                    }
                }
            }
        }
        Shape::Slice { .. } | Shape::SymbolInstance { .. } => {}
        Shape::Group { children } => {
            for ch in children {
                draw_obj(img, ch, alpha);
            }
        }
    }
}

fn draw_line_px(
    img: &mut image::RgbaImage,
    (x0, y0): (i32, i32),
    (x1, y1): (i32, i32),
    color: image::Rgba<u8>,
) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=steps {
        let x = x0 + (x1 - x0) * i / steps;
        let y = y0 + (y1 - y0) * i / steps;
        if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
            let old = img.get_pixel(x as u32, y as u32);
            img.put_pixel(x as u32, y as u32, blend(*old, color));
        }
    }
}

fn blend(dst: image::Rgba<u8>, src: image::Rgba<u8>) -> image::Rgba<u8> {
    let sa = src.0[3] as f32 / 255.0;
    if sa >= 1.0 {
        return src;
    }
    if sa <= 0.0 {
        return dst;
    }
    let da = dst.0[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return image::Rgba::<u8>([0, 0, 0, 0]);
    }
    let mut out = [0u8; 4];
    for (i, ch) in out.iter_mut().enumerate().take(3) {
        let s = src.0[i] as f32 / 255.0;
        let d = dst.0[i] as f32 / 255.0;
        *ch = (((s * sa + d * da * (1.0 - sa)) / out_a) * 255.0).round() as u8;
    }
    out[3] = (out_a * 255.0).round() as u8;
    image::Rgba::<u8>(out)
}

/// Saves the document in the format implied by the path.
pub fn save(doc: &Document, path: &Path) -> Result<(), String> {
    let bytes = save_bytes(doc, path)?;
    std::fs::write(path, bytes).map_err(|e| format!("Could not write the file: {e}"))
}

/// Encodes a document without touching the filesystem. Used by browser downloads and tests.
pub fn save_bytes(doc: &Document, path: &Path) -> Result<Vec<u8>, String> {
    save_bytes_with_scale(doc, path, 100, None)
}

/// Encodes a document with an explicit percentage scale.
/// Scaling applies to raster output only; SVG/HTML are vector-ish and ignore it.
/// Callers toggle transparency by setting `doc.page_mut().transparent_bg` first.
/// `html_opts` overrides the HTML markup/overlays; `None` uses the plain defaults.
pub fn save_bytes_with_scale(
    doc: &Document,
    path: &Path,
    scale_pct: u16,
    html_opts: Option<&HtmlExportOptions>,
) -> Result<Vec<u8>, String> {
    let format = Format::from_output_path(path)?;
    if !format.writeable() {
        return Err(format!(
            "FireCraft cannot write {} directly. Choose PNG, JPEG, WebP, TIFF, GIF, BMP, ICO, SVG or HTML.",
            format.label()
        ));
    }
    let default_html_opts = HtmlExportOptions::default();
    let html_opts = html_opts.unwrap_or(&default_html_opts);
    match format {
        Format::Svg => Ok(export_svg(doc).into_bytes()),
        Format::Html => Ok(export_html_with_options(doc, html_opts).into_bytes()),
        Format::Gif if doc.page().states.len() > 1 => export_animated_gif(doc, scale_pct as u32),
        Format::Mp4 | Format::Webm => export_animation_video(doc, scale_pct as u32, format),
        _ => {
            let mut img = rasterize(doc);
            if scale_pct != 100 && scale_pct > 0 {
                let sw = ((img.width() as f32 * scale_pct as f32 / 100.0).round() as u32).max(1);
                let sh = ((img.height() as f32 * scale_pct as f32 / 100.0).round() as u32).max(1);
                img = image::imageops::resize(&img, sw, sh, image::imageops::FilterType::Lanczos3);
            }
            // Transparent-background exports are handled by the caller, which sets
            // `transparent_bg` on the cloned document before this function is called.
            // ICO entries are limited to 256x256; scale down instead of failing on a normal page.
            let img = if format == Format::Ico && (img.width() > 256 || img.height() > 256) {
                let scale = (256.0 / img.width() as f32).min(256.0 / img.height() as f32);
                let w = ((img.width() as f32 * scale).round() as u32).max(1);
                let h = ((img.height() as f32 * scale).round() as u32).max(1);
                image::imageops::resize(&img, w, h, image::imageops::FilterType::Lanczos3)
            } else {
                img
            };
            let dyn_img = image::DynamicImage::ImageRgba8(img);
            let image_format = match format {
                Format::Png => image::ImageFormat::Png,
                Format::Jpeg => image::ImageFormat::Jpeg,
                Format::Gif => image::ImageFormat::Gif,
                Format::WebP => image::ImageFormat::WebP,
                Format::Tiff => image::ImageFormat::Tiff,
                Format::Bmp => image::ImageFormat::Bmp,
                Format::Ico => image::ImageFormat::Ico,
                Format::Svg
                | Format::Html
                | Format::Mp4
                | Format::Webm
                | Format::Avif
                | Format::Heic
                | Format::Psd
                | Format::Ai => {
                    unreachable!("non-raster format handled above")
                }
            };
            let mut output = std::io::Cursor::new(Vec::new());
            let raster = match format {
                Format::Jpeg | Format::Bmp => image::DynamicImage::ImageRgb8(dyn_img.to_rgb8()),
                _ => image::DynamicImage::ImageRgba8(dyn_img.to_rgba8()),
            };
            if format == Format::Jpeg {
                image::codecs::jpeg::JpegEncoder::new_with_quality(
                    &mut output,
                    doc.optimize.quality.clamp(1, 100),
                )
                .encode_image(&raster)
                .map_err(|e| format!("Could not encode the file: {e}"))?;
            } else {
                raster
                    .write_to(&mut output, image_format)
                    .map_err(|e| format!("Could not encode the file: {e}"))?;
            }
            let mut bytes = output.into_inner();
            // A `.fw.png` is a normal page-bounded PNG plus an embedded, versioned project
            // payload. Reopening it restores layers, states, symbols, styles, and objects that
            // sit outside the visible page bounds.
            let is_layered_png = path
                .file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.to_ascii_lowercase().ends_with(".fw.png"));
            if is_layered_png && format == Format::Png {
                let json = serde_json::to_vec(doc)
                    .map_err(|e| format!("Could not encode layered project: {e}"))?;
                bytes = embed_firecraft_payload_bytes(&bytes, &json)?;
                bytes = fw_adapter::embed_fireworks_chunks(&bytes, doc)?;
            }
            Ok(bytes)
        }
    }
}

const FIRECRAFT_PNG_KEYWORD: &str = "FireCraft";

fn crc32(bytes: &[u8]) -> u32 {
    let mut crc = 0xFFFF_FFFFu32;
    for &b in bytes {
        crc ^= b as u32;
        for _ in 0..8 {
            let mask = (crc & 1).wrapping_neg();
            crc = (crc >> 1) ^ (0xEDB8_8320 & mask);
        }
    }
    !crc
}

/// Appends an iTXt chunk before IEND without disturbing the image data.
fn embed_firecraft_payload_bytes(png: &[u8], payload: &[u8]) -> Result<Vec<u8>, String> {
    if png.len() < 8 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return Err("Layered save expected a PNG file".to_string());
    }
    let mut data = Vec::new();
    data.extend_from_slice(FIRECRAFT_PNG_KEYWORD.as_bytes());
    data.push(0); // keyword terminator
    data.push(0); // compression flag: uncompressed
    data.push(0); // compression method
    data.push(0); // language tag terminator
    data.push(0); // translated keyword terminator
    data.extend_from_slice(payload);

    let mut chunk = Vec::with_capacity(data.len() + 12);
    chunk.extend_from_slice(&(data.len() as u32).to_be_bytes());
    let mut crc_input = Vec::with_capacity(data.len() + 4);
    crc_input.extend_from_slice(b"iTXt");
    crc_input.extend_from_slice(&data);
    chunk.extend_from_slice(&crc_input);
    chunk.extend_from_slice(&crc32(&crc_input).to_be_bytes());

    let mut iend_offset = None;
    let mut off = 8usize;
    while off + 12 <= png.len() {
        let len = u32::from_be_bytes([png[off], png[off + 1], png[off + 2], png[off + 3]]) as usize;
        let ty = &png[off + 4..off + 8];
        if ty == b"IEND" {
            iend_offset = Some(off);
            break;
        }
        let next = off.saturating_add(12).saturating_add(len);
        if next <= off || next > png.len() {
            break;
        }
        off = next;
    }
    let insert_at = iend_offset.ok_or("PNG is missing its IEND chunk")?;
    let mut out = Vec::with_capacity(png.len() + chunk.len());
    out.extend_from_slice(&png[..insert_at]);
    out.extend_from_slice(&chunk);
    out.extend_from_slice(&png[insert_at..]);
    Ok(out)
}

fn extract_firecraft_payload(png: &[u8]) -> Option<Vec<u8>> {
    if png.len() < 8 || &png[..8] != b"\x89PNG\r\n\x1a\n" {
        return None;
    }
    const MAX_ITXT_PAYLOAD: usize = 64 * 1024 * 1024;
    let mut off = 8usize;
    while off + 12 <= png.len() {
        let len = u32::from_be_bytes([png[off], png[off + 1], png[off + 2], png[off + 3]]) as usize;
        if len > MAX_ITXT_PAYLOAD {
            break;
        }
        let Some(end) = off.checked_add(12).and_then(|v| v.checked_add(len)) else {
            break;
        };
        if end > png.len() {
            break;
        }
        let ty = &png[off + 4..off + 8];
        let data = &png[off + 8..off + 8 + len];
        if (ty == b"iTXt" || ty == b"tEXt")
            && let Some(key_end) = data.iter().position(|&b| b == 0)
            && &data[..key_end] == FIRECRAFT_PNG_KEYWORD.as_bytes()
        {
            if ty == b"tEXt" {
                return Some(data[key_end + 1..].to_vec());
            }
            let mut p = key_end + 1;
            if p + 2 > data.len() {
                return None;
            }
            let compression_flag = data[p];
            p += 2;
            let mut ok = true;
            for _ in 0..2 {
                if let Some(end) = data[p..].iter().position(|&b| b == 0) {
                    p += end + 1;
                } else {
                    ok = false;
                    break;
                }
            }
            if ok && compression_flag == 0 {
                return Some(data[p..].to_vec());
            }
        }
        off = off.saturating_add(12).saturating_add(len);
    }
    None
}

pub fn rasterize_selection(objs: &[Obj], lo: Vec2, hi: Vec2) -> image::RgbaImage {
    let w = (hi.x - lo.x).ceil().max(4.0) as u32;
    let h = (hi.y - lo.y).ceil().max(4.0) as u32;
    let mut img = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]));
    for obj in objs {
        let mut local = obj.clone();
        local.translate(-lo);
        let alpha = (local.opacity * 255.0).round().clamp(0.0, 255.0) as u8;
        draw_obj(&mut img, &local, alpha);
    }
    img
}

fn glyph_5x7(ch: char) -> [u8; 7] {
    match ch.to_ascii_uppercase() {
        ' ' => [0, 0, 0, 0, 0, 0, 0],
        'A' => [
            0b01110, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'B' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10001, 0b10001, 0b11110,
        ],
        'C' => [
            0b01110, 0b10001, 0b10000, 0b10000, 0b10000, 0b10001, 0b01110,
        ],
        'D' => [
            0b11110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11110,
        ],
        'E' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b11111,
        ],
        'F' => [
            0b11111, 0b10000, 0b10000, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'G' => [
            0b01110, 0b10001, 0b10000, 0b10111, 0b10001, 0b10001, 0b01110,
        ],
        'H' => [
            0b10001, 0b10001, 0b10001, 0b11111, 0b10001, 0b10001, 0b10001,
        ],
        'I' => [
            0b01110, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        'J' => [
            0b00111, 0b00010, 0b00010, 0b00010, 0b10010, 0b10010, 0b01100,
        ],
        'K' => [
            0b10001, 0b10010, 0b10100, 0b11000, 0b10100, 0b10010, 0b10001,
        ],
        'L' => [
            0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b10000, 0b11111,
        ],
        'M' => [
            0b10001, 0b11011, 0b10101, 0b10101, 0b10001, 0b10001, 0b10001,
        ],
        'N' => [
            0b10001, 0b11001, 0b10101, 0b10011, 0b10001, 0b10001, 0b10001,
        ],
        'O' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'P' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10000, 0b10000, 0b10000,
        ],
        'Q' => [
            0b01110, 0b10001, 0b10001, 0b10001, 0b10101, 0b10010, 0b01101,
        ],
        'R' => [
            0b11110, 0b10001, 0b10001, 0b11110, 0b10100, 0b10010, 0b10001,
        ],
        'S' => [
            0b01111, 0b10000, 0b10000, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        'T' => [
            0b11111, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'U' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        'V' => [
            0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b01010, 0b00100,
        ],
        'W' => [
            0b10001, 0b10001, 0b10001, 0b10101, 0b10101, 0b11011, 0b10001,
        ],
        'X' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b01010, 0b10001, 0b10001,
        ],
        'Y' => [
            0b10001, 0b10001, 0b01010, 0b00100, 0b00100, 0b00100, 0b00100,
        ],
        'Z' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b10000, 0b11111,
        ],
        '0' => [
            0b01110, 0b10011, 0b10101, 0b10101, 0b11001, 0b10001, 0b01110,
        ],
        '1' => [
            0b00100, 0b01100, 0b00100, 0b00100, 0b00100, 0b00100, 0b01110,
        ],
        '2' => [
            0b01110, 0b10001, 0b00001, 0b00110, 0b01000, 0b10000, 0b11111,
        ],
        '3' => [
            0b11110, 0b00001, 0b00001, 0b01110, 0b00001, 0b00001, 0b11110,
        ],
        '4' => [
            0b00010, 0b00110, 0b01010, 0b10010, 0b11111, 0b00010, 0b00010,
        ],
        '5' => [
            0b11111, 0b10000, 0b11110, 0b00001, 0b00001, 0b10001, 0b01110,
        ],
        '6' => [
            0b01110, 0b10000, 0b11110, 0b10001, 0b10001, 0b10001, 0b01110,
        ],
        '7' => [
            0b11111, 0b00001, 0b00010, 0b00100, 0b01000, 0b01000, 0b01000,
        ],
        '8' => [
            0b01110, 0b10001, 0b10001, 0b01110, 0b10001, 0b10001, 0b01110,
        ],
        '9' => [
            0b01110, 0b10001, 0b10001, 0b01111, 0b00001, 0b00001, 0b01110,
        ],
        '!' => [
            0b00100, 0b00100, 0b00100, 0b00100, 0b00100, 0b00000, 0b00100,
        ],
        '.' => [
            0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00000, 0b00100,
        ],
        '-' => [
            0b00000, 0b00000, 0b00000, 0b11111, 0b00000, 0b00000, 0b00000,
        ],
        _ => [
            0b11111, 0b10001, 0b10001, 0b10001, 0b10001, 0b10001, 0b11111,
        ],
    }
}

#[cfg(test)]
#[path = "formats/tests.rs"]
mod tests;

/// Encode every `AnimationState` of the current page as an infinitely looping Animated GIF.
pub fn export_animated_gif(doc: &Document, scale_pct: u32) -> Result<Vec<u8>, String> {
    use image::codecs::gif::{GifEncoder, Repeat};
    let page = doc.page();
    let count = page.states.len().max(1);
    let mut frames = Vec::with_capacity(count);
    for s_idx in 0..count {
        let mut frame_doc = doc.clone();
        if let Some(st) = page.states.get(s_idx) {
            if s_idx != page.current_state {
                frame_doc.page_mut().layers = st.layers.clone();
            }
            let delay_ms = (st.delay_cs.max(2) * 10).min(60_000);
            let mut img = rasterize(&frame_doc);
            if scale_pct != 100 && scale_pct > 0 {
                let sw = ((img.width() as f32 * scale_pct as f32 / 100.0).round() as u32).max(1);
                let sh = ((img.height() as f32 * scale_pct as f32 / 100.0).round() as u32).max(1);
                img = image::imageops::resize(&img, sw, sh, image::imageops::FilterType::Lanczos3);
            }
            frames.push(image::Frame::from_parts(
                img,
                0,
                0,
                image::Delay::from_numer_denom_ms(delay_ms, 1),
            ));
        }
    }
    let mut out = Vec::new();
    {
        let mut encoder = GifEncoder::new(&mut out);
        encoder
            .set_repeat(Repeat::Infinite)
            .map_err(|e| format!("GIF repeat failed: {e}"))?;
        encoder
            .encode_frames(frames)
            .map_err(|e| format!("Animated GIF encode failed: {e}"))?;
    }
    Ok(out)
}

/// Encode all page `AnimationState` frames into MP4 (`H.264`) or WebM (`VP9`) using `ffmpeg`.
#[cfg(not(target_arch = "wasm32"))]
pub fn export_animation_video(
    doc: &Document,
    scale_pct: u32,
    format: Format,
) -> Result<Vec<u8>, String> {
    let page = doc.page();
    let count = page.states.len().max(1);
    let avg_cs: f32 = if page.states.is_empty() {
        8.0
    } else {
        page.states
            .iter()
            .map(|s| s.delay_cs.max(1) as f32)
            .sum::<f32>()
            / count as f32
    };
    let fps = (100.0 / avg_cs.max(1.0)).clamp(1.0, 60.0);
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let work_dir = std::env::temp_dir().join(format!("firecraft-vid-{stamp}"));
    std::fs::create_dir_all(&work_dir)
        .map_err(|e| format!("Could not create temp video folder: {e}"))?;

    for s_idx in 0..count {
        let mut frame_doc = doc.clone();
        if let Some(st) = page.states.get(s_idx)
            && s_idx != page.current_state
        {
            frame_doc.page_mut().layers = st.layers.clone();
        }
        let mut img = rasterize(&frame_doc);
        if scale_pct != 100 && scale_pct > 0 {
            let sw = ((img.width() as f32 * scale_pct as f32 / 100.0).round() as u32).max(1);
            let sh = ((img.height() as f32 * scale_pct as f32 / 100.0).round() as u32).max(1);
            img = image::imageops::resize(&img, sw, sh, image::imageops::FilterType::Lanczos3);
        }
        let frame_path = work_dir.join(format!("frame_{s_idx:04}.png"));
        img.save(&frame_path)
            .map_err(|e| format!("Could not write frame PNG: {e}"))?;
    }

    let out_ext = format.extension();
    let out_path = work_dir.join(format!("out.{out_ext}"));
    let mut cmd = std::process::Command::new("ffmpeg");
    cmd.arg("-y")
        .arg("-framerate")
        .arg(format!("{fps:.2}"))
        .arg("-i")
        .arg(work_dir.join("frame_%04d.png"))
        .arg("-vf")
        .arg("pad=ceil(iw/2)*2:ceil(ih/2)*2");
    if format == Format::Webm {
        cmd.args(["-c:v", "libvpx-vp9", "-pix_fmt", "yuva420p"]);
    } else {
        cmd.args([
            "-c:v",
            "libx264",
            "-pix_fmt",
            "yuv420p",
            "-movflags",
            "+faststart",
        ]);
    }
    cmd.arg(&out_path);
    let output = cmd.output();
    let result = match output {
        Ok(res) if res.status.success() => {
            std::fs::read(&out_path).map_err(|e| format!("Could not read encoded {out_ext}: {e}"))
        }
        Ok(res) => {
            let stderr = String::from_utf8_lossy(&res.stderr);
            Err(format!("ffmpeg {out_ext} export failed: {stderr}"))
        }
        Err(e) => Err(format!(
            "ffmpeg not found for {out_ext} export ({e}). Install ffmpeg or export as Animated GIF (.gif)."
        )),
    };
    let _ = std::fs::remove_dir_all(&work_dir);
    result
}

#[cfg(target_arch = "wasm32")]
pub fn export_animation_video(
    _doc: &Document,
    _scale_pct: u32,
    format: Format,
) -> Result<Vec<u8>, String> {
    Err(format!(
        "{} video export requires the desktop build with ffmpeg; export Animated GIF (.gif) in the browser.",
        format.label()
    ))
}
