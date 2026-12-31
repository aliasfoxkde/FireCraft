//! Document model: pages, animation states, layers, vector/bitmap objects,
//! live effects, web slices/hotspots, symbols and styles.

mod animation;
mod behavior;
mod effects;
mod gradient;
mod pixels;
pub(crate) use pixels::{transform_bitmap_pixels, warp_bitmap_grid, warp_bitmap_quad};
mod shapes;
mod styles;
mod text;

pub use animation::*;
pub use behavior::*;
pub use effects::*;
pub use gradient::*;
pub use pixels::*;
pub use shapes::*;
pub use styles::*;
pub use text::*;

use eframe::egui::{Color32, Vec2};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

use crate::constants;

/// Directional control handles attached to a path anchor. Each vector is relative to that
/// anchor, so translating a path or moving an anchor preserves the curve's shape.
#[derive(Clone, Copy, Default, PartialEq, Debug, Serialize, Deserialize)]
pub struct PathHandles {
    pub incoming: Vec2,
    pub outgoing: Vec2,
}

impl PathHandles {
    pub fn from_symmetric_drag(delta: Vec2) -> Self {
        Self {
            incoming: -delta,
            outgoing: delta,
        }
    }
}

fn cubic_extrema_parameters(
    p0: Vec2,
    p1: Vec2,
    p2: Vec2,
    p3: Vec2,
    axis: usize,
) -> [Option<f32>; 2] {
    let component = |point: Vec2| if axis == 0 { point.x } else { point.y };
    let (p0, p1, p2, p3) = (component(p0), component(p1), component(p2), component(p3));
    // Solve in f64 to avoid overflowing intermediate f32 products, then
    // use the stable q-form to avoid cancellation for a small root when
    // |b| is much larger than sqrt(discriminant).
    let (p0, p1, p2, p3) = (p0 as f64, p1 as f64, p2 as f64, p3 as f64);
    let a = -p0 + 3.0 * p1 - 3.0 * p2 + p3;
    let b = 2.0 * (p0 - 2.0 * p1 + p2);
    let c = p1 - p0;
    let epsilon = f32::EPSILON as f64;
    if a.abs() <= epsilon {
        return if b.abs() <= epsilon {
            [None, None]
        } else {
            let root = (-c / b) as f32;
            root.is_finite()
                .then_some(root)
                .map_or([None, None], |t| [Some(t), None])
        };
    }

    let discriminant = b.mul_add(b, -4.0 * a * c);
    if !discriminant.is_finite() || discriminant < 0.0 {
        return [None, None];
    }
    let sqrt = discriminant.sqrt();
    let q = -0.5 * (b + sqrt.copysign(b));
    if q.abs() <= f64::EPSILON {
        let root = (-b / (2.0 * a)) as f32;
        return root
            .is_finite()
            .then_some(root)
            .map_or([None, None], |t| [Some(t), None]);
    }

    let roots = [q / a, c / q];
    roots.map(|root| {
        let t = root as f32;
        t.is_finite().then_some(t)
    })
}

