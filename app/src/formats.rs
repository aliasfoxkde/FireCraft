//! Opening and saving files.
//!
//! Raster formats go through the `image` crate (PNG, JPEG, GIF, WebP, TIFF, BMP, ICO).
//! SVG and HTML5 (+ CSS/Slices/Hotspots) are generated natively so vectors and web overlays stay editable.

use crate::doc::{Document, GradientFill, LiveEffect, Obj, Shape, SymbolDef};
use eframe::egui::Vec2;
use std::path::Path;

#[path = "formats/fw_adapter.rs"]
pub mod fw_adapter;
#[path = "formats/psd_import.rs"]
mod psd_import;
#[path = "formats/raster_effects.rs"]
mod raster_effects;
#[path = "formats/raster_shapes.rs"]
mod raster_shapes;
#[path = "formats/svg_import.rs"]
mod svg_import;
#[path = "formats/svg_paths.rs"]
mod svg_paths;
#[cfg(not(target_arch = "wasm32"))]
pub use svg_import::looks_like_svg;
pub use svg_import::{open_svg, parse_svg_str};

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
        Format::Psd => {
            let mut doc = psd_import::open_psd(name, bytes)?;
            doc.file_path = None;
            Ok(doc)
        }
        Format::Mp4 | Format::Webm | Format::Avif | Format::Heic | Format::Ai => Err(format!(
            "{} files need a format bridge decoder. Export to PNG or SVG from the source application and open that instead.",
            format.label()
        )),
        _ => {
            let mut doc = svg_import::open_raster_bytes(name, bytes)?;
            doc.file_path = None;
            Ok(doc)
        }
    }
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
    for (li, layer) in page.layers.iter().enumerate() {
        if !crate::doc::layer_effective_visible(&page.layers, li) || layer.is_web_layer {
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
            out.push_str(&obj_to_svg(obj, &doc.symbols, &mut next_svg_id, 0));
            out.push('\n');
        }
        out.push_str("  </g>\n");
    }
    out.push_str("</svg>\n");
    out
}

pub(crate) fn export_selection_svg(objects: &[Obj], symbols: &[SymbolDef]) -> String {
    let mut out =
        String::from("<svg xmlns=\"http://www.w3.org/2000/svg\" version=\"1.1\">\n<defs>\n");
    let mut next_id = 0;
    let mut elements = Vec::with_capacity(objects.len());
    let mut unsupported = Vec::new();
    for object in objects {
        if let Some(gradient) = object.gradient.as_ref()
            && !matches!(
                gradient.kind,
                crate::doc::GradientKind::Linear | crate::doc::GradientKind::Radial
            )
        {
            unsupported.push(gradient.kind.label());
        }
        elements.push(obj_to_svg(object, symbols, &mut next_id, 0));
    }
    out.push_str("</defs>\n");
    if !unsupported.is_empty() {
        unsupported.sort_unstable();
        unsupported.dedup();
        out.push_str(&format!(
            "<metadata>FireCraft gradient fallback: standard SVG cannot represent {}; gradient fills use the object's flat fallback color.</metadata>\n",
            unsupported.join(", ")
        ));
    }
    for element in elements {
        out.push_str(&element);
        out.push('\n');
    }
    out.push_str("</svg>\n");
    out
}

