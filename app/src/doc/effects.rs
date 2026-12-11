use eframe::egui::Color32;
use serde::{Deserialize, Serialize};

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

