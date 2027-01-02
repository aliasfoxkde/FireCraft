//! Dual-read adapter bridging `crates/io` + `crates/doc` (`.fw.png` / `mkTS` / `mkBT`)
//! with the `app` document model while preserving opaque `UnknownBag` and PNG chunks.

use crate::doc::{
    AnimationState, BlendMode, CowPixels, Document, Layer, NativeFireworksSource, Obj, Page,
    PathHandles, Shape, SymbolDef,
};
use crate::formats::{Format, extract_firecraft_payload};
use doc::model::{
    Contour, GroupObject, ImageObject, PathObject, SliceObject, SymbolInstanceObject, TextObject,
    TileRef,
};
use doc::registry::ObjectData;
use eframe::egui::{Color32, Vec2};
use std::path::Path;

/// Errors that can occur during document conversion between app and core models.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ConversionError {
    /// A feature is not yet supported in the canonical model.
    UnsupportedFeature {
        feature: String,
        object_kind: Option<String>,
    },
    /// Invalid data that cannot be converted.
    InvalidData { field: String, value: String },
}

impl std::fmt::Display for ConversionError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            ConversionError::UnsupportedFeature {
                feature,
                object_kind,
            } => {
                write!(f, "Unsupported feature: {}", feature)?;
                if let Some(kind) = object_kind {
                    write!(f, " on {}", kind)?;
                }
                Ok(())
            }
            ConversionError::InvalidData { field, value } => {
                write!(f, "Invalid data for {}: {}", field, value)
            }
        }
    }
}

impl std::error::Error for ConversionError {}

/// Maximum canvas width or height accepted from untrusted files.
pub const MAX_CANVAS_DIM: f32 = 32_768.0;
/// Maximum page count accepted from untrusted files.
pub const MAX_DOC_PAGES: usize = 256;
/// Maximum layer count per page accepted from untrusted files.
pub const MAX_DOC_LAYERS: usize = 512;
/// Maximum total object count accepted from untrusted files.
pub const MAX_DOC_OBJECTS: usize = 50_000;
/// Maximum decoded raster pixel count (~256 MiB RGBA8).
pub const MAX_IMAGE_PIXELS: u64 = 64_000_000;
/// Maximum polygon side count expanded by the app-to-core adapter.
pub const MAX_POLYGON_SIDES: u32 = 1_024;

/// Validates document dimensions and structural counts against hostile-input limits.
pub fn validate_document_bounds(doc: &Document) -> Result<(), String> {
    if !doc.width.is_finite()
        || !doc.height.is_finite()
        || doc.width <= 0.0
        || doc.height <= 0.0
        || doc.width > MAX_CANVAS_DIM
        || doc.height > MAX_CANVAS_DIM
    {
        return Err(format!(
            "Canvas dimensions {}x{} exceed allowed bounds (1..={MAX_CANVAS_DIM})",
            doc.width, doc.height
        ));
    }
    if doc.pages.is_empty() || doc.pages.len() > MAX_DOC_PAGES {
        return Err(format!(
            "Page count {} is outside allowed bounds (1..={MAX_DOC_PAGES})",
            doc.pages.len()
        ));
    }
    let mut total_objects = 0usize;
    for page in &doc.pages {
        if !page.width.is_finite()
            || !page.height.is_finite()
            || page.width <= 0.0
            || page.height <= 0.0
            || page.width > MAX_CANVAS_DIM
            || page.height > MAX_CANVAS_DIM
        {
            return Err(format!(
                "Page '{}' dimensions {}x{} exceed allowed bounds (1..={MAX_CANVAS_DIM})",
                page.name, page.width, page.height
            ));
        }
        if page.layers.len() > MAX_DOC_LAYERS {
            return Err(format!(
                "Page '{}' layer count {} exceeds limit ({MAX_DOC_LAYERS})",
                page.name,
                page.layers.len()
            ));
        }
        for layer in &page.layers {
            total_objects = total_objects.saturating_add(layer.objects.len());
            if total_objects > MAX_DOC_OBJECTS {
                return Err(format!(
                    "Document object count exceeds limit ({MAX_DOC_OBJECTS})"
                ));
            }
        }
    }
    Ok(())
}

/// Detected input container/format for `open_bytes`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DetectedFormat {
    /// Native Fireworks `.fw.png` carrying an `mkTS` node tree chunk.
    NativeFireworksPng,
    /// FireCraft PNG carrying an `iTXt` `firecraft` JSON payload.
    FireCraftJsonPng,
    /// Plain raster image (PNG without `mkTS`/`firecraft`, JPEG, GIF, WebP, BMP, TIFF, ICO).
    PlainRaster,
    /// Vector SVG document.
    Svg,
}

/// Returns `true` when `bytes` is a valid PNG containing Fireworks private chunks (`mkTS`, etc.).
pub fn is_fireworks_bytes(bytes: &[u8]) -> bool {
    fwpng::chunk::parse_chunks(bytes)
        .map(|chunks| fwpng::chunk::is_fireworks(&chunks))
        .unwrap_or(false)
}

/// The `iTXt` key recording the `mkTS` freshness marker the payload was
/// written with. A native tree whose marker differs was edited outside
/// FireCraft (for example by Fireworks) and must win over stale JSON.
pub(crate) const NATIVE_MKTS_MARKER_KEY: &str = "firecraft_native_mkts";

