use eframe::egui::{Color32, Vec2};
use serde::{Deserialize, Deserializer, Serialize};

pub const MAX_GRADIENT_STOPS: usize = 12;
pub const MAX_OPACITY_STOPS: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
    Rectangle,
    Cone,
    Contour,
    Satin,
    Starburst,
    Folds,
    Ellipse,
    Bars,
    Ripples,
    Waves,
    Reflected,
    Diamond,
}

impl GradientKind {
    pub fn label(self) -> &'static str {
        match self {
            GradientKind::Linear => "Linear",
            GradientKind::Radial => "Radial",
            GradientKind::Rectangle => "Rectangle",
            GradientKind::Cone => "Cone",
            GradientKind::Contour => "Contour",
            GradientKind::Satin => "Satin",
            GradientKind::Starburst => "Starburst",
            GradientKind::Folds => "Folds",
            GradientKind::Ellipse => "Ellipse",
            GradientKind::Bars => "Bars",
            GradientKind::Ripples => "Ripples",
            GradientKind::Waves => "Waves",
            GradientKind::Reflected => "Reflected",
            GradientKind::Diamond => "Diamond",
        }
    }

    pub fn all() -> [GradientKind; 14] {
        [
            GradientKind::Linear,
            GradientKind::Radial,
            GradientKind::Rectangle,
            GradientKind::Cone,
            GradientKind::Contour,
            GradientKind::Satin,
            GradientKind::Starburst,
            GradientKind::Folds,
            GradientKind::Ellipse,
            GradientKind::Bars,
            GradientKind::Ripples,
            GradientKind::Waves,
            GradientKind::Reflected,
            GradientKind::Diamond,
        ]
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct GradientStop {
    pub offset: f32,
    pub color: Color32,
}

/// A native legacy gradient vertex that the UI's fixed editable ramp cannot hold.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct PreservedGradientVertex {
    pub position: f64,
    pub color_raw: i64,
}

#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct OpacityStop {
    pub offset: f32,
    pub opacity: f32,
}

impl Default for OpacityStop {
    fn default() -> Self {
        Self {
            offset: 0.0,
            opacity: 1.0,
        }
    }
}

fn default_stops() -> [GradientStop; MAX_GRADIENT_STOPS] {
    [GradientStop::default(); MAX_GRADIENT_STOPS]
}

fn deserialize_stops<'de, D>(
    deserializer: D,
) -> Result<[GradientStop; MAX_GRADIENT_STOPS], D::Error>
where
    D: Deserializer<'de>,
{
    let list = Vec::<GradientStop>::deserialize(deserializer)?;
    let mut out = [GradientStop::default(); MAX_GRADIENT_STOPS];
    for (dst, src) in out.iter_mut().zip(list) {
        *dst = src;
    }
    Ok(out)
}

fn default_opacity_stops() -> [OpacityStop; MAX_OPACITY_STOPS] {
    let mut arr = [OpacityStop::default(); MAX_OPACITY_STOPS];
    arr[0] = OpacityStop {
        offset: 0.0,
        opacity: 1.0,
    };
    arr[1] = OpacityStop {
        offset: 1.0,
        opacity: 1.0,
    };
    arr
}

fn deserialize_opacity_stops<'de, D>(
    deserializer: D,
) -> Result<[OpacityStop; MAX_OPACITY_STOPS], D::Error>
where
    D: Deserializer<'de>,
{
    let list = Vec::<OpacityStop>::deserialize(deserializer)?;
    let mut out = default_opacity_stops();
    for (dst, src) in out.iter_mut().zip(list) {
        *dst = src;
    }
    Ok(out)
}

