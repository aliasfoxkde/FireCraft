//! Rasterization: document rendering, blending modes, and pixel-level drawing.

use super::*;
use crate::doc::{Obj, Shape};

pub fn rasterize(doc: &Document) -> image::RgbaImage {
    let page = doc.page();
    let w = page.width.max(1.0) as u32;
    let h = page.height.max(1.0) as u32;
    let bg = if page.transparent_bg {
        image::Rgba::<u8>([0, 0, 0, 0])
    } else {
        image::Rgba::<u8>(page.bg_color.to_srgba_unmultiplied())
    };
    let mut img = image::RgbaImage::from_pixel(w, h, bg);
    for (li, layer) in page.layers.iter().enumerate() {
        if !crate::doc::layer_effective_visible(&page.layers, li) || layer.is_web_layer {
            continue;
        }
        for obj in &layer.objects {
            if !obj.visible {
                continue;
            }
            let combined_alpha =
                ((layer.opacity * obj.opacity).clamp(0.0, 1.0) * 255.0).round() as u8;
            let eff_mode = if obj.blend_mode != crate::doc::BlendMode::Normal {
                obj.blend_mode
            } else {
                layer.blend_mode
            };
            let has_pixel_effect = obj
                .effects
                .iter()
                .any(|e| e.is_enabled() && e.is_pixel_kernel());
            if eff_mode == crate::doc::BlendMode::Normal && !has_pixel_effect {
                draw_obj(&mut img, obj, combined_alpha, &doc.symbols);
            } else {
                let mut temp = image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]));
                let tw = temp.width();
                draw_obj(&mut temp, obj, combined_alpha, &doc.symbols);
                if has_pixel_effect {
                    let mut buf = temp.into_raw();
                    LiveEffect::apply_pixel_effects(&mut buf, tw, &obj.effects);
                    temp = image::RgbaImage::from_raw(w, h, buf).unwrap_or_else(|| {
                        image::RgbaImage::from_pixel(w, h, image::Rgba([0, 0, 0, 0]))
                    });
                }
                for (dst, src) in img.pixels_mut().zip(temp.pixels()) {
                    if src[3] == 0 {
                        continue;
                    }
                    *dst = blend_with_mode(*dst, *src, eff_mode);
                }
            }
        }
    }
    img
}

fn rgb_lum(c: [f32; 3]) -> f32 {
    0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2]
}

fn rgb_sat(c: [f32; 3]) -> f32 {
    c[0].max(c[1]).max(c[2]) - c[0].min(c[1]).min(c[2])
}

fn clip_color(mut c: [f32; 3]) -> [f32; 3] {
    let l = rgb_lum(c);
    let n = c[0].min(c[1]).min(c[2]);
    let x = c[0].max(c[1]).max(c[2]);
    if n < 0.0 {
        let denom = (l - n).max(1e-6);
        for ch in &mut c {
            *ch = l + ((*ch - l) * l) / denom;
        }
    }
    if x > 1.0 {
        let denom = (x - l).max(1e-6);
        for ch in &mut c {
            *ch = l + ((*ch - l) * (1.0 - l)) / denom;
        }
    }
    [
        c[0].clamp(0.0, 1.0),
        c[1].clamp(0.0, 1.0),
        c[2].clamp(0.0, 1.0),
    ]
}

fn set_lum(c: [f32; 3], l: f32) -> [f32; 3] {
    let d = l - rgb_lum(c);
    clip_color([c[0] + d, c[1] + d, c[2] + d])
}

fn set_sat(c: [f32; 3], s: f32) -> [f32; 3] {
    let mut idx = [0usize, 1, 2];
    idx.sort_by(|&a, &b| c[a].total_cmp(&c[b]));
    let (min_i, mid_i, max_i) = (idx[0], idx[1], idx[2]);
    let mut out = [0.0; 3];
    if c[max_i] > c[min_i] {
        out[mid_i] = ((c[mid_i] - c[min_i]) * s) / (c[max_i] - c[min_i]);
        out[max_i] = s;
    }
    out
}