fn cubic_point(p0: Vec2, p1: Vec2, p2: Vec2, p3: Vec2, t: f32) -> Vec2 {
    let one_minus_t = 1.0 - t;
    p0 * one_minus_t.powi(3)
        + p1 * (3.0 * one_minus_t.powi(2) * t)
        + p2 * (3.0 * one_minus_t * t.powi(2))
        + p3 * t.powi(3)
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum FillEdge {
    Hard,
    #[default]
    AntiAlias,
    Feather,
}

impl FillEdge {
    pub const ALL: [Self; 3] = [Self::Hard, Self::AntiAlias, Self::Feather];

    pub fn label(self) -> &'static str {
        match self {
            Self::Hard => "Hard",
            Self::AntiAlias => "Anti-Alias",
            Self::Feather => "Feather",
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Self::AntiAlias
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Default, Serialize, Deserialize)]
pub enum FillTexture {
    #[default]
    None,
    // Paper & Grain
    Grain,
    Parchment,
    Paper,
    Sandpaper,
    Plaster,
    Felt,
    Mezzotint,
    // Fabric & Weave
    Canvas,
    Burlap,
    Weave,
    Plaid,
    Argyle,
    Waffle,
    Mesh,
    // Nature & Organic
    Wood,
    Marble,
    Onyx,
    Sand,
    Grass,
    Fur,
    Smoky,
    Vein,
    Swirl,
    Fiber,
    // Metal & Surface
    BrushedMetal,
    Scratch,
    Oilslick,
    Brick,
    // Lines & Hatch
    Lines,
    VerticalLines,
    DiagonalLines,
    Crosshatch,
    Hatch,
    Stripes,
    // Geometric & Dots
    Grid,
    Dots,
    Checker,
    Hexagon,
    Circles,
    Confetti,
}

impl FillTexture {
    #[cfg(test)]
    pub const ALL: [Self; 41] = [
        Self::None,
        Self::Grain,
        Self::Parchment,
        Self::Paper,
        Self::Sandpaper,
        Self::Plaster,
        Self::Felt,
        Self::Mezzotint,
        Self::Canvas,
        Self::Burlap,
        Self::Weave,
        Self::Plaid,
        Self::Argyle,
        Self::Waffle,
        Self::Mesh,
        Self::Wood,
        Self::Marble,
        Self::Onyx,
        Self::Sand,
        Self::Grass,
        Self::Fur,
        Self::Smoky,
        Self::Vein,
        Self::Swirl,
        Self::Fiber,
        Self::BrushedMetal,
        Self::Scratch,
        Self::Oilslick,
        Self::Brick,
        Self::Lines,
        Self::VerticalLines,
        Self::DiagonalLines,
        Self::Crosshatch,
        Self::Hatch,
        Self::Stripes,
        Self::Grid,
        Self::Dots,
        Self::Checker,
        Self::Hexagon,
        Self::Circles,
        Self::Confetti,
    ];

    pub const CATEGORIES: &'static [(&'static str, &'static [Self])] = &[
        (
            "Paper & Grain",
            &[
                Self::Grain,
                Self::Parchment,
                Self::Paper,
                Self::Sandpaper,
                Self::Plaster,
                Self::Felt,
                Self::Mezzotint,
            ],
        ),
        (
            "Fabric & Weave",
            &[
                Self::Canvas,
                Self::Burlap,
                Self::Weave,
                Self::Plaid,
                Self::Argyle,
                Self::Waffle,
                Self::Mesh,
            ],
        ),
        (
            "Nature & Organic",
            &[
                Self::Wood,
                Self::Marble,
                Self::Onyx,
                Self::Sand,
                Self::Grass,
                Self::Fur,
                Self::Smoky,
                Self::Vein,
                Self::Swirl,
                Self::Fiber,
            ],
        ),
        (
            "Metal & Surface",
            &[
                Self::BrushedMetal,
                Self::Scratch,
                Self::Oilslick,
                Self::Brick,
            ],
        ),
        (
            "Lines & Hatch",
            &[
                Self::Lines,
                Self::VerticalLines,
                Self::DiagonalLines,
                Self::Crosshatch,
                Self::Hatch,
                Self::Stripes,
            ],
        ),
        (
            "Geometric & Dots",
            &[
                Self::Grid,
                Self::Dots,
                Self::Checker,
                Self::Hexagon,
                Self::Circles,
                Self::Confetti,
            ],
        ),
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::None => "None",
            Self::Grain => "Grain",
            Self::Parchment => "Parchment",
            Self::Paper => "Paper",
            Self::Sandpaper => "Sandpaper",
            Self::Plaster => "Plaster",
            Self::Felt => "Felt",
            Self::Mezzotint => "Mezzotint",
            Self::Canvas => "Canvas",
            Self::Burlap => "Burlap",
            Self::Weave => "Weave",
            Self::Plaid => "Plaid",
            Self::Argyle => "Argyle",
            Self::Waffle => "Waffle",
            Self::Mesh => "Mesh",
            Self::Wood => "Wood",
            Self::Marble => "Marble",
            Self::Onyx => "Onyx",
            Self::Sand => "Sand",
            Self::Grass => "Grass",
            Self::Fur => "Fur",
            Self::Smoky => "Smoky",
            Self::Vein => "Vein",
            Self::Swirl => "Swirl",
            Self::Fiber => "Fiber",
            Self::BrushedMetal => "Brushed Metal",
            Self::Scratch => "Scratch",
            Self::Oilslick => "Oilslick",
            Self::Brick => "Brick",
            Self::Lines => "Lines (Horiz)",
            Self::VerticalLines => "Lines (Vert)",
            Self::DiagonalLines => "Diagonal Lines",
            Self::Crosshatch => "Crosshatch",
            Self::Hatch => "Hatch",
            Self::Stripes => "Stripes",
            Self::Grid => "Grid",
            Self::Dots => "Dots",
            Self::Checker => "Checker",
            Self::Hexagon => "Hexagon",
            Self::Circles => "Circles",
            Self::Confetti => "Confetti",
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Self::None
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum StrokePosition {
    Inside,
    #[default]
    Center,
    Outside,
}

impl StrokePosition {
    pub fn is_default(&self) -> bool {
        *self == Self::Center
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum StrokeStyle {
    #[default]
    BasicHard,
    BasicSoft,
    PixelSoft,
    Dashed,
    Dotted,
    Calligraphy,
}

impl StrokeStyle {
    pub const ALL: [Self; 6] = [
        Self::BasicHard,
        Self::BasicSoft,
        Self::PixelSoft,
        Self::Dashed,
        Self::Dotted,
        Self::Calligraphy,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::BasicHard => "Basic Hard",
            Self::BasicSoft => "Basic Soft",
            Self::PixelSoft => "1-Pixel Soft",
            Self::Dashed => "Dashed",
            Self::Dotted => "Dotted",
            Self::Calligraphy => "Calligraphy",
        }
    }

    pub fn is_default(&self) -> bool {
        *self == Self::BasicHard
    }
}

fn is_zero_f32(v: &f32) -> bool {
    *v == 0.0
}

fn is_false(v: &bool) -> bool {
    !*v
}

fn default_true() -> bool {
    true
}

fn is_true(v: &bool) -> bool {
    *v
}

fn default_texture_scale() -> f32 {
    100.0
}

fn is_default_texture_scale(v: &f32) -> bool {
    (*v - 100.0).abs() < 1e-3
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Obj {
    pub kind: Shape,
    pub fill: Option<Color32>,
    /// Optional gradient fill rendered instead of the flat `fill`.
    pub gradient: Option<GradientFill>,
    #[serde(default, skip_serializing_if = "FillEdge::is_default")]
    pub fill_edge: FillEdge,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub fill_feather: f32,
    #[serde(default, skip_serializing_if = "FillTexture::is_default")]
    pub fill_texture: FillTexture,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub fill_texture_amount: f32,
    #[serde(default, skip_serializing_if = "is_false")]
    pub fill_texture_transparent: bool,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub fill_texture_angle: f32,
    #[serde(
        default = "default_texture_scale",
        skip_serializing_if = "is_default_texture_scale"
    )]
    pub fill_texture_scale: f32,
    /// When `true` (default), texture coordinates are anchored to the object's
    /// bounding box so the texture moves with the object at every angle.
    /// When `false`, coordinates are anchored to the global canvas origin.
    #[serde(default = "default_true", skip_serializing_if = "is_true")]
    pub fill_texture_local: bool,
    pub stroke: Option<Color32>,
    pub width: f32,
    #[serde(default, skip_serializing_if = "StrokePosition::is_default")]
    pub stroke_position: StrokePosition,
    #[serde(default, skip_serializing_if = "StrokeStyle::is_default")]
    pub stroke_style: StrokeStyle,
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub stroke_edge: f32,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub style_name: Option<String>,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub effects: Vec<LiveEffect>,
    /// Native `EFLv` effects carried verbatim from an opened Fireworks file.
    /// The typed `effects` above are the app's own; these are re-emitted
    /// unchanged so unmodeled Live Filters survive a round trip.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub native_effects: Vec<::doc::model::Effect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_shape: Option<SmartShapeParams>,
    #[serde(default, skip_serializing_if = "TextStyle::is_default")]
    pub text_style: TextStyle,
    /// Nine-slice insets (left, top, right, bottom) in object units.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub nine_slice: Option<[f32; 4]>,
    /// Interior cutout rings for compound `Shape::Path` objects (e.g. Punch / boolean holes).
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub path_holes: Vec<Vec<Vec2>>,
    /// Clockwise rotation angle in radians around the object's center for shapes
    /// whose geometry is stored axis-aligned (`Bitmap`, `Text`, `SymbolInstance`,
    /// `Gradient`, `Slice`).
    #[serde(default, skip_serializing_if = "is_zero_f32")]
    pub rotation_rad: f32,
    #[serde(skip)]
    pub(crate) path_triangulation_cache: crate::geometry::PathTriangulationCache,
}

impl Obj {
    pub fn nested_child(&self, path: &[usize]) -> Option<&Obj> {
        let mut cur = self;
        for &idx in path {
            match &cur.kind {
                Shape::Group { children } => cur = children.get(idx)?,
                _ => return None,
            }
        }
        Some(cur)
    }

    pub fn nested_child_mut(&mut self, path: &[usize]) -> Option<&mut Obj> {
        let mut cur = self;
        for &idx in path {
            match &mut cur.kind {
                Shape::Group { children } => cur = children.get_mut(idx)?,
                _ => return None,
            }
        }
        Some(cur)
    }

    pub fn new(kind: Shape, fill: Option<Color32>, stroke: Option<Color32>) -> Self {
        let name = match &kind {
            Shape::Rect { corner_radius, .. } => {
                if *corner_radius > 0.0 {
                    "Rounded Rectangle".to_string()
                } else {
                    "Rectangle".to_string()
                }
            }
            Shape::Ellipse { .. } => "Ellipse".to_string(),
            Shape::Line { .. } => "Line".to_string(),
            Shape::Polygon { star_inner, .. } => {
                if *star_inner < 0.99 {
                    "Star".to_string()
                } else {
                    "Polygon".to_string()
                }
            }
            Shape::Path { .. } => "Path".to_string(),
            Shape::Text { text, .. } => {
                if text.is_empty() {
                    "Text".to_string()
                } else {
                    text.clone()
                }
            }
            Shape::Gradient { .. } => "Gradient".to_string(),
            Shape::Bitmap { .. } => "Bitmap".to_string(),
            Shape::Slice { is_hotspot, .. } => {
                if *is_hotspot {
                    "Hotspot".to_string()
                } else {
                    "Slice".to_string()
                }
            }
            Shape::SymbolInstance { symbol_id, .. } => format!("Symbol {}", symbol_id + 1),
            Shape::Group { children } => format!("Group ({} objects)", children.len()),
        };
        Self {
            kind,
            fill,
            gradient: None,
            fill_edge: FillEdge::AntiAlias,
            fill_feather: 0.0,
            fill_texture: FillTexture::None,
            fill_texture_amount: 0.0,
            fill_texture_transparent: false,
            fill_texture_angle: 0.0,
            fill_texture_scale: 100.0,
            fill_texture_local: true,
            stroke,
            width: 1.0,
            stroke_position: StrokePosition::Center,
            stroke_style: StrokeStyle::BasicHard,
            stroke_edge: 0.0,
            style_name: None,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            name,
            visible: true,
            locked: false,
            effects: Vec::new(),
            native_effects: Vec::new(),
            smart_shape: None,
            text_style: TextStyle::default(),
            nine_slice: None,
            path_holes: Vec::new(),
            rotation_rad: 0.0,
            path_triangulation_cache: crate::geometry::PathTriangulationCache::default(),
        }
    }

    /// Nine-slice split fractions along each axis: `[0, a, b, 1]`. `insets` are
    /// (left, top, right, bottom) in source units and `size` is the full extent
    /// of the rect being split, so callers pass the pixel size for the source
    /// and the display size for the destination.
    pub fn nine_slice_splits(size: Vec2, insets: [f32; 4]) -> ([f32; 4], [f32; 4]) {
        let [left, top, right, bottom] = insets;
        let w = size.x.max(1.0);
        let h = size.y.max(1.0);
        (
            [
                0.0,
                (left / w).clamp(0.0, 0.49),
                (1.0 - right / w).clamp(0.51, 1.0),
                1.0,
            ],
            [
                0.0,
                (top / h).clamp(0.0, 0.49),
                (1.0 - bottom / h).clamp(0.51, 1.0),
                1.0,
            ],
        )
    }

    pub fn type_label(&self) -> &'static str {
        match &self.kind {
            Shape::Rect { corner_radius, .. } => {
                if *corner_radius > 0.0 {
                    "Rounded Rect"
                } else {
                    "Rectangle"
                }
            }
            Shape::Ellipse { .. } => "Ellipse",
            Shape::Line { .. } => "Line",
            Shape::Polygon { star_inner, .. } => {
                if *star_inner < 0.99 {
                    "Star"
                } else {
                    "Polygon"
                }
            }
            Shape::Path { .. } => "Vector Path",
            Shape::Text { .. } => "Text",
            Shape::Gradient { .. } => "Gradient",
            Shape::Bitmap { .. } => "Bitmap",
            Shape::Slice {
                is_hotspot: true, ..
            } => "Web Hotspot",
            Shape::Slice {
                is_hotspot: false, ..
            } => "Web Slice",
            Shape::SymbolInstance { .. } => "Symbol Instance",
            Shape::Group { .. } => "Group",
        }
    }

    /// Generate polygon vertices in document coordinates.
    pub fn polygon_vertices(
        center: Vec2,
        radius: f32,
        sides: u32,
        star_inner: f32,
        angle_rad: f32,
    ) -> Vec<Vec2> {
        let n = sides.max(3) as usize;
        let is_star = (star_inner - 1.0).abs() > 0.01;
        let total = if is_star { n * 2 } else { n };
        let mut pts = Vec::with_capacity(total);
        for i in 0..total {
            let frac = i as f32 / total as f32;
            let theta = angle_rad - std::f32::consts::FRAC_PI_2 + frac * std::f32::consts::TAU;
            let r = if is_star && i % 2 == 1 {
                radius * star_inner.clamp(0.1, 1.0)
            } else {
                radius
            };
            pts.push(center + Vec2::new(r * theta.cos(), r * theta.sin()));
        }
        pts
    }

    pub(crate) fn rounded_rect_path_with_handles(
        min: Vec2,
        max: Vec2,
        corner_radius: f32,
    ) -> (Vec<Vec2>, Vec<PathHandles>) {
        let lo = min.min(max);
        let hi = min.max(max);
        let radius = corner_radius
            .max(0.0)
            .min((hi.x - lo.x) * 0.5)
            .min((hi.y - lo.y) * 0.5);
        if radius <= 0.5 {
            return (
                vec![lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)],
                vec![PathHandles::default(); 4],
            );
        }
        let k = 0.552_284_8 * radius;
        (
            vec![
                Vec2::new(lo.x + radius, lo.y),
                Vec2::new(hi.x - radius, lo.y),
                Vec2::new(hi.x, lo.y + radius),
                Vec2::new(hi.x, hi.y - radius),
                Vec2::new(hi.x - radius, hi.y),
                Vec2::new(lo.x + radius, hi.y),
                Vec2::new(lo.x, hi.y - radius),
                Vec2::new(lo.x, lo.y + radius),
            ],
            vec![
                PathHandles {
                    incoming: Vec2::new(-k, 0.0),
                    outgoing: Vec2::ZERO,
                },
                PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(k, 0.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, -k),
                    outgoing: Vec2::ZERO,
                },
                PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(0.0, k),
                },
                PathHandles {
                    incoming: Vec2::new(k, 0.0),
                    outgoing: Vec2::ZERO,
                },
                PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(-k, 0.0),
                },
                PathHandles {
                    incoming: Vec2::new(0.0, k),
                    outgoing: Vec2::ZERO,
                },
                PathHandles {
                    incoming: Vec2::ZERO,
                    outgoing: Vec2::new(0.0, -k),
                },
            ],
        )
    }

    /// The axis-aligned bounding box, always normalised so `lo <= hi` on both axes.
    pub fn bounds(&self) -> Option<(Vec2, Vec2)> {
        let (lo, hi) = self.unrotated_bounds()?;
        if self.rotation_rad.abs() <= 1e-6 {
            return Some((lo, hi));
        }
        let c = (lo + hi) * 0.5;
        let (sin_a, cos_a) = self.rotation_rad.sin_cos();
        let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
        let mut rlo = Vec2::splat(f32::MAX);
        let mut rhi = Vec2::splat(f32::MIN);
        for p in corners {
            let d = p - c;
            let rp = c + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a);
            rlo = rlo.min(rp);
            rhi = rhi.max(rp);
        }
        Some((rlo, rhi))
    }

    pub fn unrotated_bounds(&self) -> Option<(Vec2, Vec2)> {
        match &self.kind {
            Shape::Rect { min, max, .. } => Some(((*min).min(*max), (*min).max(*max))),
            Shape::Ellipse { center, radius, .. } => {
                let r = radius.abs();
                Some((*center - r, *center + r))
            }
            Shape::Line { a, b } => Some(((*a).min(*b), (*a).max(*b))),
            Shape::Polygon {
                center,
                radius,
                sides,
                star_inner,
                angle_rad,
            } => {
                let pts = Self::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
                let mut lo = pts[0];
                let mut hi = pts[0];
                for p in &pts {
                    lo = lo.min(*p);
                    hi = hi.max(*p);
                }
                Some((lo, hi))
            }
            Shape::Path {
                points,
                closed,
                handles,
            } => {
                if points.is_empty() {
                    return None;
                }
                let mut lo = points[0];
                let mut hi = points[0];
                let segment_count = if *closed {
                    points.len()
                } else {
                    points.len().saturating_sub(1)
                };
                for &point in points {
                    lo = lo.min(point);
                    hi = hi.max(point);
                }
                for index in 0..segment_count {
                    let next = (index + 1) % points.len();
                    let start = points[index];
                    let end = points[next];
                    let control_start = start
                        + handles
                            .get(index)
                            .map(|handle| handle.outgoing)
                            .unwrap_or(Vec2::ZERO);
                    let control_end = end
                        + handles
                            .get(next)
                            .map(|handle| handle.incoming)
                            .unwrap_or(Vec2::ZERO);
                    for axis in 0..2 {
                        for t in
                            cubic_extrema_parameters(start, control_start, control_end, end, axis)
                                .into_iter()
                                .flatten()
                                .filter(|t| *t > 0.0 && *t < 1.0)
                        {
                            let point = cubic_point(start, control_start, control_end, end, t);
                            lo = lo.min(point);
                            hi = hi.max(point);
                        }
                    }
                }
                Some((lo, hi))
            }
            Shape::Text { at, text, size, .. } => {
                // Multi-line and word-wrapped text occupy one line height per line.
                let wrapped = wrap_text_lines(text, *size, self.text_style.wrap_width);
                let lines = wrapped.len().max(1) as f32;
                let w = match self.text_style.wrap_width {
                    Some(max_w) if max_w.is_finite() && max_w > 0.0 => max_w.max(*size * 0.5),
                    _ => text_width(text, *size),
                };
                let (x0, x1) = match self.text_style.align {
                    TextAlign::Left => (at.x, at.x + w),
                    TextAlign::Center => (at.x - w * 0.5, at.x + w * 0.5),
                    TextAlign::Right => (at.x - w, at.x),
                };
                Some((
                    Vec2::new(x0, at.y - size * 1.2 * lines),
                    Vec2::new(x1, at.y),
                ))
            }
            Shape::Gradient { min, max, .. } => Some(((*min).min(*max), (*min).max(*max))),
            Shape::Bitmap { at, size, .. } => Some((*at, *at + *size)),
            Shape::Slice { min, max, .. } => Some(((*min).min(*max), (*min).max(*max))),
            Shape::SymbolInstance {
                at, scale, size, ..
            } => {
                let s = Vec2::new(size.x * scale.x.abs(), size.y * scale.y.abs());
                Some((*at, *at + s))
            }
            Shape::Group { children } => {
                let mut lo = Vec2::splat(f32::MAX);
                let mut hi = Vec2::splat(f32::MIN);
                let mut any = false;
                for ch in children {
                    if let Some((clo, chi)) = ch.bounds() {
                        lo = lo.min(clo);
                        hi = hi.max(chi);
                        any = true;
                    }
                }
                any.then_some((lo, hi))
            }
        }
    }

    /// Dimensions of the stored RGBA buffer, independent of its on-canvas display size.
    pub fn bitmap_pixel_size(&self) -> Option<Vec2> {
        let Shape::Bitmap {
            pixels,
            size,
            pixel_size,
            ..
        } = &self.kind
        else {
            return None;
        };
        let stored = if pixel_size.x >= 1.0 && pixel_size.y >= 1.0 {
            *pixel_size
        } else {
            *size
        };
        let width = stored.x.max(1.0).floor() as usize;
        let height = stored.y.max(1.0).floor() as usize;
        (pixels.len() == width.saturating_mul(height).saturating_mul(4))
            .then_some(Vec2::new(width as f32, height as f32))
    }

    pub fn translate(&mut self, delta: Vec2) {
        match &mut self.kind {
            Shape::Rect { min, max, .. }
            | Shape::Gradient { min, max, .. }
            | Shape::Slice { min, max, .. } => {
                *min += delta;
                *max += delta;
            }
            Shape::Ellipse { center, .. } | Shape::Polygon { center, .. } => *center += delta,
            Shape::Line { a, b } => {
                *a += delta;
                *b += delta;
            }
            Shape::Path { points, .. } => {
                for p in points.iter_mut() {
                    *p += delta;
                }
                for hole in &mut self.path_holes {
                    for p in hole.iter_mut() {
                        *p += delta;
                    }
                }
            }
            Shape::Text { at, .. }
            | Shape::Bitmap { at, .. }
            | Shape::SymbolInstance { at, .. } => *at += delta,
            Shape::Group { children } => {
                for ch in children.iter_mut() {
                    ch.translate(delta);
                }
            }
        }
        if let Some(smart) = &mut self.smart_shape {
            smart.center += delta;
        }
    }

    /// Resize the object's bounding box to `(new_lo, new_hi)`.
    pub fn set_bounds(&mut self, new_lo: Vec2, new_hi: Vec2) {
        let mut lo = new_lo.min(new_hi);
        let mut hi = new_lo.max(new_hi);
        let prev_unrotated = self.unrotated_bounds();
        // For objects stored axis-aligned with a separate `rotation_rad`
        // (`Bitmap`, `Text`, `SymbolInstance`, `Gradient`, `Slice`), `bounds()`
        // returns the expanded rotated AABB. Map the resized AABB back into
        // unrotated local coordinates so dragging a handle never turns a
        // rotated graphic into a square or swaps axes wrong.
        if self.rotation_rad.abs() > 1e-6
            && let (Some((old_ulo, old_uhi)), Some((old_rlo, old_rhi))) =
                (prev_unrotated, self.bounds())
        {
            let old_usize = (old_uhi - old_ulo).max(Vec2::splat(f32::EPSILON));
            let old_rsize = (old_rhi - old_rlo).max(Vec2::splat(f32::EPSILON));
            let new_rsize = (hi - lo).max(Vec2::splat(f32::EPSILON));
            let sx_aabb = new_rsize.x / old_rsize.x;
            let sy_aabb = new_rsize.y / old_rsize.y;
            let (sin_a, cos_a) = self.rotation_rad.sin_cos();
            let c2 = cos_a * cos_a;
            let s2 = sin_a * sin_a;
            let local_sx = (sx_aabb * c2 + sy_aabb * s2).max(f32::EPSILON);
            let local_sy = (sx_aabb * s2 + sy_aabb * c2).max(f32::EPSILON);
            let new_usize = Vec2::new(old_usize.x * local_sx, old_usize.y * local_sy);
            let new_center = (lo + hi) * 0.5;
            lo = new_center - new_usize * 0.5;
            hi = new_center + new_usize * 0.5;
        }
        // Preserve deliberate sub-pixel sizes. A one-unit floor makes an
        // aggregate resize expand small objects independently, so they no
        // longer scale with the rest of the selection.
        let new_size = (hi - lo).max(Vec2::splat(f32::EPSILON));
        let prev_bounds = prev_unrotated;
        let nine_slice = self.nine_slice;
        if let (Shape::Rect { corner_radius, .. }, Some((old_lo, old_hi))) =
            (&self.kind, prev_bounds)
            && *corner_radius > 0.5
            && nine_slice.is_none()
        {
            let old_size = (old_hi - old_lo).max(Vec2::splat(f32::EPSILON));
            let scale = new_size / old_size;
            let tolerance = scale.x.max(scale.y).max(1.0) * 1.0e-5;
            if (scale.x - scale.y).abs() > tolerance {
                let Shape::Rect {
                    min,
                    max,
                    corner_radius,
                    ..
                } = &self.kind
                else {
                    return;
                };
                let (mut points, mut handles) =
                    Self::rounded_rect_path_with_handles(*min, *max, *corner_radius);
                for point in &mut points {
                    *point = lo + ((*point - old_lo) / old_size) * new_size;
                }
                for handle in &mut handles {
                    handle.incoming =
                        Vec2::new(handle.incoming.x * scale.x, handle.incoming.y * scale.y);
                    handle.outgoing =
                        Vec2::new(handle.outgoing.x * scale.x, handle.outgoing.y * scale.y);
                }
                self.kind = Shape::Path {
                    points,
                    closed: true,
                    handles,
                };
                self.smart_shape = None;
                self.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
                return;
            }
        }
        match &mut self.kind {
            Shape::Rect {
                min,
                max,
                corner_radius,
                ..
            } => {
                if nine_slice.is_none()
                    && let Some((old_lo, old_hi)) = prev_bounds
                {
                    let old_size = (old_hi - old_lo).max(Vec2::splat(f32::EPSILON));
                    let scale = new_size / old_size;
                    *corner_radius =
                        ((*corner_radius).max(0.0) * scale.x).min(new_size.x.min(new_size.y) * 0.5);
                } else {
                    *corner_radius = (*corner_radius).min(new_size.x.min(new_size.y) * 0.5);
                }
                *min = lo;
                *max = lo + new_size;
            }
            Shape::Gradient { min, max, .. } | Shape::Slice { min, max, .. } => {
                *min = lo;
                *max = lo + new_size;
            }
            Shape::Ellipse { center, radius, .. } => {
                *center = lo + new_size * 0.5;
                *radius = new_size * 0.5;
            }
            Shape::Polygon { center, radius, .. } => {
                *center = lo + new_size * 0.5;
                *radius = new_size.x.min(new_size.y) * 0.5;
            }
            Shape::Line { a, b } => {
                let flip_x = a.x > b.x;
                let flip_y = a.y > b.y;
                a.x = if flip_x { hi.x } else { lo.x };
                b.x = if flip_x { lo.x } else { hi.x };
                a.y = if flip_y { hi.y } else { lo.y };
                b.y = if flip_y { lo.y } else { hi.y };
            }
            Shape::Path {
                points, handles, ..
            } => {
                if let Some((old_lo, old_hi)) = prev_bounds {
                    let old_size = (old_hi - old_lo).max(Vec2::splat(f32::EPSILON));
                    if let Some([inl, int, inr, inb]) = nine_slice {
                        let map_axis = |v: f32,
                                        old_min: f32,
                                        old_max: f32,
                                        new_min: f32,
                                        new_max: f32,
                                        s_in: f32,
                                        e_in: f32|
                         -> (f32, f32) {
                            let old_span = (old_max - old_min).max(f32::EPSILON);
                            let new_span = (new_max - new_min).max(f32::EPSILON);
                            let s = s_in.clamp(0.0, old_span * 0.49).min(new_span * 0.49);
                            let e = e_in.clamp(0.0, old_span * 0.49).min(new_span * 0.49);
                            let old_mid_lo = old_min + s;
                            let old_mid_hi = old_max - e;
                            let new_mid_lo = new_min + s;
                            let new_mid_hi = new_max - e;
                            if v <= old_mid_lo {
                                (new_min + (v - old_min), 1.0)
                            } else if v >= old_mid_hi {
                                (new_max - (old_max - v), 1.0)
                            } else {
                                let old_mid = (old_mid_hi - old_mid_lo).max(f32::EPSILON);
                                let new_mid = (new_mid_hi - new_mid_lo).max(f32::EPSILON);
                                let t = (v - old_mid_lo) / old_mid;
                                (new_mid_lo + t * new_mid, new_mid / old_mid)
                            }
                        };
                        for (idx, p) in points.iter_mut().enumerate() {
                            let (nx, sx) = map_axis(p.x, old_lo.x, old_hi.x, lo.x, hi.x, inl, inr);
                            let (ny, sy) = map_axis(p.y, old_lo.y, old_hi.y, lo.y, hi.y, int, inb);
                            *p = Vec2::new(nx, ny);
                            if let Some(handle) = handles.get_mut(idx) {
                                handle.incoming =
                                    Vec2::new(handle.incoming.x * sx, handle.incoming.y * sy);
                                handle.outgoing =
                                    Vec2::new(handle.outgoing.x * sx, handle.outgoing.y * sy);
                            }
                        }
                    } else {
                        let scale = new_size / old_size;
                        for p in points.iter_mut() {
                            let norm = (*p - old_lo) / old_size;
                            *p = lo + norm * new_size;
                        }
                        for handle in handles.iter_mut() {
                            handle.incoming =
                                Vec2::new(handle.incoming.x * scale.x, handle.incoming.y * scale.y);
                            handle.outgoing =
                                Vec2::new(handle.outgoing.x * scale.x, handle.outgoing.y * scale.y);
                        }
                    }
                    for hole in &mut self.path_holes {
                        for p in hole.iter_mut() {
                            let norm = (*p - old_lo) / old_size;
                            *p = lo + norm * new_size;
                        }
                    }
                }
            }
            Shape::Text { at, text, size, .. } => {
                // Resize the text box width and reflow wrapped lines instead of scaling
                // the font size or sliding single-line text left/right.
                let min_w = (*size * 1.5).max(16.0);
                let wrap_w = new_size.x.max(min_w);
                self.text_style.wrap_width = Some(wrap_w);
                let lines = wrap_text_lines(text, *size, Some(wrap_w)).len().max(1) as f32;

                let anchor_x = match self.text_style.align {
                    TextAlign::Left => lo.x,
                    TextAlign::Center => (lo.x + hi.x) * 0.5,
                    TextAlign::Right => hi.x,
                };
                // Keep the top edge pinned so shrinking horizontally wraps downward naturally.
                *at = Vec2::new(anchor_x, lo.y + *size * 1.2 * lines);
            }
            Shape::Bitmap {
                at,
                pixels,
                size,
                pixel_size,
            } => {
                if pixel_size.x < 1.0 || pixel_size.y < 1.0 {
                    let inferred = size.max(Vec2::splat(1.0));
                    let width = inferred.x.floor() as usize;
                    let height = inferred.y.floor() as usize;
                    if pixels.len() == width.saturating_mul(height).saturating_mul(4) {
                        *pixel_size = Vec2::new(width as f32, height as f32);
                    }
                }
                *at = lo;
                *size = new_size;
            }
            Shape::SymbolInstance {
                at, scale, size, ..
            } => {
                *at = lo;
                *scale = new_size / size.max(Vec2::splat(1.0));
            }
            Shape::Group { children } => {
                if let Some((old_lo, old_hi)) = prev_bounds {
                    let old_size = (old_hi - old_lo).max(Vec2::splat(1.0));
                    for ch in children.iter_mut() {
                        if let Some((clo, chi)) = ch.bounds() {
                            let n_lo = lo + ((clo - old_lo) / old_size) * new_size;
                            let n_hi = lo + ((chi - old_lo) / old_size) * new_size;
                            ch.set_bounds(n_lo, n_hi);
                        }
                    }
                }
            }
        }
        // Keep Smart/Auto Shape parametric bounds synchronized with resize transforms
        // so adjusting any dynamic handle or slider never resets size or position.
        if let Some(smart) = &mut self.smart_shape {
            smart.center = lo + new_size * 0.5;
            smart.half_size = (new_size * 0.5).max(Vec2::splat(1.0));
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Layer {
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub is_web_layer: bool,
    pub objects: Vec<Obj>,
    /// Parent layer index for sublayer organization. Flat layer order still
    /// drives paint order; nesting only affects the Layers tree.
    #[serde(default)]
    pub parent: Option<usize>,
}

impl Layer {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            visible: true,
            locked: false,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            is_web_layer: false,
            objects: Vec::new(),
            parent: None,
        }
    }

    pub fn web_layer() -> Self {
        let mut l = Self::new("Web Layer");
        l.is_web_layer = true;
        l
    }
}

