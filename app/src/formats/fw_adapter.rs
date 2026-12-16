//! Dual-read adapter bridging `crates/io` + `crates/doc` (`.fw.png` / `mkTS` / `mkBT`)
//! with the `app` document model while preserving opaque `UnknownBag` and PNG chunks.

use crate::doc::{
    AnimationState, BlendMode, CowPixels, Document, Layer, Obj, Page, PathHandles, Shape, SymbolDef,
};
use crate::formats::{Format, extract_firecraft_payload};
use doc::model::{
    Contour, GroupObject, ImageObject, PathObject, SliceObject, SymbolInstanceObject, TextObject,
    TileRef,
};
use doc::registry::ObjectData;
use eframe::egui::{Color32, Vec2};
use std::path::Path;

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

/// Inspects `name` and leading `bytes` to select the non-destructive format adapter.
pub fn detect_format(name: &Path, bytes: &[u8]) -> DetectedFormat {
    if Format::from_path(name) == Format::Svg {
        return DetectedFormat::Svg;
    }
    if extract_firecraft_payload(bytes).is_some() {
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
    let doc = from_core_document(&loaded.document, path);
    validate_document_bounds(&doc)?;
    Ok(doc)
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
pub fn from_core_document(core: &doc::Document, path: &Path) -> Document {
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
        .map(|(idx, sym)| SymbolDef {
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
            objects: sym
                .layers
                .layers
                .iter()
                .filter_map(|layer| layer.cells.first())
                .flat_map(|cell| cell.elements.iter())
                .filter_map(|id| convert_object_by_id(core, *id, 0))
                .collect(),
        })
        .collect();

    if core.pages.is_empty() {
        let mut page = Page::new("Page 1", doc_w, doc_h);
        page.layers = convert_layer_list(core, &core.shared_layers.layers, 0);
        if page.layers.is_empty() {
            page.layers.push(Layer::new("Layer 1"));
        }
        page.guides_h = core.guides.horizontal.iter().map(|&v| v as f32).collect();
        page.guides_v = core.guides.vertical.iter().map(|&v| v as f32).collect();
        page.sync_state();
        out.pages = vec![page];
        return out;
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
            st.layers = convert_layer_list(core, &src_page.layers.layers, state_idx);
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
    out
}

fn convert_layer_list(
    core: &doc::Document,
    layers: &[doc::model::Layer],
    state_idx: usize,
) -> Vec<Layer> {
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
                if let Some(obj) = convert_object_by_id(core, id, 0) {
                    layer.objects.push(obj);
                }
            }
        }
        out.push(layer);
    }
    out
}

fn convert_object_by_id(core: &doc::Document, id: doc::ObjectId, depth: usize) -> Option<Obj> {
    if depth > 64 {
        return None;
    }
    let data = core.registry.get(id)?;
    match data {
        ObjectData::Path(p) => Some(convert_path(p)),
        ObjectData::Text(t) => Some(convert_text(t)),
        ObjectData::Group(g) => Some(convert_group(core, g, depth + 1)),
        ObjectData::Image(img) => Some(convert_image(core, img)),
        ObjectData::Slice(s) => Some(convert_slice(s)),
        ObjectData::SymbolInstance(sym) => Some(convert_symbol_instance(sym)),
    }
}

fn convert_path(p: &PathObject) -> Obj {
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
    if let Some(gradient) = p
        .paint
        .as_ref()
        .and_then(|paint| paint.fill.as_ref())
        .and_then(|fill_def| fill_def.gradient.as_ref())
        && let (Some(first), Some(last)) = (gradient.rgb.first(), gradient.rgb.last())
    {
        let mut restored = crate::doc::GradientFill::new(
            abgr_to_color32(first.color_raw),
            abgr_to_color32(last.color_raw),
        );
        restored.kind = match p
            .paint
            .as_ref()
            .and_then(|paint| paint.fill.as_ref())
            .map(|fill_def| fill_def.shape)
        {
            Some(doc::model::FillShape::Radial) => crate::doc::GradientKind::Radial,
            _ => crate::doc::GradientKind::Linear,
        };
        let count = gradient.rgb.len().min(6);
        for (slot, stop) in restored.stops.iter_mut().zip(&gradient.rgb) {
            *slot = crate::doc::GradientStop {
                offset: stop.position as f32,
                color: abgr_to_color32(stop.color_raw),
            };
        }
        restored.stop_count = count as u8;
        obj.gradient = Some(restored);
    }
    apply_common_meta(
        &mut obj,
        p.name.as_deref(),
        p.visible,
        p.locked,
        p.opacity,
        p.blend,
    );
    obj
}

fn convert_text(t: &TextObject) -> Obj {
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
    apply_common_meta(
        &mut obj,
        t.name.as_deref(),
        t.visible,
        t.locked,
        t.opacity,
        t.blend,
    );
    obj
}