/// Per-object gradient fill with 14 Fireworks-compatible types, multi-stop color ramp
/// (up to 12 stops), independent opacity ramp (up to 8 stops), and normalized axis.
/// `fill` in `Obj` remains the representative/fallback color used by thumbnails and CSS export.
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct GradientFill {
    pub start: Color32,
    pub end: Color32,
    /// Gradient axis endpoints in normalized object-bounds coordinates. Missing values in older
    /// project files retain the historic top-to-bottom gradient direction.
    #[serde(default = "default_gradient_start_pos")]
    pub start_pos: Vec2,
    #[serde(default = "default_gradient_end_pos")]
    pub end_pos: Vec2,
    #[serde(default)]
    pub kind: GradientKind,
    #[serde(default = "default_stops", deserialize_with = "deserialize_stops")]
    pub stops: [GradientStop; MAX_GRADIENT_STOPS],
    #[serde(default)]
    pub stop_count: u8,
    #[serde(
        default = "default_opacity_stops",
        deserialize_with = "deserialize_opacity_stops"
    )]
    pub opacity_stops: [OpacityStop; MAX_OPACITY_STOPS],
    #[serde(default)]
    pub opacity_stop_count: u8,
    /// Legacy native `FGVv` vertex ramp, preserved verbatim for re-export.
    /// The app does not edit these; `vertex_count` is the active length.
    #[serde(default = "default_stops", deserialize_with = "deserialize_stops")]
    pub vertices: [GradientStop; MAX_GRADIENT_STOPS],
    #[serde(default)]
    pub vertex_count: u8,
    /// Original native legacy vertices for the editable prefix. Reuse their exact
    /// values on export while the app representation remains unchanged.
    #[serde(default)]
    pub preserved_vertex_prefix: Vec<PreservedGradientVertex>,
    /// Legacy native `FGVv` vertices beyond the editable UI ramp capacity.
    /// These remain attached to the fill so edited saves do not truncate data.
    #[serde(default)]
    pub preserved_extra_vertices: Vec<PreservedGradientVertex>,
    /// Third native fill handle (elliptical squash), normalized to object
    /// bounds. `None` when the file carried no third point.
    #[serde(default)]
    pub third_pos: Option<Vec2>,
}

fn default_gradient_start_pos() -> Vec2 {
    Vec2::new(0.5, 0.0)
}

fn default_gradient_end_pos() -> Vec2 {
    Vec2::new(0.5, 1.0)
}

impl GradientFill {
    pub fn new(start: Color32, end: Color32) -> Self {
        let mut stops = [GradientStop::default(); MAX_GRADIENT_STOPS];
        stops[0] = GradientStop {
            offset: 0.0,
            color: start,
        };
        stops[1] = GradientStop {
            offset: 1.0,
            color: end,
        };
        Self {
            start,
            end,
            start_pos: default_gradient_start_pos(),
            end_pos: default_gradient_end_pos(),
            kind: GradientKind::Linear,
            stops,
            stop_count: 2,
            opacity_stops: default_opacity_stops(),
            opacity_stop_count: 2,
            vertices: default_stops(),
            vertex_count: 0,
            preserved_vertex_prefix: Vec::new(),
            preserved_extra_vertices: Vec::new(),
            third_pos: None,
        }
    }

    pub fn with_stops(kind: GradientKind, list: &[(f32, Color32)]) -> Self {
        let first = list.first().map(|s| s.1).unwrap_or(Color32::BLACK);
        let last = list.last().map(|s| s.1).unwrap_or(Color32::WHITE);
        let mut g = Self::new(first, last);
        g.kind = kind;
        let count = list.len().clamp(2, MAX_GRADIENT_STOPS);
        for (i, &(offset, color)) in list.iter().take(count).enumerate() {
            g.stops[i] = GradientStop {
                offset: offset.clamp(0.0, 1.0),
                color,
            };
        }
        g.stop_count = count as u8;
        g.normalize_stops();
        g
    }

    pub fn with_opacity_stops(mut self, list: &[(f32, f32)]) -> Self {
        let count = list.len().clamp(2, MAX_OPACITY_STOPS);
        for (i, &(offset, opacity)) in list.iter().take(count).enumerate() {
            self.opacity_stops[i] = OpacityStop {
                offset: offset.clamp(0.0, 1.0),
                opacity: opacity.clamp(0.0, 1.0),
            };
        }
        self.opacity_stop_count = count as u8;
        self.normalize_opacity_stops();
        self
    }

    pub fn active_stop_count(&self) -> usize {
        if self.stop_count >= 2 {
            (self.stop_count as usize).min(MAX_GRADIENT_STOPS)
        } else {
            2
        }
    }

    pub fn active_vertex_count(&self) -> usize {
        (self.vertex_count as usize).min(MAX_GRADIENT_STOPS)
    }

    pub fn active_opacity_stop_count(&self) -> usize {
        if self.opacity_stop_count >= 2 {
            (self.opacity_stop_count as usize).min(MAX_OPACITY_STOPS)
        } else {
            2
        }
    }