/// Depth of a layer in the sublayer tree (0 for top-level layers). A malformed
/// cyclic `parent` chain is capped at the layer count instead of looping.
pub fn layer_depth(layers: &[Layer], index: usize) -> usize {
    let mut depth = 0usize;
    let mut current = layers.get(index).and_then(|l| l.parent);
    while let Some(parent) = current {
        if parent >= layers.len() || depth >= layers.len() {
            break;
        }
        depth += 1;
        current = layers.get(parent).and_then(|l| l.parent);
    }
    depth
}

/// A layer is visible only when it and every ancestor group are visible.
pub fn layer_effective_visible(layers: &[Layer], index: usize) -> bool {
    let mut current = Some(index);
    let mut guard = 0usize;
    while let Some(idx) = current {
        let Some(layer) = layers.get(idx) else {
            return false;
        };
        if !layer.visible {
            return false;
        }
        current = layer.parent;
        guard += 1;
        if guard > layers.len() {
            break;
        }
    }
    true
}

/// Clears parent links that point at the layer itself or form a cycle, so the
/// tree stays finite after reorders and deletions.
pub fn sanitize_layer_parents(layers: &mut [Layer]) {
    let len = layers.len();
    for index in 0..len {
        let mut current = layers[index].parent;
        let mut guard = 0usize;
        while let Some(parent) = current {
            if parent >= len || parent == index || guard >= len {
                layers[index].parent = None;
                break;
            }
            current = layers[parent].parent;
            guard += 1;
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct AnimationState {
    pub name: String,
    /// Frame delay in 1/100s of a second (CS6 default is 7 = 70ms).
    pub delay_cs: u32,
    pub layers: Vec<Layer>,
}

impl AnimationState {
    pub fn new(name: &str) -> Self {
        Self {
            name: name.to_string(),
            delay_cs: 7,
            layers: vec![Layer::new("Layer 1"), Layer::web_layer()],
        }
    }
}

/// Reusable Symbol definition in the Document Library.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct SymbolDef {
    pub id: usize,
    pub name: String,
    pub kind: String, // "Graphic", "Button", "Animation"
    pub objects: Vec<Obj>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Page {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub bg_color: Color32,
    pub transparent_bg: bool,
    pub layers: Vec<Layer>,
    pub states: Vec<AnimationState>,
    pub current_state: usize,
    pub guides_h: Vec<f32>,
    pub guides_v: Vec<f32>,
}

impl Page {
    pub fn new(name: &str, width: f32, height: f32) -> Self {
        let initial_layers = vec![Layer::new("Layer 1"), Layer::web_layer()];
        let mut state1 = AnimationState::new("State 1");
        state1.layers = initial_layers.clone();
        Self {
            name: name.to_string(),
            width,
            height,
            bg_color: Color32::WHITE,
            transparent_bg: false,
            layers: initial_layers,
            states: vec![state1],
            current_state: 0,
            guides_h: Vec::new(),
            guides_v: Vec::new(),
        }
    }

    /// Synchronize active `layers` into `states[current_state]`.
    pub fn sync_state(&mut self) {
        if self.states.is_empty() {
            let mut st = AnimationState::new("State 1");
            st.layers = self.layers.clone();
            self.states.push(st);
            self.current_state = 0;
        } else {
            let idx = self.current_state.min(self.states.len() - 1);
            self.states[idx].layers = self.layers.clone();
        }
    }

    /// Switch to animation state `index`, saving the current layers first.
    pub fn select_state(&mut self, index: usize) {
        self.sync_state();
        if index < self.states.len() {
            self.current_state = index;
            self.layers = self.states[index].layers.clone();
        }
    }
}

fn default_optimize_colors() -> u16 {
    256
}

fn default_transparency_mode() -> String {
    "Alpha Transparency".to_string()
}

/// Optimize panel settings (CS6 Optimize panel: format, palette, colors, quality, matte, dither, loss).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct OptimizeSettings {
    pub format: String, // "PNG32", "PNG24", "PNG8", "JPEG", "GIF", "WebP", "AVIF", "HEIC", "SVG", "ICO", "BMP", "TIFF"
    pub palette: String, // "Adaptive", "WebSnap Adaptive", "Web 216", "Exact", "Macintosh", "Windows", "Grayscale", "Black & White", "Uniform", "Custom"
    #[serde(default = "default_optimize_colors")]
    pub colors: u16, // 2..=256
    pub quality: u8,     // 1..=100
    pub dither: u8,      // 0..=100
    #[serde(default)]
    pub loss: u8, // 0..=100
    pub transparency: bool,
    #[serde(default = "default_transparency_mode")]
    pub transparency_mode: String,
    pub matte: Color32,
}

impl Default for OptimizeSettings {
    fn default() -> Self {
        Self {
            format: constants::EXPORT_DEFAULT_FORMAT.to_string(),
            palette: "Adaptive".to_string(),
            colors: 256,
            quality: 90,
            dither: 0,
            loss: 0,
            transparency: true,
            transparency_mode: default_transparency_mode(),
            matte: Color32::WHITE,
        }
    }
}

/// Native Fireworks material retained from an opened `.fw.png`: the
/// original chunk stream, the nodes the typed model did not interpret,
/// and a freshness marker for the `mkTS` tree they came from.
///
/// This is session state, not part of the layered project payload: it is
/// skipped by serde because the native chunks live in the same PNG.
#[derive(Clone, Debug, PartialEq)]
pub struct NativeFireworksSource {
    /// The original file's chunk stream (`mkTS` is replaced on save).
    pub chunks: Vec<::fwpng::chunk::RawChunk>,
    /// Nodes the document model did not interpret, preserved for re-emit.
    pub unknown: ::doc::fwmap::UnknownBag,
    /// Freshness marker of the `mkTS` data at load time, when known.
    pub mkts_marker: Option<String>,
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Document {
    pub name: String,
    pub width: f32,
    pub height: f32,
    pub dpi: u32,
    pub pages: Vec<Page>,
    pub current_page: usize,
    pub zoom: f32,
    pub pan: Vec2,
    pub dirty: bool,
    pub symbols: Vec<SymbolDef>,
    pub styles: Vec<StylePreset>,
    pub optimize: OptimizeSettings,
    pub urls: Vec<String>,
    /// Backing file, if this document has been saved. Stored per document so tab switches do
    /// not lose the save target.
    pub file_path: Option<PathBuf>,
    /// Opaque top-level JSON fields from newer/external schemas preserved across round-trips.
    #[serde(
        flatten,
        default,
        skip_serializing_if = "std::collections::BTreeMap::is_empty"
    )]
    pub unknown_fields: std::collections::BTreeMap<String, serde_json::Value>,
    /// Opaque native Fireworks material from the file this document was
    /// opened from. Skipped in the layered payload: reopening reads it
    /// from the PNG's own chunks.
    #[serde(skip)]
    pub native_source: Option<NativeFireworksSource>,

    /// A non-fatal notice raised while opening this document (for example a
    /// `.fw.png` whose native tree could not be decoded, so it fell back to
    /// the flattened raster). Transient: never serialized, cleared once the
    /// shell has shown it.
    #[serde(skip)]
    pub import_warning: Option<String>,
}

impl Document {
    pub fn new(width: f32, height: f32) -> Self {
        Self {
            name: "Untitled-1.fw.png".to_string(),
            width,
            height,
            dpi: constants::EXPORT_DEFAULT_DPI,
            pages: vec![Page::new("Page 1", width, height)],
            current_page: 0,
            zoom: constants::DEFAULT_ZOOM,
            pan: Vec2::new(0.0, 0.0),
            dirty: false,
            symbols: Vec::new(),
            styles: StylePreset::default_styles(),
            optimize: OptimizeSettings::default(),
            urls: vec![
                "https://github.com/aliasfoxkde/FireCraft".to_string(),
                "https://github.com/aliasfoxkde/FireCraft/wiki".to_string(),
                "index.html".to_string(),
            ],
            file_path: None,
            unknown_fields: std::collections::BTreeMap::new(),
            native_source: None,
            import_warning: None,
        }
    }

    pub fn page(&self) -> &Page {
        let i = self.current_page.min(self.pages.len().saturating_sub(1));
        &self.pages[i]
    }

    pub fn page_mut(&mut self) -> &mut Page {
        let i = self.current_page.min(self.pages.len().saturating_sub(1));
        &mut self.pages[i]
    }

    pub fn total_objects_on_page(&self) -> usize {
        self.page().layers.iter().map(|l| l.objects.len()).sum()
    }
}

/// Snapshot of a page, used for undo/redo and the interactive History panel.
#[derive(Clone, Debug)]
pub struct Snapshot {
    pub label: String,
    pub page: usize,
    pub layers: Vec<Layer>,
    pub width: f32,
    pub height: f32,
    pub bg_color: Color32,
    pub transparent_bg: bool,
    /// Whole page list, captured only for structural page edits (add, delete,
    /// duplicate). Regular object edits leave this `None` so they stay cheap.
    pub pages: Option<Vec<Page>>,
}

impl Document {
    pub fn snapshot(&self, label: &str) -> Snapshot {
        let p = self.page();
        Snapshot {
            label: label.to_string(),
            page: self.current_page,
            layers: p.layers.clone(),
            width: p.width,
            height: p.height,
            bg_color: p.bg_color,
            transparent_bg: p.transparent_bg,
            pages: None,
        }
    }

    /// Captures the whole page list so structural page edits can be undone;
    /// regular edits use [`Self::snapshot`] and stay single-page.
    pub fn snapshot_all_pages(&self, label: &str) -> Snapshot {
        Snapshot {
            pages: Some(self.pages.clone()),
            ..self.snapshot(label)
        }
    }

    pub fn restore(&mut self, snap: &Snapshot) {
        if let Some(pages) = &snap.pages {
            self.pages = pages.clone();
            let idx = snap.page.min(self.pages.len().saturating_sub(1));
            self.current_page = idx;
            self.width = self.pages[idx].width;
            self.height = self.pages[idx].height;
            self.dirty = true;
            return;
        }
        if self.pages.is_empty() {
            return;
        }
        let idx = snap.page.min(self.pages.len() - 1);
        self.pages[idx].layers = snap.layers.clone();
        self.pages[idx].width = snap.width;
        self.pages[idx].height = snap.height;
        self.pages[idx].bg_color = snap.bg_color;
        self.pages[idx].transparent_bg = snap.transparent_bg;
        self.pages[idx].sync_state();
        self.width = snap.width;
        self.height = snap.height;
        self.current_page = idx;
        self.dirty = true;
    }
}

#[cfg(test)]
#[path = "../doc_tests.rs"]
mod tests;
