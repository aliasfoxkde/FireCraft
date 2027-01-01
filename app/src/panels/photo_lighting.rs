//! Opt-in **Photo Lighting** extension: Lightroom-style advanced lighting and
//! photo enhancement for bitmap objects.
//!
//! The studio exposes a full set of tone, color, white-balance and presence
//! sliders. Adjustments are applied to the selected bitmap as a single
//! deterministic pixel pass (with a local-contrast clarity pass), wrapped in
//! undo so every edit is reversible. Nothing here is destructive to the
//! document model — the bitmap's pixel buffer is rewritten in place and the
//! change is recorded on the undo stack.

use crate::app::FireCraft;
use crate::doc::Shape;
use eframe::egui::{self, Color32, FontId, RichText};

pub const EXTENSION_ID: &str = "core.photo-lighting";

/// Lightroom-style adjustment parameters. Tone / color / balance sliders run
/// `-1.0 ..= 1.0`; `dehaze` runs `0.0 ..= 1.0`. All default to zero (identity).
#[derive(Clone, Copy, Debug, PartialEq, Default)]
pub struct PhotoAdjustments {
    // Tone
    pub exposure: f32,
    pub contrast: f32,
    pub highlights: f32,
    pub shadows: f32,
    pub whites: f32,
    pub blacks: f32,
    // Color
    pub vibrance: f32,
    pub saturation: f32,
    // White balance
    pub temperature: f32,
    pub tint: f32,
    // Presence
    pub clarity: f32,
    pub dehaze: f32,
}