    pub fn has_opacity_variation(&self) -> bool {
        if self.opacity_stop_count < 2 {
            return false;
        }
        let n = self.active_opacity_stop_count();
        self.opacity_stops[..n]
            .iter()
            .any(|s| (s.opacity - 1.0).abs() > 1e-3)
    }

    pub fn stop_at(&self, index: usize) -> GradientStop {
        if self.stop_count < 2 {
            if index == 0 {
                GradientStop {
                    offset: 0.0,
                    color: self.start,
                }
            } else {
                GradientStop {
                    offset: 1.0,
                    color: self.end,
                }
            }
        } else {
            self.stops[index.min(self.active_stop_count() - 1)]
        }
    }

    pub fn opacity_stop_at(&self, index: usize) -> OpacityStop {
        if self.opacity_stop_count < 2 {
            if index == 0 {
                OpacityStop {
                    offset: 0.0,
                    opacity: 1.0,
                }
            } else {
                OpacityStop {
                    offset: 1.0,
                    opacity: 1.0,
                }
            }
        } else {
            self.opacity_stops[index.min(self.active_opacity_stop_count() - 1)]
        }
    }

    pub fn normalize_stops(&mut self) {
        if self.stop_count < 2 {
            self.stops[0] = GradientStop {
                offset: 0.0,
                color: self.start,
            };
            self.stops[1] = GradientStop {
                offset: 1.0,
                color: self.end,
            };
            self.stop_count = 2;
        }
        let n = (self.stop_count as usize).min(MAX_GRADIENT_STOPS);
        for s in &mut self.stops[..n] {
            s.offset = s.offset.clamp(0.0, 1.0);
        }
        self.stops[..n].sort_by(|a, b| a.offset.total_cmp(&b.offset));
        self.start = self.stops[0].color;
        self.end = self.stops[n - 1].color;
    }

    pub fn normalize_opacity_stops(&mut self) {
        if self.opacity_stop_count < 2 {
            self.opacity_stops[0] = OpacityStop {
                offset: 0.0,
                opacity: 1.0,
            };
            self.opacity_stops[1] = OpacityStop {
                offset: 1.0,
                opacity: 1.0,
            };
            self.opacity_stop_count = 2;
        }
        let n = (self.opacity_stop_count as usize).min(MAX_OPACITY_STOPS);
        for s in &mut self.opacity_stops[..n] {
            s.offset = s.offset.clamp(0.0, 1.0);
            s.opacity = s.opacity.clamp(0.0, 1.0);
        }
        self.opacity_stops[..n].sort_by(|a, b| a.offset.total_cmp(&b.offset));
    }

    pub fn add_stop(&mut self, offset: f32, color: Color32) -> Option<usize> {
        self.normalize_stops();
        let n = self.active_stop_count();
        if n >= MAX_GRADIENT_STOPS {
            return None;
        }
        let clamped = offset.clamp(0.0, 1.0);
        self.stops[n] = GradientStop {
            offset: clamped,
            color,
        };
        self.stop_count = (n + 1) as u8;
        self.normalize_stops();
        self.stops[..=n]
            .iter()
            .position(|s| (s.offset - clamped).abs() < 1e-4 && s.color == color)
    }

    pub fn remove_stop(&mut self, index: usize) -> bool {
        self.normalize_stops();
        let n = self.active_stop_count();
        if n <= 2 || index >= n {
            return false;
        }
        for i in index..(n - 1) {
            self.stops[i] = self.stops[i + 1];
        }
        self.stop_count = (n - 1) as u8;
        self.normalize_stops();
        true
    }

    pub fn add_opacity_stop(&mut self, offset: f32, opacity: f32) -> Option<usize> {
        self.normalize_opacity_stops();
        let n = self.active_opacity_stop_count();
        if n >= MAX_OPACITY_STOPS {
            return None;
        }
        let clamped_off = offset.clamp(0.0, 1.0);
        let clamped_op = opacity.clamp(0.0, 1.0);
        self.opacity_stops[n] = OpacityStop {
            offset: clamped_off,
            opacity: clamped_op,
        };
        self.opacity_stop_count = (n + 1) as u8;
        self.normalize_opacity_stops();
        self.opacity_stops[..=n].iter().position(|s| {
            (s.offset - clamped_off).abs() < 1e-4 && (s.opacity - clamped_op).abs() < 1e-4
        })
    }

