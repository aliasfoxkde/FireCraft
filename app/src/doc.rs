//! Document model: pages, animation states, layers, vector/bitmap objects,
//! live effects, web slices/hotspots, symbols and styles.

use eframe::egui::{Color32, Vec2};

use crate::constants;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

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

/// Live non-destructive effects attached to an object (Fireworks CS6 Live Filters).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum LiveEffect {
    DropShadow {
        distance: f32,
        angle_deg: f32,
        blur: f32,
        color: Color32,
        enabled: bool,
    },
    InnerShadow {
        distance: f32,
        blur: f32,
        color: Color32,
        enabled: bool,
    },
    Glow {
        radius: f32,
        color: Color32,
        inner: bool,
        enabled: bool,
    },
    Bevel {
        width: f32,
        highlight: Color32,
        shadow: Color32,
        enabled: bool,
    },
    GaussianBlur {
        radius: f32,
        enabled: bool,
    },
    ColorAdjust {
        brightness: f32,
        contrast: f32,
        saturation: f32,
        enabled: bool,
    },
}

impl LiveEffect {
    pub fn label(&self) -> &'static str {
        match self {
            LiveEffect::DropShadow { .. } => "Drop Shadow",
            LiveEffect::InnerShadow { .. } => "Inner Shadow",
            LiveEffect::Glow { inner: false, .. } => "Outer Glow",
            LiveEffect::Glow { inner: true, .. } => "Inner Glow",
            LiveEffect::Bevel { .. } => "Inner Bevel",
            LiveEffect::GaussianBlur { .. } => "Gaussian Blur",
            LiveEffect::ColorAdjust { .. } => "Brightness/Contrast",
        }
    }

    pub fn is_enabled(&self) -> bool {
        match self {
            LiveEffect::DropShadow { enabled, .. }
            | LiveEffect::InnerShadow { enabled, .. }
            | LiveEffect::Glow { enabled, .. }
            | LiveEffect::Bevel { enabled, .. }
            | LiveEffect::GaussianBlur { enabled, .. }
            | LiveEffect::ColorAdjust { enabled, .. } => *enabled,
        }
    }

    pub fn set_enabled(&mut self, val: bool) {
        match self {
            LiveEffect::DropShadow { enabled, .. }
            | LiveEffect::InnerShadow { enabled, .. }
            | LiveEffect::Glow { enabled, .. }
            | LiveEffect::Bevel { enabled, .. }
            | LiveEffect::GaussianBlur { enabled, .. }
            | LiveEffect::ColorAdjust { enabled, .. } => *enabled = val,
        }
    }

    /// The values the menu and Properties inspector show for this effect. Keeping the
    /// formatting beside the enum prevents menus from drifting into their own static copy.
    pub fn summary(&self) -> String {
        match self {
            LiveEffect::DropShadow {
                distance,
                angle_deg,
                blur,
                ..
            } => format!("{distance:.0}px · {angle_deg:.0}° · blur {blur:.0}"),
            LiveEffect::InnerShadow { distance, blur, .. } => {
                format!("{distance:.0}px · blur {blur:.0}")
            }
            LiveEffect::Glow { radius, inner, .. } => {
                format!(
                    "{} · radius {radius:.0}",
                    if *inner { "Inner" } else { "Outer" }
                )
            }
            LiveEffect::Bevel { width, .. } => format!("width {width:.0}"),
            LiveEffect::GaussianBlur { radius, .. } => format!("radius {radius:.1}"),
            LiveEffect::ColorAdjust {
                brightness,
                contrast,
                saturation,
                ..
            } => format!("B {brightness:+.0} · C {contrast:+.0} · S {saturation:+.0}"),
        }
    }
}

/// Auto Shape variants from Fireworks CS6.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum AutoShapeKind {
    RoundedRect,
    Star,
    Polygon,
    Arrow,
    Callout,
    Pie,
    Donut,
    Spiral,
    Gear,
    ChamferRect,
    LShape,
    Cross,
}

impl AutoShapeKind {
    pub const ALL: [AutoShapeKind; 12] = [
        AutoShapeKind::RoundedRect,
        AutoShapeKind::Star,
        AutoShapeKind::Polygon,
        AutoShapeKind::Arrow,
        AutoShapeKind::Callout,
        AutoShapeKind::Pie,
        AutoShapeKind::Donut,
        AutoShapeKind::Spiral,
        AutoShapeKind::Gear,
        AutoShapeKind::ChamferRect,
        AutoShapeKind::LShape,
        AutoShapeKind::Cross,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AutoShapeKind::RoundedRect => "Rounded Rectangle",
            AutoShapeKind::Star => "Star",
            AutoShapeKind::Polygon => "Smart Polygon",
            AutoShapeKind::Arrow => "Arrow",
            AutoShapeKind::Callout => "Talk Bubble",
            AutoShapeKind::Pie => "Pie",
            AutoShapeKind::Donut => "Doughnut",
            AutoShapeKind::Spiral => "Spiral",
            AutoShapeKind::Gear => "Cog / Gear",
            AutoShapeKind::ChamferRect => "Chamfer Rectangle",
            AutoShapeKind::LShape => "L-Shape",
            AutoShapeKind::Cross => "Cross",
        }
    }
}

/// Parametric source attached to a live Smart Shape (`CT` / CS6 Auto Shapes) so
/// amber diamond control handles and Properties sliders regenerate geometry non-destructively.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
pub struct SmartShapeParams {
    pub kind: AutoShapeKind,
    pub center: Vec2,
    pub half_size: Vec2,
    pub param1: f32,
    pub param2: f32,
}