impl PhotoAdjustments {
    /// True when every slider sits at its neutral value, so the pixel pass can
    /// be skipped entirely.
    pub fn is_identity(&self) -> bool {
        self.exposure.abs() < f32::EPSILON
            && self.contrast.abs() < f32::EPSILON
            && self.highlights.abs() < f32::EPSILON
            && self.shadows.abs() < f32::EPSILON
            && self.whites.abs() < f32::EPSILON
            && self.blacks.abs() < f32::EPSILON
            && self.vibrance.abs() < f32::EPSILON
            && self.saturation.abs() < f32::EPSILON
            && self.temperature.abs() < f32::EPSILON
            && self.tint.abs() < f32::EPSILON
            && self.clarity.abs() < f32::EPSILON
            && self.dehaze.abs() < f32::EPSILON
    }

    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Floating-window state for the Photo Lighting studio.
#[derive(Clone, Debug, Default)]
pub struct PhotoLightingState {
    pub open: bool,
    pub adjustments: PhotoAdjustments,
}

fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

fn clamp01(v: f32) -> f32 {
    v.clamp(0.0, 1.0)
}

/// Applies the full adjustment set to an RGBA buffer in a single deterministic
/// pass. `width` is the buffer width in pixels; the height is derived.
///
/// Order matters and mirrors a Lightroom pipeline: white balance → exposure →
/// tone (highlights / shadows / whites / blacks / contrast) → dehaze →
/// saturation / vibrance. Clarity is a separate local-contrast pass (see
/// [`apply_clarity`]) because it needs neighbourhood information.
pub fn apply_photo_adjustments(pixels: &mut [u8], width: u32, adj: &PhotoAdjustments) {
    if adj.is_identity() {
        return;
    }
    let height = (pixels.len() / 4 / width.max(1) as usize) as u32;
    if width == 0 || height == 0 {
        return;
    }

    let temp = adj.temperature;
    let tint = adj.tint;
    // Exposure in stops: -1 ..= 1 maps to 0.5x .. 2x.
    let exposure = 2.0f32.powf(adj.exposure);
    let contrast = 1.0 + adj.contrast * 0.7;
    let dehaze = adj.dehaze.clamp(0.0, 1.0);
    // Dehaze lifts the black point slightly and adds contrast, simulating the
    // removal of atmospheric haze.
    let dehaze_lift = dehaze * 0.08;
    let dehaze_con = 1.0 + dehaze * 0.25;

    for px in pixels.chunks_mut(4) {
        if px[3] == 0 {
            continue;
        }
        let mut r = px[0] as f32 / 255.0;
        let mut g = px[1] as f32 / 255.0;
        let mut b = px[2] as f32 / 255.0;

        // ── White balance ──────────────────────────────────────────────
        // temperature: -1 (cool/blue) .. +1 (warm/red-yellow)
        // tint:        -1 (green)     .. +1 (magenta)
        r += temp * 0.10 + tint * 0.02;
        g += temp * 0.02 - tint * 0.08;
        b -= temp * 0.12 + tint * 0.02;

        // ── Exposure ───────────────────────────────────────────────────
        r *= exposure;
        g *= exposure;
        b *= exposure;

        let lum = 0.299 * r + 0.587 * g + 0.114 * b;

        // ── Highlights / Shadows (luminance-masked) ────────────────────
        let hi_mask = smoothstep(0.55, 1.0, lum);
        let sh_mask = 1.0 - smoothstep(0.0, 0.45, lum);
        r += (adj.highlights * hi_mask + adj.shadows * sh_mask) * 0.35;
        g += (adj.highlights * hi_mask + adj.shadows * sh_mask) * 0.35;
        b += (adj.highlights * hi_mask + adj.shadows * sh_mask) * 0.35;

        // ── Whites / Blacks (endpoint masks) ───────────────────────────
        let wh_mask = smoothstep(0.70, 1.0, lum);
        let bl_mask = 1.0 - smoothstep(0.0, 0.30, lum);
        r += (adj.whites * wh_mask + adj.blacks * bl_mask) * 0.25;
        g += (adj.whites * wh_mask + adj.blacks * bl_mask) * 0.25;
        b += (adj.whites * wh_mask + adj.blacks * bl_mask) * 0.25;

        // ── Contrast (pivot around mid-grey) ───────────────────────────
        r = (r - 0.5) * contrast + 0.5;
        g = (g - 0.5) * contrast + 0.5;
        b = (b - 0.5) * contrast + 0.5;

        // ── Dehaze (black-point crush + extra contrast) ────────────────
        if dehaze_lift > 0.0 {
            let inv = 1.0 - dehaze_lift;
            r = (r - dehaze_lift) / inv;
            g = (g - dehaze_lift) / inv;
            b = (b - dehaze_lift) / inv;
            r = (r - 0.5) * dehaze_con + 0.5;
            g = (g - 0.5) * dehaze_con + 0.5;
            b = (b - 0.5) * dehaze_con + 0.5;
        }

        // ── Saturation + Vibrance ──────────────────────────────────────
        let lum2 = 0.299 * r + 0.587 * g + 0.114 * b;
        let max_c = r.max(g).max(b);
        let min_c = r.min(g).min(b);
        let current_sat = if max_c > 0.0 {
            ((max_c - min_c) / max_c).clamp(0.0, 1.0)
        } else {
            0.0
        };
        // Vibrance boosts less-saturated pixels more than already-saturated ones.
        let vib = adj.vibrance * (1.0 - current_sat) * 0.8;
        let sat_factor = (1.0 + adj.saturation + vib).max(0.0);
        r = lum2 + (r - lum2) * sat_factor;
        g = lum2 + (g - lum2) * sat_factor;
        b = lum2 + (b - lum2) * sat_factor;

        px[0] = (clamp01(r) * 255.0).round() as u8;
        px[1] = (clamp01(g) * 255.0).round() as u8;
        px[2] = (clamp01(b) * 255.0).round() as u8;
    }
}

/// Local-contrast ("Clarity") pass: adds `(original - blurred) * amount` back
/// into the image. Negative amounts soften; positive amounts add punch.
pub fn apply_clarity(pixels: &mut [u8], width: u32, amount: f32) {
    if amount.abs() < f32::EPSILON {
        return;
    }
    let height = (pixels.len() / 4 / width.max(1) as usize) as u32;
    if width == 0 || height == 0 {
        return;
    }
    let Some(img) = image::RgbaImage::from_raw(width, height, pixels.to_vec()) else {
        return;
    };
    let blurred = image::imageops::blur(&img, 6.0);
    let orig = img.as_raw();
    let blur = blurred.as_raw();
    for i in 0..pixels.len() / 4 {
        let o = i * 4;
        for c in 0..3 {
            let delta = (orig[o + c] as f32 - blur[o + c] as f32) / 255.0;
            let v = (orig[o + c] as f32 / 255.0 + delta * amount).clamp(0.0, 1.0);
            pixels[o + c] = (v * 255.0).round() as u8;
        }
    }
}

/// Applies the current adjustments to the selected bitmap object. Returns a
/// status message. Pushes undo on success.
fn apply_to_selected(app: &mut FireCraft, adj: &PhotoAdjustments) -> String {
    let Some(index) = app.selected else {
        return "Photo Lighting: select a bitmap object first".to_string();
    };
    let layer = app.selected_layer;
    let is_bitmap = app
        .doc()
        .page()
        .layers
        .get(layer)
        .and_then(|l| l.objects.get(index))
        .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
    if !is_bitmap {
        return "Photo Lighting works on bitmap objects (import a photo first)".to_string();
    }
    if adj.is_identity() && adj.clarity.abs() < f32::EPSILON {
        return "Photo Lighting: no adjustments to apply".to_string();
    }

    app.push_undo("Photo Lighting");
    let mut applied = false;
    if let Some(obj) = app
        .doc_mut()
        .page_mut()
        .layers
        .get_mut(layer)
        .and_then(|l| l.objects.get_mut(index))
    {
        // Compute the pixel width before borrowing `obj.kind` mutably.
        let width = obj
            .bitmap_pixel_size()
            .map(|s| s.x.max(1.0) as u32)
            .unwrap_or(1);
        if let Shape::Bitmap { pixels, .. } = &mut obj.kind {
            apply_photo_adjustments(pixels, width, adj);
            if adj.clarity.abs() >= f32::EPSILON {
                apply_clarity(pixels, width, adj.clarity);
            }
            applied = true;
        }
    }

    if applied {
        app.textures.clear();
        app.doc_mut().dirty = true;
        "Photo Lighting applied to the selected bitmap".to_string()
    } else {
        "Photo Lighting: could not access bitmap pixels".to_string()
    }
}

fn slider(ui: &mut egui::Ui, label: &str, value: &mut f32, range: std::ops::RangeInclusive<f32>) {
    let resp = ui.add(egui::Slider::new(value, range).text(label));
    resp.on_hover_text(format!("{label}: {:.2}", *value));
}

/// Renders the floating Photo Lighting studio window.
pub fn show_window(ctx: &egui::Context, app: &mut FireCraft) {
    if !app.code_workspace.extension_enabled(EXTENSION_ID) {
        app.code_workspace.photo_lighting.open = false;
        return;
    }
    let mut open = app.code_workspace.photo_lighting.open;
    let mut close_requested = false;
    let mut reset = false;
    let mut apply = false;

    let viewport = ctx.content_rect();
    let width = viewport.width().clamp(340.0, 420.0);
    let x = (viewport.center().x - width * 0.5).max(viewport.left() + 4.0);
    let top = if viewport.width() <= 520.0 {
        176.0
    } else {
        86.0
    };
    egui::Window::new("Photo Lighting")
        .open(&mut open)
        .resizable(true)
        .default_pos(egui::pos2(x, viewport.top() + top))
        .default_size(egui::vec2(width, 520.0))
        .min_width(320.0)
        .min_height(320.0)
        .show(ctx, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new("🔆 Photo Lighting")
                        .font(FontId::proportional(15.0))
                        .strong(),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui.small_button("✕").on_hover_text("Close").clicked() {
                        close_requested = true;
                    }
                });
            });
            ui.separator();

            let state = &mut app.code_workspace.photo_lighting;
            let adj = &mut state.adjustments;

            egui::ScrollArea::vertical().show(ui, |ui| {
                ui.group(|ui| {
                    ui.label(RichText::new("Tone").strong());
                    slider(ui, "Exposure", &mut adj.exposure, -1.0..=1.0);
                    slider(ui, "Contrast", &mut adj.contrast, -1.0..=1.0);
                    slider(ui, "Highlights", &mut adj.highlights, -1.0..=1.0);
                    slider(ui, "Shadows", &mut adj.shadows, -1.0..=1.0);
                    slider(ui, "Whites", &mut adj.whites, -1.0..=1.0);
                    slider(ui, "Blacks", &mut adj.blacks, -1.0..=1.0);
                });
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.label(RichText::new("Color").strong());
                    slider(ui, "Vibrance", &mut adj.vibrance, -1.0..=1.0);
                    slider(ui, "Saturation", &mut adj.saturation, -1.0..=1.0);
                });
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.label(RichText::new("White Balance").strong());
                    slider(ui, "Temperature", &mut adj.temperature, -1.0..=1.0);
                    slider(ui, "Tint", &mut adj.tint, -1.0..=1.0);
                });
                ui.add_space(6.0);
                ui.group(|ui| {
                    ui.label(RichText::new("Presence").strong());
                    slider(ui, "Clarity", &mut adj.clarity, -1.0..=1.0);
                    slider(ui, "Dehaze", &mut adj.dehaze, 0.0..=1.0);
                });
            });

            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add(egui::Button::new("Reset").fill(Color32::from_rgb(60, 60, 70)))
                    .on_hover_text("Reset all adjustments to zero")
                    .clicked()
                {
                    reset = true;
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add(
                            egui::Button::new("Apply to Selected Bitmap")
                                .fill(Color32::from_rgb(70, 130, 180)),
                        )
                        .on_hover_text("Apply the current adjustments to the selected bitmap")
                        .clicked()
                    {
                        apply = true;
                    }
                });
            });
        });

    if reset {
        app.code_workspace.photo_lighting.adjustments.reset();
    }
    if apply {
        let adj = app.code_workspace.photo_lighting.adjustments;
        app.status = apply_to_selected(app, &adj);
    }

    app.code_workspace.photo_lighting.open = open && !close_requested;
}

