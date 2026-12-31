use eframe::egui::{Color32, Vec2};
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
    SolidShadow {
        distance: f32,
        angle_deg: f32,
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
    /// Fireworks CS6-style Color Fill overlay: tints opaque pixels toward `color` by `opacity` (0..=1).
    ColorFill {
        color: Color32,
        opacity: f32,
        enabled: bool,
    },
    Levels {
        black: f32,
        white: f32,
        gamma: f32,
        enabled: bool,
    },
    Curves {
        points: Vec<(f32, f32)>,
        enabled: bool,
    },
    /// Deterministic monochrome grain: `amount` 0..=1 scales the ±delta.
    AddNoise {
        amount: f32,
        enabled: bool,
    },
    /// 3x3 median denoise ("Remove Noise").
    Median {
        enabled: bool,
    },
    /// Unsharp-style sharpening kernel, `amount` scales neighbor subtraction.
    Sharpen {
        amount: f32,
        enabled: bool,
    },
    /// Sobel edge detection rendered as dark lines on white.
    FindEdges {
        enabled: bool,
    },
    /// Luminance becomes alpha; color collapses to black.
    ConvertToAlpha {
        enabled: bool,
    },
    /// Directional box blur along `angle_deg` for `length` pixels.
    MotionBlur {
        length: f32,
        angle_deg: f32,
        enabled: bool,
    },
    /// Renders the text object's glyphs along a snapshot of a path.
    TextOnPath {
        points: Vec<Vec2>,
        offset: f32,
        /// 0 rotate around path, 1 vertical, 2 skew vertical, 3 skew horizontal.
        #[serde(default)]
        orientation: u8,
        enabled: bool,
    },
    /// Masks a group's lower children with its topmost child.
    MaskGroup {
        enabled: bool,
        /// Use the mask's luminance (CS6 "grayscale appearance") instead of alpha.
        #[serde(default)]
        luminance: bool,
        /// Invert the mask (CS6 "Invert Mask").
        #[serde(default)]
        invert: bool,
    },
}