pub fn blend_channel(d: f32, s: f32, mode: crate::doc::BlendMode) -> f32 {
    use crate::doc::BlendMode;
    match mode {
        BlendMode::Normal | BlendMode::Dissolve => s,
        BlendMode::Average => (d + s) * 0.5,
        BlendMode::Darken => d.min(s),
        BlendMode::Multiply => d * s,
        BlendMode::ColorBurn => {
            if s <= 1e-5 {
                0.0
            } else {
                (1.0 - (1.0 - d) / s).clamp(0.0, 1.0)
            }
        }
        BlendMode::InverseColorBurn => {
            if d <= 1e-5 {
                0.0
            } else {
                (1.0 - (1.0 - s) / d).clamp(0.0, 1.0)
            }
        }
        BlendMode::SoftBurn => {
            if d + s < 1.0 {
                if s >= 1.0 - 1e-5 {
                    1.0
                } else {
                    (0.5 * d / (1.0 - s)).clamp(0.0, 1.0)
                }
            } else if d <= 1e-5 {
                0.0
            } else {
                (1.0 - 0.5 * (1.0 - s) / d).clamp(0.0, 1.0)
            }
        }
        BlendMode::LinearBurn => (d + s - 1.0).clamp(0.0, 1.0),
        BlendMode::Lighten => d.max(s),
        BlendMode::Screen => 1.0 - (1.0 - d) * (1.0 - s),
        BlendMode::ColorDodge => {
            if s >= 1.0 - 1e-5 {
                1.0
            } else {
                (d / (1.0 - s)).clamp(0.0, 1.0)
            }
        }
        BlendMode::InverseColorDodge => {
            if d >= 1.0 - 1e-5 {
                1.0
            } else {
                (s / (1.0 - d)).clamp(0.0, 1.0)
            }
        }
        BlendMode::SoftDodge => {
            if d + s < 1.0 {
                if d >= 1.0 - 1e-5 {
                    1.0
                } else {
                    (0.5 * s / (1.0 - d)).clamp(0.0, 1.0)
                }
            } else if s <= 1e-5 {
                0.0
            } else {
                (1.0 - 0.5 * (1.0 - d) / s).clamp(0.0, 1.0)
            }
        }
        BlendMode::LinearDodge => (d + s).clamp(0.0, 1.0),
        BlendMode::Overlay => {
            if d < 0.5 {
                2.0 * d * s
            } else {
                1.0 - 2.0 * (1.0 - d) * (1.0 - s)
            }
        }
        BlendMode::SoftLight => (1.0 - 2.0 * s) * d * d + 2.0 * s * d,
        BlendMode::FuzzyLight => {
            if s < 0.5 {
                (d + 2.0 * s - 1.0).clamp(0.0, 1.0) * 0.5 + d * 0.5
            } else {
                (d + 2.0 * (s - 0.5)).clamp(0.0, 1.0) * 0.5 + d * 0.5
            }
        }
        BlendMode::HardLight => {
            if s < 0.5 {
                2.0 * d * s
            } else {
                1.0 - 2.0 * (1.0 - d) * (1.0 - s)
            }
        }
        BlendMode::VividLight => {
            if s < 0.5 {
                blend_channel(d, (2.0 * s).clamp(0.0, 1.0), BlendMode::ColorBurn)
            } else {
                blend_channel(d, (2.0 * (s - 0.5)).clamp(0.0, 1.0), BlendMode::ColorDodge)
            }
        }
        BlendMode::LinearLight => (d + 2.0 * s - 1.0).clamp(0.0, 1.0),
        BlendMode::PinLight => {
            if s < 0.5 {
                d.min(2.0 * s)
            } else {
                d.max(2.0 * (s - 0.5))
            }
        }
        BlendMode::HardMix => {
            if d + s >= 1.0 {
                1.0
            } else {
                0.0
            }
        }
        BlendMode::Difference => (d - s).abs(),
        BlendMode::Exclusion => d + s - 2.0 * d * s,
        BlendMode::Negation => 1.0 - (1.0 - d - s).abs(),
        BlendMode::Hue | BlendMode::Saturation | BlendMode::Color | BlendMode::Luminosity => s,
    }
}

