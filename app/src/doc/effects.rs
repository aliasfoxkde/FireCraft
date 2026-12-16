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
    /// The default Drop Shadow the menu, the palette and the registry add.
    ///
    /// Every preset lives here once: the three call sites used to carry
    /// their own copies and had drifted apart (the palette's drop shadow
    /// was 6 px / blur 8 where the menu's was 5 px / blur 5).
    pub fn preset_drop_shadow() -> Self {
        LiveEffect::DropShadow {
            distance: 5.0,
            angle_deg: 45.0,
            blur: 5.0,
            color: Color32::from_black_alpha(150),
            enabled: true,
        }
    }

    /// The default Inner Shadow.
    pub fn preset_inner_shadow() -> Self {
        LiveEffect::InnerShadow {
            distance: 3.0,
            blur: 4.0,
            color: Color32::from_black_alpha(140),
            enabled: true,
        }
    }

    /// The default Outer Glow; the registry's gold is the canonical one.
    pub fn preset_outer_glow() -> Self {
        LiveEffect::Glow {
            radius: 6.0,
            color: Color32::from_rgba_unmultiplied(232, 163, 61, 180),
            inner: false,
            enabled: true,
        }
    }

    /// The default Inner Glow; the menu's warm yellow is the canonical one.
    pub fn preset_inner_glow() -> Self {
        LiveEffect::Glow {
            radius: 6.0,
            color: Color32::from_rgba_unmultiplied(255, 230, 120, 180),
            inner: true,
            enabled: true,
        }
    }

    /// The default Inner Bevel.
    pub fn preset_inner_bevel() -> Self {
        LiveEffect::Bevel {
            width: 2.0,
            highlight: Color32::from_white_alpha(190),
            shadow: Color32::from_black_alpha(160),
            enabled: true,
        }
    }

    /// The default Gaussian Blur.
    pub fn preset_gaussian_blur() -> Self {
        LiveEffect::GaussianBlur {
            radius: 4.0,
            enabled: true,
        }
    }

    /// The default Brightness / Contrast adjustment.
    pub fn preset_brightness_contrast() -> Self {
        LiveEffect::ColorAdjust {
            brightness: 10.0,
            contrast: 15.0,
            saturation: 0.0,
            enabled: true,
        }
    }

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