impl LiveEffect {
    pub fn label(&self) -> &'static str {
        match self {
            LiveEffect::DropShadow { .. } => "Drop Shadow",
            LiveEffect::SolidShadow { .. } => "Solid Shadow",
            LiveEffect::InnerShadow { .. } => "Inner Shadow",
            LiveEffect::Glow { inner: false, .. } => "Outer Glow",
            LiveEffect::Glow { inner: true, .. } => "Inner Glow",
            LiveEffect::Bevel {
                width,
                highlight,
                shadow,
                ..
            } => {
                if highlight.r() < shadow.r() {
                    "Inset Emboss"
                } else if (*width - 4.0).abs() < 1e-3 && highlight.a() == 180 && shadow.a() == 165 {
                    "Outer Bevel"
                } else if (*width - 2.5).abs() < 1e-3 && highlight.a() == 220 {
                    "Raised Emboss"
                } else {
                    "Inner Bevel"
                }
            }
            LiveEffect::GaussianBlur { radius, .. } => {
                if (*radius - 1.5).abs() < 1e-3 {
                    "Blur"
                } else if (*radius - 3.5).abs() < 1e-3 {
                    "Blur More"
                } else {
                    "Gaussian Blur"
                }
            }
            LiveEffect::ColorAdjust {
                brightness,
                contrast,
                saturation,
                ..
            } => {
                if saturation.abs() > 1e-4 && brightness.abs() <= 1e-4 && contrast.abs() <= 1e-4 {
                    "Hue/Saturation"
                } else {
                    "Brightness/Contrast"
                }
            }
            LiveEffect::ColorFill { .. } => "Color Fill",
            LiveEffect::Levels {
                black,
                white,
                gamma,
                ..
            } => {
                if (*black - 12.0).abs() < 1e-3
                    && (*white - 242.0).abs() < 1e-3
                    && (*gamma - 1.05).abs() < 1e-3
                {
                    "Auto Levels"
                } else {
                    "Levels"
                }
            }
            LiveEffect::Curves { points, .. } => {
                if points.len() == 2
                    && (points[0].0 - 0.0).abs() < 1e-3
                    && (points[0].1 - 1.0).abs() < 1e-3
                    && (points[1].0 - 1.0).abs() < 1e-3
                    && (points[1].1 - 0.0).abs() < 1e-3
                {
                    "Invert"
                } else {
                    "Curves"
                }
            }
            LiveEffect::AddNoise { .. } => "Add Noise",
            LiveEffect::Median { .. } => "Remove Noise (Median)",
            LiveEffect::Sharpen { amount, .. } => {
                if (*amount - 1.5).abs() < 1e-3 {
                    "Sharpen More"
                } else if (*amount - 2.2).abs() < 1e-3 {
                    "Unsharp Mask"
                } else {
                    "Sharpen"
                }
            }
            LiveEffect::FindEdges { .. } => "Find Edges",
            LiveEffect::ConvertToAlpha { .. } => "Convert to Alpha",
            LiveEffect::MotionBlur { .. } => "Motion Blur",
            LiveEffect::TextOnPath { .. } => "Text on Path",
            LiveEffect::MaskGroup { .. } => "Mask Group",
        }
    }

    pub fn is_enabled(&self) -> bool {
        match self {
            LiveEffect::DropShadow { enabled, .. }
            | LiveEffect::SolidShadow { enabled, .. }
            | LiveEffect::InnerShadow { enabled, .. }
            | LiveEffect::Glow { enabled, .. }
            | LiveEffect::Bevel { enabled, .. }
            | LiveEffect::GaussianBlur { enabled, .. }
            | LiveEffect::ColorAdjust { enabled, .. }
            | LiveEffect::ColorFill { enabled, .. }
            | LiveEffect::Levels { enabled, .. }
            | LiveEffect::Curves { enabled, .. }
            | LiveEffect::AddNoise { enabled, .. }
            | LiveEffect::Median { enabled, .. }
            | LiveEffect::Sharpen { enabled, .. }
            | LiveEffect::FindEdges { enabled, .. }
            | LiveEffect::ConvertToAlpha { enabled, .. }
            | LiveEffect::MotionBlur { enabled, .. }
            | LiveEffect::TextOnPath { enabled, .. }
            | LiveEffect::MaskGroup { enabled, .. } => *enabled,
        }
    }

    pub fn set_enabled(&mut self, val: bool) {
        match self {
            LiveEffect::DropShadow { enabled, .. }
            | LiveEffect::SolidShadow { enabled, .. }
            | LiveEffect::InnerShadow { enabled, .. }
            | LiveEffect::Glow { enabled, .. }
            | LiveEffect::Bevel { enabled, .. }
            | LiveEffect::GaussianBlur { enabled, .. }
            | LiveEffect::ColorAdjust { enabled, .. }
            | LiveEffect::ColorFill { enabled, .. }
            | LiveEffect::Levels { enabled, .. }
            | LiveEffect::Curves { enabled, .. }
            | LiveEffect::AddNoise { enabled, .. }
            | LiveEffect::Median { enabled, .. }
            | LiveEffect::Sharpen { enabled, .. }
            | LiveEffect::FindEdges { enabled, .. }
            | LiveEffect::ConvertToAlpha { enabled, .. }
            | LiveEffect::MotionBlur { enabled, .. }
            | LiveEffect::TextOnPath { enabled, .. }
            | LiveEffect::MaskGroup { enabled, .. } => *enabled = val,
        }
    }

    /// True for effects that operate on the raw pixel buffer (as opposed to
    /// compositing effects like drop shadows). Shared by the canvas preview
    /// and the raster export so they always agree.
    pub fn is_pixel_kernel(&self) -> bool {
        matches!(
            self,
            LiveEffect::GaussianBlur { .. }
                | LiveEffect::ColorAdjust { .. }
                | LiveEffect::ColorFill { .. }
                | LiveEffect::Levels { .. }
                | LiveEffect::Curves { .. }
                | LiveEffect::AddNoise { .. }
                | LiveEffect::Median { .. }
                | LiveEffect::Sharpen { .. }
                | LiveEffect::FindEdges { .. }
                | LiveEffect::ConvertToAlpha { .. }
                | LiveEffect::MotionBlur { .. }
        )
    }

    /// Piecewise-linear tone curve as a 256-entry lookup table. Shared by the
    /// canvas preview and the raster export so they always agree.
    pub fn curves_lut(points: &[(f32, f32)]) -> [u8; 256] {
        let mut pts: Vec<(f32, f32)> = points
            .iter()
            .map(|&(x, y)| (x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)))
            .collect();
        pts.sort_by(|a, b| a.0.total_cmp(&b.0));
        if pts.first().is_none_or(|p| p.0 > 0.0) {
            pts.insert(0, (0.0, 0.0));
        }
        if pts.last().is_none_or(|p| p.0 < 1.0) {
            pts.push((1.0, 1.0));
        }
        let mut lut = [0u8; 256];
        for (index, slot) in lut.iter_mut().enumerate() {
            let x = index as f32 / 255.0;
            let mut y = 0.0;
            for pair in pts.windows(2) {
                let (x0, y0) = pair[0];
                let (x1, y1) = pair[1];
                if x >= x0 && x <= x1 {
                    let span = x1 - x0;
                    let t = if span.abs() < f32::EPSILON {
                        1.0
                    } else {
                        (x - x0) / span
                    };
                    y = y0 + (y1 - y0) * t;
                    break;
                }
                y = y1;
            }
            *slot = (y.clamp(0.0, 1.0) * 255.0).round() as u8;
        }
        lut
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
    /// Deterministic per-pixel hash noise in [-1, 1] (same grain on every
    /// render/export of the same buffer; no RNG state to seed).
    fn noise_at(x: u32, y: u32) -> f32 {
        let mut h = x
            .wrapping_mul(374761393)
            .wrapping_add(y.wrapping_mul(668265263));
        h ^= h >> 13;
        h = h.wrapping_mul(1274126177);
        h ^= h >> 16;
        (h as f32 / u32::MAX as f32) * 2.0 - 1.0
    }

    /// Add monochrome grain of `amount` (0..=1) to an RGBA byte buffer.
    pub fn apply_add_noise(pixels: &mut [u8], width: u32, amount: f32) {
        let amp = amount.clamp(0.0, 1.0) * 255.0;
        for (i, px) in pixels.chunks_mut(4).enumerate() {
            if px[3] == 0 {
                continue;
            }
            let (x, y) = ((i as u32 % width.max(1)), (i as u32 / width.max(1)));
            let delta = Self::noise_at(x, y) * amp;
            for c in px.iter_mut().take(3) {
                *c = (*c as f32 + delta).clamp(0.0, 255.0).round() as u8;
            }
        }
    }

    fn px_at(pixels: &[u8], width: u32, x: i32, y: i32) -> [f32; 4] {
        let cx = x.clamp(0, width.saturating_sub(1) as i32) as u32;
        let height = if width == 0 {
            0
        } else {
            (pixels.len() / 4 / width as usize) as i32
        };
        let cy = y.clamp(0, height.saturating_sub(1).max(0)) as u32;
        let idx = ((cy * width + cx) * 4) as usize;
        [
            f32::from(pixels[idx]),
            f32::from(pixels[idx + 1]),
            f32::from(pixels[idx + 2]),
            f32::from(pixels[idx + 3]),
        ]
    }

    /// 3x3 median per channel (denoise that preserves edges).
    pub fn apply_median(pixels: &mut [u8], width: u32) {
        let src = pixels.to_vec();
        let height = (src.len() / 4 / width.max(1) as usize) as i32;
        for y in 0..height {
            for x in 0..width as i32 {
                for c in 0..3 {
                    let mut vals = [0f32; 9];
                    let mut n = 0;
                    for dy in -1..=1 {
                        for dx in -1..=1 {
                            vals[n] = Self::px_at(&src, width, x + dx, y + dy)[c];
                            n += 1;
                        }
                    }
                    vals.sort_by(|a, b| a.total_cmp(b));
                    let idx = ((y as u32 * width + x as u32) * 4) as usize + c;
                    pixels[idx] = vals[4].round() as u8;
                }
            }
        }
    }

    /// Sharpening convolution: center `1+4a`, orthogonal neighbors `-a`.
    pub fn apply_sharpen(pixels: &mut [u8], width: u32, amount: f32) {
        let src = pixels.to_vec();
        let height = (src.len() / 4 / width.max(1) as usize) as i32;
        let a = amount.clamp(0.0, 4.0);
        for y in 0..height {
            for x in 0..width as i32 {
                let center = Self::px_at(&src, width, x, y);
                let n1 = Self::px_at(&src, width, x - 1, y);
                let n2 = Self::px_at(&src, width, x + 1, y);
                let n3 = Self::px_at(&src, width, x, y - 1);
                let n4 = Self::px_at(&src, width, x, y + 1);
                let neigh = [
                    n1[0] + n2[0] + n3[0] + n4[0],
                    n1[1] + n2[1] + n3[1] + n4[1],
                    n1[2] + n2[2] + n3[2] + n4[2],
                    n1[3] + n2[3] + n3[3] + n4[3],
                ];
                let idx = ((y as u32 * width + x as u32) * 4) as usize;
                for c in 0..3 {
                    let v = center[c] * (1.0 + 4.0 * a) - neigh[c] * a;
                    pixels[idx + c] = v.clamp(0.0, 255.0).round() as u8;
                }
            }
        }
    }

    /// Sobel edges on luminance: flat areas go white, edges go dark.
    pub fn apply_find_edges(pixels: &mut [u8], width: u32) {
        let src = pixels.to_vec();
        let height = (src.len() / 4 / width.max(1) as usize) as i32;
        let lum = |x: i32, y: i32| {
            let p = Self::px_at(&src, width, x, y);
            0.299 * p[0] + 0.587 * p[1] + 0.114 * p[2]
        };
        for y in 0..height {
            for x in 0..width as i32 {
                let gx = -lum(x - 1, y - 1) - 2.0 * lum(x - 1, y) - lum(x - 1, y + 1)
                    + lum(x + 1, y - 1)
                    + 2.0 * lum(x + 1, y)
                    + lum(x + 1, y + 1);
                let gy = -lum(x - 1, y - 1) - 2.0 * lum(x, y - 1) - lum(x + 1, y - 1)
                    + lum(x - 1, y + 1)
                    + 2.0 * lum(x, y + 1)
                    + lum(x + 1, y + 1);
                let mag = (gx * gx + gy * gy).sqrt().clamp(0.0, 255.0);
                let idx = ((y as u32 * width + x as u32) * 4) as usize;
                let v = (255.0 - mag).round() as u8;
                pixels[idx] = v;
                pixels[idx + 1] = v;
                pixels[idx + 2] = v;
            }
        }
    }

    /// Luminance becomes alpha (dark = opaque), color collapses to black.
    pub fn apply_convert_to_alpha(pixels: &mut [u8]) {
        for px in pixels.chunks_mut(4) {
            let lum =
                0.299 * f32::from(px[0]) + 0.587 * f32::from(px[1]) + 0.114 * f32::from(px[2]);
            let a = (255.0 - lum) * f32::from(px[3]) / 255.0;
            px[0] = 0;
            px[1] = 0;
            px[2] = 0;
            px[3] = a.round() as u8;
        }
    }

    /// Box blur along a direction: averages `length` samples centered on
    /// each pixel along the angle vector.
    pub fn apply_motion_blur(pixels: &mut [u8], width: u32, length: f32, angle_deg: f32) {
        let src = pixels.to_vec();
        let height = (src.len() / 4 / width.max(1) as usize) as i32;
        let steps = length.clamp(1.0, 64.0).round() as i32;
        if steps <= 1 {
            return;
        }
        let rad = angle_deg.to_radians();
        let (dx, dy) = (rad.cos(), rad.sin());
        for y in 0..height {
            for x in 0..width as i32 {
                let mut acc = [0f32; 4];
                for s in 0..steps {
                    let t = s as f32 - (steps as f32 - 1.0) / 2.0;
                    let sx = x + (dx * t).round() as i32;
                    let sy = y + (dy * t).round() as i32;
                    let p = Self::px_at(&src, width, sx, sy);
                    for c in 0..4 {
                        acc[c] += p[c];
                    }
                }
                let idx = ((y as u32 * width + x as u32) * 4) as usize;
                for c in 0..4 {
                    pixels[idx + c] = (acc[c] / steps as f32).round() as u8;
                }
            }
        }
    }

    /// Gaussian blur via the `image` crate's fast box-blur approximation.
    pub fn apply_gaussian_blur(pixels: &mut [u8], width: u32, radius: f32) {
        let height = (pixels.len() / 4 / width.max(1) as usize) as u32;
        if width == 0 || height == 0 {
            return;
        }
        let img = image::RgbaImage::from_raw(width, height, pixels.to_vec());
        if let Some(img) = img {
            let blurred = image::imageops::blur(&img, radius.clamp(0.1, 64.0));
            pixels.copy_from_slice(blurred.as_raw());
        }
    }

    /// Applies all enabled pixel-kernel effects in order. Shared by the canvas
    /// preview and the raster export so they always agree.
    pub fn apply_pixel_effects(pixels: &mut [u8], width: u32, effects: &[LiveEffect]) {
        for eff in effects {
            if !eff.is_enabled() {
                continue;
            }
            match eff {
                LiveEffect::GaussianBlur { radius, .. } => {
                    Self::apply_gaussian_blur(pixels, width, *radius);
                }
                LiveEffect::ColorAdjust {
                    brightness,
                    contrast,
                    saturation,
                    ..
                } => {
                    for px in pixels.chunks_mut(4) {
                        if px[3] == 0 {
                            continue;
                        }
                        let mut r = px[0] as f32 / 255.0;
                        let mut g = px[1] as f32 / 255.0;
                        let mut b = px[2] as f32 / 255.0;
                        let lum = 0.299 * r + 0.587 * g + 0.114 * b;
                        let sat = (1.0 + *saturation).max(0.0);
                        r = lum + (r - lum) * sat;
                        g = lum + (g - lum) * sat;
                        b = lum + (b - lum) * sat;
                        let con = (1.0 + *contrast).max(0.05);
                        r = (r - 0.5) * con + 0.5 + *brightness;
                        g = (g - 0.5) * con + 0.5 + *brightness;
                        b = (b - 0.5) * con + 0.5 + *brightness;
                        px[0] = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
                        px[1] = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
                        px[2] = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
                    }
                }
                LiveEffect::ColorFill { color, opacity, .. } => {
                    let t = opacity.clamp(0.0, 1.0);
                    let [tr, tg, tb, _] = color.to_srgba_unmultiplied();
                    for px in pixels.as_chunks_mut::<4>().0 {
                        if px[3] == 0 {
                            continue;
                        }
                        px[0] = (px[0] as f32 * (1.0 - t) + tr as f32 * t)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        px[1] = (px[1] as f32 * (1.0 - t) + tg as f32 * t)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                        px[2] = (px[2] as f32 * (1.0 - t) + tb as f32 * t)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                }
                LiveEffect::Levels {
                    black,
                    white,
                    gamma,
                    ..
                } => {
                    for px in pixels.chunks_mut(4) {
                        if px[3] == 0 {
                            continue;
                        }
                        px[0] = Self::apply_levels_channel(px[0], *black, *white, *gamma);
                        px[1] = Self::apply_levels_channel(px[1], *black, *white, *gamma);
                        px[2] = Self::apply_levels_channel(px[2], *black, *white, *gamma);
                    }
                }
                LiveEffect::Curves { points, .. } => {
                    let lut = Self::curves_lut(points);
                    for px in pixels.chunks_mut(4) {
                        if px[3] == 0 {
                            continue;
                        }
                        px[0] = lut[px[0] as usize];
                        px[1] = lut[px[1] as usize];
                        px[2] = lut[px[2] as usize];
                    }
                }
                LiveEffect::AddNoise { amount, .. } => {
                    Self::apply_add_noise(pixels, width, *amount);
                }
                LiveEffect::Median { .. } => {
                    Self::apply_median(pixels, width);
                }
                LiveEffect::Sharpen { amount, .. } => {
                    Self::apply_sharpen(pixels, width, *amount);
                }
                LiveEffect::FindEdges { .. } => {
                    Self::apply_find_edges(pixels, width);
                }
                LiveEffect::ConvertToAlpha { .. } => {
                    Self::apply_convert_to_alpha(pixels);
                }
                LiveEffect::MotionBlur {
                    length, angle_deg, ..
                } => {
                    Self::apply_motion_blur(pixels, width, *length, *angle_deg);
                }
                _ => {}
            }
        }
    }

    pub fn summary(&self) -> String {
        match self {
            LiveEffect::DropShadow {
                distance,
                angle_deg,
                blur,
                ..
            } => format!("{distance:.0}px · {angle_deg:.0}° · blur {blur:.0}"),
            LiveEffect::SolidShadow {
                distance,
                angle_deg,
                ..
            } => format!("{distance:.0}px · {angle_deg:.0}° · solid"),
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
            LiveEffect::MaskGroup { luminance, .. } => format!(
                "top object masks the group ({})",
                if *luminance { "grayscale" } else { "alpha" }
            ),
            LiveEffect::TextOnPath { points, offset, .. } => {
                format!("{} point(s) · offset {offset:.0}", points.len())
            }
            LiveEffect::Curves { points, .. } => format!("{} point(s)", points.len()),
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
            LiveEffect::ColorFill { color, opacity, .. } => format!(
                "{} · {:.0}%",
                crate::colors::hex_of(*color),
                opacity * 100.0
            ),
            LiveEffect::AddNoise { amount, .. } => format!("amount {:.0}%", amount * 100.0),
            LiveEffect::Median { .. } => "3×3 median".to_string(),
            LiveEffect::Sharpen { amount, .. } => format!("amount {amount:.2}"),
            LiveEffect::FindEdges { .. } => "Sobel edges".to_string(),
            LiveEffect::ConvertToAlpha { .. } => "luminance → alpha".to_string(),
            LiveEffect::MotionBlur {
                length, angle_deg, ..
            } => format!("length {length:.0}px · {angle_deg:.0}°"),
        }
    }
}