pub fn blend_with_mode(
    dst: image::Rgba<u8>,
    src: image::Rgba<u8>,
    mode: crate::doc::BlendMode,
) -> image::Rgba<u8> {
    use crate::doc::BlendMode;
    let sa = src[3] as f32 / 255.0;
    let da = dst[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return image::Rgba([0, 0, 0, 0]);
    }
    let d_rgb = [
        dst[0] as f32 / 255.0,
        dst[1] as f32 / 255.0,
        dst[2] as f32 / 255.0,
    ];
    let s_rgb = [
        src[0] as f32 / 255.0,
        src[1] as f32 / 255.0,
        src[2] as f32 / 255.0,
    ];
    let b_rgb = match mode {
        BlendMode::Hue => set_lum(set_sat(s_rgb, rgb_sat(d_rgb)), rgb_lum(d_rgb)),
        BlendMode::Saturation => set_lum(set_sat(d_rgb, rgb_sat(s_rgb)), rgb_lum(d_rgb)),
        BlendMode::Color => set_lum(s_rgb, rgb_lum(d_rgb)),
        BlendMode::Luminosity => set_lum(d_rgb, rgb_lum(s_rgb)),
        _ => [
            blend_channel(d_rgb[0], s_rgb[0], mode),
            blend_channel(d_rgb[1], s_rgb[1], mode),
            blend_channel(d_rgb[2], s_rgb[2], mode),
        ],
    };
    let compose = |i: usize| -> u8 {
        let blended = (1.0 - da) * s_rgb[i] + da * b_rgb[i];
        let comp = ((sa * blended + da * (1.0 - sa) * d_rgb[i]) / out_a).clamp(0.0, 1.0);
        (comp * 255.0).round() as u8
    };
    image::Rgba([
        compose(0),
        compose(1),
        compose(2),
        (out_a * 255.0).round().clamp(0.0, 255.0) as u8,
    ])
}

pub fn draw_obj(img: &mut image::RgbaImage, obj: &Obj, alpha: u8, symbols: &[SymbolDef]) {
    draw_obj_depth(img, obj, alpha, symbols, None, 0);
}

pub fn draw_obj_depth(
    img: &mut image::RgbaImage,
    obj: &Obj,
    alpha: u8,
    symbols: &[SymbolDef],
    font_bytes: Option<&[u8]>,
    depth: usize,
) {
    if alpha == 0 {
        return;
    }
    raster_effects::render_drop_shadows(img, obj, alpha, symbols, depth);
    draw_obj_content(img, obj, alpha, symbols, font_bytes, depth);
}