    pub fn remove_opacity_stop(&mut self, index: usize) -> bool {
        self.normalize_opacity_stops();
        let n = self.active_opacity_stop_count();
        if n <= 2 || index >= n {
            return false;
        }
        for i in index..(n - 1) {
            self.opacity_stops[i] = self.opacity_stops[i + 1];
        }
        self.opacity_stop_count = (n - 1) as u8;
        self.normalize_opacity_stops();
        true
    }

    pub fn reverse(&mut self) {
        self.normalize_stops();
        let n = self.active_stop_count();
        for s in &mut self.stops[..n] {
            s.offset = (1.0 - s.offset).clamp(0.0, 1.0);
        }
        self.stops[..n].reverse();
        self.normalize_stops();

        if self.opacity_stop_count >= 2 {
            let on = self.active_opacity_stop_count();
            for s in &mut self.opacity_stops[..on] {
                s.offset = (1.0 - s.offset).clamp(0.0, 1.0);
            }
            self.opacity_stops[..on].reverse();
            self.normalize_opacity_stops();
        }
    }

    pub fn angle_deg(&self) -> f32 {
        let d = self.end_pos - self.start_pos;
        if d.length_sq() <= 1e-8 {
            90.0
        } else {
            let deg = d.y.atan2(d.x).to_degrees();
            if deg < 0.0 { deg + 360.0 } else { deg }
        }
    }

    pub fn set_angle_deg(&mut self, deg: f32) {
        let rad = deg.to_radians();
        let half = Vec2::new(rad.cos(), rad.sin()) * 0.5;
        let center = (self.start_pos + self.end_pos) * 0.5;
        self.start_pos = center - half;
        self.end_pos = center + half;
    }

    pub fn presets() -> Vec<(&'static str, GradientFill)> {
        vec![
            (
                "Black & White",
                GradientFill::with_stops(
                    GradientKind::Linear,
                    &[(0.0, Color32::WHITE), (1.0, Color32::BLACK)],
                ),
            ),
            (
                "Sunset",
                GradientFill::with_stops(
                    GradientKind::Linear,
                    &[
                        (0.0, Color32::from_rgb(255, 94, 98)),
                        (0.5, Color32::from_rgb(255, 195, 113)),
                        (1.0, Color32::from_rgb(106, 48, 147)),
                    ],
                ),
            ),
            (
                "Ocean",
                GradientFill::with_stops(
                    GradientKind::Linear,
                    &[
                        (0.0, Color32::from_rgb(0, 210, 255)),
                        (0.55, Color32::from_rgb(58, 123, 213)),
                        (1.0, Color32::from_rgb(15, 32, 75)),
                    ],
                ),
            ),
            (
                "Chrome",
                GradientFill::with_stops(
                    GradientKind::Reflected,
                    &[
                        (0.0, Color32::from_rgb(48, 54, 66)),
                        (0.45, Color32::from_rgb(236, 242, 248)),
                        (0.55, Color32::from_rgb(110, 118, 132)),
                        (1.0, Color32::from_rgb(218, 224, 232)),
                    ],
                ),
            ),
            (
                "Gold",
                GradientFill::with_stops(
                    GradientKind::Linear,
                    &[
                        (0.0, Color32::from_rgb(179, 121, 22)),
                        (0.5, Color32::from_rgb(255, 229, 127)),
                        (1.0, Color32::from_rgb(138, 86, 12)),
                    ],
                ),
            ),
            (
                "Rainbow",
                GradientFill::with_stops(
                    GradientKind::Linear,
                    &[
                        (0.0, Color32::from_rgb(239, 68, 68)),
                        (0.2, Color32::from_rgb(245, 158, 11)),
                        (0.4, Color32::from_rgb(234, 179, 8)),
                        (0.6, Color32::from_rgb(34, 197, 94)),
                        (0.8, Color32::from_rgb(59, 130, 246)),
                        (1.0, Color32::from_rgb(168, 85, 247)),
                    ],
                ),
            ),
            (
                "Radial Spotlight",
                GradientFill::with_stops(
                    GradientKind::Radial,
                    &[
                        (0.0, Color32::from_rgb(255, 255, 255)),
                        (0.6, Color32::from_rgb(96, 165, 250)),
                        (1.0, Color32::from_rgb(15, 23, 42)),
                    ],
                ),
            ),
            (
                "Satin Silk",
                GradientFill::with_stops(
                    GradientKind::Satin,
                    &[
                        (0.0, Color32::from_rgb(226, 232, 240)),
                        (0.5, Color32::from_rgb(100, 116, 139)),
                        (1.0, Color32::from_rgb(30, 41, 59)),
                    ],
                ),
            ),
            (
                "Neon Pulse",
                GradientFill::with_stops(
                    GradientKind::Diamond,
                    &[
                        (0.0, Color32::from_rgb(244, 63, 94)),
                        (0.5, Color32::from_rgb(168, 85, 247)),
                        (1.0, Color32::from_rgb(6, 182, 212)),
                    ],
                ),
            ),
            (
                "Transparent Fade",
                GradientFill::with_stops(
                    GradientKind::Linear,
                    &[
                        (0.0, Color32::from_rgb(59, 130, 246)),
                        (1.0, Color32::from_rgb(59, 130, 246)),
                    ],
                )
                .with_opacity_stops(&[(0.0, 1.0), (1.0, 0.0)]),
            ),
        ]
    }