/// A stable, dependency-free marker of a native tree: total `mkTS`
/// payload length plus a 64-bit FNV-1a hash over its chunks in file
/// order. This is a freshness discriminator, not a security boundary.
pub fn mkts_marker(chunks: &[fwpng::chunk::RawChunk]) -> Option<String> {
    let mut len = 0usize;
    let mut hash = 0xcbf2_9ce4_8422_2325u64;
    let mut found = false;
    for chunk in chunks {
        if &chunk.ctype != b"mkTS" {
            continue;
        }
        found = true;
        len = len.saturating_add(chunk.data.len());
        for byte in &chunk.data {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
    }
    found.then(|| format!("len={len};fnv1a64={hash:016x}"))
}

/// [`mkts_marker`] over a file's chunk stream, if it carries a tree.
pub fn bytes_mkts_marker(bytes: &[u8]) -> Option<String> {
    fwpng::chunk::parse_chunks(bytes)
        .ok()
        .and_then(|chunks| mkts_marker(&chunks))
}

/// Inspects `name` and leading `bytes` to select the non-destructive format adapter.
///
/// When a file carries both representations, the layered payload wins only
/// when it records the current `mkTS` marker. A different marker means the
/// native tree changed after the JSON was written, so the native tree is
/// authoritative; a missing marker is a legacy file and keeps the historic
/// JSON precedence.
pub fn detect_format(name: &Path, bytes: &[u8]) -> DetectedFormat {
    if Format::from_path(name) == Format::Svg {
        return DetectedFormat::Svg;
    }
    if let Some(payload) = extract_firecraft_payload(bytes) {
        if is_fireworks_bytes(bytes) {
            // Targeted byte search for the marker key instead of full JSON parse.
            let marker_key = format!("\"{}\"", NATIVE_MKTS_MARKER_KEY);
            if let Some(key_pos) = payload
                .windows(marker_key.len())
                .position(|w| w == marker_key.as_bytes())
            {
                // Skip the colon separator (and any whitespace) after the key.
                let mut value_start = key_pos + marker_key.len();
                while value_start < payload.len()
                    && matches!(payload[value_start], b':' | b' ' | b'\t' | b'\r' | b'\n')
                {
                    value_start += 1;
                }
                if value_start < payload.len() && payload[value_start] == b'"' {
                    if let Some(value_end) = payload[value_start + 1..]
                        .iter()
                        .position(|&b| b == b'"')
                        .map(|p| value_start + 1 + p)
                    {
                        let recorded =
                            String::from_utf8_lossy(&payload[value_start + 1..value_end]);
                        let matches_native_tree =
                            bytes_mkts_marker(bytes).as_deref() == Some(&recorded);
                        if !matches_native_tree {
                            return DetectedFormat::NativeFireworksPng;
                        }
                    }
                } else {
                    // Malformed marker (not a string value) — trust native tree.
                    return DetectedFormat::NativeFireworksPng;
                }
            }
        }
        return DetectedFormat::FireCraftJsonPng;
    }
    if is_fireworks_bytes(bytes) {
        return DetectedFormat::NativeFireworksPng;
    }
    DetectedFormat::PlainRaster
}

/// Opens a native Fireworks `.fw.png` via `io::fireworks::open` and maps its
/// `doc::Document` into `app::doc::Document`.
pub fn open_fireworks_bytes(path: &Path, bytes: &[u8]) -> Result<Document, String> {
    let loaded = io::fireworks::open(bytes)
        .map_err(|e| format!("Could not decode Fireworks document: {e}"))?;
    let mut doc = from_core_document(&loaded.document, path)
        .map_err(|e| format!("Could not convert document: {e}"))?;
    validate_document_bounds(&doc)?;
    doc.native_source = Some(NativeFireworksSource {
        mkts_marker: mkts_marker(&loaded.chunks),
        chunks: loaded.chunks,
        unknown: loaded.unknown,
    });
    Ok(doc)
}

/// Attaches the native chunk stream and unknown-node bag from `bytes` to a
/// document opened through the layered JSON path, so a later save keeps
/// opaque Fireworks data even when the JSON representation was authoritative.
/// A native decode failure is not fatal here: the JSON document still opens.
pub fn attach_native_source(doc: &mut Document, bytes: &[u8], trusted_tree: bool) {
    if doc.native_source.is_some() || !is_fireworks_bytes(bytes) {
        return;
    }
    if let Ok(loaded) = io::fireworks::open(bytes) {
        doc.native_source = Some(NativeFireworksSource {
            // A legacy payload with no recorded marker cannot prove the
            // native tree is in sync; leave the marker unset so a save
            // regenerates the tree from the JSON it chose to trust.
            mkts_marker: trusted_tree.then(|| mkts_marker(&loaded.chunks)).flatten(),
            chunks: loaded.chunks,
            unknown: loaded.unknown,
        });
    }
}

/// Parses a native Fireworks `.fw.png` with `io::fireworks::open` and re-emits it
/// with `io::fireworks::save`, preserving `UnknownBag` and opaque PNG chunks.
#[cfg(test)]
pub fn round_trip_fireworks_chunks(bytes: &[u8]) -> Result<Vec<u8>, String> {
    let loaded = io::fireworks::open(bytes)
        .map_err(|e| format!("Could not decode Fireworks document: {e}"))?;
    io::fireworks::save(&loaded.document, &loaded.unknown, &loaded.chunks)
        .map_err(|e| format!("Could not re-encode Fireworks document: {e}"))
}

/// Converts a `crates/doc` [`doc::Document`] into an `app::doc::Document`.
///
/// Returns `Err` if the document contains features that cannot be represented
/// in the app model without loss.
pub fn from_core_document(core: &doc::Document, path: &Path) -> Result<Document, ConversionError> {
    let doc_w = (core.info.canvas.width as f32).max(1.0);
    let doc_h = (core.info.canvas.height as f32).max(1.0);
    let mut out = Document::new(doc_w, doc_h);
    out.dpi = (core.info.canvas.resolution.round() as u32).clamp(36, 1200);
    out.dirty = false;
    out.file_path = Some(path.to_path_buf());
    out.name = path
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Fireworks.fw.png")
        .to_string();

    out.symbols = core
        .symbols
        .iter()
        .enumerate()
        .map(|(idx, sym)| {
            let objects = {
                let mut objects = Vec::new();
                for layer in &sym.layers.layers {
                    if let Some(cell) = layer.cells.first() {
                        for &id in &cell.elements {
                            objects.push(convert_object_by_id(core, id, 0)?);
                        }
                    }
                }
                objects
            };
            Ok(SymbolDef {
                id: usize::try_from(sym.symbol_number).unwrap_or(idx + 1),
                name: if sym.name.is_empty() {
                    format!("Symbol {}", idx + 1)
                } else {
                    sym.name.clone()
                },
                kind: format!("{:?}", sym.symbol_type),
                // The definition's artwork: the objects of state 0, in layer
                // order. Without them an imported symbol instance draws
                // nothing.
                objects,
            })
        })
        .collect::<Result<Vec<_>, ConversionError>>()?;

    if core.pages.is_empty() {
        let mut page = Page::new("Page 1", doc_w, doc_h);
        page.layers = convert_layer_list(core, &core.shared_layers.layers, 0)?;
        if page.layers.is_empty() {
            page.layers.push(Layer::new("Layer 1"));
        }
        page.guides_h = core.guides.horizontal.iter().map(|&v| v as f32).collect();
        page.guides_v = core.guides.vertical.iter().map(|&v| v as f32).collect();
        page.sync_state();
        out.pages = vec![page];
        return Ok(out);
    }

    let mut pages = Vec::with_capacity(core.pages.len());
    for (idx, src_page) in core.pages.iter().enumerate() {
        let pw = if src_page.info.canvas.width > 0.0 {
            src_page.info.canvas.width as f32
        } else {
            doc_w
        };
        let ph = if src_page.info.canvas.height > 0.0 {
            src_page.info.canvas.height as f32
        } else {
            doc_h
        };
        let page_name = src_page
            .name
            .clone()
            .filter(|s| !s.is_empty())
            .unwrap_or_else(|| format!("Page {}", idx + 1));
        let mut page = Page::new(&page_name, pw, ph);
        page.bg_color = abgr_to_color32(src_page.info.canvas.background_raw);
        page.guides_h = src_page
            .guides
            .horizontal
            .iter()
            .map(|&v| v as f32)
            .collect();
        page.guides_v = src_page.guides.vertical.iter().map(|&v| v as f32).collect();

        let state_count = src_page
            .layers
            .layers
            .iter()
            .map(|l| l.cells.len())
            .max()
            .unwrap_or(1)
            .max(1);

        let mut states = Vec::with_capacity(state_count);
        for state_idx in 0..state_count {
            let mut st = AnimationState::new(&format!("State {}", state_idx + 1));
            let delay = src_page
                .info
                .frame_durations
                .get(state_idx)
                .copied()
                .unwrap_or(doc::model::DEFAULT_FRAME_DURATION);
            st.delay_cs = u32::try_from(delay.max(1)).unwrap_or(10);
            st.layers = convert_layer_list(core, &src_page.layers.layers, state_idx)?;
            if st.layers.is_empty() {
                st.layers.push(Layer::new("Layer 1"));
            }
            states.push(st);
        }
        page.layers = states[0].layers.clone();
        page.states = states;
        page.current_state = 0;
        pages.push(page);
    }

    out.pages = pages;
    out.current_page = 0;
    if core.info.canvas.width <= 0.0
        && let Some(first) = out.pages.first()
    {
        out.width = first.width;
        out.height = first.height;
    }
    Ok(out)
}

fn convert_layer_list(
    core: &doc::Document,
    layers: &[doc::model::Layer],
    state_idx: usize,
) -> Result<Vec<Layer>, ConversionError> {
    let mut out = Vec::with_capacity(layers.len());
    for src_layer in layers {
        let mut layer = if src_layer.has_url {
            Layer::web_layer()
        } else {
            Layer::new(&src_layer.name)
        };
        layer.name = src_layer.name.clone();
        if let Some(cell) = src_layer.cells.get(state_idx) {
            layer.visible = cell.visible;
            layer.locked = cell.locked;
            for &id in &cell.elements {
                layer.objects.push(convert_object_by_id(core, id, 0)?);
            }
        }
        out.push(layer);
    }
    Ok(out)
}

fn convert_object_by_id(
    core: &doc::Document,
    id: doc::ObjectId,
    depth: usize,
) -> Result<Obj, ConversionError> {
    if depth > 64 {
        return Err(ConversionError::InvalidData {
            field: "object_depth".to_string(),
            value: format!("depth {} exceeds maximum 64", depth),
        });
    }
    let data = core
        .registry
        .get(id)
        .ok_or_else(|| ConversionError::InvalidData {
            field: "object_id".to_string(),
            value: format!("object ID {:?} not found in registry", id),
        })?;
    match data {
        ObjectData::Path(p) => convert_path(p),
        ObjectData::Text(t) => convert_text(t),
        ObjectData::Group(g) => convert_group(core, g, depth + 1),
        ObjectData::Image(img) => Ok(convert_image(core, img)),
        ObjectData::Slice(s) => convert_slice(s),
        ObjectData::SymbolInstance(sym) => Ok(convert_symbol_instance(sym)),
    }
}

fn convert_path(p: &PathObject) -> Result<Obj, ConversionError> {
    if p.contours.len() > 1 {
        return Err(ConversionError::UnsupportedFeature {
            feature: "multiple path contours".to_string(),
            object_kind: Some("Path".to_string()),
        });
    }
    let mut points = Vec::new();
    let mut handles = Vec::new();
    let mut closed = false;
    if let Some(Contour {
        closed: c,
        points: pts,
        ..
    }) = p.contours.first()
    {
        closed = *c;
        for pt in pts {
            let anchor = Vec2::new(pt.anchor.x as f32, pt.anchor.y as f32);
            let incoming = pt
                .primary
                .map(|c| Vec2::new(c.x as f32, c.y as f32) - anchor)
                .unwrap_or(Vec2::ZERO);
            let outgoing = pt
                .secondary
                .map(|c| Vec2::new(c.x as f32, c.y as f32) - anchor)
                .unwrap_or(Vec2::ZERO);
            points.push(anchor);
            handles.push(PathHandles { incoming, outgoing });
        }
    }
    let (fill, stroke) = match &p.paint {
        Some(paint) => (
            color_if_nonzero(paint.fill_raw),
            color_if_nonzero(paint.stroke_raw),
        ),
        None => (Some(Color32::from_rgb(120, 120, 140)), None),
    };
    let point_bounds = match &p.primitive {
        Some(prim) => (
            Vec2::new(prim.rect.x0 as f32, prim.rect.y0 as f32),
            Vec2::new(prim.rect.x1 as f32, prim.rect.y1 as f32),
        ),
        None => bounds_of_points(&points),
    };
    let shape = match &p.primitive {
        Some(prim) => Shape::Rect {
            min: Vec2::new(prim.rect.x0 as f32, prim.rect.y0 as f32),
            max: Vec2::new(prim.rect.x1 as f32, prim.rect.y1 as f32),
            corner_radius: prim.radius as f32,
            filled: p.paint.as_ref().is_some_and(|paint| paint.fill_raw != 0),
        },
        None => Shape::Path {
            points,
            closed,
            handles,
        },
    };
    let mut obj = Obj::new(shape, fill, stroke);
    let (lo, hi) = obj.bounds().unwrap_or(point_bounds);
    if let Some(fill_def) = p.paint.as_ref().and_then(|paint| paint.fill.as_ref())
        && let Some(gradient) = fill_def.gradient.as_ref()
    {
        let mut restored = app_gradient_from_native(gradient, fill_def.shape)?;
        let size = hi - lo;
        if size.x.abs() > 1.0e-4 && size.y.abs() > 1.0e-4 {
            if let Some(start) = p.fill_start {
                restored.start_pos = Vec2::new(
                    (start.x as f32 - lo.x) / size.x,
                    (start.y as f32 - lo.y) / size.y,
                );
            }
            if let Some(end) = p.fill_end {
                restored.end_pos = Vec2::new(
                    (end.x as f32 - lo.x) / size.x,
                    (end.y as f32 - lo.y) / size.y,
                );
            }
            if let Some(third) = p.fill_third {
                restored.third_pos = Some(Vec2::new(
                    (third.x as f32 - lo.x) / size.x,
                    (third.y as f32 - lo.y) / size.y,
                ));
            }
        } else if let (Some(start), Some(end)) = (p.fill_start, p.fill_end) {
            // Degenerate bounds: the axis direction is still meaningful.
            restored.start_pos = Vec2::new(start.x as f32, start.y as f32);
            restored.end_pos = Vec2::new(end.x as f32, end.y as f32);
        }
        obj.gradient = Some(restored);
    }
    obj.native_effects = p.effects.clone();
    apply_common_meta(
        &mut obj,
        p.name.as_deref(),
        p.visible,
        p.locked,
        p.opacity,
        p.blend,
    );
    Ok(obj)
}

/// Bounds of a point list, falling back to a unit box for empty input.
fn bounds_of_points(points: &[Vec2]) -> (Vec2, Vec2) {
    let Some(first) = points.first() else {
        return (Vec2::ZERO, Vec2::splat(1.0));
    };
    let mut lo = *first;
    let mut hi = *first;
    for point in &points[1..] {
        lo = lo.min(*point);
        hi = hi.max(*point);
    }
    (lo, hi)
}

/// The app's gradient kind for one native fill shape. Shapes the app has no
/// distinct counterpart for keep their nearest base so the ramp still renders;
/// the native identity is not recoverable from the app model.
///
/// Returns `Err` for shapes that have no app counterpart and would lose
/// information during conversion.
fn gradient_kind_from_shape(
    shape: doc::model::FillShape,
) -> Result<crate::doc::GradientKind, ConversionError> {
    use crate::doc::GradientKind as K;
    use doc::model::FillShape as S;
    match shape {
        S::Linear => Ok(K::Linear),
        S::Radial => Ok(K::Radial),
        S::Conical => Ok(K::Cone),
        S::Satin => Ok(K::Satin),
        S::Folds => Ok(K::Folds),
        S::Elliptical => Ok(K::Ellipse),
        S::Rectangular => Ok(K::Rectangle),
        S::Bars => Ok(K::Bars),
        S::Ripple => Ok(K::Ripples),
        S::Waves => Ok(K::Waves),
        S::Contour => Ok(K::Contour),
        // "pinched radial" has no app counterpart.
        S::Pinch => Err(ConversionError::UnsupportedFeature {
            feature: "pinched radial gradient".to_string(),
            object_kind: Some("gradient fill".to_string()),
        }),
        // Solid/pattern/web-dither fills carry no app gradient.
        S::Solid | S::Pattern | S::WebDither => Err(ConversionError::UnsupportedFeature {
            feature: format!("{:?} fill", shape),
            object_kind: Some("gradient fill".to_string()),
        }),
    }
}

/// The native fill shape written for one app gradient kind. Kinds without an
/// exact native counterpart degrade to the closest base shape.
fn fill_shape_from_gradient_kind(kind: crate::doc::GradientKind) -> doc::model::FillShape {
    use crate::doc::GradientKind as K;
    use doc::model::FillShape as S;
    match kind {
        K::Linear => S::Linear,
        K::Radial => S::Radial,
        K::Rectangle => S::Rectangular,
        K::Cone => S::Conical,
        K::Contour => S::Contour,
        K::Satin => S::Satin,
        K::Folds => S::Folds,
        K::Ellipse => S::Elliptical,
        K::Bars => S::Bars,
        K::Ripples => S::Ripple,
        K::Waves => S::Waves,
        // No native diamond/reflected/starburst shape: keep the ramp on the
        // nearest base rather than inventing a node.
        K::Diamond => S::Radial,
        K::Reflected => S::Linear,
        K::Starburst => S::Radial,
    }
}

/// The alpha byte of an `FGCi` value is coverage on an alpha ramp.
fn alpha_of_raw(raw: i64) -> u8 {
    ((raw as u32) >> 24) as u8
}

/// Converts a native `FGLv` gradient into the app model without dropping the
/// RGB ramp, the independent alpha ramp, or the legacy vertex ramp.
///
/// Returns `Err` if the gradient shape has no app counterpart.
fn app_gradient_from_native(
    gradient: &doc::model::Gradient,
    shape: doc::model::FillShape,
) -> Result<crate::doc::GradientFill, ConversionError> {
    let rgb = if gradient.rgb.is_empty() {
        &gradient.vertices
    } else {
        &gradient.rgb
    };
    let first = rgb
        .first()
        .map_or(Color32::BLACK, |s| abgr_to_color32(s.color_raw));
    let last = rgb
        .last()
        .map_or(Color32::WHITE, |s| abgr_to_color32(s.color_raw));
    let mut out = crate::doc::GradientFill::new(first, last);
    out.kind = gradient_kind_from_shape(shape)?;

    let count = rgb.len().min(crate::doc::MAX_GRADIENT_STOPS);
    for (slot, stop) in out.stops.iter_mut().zip(rgb.iter().take(count)) {
        *slot = crate::doc::GradientStop {
            offset: (stop.position as f32).clamp(0.0, 1.0),
            color: abgr_to_color32(stop.color_raw),
        };
    }
    if count >= 2 {
        out.stop_count = count as u8;
    }

    let alpha_count = gradient.alpha.len().min(crate::doc::MAX_OPACITY_STOPS);
    for (slot, stop) in out
        .opacity_stops
        .iter_mut()
        .zip(gradient.alpha.iter().take(alpha_count))
    {
        *slot = crate::doc::OpacityStop {
            offset: (stop.position as f32).clamp(0.0, 1.0),
            opacity: f32::from(alpha_of_raw(stop.color_raw)) / 255.0,
        };
    }
    if alpha_count == 1 {
        out.opacity_stops[1] = crate::doc::OpacityStop {
            offset: 1.0,
            opacity: out.opacity_stops[0].opacity,
        };
        out.opacity_stop_count = 2;
    } else if alpha_count >= 2 {
        out.opacity_stop_count = alpha_count as u8;
    }

    let vertex_count = gradient.vertices.len().min(crate::doc::MAX_GRADIENT_STOPS);
    for (slot, stop) in out
        .vertices
        .iter_mut()
        .zip(gradient.vertices.iter().take(vertex_count))
    {
        *slot = crate::doc::GradientStop {
            offset: (stop.position as f32).clamp(0.0, 1.0),
            color: abgr_to_color32(stop.color_raw),
        };
    }
    out.vertex_count = vertex_count as u8;
    out.preserved_vertex_prefix = gradient
        .vertices
        .iter()
        .take(vertex_count)
        .map(|stop| crate::doc::PreservedGradientVertex {
            position: stop.position,
            color_raw: stop.color_raw,
        })
        .collect();
    out.preserved_extra_vertices = gradient
        .vertices
        .iter()
        .skip(vertex_count)
        .map(|stop| crate::doc::PreservedGradientVertex {
            position: stop.position,
            color_raw: stop.color_raw,
        })
        .collect();
    Ok(out)
}

fn convert_text(t: &TextObject) -> Result<Obj, ConversionError> {
    if t.runs
        .windows(2)
        .any(|runs| runs[0].changes != runs[1].changes)
    {
        return Err(ConversionError::UnsupportedFeature {
            feature: "multiple text run styles".to_string(),
            object_kind: Some("Text".to_string()),
        });
    }
    let text = t
        .runs
        .iter()
        .map(|r| r.text.as_str())
        .collect::<Vec<_>>()
        .join("");
    let first = t.runs.first();
    let size = first
        .and_then(|r| r.changes.size)
        .or_else(|| t.style.as_ref().and_then(|s| s.size))
        .unwrap_or(16.0) as f32;
    let font_family = first
        .and_then(|r| r.changes.font.clone())
        .or_else(|| t.style.as_ref().and_then(|s| s.font.clone()))
        .unwrap_or_else(|| "Sans".to_string());
    let bold = first
        .and_then(|r| r.changes.bold)
        .or_else(|| t.style.as_ref().and_then(|s| s.bold))
        .unwrap_or(false);
    let italic = first
        .and_then(|r| r.changes.italic)
        .or_else(|| t.style.as_ref().and_then(|s| s.italic))
        .unwrap_or(false);
    let fill = first
        .and_then(|r| r.changes.fill_raw)
        .or_else(|| t.style.as_ref().and_then(|s| s.fill_raw))
        .map(abgr_to_color32)
        .or(Some(Color32::BLACK));
    let mut obj = Obj::new(
        Shape::Text {
            at: Vec2::new(t.frame.x0 as f32, t.frame.y0 as f32),
            text,
            size: size.max(1.0),
            bold,
            italic,
            font_family,
        },
        fill,
        None,
    );
    obj.native_effects = t.effects.clone();
    apply_common_meta(
        &mut obj,
        t.name.as_deref(),
        t.visible,
        t.locked,
        t.opacity,
        t.blend,
    );
    Ok(obj)
}

fn convert_group(
    core: &doc::Document,
    g: &GroupObject,
    depth: usize,
) -> Result<Obj, ConversionError> {
    if g.group_type != 0 || g.mask_hidden || g.mask_linked == Some(false) || g.stack_mode.is_some()
    {
        return Err(ConversionError::UnsupportedFeature {
            feature: "group mask state".to_string(),
            object_kind: Some("Group".to_string()),
        });
    }
    let mut children = Vec::with_capacity(g.children.len());
    for &cid in &g.children {
        children.push(convert_object_by_id(core, cid, depth)?);
    }
    let mut obj = Obj::new(Shape::Group { children }, None, None);
    obj.native_effects = g.effects.clone();
    apply_common_meta(
        &mut obj,
        g.name.as_deref(),
        g.visible,
        g.locked,
        g.opacity,
        g.blend,
    );
    Ok(obj)
}

fn convert_image(core: &doc::Document, img: &ImageObject) -> Obj {
    if img.pixels.0 <= 0
        || img.pixels.1 <= 0
        || (img.pixels.0 as u64).saturating_mul(img.pixels.1 as u64) > MAX_IMAGE_PIXELS
    {
        return Obj::new(
            Shape::Bitmap {
                at: Vec2::new(img.location.x as f32, img.location.y as f32),
                pixels: CowPixels::from(vec![0, 0, 0, 0]),
                size: Vec2::new(1.0, 1.0),
                pixel_size: Vec2::new(1.0, 1.0),
            },
            None,
            None,
        );
    }
    let w = img.pixels.0 as u32;
    let h = img.pixels.1 as u32;
    let total_bytes = (w as usize).saturating_mul(h as usize).saturating_mul(4);
    let mut rgba = vec![0u8; total_bytes];
    let tile_sz = img.tile_size.max(1) as u32;
    let cols = w.div_ceil(tile_sz).max(1);
    for (idx, tile_ref) in img.tiles.iter().enumerate() {
        let tx = (idx as u32) % cols;
        let ty = (idx as u32) / cols;
        let ox = tx * tile_sz;
        let oy = ty * tile_sz;
        match tile_ref {
            TileRef::Tile(tid) => {
                if let Some(tile) = core.tiles.get(*tid) {
                    let tile_side = raster::tile::TILE_SIDE as u32;
                    let tw = tile_side.min(w.saturating_sub(ox));
                    let th = tile_side.min(h.saturating_sub(oy));
                    let pixels = tile.pixels();
                    for row in 0..th {
                        let dst_start = (((oy + row) * w + ox) as usize) * 4;
                        let src_start = (row * tile_side) as usize * 4;
                        let len = (tw as usize) * 4;
                        if dst_start + len <= rgba.len() && src_start + len <= pixels.len() {
                            rgba[dst_start..dst_start + len]
                                .copy_from_slice(&pixels[src_start..src_start + len]);
                        }
                    }
                }
            }
            TileRef::Matte(raw) => {
                let c = abgr_to_color32(*raw);
                let tw = tile_sz.min(w.saturating_sub(ox));
                let th = tile_sz.min(h.saturating_sub(oy));
                for row in 0..th {
                    for col in 0..tw {
                        let dst = (((oy + row) * w + (ox + col)) as usize) * 4;
                        if dst + 4 <= rgba.len() {
                            rgba[dst] = c.r();
                            rgba[dst + 1] = c.g();
                            rgba[dst + 2] = c.b();
                            rgba[dst + 3] = c.a();
                        }
                    }
                }
            }
        }
    }
    let mut obj = Obj::new(
        Shape::Bitmap {
            at: Vec2::new(img.location.x as f32, img.location.y as f32),
            pixels: CowPixels::from(rgba),
            size: Vec2::new(w as f32, h as f32),
            pixel_size: Vec2::new(w as f32, h as f32),
        },
        None,
        None,
    );
    obj.native_effects = img.effects.clone();
    apply_common_meta(
        &mut obj,
        img.name.as_deref(),
        img.visible,
        img.locked,
        img.opacity,
        img.blend,
    );
    obj
}

fn convert_slice(s: &SliceObject) -> Result<Obj, ConversionError> {
    let name_matches_internal = s
        .internal_name
        .as_ref()
        .is_none_or(|internal| s.name.as_ref().is_some_and(|name| name == internal));
    if !s.contours.is_empty() {
        return Err(ConversionError::UnsupportedFeature {
            feature: "polygon slice contours".to_string(),
            object_kind: Some("Slice".to_string()),
        });
    }
    if !name_matches_internal
        || s.label.is_some()
        || s.td_text.is_some()
        || s.symbol_number.is_some()
        || s.background.is_some()
        || !s.behaviors.is_empty()
        || !s.custom_data.is_empty()
        || s.export.is_some()
        || s.fill_raw != 0
    {
        return Err(ConversionError::UnsupportedFeature {
            feature: "extended slice data".to_string(),
            object_kind: Some("Slice".to_string()),
        });
    }
    let mut obj = Obj::new(
        Shape::Slice {
            min: Vec2::new(s.frame.x0 as f32, s.frame.y0 as f32),
            max: Vec2::new(s.frame.x1 as f32, s.frame.y1 as f32),
            url: s.link.clone().unwrap_or_default(),
            alt: s.alt.clone().unwrap_or_default(),
            target: String::new(),
            format: "PNG32".to_string(),
            is_hotspot: s.shape != 0 || s.slice_type.is_none(),
            hotspot_shape: match s.shape {
                1 => crate::doc::HotspotShape::Circle,
                2 => crate::doc::HotspotShape::Polygon,
                _ => crate::doc::HotspotShape::Rectangle,
            },
            behaviors: Vec::new(),
        },
        None,
        None,
    );
    if let Some(name) = &s.name {
        obj.name = name.clone();
    }
    Ok(obj)
}

fn convert_symbol_instance(sym: &SymbolInstanceObject) -> Obj {
    let symbol_id = usize::try_from(sym.symbol_number.saturating_sub(1)).unwrap_or(0);
    let [sx, _, _, sy, tx, ty] = sym.transform.as_coeffs();
    let mut obj = Obj::new(
        Shape::SymbolInstance {
            symbol_id,
            at: Vec2::new(tx as f32, ty as f32),
            scale: Vec2::new(sx as f32, sy as f32),
            size: Vec2::splat(64.0),
        },
        None,
        None,
    );
    obj.locked = sym.locked;
    if let Some(name) = &sym.name {
        obj.name = name.clone();
    }
    obj
}

fn apply_common_meta(
    obj: &mut Obj,
    name: Option<&str>,
    visible: bool,
    locked: bool,
    opacity: i64,
    blend: i64,
) {
    if let Some(n) = name
        && !n.is_empty()
    {
        obj.name = n.to_string();
    }
    obj.visible = visible;
    obj.locked = locked;
    obj.opacity = ((opacity as f32) / 1000.0).clamp(0.0, 1.0);
    obj.blend_mode = match blend {
        1 => BlendMode::Multiply,
        2 => BlendMode::Screen,
        3 => BlendMode::Overlay,
        4 => BlendMode::Darken,
        5 => BlendMode::Lighten,
        6 => BlendMode::Difference,
        7 => BlendMode::Average,
        8 => BlendMode::Dissolve,
        9 => BlendMode::ColorBurn,
        10 => BlendMode::InverseColorBurn,
        11 => BlendMode::SoftBurn,
        12 => BlendMode::LinearBurn,
        13 => BlendMode::ColorDodge,
        14 => BlendMode::InverseColorDodge,
        15 => BlendMode::SoftDodge,
        16 => BlendMode::LinearDodge,
        17 => BlendMode::SoftLight,
        18 => BlendMode::FuzzyLight,
        19 => BlendMode::HardLight,
        20 => BlendMode::VividLight,
        21 => BlendMode::LinearLight,
        22 => BlendMode::PinLight,
        23 => BlendMode::HardMix,
        24 => BlendMode::Exclusion,
        25 => BlendMode::Negation,
        26 => BlendMode::Hue,
        27 => BlendMode::Saturation,
        28 => BlendMode::Color,
        29 => BlendMode::Luminosity,
        _ => BlendMode::Normal,
    };
}

fn color_if_nonzero(raw: i64) -> Option<Color32> {
    if raw == 0 {
        None
    } else {
        Some(abgr_to_color32(raw))
    }
}

/// Decodes a Fireworks `FCLi`/`BCLi`/`FGCi`/`BGCi` color integer (`0xAARRGGBB` ARGB,
/// confirmed against genuine Adobe Fireworks CS6 `Fw_layer_test.fw.png`).
fn abgr_to_color32(raw: i64) -> Color32 {
    let u = raw as u32;
    let b = (u & 0xFF) as u8;
    let g = ((u >> 8) & 0xFF) as u8;
    let r = ((u >> 16) & 0xFF) as u8;
    let a = ((u >> 24) & 0xFF) as u8;
    Color32::from_rgba_unmultiplied(
        r,
        g,
        b,
        if a == 0 && (u & 0x00FF_FFFF) != 0 {
            255
        } else {
            a
        },
    )
}

/// Encodes an RGBA8 color as a Fireworks `0xAARRGGBB` ARGB integer.
fn color32_to_abgr(c: Color32) -> i64 {
    let [r, g, b, a] = c.to_srgba_unmultiplied();
    let (r, g, b, a) = (i64::from(r), i64::from(g), i64::from(b), i64::from(a));
    (a << 24) | (r << 16) | (g << 8) | b
}

/// Converts an `app::doc::Document` into a `crates/doc` [`doc::Document`] so saved
/// `.fw.png` files carry real Adobe Fireworks `mkTS` + `mkBT` editable layers/text/vectors.
///
/// Returns `Err` if the document contains features that cannot be represented
/// in the canonical model without loss.
pub fn to_core_document(src: &Document) -> Result<doc::Document, ConversionError> {
    let mut core = doc::Document::default();
    // Match genuine Adobe Fireworks CS6 MKBv header (VRSi{a}, VRMi{1}).
    core.info.version = Some(10);
    core.info.revision = Some(1);
    core.info.canvas = doc::model::Canvas {
        x: 0.0,
        y: 0.0,
        width: f64::from(src.width.max(1.0)),
        height: f64::from(src.height.max(1.0)),
        resolution: f64::from(src.dpi.max(1)),
        resolution_unit: 0,
        background_raw: 0xFFFF_FFFF,
    };

    for page in &src.pages {
        let mut core_layers = Vec::with_capacity(page.layers.len());
        let states = if page.states.is_empty() {
            vec![crate::doc::AnimationState {
                name: "State 1".to_string(),
                delay_cs: 10,
                layers: page.layers.clone(),
            }]
        } else {
            page.states.clone()
        };
        for (li, layer) in page.layers.iter().enumerate() {
            let mut cells = Vec::with_capacity(states.len());
            for (si, st) in states.iter().enumerate() {
                let st_layer = st.layers.get(li).unwrap_or(layer);
                let mut elements = Vec::new();
                let source_objs = if si == page.current_state {
                    &layer.objects
                } else {
                    &st_layer.objects
                };
                for obj in source_objs {
                    elements.push(insert_core_object(&mut core, obj, 0)?);
                }
                cells.push(doc::model::Cell {
                    locked: st_layer.locked,
                    visible: st_layer.visible,
                    elements,
                });
            }
            core_layers.push(doc::model::Layer {
                name: layer.name.clone(),
                is_background: false,
                has_url: layer.is_web_layer,
                is_special: false,
                frame_changing: false,
                display: true,
                nesting_level: None,
                cells,
                visibility_per_frame: None,
                shared_link: None,
            });
        }
        let frame_durations = states
            .iter()
            .map(|s| i64::from(s.delay_cs.max(1)))
            .collect();
        core.pages.push(doc::model::Page {
            info: doc::model::PageInfo {
                version: None,
                revision: None,
                frame_count: states.len() as i64,
                frame_count_duplicate: states.len() as i64,
                request_id: 0,
                canvas: doc::model::Canvas {
                    x: 0.0,
                    y: 0.0,
                    width: f64::from(page.width.max(1.0)),
                    height: f64::from(page.height.max(1.0)),
                    resolution: f64::from(src.dpi.max(1)),
                    resolution_unit: 0,
                    background_raw: color32_to_abgr(page.bg_color),
                },
                onion_before: 0,
                onion_after: 0,
                frame_durations,
            },
            name: Some(page.name.clone()),
            is_master: false,
            is_linked: false,
            page_id: None,
            last_export_dir: None,
            last_export_file: None,
            layers: doc::model::LayerList {
                layers: core_layers,
            },
            grid: None,
            guides: doc::model::Guides {
                horizontal: page.guides_h.iter().map(|&v| f64::from(v)).collect(),
                vertical: page.guides_v.iter().map(|&v| f64::from(v)).collect(),
                ..Default::default()
            },
            export: None,
        });
    }
    for symbol in &src.symbols {
        let mut elements: Vec<doc::ObjectId> = Vec::new();
        for obj in &symbol.objects {
            elements.push(insert_core_object(&mut core, obj, 1)?);
        }
        let layer = doc::model::Layer {
            name: symbol.name.clone(),
            cells: vec![doc::model::Cell {
                locked: false,
                visible: true,
                elements,
            }],
            ..doc::model::Layer::default()
        };
        core.symbols.push(doc::model::SymbolDefinition {
            name: symbol.name.clone(),
            symbol_number: symbol.id as i64,
            origin: geom::Point::new(0.0, 0.0),
            frame_count: 1,
            layers: doc::model::LayerList {
                layers: vec![layer],
            },
            background_raw: 0,
            symbol_type: match symbol.kind.as_str() {
                "Button" => doc::model::SymbolType::Button,
                "Animation" => doc::model::SymbolType::Animation,
                _ => doc::model::SymbolType::Graphic,
            },
            nine_slice: None,
            auto_slice: None,
            include_down_state: None,
            show_down_on_load: None,
            include_over_while_down: None,
            op_code: None,
        });
    }
    // `shared_layers` stays empty on export: the app has no shared-layer
    // concept, and copying the first page's layers into the shared-layer
    // chunk wrote the same content twice into the file.
    Ok(core)
}

fn insert_core_object(
    core: &mut doc::Document,
    obj: &Obj,
    depth: usize,
) -> Result<doc::ObjectId, ConversionError> {
    if depth > 32 {
        return Err(ConversionError::InvalidData {
            field: "object_depth".to_string(),
            value: format!("depth {} exceeds maximum 32", depth),
        });
    }
    let opacity = (obj.opacity * 1000.0).round().clamp(0.0, 1000.0) as i64;
    let blend = match obj.blend_mode {
        BlendMode::Normal => 0,
        BlendMode::Multiply => 1,
        BlendMode::Screen => 2,
        BlendMode::Overlay => 3,
        BlendMode::Darken => 4,
        BlendMode::Lighten => 5,
        BlendMode::Difference => 6,
        BlendMode::Average => 7,
        BlendMode::Dissolve => 8,
        BlendMode::ColorBurn => 9,
        BlendMode::InverseColorBurn => 10,
        BlendMode::SoftBurn => 11,
        BlendMode::LinearBurn => 12,
        BlendMode::ColorDodge => 13,
        BlendMode::InverseColorDodge => 14,
        BlendMode::SoftDodge => 15,
        BlendMode::LinearDodge => 16,
        BlendMode::SoftLight => 17,
        BlendMode::FuzzyLight => 18,
        BlendMode::HardLight => 19,
        BlendMode::VividLight => 20,
        BlendMode::LinearLight => 21,
        BlendMode::PinLight => 22,
        BlendMode::HardMix => 23,
        BlendMode::Exclusion => 24,
        BlendMode::Negation => 25,
        BlendMode::Hue => 26,
        BlendMode::Saturation => 27,
        BlendMode::Color => 28,
        BlendMode::Luminosity => 29,
    };
    let mut data = match &obj.kind {
        Shape::Text {
            at,
            text,
            size,
            bold,
            italic,
            font_family,
        } => {
            let mut t = doc::model::TextObject::new(geom::Rect::new(
                f64::from(at.x),
                f64::from(at.y),
                f64::from(at.x + crate::doc::text_width(text, *size).max(20.0)),
                f64::from(at.y + *size * 1.3),
            ));
            let fill_raw = obj.fill.map(color32_to_abgr);
            let style = doc::model::TextStyle {
                font: Some(font_family.clone()),
                size: Some(f64::from(*size)),
                bold: Some(*bold),
                italic: Some(*italic),
                underline: None,
                horizontal_scale: None,
                kerning: None,
                baseline_shift: None,
                leading: None,
                leading_unit: None,
                justification: None,
                fill_raw,
                paragraph_indent: None,
                space_before: None,
                space_after: None,
            };
            t.style = Some(style.clone());
            t.runs = vec![doc::model::TextRun {
                text: text.clone(),
                changes: style,
            }];
            t.effects = obj.native_effects.clone();
            t.name = Some(obj.name.clone());
            t.visible = obj.visible;
            t.locked = obj.locked;
            t.opacity = opacity;
            t.blend = blend;
            doc::ObjectData::Text(t)
        }
        Shape::Group { children } => {
            let mut child_ids = Vec::with_capacity(children.len());
            for c in children {
                child_ids.push(insert_core_object(core, c, depth + 1)?);
            }
            doc::ObjectData::Group(doc::model::GroupObject {
                group_type: 0,
                name: Some(obj.name.clone()),
                children: child_ids,
                opacity,
                blend,
                visible: obj.visible,
                locked: obj.locked,
                mask_hidden: false,
                mask_linked: None,
                stack_mode: None,
                effects: obj.native_effects.clone(),
            })
        }
        Shape::Slice {
            min,
            max,
            url,
            alt,
            is_hotspot,
            hotspot_shape,
            ..
        } => doc::ObjectData::Slice(doc::model::SliceObject {
            internal_name: Some(obj.name.clone()),
            frame: geom::Rect::new(
                f64::from(min.x.min(max.x)),
                f64::from(min.y.min(max.y)),
                f64::from(min.x.max(max.x)),
                f64::from(min.y.max(max.y)),
            ),
            shape: match hotspot_shape {
                crate::doc::HotspotShape::Rectangle => 0,
                crate::doc::HotspotShape::Circle => 1,
                crate::doc::HotspotShape::Polygon => 2,
            },
            fill_raw: obj.fill.map(color32_to_abgr).unwrap_or(0),
            name: Some(obj.name.clone()),
            slice_type: if *is_hotspot { None } else { Some(0) },
            link: (!url.is_empty()).then(|| url.clone()),
            alt: (!alt.is_empty()).then(|| alt.clone()),
            label: None,
            td_text: None,
            contours: Vec::new(),
            symbol_number: None,
            background: None,
            behaviors: Vec::new(),
            custom_data: std::collections::BTreeMap::new(),
            export: None,
        }),
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let pts: Vec<doc::model::PathPoint> = points
                .iter()
                .enumerate()
                .map(|(i, &pt)| {
                    let h = handles.get(i).copied().unwrap_or_default();
                    let primary = (h.incoming != Vec2::ZERO).then(|| {
                        geom::Point::new(
                            f64::from(pt.x + h.incoming.x),
                            f64::from(pt.y + h.incoming.y),
                        )
                    });
                    let secondary = (h.outgoing != Vec2::ZERO).then(|| {
                        geom::Point::new(
                            f64::from(pt.x + h.outgoing.x),
                            f64::from(pt.y + h.outgoing.y),
                        )
                    });
                    doc::model::PathPoint {
                        anchor: geom::Point::new(f64::from(pt.x), f64::from(pt.y)),
                        primary,
                        secondary,
                        is_curve: primary.is_some() || secondary.is_some(),
                    }
                })
                .collect();
            let mut p = doc::model::PathObject::neutral(vec![doc::model::Contour {
                closed: *closed,
                point_count: pts.len() as i64,
                points: pts,
            }]);
            p.paint = Some(doc::model::PaintStyle {
                stroke_raw: obj.stroke.map(color32_to_abgr).unwrap_or(0),
                fill_raw: obj.fill.map(color32_to_abgr).unwrap_or(0),
                fill: obj.gradient.as_ref().map(gradient_fill),
                ..Default::default()
            });
            p.name = Some(obj.name.clone());
            p.visible = obj.visible;
            p.locked = obj.locked;
            p.opacity = opacity;
            p.blend = blend;
            doc::ObjectData::Path(p)
        }
        Shape::Rect { min, max, .. } | Shape::Gradient { min, max, .. } => {
            let primitive = match &obj.kind {
                Shape::Rect { corner_radius, .. } => Some(f64::from(*corner_radius)),
                _ => None,
            };
            let lo = min.min(*max);
            let hi = min.max(*max);
            let pts = [
                Vec2::new(lo.x, lo.y),
                Vec2::new(hi.x, lo.y),
                Vec2::new(hi.x, hi.y),
                Vec2::new(lo.x, hi.y),
            ]
            .into_iter()
            .map(|pt| doc::model::PathPoint {
                anchor: geom::Point::new(f64::from(pt.x), f64::from(pt.y)),
                primary: None,
                secondary: None,
                is_curve: false,
            })
            .collect::<Vec<_>>();
            let mut p = doc::model::PathObject::neutral(vec![doc::model::Contour {
                closed: true,
                point_count: 4,
                points: pts,
            }]);
            p.paint = Some(doc::model::PaintStyle {
                stroke_raw: obj.stroke.map(color32_to_abgr).unwrap_or(0),
                fill_raw: obj.fill.map(color32_to_abgr).unwrap_or(0),
                fill: obj.gradient.as_ref().map(gradient_fill),
                ..Default::default()
            });
            if let Some(radius) = primitive {
                // `PRIv`: the live primitive the path was drawn as, so an
                // imported rect is a rect again instead of a generic path.
                p.primitive = Some(doc::model::PrimitiveSource {
                    rect: geom::Rect::new(
                        f64::from(lo.x),
                        f64::from(lo.y),
                        f64::from(hi.x),
                        f64::from(hi.y),
                    ),
                    radius,
                    transform: geom::Affine::IDENTITY,
                    maintain_radius: true,
                });
            }
            p.name = Some(obj.name.clone());
            p.visible = obj.visible;
            p.locked = obj.locked;
            p.opacity = opacity;
            p.blend = blend;
            doc::ObjectData::Path(p)
        }
        Shape::Ellipse { center, radius, .. } => {
            let rx = radius.x.abs();
            let ry = radius.y.abs();
            let k = 0.552_284_8_f32;
            let pts = vec![
                doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(center.x), f64::from(center.y - ry)),
                    primary: Some(geom::Point::new(
                        f64::from(center.x - rx * k),
                        f64::from(center.y - ry),
                    )),
                    secondary: Some(geom::Point::new(
                        f64::from(center.x + rx * k),
                        f64::from(center.y - ry),
                    )),
                    is_curve: true,
                },
                doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(center.x + rx), f64::from(center.y)),
                    primary: Some(geom::Point::new(
                        f64::from(center.x + rx),
                        f64::from(center.y - ry * k),
                    )),
                    secondary: Some(geom::Point::new(
                        f64::from(center.x + rx),
                        f64::from(center.y + ry * k),
                    )),
                    is_curve: true,
                },
                doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(center.x), f64::from(center.y + ry)),
                    primary: Some(geom::Point::new(
                        f64::from(center.x + rx * k),
                        f64::from(center.y + ry),
                    )),
                    secondary: Some(geom::Point::new(
                        f64::from(center.x - rx * k),
                        f64::from(center.y + ry),
                    )),
                    is_curve: true,
                },
                doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(center.x - rx), f64::from(center.y)),
                    primary: Some(geom::Point::new(
                        f64::from(center.x - rx),
                        f64::from(center.y + ry * k),
                    )),
                    secondary: Some(geom::Point::new(
                        f64::from(center.x - rx),
                        f64::from(center.y - ry * k),
                    )),
                    is_curve: true,
                },
            ];
            let mut p = doc::model::PathObject::neutral(vec![doc::model::Contour {
                closed: true,
                point_count: 4,
                points: pts,
            }]);
            p.paint = Some(doc::model::PaintStyle {
                stroke_raw: obj.stroke.map(color32_to_abgr).unwrap_or(0),
                fill_raw: obj.fill.map(color32_to_abgr).unwrap_or(0),
                fill: obj.gradient.as_ref().map(gradient_fill),
                ..Default::default()
            });
            p.name = Some(obj.name.clone());
            p.visible = obj.visible;
            p.locked = obj.locked;
            p.opacity = opacity;
            p.blend = blend;
            doc::ObjectData::Path(p)
        }
        Shape::Line { a, b } => {
            let pts = vec![
                doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(a.x), f64::from(a.y)),
                    primary: None,
                    secondary: None,
                    is_curve: false,
                },
                doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(b.x), f64::from(b.y)),
                    primary: None,
                    secondary: None,
                    is_curve: false,
                },
            ];
            let mut p = doc::model::PathObject::neutral(vec![doc::model::Contour {
                closed: false,
                point_count: 2,
                points: pts,
            }]);
            p.paint = Some(doc::model::PaintStyle {
                stroke_raw: obj.stroke.map(color32_to_abgr).unwrap_or(0),
                fill_raw: 0,
                fill: obj.gradient.as_ref().map(gradient_fill),
                ..Default::default()
            });
            p.name = Some(obj.name.clone());
            p.visible = obj.visible;
            p.locked = obj.locked;
            p.opacity = opacity;
            p.blend = blend;
            doc::ObjectData::Path(p)
        }
        Shape::Bitmap { at, pixels, .. } => {
            // The pixels ride the document's `mkBT` tile bank, row-major,
            // exactly the order the import reads them back in.
            let dims = obj
                .bitmap_pixel_size()
                .ok_or_else(|| ConversionError::InvalidData {
                    field: "bitmap_pixel_size".to_string(),
                    value: "bitmap has no valid pixel size".to_string(),
                })?;
            let w = (dims.x.max(1.0) as usize).min(i64::MAX as usize);
            let h = (dims.y.max(1.0) as usize).min(i64::MAX as usize);
            let src: &[u8] = pixels.as_slice();
            if src.len() < w.saturating_mul(h).saturating_mul(4) {
                return Err(ConversionError::InvalidData {
                    field: "bitmap_pixels".to_string(),
                    value: format!(
                        "pixel buffer too small: need {} bytes, have {}",
                        w.saturating_mul(h).saturating_mul(4),
                        src.len()
                    ),
                });
            }
            let side = raster::tile::TILE_SIDE;
            let cols = w.div_ceil(side);
            let rows = h.div_ceil(side);
            let mut next_id = core.tiles.ids().max().map_or(1, |id| id + 1);
            let mut tiles = Vec::with_capacity(cols * rows);
            for ty in 0..rows {
                for tx in 0..cols {
                    let mut buf = [0u8; raster::tile::TILE_BYTES];
                    for row in 0..side {
                        let y = ty * side + row;
                        if y >= h {
                            break;
                        }
                        let copy_w = side.min(w - tx * side);
                        let src_start = (y * w + tx * side) * 4;
                        let dst_start = row * side * 4;
                        buf[dst_start..dst_start + copy_w * 4]
                            .copy_from_slice(&src[src_start..src_start + copy_w * 4]);
                    }
                    core.tiles.insert(next_id, raster::Tile::from_rgba8(buf));
                    tiles.push(doc::model::TileRef::Tile(next_id));
                    next_id += 1;
                }
            }
            let image = doc::model::ImageObject {
                location: geom::Point::new(f64::from(at.x), f64::from(at.y)),
                offset: geom::Point::new(0.0, 0.0),
                pixels: (w as i64, h as i64),
                tile_size: side as i64,
                tiles,
                name: Some(obj.name.clone()),
                opacity,
                blend,
                visible: obj.visible,
                locked: obj.locked,
                effects: obj.native_effects.clone(),
            };
            doc::ObjectData::Image(image)
        }
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
            ..
        } => doc::ObjectData::SymbolInstance(doc::model::SymbolInstanceObject {
            symbol_number: *symbol_id as i64 + 1,
            transform: geom::Affine::new([
                f64::from(scale.x),
                0.0,
                0.0,
                f64::from(scale.y),
                f64::from(at.x),
                f64::from(at.y),
            ]),
            locked: obj.locked,
            name: Some(obj.name.clone()),
            animation: None,
            custom_data: std::collections::BTreeMap::new(),
        }),
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            if *sides > MAX_POLYGON_SIDES {
                return Err(ConversionError::InvalidData {
                    field: "polygon_sides".to_string(),
                    value: format!("{sides} exceeds the adapter limit {MAX_POLYGON_SIDES}"),
                });
            }
            let vertices = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
            let pts = vertices
                .iter()
                .map(|point| doc::model::PathPoint {
                    anchor: geom::Point::new(f64::from(point.x), f64::from(point.y)),
                    primary: None,
                    secondary: None,
                    is_curve: false,
                })
                .collect::<Vec<_>>();
            let mut p = doc::model::PathObject::neutral(vec![doc::model::Contour {
                closed: true,
                point_count: i64::try_from(pts.len()).unwrap_or(i64::MAX),
                points: pts,
            }]);
            p.paint = Some(doc::model::PaintStyle {
                stroke_raw: obj.stroke.map(color32_to_abgr).unwrap_or(0),
                fill_raw: obj.fill.map(color32_to_abgr).unwrap_or(0),
                fill: obj.gradient.as_ref().map(gradient_fill),
                ..Default::default()
            });
            p.name = Some(obj.name.clone());
            p.visible = obj.visible;
            p.locked = obj.locked;
            p.opacity = opacity;
            p.blend = blend;
            doc::ObjectData::Path(p)
        }
    };
    // Fill handles are carried on every path-like object, not one shape
    // branch: derive them from the geometry the branch just wrote.
    if let doc::ObjectData::Path(path) = &mut data {
        let (lo, hi) = path_bounds(path);
        write_fill_handles(path, obj.gradient.as_ref(), lo, hi);
        path.effects = obj.native_effects.clone();
    }
    Ok(core.registry.insert(data))
}