/// Apply vector-preview color LiveEffects (`ColorAdjust`, `Levels`, `Curves`,
/// `ConvertToAlpha`) to a single color so canvas rendering and raster/clipboard
/// export produce identical colors.
pub fn adjust_color_for_effects(mut c: Color32, effects: &[LiveEffect]) -> Color32 {
    for eff in effects {
        if let LiveEffect::ColorAdjust {
            brightness,
            contrast,
            saturation,
            enabled: true,
        } = eff
        {
            let mut r = c.r() as f32 / 255.0;
            let mut g = c.g() as f32 / 255.0;
            let mut b = c.b() as f32 / 255.0;
            let lum = 0.299 * r + 0.587 * g + 0.114 * b;
            let sat = (1.0 + *saturation).max(0.0);
            r = lum + (r - lum) * sat;
            g = lum + (g - lum) * sat;
            b = lum + (b - lum) * sat;
            let con = (1.0 + *contrast).max(0.05);
            r = (r - 0.5) * con + 0.5 + *brightness;
            g = (g - 0.5) * con + 0.5 + *brightness;
            b = (b - 0.5) * con + 0.5 + *brightness;
            c = Color32::from_rgba_unmultiplied(
                (r.clamp(0.0, 1.0) * 255.0).round() as u8,
                (g.clamp(0.0, 1.0) * 255.0).round() as u8,
                (b.clamp(0.0, 1.0) * 255.0).round() as u8,
                c.a(),
            );
        }
        if let LiveEffect::ColorFill {
            color,
            opacity,
            enabled: true,
        } = eff
        {
            let t = opacity.clamp(0.0, 1.0);
            let [tr, tg, tb, _] = color.to_srgba_unmultiplied();
            c = Color32::from_rgba_unmultiplied(
                (c.r() as f32 * (1.0 - t) + tr as f32 * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (c.g() as f32 * (1.0 - t) + tg as f32 * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                (c.b() as f32 * (1.0 - t) + tb as f32 * t)
                    .round()
                    .clamp(0.0, 255.0) as u8,
                c.a(),
            );
        }
        if let LiveEffect::Levels {
            black,
            white,
            gamma,
            enabled: true,
        } = eff
        {
            c = Color32::from_rgba_unmultiplied(
                LiveEffect::apply_levels_channel(c.r(), *black, *white, *gamma),
                LiveEffect::apply_levels_channel(c.g(), *black, *white, *gamma),
                LiveEffect::apply_levels_channel(c.b(), *black, *white, *gamma),
                c.a(),
            );
        }
        if let LiveEffect::Curves {
            points,
            enabled: true,
        } = eff
        {
            let lut = LiveEffect::curves_lut(points);
            c = Color32::from_rgba_unmultiplied(
                lut[c.r() as usize],
                lut[c.g() as usize],
                lut[c.b() as usize],
                c.a(),
            );
        }
        if let LiveEffect::ConvertToAlpha { enabled: true } = eff {
            let lum =
                0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b());
            let a = ((255.0 - lum) * f32::from(c.a()) / 255.0).round() as u8;
            c = Color32::from_rgba_unmultiplied(0, 0, 0, a);
        }
    }
    c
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
        assert_eq!(LiveEffect::apply_levels_channel(200, 50.0, 200.0, 1.0), 255);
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

    #[test]
    fn curves_identity_lut_is_linear() {
        let lut = LiveEffect::curves_lut(&[(0.0, 0.0), (1.0, 1.0)]);
        assert_eq!(lut[0], 0);
        assert_eq!(lut[128], 128);
        assert_eq!(lut[255], 255);
    }

    #[test]
    fn curves_lut_clamps_ends_and_stays_monotonic() {
        let lut = LiveEffect::curves_lut(&[(0.25, 0.1), (0.75, 0.9)]);
        assert_eq!(lut[0], 0);
        assert_eq!(lut[255], 255);
        for pair in lut.windows(2) {
            assert!(pair[1] >= pair[0], "{pair:?}");
        }
    }

    #[test]
    fn curves_invert_lut_maps_ends() {
        let lut = LiveEffect::curves_lut(&[(0.0, 1.0), (1.0, 0.0)]);
        assert_eq!(lut[0], 255);
        assert_eq!(lut[255], 0);
    }

    fn flat(v: u8, n: usize) -> Vec<u8> {
        let mut buf = vec![0u8; n * 4];
        for px in buf.chunks_mut(4) {
            px[0] = v;
            px[1] = v;
            px[2] = v;
            px[3] = 255;
        }
        buf
    }

    #[test]
    fn add_noise_zero_amount_is_identity_and_deterministic() {
        let mut buf = flat(100, 16);
        let orig = buf.clone();
        LiveEffect::apply_add_noise(&mut buf, 4, 0.0);
        assert_eq!(buf, orig, "amount 0 must not change pixels");
        LiveEffect::apply_add_noise(&mut buf, 4, 0.5);
        let once = buf.clone();
        LiveEffect::apply_add_noise(&mut buf, 4, 0.5);
        let mut again = orig.clone();
        LiveEffect::apply_add_noise(&mut again, 4, 0.5);
        assert_eq!(again, once, "same buffer + amount must grain identically");
        assert_ne!(once, orig, "amount 0.5 must change pixels");
    }

    #[test]
    fn sharpen_leaves_flat_areas_unchanged() {
        let mut buf = flat(77, 16);
        LiveEffect::apply_sharpen(&mut buf, 4, 1.0);
        assert_eq!(buf, flat(77, 16));
    }

    #[test]
    fn find_edges_flat_is_white_and_step_is_dark() {
        let mut buf = flat(128, 16);
        LiveEffect::apply_find_edges(&mut buf, 4);
        assert!(buf.chunks(4).all(|px| px[0] == 255), "flat area is white");
        let mut step = flat(0, 16);
        for y in 0..4 {
            for x in 2..4 {
                let i = (y * 4 + x) * 4;
                step[i] = 255;
                step[i + 1] = 255;
                step[i + 2] = 255;
            }
        }
        LiveEffect::apply_find_edges(&mut step, 4);
        let edge_px = &step[20..23];
        assert!(
            edge_px.iter().all(|v| *v < 255),
            "edge column darkens: {edge_px:?}"
        );
    }

    #[test]
    fn convert_to_alpha_maps_luminance_to_opacity() {
        let mut buf = vec![0, 0, 0, 255, 255, 255, 255, 255];
        LiveEffect::apply_convert_to_alpha(&mut buf);
        assert_eq!(buf, vec![0, 0, 0, 255, 0, 0, 0, 0]);
    }

    #[test]
    fn median_removes_single_impulse() {
        let mut buf = flat(50, 9);
        buf[16] = 255;
        LiveEffect::apply_median(&mut buf, 3);
        assert_eq!(buf[16], 50, "center impulse replaced by median");
    }

    #[test]
    fn motion_blur_length_one_is_identity() {
        let mut buf = flat(90, 16);
        buf[0] = 200;
        let orig = buf.clone();
        LiveEffect::apply_motion_blur(&mut buf, 4, 1.0, 0.0);
        assert_eq!(buf, orig);
    }

    #[test]
    fn color_fill_tints_opaque_pixels_and_preserves_alpha() {
        let eff = LiveEffect::ColorFill {
            color: Color32::from_rgb(220, 40, 20),
            opacity: 1.0,
            enabled: true,
        };
        assert_eq!(eff.label(), "Color Fill");
        assert!(eff.is_pixel_kernel());
        let mut buf = vec![10, 20, 30, 255, 10, 20, 30, 0];
        LiveEffect::apply_pixel_effects(&mut buf, 2, &[eff]);
        assert_eq!(buf, vec![220, 40, 20, 255, 10, 20, 30, 0]);
    }
}