    /// Return the clamped interpolation parameter for a normalized point inside the object's
    /// bounds according to `self.kind`.
    pub fn t_at(&self, normalized_pos: Vec2) -> f32 {
        let axis = self.end_pos - self.start_pos;
        let length_sq = axis.length_sq();
        if !length_sq.is_finite() || length_sq <= 1.0e-12 {
            return 0.5;
        }
        let len = length_sq.sqrt();
        let dir = axis / len;
        let perp_dir = Vec2::new(-dir.y, dir.x);
        let rel = normalized_pos - self.start_pos;
        let center = (self.start_pos + self.end_pos) * 0.5;
        let from_center = normalized_pos - center;
        let half_len = (len * 0.5).max(1.0e-5);

        let raw = match self.kind {
            GradientKind::Linear => rel.dot(axis) / length_sq,
            GradientKind::Radial => from_center.length() / half_len,
            GradientKind::Rectangle => {
                let u = from_center.dot(dir).abs() / half_len;
                let v = from_center.dot(perp_dir).abs() / half_len;
                u.max(v)
            }
            GradientKind::Cone => {
                let u = from_center.dot(dir);
                let v = from_center.dot(perp_dir);
                let mut angle = v.atan2(u) / std::f32::consts::TAU;
                if angle < 0.0 {
                    angle += 1.0;
                }
                angle
            }
            GradientKind::Contour => {
                let u = normalized_pos.x.clamp(0.0, 1.0);
                let v = normalized_pos.y.clamp(0.0, 1.0);
                let edge_dist = u.min(1.0 - u).min(v.min(1.0 - v));
                1.0 - (edge_dist * 2.0).clamp(0.0, 1.0)
            }
            GradientKind::Satin => {
                let u = from_center.dot(dir) / half_len;
                let v = from_center.dot(perp_dir) / half_len;
                0.5 - 0.5 * (std::f32::consts::PI * (u + 0.5 * v)).cos()
            }
            GradientKind::Starburst => {
                let u = from_center.dot(dir);
                let v = from_center.dot(perp_dir);
                let r = (u * u + v * v).sqrt() / half_len;
                let theta = v.atan2(u);
                let star = 1.0 + 0.35 * (6.0 * theta).cos();
                r / star.max(0.25)
            }
            GradientKind::Folds => {
                let t = (rel.dot(axis) / length_sq).clamp(0.0, 1.0);
                let f = (t * 3.0).fract();
                1.0 - (2.0 * f - 1.0).abs()
            }
            GradientKind::Ellipse => {
                let u = from_center.dot(dir) / half_len;
                let v = from_center.dot(perp_dir) / (half_len * 0.65);
                (u * u + v * v).sqrt()
            }
            GradientKind::Bars => {
                let t = (rel.dot(axis) / length_sq).clamp(0.0, 1.0);
                let f = (t * 2.0).fract();
                1.0 - (2.0 * f - 1.0).abs()
            }
            GradientKind::Ripples => {
                let r = from_center.length() / half_len;
                0.5 - 0.5 * (std::f32::consts::TAU * 2.5 * r).cos()
            }
            GradientKind::Waves => {
                let u = rel.dot(axis) / length_sq;
                let v = from_center.dot(perp_dir) / half_len;
                let phase = 2.0 * u + 0.25 * (std::f32::consts::TAU * 1.5 * v).sin();
                0.5 - 0.5 * (std::f32::consts::TAU * phase).cos()
            }
            GradientKind::Reflected => {
                let t = (rel.dot(axis) / length_sq).clamp(0.0, 1.0);
                (t * 2.0 - 1.0).abs()
            }
            GradientKind::Diamond => (from_center.x.abs() + from_center.y.abs()) / half_len,
        };
        if raw.is_finite() {
            raw.clamp(0.0, 1.0)
        } else {
            0.5
        }
    }