/// Bounds of a native path's anchors.
fn path_bounds(path: &doc::model::PathObject) -> (Vec2, Vec2) {
    let mut lo = Vec2::splat(f32::INFINITY);
    let mut hi = Vec2::splat(f32::NEG_INFINITY);
    for contour in &path.contours {
        for point in &contour.points {
            let anchor = Vec2::new(point.anchor.x as f32, point.anchor.y as f32);
            lo = lo.min(anchor);
            hi = hi.max(anchor);
        }
    }
    if lo.x > hi.x || lo.y > hi.y {
        (Vec2::ZERO, Vec2::splat(1.0))
    } else {
        (lo, hi)
    }
}

/// Writes the app gradient's axis as native fill handles in the object's
/// coordinate space, so Fireworks shows the same axis FireCraft renders.
fn write_fill_handles(
    path: &mut doc::model::PathObject,
    gradient: Option<&crate::doc::GradientFill>,
    lo: Vec2,
    hi: Vec2,
) {
    let Some(gradient) = gradient else {
        return;
    };
    let size = hi - lo;
    if size.x.abs() <= 1.0e-4 || size.y.abs() <= 1.0e-4 {
        return;
    }
    let map = |pos: Vec2| {
        geom::Point::new(
            f64::from(lo.x + size.x * pos.x),
            f64::from(lo.y + size.y * pos.y),
        )
    };
    path.fill_start = Some(map(gradient.start_pos));
    path.fill_end = Some(map(gradient.end_pos));
    path.fill_third = gradient.third_pos.map(map);
}

