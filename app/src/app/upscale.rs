//! Deterministic pure-Rust Image Upscaler & Detail Restoration engine (`core.image-upscaler`).
//!
//! Provides Lanczos-3, Catmull-Rom bicubic, Bilinear, and Pixel-Art Nearest upscaling (1×–4×),
//! edge-preserving bilateral denoise, edge-aware unsharp detail restoration, local clarity boost,
//! deterministic auto-levels, and chromatic halo cleanup — designed with a clean seam for
//! optional AI super-resolution models later.

use super::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum UpscaleAlgorithm {
    Lanczos3,
    CatmullRom,
    Bilinear,
    NearestPixelArt,
}

impl UpscaleAlgorithm {
    pub const ALL: [Self; 4] = [
        Self::Lanczos3,
        Self::CatmullRom,
        Self::Bilinear,
        Self::NearestPixelArt,
    ];

    pub fn label(self) -> &'static str {
        match self {
            Self::Lanczos3 => "Lanczos-3 (Sharp Detail)",
            Self::CatmullRom => "Catmull-Rom Bicubic (Smooth)",
            Self::Bilinear => "Bilinear (Soft / Fast)",
            Self::NearestPixelArt => "Nearest Neighbor (Pixel Art)",
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct UpscaleOptions {
    pub scale: u32,
    pub algorithm: UpscaleAlgorithm,
    pub denoise: f32,
    pub detail_sharpen: f32,
    pub clarity: f32,
    pub auto_levels: bool,
    pub defringe: f32,
    pub keep_display_size: bool,
}

impl Default for UpscaleOptions {
    fn default() -> Self {
        Self {
            scale: 2,
            algorithm: UpscaleAlgorithm::Lanczos3,
            denoise: 0.15,
            detail_sharpen: 0.35,
            clarity: 0.15,
            auto_levels: false,
            defringe: 0.0,
            keep_display_size: false,
        }
    }
}

fn sinc(x: f32) -> f32 {
    if x.abs() < 1e-6 {
        1.0
    } else {
        let px = std::f32::consts::PI * x;
        px.sin() / px
    }
}

fn lanczos3_weight(x: f32) -> f32 {
    let ax = x.abs();
    if ax < 3.0 {
        sinc(ax) * sinc(ax / 3.0)
    } else {
        0.0
    }
}

fn catmull_rom_weight(x: f32) -> f32 {
    let ax = x.abs();
    if ax < 1.0 {
        1.5 * ax * ax * ax - 2.5 * ax * ax + 1.0
    } else if ax < 2.0 {
        -0.5 * ax * ax * ax + 2.5 * ax * ax - 4.0 * ax + 2.0
    } else {
        0.0
    }
}

fn clamp_u8(v: f32) -> u8 {
    v.round().clamp(0.0, 255.0) as u8
}

fn sample_px(src: &[u8], w: usize, h: usize, x: isize, y: isize) -> [f32; 4] {
    let cx = x.clamp(0, (w as isize) - 1) as usize;
    let cy = y.clamp(0, (h as isize) - 1) as usize;
    let off = (cy * w + cx) * 4;
    [
        src[off] as f32,
        src[off + 1] as f32,
        src[off + 2] as f32,
        src[off + 3] as f32,
    ]
}

/// Separable 1D-horizontal then 1D-vertical resampler for high-speed deterministic upscaling.
fn resample_rgba(
    src: &[u8],
    sw: usize,
    sh: usize,
    dw: usize,
    dh: usize,
    alg: UpscaleAlgorithm,
) -> Vec<u8> {
    if sw == dw && sh == dh {
        return src.to_vec();
    }
    if alg == UpscaleAlgorithm::NearestPixelArt {
        let mut out = vec![0u8; dw * dh * 4];
        for y in 0..dh {
            let sy = (y * sh / dh).min(sh - 1);
            for x in 0..dw {
                let sx = (x * sw / dw).min(sw - 1);
                let so = (sy * sw + sx) * 4;
                let doff = (y * dw + x) * 4;
                out[doff..doff + 4].copy_from_slice(&src[so..so + 4]);
            }
        }
        return out;
    }

    let radius: isize = match alg {
        UpscaleAlgorithm::Lanczos3 => 3,
        UpscaleAlgorithm::CatmullRom => 2,
        UpscaleAlgorithm::Bilinear => 1,
        UpscaleAlgorithm::NearestPixelArt => 0,
    };
    let weight_fn = |t: f32| match alg {
        UpscaleAlgorithm::Lanczos3 => lanczos3_weight(t),
        UpscaleAlgorithm::CatmullRom => catmull_rom_weight(t),
        UpscaleAlgorithm::Bilinear => (1.0 - t.abs()).max(0.0),
        UpscaleAlgorithm::NearestPixelArt => 1.0,
    };

    // Pass 1: Horizontal (sw x sh -> dw x sh)
    let mut temp = vec![0.0_f32; dw * sh * 4];
    let scale_x = sw as f32 / dw as f32;
    for dx in 0..dw {
        let center = (dx as f32 + 0.5) * scale_x - 0.5;
        let base = center.floor() as isize;
        let mut weights = [0.0_f32; 8];
        let mut wsum = 0.0_f32;
        let count = (radius * 2 + 2).min(8) as usize;
        for (k, slot) in weights.iter_mut().enumerate().take(count) {
            let sx = base - radius + k as isize;
            let w = weight_fn(center - sx as f32);
            *slot = w;
            wsum += w;
        }
        let inv_w = if wsum.abs() > 1e-6 { 1.0 / wsum } else { 1.0 };
        for sy in 0..sh {
            let mut acc = [0.0_f32; 4];
            for (k, &w) in weights.iter().enumerate().take(count) {
                if w == 0.0 {
                    continue;
                }
                let px = sample_px(src, sw, sh, base - radius + k as isize, sy as isize);
                for c in 0..4 {
                    acc[c] += px[c] * w;
                }
            }
            let off = (sy * dw + dx) * 4;
            for c in 0..4 {
                temp[off + c] = (acc[c] * inv_w).clamp(0.0, 255.0);
            }
        }
    }

    // Pass 2: Vertical (dw x sh -> dw x dh)
    let mut out = vec![0u8; dw * dh * 4];
    let scale_y = sh as f32 / dh as f32;
    for dy in 0..dh {
        let center = (dy as f32 + 0.5) * scale_y - 0.5;
        let base = center.floor() as isize;
        let mut weights = [0.0_f32; 8];
        let mut wsum = 0.0_f32;
        let count = (radius * 2 + 2).min(8) as usize;
        for (k, slot) in weights.iter_mut().enumerate().take(count) {
            let sy = base - radius + k as isize;
            let w = weight_fn(center - sy as f32);
            *slot = w;
            wsum += w;
        }
        let inv_w = if wsum.abs() > 1e-6 { 1.0 / wsum } else { 1.0 };
        for dx in 0..dw {
            let mut acc = [0.0_f32; 4];
            for (k, &w) in weights.iter().enumerate().take(count) {
                if w == 0.0 {
                    continue;
                }
                let cy = (base - radius + k as isize).clamp(0, (sh as isize) - 1) as usize;
                let off = (cy * dw + dx) * 4;
                for c in 0..4 {
                    acc[c] += temp[off + c] * w;
                }
            }
            let off = (dy * dw + dx) * 4;
            for c in 0..4 {
                out[off + c] = clamp_u8(acc[c] * inv_w);
            }
        }
    }
    out
}

/// Edge-preserving 3×3 bilateral denoise: smooths flat noise while preserving crisp contours.
fn bilateral_denoise(buf: &mut [u8], w: usize, h: usize, strength: f32) {
    if strength <= 0.01 || w < 3 || h < 3 {
        return;
    }
    let src = buf.to_vec();
    let sigma_range = 14.0 + strength * 46.0;
    let inv_2sr2 = 1.0 / (2.0 * sigma_range * sigma_range);
    let blend = strength.clamp(0.0, 1.0);
    for y in 0..h {
        for x in 0..w {
            let center = sample_px(&src, w, h, x as isize, y as isize);
            let mut sum = [0.0_f32; 3];
            let mut wsum = 0.0_f32;
            for ky in -1..=1 {
                for kx in -1..=1 {
                    let nb = sample_px(&src, w, h, x as isize + kx, y as isize + ky);
                    let dr = nb[0] - center[0];
                    let dg = nb[1] - center[1];
                    let db = nb[2] - center[2];
                    let d2 = dr * dr + dg * dg + db * db;
                    let spatial = if kx == 0 && ky == 0 {
                        1.0
                    } else if kx == 0 || ky == 0 {
                        0.75
                    } else {
                        0.5
                    };
                    let weight = spatial * (-d2 * inv_2sr2).exp();
                    sum[0] += nb[0] * weight;
                    sum[1] += nb[1] * weight;
                    sum[2] += nb[2] * weight;
                    wsum += weight;
                }
            }
            let off = (y * w + x) * 4;
            if wsum > 1e-6 {
                for c in 0..3 {
                    let filtered = sum[c] / wsum;
                    buf[off + c] = clamp_u8(center[c] * (1.0 - blend) + filtered * blend);
                }
            }
        }
    }
}

/// Edge-aware Unsharp Mask detail restoration with halo clamping.
fn detail_unsharp(buf: &mut [u8], w: usize, h: usize, amount: f32, defringe: f32) {
    if amount <= 0.01 || w < 3 || h < 3 {
        return;
    }
    let src = buf.to_vec();
    let gain = amount.clamp(0.0, 1.0) * 1.65;
    let halo_limit = 48.0 * (1.0 - defringe.clamp(0.0, 1.0) * 0.65);
    for y in 0..h {
        for x in 0..w {
            let c0 = sample_px(&src, w, h, x as isize, y as isize);
            let mut blur = [0.0_f32; 3];
            // 3×3 Gaussian approximation [1,2,1; 2,4,2; 1,2,1] / 16
            let weights = [
                (-1, -1, 1.0),
                (0, -1, 2.0),
                (1, -1, 1.0),
                (-1, 0, 2.0),
                (0, 0, 4.0),
                (1, 0, 2.0),
                (-1, 1, 1.0),
                (0, 1, 2.0),
                (1, 1, 1.0),
            ];
            for (kx, ky, wt) in weights {
                let nb = sample_px(&src, w, h, x as isize + kx, y as isize + ky);
                blur[0] += nb[0] * wt;
                blur[1] += nb[1] * wt;
                blur[2] += nb[2] * wt;
            }
            let off = (y * w + x) * 4;
            for c in 0..3 {
                let diff = (c0[c] - blur[c] / 16.0).clamp(-halo_limit, halo_limit);
                // Ignore tiny sub-threshold noise (< 2 levels)
                let delta = if diff.abs() < 2.0 { 0.0 } else { diff * gain };
                buf[off + c] = clamp_u8(c0[c] + delta);
            }
        }
    }
}

/// Deterministic local clarity (midtone S-curve micro-contrast) + optional 1%–99% Auto Levels.
fn apply_clarity_and_levels(buf: &mut [u8], clarity: f32, auto_levels: bool) {
    if auto_levels && buf.len() >= 4 {
        let mut hist = [0u32; 256];
        let mut total = 0u32;
        for px in buf.as_chunks::<4>().0 {
            if px[3] > 8 {
                let lum = ((px[0] as u32 * 77 + px[1] as u32 * 150 + px[2] as u32 * 29) >> 8)
                    .min(255) as usize;
                hist[lum] += 1;
                total += 1;
            }
        }
        if total > 16 {
            let lo_target = (total as f32 * 0.01) as u32;
            let hi_target = (total as f32 * 0.99) as u32;
            let mut acc = 0u32;
            let mut lo = 0u8;
            let mut hi = 255u8;
            for (v, &count) in hist.iter().enumerate() {
                acc += count;
                if acc >= lo_target && lo == 0 {
                    lo = v as u8;
                }
                if acc >= hi_target {
                    hi = v as u8;
                    break;
                }
            }
            if hi > lo.saturating_add(12) {
                let span = (hi - lo) as f32;
                for px in buf.as_chunks_mut::<4>().0 {
                    for c in px.iter_mut().take(3) {
                        let norm = ((*c as f32 - lo as f32) / span).clamp(0.0, 1.0);
                        *c = clamp_u8(norm * 255.0);
                    }
                }
            }
        }
    }
    if clarity > 0.01 {
        let k = clarity.clamp(0.0, 1.0) * 0.55;
        for px in buf.as_chunks_mut::<4>().0 {
            for c in px.iter_mut().take(3) {
                let x = *c as f32 / 255.0;
                // Smooth midtone S-curve contrast boost
                let s = x + k * x * (1.0 - x) * (x - 0.5) * 4.0;
                *c = clamp_u8(s * 255.0);
            }
        }
    }
}

/// Full deterministic upscale + detail restoration pipeline.
pub fn upscale_and_restore_rgba(
    pixels: &[u8],
    pw: usize,
    ph: usize,
    opts: UpscaleOptions,
) -> (Vec<u8>, usize, usize) {
    if pw == 0 || ph == 0 || pixels.len() < pw * ph * 4 {
        return (pixels.to_vec(), pw, ph);
    }
    let scale = opts.scale.clamp(1, 4) as usize;
    // Cap maximum output dimension to 4096px per side to keep interactive/WASM memory bounded.
    let dw = (pw * scale).min(4096);
    let dh = (ph * scale).min(4096);
    let mut out = resample_rgba(pixels, pw, ph, dw, dh, opts.algorithm);
    bilateral_denoise(&mut out, dw, dh, opts.denoise);
    detail_unsharp(&mut out, dw, dh, opts.detail_sharpen, opts.defringe);
    apply_clarity_and_levels(&mut out, opts.clarity, opts.auto_levels);
    (out, dw, dh)
}

impl FireCraft {
    /// Upscale and restore details on the currently selected `Shape::Bitmap`, pushing one Undo step.
    pub fn upscale_selected_bitmap(
        &mut self,
        opts: UpscaleOptions,
    ) -> Result<(usize, usize), String> {
        let Some(obj) = self.selected_object() else {
            let msg = "Select a Bitmap image first to upscale or restore details".to_string();
            self.status = msg.clone();
            return Err(msg);
        };
        let Shape::Bitmap {
            pixels,
            size,
            pixel_size,
            ..
        } = &obj.kind
        else {
            let msg = "Image Upscaler requires a selected Bitmap object (use Rasterize first for vectors)".to_string();
            self.status = msg.clone();
            return Err(msg);
        };
        let pw = (pixel_size.x.round() as usize).max(1);
        let ph = (pixel_size.y.round() as usize).max(1);
        let (new_pixels, nw, nh) = upscale_and_restore_rgba(pixels, pw, ph, opts);
        let scale_x = nw as f32 / pw as f32;
        let scale_y = nh as f32 / ph as f32;
        let new_display_size = if opts.keep_display_size {
            *size
        } else {
            Vec2::new(size.x * scale_x, size.y * scale_y)
        };
        self.push_undo("Image Upscale & Restore");
        self.with_selected_mut(|o| {
            if let Shape::Bitmap {
                pixels,
                size,
                pixel_size,
                ..
            } = &mut o.kind
            {
                *pixels = new_pixels.into();
                *pixel_size = Vec2::new(nw as f32, nh as f32);
                *size = new_display_size;
            }
        });
        self.textures.clear();
        self.doc_mut().dirty = true;
        self.status = format!(
            "Upscaled & restored bitmap: {pw}×{ph} -> {nw}×{nh} px ({})",
            opts.algorithm.label()
        );
        Ok((nw, nh))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lanczos_and_pixel_art_upscale_exact_dimensions_and_restore_details() {
        let mut src = vec![0u8; 4 * 4 * 4];
        for y in 0..4 {
            for x in 0..4 {
                let off = (y * 4 + x) * 4;
                src[off] = (x * 60 + 20) as u8;
                src[off + 1] = (y * 50 + 30) as u8;
                src[off + 2] = 140;
                src[off + 3] = 255;
            }
        }
        let (out, nw, nh) = upscale_and_restore_rgba(
            &src,
            4,
            4,
            UpscaleOptions {
                scale: 2,
                algorithm: UpscaleAlgorithm::Lanczos3,
                denoise: 0.2,
                detail_sharpen: 0.4,
                clarity: 0.2,
                auto_levels: true,
                defringe: 0.2,
                keep_display_size: false,
            },
        );
        assert_eq!((nw, nh), (8, 8));
        assert_eq!(out.len(), 8 * 8 * 4);
        assert!(out.as_chunks::<4>().0.iter().all(|px| px[3] == 255));

        let (px_out, pw, ph) = upscale_and_restore_rgba(
            &src,
            4,
            4,
            UpscaleOptions {
                scale: 3,
                algorithm: UpscaleAlgorithm::NearestPixelArt,
                denoise: 0.0,
                detail_sharpen: 0.0,
                clarity: 0.0,
                auto_levels: false,
                defringe: 0.0,
                keep_display_size: false,
            },
        );
        assert_eq!((pw, ph), (12, 12));
        assert_eq!(px_out[0..4], src[0..4]);
    }
}