    /// Returns the index of the stop whose screen X coordinate is within `max_px` of `px`.
    pub fn nearest_stop_px(&self, left: f32, width: f32, px: f32, max_px: f32) -> Option<usize> {
        (0..self.active_stop_count())
            .map(|i| (i, (left + width * self.stop_at(i).offset - px).abs()))
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|&(_, d)| d <= max_px)
            .map(|(i, _)| i)
    }

    /// Returns the index of the opacity stop whose screen X coordinate is within `max_px` of `px`.
    pub fn nearest_opacity_stop_px(
        &self,
        left: f32,
        width: f32,
        px: f32,
        max_px: f32,
    ) -> Option<usize> {
        (0..self.active_opacity_stop_count())
            .map(|i| {
                (
                    i,
                    (left + width * self.opacity_stop_at(i).offset - px).abs(),
                )
            })
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .filter(|&(_, d)| d <= max_px)
            .map(|(i, _)| i)
    }

    /// Sample the gradient color at normalized coordinates `normalized_pos` across all stops.
    pub fn sample(&self, normalized_pos: Vec2) -> Color32 {
        self.sample_t(self.t_at(normalized_pos))
    }

    /// Sample the color stops (before multiplying by independent opacity stops) at `t` in `0.0..=1.0`.
    pub fn sample_color_t(&self, t: f32) -> Color32 {
        let t = t.clamp(0.0, 1.0);
        if self.stop_count < 2 {
            return self.start.lerp_to_gamma(self.end, t);
        }
        let n = self.active_stop_count();
        let first = self.stops[0];
        if t <= first.offset {
            return first.color;
        }
        for i in 1..n {
            let prev = self.stops[i - 1];
            let curr = self.stops[i];
            if t <= curr.offset {
                let span = (curr.offset - prev.offset).max(1.0e-5);
                let local_t = ((t - prev.offset) / span).clamp(0.0, 1.0);
                return prev.color.lerp_to_gamma(curr.color, local_t);
            }
        }
        self.stops[n - 1].color
    }

    /// Sample the opacity stop ramp at `t` in `0.0..=1.0`.
    pub fn sample_opacity_t(&self, t: f32) -> f32 {
        if self.opacity_stop_count < 2 {
            return 1.0;
        }
        let t = t.clamp(0.0, 1.0);
        let n = self.active_opacity_stop_count();
        let first = self.opacity_stops[0];
        if t <= first.offset {
            return first.opacity.clamp(0.0, 1.0);
        }
        for i in 1..n {
            let prev = self.opacity_stops[i - 1];
            let curr = self.opacity_stops[i];
            if t <= curr.offset {
                let span = (curr.offset - prev.offset).max(1.0e-5);
                let local_t = ((t - prev.offset) / span).clamp(0.0, 1.0);
                return (prev.opacity + (curr.opacity - prev.opacity) * local_t).clamp(0.0, 1.0);
            }
        }
        self.opacity_stops[n - 1].opacity.clamp(0.0, 1.0)
    }

    /// Sample the final RGBA gradient color (combining color stops and opacity stops) at `t`.
    pub fn sample_t(&self, t: f32) -> Color32 {
        let c = self.sample_color_t(t);
        if !self.has_opacity_variation() {
            return c;
        }
        let op = self.sample_opacity_t(t);
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        let new_a = ((a as f32) * op).round().clamp(0.0, 255.0) as u8;
        Color32::from_rgba_unmultiplied(r, g, b, new_a)
    }
}