pub fn draw_obj_content(
    img: &mut image::RgbaImage,
    obj: &Obj,
    alpha: u8,
    symbols: &[SymbolDef],
    font_bytes: Option<&[u8]>,
    depth: usize,
) {
    let to_px = |p: Vec2| -> (i32, i32) { (p.x.round() as i32, p.y.round() as i32) };
    let gradient_color = |gradient: &GradientFill, x: f32, y: f32| {
        let normalized = obj.bounds().map_or(Vec2::splat(0.5), |(lo, hi)| {
            Vec2::new(
                (x - lo.x) / (hi.x - lo.x).abs().max(1.0),
                (y - lo.y) / (hi.y - lo.y).abs().max(1.0),
            )
        });
        let c = gradient.sample(normalized);
        let [r, g, b, ca] = c.to_srgba_unmultiplied();
        let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
        image::Rgba::<u8>([r, g, b, out_a])
    };
    let fill_pixel_at = |x: i32, y: i32| -> image::Rgba<u8> {
        let base = match obj.gradient.as_ref() {
            Some(g) => gradient_color(g, x as f32, y as f32).0,
            None => obj
                .fill
                .map(|c| {
                    let c = crate::doc::adjust_color_for_effects(c, &obj.effects);
                    let [r, g, b, fa] = c.to_srgba_unmultiplied();
                    let out_a = ((fa as f32 / 255.0) * alpha as f32).round() as u8;
                    [r, g, b, out_a]
                })
                .unwrap_or([0, 0, 0, 0]),
        };
        image::Rgba(crate::textures::apply_fill_texture_rgba(
            base, obj, x as f32, y as f32,
        ))
    };
    match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let (x0, y0) = to_px(*min);
            let (x1, y1) = to_px(*max);
            let lo_x = x0.min(x1);
            let lo_y = y0.min(y1);
            let hi_x = x0.max(x1);
            let hi_y = y0.max(y1);
            let w = (hi_x - lo_x).max(0) as f32;
            let h = (hi_y - lo_y).max(0) as f32;
            let r = corner_radius.clamp(0.0, w.min(h) * 0.5);
            for y in lo_y.max(0)..=hi_y.min(img.height() as i32 - 1) {
                for x in lo_x.max(0)..=hi_x.min(img.width() as i32 - 1) {
                    if r > 0.5 {
                        let dx = (lo_x as f32 + r - x as f32)
                            .max(x as f32 - (hi_x as f32 - r))
                            .max(0.0);
                        let dy = (lo_y as f32 + r - y as f32)
                            .max(y as f32 - (hi_y as f32 - r))
                            .max(0.0);
                        if dx * dx + dy * dy > r * r {
                            continue;
                        }
                    }
                    let color = fill_pixel_at(x, y);
                    let old = img.get_pixel(x as u32, y as u32);
                    img.put_pixel(x as u32, y as u32, blend(*old, color));
                }
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let (cx, cy) = to_px(*center);
            let rx = radius.x.abs().max(1.0);
            let ry = radius.y.abs().max(1.0);
            for y in (cy - ry as i32).max(0)..=(cy + ry as i32).min(img.height() as i32 - 1) {
                for x in (cx - rx as i32).max(0)..=(cx + rx as i32).min(img.width() as i32 - 1) {
                    let dx = (x as f32 - cx as f32) / rx;
                    let dy = (y as f32 - cy as f32) / ry;
                    if dx * dx + dy * dy <= 1.0 {
                        let color = fill_pixel_at(x, y);
                        let old = img.get_pixel(x as u32, y as u32);
                        img.put_pixel(x as u32, y as u32, blend(*old, color));
                    }
                }
            }
        }
        Shape::Line { a, b } => {
            if let Some(c) = obj.stroke.or(obj.fill) {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
                draw_line_px(img, to_px(*a), to_px(*b), color);
            }
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts = Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
            if obj.gradient.is_some() || obj.fill.is_some() {
                raster_shapes::fill_simple_polygon(img, &pts, fill_pixel_at);
            }
            if let Some(c) = obj.stroke {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
                for i in 0..pts.len() {
                    draw_line_px(img, to_px(pts[i]), to_px(pts[(i + 1) % pts.len()]), color);
                }
            }
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            let path_points = crate::geometry::flatten_path(points, handles, *closed, 0.25);
            if *closed && (obj.gradient.is_some() || obj.fill.is_some()) {
                if obj.path_holes.is_empty() {
                    raster_shapes::fill_simple_polygon(img, &path_points, fill_pixel_at);
                } else {
                    raster_shapes::fill_polygon_with_holes(
                        img,
                        &path_points,
                        &obj.path_holes,
                        fill_pixel_at,
                    );
                }
            }
            if let Some(c) = obj.stroke {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
                for w in path_points.windows(2) {
                    draw_line_px(img, to_px(w[0]), to_px(w[1]), color);
                }
                if *closed && path_points.len() > 2 {
                    draw_line_px(
                        img,
                        to_px(path_points[path_points.len() - 1]),
                        to_px(path_points[0]),
                        color,
                    );
                }
                for hole in &obj.path_holes {
                    if hole.len() > 2 {
                        for i in 0..hole.len() {
                            draw_line_px(
                                img,
                                to_px(hole[i]),
                                to_px(hole[(i + 1) % hole.len()]),
                                color,
                            );
                        }
                    }
                }
            }
        }
        Shape::Text { at, text, size, .. } => {
            if let Some(c) = obj.fill {
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
                let (bx, by) = to_px(*at);

                // Try real font rendering if font bytes are available.
                // Skip for rotated or text-on-path objects: the outline path does not
                // apply those transforms, so the bitmap fallback (which does) is used.
                let has_rotation = obj.rotation_rad.abs() > 1e-6;
                let has_text_on_path = obj
                    .effects
                    .iter()
                    .any(|e| matches!(e, LiveEffect::TextOnPath { enabled: true, .. }));
                if let Some(fb) = font_bytes
                    && !has_rotation
                    && !has_text_on_path
                    && let Some(outline_shape) = crate::text_outline::text_to_outline_group(obj, fb)
                {
                    let outline_obj = Obj::new(outline_shape, obj.fill, None);
                    draw_obj_content(img, &outline_obj, alpha, symbols, None, depth + 1);
                    return;
                }

                // Fallback to bitmap font.
                let px_scale = (size / 7.0).max(1.0);
                let adv = (6.0 * px_scale).round() as i32;
                let top_y = by - (7.0 * px_scale).round() as i32;
                let placements: Vec<(Vec2, f32)> = obj
                    .effects
                    .iter()
                    .find_map(|effect| match effect {
                        LiveEffect::TextOnPath {
                            points,
                            offset,
                            orientation: _,
                            enabled: true,
                        } => Some((points, *offset)),
                        _ => None,
                    })
                    .map(|(points, offset)| {
                        let pixel_path: Vec<Vec2> = points
                            .iter()
                            .map(|point| {
                                let (x, y) = to_px(*point);
                                Vec2::new(x as f32, y as f32)
                            })
                            .collect();
                        let advances = vec![adv as f32; text.chars().count()];
                        crate::text_on_path::glyph_placements(&pixel_path, &advances, offset)
                    })
                    .unwrap_or_default();
                let text_rot = if obj.rotation_rad.abs() > 1e-6 {
                    let (cx, cy) = obj
                        .unrotated_bounds()
                        .map(|(lo, hi)| ((lo.x + hi.x) * 0.5, (lo.y + hi.y) * 0.5))
                        .unwrap_or((bx as f32, by as f32));
                    let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                    Some((cx, cy, sin_a, cos_a))
                } else {
                    None
                };
                for (ci, ch) in text.chars().enumerate() {
                    let rows = glyph_5x7(ch);
                    if let Some((origin, angle)) = placements.get(ci) {
                        // Rotate the glyph cell around its baseline origin by
                        // inverse-mapping each destination pixel.
                        let (sin, cos) = angle.sin_cos();
                        let glyph_w = 5.0 * px_scale;
                        let glyph_h = 7.0 * px_scale;
                        let reach =
                            (glyph_w * glyph_w + glyph_h * glyph_h).sqrt().ceil() as i32 + 1;
                        let ox = origin.x.round() as i32;
                        let oy = origin.y.round() as i32;
                        for dy in -reach..=reach {
                            for dx in -reach..=reach {
                                let local_x = dx as f32 * cos + dy as f32 * sin;
                                let local_y = -dx as f32 * sin + dy as f32 * cos;
                                if !(0.0..glyph_w).contains(&local_x)
                                    || !(-glyph_h..0.0).contains(&local_y)
                                {
                                    continue;
                                }
                                let gx = (local_x / px_scale) as usize;
                                let gy = ((-local_y) / px_scale) as usize;
                                if gx >= 5 || gy >= 7 || (rows[gy] >> (4 - gx)) & 1 == 0 {
                                    continue;
                                }
                                let px = ox + dx;
                                let py = oy + dy;
                                if px >= 0
                                    && py >= 0
                                    && px < img.width() as i32
                                    && py < img.height() as i32
                                {
                                    let old = img.get_pixel(px as u32, py as u32);
                                    img.put_pixel(px as u32, py as u32, blend(*old, color));
                                }
                            }
                        }
                        continue;
                    }
                    let gx0 = bx + ci as i32 * adv;
                    if let Some((cx, cy, sin_a, cos_a)) = text_rot {
                        let glyph_w = 5.0 * px_scale;
                        let glyph_h = 7.0 * px_scale;
                        let f_x0 = gx0 as f32;
                        let f_y0 = top_y as f32;
                        let corners = [
                            (f_x0, f_y0),
                            (f_x0 + glyph_w, f_y0),
                            (f_x0 + glyph_w, f_y0 + glyph_h),
                            (f_x0, f_y0 + glyph_h),
                        ];
                        let mut min_dx = f32::INFINITY;
                        let mut max_dx = f32::NEG_INFINITY;
                        let mut min_dy = f32::INFINITY;
                        let mut max_dy = f32::NEG_INFINITY;
                        for (sx, sy) in corners {
                            let vx = sx - cx;
                            let vy = sy - cy;
                            let rx = cx + vx * cos_a - vy * sin_a;
                            let ry = cy + vx * sin_a + vy * cos_a;
                            min_dx = min_dx.min(rx);
                            max_dx = max_dx.max(rx);
                            min_dy = min_dy.min(ry);
                            max_dy = max_dy.max(ry);
                        }
                        let x_start = (min_dx.floor() as i32).max(0);
                        let x_end = (max_dx.ceil() as i32).min(img.width() as i32 - 1);
                        let y_start = (min_dy.floor() as i32).max(0);
                        let y_end = (max_dy.ceil() as i32).min(img.height() as i32 - 1);
                        for dy in y_start..=y_end {
                            for dx in x_start..=x_end {
                                let vx = dx as f32 + 0.5 - cx;
                                let vy = dy as f32 + 0.5 - cy;
                                let sx = cx + vx * cos_a + vy * sin_a - f_x0;
                                let sy = cy - vx * sin_a + vy * cos_a - f_y0;
                                if !(0.0..glyph_w).contains(&sx) || !(0.0..glyph_h).contains(&sy) {
                                    continue;
                                }
                                let gx = (sx / px_scale) as usize;
                                let gy = (sy / px_scale) as usize;
                                if gx < 5 && gy < 7 && (rows[gy] >> (4 - gx)) & 1 == 1 {
                                    let old = img.get_pixel(dx as u32, dy as u32);
                                    img.put_pixel(dx as u32, dy as u32, blend(*old, color));
                                }
                            }
                        }
                    } else {
                        for (ry, row_bits) in rows.iter().enumerate() {
                            for rx in 0..5 {
                                if (row_bits >> (4 - rx)) & 1 == 1 {
                                    let x0 = gx0 + (rx as f32 * px_scale).floor() as i32;
                                    let y0 = top_y + (ry as f32 * px_scale).floor() as i32;
                                    let x1 = gx0 + ((rx + 1) as f32 * px_scale).ceil() as i32;
                                    let y1 = top_y + ((ry + 1) as f32 * px_scale).ceil() as i32;
                                    for py in y0..y1 {
                                        for px in x0..x1 {
                                            if px >= 0
                                                && py >= 0
                                                && px < img.width() as i32
                                                && py < img.height() as i32
                                            {
                                                let old = img.get_pixel(px as u32, py as u32);
                                                img.put_pixel(
                                                    px as u32,
                                                    py as u32,
                                                    blend(*old, color),
                                                );
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        Shape::Gradient {
            min, max, from, to, ..
        } => {
            let (x0, y0) = to_px(*min);
            let (x1, y1) = to_px(*max);
            let lo_x = x0.min(x1);
            let hi_x = x0.max(x1);
            let lo_y = y0.min(y1);
            let hi_y = y0.max(y1);
            let span = (hi_y - lo_y).max(1);
            for y in lo_y.max(0)..=hi_y.min(img.height() as i32 - 1) {
                let t = ((y - lo_y) as f32 / span as f32).clamp(0.0, 1.0);
                let c = from.lerp_to_gamma(*to, t);
                let [r, g, bl, ca] = c.to_srgba_unmultiplied();
                let out_a = ((ca as f32 / 255.0) * alpha as f32).round() as u8;
                let color = image::Rgba::<u8>([r, g, bl, out_a]);
                for x in lo_x.max(0)..=hi_x.min(img.width() as i32 - 1) {
                    let old = img.get_pixel(x as u32, y as u32);
                    img.put_pixel(x as u32, y as u32, blend(*old, color));
                }
            }
        }
        Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } => {
            let source_size = if pixel_size.x >= 1.0 && pixel_size.y >= 1.0 {
                *pixel_size
            } else {
                *size
            };
            let src = image::RgbaImage::from_raw(
                source_size.x.max(1.0) as u32,
                source_size.y.max(1.0) as u32,
                pixels.to_vec(),
            )
            .unwrap_or_else(|| image::RgbaImage::new(1, 1));
            let display_size = (
                size.x.max(1.0).round() as u32,
                size.y.max(1.0).round() as u32,
            );
            let rendered = if src.dimensions() == display_size {
                src
            } else if let Some(insets) = obj.nine_slice {
                // Stretch edges and centre while keeping the corners at their
                // source resolution, matching the canvas preview.
                let mut out = image::RgbaImage::new(display_size.0, display_size.1);
                let (sx, sy) = Obj::nine_slice_splits(source_size, insets);
                let (dx, dy) = Obj::nine_slice_splits(*size, insets);
                for j in 0..3 {
                    for i in 0..3 {
                        let sx0 = (sx[i] * src.width() as f32).round() as u32;
                        let sx1 = (sx[i + 1] * src.width() as f32).round() as u32;
                        let sy0 = (sy[j] * src.height() as f32).round() as u32;
                        let sy1 = (sy[j + 1] * src.height() as f32).round() as u32;
                        let part = image::imageops::crop_imm(
                            &src,
                            sx0,
                            sy0,
                            (sx1 - sx0).max(1),
                            (sy1 - sy0).max(1),
                        )
                        .to_image();
                        let dw =
                            (((dx[i + 1] - dx[i]) * display_size.0 as f32).round() as u32).max(1);
                        let dh =
                            (((dy[j + 1] - dy[j]) * display_size.1 as f32).round() as u32).max(1);
                        let resized = image::imageops::resize(
                            &part,
                            dw,
                            dh,
                            image::imageops::FilterType::Triangle,
                        );
                        let ox = (dx[i] * display_size.0 as f32).round() as i64;
                        let oy = (dy[j] * display_size.1 as f32).round() as i64;
                        image::imageops::overlay(&mut out, &resized, ox, oy);
                    }
                }
                out
            } else {
                image::imageops::resize(
                    &src,
                    display_size.0,
                    display_size.1,
                    image::imageops::FilterType::Triangle,
                )
            };
            if obj.rotation_rad.abs() > 1e-6 {
                let cx = at.x + size.x * 0.5;
                let cy = at.y + size.y * 0.5;
                let (sin_a, cos_a) = (-obj.rotation_rad).sin_cos();
                let (lo, hi) = obj.bounds().unwrap_or((*at, *at + *size));
                let x0 = lo.x.floor() as i32;
                let y0 = lo.y.floor() as i32;
                let x1 = hi.x.ceil() as i32;
                let y1 = hi.y.ceil() as i32;
                let rw = rendered.width() as i32;
                let rh = rendered.height() as i32;
                for py in y0..=y1 {
                    if py < 0 || py >= img.height() as i32 {
                        continue;
                    }
                    for px in x0..=x1 {
                        if px < 0 || px >= img.width() as i32 {
                            continue;
                        }
                        let dx = (px as f32 + 0.5) - cx;
                        let dy = (py as f32 + 0.5) - cy;
                        let sx = (cx + dx * cos_a - dy * sin_a - at.x).floor() as i32;
                        let sy = (cy + dx * sin_a + dy * cos_a - at.y).floor() as i32;
                        if sx >= 0 && sx < rw && sy >= 0 && sy < rh {
                            let mut p = *rendered.get_pixel(sx as u32, sy as u32);
                            p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                            let old = img.get_pixel(px as u32, py as u32);
                            img.put_pixel(px as u32, py as u32, blend(*old, p));
                        }
                    }
                }
            } else {
                let (ox, oy) = to_px(*at);
                for y in 0..rendered.height() as i32 {
                    for x in 0..rendered.width() as i32 {
                        let px = ox + x;
                        let py = oy + y;
                        if px >= 0 && py >= 0 && px < img.width() as i32 && py < img.height() as i32
                        {
                            let mut p = *rendered.get_pixel(x as u32, y as u32);
                            p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                            let old = img.get_pixel(px as u32, py as u32);
                            img.put_pixel(px as u32, py as u32, blend(*old, p));
                        }
                    }
                }
            }
        }
        Shape::Slice { .. } => {}
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
            size,
        } => {
            // Expand the definition: rasterize it in local space, then
            // composite scaled into the instance rect (doc coords = pixels).
            // Depth-capped so self-referential symbols terminate.
            if depth < 4
                && let Some(def) = symbols.iter().find(|d| &d.id == symbol_id)
                && let Some((lo, hi)) = crate::app::symbol_union_bounds(&def.objects)
                && hi.x > lo.x
                && hi.y > lo.y
            {
                let src =
                    rasterize_selection_inner(&def.objects, lo, hi, symbols, font_bytes, depth + 1);
                let (x0, y0) = to_px(*at);
                let x1 = x0 + (size.x * scale.x).round() as i32;
                let y1 = y0 + (size.y * scale.y).round() as i32;
                let (rx0, ry0) = (x0.min(x1), y0.min(y1));
                let (rx1, ry1) = (x0.max(x1), y0.max(y1));
                for py in ry0..ry1 {
                    if py < 0 || py >= img.height() as i32 {
                        continue;
                    }
                    for px in rx0..rx1 {
                        if px < 0 || px >= img.width() as i32 {
                            continue;
                        }
                        let u = (px - rx0) as f32 / (rx1 - rx0).max(1) as f32;
                        let v = (py - ry0) as f32 / (ry1 - ry0).max(1) as f32;
                        let sx = (u * src.width() as f32) as u32;
                        let sy = (v * src.height() as f32) as u32;
                        if sx >= src.width() || sy >= src.height() {
                            continue;
                        }
                        let mut p = *src.get_pixel(sx, sy);
                        p.0[3] = (p.0[3] as f32 * alpha as f32 / 255.0) as u8;
                        let old = img.get_pixel(px as u32, py as u32);
                        img.put_pixel(px as u32, py as u32, blend(*old, p));
                    }
                }
            }
        }
        Shape::Group { children } => {
            let mask_mode = if children.len() >= 2 {
                obj.effects.iter().find_map(|effect| match effect {
                    LiveEffect::MaskGroup {
                        enabled: true,
                        luminance,
                        invert,
                    } => Some((*luminance, *invert)),
                    _ => None,
                })
            } else {
                None
            };
            if let Some((luminance, invert)) = mask_mode {
                let Some((mask_child, body)) = children.split_last() else {
                    return;
                };
                let (width, height) = img.dimensions();
                let mut content =
                    image::RgbaImage::from_pixel(width, height, image::Rgba([0, 0, 0, 0]));
                for child in body {
                    draw_obj_depth(&mut content, child, alpha, symbols, font_bytes, depth);
                }
                let mut mask =
                    image::RgbaImage::from_pixel(width, height, image::Rgba([0, 0, 0, 0]));
                draw_obj_depth(&mut mask, mask_child, alpha, symbols, font_bytes, depth);
                for ((dst, src), mask_px) in
                    img.pixels_mut().zip(content.pixels()).zip(mask.pixels())
                {
                    let mask_alpha = mask_px[3] as f32 / 255.0;
                    let mut factor = if luminance {
                        let brightness = (0.299 * mask_px[0] as f32
                            + 0.587 * mask_px[1] as f32
                            + 0.114 * mask_px[2] as f32)
                            / 255.0;
                        mask_alpha * brightness
                    } else {
                        mask_alpha
                    };
                    if invert {
                        factor = 1.0 - factor;
                    }
                    let mut px = *src;
                    px.0[3] = (px.0[3] as f32 * factor).round().clamp(0.0, 255.0) as u8;
                    *dst = blend(*dst, px);
                }
            } else {
                for ch in children {
                    draw_obj_depth(img, ch, alpha, symbols, font_bytes, depth);
                }
            }
        }
    }
}

fn draw_line_px(
    img: &mut image::RgbaImage,
    (x0, y0): (i32, i32),
    (x1, y1): (i32, i32),
    color: image::Rgba<u8>,
) {
    let steps = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
    for i in 0..=steps {
        let x = x0 + (x1 - x0) * i / steps;
        let y = y0 + (y1 - y0) * i / steps;
        if x >= 0 && y >= 0 && x < img.width() as i32 && y < img.height() as i32 {
            let old = img.get_pixel(x as u32, y as u32);
            img.put_pixel(x as u32, y as u32, blend(*old, color));
        }
    }
}

pub fn blend(dst: image::Rgba<u8>, src: image::Rgba<u8>) -> image::Rgba<u8> {
    let sa = src.0[3] as f32 / 255.0;
    if sa >= 1.0 {
        return src;
    }
    if sa <= 0.0 {
        return dst;
    }
    let da = dst.0[3] as f32 / 255.0;
    let out_a = sa + da * (1.0 - sa);
    if out_a <= 0.0 {
        return image::Rgba::<u8>([0, 0, 0, 0]);
    }
    let mut out = [0u8; 4];
    for (i, ch) in out.iter_mut().enumerate().take(3) {
        let s = src.0[i] as f32 / 255.0;
        let d = dst.0[i] as f32 / 255.0;
        *ch = (((s * sa + d * da * (1.0 - sa)) / out_a) * 255.0).round() as u8;
    }
    out[3] = (out_a * 255.0).round() as u8;
    image::Rgba::<u8>(out)
}