fn object_gradient_svg(obj: &Obj, idx: usize) -> Option<(String, String)> {
    let gradient = obj.gradient.as_ref()?;
    if !matches!(
        gradient.kind,
        crate::doc::GradientKind::Linear | crate::doc::GradientKind::Radial
    ) {
        return None;
    }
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
    let stops = svg_gradient_stops(gradient);
    let firecraft_color_stops = gradient.stops[..gradient.active_stop_count()]
        .iter()
        .map(|stop| {
            let [red, green, blue, alpha] = stop.color.to_srgba_unmultiplied();
            format!(
                "{},{},{},{},{}",
                stop.offset.clamp(0.0, 1.0),
                red,
                green,
                blue,
                alpha
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    let firecraft_opacity_stops = gradient.opacity_stops[..gradient.active_opacity_stop_count()]
        .iter()
        .map(|stop| {
            format!(
                "{},{}",
                stop.offset.clamp(0.0, 1.0),
                stop.opacity.clamp(0.0, 1.0)
            )
        })
        .collect::<Vec<_>>()
        .join(";");
    let defs = if gradient.kind == crate::doc::GradientKind::Linear {
        format!(
            r#"<linearGradient id="{id}" gradientUnits="userSpaceOnUse" x1="{}" y1="{}" x2="{}" y2="{}" data-firecraft-color-stops="{firecraft_color_stops}" data-firecraft-opacity-stops="{firecraft_opacity_stops}">{stops}</linearGradient>"#,
            start.x, start.y, end.x, end.y
        )
    } else {
        let radius = (end - start).length().max(0.001);
        let focal = gradient
            .third_pos
            .map(|pos| lo + size * pos)
            .unwrap_or(start);
        format!(
            r#"<radialGradient id="{id}" gradientUnits="userSpaceOnUse" cx="{}" cy="{}" r="{radius}" fx="{}" fy="{}" data-firecraft-color-stops="{firecraft_color_stops}" data-firecraft-opacity-stops="{firecraft_opacity_stops}">{stops}</radialGradient>"#,
            start.x, start.y, focal.x, focal.y
        )
    };
    let defs = format!("<defs>{defs}</defs>");
    Some((defs, format!("url(#{id})")))
}

fn svg_gradient_stops(gradient: &crate::doc::GradientFill) -> String {
    let mut offsets = (0..gradient.active_stop_count())
        .map(|index| gradient.stop_at(index).offset.clamp(0.0, 1.0))
        .chain(
            (0..gradient.active_opacity_stop_count())
                .map(|index| gradient.opacity_stop_at(index).offset.clamp(0.0, 1.0)),
        )
        .collect::<Vec<_>>();
    offsets.sort_by(f32::total_cmp);
    offsets.dedup_by(|a, b| (*a - *b).abs() < 1.0e-5);
    offsets
        .into_iter()
        .map(|offset| {
            let color = gradient.sample_color_t(offset);
            let [red, green, blue, alpha] = color.to_srgba_unmultiplied();
            let opacity = gradient.sample_opacity_t(offset).clamp(0.0, 1.0)
                * (alpha as f32 / 255.0);
            format!(
                r##"<stop offset="{offset:.6}" stop-color="#{red:02X}{green:02X}{blue:02X}" stop-opacity="{opacity:.6}"/>"##
            )
        })
        .collect()
}

fn obj_to_svg(obj: &Obj, symbols: &[SymbolDef], next_id: &mut usize, depth: usize) -> String {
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
            if *closed && !obj.path_holes.is_empty() {
                let mut d = svg_paths::path_svg_data(points, handles, true);
                for hole in &obj.path_holes {
                    if hole.len() >= 3 {
                        d.push(' ');
                        d.push_str(&svg_paths::path_svg_data(hole, &[], true));
                    }
                }
                format!(
                    "<path d=\"{}\" fill=\"{}\" fill-rule=\"evenodd\" stroke=\"{}\" stroke-width=\"{}\" opacity=\"{:.2}\"/>",
                    d, fill_attr, stroke, width, op
                )
            } else if has_curve {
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
            let escaped = text
                .replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;");
            let attachment = obj.effects.iter().find_map(|effect| match effect {
                LiveEffect::TextOnPath {
                    points,
                    offset,
                    orientation: _,
                    enabled: true,
                } => Some((points, *offset)),
                _ => None,
            });
            if let Some((points, offset)) = attachment {
                // SVG has no rotated per-glyph text primitive, but <textPath>
                // keeps the text editable and follows the same polyline.
                let d = points
                    .iter()
                    .enumerate()
                    .map(|(i, q)| {
                        if i == 0 {
                            format!("M {} {}", q.x, q.y)
                        } else {
                            format!("L {} {}", q.x, q.y)
                        }
                    })
                    .collect::<Vec<_>>()
                    .join(" ");
                let pid = format!("text_path_{idx}");
                format!(
                    "<path id=\"{pid}\" d=\"{d}\" fill=\"none\"/><text font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" font-style=\"{}\" fill=\"{}\" opacity=\"{:.2}\"><textPath href=\"#{pid}\" startOffset=\"{}\">{}</textPath></text>",
                    font_family, size, weight, style, fill, op, offset, escaped
                )
            } else if obj.rotation_rad.abs() > 1e-6 {
                let (cx, cy) = obj
                    .unrotated_bounds()
                    .map(|(lo, hi)| ((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5))
                    .unwrap_or((at.x, at.y));
                let deg = obj.rotation_rad.to_degrees();
                format!(
                    "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" font-style=\"{}\" fill=\"{}\" opacity=\"{:.2}\" transform=\"rotate({deg:.3} {cx:.3} {cy:.3})\">{}</text>",
                    at.x, at.y, font_family, size, weight, style, fill, op, escaped
                )
            } else {
                format!(
                    "<text x=\"{}\" y=\"{}\" font-family=\"{}\" font-size=\"{}\" font-weight=\"{}\" font-style=\"{}\" fill=\"{}\" opacity=\"{:.2}\">{}</text>",
                    at.x, at.y, font_family, size, weight, style, fill, op, escaped
                )
            }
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
        Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } => {
            use image::ImageEncoder as _;
            let width = pixel_size.x.round().max(1.0) as u32;
            let height = pixel_size.y.round().max(1.0) as u32;
            let expected = width as usize * height as usize * 4;
            let mut png_bytes = Vec::new();
            let encoded = pixels.len() >= expected
                && image::codecs::png::PngEncoder::new(&mut png_bytes)
                    .write_image(
                        &pixels[..expected],
                        width,
                        height,
                        image::ExtendedColorType::Rgba8,
                    )
                    .is_ok();
            if encoded {
                let data =
                    base64::Engine::encode(&base64::engine::general_purpose::STANDARD, &png_bytes);
                let rot_attr = if obj.rotation_rad.abs() > 1e-6 {
                    let cx = at.x + size.x * 0.5;
                    let cy = at.y + size.y * 0.5;
                    let deg = obj.rotation_rad.to_degrees();
                    format!(" transform=\"rotate({deg:.3} {cx:.3} {cy:.3})\"")
                } else {
                    String::new()
                };
                format!(
                    "<image x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" href=\"data:image/png;base64,{data}\"{rot_attr}/>",
                    at.x, at.y, size.x, size.y
                )
            } else {
                format!(
                    "<rect x=\"{}\" y=\"{}\" width=\"{}\" height=\"{}\" fill=\"#cccccc\" stroke=\"#666666\"/>",
                    at.x, at.y, size.x, size.y
                )
            }
        }
        Shape::Slice { .. } => String::new(),
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
            ..
        } => {
            // Expand the definition inline under a transform mapping the
            // symbol's local origin (union bounds lo) to the instance `at`.
            // Depth-capped so self-referential symbols terminate.
            if depth >= 4 {
                return String::new();
            }
            let Some(def) = symbols.iter().find(|d| &d.id == symbol_id) else {
                return String::new();
            };
            let Some((lo, _hi)) = crate::app::symbol_union_bounds(&def.objects) else {
                return String::new();
            };
            let mut inner = String::new();
            for child in &def.objects {
                if child.visible {
                    inner.push_str(&obj_to_svg(child, symbols, next_id, depth + 1));
                }
            }
            if inner.is_empty() {
                String::new()
            } else {
                format!(
                    "<g transform=\"translate({} {}) scale({} {}) translate({} {})\">{}</g>",
                    at.x, at.y, scale.x, scale.y, -lo.x, -lo.y, inner
                )
            }
        }
        Shape::Group { children } => {
            let mask = obj.effects.iter().find_map(|effect| match effect {
                LiveEffect::MaskGroup {
                    enabled: true,
                    luminance,
                    invert,
                } => Some((*luminance, *invert)),
                _ => None,
            });
            if let (Some((luminance, invert)), Some((mask_child, body))) =
                (mask, children.split_last())
            {
                let mask_id = format!("mask_{}", *next_id);
                *next_id += 1;
                let mut mask_svg = obj_to_svg(mask_child, symbols, next_id, depth);
                let mut extra_def = String::new();
                if invert {
                    let filter_id = format!("mask_invert_{mask_id}");
                    extra_def = format!(
                        "<filter id=\"{filter_id}\"><feComponentTransfer><feFuncR type=\"table\" tableValues=\"1 0\"/><feFuncG type=\"table\" tableValues=\"1 0\"/><feFuncB type=\"table\" tableValues=\"1 0\"/><feFuncA type=\"table\" tableValues=\"1 0\"/></feComponentTransfer></filter>"
                    );
                    mask_svg = format!("<g filter=\"url(#{filter_id})\">{mask_svg}</g>");
                }
                let mut g = format!(
                    "<defs>{extra_def}<mask id=\"{mask_id}\" maskUnits=\"userSpaceOnUse\"{}>{mask_svg}</mask></defs><g mask=\"url(#{mask_id})\">",
                    if luminance {
                        ""
                    } else {
                        " style=\"mask-type:alpha\""
                    }
                );
                for child in body {
                    g.push_str(&obj_to_svg(child, symbols, next_id, depth));
                }
                g.push_str("</g>");
                g
            } else {
                let mut g = String::from("<g>");
                for child in children {
                    g.push_str(&obj_to_svg(child, symbols, next_id, depth));
                }
                g.push_str("</g>");
                g
            }
        }
    };
    // Live drop shadows become a real SVG filter instead of being dropped.
    let shadow = obj.effects.iter().find_map(|effect| match effect {
        LiveEffect::DropShadow {
            enabled: true,
            distance,
            angle_deg,
            blur,
            color,
            ..
        } => Some((*distance, *angle_deg, *blur, *color)),
        LiveEffect::SolidShadow {
            enabled: true,
            distance,
            angle_deg,
            color,
            ..
        } => Some((*distance, *angle_deg, 0.0, *color)),
        _ => None,
    });
    if let Some((distance, angle_deg, blur, color)) = shadow {
        let filter_id = format!("shadow_{idx}");
        let rad = angle_deg.to_radians();
        let defs = format!(
            r#"<defs><filter id="{filter_id}" x="-60%" y="-60%" width="220%" height="220%"><feDropShadow dx="{:.2}" dy="{:.2}" stdDeviation="{:.2}" flood-color="{}" flood-opacity="{:.2}"/></filter></defs>"#,
            distance * rad.cos(),
            distance * rad.sin(),
            blur.max(0.1),
            crate::colors::hex_of(color),
            color.a() as f32 / 255.0
        );
        return format!("{gradient_defs}{defs}<g filter=\"url(#{filter_id})\">{shape_svg}</g>");
    }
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
    let preview_script = "  <script>\n    function fcSetZoom(z) {\n      var st = document.getElementById('fc-stage');\n      if (!st) return;\n      if (z === 'fit') {\n        var vw = Math.max(200, window.innerWidth - 48);\n        var vh = Math.max(200, window.innerHeight - 96);\n        var s = Math.min(1, vw / st.offsetWidth, vh / st.offsetHeight);\n        st.style.transform = 'scale(' + s.toFixed(4) + ')';\n      } else {\n        st.style.transform = 'scale(' + z + ')';\n      }\n      var lbl = document.getElementById('fc-zoom-label');\n      if (lbl) lbl.textContent = z === 'fit' ? 'Fit' : Math.round(z * 100) + '%';\n    }\n    window.addEventListener('resize', function() { if (document.getElementById('fc-zoom-label')?.textContent === 'Fit') fcSetZoom('fit'); });\n    window.addEventListener('DOMContentLoaded', function() { fcSetZoom('fit'); });\n  </script>\n";
    let body_bg = if opts.export_doc_bg && !page.transparent_bg {
        let [r, g, b, _] = page.bg_color.to_srgba_unmultiplied();
        format!("rgb({r},{g},{b})")
    } else {
        "repeating-conic-gradient(#2c2f36 0% 25%, #24272d 0% 50%) 50% / 20px 20px".to_string()
    };
    let body_layout = if opts.center_in_browser {
        "display: flex; justify-content: center; align-items: flex-start; padding: 24px;"
    } else {
        "padding: 16px;"
    };
    let stage_display = match opts.style {
        HtmlStyle::CssGrid => "display: grid; place-items: center;",
        HtmlStyle::Html5 | HtmlStyle::Xhtml1 => "",
    };
    format!(
        "{doctype}\n<html lang=\"en\">\n<head>\n  <meta charset=\"utf-8\">{viewport}\n  <title>{} — FireCraft Preview</title>\n  <style>\n    * {{ box-sizing: border-box; }}\n    body {{ margin: 0; background: #16181d; color: #f1f2f5; font-family: system-ui, -apple-system, sans-serif; min-height: 100vh; display: flex; flex-direction: column; }}\n    .fc-bar {{ position: sticky; top: 0; z-index: 20; display: flex; align-items: center; justify-content: space-between; gap: 12px; padding: 8px 16px; background: #1f232b; border-bottom: 1px solid #323744; font-size: 13px; }}\n    .fc-bar-actions {{ display: flex; align-items: center; gap: 6px; }}\n    .fc-bar button {{ border: 1px solid #444b5a; background: #2a2f3a; color: #eef0f4; border-radius: 5px; padding: 4px 10px; font-size: 12px; cursor: pointer; }}\n    .fc-bar button:hover {{ border-color: #f28c28; }}\n    .fc-bar .fc-print {{ background: #f28c28; color: #111; border-color: #f28c28; font-weight: 700; }}\n    .fc-viewport {{ flex: 1; overflow: auto; {body_layout} }}\n    .fc-stage {{ position: relative; {stage_display} width: {:.0}px; height: {:.0}px; background: {body_bg}; box-shadow: 0 12px 36px rgba(0,0,0,0.55); transform-origin: top center; transition: transform 120ms ease-out; }}\n    .fc-stage svg {{ display: block; width: 100%; height: 100%; }}\n    .fw-slice {{ position: absolute; display: block; text-decoration: none; }}\n    @media print {{ .fc-bar {{ display: none !important; }} .fc-viewport {{ padding: 0; }} .fc-stage {{ box-shadow: none; transform: none !important; }} }}\n  </style>\n</head>\n<body>\n  <div class=\"fc-bar\"><span><strong>{}</strong> &middot; {:.0}&times;{:.0} px</span><div class=\"fc-bar-actions\"><button type=\"button\" onclick=\"fcSetZoom('fit')\">Fit</button><button type=\"button\" onclick=\"fcSetZoom(1)\">100%</button><button type=\"button\" onclick=\"fcSetZoom(2)\">200%</button><span id=\"fc-zoom-label\" style=\"min-width:38px;text-align:center;color:#aeb4c0;font-size:12px;\">Fit</span><button type=\"button\" class=\"fc-print\" onclick=\"window.print()\">Print…</button></div></div>\n  <div class=\"fc-viewport\">\n    <div id=\"fc-stage\" class=\"fw-stage fc-stage\">\n{}\n{}    </div>\n  </div>\n{behavior_script}{preview_script}</body>\n</html>\n",
        doc.name, page.width, page.height, doc.name, page.width, page.height, svg, hotspots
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
    if let Some(grad) = obj.gradient.as_ref() {
        css.push_str(&format!(
            "  background-image: {};\n",
            gradient_fill_to_css(grad)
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
                let [r, g, b, a] = color.to_srgba_unmultiplied();
                css.push_str(&format!(
                    "  box-shadow: {:.0}px {:.0}px {:.0}px rgba({r},{g},{b},{:.2});\n",
                    dx,
                    dy,
                    blur,
                    a as f32 / 255.0
                ));
            }
            LiveEffect::SolidShadow {
                distance,
                angle_deg,
                color,
                ..
            } => {
                let rad = angle_deg.to_radians();
                let dx = distance * rad.cos();
                let dy = distance * rad.sin();
                let [r, g, b, a] = color.to_srgba_unmultiplied();
                css.push_str(&format!(
                    "  box-shadow: {:.0}px {:.0}px 0px rgba({r},{g},{b},{:.2});\n",
                    dx,
                    dy,
                    a as f32 / 255.0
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

/// Formats a `Color32` stop for CSS3 (`#RRGGBB` when opaque, `rgba(r,g,b,a)` otherwise).
fn css_color_literal(color: eframe::egui::Color32) -> String {
    let [r, g, b, a] = color.to_srgba_unmultiplied();
    if a == 255 {
        crate::colors::hex_of(color)
    } else {
        format!("rgba({r}, {g}, {b}, {:.2})", a as f32 / 255.0)
    }
}

/// Converts a multi-stop `GradientFill` (with angle, kind, and opacity stops) to CSS3.
pub fn gradient_fill_to_css(grad: &crate::doc::GradientFill) -> String {
    let count = grad.active_stop_count().max(2);
    let mut stops = Vec::with_capacity(count);
    for i in 0..count {
        let stop = grad.stop_at(i);
        let op = grad.sample_opacity_t(stop.offset);
        let [r, g, b, a] = stop.color.to_srgba_unmultiplied();
        let eff_a = ((a as f32 / 255.0) * op * 255.0).round().clamp(0.0, 255.0) as u8;
        let col = eframe::egui::Color32::from_rgba_unmultiplied(r, g, b, eff_a);
        stops.push(format!(
            "{} {:.0}%",
            css_color_literal(col),
            stop.offset.clamp(0.0, 1.0) * 100.0
        ));
    }
    let stops_str = stops.join(", ");
    let angle = (grad.angle_deg().rem_euclid(360.0)).round();
    match grad.kind {
        crate::doc::GradientKind::Radial
        | crate::doc::GradientKind::Ellipse
        | crate::doc::GradientKind::Contour
        | crate::doc::GradientKind::Ripples
        | crate::doc::GradientKind::Diamond => {
            format!("radial-gradient(circle, {stops_str})")
        }
        crate::doc::GradientKind::Cone | crate::doc::GradientKind::Starburst => {
            format!("conic-gradient(from {angle:.0}deg, {stops_str})")
        }
        _ => format!("linear-gradient({angle:.0}deg, {stops_str})"),
    }
}

/// Generates a copy-pasteable HTML + CSS3 snippet for a single canvas object.
pub fn generate_html_for_object(obj: &Obj) -> String {
    let slug = crate::page::slugify(&obj.name);
    let css = generate_css_for_object(obj);
    let inner = match &obj.kind {
        Shape::Text { text, .. } => text
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;"),
        _ => String::new(),
    };
    format!("<style>\n{css}</style>\n<div class=\"{slug}\">{inner}</div>\n")
}

/// Parses CSS3 declarations from the editable CSS Properties panel and applies
/// supported properties (`width`, `height`, `opacity`, `border-radius`,
/// `background-color`, `border`, `left`, `top`) onto `obj`.
/// Returns the number of properties applied.
pub fn apply_css_declarations_to_object(obj: &mut Obj, css: &str) -> usize {
    let body = css
        .split_once('{')
        .map(|(_, rest)| rest.split_once('}').map(|(b, _)| b).unwrap_or(rest))
        .unwrap_or(css);
    let mut applied = 0usize;
    let mut req_left: Option<f32> = None;
    let mut req_top: Option<f32> = None;
    let mut req_width: Option<f32> = None;
    let mut req_height: Option<f32> = None;
    let mut req_radius: Option<f32> = None;

    let parse_px = |v: &str| -> Option<f32> {
        v.trim()
            .trim_end_matches("px")
            .trim()
            .parse::<f32>()
            .ok()
            .filter(|n| n.is_finite())
    };
    let parse_hex = |v: &str| -> Option<eframe::egui::Color32> {
        let hex = v.trim().trim_start_matches('#');
        if hex.len() == 6 {
            let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
            let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
            let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
            Some(eframe::egui::Color32::from_rgb(r, g, b))
        } else if hex.len() == 3 {
            let r = u8::from_str_radix(&hex[0..1], 16).ok()? * 17;
            let g = u8::from_str_radix(&hex[1..2], 16).ok()? * 17;
            let b = u8::from_str_radix(&hex[2..3], 16).ok()? * 17;
            Some(eframe::egui::Color32::from_rgb(r, g, b))
        } else {
            None
        }
    };

    for raw_decl in body.split(';') {
        let Some((k, v)) = raw_decl.split_once(':') else {
            continue;
        };
        let key = k.trim().to_ascii_lowercase();
        let val = v.trim();
        match key.as_str() {
            "left" => {
                if let Some(n) = parse_px(val) {
                    req_left = Some(n);
                }
            }
            "top" => {
                if let Some(n) = parse_px(val) {
                    req_top = Some(n);
                }
            }
            "width" => {
                if let Some(n) = parse_px(val).filter(|&n| n >= 1.0) {
                    req_width = Some(n);
                }
            }
            "height" => {
                if let Some(n) = parse_px(val).filter(|&n| n >= 1.0) {
                    req_height = Some(n);
                }
            }
            "opacity" => {
                if let Ok(op) = val.parse::<f32>()
                    && op.is_finite()
                {
                    obj.opacity = op.clamp(0.0, 1.0);
                    applied += 1;
                }
            }
            "background-color" => {
                if val.eq_ignore_ascii_case("transparent") || val.eq_ignore_ascii_case("none") {
                    obj.fill = None;
                    applied += 1;
                } else if let Some(c) = parse_hex(val) {
                    obj.fill = Some(c);
                    applied += 1;
                }
            }
            "border-radius" => {
                if let Some(r) = parse_px(val) {
                    req_radius = Some(r.max(0.0));
                }
            }
            "border" => {
                if val.eq_ignore_ascii_case("none") {
                    obj.stroke = None;
                    obj.width = 0.0;
                    applied += 1;
                } else {
                    let parts: Vec<&str> = val.split_whitespace().collect();
                    if let Some(w_str) = parts.first()
                        && let Some(w) = parse_px(w_str)
                    {
                        obj.width = w.max(0.0);
                        applied += 1;
                    }
                    if let Some(c_str) = parts.iter().find(|p| p.starts_with('#'))
                        && let Some(c) = parse_hex(c_str)
                    {
                        obj.stroke = Some(c);
                        applied += 1;
                    }
                }
            }
            _ => {}
        }
    }

    if (req_left.is_some() || req_top.is_some() || req_width.is_some() || req_height.is_some())
        && let Some((lo, hi)) = obj.bounds()
    {
        let new_lo = Vec2::new(req_left.unwrap_or(lo.x), req_top.unwrap_or(lo.y));
        let new_w = req_width.unwrap_or((hi.x - lo.x).max(1.0));
        let new_h = req_height.unwrap_or((hi.y - lo.y).max(1.0));
        obj.set_bounds(new_lo, new_lo + Vec2::new(new_w, new_h));
        applied += 1;
    }
    if let Some(r) = req_radius
        && let Shape::Rect { corner_radius, .. } = &mut obj.kind
    {
        *corner_radius = r;
        applied += 1;
    }

    applied
}

/// Renders the document's vector and bitmap objects into an RGBA buffer for raster export.
pub fn rasterize(doc: &Document) -> image::RgbaImage {
    let page = doc.page();
    let w = page.width.max(1.0) as u32;
    let h = page.height.max(1.0) as u32;
    let bg = if page.transparent_bg {
        image::Rgba::<u8>([0, 0, 0, 0])
    } else {
        image::Rgba::<u8>(page.bg_color.to_srgba_unmultiplied())
    };
    let mut img = image::RgbaImage::from_pixel(w, h, bg);
    for (li, layer) in page.layers.iter().enumerate() {
        if !crate::doc::layer_effective_visible(&page.layers, li) || layer.is_web_layer {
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
            let has_pixel_effect = obj
                .effects
                .iter()
                .any(|e| e.is_enabled() && e.is_pixel_kernel());
            if eff_mode == crate::doc::BlendMode::Normal && !has_pixel_effect {
                draw_obj(&mut img, obj, combined_alpha, &doc.symbols);
            } else {
                let mut temp = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]));
                let tw = temp.width();
                draw_obj(&mut temp, obj, combined_alpha, &doc.symbols);
                if has_pixel_effect {
                    let mut buf = temp.into_raw();
                    LiveEffect::apply_pixel_effects(&mut buf, tw, &obj.effects);
                    temp = image::RgbaImage::from_raw(w, h, buf).unwrap_or_else(|| {
                        image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]))
                    });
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

fn rgb_lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

fn rgb_sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

fn clip_color(mut c: [f32; 3]) -> [f32; 3] {
    let l = rgb_lum(c);
    let n = c[0].min(c[1]).min(c[2]);
    let x = c[0].max(c[1]).max(c[2]);
    if n < 0.0 {
        let denom = (l - n).max(1e-6);
        for ch in &mut c {
            *ch = l + ((*ch - l) * l) / denom;
        }
    }
    if x > 1.0 {
        let denom = (x - l).max(1e-6);
        for ch in &mut c {
            *ch = l + ((*ch - l) * (1.0 - l)) / denom;
        }
    }
    [
        c[0].clamp(0.0, 1.0),
        c[1].clamp(0.0, 1.0),
        c[2].clamp(0.0, 1.0),
    ]
}

fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - rgb_lum(c);
    clip_color([c[0] + d, c[1] + d, c[2] + d])
}

fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&a, &b| c[a].total_cmp(&c[b]));
    let (min_i, mid_i, max_i) = (idx[0], idx[1], idx[2]);
    let mut out = [0.0; 3];
    if c[max_i] > c[min_i] {
        out[mid_i] = ((c[mid_i] - c[min_i]) * s) / (c[max_i] - c[min_i]);
        out[max_i] = s;
    }
    out
}

fn blend_channel(d: f32, s: f32, mode: crate::doc::BlendMode) -> f32 {
    use crate::doc::BlendMode;
    match mode {
        BlendMode::Normal | BlendMode::Dissolve => s,
        BlendMode::Average => (d + s) * 0.5,
        BlendMode::Darken => d.min(s),
        BlendMode::Multiply => d * s,
        BlendMode::ColorBurn => {
            if s <= 1e-5 {
                0.0
            } else {
                (1.0 - (1.0 - d) / s).clamp(0.0, 1.0)
            }
        }
        BlendMode::InverseColorBurn => {
            if d <= 1e-5 {
                0.0
            } else {
                (1.0 - (1.0 - s) / d).clamp(0.0, 1.0)
            }
        }
        BlendMode::SoftBurn => {
            if d + s < 1.0 {
                if s >= 1.0 - 1e-5 {
                    1.0
                } else {
                    (0.5 * d / (1.0 - s)).clamp(0.0, 1.0)
                }
            } else if d <= 1e-5 {
                0.0
            } else {
                (1.0 - 0.5 * (1.0 - s) / d).clamp(0.0, 1.0)
            }
        }
        BlendMode::LinearBurn => (d + s - 1.0).clamp(0.0, 1.0),
        BlendMode::Lighten => d.max(s),
        BlendMode::Screen => 1.0 - (1.0 - d) * (1.0 - s),
        BlendMode::ColorDodge => {
            if s >= 1.0 - 1e-5 {
                1.0
            } else {
                (d / (1.0 - s)).clamp(0.0, 1.0)
            }
        }
        BlendMode::InverseColorDodge => {
            if d >= 1.0 - 1e-5 {
                1.0
            } else {
                (s / (1.0 - d)).clamp(0.0, 1.0)
            }
        }
        BlendMode::SoftDodge => {
            if d + s < 1.0 {
                if d >= 1.0 - 1e-5 {
                    1.0
                } else {
                    (0.5 * s / (1.0 - d)).clamp(0.0, 1.0)
                }
            } else if s <= 1e-5 {
                0.0
            } else {
                (1.0 - 0.5 * (1.0 - d) / s).clamp(0.0, 1.0)
            }
        }
        BlendMode::LinearDodge => (d + s).clamp(0.0, 1.0),
        BlendMode::Overlay => {
            if d < 0.5 {
                2.0 * d * s
            } else {
                1.0 - 2.0 * (1.0 - d) * (1.0 - s)
            }
        }
        BlendMode::SoftLight => (1.0 - 2.0 * s) * d * d + 2.0 * s * d,
        BlendMode::FuzzyLight => {
            if s < 0.5 {
                (d + 2.0 * s - 1.0).clamp(0.0, 1.0) * 0.5 + d * 0.5
            } else {
                (d + 2.0 * (s - 0.5)).clamp(0.0, 1.0) * 0.5 + d * 0.5
            }
        }
        BlendMode::HardLight => {
            if s < 0.5 {
                2.0 * d * s
            } else {
                1.0 - 2.0 * (1.0 - d) * (1.0 - s)
            }
        }
        BlendMode::VividLight => {
            if s < 0.5 {
                blend_channel(d, (2.0 * s).clamp(0.0, 1.0), BlendMode::ColorBurn)
            } else {
                blend_channel(d, (2.0 * (s - 0.5)).clamp(0.0, 1.0), BlendMode::ColorDodge)
            }
        }
        BlendMode::LinearLight => (d + 2.0 * s - 1.0).clamp(0.0, 1.0),
        BlendMode::PinLight => {
            if s < 0.5 {
                d.min(2.0 * s)
            } else {
                d.max(2.0 * (s - 0.5))
            }
        }
        BlendMode::HardMix => {
            if d + s >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        BlendMode::Difference => (d - s).abs(),
        BlendMode::Exclusion => d + s - 2.0 * d * s,
        BlendMode::Negation => 1.0 - (1.0 - d - s).abs(),
        BlendMode::Hue | BlendMode::Saturation | BlendMode::Color | BlendMode::Luminosity => s,
    }
}

fn blend_with_mode(
    dst: image::Rgba<u8>,
    src: image::Rgba<u8>,
    mode: crate::doc::BlendMode,
) -> image::Rgba<u8> {
    use crate::doc::BlendMode;
    let sa = src[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return image::Rgba([0, 0, 0, 0]);
    }
    let d_rgb = [
        dst[0] as f32 / 255.0,
        dst[1] as f32 / 255.0,
        dst[2] as f32 / 255.0,
    ];
    let s_rgb = [
        src[0] as f32 / 255.0,
        src[1] as f32 / 255.0,
        src[2] as f32 / 255.0,
    ];
    let b_rgb = match mode {
        BlendMode::Hue => set_lum(set_sat(s_rgb, rgb_sat(d_rgb)), rgb_lum(d_rgb)),
        BlendMode::Saturation => set_lum(set_sat(d_rgb, rgb_sat(s_rgb)), rgb_lum(d_rgb)),
        BlendMode::Color => set_lum(s_rgb, rgb_lum(d_rgb)),
        BlendMode::Luminosity => set_lum(d_rgb, rgb_lum(s_rgb)),
        _ => [
            blend_channel(d_rgb[0], s_rgb[0], mode),
            blend_channel(d_rgb[1], s_rgb[1], mode),
            blend_channel(d_rgb[2], s_rgb[2], mode),
        ],
    };
    let compose = |i: usize| -> u8 {
        let blended = (1.0 - da) * s_rgb[i] + da * b_rgb[i];
        let comp = ((sa * blended + da * (1.0 - sa) * d_rgb[i]) / out_a).clamp(0.0, 1.0);
        (comp * 255.0).round() as u8
    };
    image::Rgba([
        compose(0),
        compose(1),
        compose(2),
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ])
}

pub(crate) fn draw_obj(img: &mut image::RgbaImage, obj: &Obj, alpha: u8, symbols: &[SymbolDef]) {
    draw_obj_depth(img, obj, alpha, symbols, 0);
}

fn draw_obj_depth(
    img: &mut image::RgbaImage,
    obj: &Obj,
    alpha: u8,
    symbols: &[SymbolDef],
    depth: usize,
) {
    if alpha == 0 {
        return;
    }
    raster_effects::render_drop_shadows(img, obj, alpha, symbols, depth);
    draw_obj_content(img, obj, alpha, symbols, depth);
}

fn draw_obj_content(
    img: &mut image::RgbaImage,
    obj: &Obj,
    alpha: u8,
    symbols: &[SymbolDef],
    depth: usize,
) {
    let to_px = |p: Vec2| -> (i32, i32) { (p.x.round() as i32, p.y.round() as i32) };
    let gradient_color = |gradient: &GradientFill, x: f32, y: f32| {
        let normalized = obj.bounds().map_or(Vec2::splat(0.5), |(lo, hi)| {
            Vec2::new(
                (x - lo.x) / (hi.x - lo.x).abs().max(1.0),
                (y - lo.y) / (hi.y - lo.y).abs().max(1.0),
            )
        });
        let c = gradient.sample(normalized);
        let [r, g, b, ca] = c.to_srgba_unmultiplied();
        let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
        image::Rgba::<u8>([r, g, b, out_a])
    };
    let fill_pixel_at = |x: i32, y: i32| -> image::Rgba<u8> {
        let base = match obj.gradient.as_ref() {
            Some(g) => gradient_color(g, x as f32, y as f32).0,
            None => obj
                .fill
                .map(|c| {
                    let [r, g, b, fa] = c.to_srgba_unmultiplied();
                    let out_a = ((fa as f32 / 255.0) * alpha as f32).round() as u8;
                    [r, g, b, out_a]
                })
                .unwrap_or([0, 0, 0, 0]),
        };
        image::Rgba(crate::textures::apply_fill_texture_rgba(
            base, obj, x as f32, y as f32,
        ))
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
                    let color = fill_pixel_at(x, y);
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
                        let color = fill_pixel_at(x, y);
                        let old = img.get_pixel(x as u32, y as u32);
                        img.put_pixel(x as u32, y as u32, blend(*old, color));
                    }
                }
            }
        }
        Shape::Line { a, b } => {
            if let Some(c) = obj.stroke.or(obj.fill) {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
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
                raster_shapes::fill_simple_polygon(img, &pts, fill_pixel_at);
            }
            if let Some(c) = obj.stroke {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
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
                if obj.path_holes.is_empty() {
                    raster_shapes::fill_simple_polygon(img, &path_points, fill_pixel_at);
                } else {
                    raster_shapes::fill_polygon_with_holes(
                        img,
                        &path_points,
                        &obj.path_holes,
                        fill_pixel_at,
                    );
                }
            }
            if let Some(c) = obj.stroke {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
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
                for hole in &obj.path_holes {
                    if hole.len() > 2 {
                        for i in 0..hole.len() {
                            draw_line_px(
                                img,
                                to_px(hole[i]),
                                to_px(hole[(i + 1) % hole.len()]),
                                color,
                            );
                        }
                    }
                }
            }
        }
        Shape::Text { at, text, size, .. } => {
            if let Some(c) = obj.fill {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
                let (bx, by) = to_px(*at);
                let px_scale = (size / 7.0).max(1.0);
                let adv = (6.0 * px_scale).round() as i32;
                let top_y = by - (7.0 * px_scale).round() as i32;
                let placements: Vec<(Vec2, f32)> = obj
                    .effects
                    .iter()
                    .find_map(|effect| match effect {
                        LiveEffect::TextOnPath {
                            points,
                            offset,
                            orientation: _,
                            enabled: true,
                        } => Some((points, *offset)),
                        _ => None,
                    })
                    .map(|(points, offset)| {
                        let pixel_path: Vec<Vec2> = points
                            .iter()
                            .map(|point| {
                                let (x, y) = to_px(*point);
                                Vec2::new(x as f32, y as f32)
                            })
                            .collect();
                        let advances = vec![adv as f32; text.chars().count()];
                        crate::text_on_path::glyph_placements(&pixel_path, &advances, offset)
                    })
                    .unwrap_or_default();
                let text_rot = if obj.rotation_rad.abs() > 1e-6 {
                    let (cx, cy) = obj
                        .unrotated_bounds()
                        .map(|(lo, hi)| ((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5))
                        .unwrap_or((bx as f32, by as f32));
                    let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                    Some((cx, cy, sin_a, cos_a))
                } else {
                    None
                };
                for (ci, ch) in text.chars().enumerate() {
                    let rows = glyph_5x7(ch);
                    if let Some((origin, angle)) = placements.get(ci) {
                        // Rotate the glyph cell around its baseline origin by
                        // inverse-mapping each destination pixel.
                        let (sin, cos) = angle.sin_cos();
                        let glyph_w = 5.0 * px_scale;
                        let glyph_h = 7.0 * px_scale;
                        let reach =
                            (glyph_w * glyph_w + glyph_h * glyph_h).sqrt().ceil() as i32 + 1;
                        let ox = origin.x.round() as i32;
                        let oy = origin.y.round() as i32;
                        for dy in -reach..=reach {
                            for dx in -reach..=reach {
                                let local_x = dx as f32 * cos + dy as f32 * sin;
                                let local_y = -dx as f32 * sin + dy as f32 * cos;
                                if !(0.0..glyph_w).contains(&local_x)
                                    || !(-glyph_h..0.0).contains(&local_y)
                                {
                                    continue;
                                }
                                let gx = (local_x / px_scale) as usize;
                                let gy = ((-local_y) / px_scale) as usize;
                                if gx >= 5 || gy >= 7 || (rows[gy] >> (4 - gx)) & 1 == 0 {
                                    continue;
                                }
                                let px = ox + dx;
                                let py = oy + dy;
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
                        continue;
                    }
                    let gx0 = bx + ci as i32 * adv;
                    if let Some((cx, cy, sin_a, cos_a)) = text_rot {
                        let glyph_w = 5.0 * px_scale;
                        let glyph_h = 7.0 * px_scale;
                        let f_x0 = gx0 as f32;
                        let f_y0 = top_y as f32;
                        let corners = [
                            (f_x0, f_y0),
                            (f_x0 + glyph_w, f_y0),
                            (f_x0 + glyph_w, f_y0 + glyph_h),
                            (f_x0, f_y0 + glyph_h),
                        ];
                        let mut min_dx = f32::INFINITY;
                        let mut max_dx = f32::NEG_INFINITY;
                        let mut min_dy = f32::INFINITY;
                        let mut max_dy = f32::NEG_INFINITY;
                        for (sx, sy) in corners {
                            let vx = sx - cx;
                            let vy = sy - cy;
                            let rx = cx + vx * cos_a - vy * sin_a;
                            let ry = cy + vx * sin_a + vy * cos_a;
                            min_dx = min_dx.min(rx);
                            max_dx = max_dx.max(rx);
                            min_dy = min_dy.min(ry);
                            max_dy = max_dy.max(ry);
                        }
                        let x_start = (min_dx.floor() as i32).max(0);
                        let x_end = (max_dx.ceil() as i32).min(img.width() as i32 - 1);
                        let y_start = (min_dy.floor() as i32).max(0);
                        let y_end = (max_dy.ceil() as i32).min(img.height() as i32 - 1);
                        for dy in y_start..=y_end {
                            for dx in x_start..=x_end {
                                let vx = dx as f32 + 0.5 - cx;
                                let vy = dy as f32 + 0.5 - cy;
                                let sx = cx + vx * cos_a + vy * sin_a - f_x0;
                                let sy = cy - vx * sin_a + vy * cos_a - f_y0;
                                if !(0.0..glyph_w).contains(&sx) || !(0.0..glyph_h).contains(&sy) {
                                    continue;
                                }
                                let gx = (sx / px_scale) as usize;
                                let gy = (sy / px_scale) as usize;
                                if gx < 5 && gy < 7 && (rows[gy] >> (4 - gx)) & 1 == 1 {
                                    let old = img.get_pixel(dx as u32, dy as u32);
                                    img.put_pixel(dx as u32, dy as u32, blend(*old, color));
                                }
                            }
                        }
                    } else {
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
                                                img.put_pixel(
                                                    px as u32,
                                                    py as u32,
                                                    blend(*old, color),
                                                );
                                            }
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
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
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
            } else if let Some(insets) = obj.nine_slice {
                // Stretch edges and centre while keeping the corners at their
                // source resolution, matching the canvas preview.
                let mut out = image::RgbaImage::new(display_size.0, display_size.1);
                let (sx, sy) = Obj::nine_slice_splits(source_size, insets);
                let (dx, dy) = Obj::nine_slice_splits(*size, insets);
                for j in 0..3 {
                    for i in 0..3 {
                        let sx0 = (sx[i] * src.width() as f32).round() as u32;
                        let sx1 = (sx[i + 1] * src.width() as f32).round() as u32;
                        let sy0 = (sy[j] * src.height() as f32).round() as u32;
                        let sy1 = (sy[j + 1] * src.height() as f32).round() as u32;
                        let part = image::imageops::crop_imm(
                            &src,
                            sx0,
                            sy0,
                            (sx1 - sx0).max(1),
                            (sy1 - sy0).max(1),
                        )
                        .to_image();
                        let dw =
                            (((dx[i + 1] - dx[i]) * display_size.0 as f32).round() as u32).max(1);
                        let dh =
                            (((dy[j + 1] - dy[j]) * display_size.1 as f32).round() as u32).max(1);
                        let resized = image::imageops::resize(
                            &part,
                            dw,
                            dh,
                            image::imageops::FilterType::Triangle,
                        );
                        let ox = (dx[i] * display_size.0 as f32).round() as i64;
                        let oy = (dy[j] * display_size.1 as f32).round() as i64;
                        image::imageops::overlay(&mut out, &resized, ox, oy);
                    }
                }
                out
            } else {
                image::imageops::resize(
                    &src,
                    display_size.0,
                    display_size.1,
                    image::imageops::FilterType::Triangle,
                )
            };
            if obj.rotation_rad.abs() > 1e-6 {
                let cx = at.x + size.x * 0.5;
                let cy = at.y + size.y * 0.5;
                let (sin_a, cos_a) = (-obj.rotation_rad).sin_cos();
                let (lo, hi) = obj.bounds().unwrap_or((*at, *at + *size));
                let x0 = lo.x.floor() as i32;
                let y0 = lo.y.floor() as i32;
                let x1 = hi.x.ceil() as i32;
                let y1 = hi.y.ceil() as i32;
                let rw = rendered.width() as i32;
                let rh = rendered.height() as i32;
                for py in y0..=y1 {
                    if py < 0 || py >= img.height() as i32 {
                        continue;
                    }
                    for px in x0..=x1 {
                        if px < 0 || px >= img.width() as i32 {
                            continue;
                        }
                        let dx = (px as f32 + 0.5) - cx;
                        let dy = (py as f32 + 0.5) - cy;
                        let sx = (cx + dx * cos_a - dy * sin_a - at.x).floor() as i32;
                        let sy = (cy + dx * sin_a + dy * cos_a - at.y).floor() as i32;
                        if sx >= 0 && sx < rw && sy >= 0 && sy < rh {
                            let mut p = *rendered.get_pixel(sx as u32, sy as u32);
                            p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                            let old = img.get_pixel(px as u32, py as u32);
                            img.put_pixel(px as u32, py as u32, blend(*old, p));
                        }
                    }
                }
            } else {
                let (ox, oy) = to_px(*at);
                for y in 0..rendered.height() as i32 {
                    for x in 0..rendered.width() as i32 {
                        let px = ox + x;
                        let py = oy + y;
                        if px >= 0 && py >= 0 && px < img.width() as i32 && py < img.height() as i32
                        {
                            let mut p = *rendered.get_pixel(x as u32, y as u32);
                            p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                            let old = img.get_pixel(px as u32, py as u32);
                            img.put_pixel(px as u32, py as u32, blend(*old, p));
                        }
                    }
                }
            }
        }
        Shape::Slice { .. } => {}
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
            size,
        } => {
            // Expand the definition: rasterize it in local space, then
            // composite scaled into the instance rect (doc coords = pixels).
            // Depth-capped so self-referential symbols terminate.
            if depth < 4
                && let Some(def) = symbols.iter().find(|d| &d.id == symbol_id)
                && let Some((lo, hi)) = crate::app::symbol_union_bounds(&def.objects)
                && hi.x > lo.x
                && hi.y > lo.y
            {
                let src = rasterize_selection_inner(&def.objects, lo, hi, symbols, depth + 1);
                let (x0, y0) = to_px(*at);
                let x1 = x0 + (size.x * scale.x).round() as i32;
                let y1 = y0 + (size.y * scale.y).round() as i32;
                let (rx0, ry0) = (x0.min(x1), y0.min(y1));
                let (rx1, ry1) = (x0.max(x1), y0.max(y1));
                for py in ry0..ry1 {
                    if py < 0 || py >= img.height() as i32 {
                        continue;
                    }
                    for px in rx0..rx1 {
                        if px < 0 || px >= img.width() as i32 {
                            continue;
                        }
                        let u = (px - rx0) as f32 / (rx1 - rx0).max(1) as f32;
                        let v = (py - ry0) as f32 / (ry1 - ry0).max(1) as f32;
                        let sx = (u * src.width() as f32) as u32;
                        let sy = (v * src.height() as f32) as u32;
                        if sx >= src.width() || sy >= src.height() {
                            continue;
                        }
                        let mut p = *src.get_pixel(sx, sy);
                        p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                        let old = img.get_pixel(px as u32, py as u32);
                        img.put_pixel(px as u32, py as u32, blend(*old, p));
                    }
                }
            }
        }
        Shape::Group { children } => {
            let mask_mode = if children.len() >= 2 {
                obj.effects.iter().find_map(|effect| match effect {
                    LiveEffect::MaskGroup {
                        enabled: true,
                        luminance,
                        invert,
                    } => Some((*luminance, *invert)),
                    _ => None,
                })
            } else {
                None
            };
            if let Some((luminance, invert)) = mask_mode {
                let Some((mask_child, body)) = children.split_last() else {
                    return;
                };
                let (width, height) = img.dimensions();
                let mut content =
                    image::RgbaImage::from_pixel(width, height, image::Rgba([0, 0, 0, 0]));
                for child in body {
                    draw_obj_depth(&mut content, child, alpha, symbols, depth);
                }
                let mut mask =
                    image::RgbaImage::from_pixel(width, height, image::Rgba([0, 0, 0, 0]));
                draw_obj_depth(&mut mask, mask_child, alpha, symbols, depth);
                for ((dst, src), mask_px) in
                    img.pixels_mut().zip(content.pixels()).zip(mask.pixels())
                {
                    let mask_alpha = mask_px[3] as f32 / 255.0;
                    let mut factor = if luminance {
                        let brightness = (0.299 * mask_px[0] as f32
                            + 0.587 * mask_px[1] as f32
                            + 0.114 * mask_px[2] as f32)
                            / 255.0;
                        mask_alpha * brightness
                    } else {
                        mask_alpha
                    };
                    if invert {
                        factor = 1.0 - factor;
                    }
                    let mut px = *src;
                    px.0[3] = (px.0[3] as f32 * factor).round().clamp(0.0, 255.0) as u8;
                    *dst = blend(*dst, px);
                }
            } else {
                for ch in children {
                    draw_obj_depth(img, ch, alpha, symbols, depth);
                }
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
                // Build the native chunks first: their tree's freshness
                // marker rides in the JSON so a later open can tell a
                // Fireworks edit from a FireCraft save.
                let native = fw_adapter::native_chunks_for_save(doc)?;
                // The schema version rides inside the document JSON as an
                // extra key: older readers keep it in their unknown fields,
                // and this build can refuse a file it cannot fully read.
                let mut value = serde_json::to_value(doc)
                    .map_err(|e| format!("Could not encode layered project: {e}"))?;
                if let Some(object) = value.as_object_mut() {
                    object.insert(
                        DOCUMENT_SCHEMA_KEY.to_string(),
                        serde_json::Value::from(DOCUMENT_SCHEMA_VERSION),
                    );
                    if let Some(marker) = fw_adapter::mkts_marker(&native) {
                        object.insert(
                            fw_adapter::NATIVE_MKTS_MARKER_KEY.to_string(),
                            serde_json::Value::from(marker),
                        );
                    }
                }
                let json = serde_json::to_vec(&value)
                    .map_err(|e| format!("Could not encode layered project: {e}"))?;
                bytes = embed_firecraft_payload_bytes(&bytes, &json)?;
                bytes = fw_adapter::splice_native_chunks(&bytes, &native)?;
            }
            Ok(bytes)
        }
    }
}

const FIRECRAFT_PNG_KEYWORD: &str = "FireCraft";

/// Key carrying the embedded document's schema version.
pub(crate) const DOCUMENT_SCHEMA_KEY: &str = "firecraft_schema";

/// The schema version this build writes (0 = files without the key).
pub(crate) const DOCUMENT_SCHEMA_VERSION: u32 = 1;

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

pub fn rasterize_selection(
    objs: &[Obj],
    lo: Vec2,
    hi: Vec2,
    symbols: &[SymbolDef],
) -> image::RgbaImage {
    rasterize_selection_inner(objs, lo, hi, symbols, 0)
}

fn rasterize_selection_inner(
    objs: &[Obj],
    lo: Vec2,
    hi: Vec2,
    symbols: &[SymbolDef],
    depth: usize,
) -> image::RgbaImage {
    let w = (hi.x - lo.x).ceil().max(4.0) as u32;
    let h = (hi.y - lo.y).ceil().max(4.0) as u32;
    let mut img = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]));
    for obj in objs {
        let mut local = obj.clone();
        local.translate(-lo);
        let alpha = (local.opacity * 255.0).round().clamp(0.0, 255.0) as u8;
        draw_obj_depth(&mut img, &local, alpha, symbols, depth);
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

#[cfg(test)]
mod svg_effect_tests {
    use super::obj_to_svg;
    use crate::doc::{LiveEffect, Obj, Shape};
    use eframe::egui::{Color32, Vec2};

    fn rect_with_shadow(enabled: bool) -> Obj {
        let mut obj = Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(20.0, 10.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::RED),
            None,
        );
        obj.effects.push(LiveEffect::DropShadow {
            distance: 5.0,
            angle_deg: 45.0,
            blur: 4.0,
            color: Color32::from_black_alpha(128),
            enabled,
        });
        obj
    }

    #[test]
    fn svg_export_carries_drop_shadows() {
        let mut id = 0;
        let svg = obj_to_svg(&rect_with_shadow(true), &[], &mut id, 0);
        assert!(svg.contains("feDropShadow"), "svg was {svg}");
        assert!(svg.contains("filter=\"url(#shadow_0)\""), "svg was {svg}");

        // A disabled effect is not exported.
        let mut id = 0;
        assert!(!obj_to_svg(&rect_with_shadow(false), &[], &mut id, 0).contains("feDropShadow"));
    }

    #[test]
    fn svg_export_embeds_bitmap_pixels() {
        let obj = Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: vec![
                    255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 0, 255,
                ]
                .into(),
                size: Vec2::new(2.0, 2.0),
                pixel_size: Vec2::new(2.0, 2.0),
            },
            None,
            None,
        );
        let mut id = 0;
        let svg = obj_to_svg(&obj, &[], &mut id, 0);
        assert!(svg.contains("data:image/png;base64,"), "svg was {svg}");
        assert!(svg.starts_with("<image"), "svg was {svg}");
    }
}