/// The native fill for an app gradient: the full RGB ramp, the independent
/// alpha ramp, the legacy vertex ramp and the closest native shape.
fn gradient_fill(g: &crate::doc::GradientFill) -> doc::model::Fill {
    let rgb: Vec<doc::model::GradientStop> = if g.stop_count >= 2 {
        let count = g.active_stop_count();
        g.stops[..count]
            .iter()
            .map(|stop| doc::model::GradientStop {
                position: f64::from(stop.offset),
                color_raw: color32_to_abgr(stop.color),
            })
            .collect()
    } else {
        [(0.0, g.start), (1.0, g.end)]
            .into_iter()
            .map(|(position, color)| doc::model::GradientStop {
                position,
                color_raw: color32_to_abgr(color),
            })
            .collect()
    };
    // `FGCi`'s alpha byte is coverage on the alpha ramp; the RGB bytes there
    // are not a colour ramp.
    let alpha: Vec<doc::model::GradientStop> = if g.opacity_stop_count >= 2 {
        let count = g.active_opacity_stop_count();
        g.opacity_stops[..count]
            .iter()
            .map(|stop| doc::model::GradientStop {
                position: f64::from(stop.offset),
                color_raw: (i64::from((stop.opacity.clamp(0.0, 1.0) * 255.0).round() as u8)) << 24,
            })
            .collect()
    } else {
        Vec::new()
    };
    let mut vertices: Vec<doc::model::GradientStop> = {
        let count = g.active_vertex_count();
        if count > 0 {
            g.vertices[..count]
                .iter()
                .enumerate()
                .map(|(index, stop)| {
                    let preserved = g.preserved_vertex_prefix.get(index).filter(|original| {
                        (original.position as f32).clamp(0.0, 1.0) == stop.offset
                            && abgr_to_color32(original.color_raw) == stop.color
                    });
                    doc::model::GradientStop {
                        position: preserved
                            .map_or(f64::from(stop.offset), |original| original.position),
                        color_raw: preserved.map_or_else(
                            || color32_to_abgr(stop.color),
                            |original| original.color_raw,
                        ),
                    }
                })
                .collect()
        } else {
            Vec::new()
        }
    };
    vertices.extend(
        g.preserved_extra_vertices
            .iter()
            .map(|stop| doc::model::GradientStop {
                position: stop.position,
                color_raw: stop.color_raw,
            }),
    );
    doc::model::Fill {
        shape: fill_shape_from_gradient_kind(g.kind),
        shape_extended: true,
        texture_blend: 0,
        feather: 0,
        stamping: None,
        hard_edge: false,
        gradient: Some(doc::model::Gradient {
            vertices,
            rgb,
            alpha,
        }),
        dither: None,
        pattern: None,
    }
}