impl SmartShapeParams {
    pub fn default_for(kind: AutoShapeKind, center: Vec2) -> Self {
        match kind {
            AutoShapeKind::RoundedRect => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 45.0),
                param1: 16.0,
                param2: 0.0,
            },
            AutoShapeKind::ChamferRect => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 45.0),
                param1: 18.0,
                param2: 0.0,
            },
            AutoShapeKind::Star => Self {
                kind,
                center,
                half_size: Vec2::splat(64.0),
                param1: 0.45,
                param2: 5.0,
            },
            AutoShapeKind::Polygon => Self {
                kind,
                center,
                half_size: Vec2::splat(60.0),
                param1: 1.0,
                param2: 6.0,
            },
            AutoShapeKind::Gear => Self {
                kind,
                center,
                half_size: Vec2::splat(62.0),
                param1: 0.78,
                param2: 12.0,
            },
            AutoShapeKind::Arrow => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 40.0),
                param1: 0.42,
                param2: 0.45,
            },
            AutoShapeKind::Callout => Self {
                kind,
                center,
                half_size: Vec2::new(70.0, 35.0),
                param1: -35.0,
                param2: 65.0,
            },
            AutoShapeKind::Pie => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 270.0,
                param2: -30.0,
            },
            AutoShapeKind::Donut => Self {
                kind,
                center,
                half_size: Vec2::splat(56.0),
                param1: 0.48,
                param2: 0.0,
            },
            AutoShapeKind::Spiral => Self {
                kind,
                center,
                half_size: Vec2::splat(60.0),
                param1: 2.5,
                param2: 0.0,
            },
            AutoShapeKind::LShape | AutoShapeKind::Cross => Self {
                kind,
                center,
                half_size: Vec2::splat(58.0),
                param1: 0.36,
                param2: 0.0,
            },
        }
    }

    pub fn handle_pos(&self) -> Vec2 {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect => {
                let r = self.param1.clamp(4.0, hs.x.min(hs.y));
                Vec2::new(c.x - hs.x + r, c.y - hs.y + 10.0)
            }
            AutoShapeKind::ChamferRect => {
                let ch = self.param1.clamp(4.0, hs.x.min(hs.y));
                Vec2::new(c.x - hs.x + ch, c.y - hs.y)
            }
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Gear => {
                let sides = (self.param2.round() as u32).max(3);
                let ang = std::f32::consts::PI / sides as f32;
                let r = hs.x * self.param1.clamp(0.1, 1.0);
                c + Vec2::new(ang.cos(), ang.sin()) * r
            }
            AutoShapeKind::Arrow => {
                let head_x = c.x + hs.x - (hs.x * 2.0 * self.param1.clamp(0.15, 0.75));
                let shaft_y = c.y - hs.y * self.param2.clamp(0.15, 0.85);
                Vec2::new(head_x, shaft_y)
            }
            AutoShapeKind::Callout => c + Vec2::new(self.param1, self.param2),
            AutoShapeKind::Pie => {
                let ang = (self.param2 + self.param1).to_radians();
                c + Vec2::new(ang.cos() * hs.x * 0.78, ang.sin() * hs.y * 0.78)
            }
            AutoShapeKind::Donut => c + Vec2::new(hs.x * self.param1.clamp(0.1, 0.88), 0.0),
            AutoShapeKind::Spiral => {
                let turns = self.param1.clamp(1.0, 8.0);
                let ang = turns * std::f32::consts::TAU;
                c + Vec2::new(ang.cos(), ang.sin()) * hs.x * 0.75
            }
            AutoShapeKind::Cross => {
                let t = hs.x * self.param1.clamp(0.12, 0.78);
                Vec2::new(c.x + t, c.y - t)
            }
            AutoShapeKind::LShape => {
                let arm = (hs.x * 2.0) * self.param1.clamp(0.15, 0.80);
                Vec2::new(c.x - hs.x + arm, c.y + hs.y - arm)
            }
        }
    }

    pub fn update_from_drag(&mut self, doc_pos: Vec2) -> String {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect => {
                let max_r = hs.x.min(hs.y).max(1.0);
                self.param1 = (doc_pos.x - (c.x - hs.x)).clamp(0.0, max_r);
                format!("Corner Radius: {:.0} px", self.param1)
            }
            AutoShapeKind::ChamferRect => {
                let max_ch = hs.x.min(hs.y).max(1.0);
                self.param1 = (doc_pos.x - (c.x - hs.x)).clamp(0.0, max_ch);
                format!("Chamfer: {:.0} px", self.param1)
            }
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Gear => {
                let dist = (doc_pos - c).length();
                self.param1 = (dist / hs.x.max(1.0)).clamp(0.10, 1.0);
                format!("Inner Ratio: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Arrow => {
                let right = c.x + hs.x;
                let head_len = (right - doc_pos.x).clamp(hs.x * 0.3, hs.x * 1.5);
                self.param1 = (head_len / (hs.x * 2.0).max(1.0)).clamp(0.15, 0.75);
                self.param2 = ((c.y - doc_pos.y).abs() / hs.y.max(1.0)).clamp(0.15, 0.85);
                format!(
                    "Arrow Head: {:.0}% · Shaft: {:.0}%",
                    self.param1 * 100.0,
                    self.param2 * 100.0
                )
            }
            AutoShapeKind::Callout => {
                let rel = doc_pos - c;
                self.param1 = rel.x.clamp(-hs.x * 2.5, hs.x * 2.5);
                self.param2 = rel.y.clamp(-hs.y * 2.5, hs.y * 3.0);
                format!("Tail Tip: ({:.0}, {:.0})", self.param1, self.param2)
            }
            AutoShapeKind::Pie => {
                let d = doc_pos - c;
                let end_deg = d.y.atan2(d.x).to_degrees();
                let mut sweep = (end_deg - self.param2).rem_euclid(360.0);
                if sweep < 10.0 {
                    sweep = 360.0;
                }
                self.param1 = sweep;
                format!("Pie Sweep: {:.0}°", self.param1)
            }
            AutoShapeKind::Donut => {
                let dist = (doc_pos - c).length();
                self.param1 = (dist / hs.x.max(1.0)).clamp(0.12, 0.88);
                format!("Doughnut Inner: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::Spiral => {
                let dist = ((doc_pos - c).length() / hs.x.max(1.0)).clamp(0.2, 2.0);
                self.param1 = (dist * 3.0).clamp(1.0, 8.0);
                format!("Spiral Turns: {:.1}", self.param1)
            }
            AutoShapeKind::Cross => {
                let r = (doc_pos.x - c.x).abs().max((doc_pos.y - c.y).abs());
                self.param1 = (r / hs.x.max(1.0)).clamp(0.12, 0.78);
                format!("Cross Arm Width: {:.0}%", self.param1 * 100.0)
            }
            AutoShapeKind::LShape => {
                let arm_px = (doc_pos.x - (c.x - hs.x)).clamp(8.0, hs.x * 1.6);
                self.param1 = (arm_px / (hs.x * 2.0).max(1.0)).clamp(0.15, 0.80);
                format!("L-Shape Thickness: {:.0}%", self.param1 * 100.0)
            }
        }
    }

    pub fn build_shape(&self) -> Shape {
        let c = self.center;
        let hs = self.half_size;
        match self.kind {
            AutoShapeKind::RoundedRect => Shape::Rect {
                min: c - hs,
                max: c + hs,
                corner_radius: self.param1,
                filled: true,
            },
            AutoShapeKind::ChamferRect => {
                let ch = self.param1.clamp(0.0, hs.x.min(hs.y));
                let lo = c - hs;
                let hi = c + hs;
                let pts = vec![
                    Vec2::new(lo.x + ch, lo.y),
                    Vec2::new(hi.x - ch, lo.y),
                    Vec2::new(hi.x, lo.y + ch),
                    Vec2::new(hi.x, hi.y - ch),
                    Vec2::new(hi.x - ch, hi.y),
                    Vec2::new(lo.x + ch, hi.y),
                    Vec2::new(lo.x, hi.y - ch),
                    Vec2::new(lo.x, lo.y + ch),
                ];
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Star | AutoShapeKind::Polygon | AutoShapeKind::Gear => Shape::Polygon {
                center: c,
                radius: hs.x,
                sides: (self.param2.round() as u32).max(3),
                star_inner: self.param1.clamp(0.1, 1.0),
                angle_rad: 0.0,
            },
            AutoShapeKind::Arrow => {
                let head_x = c.x + hs.x - hs.x * 2.0 * self.param1.clamp(0.15, 0.75);
                let shaft_y = hs.y * self.param2.clamp(0.15, 0.85);
                Shape::Path {
                    points: vec![
                        Vec2::new(c.x - hs.x, c.y - shaft_y),
                        Vec2::new(head_x, c.y - shaft_y),
                        Vec2::new(head_x, c.y - hs.y),
                        Vec2::new(c.x + hs.x, c.y),
                        Vec2::new(head_x, c.y + hs.y),
                        Vec2::new(head_x, c.y + shaft_y),
                        Vec2::new(c.x - hs.x, c.y + shaft_y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Callout => {
                let lo = c - hs;
                let hi = c + hs;
                let tip = c + Vec2::new(self.param1, self.param2);
                let anchor_x = tip.x.clamp(lo.x + 18.0, hi.x - 18.0);
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(hi.x, lo.y),
                        hi,
                        Vec2::new(anchor_x + 12.0, hi.y),
                        tip,
                        Vec2::new(anchor_x - 12.0, hi.y),
                        Vec2::new(lo.x, hi.y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Pie => {
                let steps = 28usize;
                let start = self.param2.to_radians();
                let sweep = self.param1.clamp(5.0, 359.5).to_radians();
                let mut pts = Vec::with_capacity(steps + 2);
                pts.push(c);
                for i in 0..=steps {
                    let a = start + sweep * (i as f32 / steps as f32);
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Donut => {
                let steps = 28usize;
                let inner_r = hs * self.param1.clamp(0.12, 0.88);
                let mut pts = Vec::with_capacity((steps + 1) * 2);
                for i in 0..=steps {
                    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    pts.push(c + Vec2::new(a.cos() * hs.x, a.sin() * hs.y));
                }
                for i in (0..=steps).rev() {
                    let a = (i as f32 / steps as f32) * std::f32::consts::TAU;
                    pts.push(c + Vec2::new(a.cos() * inner_r.x, a.sin() * inner_r.y));
                }
                Shape::Path {
                    points: pts,
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::Spiral => {
                let turns = self.param1.clamp(1.0, 8.0);
                let steps = ((turns * 16.0).round() as usize).clamp(16, 128);
                let mut pts = Vec::with_capacity(steps);
                for i in 0..steps {
                    let frac = i as f32 / (steps - 1).max(1) as f32;
                    let ang = frac * turns * std::f32::consts::TAU;
                    let r = 4.0 + frac * (hs.x - 4.0);
                    pts.push(c + Vec2::new(ang.cos() * r, ang.sin() * r));
                }
                Shape::Path {
                    points: pts,
                    closed: false,
                    handles: vec![],
                }
            }
            AutoShapeKind::Cross => {
                let t = hs.x * self.param1.clamp(0.12, 0.78);
                Shape::Path {
                    points: vec![
                        c + Vec2::new(-t, -hs.y),
                        c + Vec2::new(t, -hs.y),
                        c + Vec2::new(t, -t),
                        c + Vec2::new(hs.x, -t),
                        c + Vec2::new(hs.x, t),
                        c + Vec2::new(t, t),
                        c + Vec2::new(t, hs.y),
                        c + Vec2::new(-t, hs.y),
                        c + Vec2::new(-t, t),
                        c + Vec2::new(-hs.x, t),
                        c + Vec2::new(-hs.x, -t),
                        c + Vec2::new(-t, -t),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
            AutoShapeKind::LShape => {
                let lo = c - hs;
                let hi = c + hs;
                let arm = (hs.x * 2.0) * self.param1.clamp(0.15, 0.80);
                Shape::Path {
                    points: vec![
                        lo,
                        Vec2::new(lo.x + arm, lo.y),
                        Vec2::new(lo.x + arm, hi.y - arm),
                        Vec2::new(hi.x, hi.y - arm),
                        hi,
                        Vec2::new(lo.x, hi.y),
                    ],
                    closed: true,
                    handles: vec![],
                }
            }
        }
    }
}

/// Copy-on-write pixel buffer backed by `Arc<Vec<u8>>`.
///
/// Cloning (such as during `Document::snapshot` for undo/redo) is an O(1)
/// atomic reference-count increment; mutation via `DerefMut` calls
/// `Arc::make_mut` so untouched bitmaps share storage across snapshots.
#[derive(Clone, Debug, Eq, Default)]
pub struct CowPixels(std::sync::Arc<Vec<u8>>);

impl PartialEq for CowPixels {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0) || *self.0 == *other.0
    }
}

impl PartialEq<Vec<u8>> for CowPixels {
    fn eq(&self, other: &Vec<u8>) -> bool {
        *self.0 == *other
    }
}

impl From<Vec<u8>> for CowPixels {
    fn from(v: Vec<u8>) -> Self {
        Self(std::sync::Arc::new(v))
    }
}

impl std::ops::Deref for CowPixels {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for CowPixels {
    fn deref_mut(&mut self) -> &mut Self::Target {
        std::sync::Arc::make_mut(&mut self.0)
    }
}

impl Serialize for CowPixels {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let bytes = self.0.as_slice();
        if bytes.len() >= 1024 && bytes.len().is_multiple_of(4) {
            // Compact RGBA run-length encoding ("fc:rle1:<hex>"): compresses mostly-transparent
            // 1920x1080 Paint Layers from ~25 MB JSON arrays down to a few KB.
            let mut out = String::from("fc:rle1:");
            let mut i = 0usize;
            while i < bytes.len() {
                let px = [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]];
                let mut run = 1u32;
                while i + (run as usize) * 4 < bytes.len() && run < 65_535 {
                    let j = i + (run as usize) * 4;
                    if [bytes[j], bytes[j + 1], bytes[j + 2], bytes[j + 3]] == px {
                        run += 1;
                    } else {
                        break;
                    }
                }
                use std::fmt::Write;
                let _ = write!(
                    out,
                    "{:04x}{:02x}{:02x}{:02x}{:02x}",
                    run, px[0], px[1], px[2], px[3]
                );
                i += (run as usize) * 4;
            }
            return serializer.serialize_str(&out);
        }
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for CowPixels {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Encoded(String),
            Raw(Vec<u8>),
        }
        match Repr::deserialize(deserializer)? {
            Repr::Raw(v) => Ok(Self(std::sync::Arc::new(v))),
            Repr::Encoded(s) => {
                let payload = s.strip_prefix("fc:rle1:").ok_or_else(|| {
                    serde::de::Error::custom("unsupported CowPixels encoding prefix")
                })?;
                if !payload.len().is_multiple_of(12) {
                    return Err(serde::de::Error::custom("malformed CowPixels RLE length"));
                }
                let mut out = Vec::new();
                let (chunks, _) = payload.as_bytes().as_chunks::<12>();
                for chunk in chunks {
                    let hex_str = std::str::from_utf8(chunk)
                        .map_err(|e| serde::de::Error::custom(format!("utf8: {e}")))?;
                    let run = u16::from_str_radix(&hex_str[0..4], 16)
                        .map_err(|e| serde::de::Error::custom(format!("run: {e}")))?;
                    let r = u8::from_str_radix(&hex_str[4..6], 16)
                        .map_err(|e| serde::de::Error::custom(format!("r: {e}")))?;
                    let g = u8::from_str_radix(&hex_str[6..8], 16)
                        .map_err(|e| serde::de::Error::custom(format!("g: {e}")))?;
                    let b = u8::from_str_radix(&hex_str[8..10], 16)
                        .map_err(|e| serde::de::Error::custom(format!("b: {e}")))?;
                    let a = u8::from_str_radix(&hex_str[10..12], 16)
                        .map_err(|e| serde::de::Error::custom(format!("a: {e}")))?;
                    for _ in 0..run {
                        out.extend_from_slice(&[r, g, b, a]);
                    }
                }
                Ok(Self(std::sync::Arc::new(out)))
            }
        }
    }
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub enum Shape {
    Rect {
        min: Vec2,
        max: Vec2,
        corner_radius: f32,
        filled: bool,
    },
    Ellipse {
        center: Vec2,
        radius: Vec2,
        filled: bool,
    },
    Line {
        a: Vec2,
        b: Vec2,
    },
    Polygon {
        center: Vec2,
        radius: f32,
        sides: u32,
        star_inner: f32,
        angle_rad: f32,
    },
    Path {
        points: Vec<Vec2>,
        closed: bool,
        /// Relative cubic Bézier handles. Empty values in older project files mean sharp anchors.
        #[serde(default)]
        handles: Vec<PathHandles>,
    },
    Text {
        at: Vec2,
        text: String,
        size: f32,
        bold: bool,
        italic: bool,
        font_family: String,
    },
    Gradient {
        min: Vec2,
        max: Vec2,
        from: Color32,
        to: Color32,
        radial: bool,
    },
    Bitmap {
        at: Vec2,
        pixels: CowPixels,
        size: Vec2,
        /// Source raster dimensions. Missing values in older project files fall back to `size`.
        #[serde(default)]
        pixel_size: Vec2,
    },
    Slice {
        min: Vec2,
        max: Vec2,
        url: String,
        alt: String,
        target: String,
        format: String,
        is_hotspot: bool,
        #[serde(default)]
        hotspot_shape: HotspotShape,
        #[serde(default)]
        behaviors: Vec<WebBehavior>,
    },
    SymbolInstance {
        symbol_id: usize,
        at: Vec2,
        scale: Vec2,
    },
    Group {
        children: Vec<Obj>,
    },
}

/// Geometry shape used by a web hotspot overlay.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum HotspotShape {
    #[default]
    Rectangle,
    Circle,
    Polygon,
}

impl HotspotShape {
    pub const ALL: [Self; 3] = [Self::Rectangle, Self::Circle, Self::Polygon];

    pub fn label(self) -> &'static str {
        match self {
            Self::Rectangle => "Rectangle",
            Self::Circle => "Circle",
            Self::Polygon => "Polygon",
        }
    }
}

/// Interactive JS/HTML behavior attached to a Web Slice or Hotspot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WebBehavior {
    pub event: String,
    pub action: String,
    pub info: String,
}

/// Blend modes supported by Fireworks CS6 layers and objects.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BlendMode {
    Normal,
    Multiply,
    Screen,
    Overlay,
    Darken,
    Lighten,
    Difference,
}

impl BlendMode {
    pub const ALL: [BlendMode; 7] = [
        BlendMode::Normal,
        BlendMode::Multiply,
        BlendMode::Screen,
        BlendMode::Overlay,
        BlendMode::Darken,
        BlendMode::Lighten,
        BlendMode::Difference,
    ];

    pub fn label(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Multiply => "Multiply",
            BlendMode::Screen => "Screen",
            BlendMode::Overlay => "Overlay",
            BlendMode::Darken => "Darken",
            BlendMode::Lighten => "Lighten",
            BlendMode::Difference => "Difference",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct TextStyle {
    #[serde(default)]
    pub align: TextAlign,
    #[serde(default)]
    pub underline: bool,
}

impl TextStyle {
    pub fn is_default(&self) -> bool {
        self.align == TextAlign::Left && !self.underline
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum GradientKind {
    #[default]
    Linear,
    Radial,
    Reflected,
    Diamond,
}

impl GradientKind {
    pub fn label(self) -> &'static str {
        match self {
            GradientKind::Linear => "Linear",
            GradientKind::Radial => "Radial",
            GradientKind::Reflected => "Reflected",
            GradientKind::Diamond => "Diamond",
        }
    }

    pub fn all() -> [GradientKind; 4] {
        [
            GradientKind::Linear,
            GradientKind::Radial,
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

/// Per-object gradient fill with type, multi-stop ramp (up to 6 stops), and normalized axis.
/// `fill` in `Obj` remains the representative/fallback color used by thumbnails and CSS export.
#[derive(Clone, Copy, PartialEq, Debug, Serialize, Deserialize)]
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
    #[serde(default)]
    pub stops: [GradientStop; 6],
    #[serde(default)]
    pub stop_count: u8,
}

fn default_gradient_start_pos() -> Vec2 {
    Vec2::new(0.5, 0.0)
}

fn default_gradient_end_pos() -> Vec2 {
    Vec2::new(0.5, 1.0)
}

impl GradientFill {
    pub fn new(start: Color32, end: Color32) -> Self {
        let mut stops = [GradientStop::default(); 6];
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
        }
    }

    pub fn with_stops(kind: GradientKind, list: &[(f32, Color32)]) -> Self {
        let first = list.first().map(|s| s.1).unwrap_or(Color32::BLACK);
        let last = list.last().map(|s| s.1).unwrap_or(Color32::WHITE);
        let mut g = Self::new(first, last);
        g.kind = kind;
        let count = list.len().clamp(2, 6);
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

    pub fn active_stop_count(self) -> usize {
        if self.stop_count >= 2 {
            (self.stop_count as usize).min(6)
        } else {
            2
        }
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
        let n = (self.stop_count as usize).min(6);
        self.stops[..n].sort_by(|a, b| a.offset.total_cmp(&b.offset));
        self.start = self.stops[0].color;
        self.end = self.stops[n - 1].color;
    }

    pub fn add_stop(&mut self, offset: f32, color: Color32) -> Option<usize> {
        self.normalize_stops();
        let n = self.active_stop_count();
        if n >= 6 {
            return None;
        }
        self.stops[n] = GradientStop {
            offset: offset.clamp(0.0, 1.0),
            color,
        };
        self.stop_count = (n + 1) as u8;
        self.normalize_stops();
        self.stops[..=n]
            .iter()
            .position(|s| (s.offset - offset.clamp(0.0, 1.0)).abs() < 1e-4 && s.color == color)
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

    pub fn reverse(&mut self) {
        self.normalize_stops();
        let n = self.active_stop_count();
        for s in &mut self.stops[..n] {
            s.offset = (1.0 - s.offset).clamp(0.0, 1.0);
        }
        self.stops[..n].reverse();
        self.normalize_stops();
    }

    pub fn angle_deg(self) -> f32 {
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
        ]
    }

    /// Return the clamped interpolation parameter for a normalized point inside the object's
    /// bounds according to `self.kind`.
    pub fn t_at(self, normalized_pos: Vec2) -> f32 {
        let axis = self.end_pos - self.start_pos;
        let length_sq = axis.length_sq();
        if !length_sq.is_finite() || length_sq <= 1.0e-12 {
            return 0.5;
        }
        let raw = match self.kind {
            GradientKind::Linear => (normalized_pos - self.start_pos).dot(axis) / length_sq,
            GradientKind::Radial => {
                let len = length_sq.sqrt();
                (normalized_pos - self.start_pos).length() / len
            }
            GradientKind::Reflected => {
                let t = ((normalized_pos - self.start_pos).dot(axis) / length_sq).clamp(0.0, 1.0);
                (t * 2.0 - 1.0).abs()
            }
            GradientKind::Diamond => {
                let len = length_sq.sqrt();
                let d = normalized_pos - self.start_pos;
                (d.x.abs() + d.y.abs()) / len
            }
        };
        if raw.is_finite() {
            raw.clamp(0.0, 1.0)
        } else {
            0.5
        }
    }

    /// Sample the gradient color at normalized coordinates `normalized_pos` across all stops.
    pub fn sample(self, normalized_pos: Vec2) -> Color32 {
        self.sample_t(self.t_at(normalized_pos))
    }

    /// Sample the gradient color at parameter `t` in `0.0..=1.0`.
    pub fn sample_t(self, t: f32) -> Color32 {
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
}

#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct Obj {
    pub kind: Shape,
    pub fill: Option<Color32>,
    /// Optional gradient fill rendered instead of the flat `fill`.
    pub gradient: Option<GradientFill>,
    pub stroke: Option<Color32>,
    pub width: f32,
    pub opacity: f32,
    pub blend_mode: BlendMode,
    pub name: String,
    pub visible: bool,
    pub locked: bool,
    pub effects: Vec<LiveEffect>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub smart_shape: Option<SmartShapeParams>,
    #[serde(default, skip_serializing_if = "TextStyle::is_default")]
    pub text_style: TextStyle,
    #[serde(skip)]
    pub(crate) path_triangulation_cache: crate::geometry::PathTriangulationCache,
}

impl Obj {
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
            stroke,
            width: 1.0,
            opacity: 1.0,
            blend_mode: BlendMode::Normal,
            name,
            visible: true,
            locked: false,
            effects: Vec::new(),
            smart_shape: None,
            text_style: TextStyle::default(),
            path_triangulation_cache: crate::geometry::PathTriangulationCache::default(),
        }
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

    /// The axis-aligned bounding box, always normalised so `lo <= hi` on both axes.
    pub fn bounds(&self) -> Option<(Vec2, Vec2)> {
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
                points, handles, ..
            } => {
                if points.is_empty() {
                    return None;
                }
                let mut lo = points[0];
                let mut hi = points[0];
                for (index, p) in points.iter().enumerate() {
                    lo = lo.min(*p);
                    hi = hi.max(*p);
                    if let Some(handle) = handles.get(index) {
                        for control in [*p + handle.incoming, *p + handle.outgoing] {
                            lo = lo.min(control);
                            hi = hi.max(control);
                        }
                    }
                }
                Some((lo, hi))
            }
            Shape::Text { at, text, size, .. } => {
                // Multi-line text occupies one line height per line, and its width comes from
                // the longest line — counting the newline itself made selection boxes too wide
                // and made multi-line bodies look like they overflowed their cards.
                let lines = text.split('\n').count().max(1) as f32;
                Some((
                    Vec2::new(at.x, at.y - size * 1.2 * lines),
                    Vec2::new(at.x + text_width(text, *size), at.y),
                ))
            }
            Shape::Gradient { min, max, .. } => Some(((*min).min(*max), (*min).max(*max))),
            Shape::Bitmap { at, size, .. } => Some((*at, *at + *size)),
            Shape::Slice { min, max, .. } => Some(((*min).min(*max), (*min).max(*max))),
            Shape::SymbolInstance { at, scale, .. } => {
                let s = Vec2::new(64.0 * scale.x.abs(), 64.0 * scale.y.abs());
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
        let lo = new_lo.min(new_hi);
        let hi = new_lo.max(new_hi);
        let new_size = (hi - lo).max(Vec2::splat(1.0));
        let prev_bounds = self.bounds();
        match &mut self.kind {
            Shape::Rect { min, max, .. }
            | Shape::Gradient { min, max, .. }
            | Shape::Slice { min, max, .. } => {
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
                    let old_size = (old_hi - old_lo).max(Vec2::splat(1.0));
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
            }
            Shape::Text { at, size, .. } => {
                *at = Vec2::new(lo.x, hi.y);
                *size = (new_size.y / 1.2).clamp(6.0, 240.0);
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
            Shape::SymbolInstance { at, scale, .. } => {
                *at = lo;
                *scale = new_size / 64.0;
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
    }
}

/// Approximate rendered width of a string at `size` points.
pub fn text_width(text: &str, size: f32) -> f32 {
    let widest = text
        .split('\n')
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(1)
        .max(1);
    (0.55 * size * widest as f32).max(size * 0.5)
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
        }
    }

    pub fn web_layer() -> Self {
        let mut l = Self::new("Web Layer");
        l.is_web_layer = true;
        l
    }
}

/// An animation / rollover state in Fireworks CS6 (formerly Frames).
/// Easing curve applied to motion-tween keyframe interpolation (Flash/Animate parity).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum EasingKind {
    Linear,
    EaseIn,
    EaseOut,
    #[default]
    EaseInOut,
    ElasticOut,
    BounceOut,
}

impl EasingKind {
    pub const ALL: [EasingKind; 6] = [
        EasingKind::Linear,
        EasingKind::EaseIn,
        EasingKind::EaseOut,
        EasingKind::EaseInOut,
        EasingKind::ElasticOut,
        EasingKind::BounceOut,
    ];

    pub fn label(self) -> &'static str {
        match self {
            EasingKind::Linear => "Linear",
            EasingKind::EaseIn => "Ease In",
            EasingKind::EaseOut => "Ease Out",
            EasingKind::EaseInOut => "Ease In-Out",
            EasingKind::ElasticOut => "Elastic Out",
            EasingKind::BounceOut => "Bounce Out",
        }
    }

    pub fn sample(self, t: f32) -> f32 {
        let t = t.clamp(0.0, 1.0);
        match self {
            EasingKind::Linear => t,
            EasingKind::EaseIn => t * t * t,
            EasingKind::EaseOut => 1.0 - (1.0 - t).powi(3),
            EasingKind::EaseInOut => {
                if t < 0.5 {
                    4.0 * t * t * t
                } else {
                    1.0 - (-2.0 * t + 2.0).powi(3) * 0.5
                }
            }
            EasingKind::ElasticOut => {
                if t == 0.0 || t == 1.0 {
                    t
                } else {
                    let c4 = std::f32::consts::TAU / 3.0;
                    2.0_f32.powf(-10.0 * t) * ((t * 10.0 - 0.75) * c4).sin() + 1.0
                }
            }
            EasingKind::BounceOut => {
                let (n1, d1) = (7.5625_f32, 2.75_f32);
                if t < 1.0 / d1 {
                    n1 * t * t
                } else if t < 2.0 / d1 {
                    let u = t - 1.5 / d1;
                    n1 * u * u + 0.75
                } else if t < 2.5 / d1 {
                    let u = t - 2.25 / d1;
                    n1 * u * u + 0.9375
                } else {
                    let u = t - 2.625 / d1;
                    n1 * u * u + 0.984375
                }
            }
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum AnimationLoopMode {
    #[default]
    Loop,
    Once,
    PingPong,
}

impl AnimationLoopMode {
    pub const ALL: [AnimationLoopMode; 3] = [
        AnimationLoopMode::Loop,
        AnimationLoopMode::Once,
        AnimationLoopMode::PingPong,
    ];

    pub fn label(self) -> &'static str {
        match self {
            AnimationLoopMode::Loop => "Loop Forever",
            AnimationLoopMode::Once => "Play Once",
            AnimationLoopMode::PingPong => "Ping-Pong",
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

/// Built-in CS6 Style Library categories.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum StyleLibrary {
    #[default]
    CurrentDocument,
    DarkChrome,
    ChromeMetal,
    GlassGel,
    PlasticWeb,
    ShadowGlow,
}

impl StyleLibrary {
    pub const ALL: [StyleLibrary; 6] = [
        StyleLibrary::CurrentDocument,
        StyleLibrary::DarkChrome,
        StyleLibrary::ChromeMetal,
        StyleLibrary::GlassGel,
        StyleLibrary::PlasticWeb,
        StyleLibrary::ShadowGlow,
    ];

    pub fn label(self) -> &'static str {
        match self {
            StyleLibrary::CurrentDocument => "Current Document",
            StyleLibrary::DarkChrome => "Dark Chrome Styles",
            StyleLibrary::ChromeMetal => "Chrome & Metal Styles",
            StyleLibrary::GlassGel => "Glass & Gel Styles",
            StyleLibrary::PlasticWeb => "Plastic & Web UI Styles",
            StyleLibrary::ShadowGlow => "Shadow & Glow Styles",
        }
    }
}

/// Reusable graphic Style preset (fill, optional gradient end, stroke, width, live effects).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct StylePreset {
    pub name: String,
    pub fill: Option<Color32>,
    pub gradient_end: Option<Color32>,
    pub stroke: Option<Color32>,
    pub stroke_width: f32,
    pub effects: Vec<LiveEffect>,
}

impl StylePreset {
    fn preset(
        name: &str,
        top: Color32,
        bot: Option<Color32>,
        stroke: Option<Color32>,
        stroke_width: f32,
        effects: Vec<LiveEffect>,
    ) -> Self {
        Self {
            name: name.to_string(),
            fill: Some(top),
            gradient_end: bot,
            stroke,
            stroke_width,
            effects,
        }
    }

    pub fn library_styles(lib: StyleLibrary) -> Vec<Self> {
        let shadow = |d, b, a| LiveEffect::DropShadow {
            distance: d,
            angle_deg: 90.0,
            blur: b,
            color: Color32::from_black_alpha(a),
            enabled: true,
        };
        let bevel = |w, hi, sh| LiveEffect::Bevel {
            width: w,
            highlight: Color32::from_white_alpha(hi),
            shadow: Color32::from_black_alpha(sh),
            enabled: true,
        };
        let glow = |r, c: Color32, inner| LiveEffect::Glow {
            radius: r,
            color: c,
            inner,
            enabled: true,
        };
        match lib {
            StyleLibrary::CurrentDocument => Self::default_styles(),
            StyleLibrary::DarkChrome => vec![
                Self::preset(
                    "Obsidian Gloss",
                    Color32::from_rgb(56, 58, 64),
                    Some(Color32::from_rgb(14, 15, 18)),
                    Some(Color32::from_rgb(20, 20, 24)),
                    1.5,
                    vec![
                        bevel(1.5, 130, 180),
                        glow(3.0, Color32::from_white_alpha(45), true),
                        shadow(3.0, 5.0, 120),
                    ],
                ),
                Self::preset(
                    "Graphite Satin",
                    Color32::from_rgb(82, 86, 94),
                    Some(Color32::from_rgb(30, 32, 36)),
                    Some(Color32::from_rgb(24, 24, 28)),
                    1.0,
                    vec![bevel(1.0, 90, 130), shadow(3.0, 4.0, 120)],
                ),
                Self::preset(
                    "Silver-Top Chrome",
                    Color32::from_rgb(185, 190, 198),
                    Some(Color32::from_rgb(18, 20, 24)),
                    Some(Color32::from_rgb(40, 42, 46)),
                    1.5,
                    vec![
                        bevel(2.0, 190, 170),
                        glow(3.0, Color32::from_white_alpha(80), true),
                        shadow(4.0, 6.0, 135),
                    ],
                ),
                Self::preset(
                    "Matte Carbon",
                    Color32::from_rgb(40, 42, 46),
                    Some(Color32::from_rgb(20, 22, 25)),
                    Some(Color32::from_rgb(10, 10, 12)),
                    1.5,
                    vec![
                        glow(2.5, Color32::from_white_alpha(30), true),
                        shadow(4.0, 6.0, 160),
                    ],
                ),
                Self::preset(
                    "Smoked Steel",
                    Color32::from_rgb(68, 72, 78),
                    Some(Color32::from_rgb(12, 13, 16)),
                    Some(Color32::from_rgb(95, 100, 108)),
                    1.0,
                    vec![bevel(1.0, 120, 160), shadow(3.0, 5.0, 130)],
                ),
                Self::preset(
                    "Banded Dark Chrome",
                    Color32::from_rgb(130, 135, 144),
                    Some(Color32::from_rgb(12, 14, 18)),
                    Some(Color32::from_rgb(22, 24, 28)),
                    1.5,
                    vec![
                        bevel(2.0, 200, 180),
                        glow(2.5, Color32::from_white_alpha(65), true),
                        shadow(4.0, 6.0, 150),
                    ],
                ),
                Self::preset(
                    "Brushed Pewter",
                    Color32::from_rgb(198, 202, 210),
                    Some(Color32::from_rgb(64, 66, 72)),
                    Some(Color32::from_rgb(36, 38, 42)),
                    1.0,
                    vec![shadow(3.0, 5.0, 130)],
                ),
                Self::preset(
                    "Midnight Bevel",
                    Color32::from_rgb(32, 34, 40),
                    Some(Color32::from_rgb(10, 11, 14)),
                    Some(Color32::from_rgb(76, 80, 88)),
                    1.5,
                    vec![bevel(2.5, 150, 200)],
                ),
                Self::preset(
                    "Specular Slate",
                    Color32::from_rgb(210, 214, 220),
                    Some(Color32::from_rgb(26, 28, 32)),
                    Some(Color32::from_rgb(18, 20, 24)),
                    1.0,
                    vec![shadow(4.0, 6.0, 140)],
                ),
                Self::preset(
                    "Jet Black Piano",
                    Color32::from_rgb(28, 28, 32),
                    Some(Color32::from_rgb(6, 6, 8)),
                    Some(Color32::from_rgb(68, 70, 76)),
                    1.5,
                    vec![bevel(1.5, 170, 210)],
                ),
                Self::preset(
                    "Anodized Charcoal",
                    Color32::from_rgb(60, 62, 68),
                    Some(Color32::from_rgb(18, 19, 22)),
                    Some(Color32::from_rgb(12, 12, 14)),
                    2.0,
                    vec![glow(3.0, Color32::from_white_alpha(60), true)],
                ),
                Self::preset(
                    "Gunmetal Ridge",
                    Color32::from_rgb(98, 102, 110),
                    Some(Color32::from_rgb(24, 26, 30)),
                    Some(Color32::from_rgb(150, 156, 166)),
                    1.0,
                    vec![bevel(2.0, 160, 180)],
                ),
                Self::preset(
                    "Deep Chrome Well",
                    Color32::from_rgb(16, 18, 22),
                    Some(Color32::from_rgb(54, 58, 64)),
                    Some(Color32::from_rgb(10, 10, 12)),
                    1.5,
                    vec![glow(4.0, Color32::from_black_alpha(180), true)],
                ),
                Self::preset(
                    "Stealth Frame",
                    Color32::from_rgb(72, 75, 82),
                    Some(Color32::from_rgb(16, 17, 20)),
                    Some(Color32::from_rgb(180, 186, 196)),
                    1.5,
                    vec![shadow(4.0, 5.0, 150)],
                ),
                Self::preset(
                    "Inverted Chrome",
                    Color32::from_rgb(22, 24, 28),
                    Some(Color32::from_rgb(172, 178, 188)),
                    Some(Color32::from_rgb(28, 30, 34)),
                    1.0,
                    vec![bevel(1.5, 150, 170)],
                ),
                Self::preset(
                    "Titanium Plate",
                    Color32::from_rgb(140, 145, 154),
                    Some(Color32::from_rgb(38, 40, 46)),
                    Some(Color32::from_rgb(20, 22, 26)),
                    1.5,
                    vec![shadow(4.0, 6.0, 130)],
                ),
                Self::preset(
                    "Carbon Diagonal",
                    Color32::from_rgb(48, 50, 56),
                    Some(Color32::from_rgb(18, 20, 24)),
                    Some(Color32::from_rgb(84, 88, 96)),
                    1.5,
                    vec![bevel(1.5, 140, 180)],
                ),
                Self::preset(
                    "Dark Alloy Tab",
                    Color32::from_rgb(44, 46, 52),
                    Some(Color32::from_rgb(12, 13, 16)),
                    Some(Color32::from_rgb(96, 100, 110)),
                    1.0,
                    vec![shadow(3.0, 4.0, 150)],
                ),
                Self::preset(
                    "Onyx Bevel",
                    Color32::from_rgb(20, 22, 26),
                    Some(Color32::from_rgb(8, 8, 10)),
                    Some(Color32::from_rgb(56, 58, 64)),
                    2.0,
                    vec![bevel(2.0, 120, 200)],
                ),
                Self::preset(
                    "Chrome Horizon",
                    Color32::from_rgb(165, 170, 178),
                    Some(Color32::from_rgb(14, 15, 18)),
                    Some(Color32::from_rgb(32, 34, 38)),
                    1.5,
                    vec![bevel(2.0, 180, 180)],
                ),
            ],
            StyleLibrary::ChromeMetal => vec![
                Self::preset(
                    "Brushed Silver",
                    Color32::from_rgb(230, 234, 240),
                    Some(Color32::from_rgb(142, 148, 158)),
                    Some(Color32::from_rgb(95, 100, 110)),
                    1.5,
                    vec![bevel(2.0, 210, 130)],
                ),
                Self::preset(
                    "Polished Aluminum",
                    Color32::from_rgb(245, 247, 250),
                    Some(Color32::from_rgb(170, 176, 186)),
                    Some(Color32::from_rgb(110, 116, 126)),
                    1.0,
                    vec![shadow(4.0, 6.0, 90)],
                ),
                Self::preset(
                    "Warm Gold",
                    Color32::from_rgb(246, 208, 102),
                    Some(Color32::from_rgb(176, 124, 28)),
                    Some(Color32::from_rgb(120, 82, 14)),
                    1.5,
                    vec![bevel(2.0, 200, 140)],
                ),
                Self::preset(
                    "Burnished Copper",
                    Color32::from_rgb(226, 140, 88),
                    Some(Color32::from_rgb(138, 68, 34)),
                    Some(Color32::from_rgb(92, 42, 18)),
                    1.5,
                    vec![bevel(2.0, 180, 150)],
                ),
                Self::preset(
                    "Steel Blue",
                    Color32::from_rgb(146, 172, 198),
                    Some(Color32::from_rgb(66, 90, 118)),
                    Some(Color32::from_rgb(42, 60, 82)),
                    1.5,
                    vec![shadow(3.0, 5.0, 110)],
                ),
                Self::preset(
                    "Titanium Gray",
                    Color32::from_rgb(178, 182, 188),
                    Some(Color32::from_rgb(94, 98, 106)),
                    Some(Color32::from_rgb(60, 64, 70)),
                    1.5,
                    vec![bevel(1.5, 170, 140)],
                ),
            ],
            StyleLibrary::GlassGel => vec![
                Self::preset(
                    "FireCraft Amber Gel",
                    Color32::from_rgb(252, 194, 88),
                    Some(Color32::from_rgb(218, 126, 24)),
                    Some(Color32::from_rgb(166, 92, 14)),
                    1.5,
                    vec![bevel(2.5, 220, 120), shadow(4.0, 6.0, 110)],
                ),
                Self::preset(
                    "Aqua Cyan Gel",
                    Color32::from_rgb(110, 224, 252),
                    Some(Color32::from_rgb(24, 148, 212)),
                    Some(Color32::from_rgb(16, 108, 162)),
                    1.5,
                    vec![bevel(2.5, 220, 110)],
                ),
                Self::preset(
                    "Emerald Glass",
                    Color32::from_rgb(98, 226, 150),
                    Some(Color32::from_rgb(26, 146, 82)),
                    Some(Color32::from_rgb(16, 102, 56)),
                    1.5,
                    vec![bevel(2.5, 210, 120)],
                ),
                Self::preset(
                    "Ruby Crystal",
                    Color32::from_rgb(248, 108, 120),
                    Some(Color32::from_rgb(178, 28, 46)),
                    Some(Color32::from_rgb(122, 16, 28)),
                    1.5,
                    vec![bevel(2.5, 210, 130)],
                ),
                Self::preset(
                    "Sapphire Pill",
                    Color32::from_rgb(104, 158, 248),
                    Some(Color32::from_rgb(36, 82, 188)),
                    Some(Color32::from_rgb(24, 56, 138)),
                    1.5,
                    vec![bevel(2.5, 210, 130)],
                ),
                Self::preset(
                    "Frosted Smoke",
                    Color32::from_rgba_unmultiplied(235, 240, 248, 210),
                    Some(Color32::from_rgba_unmultiplied(185, 196, 212, 200)),
                    Some(Color32::WHITE),
                    1.5,
                    vec![shadow(4.0, 8.0, 80)],
                ),
            ],
            StyleLibrary::PlasticWeb => vec![
                Self::preset(
                    "CS6 Primary Blue",
                    Color32::from_rgb(78, 168, 240),
                    Some(Color32::from_rgb(38, 118, 196)),
                    Some(Color32::from_rgb(26, 86, 148)),
                    1.5,
                    vec![bevel(1.5, 180, 110)],
                ),
                Self::preset(
                    "Action Orange",
                    Color32::from_rgb(244, 152, 54),
                    Some(Color32::from_rgb(206, 98, 18)),
                    Some(Color32::from_rgb(154, 70, 12)),
                    1.5,
                    vec![shadow(3.0, 5.0, 100)],
                ),
                Self::preset(
                    "Success Mint",
                    Color32::from_rgb(76, 198, 124),
                    Some(Color32::from_rgb(42, 148, 86)),
                    Some(Color32::from_rgb(28, 110, 62)),
                    1.0,
                    vec![shadow(3.0, 4.0, 90)],
                ),
                Self::preset(
                    "Danger Coral",
                    Color32::from_rgb(238, 86, 86),
                    Some(Color32::from_rgb(186, 44, 48)),
                    Some(Color32::from_rgb(138, 28, 32)),
                    1.0,
                    vec![shadow(3.0, 4.0, 100)],
                ),
                Self::preset(
                    "Clean Pill Light",
                    Color32::from_rgb(252, 252, 254),
                    Some(Color32::from_rgb(226, 230, 236)),
                    Some(Color32::from_rgb(180, 186, 196)),
                    1.0,
                    vec![shadow(2.0, 4.0, 60)],
                ),
                Self::preset(
                    "Dark UI Button",
                    Color32::from_rgb(72, 76, 84),
                    Some(Color32::from_rgb(46, 48, 54)),
                    Some(Color32::from_rgb(26, 28, 32)),
                    1.0,
                    vec![bevel(1.0, 120, 150)],
                ),
            ],
            StyleLibrary::ShadowGlow => vec![
                Self::preset(
                    "Soft Card Shadow",
                    Color32::WHITE,
                    None,
                    Some(Color32::from_rgb(210, 215, 222)),
                    1.0,
                    vec![shadow(6.0, 8.0, 90)],
                ),
                Self::preset(
                    "Deep Elevation",
                    Color32::from_rgb(248, 250, 252),
                    None,
                    Some(Color32::from_rgb(200, 206, 214)),
                    1.0,
                    vec![shadow(10.0, 14.0, 130)],
                ),
                Self::preset(
                    "Neon Cyan Glow",
                    Color32::from_rgb(28, 32, 44),
                    None,
                    Some(Color32::from_rgb(0, 220, 255)),
                    2.0,
                    vec![glow(
                        8.0,
                        Color32::from_rgba_unmultiplied(0, 220, 255, 180),
                        false,
                    )],
                ),
                Self::preset(
                    "Amber Halo",
                    Color32::from_rgb(38, 30, 24),
                    None,
                    Some(Color32::from_rgb(245, 166, 35)),
                    2.0,
                    vec![glow(
                        8.0,
                        Color32::from_rgba_unmultiplied(245, 166, 35, 180),
                        false,
                    )],
                ),
                Self::preset(
                    "Magenta Pulse",
                    Color32::from_rgb(36, 24, 42),
                    None,
                    Some(Color32::from_rgb(236, 72, 153)),
                    2.0,
                    vec![glow(
                        8.0,
                        Color32::from_rgba_unmultiplied(236, 72, 153, 180),
                        false,
                    )],
                ),
                Self::preset(
                    "Inset Recessed",
                    Color32::from_rgb(44, 48, 56),
                    None,
                    Some(Color32::from_rgb(22, 24, 28)),
                    1.5,
                    vec![glow(5.0, Color32::from_black_alpha(170), true)],
                ),
            ],
        }
    }

    pub fn default_styles() -> Vec<Self> {
        vec![
            Self {
                name: "FireCraft Amber Button".to_string(),
                fill: Some(Color32::from_rgb(232, 163, 61)),
                gradient_end: Some(Color32::from_rgb(196, 118, 26)),
                stroke: Some(Color32::from_rgb(140, 85, 15)),
                stroke_width: 2.0,
                effects: vec![LiveEffect::DropShadow {
                    distance: 4.0,
                    angle_deg: 45.0,
                    blur: 4.0,
                    color: Color32::from_black_alpha(140),
                    enabled: true,
                }],
            },
            Self {
                name: "CS6 Web Gloss Blue".to_string(),
                fill: Some(Color32::from_rgb(66, 158, 224)),
                gradient_end: Some(Color32::from_rgb(32, 104, 168)),
                stroke: Some(Color32::from_rgb(25, 80, 120)),
                stroke_width: 1.5,
                effects: vec![LiveEffect::Bevel {
                    width: 2.0,
                    highlight: Color32::from_white_alpha(180),
                    shadow: Color32::from_black_alpha(140),
                    enabled: true,
                }],
            },
            Self {
                name: "Neon Outer Glow".to_string(),
                fill: Some(Color32::from_rgb(35, 35, 48)),
                gradient_end: None,
                stroke: Some(Color32::from_rgb(0, 220, 255)),
                stroke_width: 2.0,
                effects: vec![LiveEffect::Glow {
                    radius: 6.0,
                    color: Color32::from_rgba_unmultiplied(0, 220, 255, 160),
                    inner: false,
                    enabled: true,
                }],
            },
            Self {
                name: "Soft Card Shadow".to_string(),
                fill: Some(Color32::WHITE),
                gradient_end: Some(Color32::from_rgb(238, 242, 248)),
                stroke: Some(Color32::from_rgb(210, 215, 222)),
                stroke_width: 1.0,
                effects: vec![LiveEffect::DropShadow {
                    distance: 6.0,
                    angle_deg: 90.0,
                    blur: 8.0,
                    color: Color32::from_black_alpha(90),
                    enabled: true,
                }],
            },
        ]
    }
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

/// Optimize panel settings (CS6 Optimize panel: format, palette, quality, matte, dither).
#[derive(Clone, PartialEq, Debug, Serialize, Deserialize)]
pub struct OptimizeSettings {
    pub format: String, // "PNG32", "PNG24", "PNG8", "JPEG", "GIF", "WebP", "SVG", "BMP", "TIFF"
    pub palette: String, // "Adaptive", "WebAdaptive", "Web 216", "Exact", "Grayscale"
    pub quality: u8,    // 1..=100
    pub dither: u8,     // 0..=100
    pub transparency: bool,
    pub matte: Color32,
}

impl Default for OptimizeSettings {
    fn default() -> Self {
        Self {
            format: constants::EXPORT_DEFAULT_FORMAT.to_string(),
            palette: "Adaptive".to_string(),
            quality: 90,
            dither: 0,
            transparency: true,
            matte: Color32::WHITE,
        }
    }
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
}

impl Document {
    pub fn snapshot(&self, label: &str) -> Snapshot {
        Snapshot {
            label: label.to_string(),
            page: self.current_page,
            layers: self.page().layers.clone(),
            width: self.page().width,
            height: self.page().height,
        }
    }

    pub fn restore(&mut self, snap: &Snapshot) {
        if self.pages.is_empty() {
            return;
        }
        let idx = snap.page.min(self.pages.len() - 1);
        self.pages[idx].layers = snap.layers.clone();
        self.pages[idx].width = snap.width;
        self.pages[idx].height = snap.height;
        self.pages[idx].sync_state();
        self.width = snap.width;
        self.height = snap.height;
        self.current_page = idx;
        self.dirty = true;
    }
}

#[cfg(test)]
#[path = "doc_tests.rs"]
mod tests;
