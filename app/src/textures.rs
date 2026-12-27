//! Procedural, seamlessly tileable CS6-grade fill textures shared between
//! the GPU canvas (`egui::Mesh` with repeating UV-mapped tiles) and the
//! CPU rasterizer (`formats.rs` PNG / `.fw.png` export).

use crate::doc::{FillTexture, Obj};
use eframe::egui::{Color32, ColorImage};
use std::f32::consts::TAU;

/// World-space repeat period in document pixels for seamless texture tiles.
pub const TEXTURE_TILE_SIZE: usize = 128;
pub const TEXTURE_TILE_SIZE_F: f32 = TEXTURE_TILE_SIZE as f32;

/// Deterministic integer hash in `0.0..=1.0`.
#[inline]
fn hash2i(x: i32, y: i32, seed: u32) -> f32 {
    let mut n = (x as u32)
        .wrapping_mul(374_761_393)
        .wrapping_add((y as u32).wrapping_mul(668_265_263))
        .wrapping_add(seed.wrapping_mul(1_442_695_041));
    n = (n ^ (n >> 13)).wrapping_mul(1_274_126_177);
    n ^= n >> 16;
    (n & 0x00ff_ffff) as f32 / 16_777_215.0
}

/// Smoothly interpolated, tileable value noise with integer period `period`.
fn tile_value_noise(x: f32, y: f32, period: i32, seed: u32) -> f32 {
    let p = period.max(1);
    let xi = x.floor() as i32;
    let yi = y.floor() as i32;
    let fx = x - xi as f32;
    let fy = y - yi as f32;
    let u = fx * fx * (3.0 - 2.0 * fx);
    let v = fy * fy * (3.0 - 2.0 * fy);

    let x0 = xi.rem_euclid(p);
    let x1 = (x0 + 1).rem_euclid(p);
    let y0 = yi.rem_euclid(p);
    let y1 = (y0 + 1).rem_euclid(p);

    let n00 = hash2i(x0, y0, seed);
    let n10 = hash2i(x1, y0, seed);
    let n01 = hash2i(x0, y1, seed);
    let n11 = hash2i(x1, y1, seed);

    let nx0 = n00 + (n10 - n00) * u;
    let nx1 = n01 + (n11 - n01) * u;
    nx0 + (nx1 - nx0) * v
}

/// 3-octave tileable FBM noise in `0.0..=1.0`.
fn tile_fbm(u: f32, v: f32, base_freq: i32, seed: u32) -> f32 {
    let f1 = base_freq.max(1);
    let f2 = f1 * 2;
    let f3 = f1 * 4;
    let n1 = tile_value_noise(u * f1 as f32, v * f1 as f32, f1, seed);
    let n2 = tile_value_noise(u * f2 as f32, v * f2 as f32, f2, seed + 17);
    let n3 = tile_value_noise(
        u * f32::from(f3 as u16),
        v * f32::from(f3 as u16),
        f3,
        seed + 53,
    );
    (n1 * 0.55 + n2 * 0.30 + n3 * 0.15).clamp(0.0, 1.0)
}