/// Whether a chunk from an opened file is opaque content that a save must
/// carry: everything except the PNG structure the fresh raster supplies
/// (`IHDR`/`IDAT`/`IEND`/`PLTE`) and FireCraft's own `iTXt` payload.
fn is_opaque_chunk(chunk: &fwpng::chunk::RawChunk) -> bool {
    match &chunk.ctype {
        b"IHDR" | b"IDAT" | b"IEND" | b"PLTE" => false,
        b"iTXt" => !chunk.data.starts_with(b"FireCraft\0"),
        _ => true,
    }
}

/// The opaque chunks to write for `doc`.
///
/// An unedited document reuses its original chunks verbatim, so a no-op
/// open/save keeps the Adobe-written tree, tiles and ancillary chunks
/// byte-exact. An edited document regenerates `mkTS` from the app model while
/// splicing the original unknown nodes and keeping every other original chunk.
pub fn native_chunks_for_save(doc: &Document) -> Result<Vec<fwpng::chunk::RawChunk>, String> {
    if let Some(source) = &doc.native_source
        && !doc.dirty
        && source.mkts_marker.is_some()
    {
        return Ok(source
            .chunks
            .iter()
            .filter(|chunk| is_opaque_chunk(chunk))
            .cloned()
            .collect());
    }
    let empty = doc::fwmap::UnknownBag::default();
    let (unknown, original) = match &doc.native_source {
        Some(source) => (&source.unknown, source.chunks.as_slice()),
        None => (&empty, &[][..]),
    };
    let core = to_core_document(doc).map_err(|e| format!("Could not convert document: {e}"))?;
    let fw_png = io::fireworks::save(&core, unknown, original)
        .map_err(|e| format!("Could not encode Fireworks mkTS chunks: {e}"))?;
    let chunks = fwpng::chunk::parse_chunks(&fw_png)
        .map_err(|e| format!("Could not parse generated Fireworks chunks: {e}"))?;
    Ok(chunks.into_iter().filter(is_opaque_chunk).collect())
}