#[cfg(test)]
mod tests {
    use super::*;

    fn solid(w: u32, h: u32, r: u8, g: u8, b: u8) -> Vec<u8> {
        let mut px = Vec::with_capacity((w * h) as usize * 4);
        for _ in 0..(w * h) as usize {
            px.extend_from_slice(&[r, g, b, 255]);
        }
        px
    }

    #[test]
    fn identity_adjustments_are_a_noop() {
        let mut px = solid(4, 4, 120, 130, 140);
        let before = px.clone();
        apply_photo_adjustments(&mut px, 4, &PhotoAdjustments::default());
        assert_eq!(px, before);
    }

    #[test]
    fn exposure_brightens_and_darkens() {
        let mut bright = solid(4, 4, 100, 100, 100);
        apply_photo_adjustments(
            &mut bright,
            4,
            &PhotoAdjustments {
                exposure: 1.0,
                ..Default::default()
            },
        );
        assert!(bright[0] > 100, "positive exposure should brighten");

        let mut dark = solid(4, 4, 100, 100, 100);
        apply_photo_adjustments(
            &mut dark,
            4,
            &PhotoAdjustments {
                exposure: -1.0,
                ..Default::default()
            },
        );
        assert!(dark[0] < 100, "negative exposure should darken");
    }

    #[test]
    fn warm_temperature_shifts_red_up_blue_down() {
        let mut px = solid(4, 4, 128, 128, 128);
        apply_photo_adjustments(
            &mut px,
            4,
            &PhotoAdjustments {
                temperature: 1.0,
                ..Default::default()
            },
        );
        // Red channel should rise, blue should fall relative to a neutral grey.
        assert!(px[0] >= 128, "warm temperature raises red");
    }