#[inline]
fn smoothstep(edge0: f32, edge1: f32, x: f32) -> f32 {
    let t = ((x - edge0) / (edge1 - edge0)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Samples a seamless tileable heightfield in `0.0..=1.0` at document coordinates `(x, y)`.
/// `0.5` is neutral; `< 0.5` is recessed/shadowed; `> 0.5` is raised/highlighted.
pub fn sample_fill_texture(tex: FillTexture, x: f32, y: f32) -> f32 {
    let px = x.rem_euclid(TEXTURE_TILE_SIZE_F);
    let py = y.rem_euclid(TEXTURE_TILE_SIZE_F);
    let u = px / TEXTURE_TILE_SIZE_F;
    let v = py / TEXTURE_TILE_SIZE_F;

    match tex {
        FillTexture::None => 0.5,
        FillTexture::Grain => {
            let coarse = tile_value_noise(u * 32.0, v * 32.0, 32, 11);
            let fine = hash2i(px as i32, py as i32, 29);
            (coarse * 0.45 + fine * 0.55).clamp(0.0, 1.0)
        }
        FillTexture::Parchment => {
            let cloud = tile_fbm(u, v, 6, 41);
            let fiber_h = tile_value_noise(u * 12.0, v * 48.0, 48, 73);
            let fiber_v = tile_value_noise(u * 48.0, v * 12.0, 48, 97);
            (cloud * 0.62 + fiber_h * 0.20 + fiber_v * 0.18).clamp(0.0, 1.0)
        }
        FillTexture::Lines => {
            let phase = (py % 6.0) / 6.0;
            let groove = smoothstep(0.0, 0.22, phase) * (1.0 - smoothstep(0.45, 0.72, phase));
            (0.75 - groove * 0.65).clamp(0.0, 1.0)
        }
        FillTexture::Grid => {
            let gx = px % 8.0;
            let gy = py % 8.0;
            let mx = px % 32.0;
            let my = py % 32.0;
            let on_major = mx < 1.35 || my < 1.35;
            let on_minor = gx < 0.95 || gy < 0.95;
            if on_major {
                0.08
            } else if on_minor {
                0.30
            } else {
                0.62
            }
        }
        FillTexture::Wood => {
            let warp = tile_fbm(u, v, 4, 131) * 2.4;
            let rings = ((v * 14.0 + warp) * TAU).sin() * 0.5 + 0.5;
            let fine = tile_value_noise(u * 8.0, v * 64.0, 64, 149);
            (rings * 0.72 + fine * 0.28).clamp(0.0, 1.0)
        }
        FillTexture::Canvas => {
            // Authentic over/under woven linen warp & weft.
            let cell = 8.0;
            let cx = (px / cell).floor() as i32;
            let cy = (py / cell).floor() as i32;
            let lx = (px % cell) / cell;
            let ly = (py % cell) / cell;
            let horiz_over = ((cx + cy) & 1) == 0;
            let warp = (ly * std::f32::consts::PI).sin();
            let weft = (lx * std::f32::consts::PI).sin();
            let ridge = if horiz_over {
                warp * 0.85 + weft * 0.15
            } else {
                weft * 0.85 + warp * 0.15
            };
            let thread_noise = tile_value_noise(u * 32.0, v * 32.0, 32, 163) * 0.15;
            (ridge * 0.85 + thread_noise).clamp(0.0, 1.0)
        }
        FillTexture::Dots => {
            let cell = 12.0;
            let row = (py / cell).floor() as i32;
            let sx = (px + if row & 1 == 1 { cell * 0.5 } else { 0.0 }) % cell;
            let sy = py % cell;
            let dx = sx - cell * 0.5;
            let dy = sy - cell * 0.5;
            let d = (dx * dx + dy * dy).sqrt();
            smoothstep(2.0, 3.2, d)
        }
        FillTexture::Crosshatch => {
            let d1 = (px + py).rem_euclid(10.0);
            let d2 = (px - py).rem_euclid(10.0);
            let l1 = if d1 < 1.2 || d1 > 8.8 {
                0.0_f32
            } else {
                1.0_f32
            };
            let l2 = if d2 < 1.2 || d2 > 8.8 {
                0.0_f32
            } else {
                1.0_f32
            };
            (0.15_f32 + 0.42 * l1 + 0.42 * l2).clamp(0.0, 1.0)
        }
        FillTexture::DiagonalLines => {
            let d = (px + py).rem_euclid(9.0);
            let line = smoothstep(0.4, 1.4, d) * (1.0 - smoothstep(7.6, 8.6, d));
            (0.15 + 0.75 * line).clamp(0.0, 1.0)
        }
        FillTexture::Brick => {
            let bh = 16.0;
            let bw = 32.0;
            let row = (py / bh).floor() as i32;
            let bx_raw = px + if row & 1 == 1 { bw * 0.5 } else { 0.0 };
            let col = (bx_raw / bw).floor() as i32;
            let lx = bx_raw % bw;
            let ly = py % bh;
            let mortar = lx < 2.0 || ly < 2.0;
            if mortar {
                0.12
            } else {
                let tone = hash2i(col.rem_euclid(4), row.rem_euclid(8), 211) * 0.22;
                let bevel = (smoothstep(2.0, 4.0, lx)
                    * smoothstep(2.0, 4.0, ly)
                    * (1.0 - smoothstep(bw - 2.0, bw, lx))
                    * (1.0 - smoothstep(bh - 2.0, bh, ly)))
                    * 0.25;
                (0.50 + tone + bevel).clamp(0.0, 1.0)
            }
        }
        FillTexture::Hexagon => {
            // Seamless rectangularly-tiled honeycomb distance field.
            let sx = 16.0;
            let sy = 16.0;
            let hx = (px / sx) * 2.0;
            let hy = (py / sy) * 2.0;
            let cell_dist = |ax: f32, ay: f32| -> f32 {
                let fx = ax.fract() - 0.5;
                let fy = ay.fract() - 0.5;
                let qx = fx.abs();
                let qy = fy.abs();
                (qx * 0.866_025_4 + qy * 0.5).max(qy)
            };
            let d_a = cell_dist(hx, hy);
            let d_b = cell_dist(hx + 0.5, hy + 0.5);
            let d = d_a.min(d_b);
            // Dark walls near border (d ~ 0.44..0.5), bright cell interior.
            (1.0 - smoothstep(0.36, 0.45, d) * 0.78).clamp(0.0, 1.0)
        }
        FillTexture::Marble => {
            let turb = tile_fbm(u, v, 5, 251);
            let vein = ((u * 4.0 + v * 2.0 + turb * 2.8) * TAU).sin().abs();
            let sharp = vein.powf(0.45);
            (0.18 + sharp * 0.78).clamp(0.0, 1.0)
        }
        FillTexture::Checker => {
            let s = 16.0;
            let cx = (px / s).floor() as i32;
            let cy = (py / s).floor() as i32;
            if (cx + cy) & 1 == 0 { 0.82 } else { 0.18 }
        }
        FillTexture::Sandpaper => {
            let n1 = hash2i(px as i32, py as i32, 307);
            let n2 = hash2i((px as i32) / 2, (py as i32) / 2, 313);
            let grit = (n1 * 0.72 + n2 * 0.28).powf(1.15);
            grit.clamp(0.0, 1.0)
        }
        FillTexture::Burlap => {
            let s = 10.666_667;
            let lx = (px % s) / s;
            let ly = (py % s) / s;
            let cx = (px / s).floor() as i32;
            let cy = (py / s).floor() as i32;
            let thread_x = 1.0 - ((lx - 0.5).abs() * 2.4).clamp(0.0, 1.0);
            let thread_y = 1.0 - ((ly - 0.5).abs() * 2.4).clamp(0.0, 1.0);
            let over = ((cx + cy) & 1) == 0;
            let weave = if over {
                thread_x.max(thread_y * 0.65)
            } else {
                thread_y.max(thread_x * 0.65)
            };
            let rough = tile_value_noise(u * 48.0, v * 48.0, 48, 353) * 0.22;
            (weave * 0.82 + rough).clamp(0.0, 1.0)
        }
        FillTexture::Weave => {
            // Classic 2x2 basket weave.
            let block = 16.0;
            let bx = (px / block).floor() as i32;
            let by = (py / block).floor() as i32;
            let lx = (px % block) / block;
            let ly = (py % block) / block;
            let horiz = ((bx + by) & 1) == 0;
            let ridge = if horiz {
                ((ly * 2.0).fract() * std::f32::consts::PI).sin()
                    * (0.35 + 0.65 * (lx * std::f32::consts::PI).sin())
            } else {
                ((lx * 2.0).fract() * std::f32::consts::PI).sin()
                    * (0.35 + 0.65 * (ly * std::f32::consts::PI).sin())
            };
            (0.14 + ridge * 0.82).clamp(0.0, 1.0)
        }
        FillTexture::Swirl => {
            let a = (u * 2.0 * TAU).sin() + (v * 2.0 * TAU).cos();
            let b = ((u * 4.0 + a * 0.22) * TAU).sin() * ((v * 4.0 - a * 0.22) * TAU).cos();
            (b * 0.5 + 0.5).clamp(0.0, 1.0)
        }
        FillTexture::Fiber => {
            let f1 = tile_value_noise(u * 6.0, v * 64.0, 64, 401);
            let f2 = tile_value_noise(u * 64.0, v * 8.0, 64, 419);
            (f1 * 0.70 + f2 * 0.30).clamp(0.0, 1.0)
        }
        FillTexture::Mezzotint => {
            let base = tile_fbm(u, v, 16, 443);
            let stipple = hash2i(px as i32, py as i32, 461);
            if stipple > base { 0.88 } else { 0.12 }
        }
        FillTexture::Paper => {
            let sheet = tile_fbm(u, v, 8, 503);
            let speckles = hash2i(px as i32, py as i32, 509) * 0.18;
            (sheet * 0.82 + speckles).clamp(0.0, 1.0)
        }
        FillTexture::Plaster => {
            let trow = tile_fbm(u, v, 5, 521);
            let ridge = ((u * 6.0 + trow * 1.8) * TAU).cos() * 0.25 + 0.5;
            (trow * 0.60 + ridge * 0.40).clamp(0.0, 1.0)
        }
        FillTexture::Felt => {
            let soft = tile_fbm(u, v, 12, 541);
            let tuft_a = tile_value_noise(u * 24.0, v * 64.0, 64, 547);
            let tuft_b = tile_value_noise(u * 64.0, v * 24.0, 64, 557);
            (soft * 0.40 + tuft_a * 0.30 + tuft_b * 0.30).clamp(0.0, 1.0)
        }
        FillTexture::Plaid => {
            let bx = (px % 32.0) / 32.0;
            let by = (py % 32.0) / 32.0;
            let sx = if bx < 0.28 || (bx > 0.45 && bx < 0.55) {
                0.28_f32
            } else {
                0.76_f32
            };
            let sy = if by < 0.28 || (by > 0.45 && by < 0.55) {
                0.28_f32
            } else {
                0.76_f32
            };
            ((sx + sy) * 0.5).clamp(0.0, 1.0)
        }
        FillTexture::Argyle => {
            let s = 32.0;
            let fx = (px % s) / s - 0.5;
            let fy = (py % s) / s - 0.5;
            let diamond = fx.abs() + fy.abs();
            let diag1 = (fx - fy).abs();
            let diag2 = (fx + fy).abs();
            if diag1 < 0.045 || diag2 < 0.045 {
                0.92
            } else if diamond < 0.5 {
                0.28
            } else {
                0.68
            }
        }
        FillTexture::Waffle => {
            let s = 12.0;
            let lx = (px % s) / s;
            let ly = (py % s) / s;
            let rim = lx < 0.18 || ly < 0.18 || lx > 0.88 || ly > 0.88;
            if rim {
                0.84
            } else {
                let d = ((lx - 0.53).powi(2) + (ly - 0.53).powi(2)).sqrt();
                (0.16 + d * 0.75).clamp(0.0, 1.0)
            }
        }
        FillTexture::Mesh => {
            let s = 8.0;
            let lx = (px % s) / s - 0.5;
            let ly = (py % s) / s - 0.5;
            let hole = (lx * lx + ly * ly).sqrt();
            smoothstep(0.24, 0.36, hole)
        }
        FillTexture::Onyx => {
            let turb = tile_fbm(u, v, 4, 571);
            let band = ((v * 5.0 + u * 2.0 + turb * 3.2) * TAU).sin() * 0.5 + 0.5;
            (band.powf(1.8) * 0.85 + 0.08).clamp(0.0, 1.0)
        }
        FillTexture::Sand => {
            let dune = tile_value_noise(u * 10.0, v * 10.0, 10, 587);
            let grain = hash2i(px as i32, py as i32, 593);
            (dune * 0.42 + grain * 0.58).clamp(0.0, 1.0)
        }
        FillTexture::Grass => {
            let blade = tile_value_noise(u * 64.0, v * 8.0, 64, 601);
            let clump = tile_fbm(u, v, 8, 607);
            (blade * 0.68 + clump * 0.32).clamp(0.0, 1.0)
        }
        FillTexture::Fur => {
            let strand = tile_value_noise(u * 48.0, v * 12.0, 48, 613);
            let sheen = ((v * 6.0 + strand * 0.8) * TAU).sin() * 0.5 + 0.5;
            (strand * 0.65 + sheen * 0.35).clamp(0.0, 1.0)
        }
        FillTexture::Smoky => {
            let w1 = tile_fbm(u, v, 3, 631);
            let w2 = tile_fbm((u + w1 * 0.35).fract(), (v + w1 * 0.25).fract(), 5, 641);
            w2.clamp(0.0, 1.0)
        }
        FillTexture::Vein => {
            let turb = tile_fbm(u, v, 6, 653);
            let ridge = 1.0 - ((u * 3.0 - v * 3.0 + turb * 2.4) * TAU).sin().abs();
            (0.15 + ridge.powf(3.0) * 0.82).clamp(0.0, 1.0)
        }
        FillTexture::BrushedMetal => {
            let streak = tile_value_noise(u * 4.0, v * 64.0, 64, 673);
            let sheen = ((u * 2.0) * TAU).sin() * 0.14 + 0.5;
            (streak * 0.72 + sheen * 0.28).clamp(0.0, 1.0)
        }
        FillTexture::Scratch => {
            let s1 = tile_value_noise(u * 6.0, v * 64.0, 64, 691);
            let s2 = tile_value_noise(u * 64.0, v * 6.0, 64, 701);
            let cut = if s1 > 0.84 || s2 > 0.86 { 0.94 } else { 0.36 };
            (cut * 0.75 + hash2i(px as i32, py as i32, 709) * 0.25).clamp(0.0, 1.0)
        }
        FillTexture::Oilslick => {
            let w = tile_fbm(u, v, 4, 727);
            let irid = ((w * 6.0 + u * 2.0 + v * 2.0) * TAU).sin() * 0.5 + 0.5;
            (0.18 + irid * 0.78).clamp(0.0, 1.0)
        }
        FillTexture::VerticalLines => {
            let phase = (px % 6.0) / 6.0;
            let groove = smoothstep(0.0, 0.22, phase) * (1.0 - smoothstep(0.45, 0.72, phase));
            (0.75 - groove * 0.65).clamp(0.0, 1.0)
        }
        FillTexture::Hatch => {
            let d = (px - py).rem_euclid(7.0);
            if d < 1.3 { 0.12 } else { 0.78 }
        }
        FillTexture::Stripes => {
            let band = (px % 16.0) / 16.0;
            if band < 0.5 { 0.22 } else { 0.82 }
        }
        FillTexture::Circles => {
            let s = 16.0;
            let lx = (px % s) - s * 0.5;
            let ly = (py % s) - s * 0.5;
            let r = (lx * lx + ly * ly).sqrt();
            let ring = (r - 5.2).abs();
            (0.18 + smoothstep(0.8, 1.8, ring) * 0.68).clamp(0.0, 1.0)
        }
        FillTexture::Confetti => {
            let s = 16.0;
            let cx = (px / s).floor() as i32;
            let cy = (py / s).floor() as i32;
            let jx = (hash2i(cx, cy, 751) - 0.5) * 6.0;
            let jy = (hash2i(cx, cy, 757) - 0.5) * 6.0;
            let lx = (px % s) - s * 0.5 - jx;
            let ly = (py % s) - s * 0.5 - jy;
            if lx.abs() < 3.2 && ly.abs() < 2.2 {
                if hash2i(cx, cy, 761) > 0.5 {
                    0.92
                } else {
                    0.14
                }
            } else {
                0.52
            }
        }
    }
}

/// Applies an object's `FillTexture` to an RGBA pixel in CPU rasterization
/// (`formats.rs`), adapting relief contrast to the underlying fill luminance
/// and honoring Fireworks CS6's `fill_texture_transparent` alpha knockout.
pub fn apply_fill_texture_rgba(base: [u8; 4], obj: &Obj, x: f32, y: f32) -> [u8; 4] {
    if obj.fill_texture == FillTexture::None || obj.fill_texture_amount <= 0.0 || base[3] == 0 {
        return base;
    }
    let intensity = (obj.fill_texture_amount / 100.0).clamp(0.0, 1.0);
    let scale_factor = (obj.fill_texture_scale.clamp(10.0, 400.0)) / 100.0;
    let (cx, cy) = if obj.fill_texture_local {
        obj.bounds()
            .map(|(lo, hi)| ((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5))
            .unwrap_or((0.0, 0.0))
    } else {
        (0.0, 0.0)
    };
    let dx = (x - cx) / scale_factor;
    let dy = (y - cy) / scale_factor;
    let (sx, sy) = if obj.fill_texture_angle.abs() > 1e-4 {
        let (sin_a, cos_a) = (-obj.fill_texture_angle.to_radians()).sin_cos();
        (dx * cos_a - dy * sin_a, dx * sin_a + dy * cos_a)
    } else {
        (dx, dy)
    };
    let h = sample_fill_texture(obj.fill_texture, sx, sy);
    if obj.fill_texture_transparent {
        let keep = (1.0 - intensity * (1.0 - h)).clamp(0.0, 1.0);
        let out_a = (base[3] as f32 * keep).round().clamp(0.0, 255.0) as u8;
        return [base[0], base[1], base[2], out_a];
    }
    // Adaptive relief contrast: dark fills get lifted highlights, light fills
    // get crisp engraved shadows, midtones get balanced dual-tone relief.
    let r = base[0] as f32;
    let g = base[1] as f32;
    let b = base[2] as f32;
    let luma = (0.299 * r + 0.587 * g + 0.114 * b) / 255.0;
    let signed = (h - 0.5) * 2.0; // -1.0..=1.0
    let delta = if luma < 0.35 {
        // Dark surface: emphasize highlights so texture remains legible.
        (h * 0.85 - 0.15) * 115.0 * intensity
    } else if luma > 0.72 {
        // Light surface: emphasize shadows.
        (h - 0.85) * 115.0 * intensity
    } else {
        signed * 92.0 * intensity
    };
    [
        (r + delta).round().clamp(0.0, 255.0) as u8,
        (g + delta).round().clamp(0.0, 255.0) as u8,
        (b + delta).round().clamp(0.0, 255.0) as u8,
        base[3],
    ]
}

/// Builds a seamless `128x128` RGBA overlay tile for GPU-accelerated UV-mapped
/// rendering over any triangulated vector shape in `canvas.rs`.
pub fn build_texture_tile(
    tex: FillTexture,
    amount: f32,
    transparent: bool,
    dark_fill: bool,
) -> ColorImage {
    let intensity = (amount / 100.0).clamp(0.0, 1.0);
    let mut pixels = Vec::with_capacity(TEXTURE_TILE_SIZE * TEXTURE_TILE_SIZE);
    for yi in 0..TEXTURE_TILE_SIZE {
        for xi in 0..TEXTURE_TILE_SIZE {
            let h = sample_fill_texture(tex, xi as f32, yi as f32);
            let col = if transparent {
                // Visual preview of transparent knockout on canvas: subtle bright/dark
                // cutout modulation proportional to `(1.0 - h)`.
                let cut = ((1.0 - h) * intensity * 145.0).round().clamp(0.0, 255.0) as u8;
                let tone = if dark_fill { 220 } else { 32 };
                Color32::from_rgba_unmultiplied(tone, tone, tone, cut)
            } else if dark_fill {
                // On dark fills, paint luminous embossed highlights + subtle shadow.
                if h >= 0.42 {
                    let a = (((h - 0.42) / 0.58) * intensity * 135.0)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    Color32::from_rgba_unmultiplied(245, 245, 250, a)
                } else {
                    let a = (((0.42 - h) / 0.42) * intensity * 70.0)
                        .round()
                        .clamp(0.0, 255.0) as u8;
                    Color32::from_rgba_unmultiplied(8, 8, 12, a)
                }
            } else if h >= 0.5 {
                let a = (((h - 0.5) * 2.0) * intensity * 95.0)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                Color32::from_rgba_unmultiplied(252, 252, 255, a)
            } else {
                let a = (((0.5 - h) * 2.0) * intensity * 135.0)
                    .round()
                    .clamp(0.0, 255.0) as u8;
                Color32::from_rgba_unmultiplied(16, 18, 24, a)
            };
            pixels.push(col);
        }
    }
    ColorImage::new([TEXTURE_TILE_SIZE, TEXTURE_TILE_SIZE], pixels)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::doc::{Obj, Shape};
    use eframe::egui::Vec2;

    #[test]
    fn every_fill_texture_produces_distinct_non_constant_heightfield() {
        for tex in FillTexture::ALL {
            if tex == FillTexture::None {
                continue;
            }
            let mut min_v = 1.0_f32;
            let mut max_v = 0.0_f32;
            for y in 0..32 {
                for x in 0..32 {
                    let h = sample_fill_texture(tex, x as f32 * 2.0, y as f32 * 2.0);
                    assert!(
                        (0.0..=1.0).contains(&h),
                        "{tex:?} produced out-of-range height {h}"
                    );
                    min_v = min_v.min(h);
                    max_v = max_v.max(h);
                }
            }
            assert!(
                max_v - min_v > 0.15,
                "{tex:?} should have visible contrast (got {min_v}..={max_v})"
            );
        }
    }

    #[test]
    fn transparent_texture_modulates_alpha_and_adapts_on_dark_fills() {
        let mut obj = Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(64.0, 64.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(18, 20, 28)),
            None,
        );
        obj.fill_texture = FillTexture::Checker;
        obj.fill_texture_amount = 100.0;
        obj.fill_texture_transparent = false;

        // Dark fill should get visibly lifted on the bright checker tile (4,4)
        let dark_lifted = apply_fill_texture_rgba([18, 20, 28, 255], &obj, 4.0, 4.0);
        assert!(
            dark_lifted[0] > 40,
            "Adaptive texture must remain visible on dark fills, got {dark_lifted:?}"
        );

        // Transparent mode must reduce alpha on dark checker tile (20,4)
        obj.fill_texture_transparent = true;
        let trans_px = apply_fill_texture_rgba([200, 200, 200, 255], &obj, 20.0, 4.0);
        assert!(
            trans_px[3] < 120,
            "Transparent texture must knock out alpha on recessed pixels, got {trans_px:?}"
        );
    }

    #[test]
    fn fill_texture_angle_rotates_sample_orientation() {
        let mut obj = Obj::new(
            Shape::Rect {
                min: Vec2::ZERO,
                max: Vec2::new(64.0, 64.0),
                corner_radius: 0.0,
                filled: true,
            },
            Some(Color32::from_rgb(120, 120, 120)),
            None,
        );
        obj.fill_texture = FillTexture::Lines;
        obj.fill_texture_amount = 100.0;
        obj.fill_texture_angle = 0.0;
        let base_a = apply_fill_texture_rgba([120, 120, 120, 255], &obj, 10.0, 20.0);
        let base_b = apply_fill_texture_rgba([120, 120, 120, 255], &obj, 10.0, 22.0);
        assert_ne!(
            base_a, base_b,
            "horizontal Lines must vary vertically at 0°"
        );

        // Rotate 90°: horizontal lines become vertical lines, so sampling along X varies.
        obj.fill_texture_angle = 90.0;
        let rot_a = apply_fill_texture_rgba([120, 120, 120, 255], &obj, 20.0, 10.0);
        let rot_b = apply_fill_texture_rgba([120, 120, 120, 255], &obj, 22.0, 10.0);
        assert_ne!(rot_a, rot_b, "Lines rotated 90° must vary horizontally");
    }
}
