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
    Levels {
        black: f32,
        white: f32,
        gamma: f32,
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
            LiveEffect::Levels { .. } => "Levels",
        }
    }

    pub fn is_enabled(&self) -> bool {
        match self {
            LiveEffect::DropShadow { enabled, .. }
            | LiveEffect::InnerShadow { enabled, .. }
            | LiveEffect::Glow { enabled, .. }
            | LiveEffect::Bevel { enabled, .. }
            | LiveEffect::GaussianBlur { enabled, .. }
            | LiveEffect::ColorAdjust { enabled, .. }
            | LiveEffect::Levels { enabled, .. } => *enabled,
        }
    }

    pub fn set_enabled(&mut self, val: bool) {
        match self {
            LiveEffect::DropShadow { enabled, .. }
            | LiveEffect::InnerShadow { enabled, .. }
            | LiveEffect::Glow { enabled, .. }
            | LiveEffect::Bevel { enabled, .. }
            | LiveEffect::GaussianBlur { enabled, .. }
            | LiveEffect::ColorAdjust { enabled, .. }
            | LiveEffect::Levels { enabled, .. } => *enabled = val,
        }
    }

    /// Maps one 8-bit channel through black/white points and midtone gamma.
    /// Shared by the canvas preview and the raster export so they always agree.
    pub fn apply_levels_channel(value: u8, black: f32, white: f32, gamma: f32) -> u8 {
        let black = black.clamp(0.0, 254.0);
        let white = white.clamp(black + 1.0, 255.0);
        let mut t = ((value as f32 - black) / (white - black)).clamp(0.0, 1.0);
        if gamma > 0.0 {
            t = t.powf(1.0 / gamma);
        }
        (t * 255.0).round().clamp(0.0, 255.0) as u8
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
            LiveEffect::Levels {
                black,
                white,
                gamma,
                ..
            } => format!("{black:.0}-{white:.0} · gamma {gamma:.2}"),
            LiveEffect::ColorAdjust {
                brightness,
                contrast,
                saturation,
                ..
            } => format!("B {brightness:+.0} · C {contrast:+.0} · S {saturation:+.0}"),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn levels_identity_leaves_channels_unchanged() {
        for value in [0u8, 1, 64, 128, 200, 254, 255] {
            assert_eq!(
                LiveEffect::apply_levels_channel(value, 0.0, 255.0, 1.0),
                value
            );
        }
    }

    #[test]
    fn levels_clips_below_black_and_above_white() {
        assert_eq!(LiveEffect::apply_levels_channel(10, 50.0, 200.0, 1.0), 0);
        assert_eq!(LiveEffect::apply_levels_channel(220, 50.0, 200.0, 1.0), 255);
        assert_eq!(LiveEffect::apply_levels_channel(50, 50.0, 200.0, 1.0), 0);
        assert_eq!(
            LiveEffect::apply_levels_channel(200, 50.0, 200.0, 1.0),
            255
        );
    }

    #[test]
    fn levels_gamma_brightens_or_darkens_midtones() {
        let neutral = LiveEffect::apply_levels_channel(128, 0.0, 255.0, 1.0);
        let brighter = LiveEffect::apply_levels_channel(128, 0.0, 255.0, 2.0);
        let darker = LiveEffect::apply_levels_channel(128, 0.0, 255.0, 0.5);
        assert_eq!(neutral, 128);
        assert!(brighter > neutral, "{brighter}");
        assert!(darker < neutral, "{darker}");
    }
}