fn convert_group(core: &doc::Document, g: &GroupObject, depth: usize) -> Obj {
    let children = g
        .children
        .iter()
        .filter_map(|&cid| convert_object_by_id(core, cid, depth))
        .collect();
    let mut obj = Obj::new(Shape::Group { children }, None, None);
    apply_common_meta(
        &mut obj,
        g.name.as_deref(),
        g.visible,
        g.locked,
        g.opacity,
        g.blend,
    );
    obj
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

fn convert_slice(s: &SliceObject) -> Obj {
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
    obj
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

fn abgr_to_color32(raw: i64) -> Color32 {
    let u = raw as u32;
    let r = (u & 0xFF) as u8;
    let g = ((u >> 8) & 0xFF) as u8;
    let b = ((u >> 16) & 0xFF) as u8;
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

fn color32_to_abgr(c: Color32) -> i64 {
    let r = i64::from(c.r());
    let g = i64::from(c.g());
    let b = i64::from(c.b());
    let a = i64::from(c.a());
    (a << 24) | (b << 16) | (g << 8) | r
}

/// Converts an `app::doc::Document` into a `crates/doc` [`doc::Document`] so saved
/// `.fw.png` files carry real Adobe Fireworks `mkTS` + `mkBT` editable layers/text/vectors.
pub fn to_core_document(src: &Document) -> doc::Document {
    let mut core = doc::Document::default();
    core.info.canvas = doc::model::Canvas {
        x: 0.0,
        y: 0.0,
        width: f64::from(src.width.max(1.0)),
        height: f64::from(src.height.max(1.0)),
        resolution: f64::from(src.dpi.max(1)),
        resolution_unit: 0,
        background_raw: 0x00FF_FFFF,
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
                    if let Some(id) = insert_core_object(&mut core, obj, 0) {
                        elements.push(id);
                    }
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
            if let Some(id) = insert_core_object(&mut core, obj, 1) {
                elements.push(id);
            }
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
    core
}

fn insert_core_object(core: &mut doc::Document, obj: &Obj, depth: usize) -> Option<doc::ObjectId> {
    if depth > 32 {
        return None;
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
    let data = match &obj.kind {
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
            t.name = Some(obj.name.clone());
            t.visible = obj.visible;
            t.locked = obj.locked;
            t.opacity = opacity;
            t.blend = blend;
            doc::ObjectData::Text(t)
        }
        Shape::Group { children } => {
            let child_ids = children
                .iter()
                .filter_map(|c| insert_core_object(core, c, depth + 1))
                .collect();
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
                effects: Vec::new(),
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
            let dims = obj.bitmap_pixel_size()?;
            let w = (dims.x.max(1.0) as usize).min(i64::MAX as usize);
            let h = (dims.y.max(1.0) as usize).min(i64::MAX as usize);
            let src: &[u8] = pixels.as_slice();
            if src.len() < w.saturating_mul(h).saturating_mul(4) {
                return None;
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
                effects: Vec::new(),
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
        Shape::Polygon { .. } => {
            let (lo, hi) = obj.bounds()?;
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
            });
            p.name = Some(obj.name.clone());
            p.visible = obj.visible;
            p.locked = obj.locked;
            p.opacity = opacity;
            p.blend = blend;
            doc::ObjectData::Path(p)
        }
    };
    Some(core.registry.insert(data))
}

/// The crate fill for the app's two-stop gradient.
///
/// The app models a gradient as a start and an end colour plus an axis;
/// the crate carries rgb and alpha ramps. The stops are written at 0 and
/// 1, so the ramp keeps the colours even though intermediate stops (the
/// app has none) could not be expressed.
fn gradient_fill(g: &crate::doc::GradientFill) -> doc::model::Fill {
    let ramp: Vec<(f32, Color32)> = if g.stop_count == 0 {
        vec![(0.0, g.start), (1.0, g.end)]
    } else {
        let count = usize::from(g.stop_count.clamp(2, 6));
        g.stops[..count]
            .iter()
            .map(|stop| (stop.offset, stop.color))
            .collect()
    };
    let stops: Vec<doc::model::GradientStop> = ramp
        .into_iter()
        .map(|(position, color)| doc::model::GradientStop {
            position: f64::from(position),
            color_raw: color32_to_abgr(color),
        })
        .collect();
    let shape = match g.kind {
        crate::doc::GradientKind::Radial | crate::doc::GradientKind::Diamond => {
            doc::model::FillShape::Radial
        }
        // Every other app gradient kind (cone, contour, bars, ...) has no
        // exact crate counterpart; it keeps its stop ramp as a linear fill.
        _ => doc::model::FillShape::Linear,
    };
    doc::model::Fill {
        shape,
        shape_extended: true,
        texture_blend: 0,
        feather: 0,
        stamping: None,
        hard_edge: false,
        gradient: Some(doc::model::Gradient {
            vertices: Vec::new(),
            rgb: stops.clone(),
            alpha: stops,
        }),
        dither: None,
        pattern: None,
    }
}

/// Splices Adobe Fireworks CS6 `mkTS`/`mkBT` chunks generated from `doc` right before
/// `IEND` in an already-encoded PNG byte stream, making `.fw.png` files natively editable
/// in Adobe Fireworks CS6 while keeping `IDAT` and FireCraft `iTXt` intact.
pub fn embed_fireworks_chunks(png_bytes: &[u8], doc: &Document) -> Result<Vec<u8>, String> {
    let core = to_core_document(doc);
    let fw_png = io::fireworks::save(&core, &doc::fwmap::UnknownBag::default(), &[])
        .map_err(|e| format!("Could not encode Fireworks mkTS chunks: {e}"))?;
    let fw_chunks = fwpng::chunk::parse_chunks(&fw_png)
        .map_err(|e| format!("Could not parse generated Fireworks chunks: {e}"))?;
    let dst_chunks = fwpng::chunk::parse_chunks(png_bytes)
        .map_err(|e| format!("Could not parse output PNG chunks: {e}"))?;

    let mut out = Vec::from(fwpng::chunk::PNG_SIGNATURE);
    for chunk in &dst_chunks {
        if &chunk.ctype == b"IEND" {
            for fw_chunk in &fw_chunks {
                if fwpng::chunk::is_fireworks_type(&fw_chunk.ctype) {
                    fwpng::chunk::write_chunk(&mut out, &fw_chunk.ctype, &fw_chunk.data);
                }
            }
        }
        fwpng::chunk::write_chunk(&mut out, &chunk.ctype, &chunk.data);
    }
    Ok(out)
}
