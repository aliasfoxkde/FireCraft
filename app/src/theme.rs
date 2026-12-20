//! Theme: FireCraft ships in a crisp Fireworks CS6 Charcoal Dark theme, can follow the OS,
//! and can be switched to the measured Fireworks CS6 Classic Light theme (`#D6D6D6` / `#EDEDED` / `#999999`)
//! from the top header bar or the Window menu.
//!
//! Shared widgets, menus, and windows use a crisp 2 px radius with tight editor spacing;
//! individually drawn canvas geometry remains square.

use eframe::egui::{self, Color32, CornerRadius, Visuals};

use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum ThemeMode {
    Dark,
    Light,
    System,
    /// User-tweaked palette picked from the custom theme editor.
    Custom,
}

impl ThemeMode {
    pub fn label(self) -> &'static str {
        match self {
            ThemeMode::Dark => "Dark (CS6 Charcoal)",
            ThemeMode::Light => "Light (CS6 Classic)",
            ThemeMode::System => "System Theme",
            ThemeMode::Custom => "Custom",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct Palette {
    pub bg: Color32,
    pub panel: Color32,
    pub panel_alt: Color32,
    pub well: Color32,
    pub stroke: Color32,
    pub text: Color32,
    pub text_dim: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub canvas_pad: Color32,
    pub paper: Color32,
    pub selection: Color32,
    pub slice_overlay: Color32,
    pub hotspot_overlay: Color32,
    pub guide: Color32,
    pub banner: Color32,
    pub banner_text: Color32,
    pub welcome: Color32,
}

impl Palette {
    pub fn is_dark(&self) -> bool {
        let _ = (self.accent_text, self.paper);
        let c = self.bg;
        let luma = 0.2126 * c.r() as f32 + 0.7152 * c.g() as f32 + 0.0722 * c.b() as f32;
        luma < 128.0
    }
}

/// Refined dark studio graphite palette (`#2E2E32` panel fill, `#252528` recessed headers,
/// `#1E1E20` canvas surround, `#1B1B1E` wells, `#E6E6EA` WCAG AAA text, `#58B0FF` selection).
pub const DARK: Palette = Palette {
    bg: Color32::from_rgb(0x1e, 0x1e, 0x20),
    panel: Color32::from_rgb(0x2e, 0x2e, 0x32),
    panel_alt: Color32::from_rgb(0x25, 0x25, 0x28),
    well: Color32::from_rgb(0x1b, 0x1b, 0x1e),
    stroke: Color32::from_rgb(0x46, 0x46, 0x4c),
    text: Color32::from_rgb(0xe6, 0xe6, 0xea),
    text_dim: Color32::from_rgb(0x9e, 0x9e, 0xa8),
    accent: Color32::from_rgb(0x2e, 0x72, 0xb4),
    accent_text: Color32::WHITE,
    canvas_pad: Color32::from_rgb(0x1e, 0x1e, 0x20),
    paper: Color32::WHITE,
    selection: Color32::from_rgb(0x58, 0xb0, 0xff),
    slice_overlay: Color32::from_rgba_premultiplied(0, 70, 36, 85),
    hotspot_overlay: Color32::from_rgba_premultiplied(0, 60, 85, 85),
    guide: Color32::from_rgb(0, 235, 255),
    banner: Color32::from_rgb(0x4a, 0x1e, 0x0a),
    banner_text: Color32::from_rgb(0xfb, 0x92, 0x3c),
    welcome: Color32::from_rgb(0x25, 0x25, 0x28),
};

/// Refined Fireworks CS6 Classic Light studio chrome (`#DFDFE3` panels, `#EAEAEF` elevated
/// controls, `#F7F7FA` crisp input wells, `#A8A8AE` canvas surround, `#1D74D8` selection).
pub const LIGHT: Palette = Palette {
    bg: Color32::from_rgb(0xa8, 0xa8, 0xae),
    panel: Color32::from_rgb(0xdf, 0xdf, 0xe3),
    panel_alt: Color32::from_rgb(0xd1, 0xd1, 0xd8),
    well: Color32::from_rgb(0xf6, 0xf6, 0xf9),
    stroke: Color32::from_rgb(0xa8, 0xa8, 0xb2),
    text: Color32::from_rgb(0x18, 0x18, 0x1c),
    text_dim: Color32::from_rgb(0x52, 0x52, 0x5c),
    // #2468A8 keeps white accent labels above WCAG AA 4.5:1 on light chrome.
    accent: Color32::from_rgb(0x24, 0x68, 0xa8),
    accent_text: Color32::WHITE,
    canvas_pad: Color32::from_rgb(0xa8, 0xa8, 0xae),
    paper: Color32::WHITE,
    selection: Color32::from_rgb(0x1d, 0x74, 0xd8),
    slice_overlay: Color32::from_rgba_premultiplied(0, 65, 32, 85),
    hotspot_overlay: Color32::from_rgba_premultiplied(0, 55, 78, 85),
    guide: Color32::from_rgb(0, 210, 230),
    banner: Color32::from_rgb(0x4a, 0x1e, 0x0a),
    banner_text: Color32::from_rgb(0xf9, 0x73, 0x16),
    welcome: Color32::from_rgb(0xf6, 0xf6, 0xf9),
};

/// Reads the operating system's light/dark preference on Windows.
/// Deliberately uncached: this runs only on theme resolution (startup,
/// picker, persisted load), and a cached answer would make System Theme
/// ignore an OS flip between resolutions.
pub fn system_is_light() -> bool {
    {
        #[cfg(target_os = "windows")]
        {
            use std::os::windows::process::CommandExt;
            const CREATE_NO_WINDOW: u32 = 0x0800_0000;
            let out = std::process::Command::new("reg")
                .args([
                    "query",
                    r"HKCU\Software\Microsoft\Windows\CurrentVersion\Themes\Personalize",
                    "/v",
                    "AppsUseLightTheme",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .output();
            if let Ok(out) = out {
                let text = String::from_utf8_lossy(&out.stdout);
                for token in text.split_whitespace() {
                    if token.eq_ignore_ascii_case("0x0") {
                        return false;
                    }
                    if token.eq_ignore_ascii_case("0x1") {
                        return true;
                    }
                }
            }
            false
        }
        #[cfg(not(target_os = "windows"))]
        {
            false
        }
    }
}

pub fn resolve(mode: ThemeMode, custom: &Palette) -> Palette {
    match mode {
        ThemeMode::Dark => DARK,
        ThemeMode::Light => LIGHT,
        ThemeMode::System => {
            if system_is_light() {
                LIGHT
            } else {
                DARK
            }
        }
        ThemeMode::Custom => *custom,
    }
}

/// Apply crisp, modern-CS6 desktop chrome to `ctx`.
pub fn apply_cs6_style(ctx: &egui::Context, p: &Palette, dark: bool) {
    ctx.set_theme(if dark {
        egui::Theme::Dark
    } else {
        egui::Theme::Light
    });
    let mut v = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };
    let control_bg = if dark {
        Color32::from_rgb(0x36, 0x36, 0x3c)
    } else {
        Color32::from_rgb(0xec, 0xec, 0xf0)
    };
    let control_hover = if dark {
        Color32::from_rgb(0x41, 0x41, 0x48)
    } else {
        Color32::from_rgb(0xf6, 0xf6, 0xfa)
    };
    let radius = CornerRadius::same(2);

    v.override_text_color = Some(p.text);
    v.panel_fill = p.panel;
    v.window_fill = p.panel;
    v.extreme_bg_color = p.well;
    v.faint_bg_color = p.panel_alt;
    v.window_corner_radius = radius;
    v.menu_corner_radius = radius;

    v.widgets.noninteractive.bg_fill = p.panel_alt;
    v.widgets.noninteractive.weak_bg_fill = p.panel;
    v.widgets.noninteractive.bg_stroke = egui_stroke(p.stroke);
    v.widgets.noninteractive.fg_stroke = egui_stroke(p.text);
    v.widgets.noninteractive.corner_radius = CornerRadius::ZERO;

    v.widgets.inactive.bg_fill = control_bg;
    v.widgets.inactive.weak_bg_fill = control_bg;
    v.widgets.inactive.bg_stroke = egui_stroke(p.stroke);
    v.widgets.inactive.fg_stroke = egui_stroke(p.text);
    v.widgets.inactive.corner_radius = radius;

    v.widgets.hovered.bg_fill = control_hover;
    v.widgets.hovered.weak_bg_fill = control_hover;
    v.widgets.hovered.bg_stroke = egui_stroke(p.selection);
    v.widgets.hovered.fg_stroke = egui_stroke(p.text);
    v.widgets.hovered.corner_radius = radius;
    v.widgets.hovered.expansion = 0.0;

    v.widgets.active.bg_fill = p.accent;
    v.widgets.active.weak_bg_fill = p.accent;
    v.widgets.active.bg_stroke = egui_stroke(p.selection);
    v.widgets.active.fg_stroke = egui_stroke(p.accent_text);
    v.widgets.active.corner_radius = radius;
    v.widgets.active.expansion = 0.0;

    v.widgets.open.bg_fill = control_hover;
    v.widgets.open.weak_bg_fill = control_hover;
    v.widgets.open.bg_stroke = egui_stroke(p.selection);
    v.widgets.open.fg_stroke = egui_stroke(p.text);
    v.widgets.open.corner_radius = radius;
    v.widgets.open.expansion = 0.0;

    v.selection.bg_fill = p.accent;
    v.selection.stroke = egui_stroke(p.accent_text);
    v.hyperlink_color = p.selection;
    v.window_stroke = egui_stroke(p.stroke);
    v.window_shadow = egui::epaint::Shadow {
        offset: [0, 8],
        blur: 24,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 125 } else { 60 }),
    };
    v.popup_shadow = egui::epaint::Shadow {
        offset: [2, 4],
        blur: 12,
        spread: 0,
        color: Color32::from_black_alpha(if dark { 105 } else { 52 }),
    };

    ctx.all_styles_mut(|style| {
        style.visuals = v.clone();
        style
            .text_styles
            .insert(egui::TextStyle::Body, egui::FontId::proportional(12.5));
        style
            .text_styles
            .insert(egui::TextStyle::Button, egui::FontId::proportional(12.0));
        style
            .text_styles
            .insert(egui::TextStyle::Small, egui::FontId::proportional(11.0));
        style
            .text_styles
            .insert(egui::TextStyle::Heading, egui::FontId::proportional(15.5));
        style
            .text_styles
            .insert(egui::TextStyle::Monospace, egui::FontId::monospace(11.5));
        style.spacing.menu_margin = egui::Margin::same(3);
        style.spacing.button_padding = egui::Vec2::new(7.0, 3.0);
        style.spacing.item_spacing = egui::Vec2::new(5.0, 4.0);
        style.spacing.window_margin = egui::Margin::same(8);
        style.spacing.indent = 14.0;
        style.spacing.interact_size.y = 21.0;
        style.spacing.combo_width = 120.0;
        style.spacing.slider_width = 120.0;
    });
}

fn egui_stroke(c: Color32) -> eframe::egui::Stroke {
    eframe::egui::Stroke::new(1.0, c)
}

/// WCAG 2.1 relative luminance of an sRGB colour.
#[allow(dead_code)] // exercised by the contrast tests and the accessibility audit
pub fn relative_luminance(c: Color32) -> f32 {
    fn channel(v: u8) -> f32 {
        let s = v as f32 / 255.0;
        if s <= 0.040_45 {
            s / 12.92
        } else {
            ((s + 0.055) / 1.055).powf(2.4)
        }
    }
    0.2126 * channel(c.r()) + 0.7152 * channel(c.g()) + 0.0722 * channel(c.b())
}

/// WCAG 2.1 contrast ratio between two opaque colours, from 1.0 to 21.0.
#[allow(dead_code)] // exercised by the contrast tests and the accessibility audit
pub fn contrast_ratio(a: Color32, b: Color32) -> f32 {
    let (la, lb) = (relative_luminance(a), relative_luminance(b));
    let (hi, lo) = if la > lb { (la, lb) } else { (lb, la) };
    (hi + 0.05) / (lo + 0.05)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contrast_ratio_endpoints_are_correct() {
        assert!((contrast_ratio(Color32::WHITE, Color32::BLACK) - 21.0).abs() < 0.01);
        assert!((contrast_ratio(Color32::WHITE, Color32::WHITE) - 1.0).abs() < 0.001);
        // Order must not matter.
        assert_eq!(
            contrast_ratio(Color32::WHITE, DARK.panel).to_bits(),
            contrast_ratio(DARK.panel, Color32::WHITE).to_bits()
        );
    }

    #[test]
    fn body_text_meets_wcag_aaa_on_panel_and_window_surfaces() {
        for (name, p) in [("dark", DARK), ("light", LIGHT)] {
            for (surface, color) in [
                ("panel", p.panel),
                ("panel_alt", p.panel_alt),
                ("well", p.well),
                ("bg", p.bg),
            ] {
                let ratio = contrast_ratio(p.text, color);
                assert!(
                    ratio >= 7.0,
                    "{name}: text on {surface} is {ratio:.2}:1, below WCAG AAA 7:1"
                );
            }
            let dim = contrast_ratio(p.text_dim, p.panel);
            assert!(
                dim >= 3.0,
                "{name}: dim text on panel is {dim:.2}:1, below 3:1"
            );
            let accent = contrast_ratio(p.accent_text, p.accent);
            assert!(
                accent >= 4.5,
                "{name}: accent label contrast is {accent:.2}:1"
            );
        }
    }

    #[test]
    fn small_text_style_meets_the_eleven_pixel_readability_floor() {
        let ctx = egui::Context::default();
        apply_cs6_style(&ctx, &DARK, true);

        let size = ctx.style_of(egui::Theme::Dark).text_styles[&egui::TextStyle::Small].size;
        assert!(
            size >= 11.0,
            "small text style is {size}px, below the 11px readability floor"
        );
    }
}