/// Splices `native` opaque chunks right before `IEND`, keeping `IDAT` and
/// the FireCraft `iTXt` payload intact.
pub fn splice_native_chunks(
    png_bytes: &[u8],
    native: &[fwpng::chunk::RawChunk],
) -> Result<Vec<u8>, String> {
    let dst_chunks = fwpng::chunk::parse_chunks(png_bytes)
        .map_err(|e| format!("Could not parse output PNG chunks: {e}"))?;
    if !dst_chunks.iter().any(|chunk| &chunk.ctype == b"IDAT") {
        return Err("Output PNG is missing image data".to_string());
    }
    let mut out = Vec::from(fwpng::chunk::PNG_SIGNATURE);
    let mut pre_idat_written = false;
    for chunk in &dst_chunks {
        if &chunk.ctype == b"IDAT" && !pre_idat_written {
            for native_chunk in native.iter().filter(|chunk| precedes_idat(&chunk.ctype)) {
                if !already_has_singleton(&dst_chunks, &native_chunk.ctype) {
                    fwpng::chunk::write_chunk(&mut out, &native_chunk.ctype, &native_chunk.data);
                }
            }
            pre_idat_written = true;
        }
        if &chunk.ctype == b"IEND" {
            for native_chunk in native.iter().filter(|chunk| !precedes_idat(&chunk.ctype)) {
                fwpng::chunk::write_chunk(&mut out, &native_chunk.ctype, &native_chunk.data);
            }
        }
        fwpng::chunk::write_chunk(&mut out, &chunk.ctype, &chunk.data);
    }
    Ok(out)
}

fn precedes_idat(ctype: &[u8; 4]) -> bool {
    matches!(
        ctype,
        b"gAMA"
            | b"iCCP"
            | b"sRGB"
            | b"cHRM"
            | b"sBIT"
            | b"cICP"
            | b"mDCV"
            | b"cLLI"
            | b"eXIf"
            | b"acTL"
            | b"sPLT"
            | b"pHYs"
            | b"prVW"
            | b"mkBF"
            | b"mkTS"
            | b"mkBS"
            | b"mkBT"
    )
}

fn already_has_singleton(dst_chunks: &[fwpng::chunk::RawChunk], ctype: &[u8; 4]) -> bool {
    if ctype == b"sPLT" {
        return false;
    }
    matches!(
        ctype,
        b"gAMA"
            | b"iCCP"
            | b"sRGB"
            | b"cHRM"
            | b"sBIT"
            | b"cICP"
            | b"mDCV"
            | b"cLLI"
            | b"eXIf"
            | b"acTL"
            | b"pHYs"
    ) && dst_chunks.iter().any(|chunk| &chunk.ctype == ctype)
}