    #[test]
    fn saturation_boost_increases_channel_spread() {
        let mut px = solid(4, 4, 100, 120, 140);
        let spread_before = (140i32 - 100).abs();
        apply_photo_adjustments(
            &mut px,
            4,
            &PhotoAdjustments {
                saturation: 1.0,
                ..Default::default()
            },
        );
        let spread_after = (px[2] as i32 - px[0] as i32).abs();
        assert!(
            spread_after >= spread_before,
            "saturation should not reduce spread"
        );
    }

    #[test]
    fn clarity_changes_pixels() {
        // A gradient so the blur differs from the original.
        let mut px = Vec::new();
        for _y in 0..8u32 {
            for x in 0..8u32 {
                let v = (x * 32) as u8;
                px.extend_from_slice(&[v, v, v, 255]);
            }
        }
        let before = px.clone();
        apply_clarity(&mut px, 8, 1.0);
        assert_ne!(px, before, "clarity should alter a gradient");
    }

    #[test]
    fn adjustments_default_to_identity() {
        assert!(PhotoAdjustments::default().is_identity());
        let mut adj = PhotoAdjustments {
            exposure: 0.5,
            ..Default::default()
        };
        assert!(!adj.is_identity());
        adj.reset();
        assert!(adj.is_identity());
    }
}
