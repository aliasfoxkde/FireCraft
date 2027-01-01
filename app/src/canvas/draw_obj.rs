//! Object rendering: draws each document object (shapes, text, bitmaps, groups)
//! with live effects, selection highlights, and transform handles.
//!
//! Extracted from `canvas.rs` to keep the main viewport rendering focused.

use crate::app::{DragKind, FireCraft, Tool};
use crate::doc::{GradientFill, LiveEffect, Obj, Shape};

use super::hit_test::{GradientHandle, auto_handle_for, hit_test_gradient_handle};
use super::render::{
    gradient_fan_triangles, gradient_handle_points, paint_gradient_mesh, paint_solid_mesh,
    rounded_rect_gradient_points, to_screen,
};
use super::{
    draw_transform_box, elide_to_width, fill_polygon, mask_rgba_alpha, paint_bitmap_alpha_shadow,
    paint_fill_texture_mesh, paint_inset_contour, paint_silhouette, paint_styled_polyline,
};

use eframe::egui::{Align2, Color32, FontId, Painter, Pos2, Rect, Stroke, Vec2, pos2};

#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_obj(
    painter: &Painter,
    app: &mut FireCraft,
    obj: &Obj,
    origin: Vec2,
    zoom: f32,
    alpha: f32,
    key: (usize, usize),
    preview_mode: bool,
    single_selection: bool,
) {
    let (layer_index, obj_index) = key;
    let adjust_color = |mut c: Color32| -> Color32 {
        for eff in &obj.effects {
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
                // Preview parity with the raster path: dark becomes opaque
                // black. (Noise/sharpen/find-edges/motion are raster-only
                // kernels; they apply in export and bitmap flattening.)
                let lum =
                    0.299 * f32::from(c.r()) + 0.587 * f32::from(c.g()) + 0.114 * f32::from(c.b());
                let a = ((255.0 - lum) * f32::from(c.a()) / 255.0).round() as u8;
                c = Color32::from_rgba_unmultiplied(0, 0, 0, a);
            }
        }
        c
    };
    let fill = obj.fill.map(|c| adjust_color(c).gamma_multiply(alpha));
    let stroke = obj
        .stroke
        .map(|c| adjust_color(c).gamma_multiply(alpha))
        .unwrap_or(Color32::TRANSPARENT);
    let sw = (obj.width * zoom).max(0.6);

    // Draw Live Effects (Drop Shadow, Outer Glow) underneath the object, following the actual
    // silhouette instead of always painting a rectangle.
    if obj.bounds().is_some() {
        for eff in &obj.effects {
            if !eff.is_enabled() {
                continue;
            }
            match eff {
                LiveEffect::DropShadow {
                    distance,
                    angle_deg,
                    blur,
                    color,
                    ..
                } => {
                    let rad = angle_deg.to_radians();
                    let offset = Vec2::new(distance * rad.cos(), distance * rad.sin()) * zoom;
                    if let Shape::Bitmap {
                        at,
                        pixels,
                        size,
                        pixel_size,
                    } = &obj.kind
                    {
                        paint_bitmap_alpha_shadow(
                            painter,
                            app,
                            *at,
                            pixels.as_slice(),
                            *size,
                            *pixel_size,
                            origin,
                            zoom,
                            *blur,
                            *color,
                            alpha,
                            offset,
                        );
                    } else {
                        let steps = (*blur * 1.5).ceil().clamp(6.0, 12.0) as i32;
                        let weights: Vec<f32> = (1..=steps)
                            .map(|s| {
                                let t = (s - 1) as f32 / steps.max(1) as f32;
                                (1.0 - t * 0.85).powi(2)
                            })
                            .collect();
                        let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                        for idx in (0..steps as usize).rev() {
                            let s = idx + 1;
                            let expand = (s as f32 / steps as f32) * blur * zoom * 0.65;
                            let c = color.gamma_multiply((alpha * weights[idx] / w_sum) * 1.35);
                            paint_silhouette(painter, app, obj, origin, zoom, c, expand, offset);
                        }
                    }
                }
                LiveEffect::SolidShadow {
                    distance,
                    angle_deg,
                    color,
                    ..
                } => {
                    // Fireworks CS6 Solid Shadow extrudes continuously from the
                    // object edge out to `distance` along `angle_deg` (solid 3D block).
                    let rad = angle_deg.to_radians();
                    let full_offset = Vec2::new(distance * rad.cos(), distance * rad.sin()) * zoom;
                    let steps = full_offset.length().ceil().clamp(1.0, 256.0) as usize;
                    if let Shape::Bitmap {
                        at,
                        pixels,
                        size,
                        pixel_size,
                    } = &obj.kind
                    {
                        for s in (1..=steps).rev() {
                            let t = s as f32 / steps as f32;
                            paint_bitmap_alpha_shadow(
                                painter,
                                app,
                                *at,
                                pixels.as_slice(),
                                *size,
                                *pixel_size,
                                origin,
                                zoom,
                                0.0,
                                *color,
                                alpha,
                                full_offset * t,
                            );
                        }
                    } else {
                        let c = color.gamma_multiply(alpha);
                        for s in (1..=steps).rev() {
                            let t = s as f32 / steps as f32;
                            paint_silhouette(
                                painter,
                                app,
                                obj,
                                origin,
                                zoom,
                                c,
                                0.0,
                                full_offset * t,
                            );
                        }
                    }
                }
                LiveEffect::Glow {
                    radius,
                    color,
                    inner: false,
                    ..
                } => {
                    if let Shape::Bitmap {
                        at,
                        pixels,
                        size,
                        pixel_size,
                    } = &obj.kind
                    {
                        paint_bitmap_alpha_shadow(
                            painter,
                            app,
                            *at,
                            pixels.as_slice(),
                            *size,
                            *pixel_size,
                            origin,
                            zoom,
                            *radius,
                            *color,
                            alpha,
                            Vec2::ZERO,
                        );
                    } else {
                        let steps = 8;
                        for s in (1..=steps).rev() {
                            let expand = (s as f32 / steps as f32) * radius * zoom * 0.6;
                            let t = (s - 1) as f32 / steps as f32;
                            let c = color.gamma_multiply(alpha * 0.28 * (1.0 - t * 0.75).powi(2));
                            paint_silhouette(
                                painter,
                                app,
                                obj,
                                origin,
                                zoom,
                                c,
                                expand,
                                Vec2::ZERO,
                            );
                        }
                    }
                }
                LiveEffect::GaussianBlur { radius, .. } => {
                    if let Some(blur_fill) = fill {
                        let steps = (*radius * 0.5).ceil().clamp(2.0, 5.0) as i32;
                        for s in (1..=steps).rev() {
                            let expand = (s as f32 / steps as f32) * radius * zoom * 0.45;
                            let c = blur_fill.gamma_multiply(0.22 / steps as f32);
                            paint_silhouette(
                                painter,
                                app,
                                obj,
                                origin,
                                zoom,
                                c,
                                expand,
                                Vec2::ZERO,
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    let stroke_kind = match obj.stroke_position {
        crate::doc::StrokePosition::Inside => egui::StrokeKind::Inside,
        crate::doc::StrokePosition::Center => egui::StrokeKind::Middle,
        crate::doc::StrokePosition::Outside => egui::StrokeKind::Outside,
    };

    match &obj.kind {
        Shape::Rect {
            min,
            max,
            corner_radius,
            ..
        } => {
            let a = to_screen(origin, zoom, *min);
            let b = to_screen(origin, zoom, *max);
            let r = Rect::from_min_max(a.min(b), a.max(b));
            let cr = *corner_radius * zoom;
            if obj.fill_edge == crate::doc::FillEdge::Feather
                && obj.fill_feather > 0.0
                && let Some(f) = fill
            {
                let feather_px = (obj.fill_feather * zoom).clamp(1.0, 48.0);
                for step in (1..=3).rev() {
                    let frac = step as f32 / 3.0;
                    let a_step = ((f.a() as f32) * (0.28 * (1.0 - frac * 0.65))) as u8;
                    let fc = Color32::from_rgba_unmultiplied(f.r(), f.g(), f.b(), a_step);
                    painter.rect_filled(r.expand(feather_px * frac * 0.5), cr, fc);
                }
            }
            if let Some(g) = obj.gradient.as_ref() {
                let points = rounded_rect_gradient_points(r, cr);
                let triangles = gradient_fan_triangles(points.len() - 1);
                paint_gradient_mesh(painter, r, &points, &triangles, g, alpha);
                paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
            } else if let Some(f) = fill {
                painter.rect_filled(r, cr, f);
                if obj.fill_texture != crate::doc::FillTexture::None
                    && obj.fill_texture_amount > 0.0
                {
                    let points = rounded_rect_gradient_points(r, cr);
                    let triangles = gradient_fan_triangles(points.len() - 1);
                    paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                if matches!(
                    obj.stroke_style,
                    crate::doc::StrokeStyle::Dashed | crate::doc::StrokeStyle::Dotted
                ) {
                    let inset = match obj.stroke_position {
                        crate::doc::StrokePosition::Inside => sw * 0.5,
                        crate::doc::StrokePosition::Center => 0.0,
                        crate::doc::StrokePosition::Outside => -sw * 0.5,
                    };
                    let sr = r.shrink(inset);
                    let pts = [
                        sr.left_top(),
                        sr.right_top(),
                        sr.right_bottom(),
                        sr.left_bottom(),
                    ];
                    paint_styled_polyline(
                        painter,
                        &pts,
                        true,
                        sw,
                        stroke,
                        obj.stroke_style,
                        obj.stroke_edge,
                    );
                } else {
                    if matches!(
                        obj.stroke_style,
                        crate::doc::StrokeStyle::BasicSoft | crate::doc::StrokeStyle::PixelSoft
                    ) || obj.stroke_edge > 0.0
                    {
                        let soft = ((obj.stroke_edge / 100.0).max(0.35) * sw * 1.4).max(1.5);
                        let halo = Color32::from_rgba_unmultiplied(
                            stroke.r(),
                            stroke.g(),
                            stroke.b(),
                            ((stroke.a() as f32) * 0.28) as u8,
                        );
                        painter.rect_stroke(r, cr, Stroke::new(sw + soft, halo), stroke_kind);
                    }
                    painter.rect_stroke(r, cr, Stroke::new(sw, stroke), stroke_kind);
                }
            }
        }
        Shape::Ellipse { center, radius, .. } => {
            let c = to_screen(origin, zoom, *center);
            let rr = Vec2::new(radius.x.abs() * zoom, radius.y.abs() * zoom);
            let bounds = Rect::from_center_size(c, rr * 2.0);
            if obj.fill_edge == crate::doc::FillEdge::Feather
                && obj.fill_feather > 0.0
                && let Some(f) = fill
            {
                let feather_px = (obj.fill_feather * zoom).clamp(1.0, 48.0);
                for step in (1..=3).rev() {
                    let frac = step as f32 / 3.0;
                    let a_step = ((f.a() as f32) * (0.28 * (1.0 - frac * 0.65))) as u8;
                    let fc = Color32::from_rgba_unmultiplied(f.r(), f.g(), f.b(), a_step);
                    let pad = feather_px * frac * 0.5;
                    painter.add(egui::Shape::ellipse_filled(c, rr + Vec2::splat(pad), fc));
                }
            }
            if let Some(g) = obj.gradient.as_ref() {
                let segments = 64;
                let mut points = Vec::with_capacity(segments + 1);
                points.push(c);
                points.extend((0..segments).map(|i| {
                    let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                    pos2(c.x + rr.x * angle.cos(), c.y + rr.y * angle.sin())
                }));
                let triangles = gradient_fan_triangles(segments);
                paint_gradient_mesh(painter, bounds, &points, &triangles, g, alpha);
                paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
            } else if let Some(f) = fill {
                painter.add(egui::Shape::ellipse_filled(c, rr, f));
                if obj.fill_texture != crate::doc::FillTexture::None
                    && obj.fill_texture_amount > 0.0
                {
                    let segments = 64;
                    let mut points = Vec::with_capacity(segments + 1);
                    points.push(c);
                    points.extend((0..segments).map(|i| {
                        let angle = std::f32::consts::TAU * i as f32 / segments as f32;
                        pos2(c.x + rr.x * angle.cos(), c.y + rr.y * angle.sin())
                    }));
                    let triangles = gradient_fan_triangles(segments);
                    paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                let delta = match obj.stroke_position {
                    crate::doc::StrokePosition::Inside => -sw * 0.5,
                    crate::doc::StrokePosition::Center => 0.0,
                    crate::doc::StrokePosition::Outside => sw * 0.5,
                };
                let srr = Vec2::new((rr.x + delta).max(0.5), (rr.y + delta).max(0.5));
                if matches!(
                    obj.stroke_style,
                    crate::doc::StrokeStyle::Dashed | crate::doc::StrokeStyle::Dotted
                ) {
                    let segs = 48usize;
                    let pts: Vec<Pos2> = (0..segs)
                        .map(|i| {
                            let ang = std::f32::consts::TAU * i as f32 / segs as f32;
                            pos2(c.x + srr.x * ang.cos(), c.y + srr.y * ang.sin())
                        })
                        .collect();
                    paint_styled_polyline(
                        painter,
                        &pts,
                        true,
                        sw,
                        stroke,
                        obj.stroke_style,
                        obj.stroke_edge,
                    );
                } else {
                    if matches!(
                        obj.stroke_style,
                        crate::doc::StrokeStyle::BasicSoft | crate::doc::StrokeStyle::PixelSoft
                    ) || obj.stroke_edge > 0.0
                    {
                        let soft = ((obj.stroke_edge / 100.0).max(0.35) * sw * 1.4).max(1.5);
                        let halo = Color32::from_rgba_unmultiplied(
                            stroke.r(),
                            stroke.g(),
                            stroke.b(),
                            ((stroke.a() as f32) * 0.28) as u8,
                        );
                        painter.add(egui::Shape::ellipse_stroke(
                            c,
                            srr,
                            Stroke::new(sw + soft, halo),
                        ));
                    }
                    painter.add(egui::Shape::ellipse_stroke(c, srr, Stroke::new(sw, stroke)));
                }
            }
        }
        Shape::Line { a, b } => {
            let pts = [to_screen(origin, zoom, *a), to_screen(origin, zoom, *b)];
            paint_styled_polyline(
                painter,
                &pts,
                false,
                sw,
                stroke,
                obj.stroke_style,
                obj.stroke_edge,
            );
        }
        Shape::Polygon {
            center,
            radius,
            sides,
            star_inner,
            angle_rad,
        } => {
            let pts: Vec<Pos2> =
                Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad)
                    .into_iter()
                    .map(|p| to_screen(origin, zoom, p))
                    .collect();
            let center_screen = to_screen(origin, zoom, *center);
            let bounds = Rect::from_points(&pts);
            if let Some(g) = obj.gradient.as_ref() {
                let mut points = Vec::with_capacity(pts.len() + 1);
                points.push(center_screen);
                points.extend(pts.iter().copied());
                let triangles = gradient_fan_triangles(pts.len());
                paint_gradient_mesh(painter, bounds, &points, &triangles, g, alpha);
                paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
            } else if let Some(f) = fill {
                fill_polygon(painter, &pts, *star_inner, center_screen, f);
                if obj.fill_texture != crate::doc::FillTexture::None
                    && obj.fill_texture_amount > 0.0
                {
                    let mut points = Vec::with_capacity(pts.len() + 1);
                    points.push(center_screen);
                    points.extend(pts.iter().copied());
                    let triangles = gradient_fan_triangles(pts.len());
                    paint_fill_texture_mesh(painter, origin, zoom, &points, &triangles, obj, alpha);
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                paint_styled_polyline(
                    painter,
                    &pts,
                    true,
                    sw,
                    stroke,
                    obj.stroke_style,
                    obj.stroke_edge,
                );
            }
        }
        Shape::Path {
            points,
            closed,
            handles,
        } => {
            if points.len() > 1 {
                let path_points = crate::geometry::flatten_path(
                    points,
                    handles,
                    *closed,
                    (0.5 / zoom.max(0.1)).clamp(0.05, 3.0),
                );
                let pts: Vec<Pos2> = path_points
                    .iter()
                    .map(|p| to_screen(origin, zoom, *p))
                    .collect();
                if *closed {
                    let bounds = Rect::from_points(&pts);
                    if obj.path_holes.is_empty() {
                        if let Some(triangles) =
                            obj.path_triangulation_cache.triangulate(&path_points)
                        {
                            if let Some(g) = obj.gradient.as_ref() {
                                paint_gradient_mesh(painter, bounds, &pts, &triangles, g, alpha);
                            } else if let Some(f) = fill {
                                paint_solid_mesh(painter, &pts, &triangles, f);
                            }
                            if obj.gradient.is_some() || fill.is_some() {
                                paint_fill_texture_mesh(
                                    painter, origin, zoom, &pts, &triangles, obj, alpha,
                                );
                            }
                        }
                    } else if let Some((merged, triangles)) =
                        crate::geometry::triangulate_polygon_with_holes(
                            &path_points,
                            &obj.path_holes,
                        )
                    {
                        let mpts: Vec<Pos2> =
                            merged.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                        if let Some(g) = obj.gradient.as_ref() {
                            paint_gradient_mesh(painter, bounds, &mpts, &triangles, g, alpha);
                        } else if let Some(f) = fill {
                            paint_solid_mesh(painter, &mpts, &triangles, f);
                        }
                        if obj.gradient.is_some() || fill.is_some() {
                            paint_fill_texture_mesh(
                                painter, origin, zoom, &mpts, &triangles, obj, alpha,
                            );
                        }
                    }
                    if obj.stroke.is_some() && obj.width > 0.0 {
                        paint_styled_polyline(
                            painter,
                            &pts,
                            true,
                            sw,
                            stroke,
                            obj.stroke_style,
                            obj.stroke_edge,
                        );
                    }
                    if obj.stroke.is_some() && obj.width > 0.0 {
                        paint_styled_polyline(
                            painter,
                            &pts,
                            true,
                            sw,
                            stroke,
                            obj.stroke_style,
                            obj.stroke_edge,
                        );
                        for hole in &obj.path_holes {
                            if hole.len() > 2 {
                                let hpts: Vec<Pos2> =
                                    hole.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                                paint_styled_polyline(
                                    painter,
                                    &hpts,
                                    true,
                                    sw,
                                    stroke,
                                    obj.stroke_style,
                                    obj.stroke_edge,
                                );
                            }
                        }
                    }
                } else {
                    paint_styled_polyline(
                        painter,
                        &pts,
                        false,
                        sw,
                        stroke,
                        obj.stroke_style,
                        obj.stroke_edge,
                    );
                }
            }
        }
        Shape::Text {
            at,
            text,
            size,
            font_family,
            ..
        } => {
            let p = to_screen(origin, zoom, *at);
            let family = if app
                .font_catalog
                .custom_bytes
                .contains_key(font_family.as_str())
            {
                egui::FontFamily::Name(std::sync::Arc::from(font_family.as_str()))
            } else {
                egui::FontFamily::Proportional
            };
            let font_id = FontId::new((size * zoom).max(6.0), family);
            let text_align = match obj.text_style.align {
                crate::doc::TextAlign::Left => Align2::LEFT_BOTTOM,
                crate::doc::TextAlign::Center => Align2::CENTER_BOTTOM,
                crate::doc::TextAlign::Right => Align2::RIGHT_BOTTOM,
            };
            if obj.stroke.is_some() && stroke.a() > 0 && obj.width > 0.0 {
                let r = (obj.width * zoom * 0.5).clamp(0.75, 6.0);
                for k in 0..8 {
                    let ang = (k as f32) * std::f32::consts::TAU / 8.0;
                    let dp = Vec2::new(ang.cos() * r, ang.sin() * r);
                    painter.text(p + dp, text_align, text, font_id.clone(), stroke);
                }
            }
            let text_col = if let Some(fill_col) = fill {
                fill_col
            } else if obj.stroke.is_none() {
                Color32::BLACK
            } else {
                Color32::TRANSPARENT
            };
            let path_attachment = obj.effects.iter().find_map(|effect| match effect {
                LiveEffect::TextOnPath {
                    points,
                    offset,
                    orientation,
                    enabled: true,
                } => Some((points.clone(), *offset, *orientation)),
                _ => None,
            });
            if let Some((points, offset, orientation)) = path_attachment {
                crate::text_on_path::paint_text_on_path(
                    &app.ctx,
                    painter,
                    &points,
                    origin,
                    zoom,
                    text,
                    font_id,
                    text_col,
                    offset,
                    orientation,
                );
            } else if obj.rotation_rad.abs() > 1e-6 {
                let galley = painter.layout_no_wrap(text.clone(), font_id, text_col);
                let anchor = text_align.anchor_size(p, galley.size()).min;
                let sc = obj
                    .unrotated_bounds()
                    .map(|(lo, hi)| to_screen(origin, zoom, (lo + hi) * 0.5))
                    .unwrap_or_else(|| anchor + galley.size() * 0.5);
                let shape =
                    egui::Shape::Text(egui::epaint::TextShape::new(anchor, galley, text_col));
                let clipped = vec![egui::epaint::ClippedShape {
                    clip_rect: painter.clip_rect(),
                    shape,
                    transform_after_tessellation: egui::emath::TSTransform::IDENTITY,
                }];
                let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                for primitive in app.ctx.tessellate(clipped, app.ctx.pixels_per_point()) {
                    if let egui::epaint::Primitive::Mesh(mut mesh) = primitive.primitive {
                        for vertex in &mut mesh.vertices {
                            let d = vertex.pos - sc;
                            vertex.pos = sc
                                + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a);
                        }
                        painter.add(egui::Shape::mesh(mesh));
                    }
                }
            } else {
                let galley = painter.text(p, text_align, text, font_id, text_col);
                if obj.text_style.underline && !text.is_empty() {
                    let y_line = galley.bottom() - (size * zoom * 0.08).max(1.0);
                    let u_stroke = Stroke::new((size * zoom * 0.06).max(1.0), text_col);
                    painter.line_segment(
                        [pos2(galley.left(), y_line), pos2(galley.right(), y_line)],
                        u_stroke,
                    );
                }
            }
        }
        Shape::Gradient {
            min,
            max,
            from,
            to,
            radial,
        } => {
            let a = to_screen(origin, zoom, *min);
            let b = to_screen(origin, zoom, *max);
            let r = Rect::from_min_max(a.min(b), a.max(b));
            if let Some(grad) = obj.gradient.as_ref() {
                let grid = 14usize;
                let mut pts = Vec::with_capacity((grid + 1) * (grid + 1));
                let mut tris = Vec::with_capacity(grid * grid * 2);
                for gy in 0..=grid {
                    let fy = gy as f32 / grid as f32;
                    for gx in 0..=grid {
                        let fx = gx as f32 / grid as f32;
                        pts.push(pos2(r.left() + r.width() * fx, r.top() + r.height() * fy));
                    }
                }
                for gy in 0..grid {
                    for gx in 0..grid {
                        let i0 = gy * (grid + 1) + gx;
                        let i1 = i0 + 1;
                        let i2 = i0 + (grid + 1);
                        let i3 = i2 + 1;
                        tris.push([i0, i1, i3]);
                        tris.push([i0, i3, i2]);
                    }
                }
                paint_gradient_mesh(painter, r, &pts, &tris, grad, alpha);
            } else if *radial {
                // Concentric circles must stay inside the object: without this clip a radial
                // gradient paints a disc over neighbouring objects and outside page bounds.
                let radial_painter = painter.with_clip_rect(r.intersect(painter.clip_rect()));
                // Fill the whole rect with the outer stop first; circles alone leave the
                // rectangle's corners unpainted and the page shows through them.
                radial_painter.rect_filled(r, 0.0, to.gamma_multiply(alpha));
                let steps = 24;
                let max_rad = r.width().min(r.height()) * 0.5;
                for i in (0..steps).rev() {
                    // t runs 1.0 → 0.0 so the outermost ring is exactly the outer stop and
                    // blends seamlessly into the rect fill (no visible disc edge).
                    let t = i as f32 / (steps - 1) as f32;
                    let radius = max_rad * (i + 1) as f32 / steps as f32;
                    let c = from.lerp_to_gamma(*to, t).gamma_multiply(alpha);
                    radial_painter.circle_filled(r.center(), radius, c);
                }
            } else {
                let steps = 48.max((r.height() as i32).min(128));
                for i in 0..steps {
                    let t = i as f32 / steps as f32;
                    let c = from.lerp_to_gamma(*to, t).gamma_multiply(alpha);
                    let y0 = r.top() + r.height() * t;
                    let y1 = r.top() + r.height() * ((i + 1) as f32 / steps as f32);
                    painter.rect_filled(
                        Rect::from_min_max(pos2(r.left(), y0), pos2(r.right(), y1 + 1.0)),
                        0.0,
                        c,
                    );
                }
            }
            if obj.stroke.is_some() && obj.width > 0.0 {
                painter.rect_stroke(r, 0.0, Stroke::new(sw, stroke), egui::StrokeKind::Middle);
            }
        }
        Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } => {
            let dimensions = if pixel_size.x >= 1.0 && pixel_size.y >= 1.0 {
                *pixel_size
            } else {
                *size
            };
            // Apply pixel-kernel live effects (blur, sharpen, noise, etc.) to the bitmap
            // before texture creation. The texture cache keys by pixel hash, so the
            // kernel computation happens once per unique (pixels, effects) combination.
            let has_pixel_effects = obj
                .effects
                .iter()
                .any(|e| e.is_enabled() && e.is_pixel_kernel());
            let mut effective_pixels = if has_pixel_effects {
                let w = dimensions.x.max(1.0) as usize;
                let mut buf = pixels.to_vec();
                LiveEffect::apply_pixel_effects(&mut buf, w as u32, &obj.effects);
                buf
            } else {
                pixels.to_vec()
            };
            // OCIO color management: map the working color space to the active
            // display/view transform. Memoized inside OcioState, so unchanged
            // bitmaps skip the CPU transform on subsequent frames.
            let w = dimensions.x.max(1.0) as u32;
            app.ocio.apply_display_transform(&mut effective_pixels, w);
            let tex = FireCraft::bitmap_texture(
                &app.ctx,
                &mut app.textures,
                &effective_pixels,
                dimensions,
            );
            if let Some(tex) = tex {
                let rect = Rect::from_min_size(
                    to_screen(origin, zoom, *at),
                    Vec2::new(size.x * zoom, size.y * zoom),
                );
                let tint = Color32::from_white_alpha((alpha * 255.0) as u8);
                if let Some(insets) = obj.nine_slice {
                    let (src_x, src_y) = Obj::nine_slice_splits(dimensions, insets);
                    let (dst_x, dst_y) = Obj::nine_slice_splits(*size, insets);
                    for j in 0..3 {
                        for i in 0..3 {
                            let uv = Rect::from_min_max(
                                pos2(src_x[i], src_y[j]),
                                pos2(src_x[i + 1], src_y[j + 1]),
                            );
                            let dst = Rect::from_min_max(
                                pos2(
                                    rect.left() + rect.width() * dst_x[i],
                                    rect.top() + rect.height() * dst_y[j],
                                ),
                                pos2(
                                    rect.left() + rect.width() * dst_x[i + 1],
                                    rect.top() + rect.height() * dst_y[j + 1],
                                ),
                            );
                            painter.image(tex.id(), dst, uv, tint);
                        }
                    }
                } else if obj.rotation_rad.abs() > 1e-6 {
                    let c = rect.center();
                    let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                    let rot_corner = |pt: Pos2| {
                        let d = pt - c;
                        c + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a)
                    };
                    let mut mesh = egui::Mesh::with_texture(tex.id());
                    let corners = [
                        (rot_corner(rect.left_top()), pos2(0.0, 0.0)),
                        (rot_corner(rect.right_top()), pos2(1.0, 0.0)),
                        (rot_corner(rect.right_bottom()), pos2(1.0, 1.0)),
                        (rot_corner(rect.left_bottom()), pos2(0.0, 1.0)),
                    ];
                    for (pos, uv) in corners {
                        mesh.vertices.push(egui::epaint::Vertex {
                            pos,
                            uv,
                            color: tint,
                        });
                    }
                    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
                    painter.add(egui::Shape::mesh(mesh));
                } else {
                    painter.image(
                        tex.id(),
                        rect,
                        Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                        tint,
                    );
                }
            }
        }
        Shape::Slice {
            min,
            max,
            url,
            is_hotspot,
            ..
        } => {
            if !preview_mode && app.show_slices && app.show_slice_overlay {
                let a = to_screen(origin, zoom, *min);
                let b = to_screen(origin, zoom, *max);
                let r = Rect::from_min_max(a.min(b), a.max(b));
                let overlay = if *is_hotspot {
                    app.palette.hotspot_overlay
                } else {
                    app.palette.slice_overlay
                };
                let border = if *is_hotspot {
                    Color32::from_rgb(0, 195, 255)
                } else {
                    Color32::from_rgb(0, 225, 110)
                };
                painter.rect_filled(r, 0.0, overlay);
                painter.rect_stroke(r, 0.0, Stroke::new(1.0, border), egui::StrokeKind::Middle);
                if r.width() >= 40.0 && r.height() >= 18.0 {
                    let label = if url.is_empty() {
                        obj.name.as_str()
                    } else {
                        url.as_str()
                    };
                    let tab_font = FontId::proportional(11.0);
                    let label =
                        elide_to_width(painter, label, &tab_font, (r.width() - 12.0).max(24.0));
                    let galley = painter.layout_no_wrap(
                        label,
                        tab_font.clone(),
                        Color32::from_rgb(16, 24, 18),
                    );
                    let pill_w = (galley.size().x + 8.0).min(r.width() - 2.0);
                    let pill = Rect::from_min_size(
                        pos2(r.left() + 1.0, r.top() + 1.0),
                        Vec2::new(pill_w, 15.0),
                    );
                    let pill_bg = if *is_hotspot {
                        Color32::from_rgb(66, 184, 240)
                    } else {
                        Color32::from_rgb(98, 216, 90)
                    };
                    painter.rect_filled(pill, 0.0, pill_bg);
                    painter.galley(
                        pos2(pill.left() + 4.0, pill.top() + 1.5),
                        galley,
                        Color32::from_rgb(16, 24, 18),
                    );
                }
                if app.selected_layer == layer_index && app.is_selected(obj_index) {
                    let c = r.center();
                    let hovered = app
                        .cursor_doc_pos
                        .is_some_and(|dp| (to_screen(origin, zoom, dp) - c).length() <= 8.0);
                    let ring_col = if hovered {
                        app.palette.accent
                    } else {
                        Color32::from_rgb(24, 28, 32)
                    };
                    painter.circle_filled(c, if hovered { 6.5 } else { 5.5 }, Color32::WHITE);
                    painter.circle_stroke(
                        c,
                        if hovered { 6.5 } else { 5.5 },
                        Stroke::new(if hovered { 1.6 } else { 1.0 }, ring_col),
                    );
                    painter.line_segment(
                        [pos2(c.x - 3.5, c.y), pos2(c.x + 3.5, c.y)],
                        Stroke::new(1.2, ring_col),
                    );
                    painter.line_segment(
                        [pos2(c.x, c.y - 3.5), pos2(c.x, c.y + 3.5)],
                        Stroke::new(1.2, ring_col),
                    );
                }
            }
        }
        Shape::SymbolInstance {
            symbol_id,
            at,
            scale,
            size,
        } => {
            let a = to_screen(origin, zoom, *at);
            let b = to_screen(origin, zoom, *at + *size * *scale);
            let r = Rect::from_min_max(a.min(b), a.max(b));
            // Real rendering: rasterize the symbol definition (shared with
            // export) and paint it scaled into the instance rect. The
            // texture cache keys on pixel content, so orbiting edits to the
            // definition refresh automatically.
            let def_objects: Option<Vec<Obj>> = app
                .doc()
                .symbols
                .iter()
                .find(|def| &def.id == symbol_id)
                .filter(|def| !def.objects.is_empty())
                .map(|def| def.objects.clone());
            let all_symbols = app.doc().symbols.clone();
            let mut painted = false;
            if let Some(objects) = def_objects
                && let Some((lo, hi)) = crate::app::symbol_union_bounds(&objects)
                && hi.x > lo.x
                && hi.y > lo.y
            {
                let img =
                    crate::formats::rasterize_selection(&objects, lo, hi, &all_symbols, None);
                let (iw, ih) = (img.width(), img.height());
                if iw > 0 && ih > 0 {
                    let raw = img.as_raw().clone();
                    if let Some(tex) = FireCraft::bitmap_texture(
                        &app.ctx.clone(),
                        &mut app.textures,
                        &raw,
                        Vec2::new(iw as f32, ih as f32),
                    ) {
                        painter.image(
                            tex.id(),
                            r,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::WHITE.gamma_multiply(alpha),
                        );
                        painted = true;
                    }
                }
            }
            if !painted {
                // Missing/empty definition: keep the labeled placeholder so
                // the instance stays visible and selectable.
                painter.rect_filled(r, 2.0, fill.unwrap_or(Color32::from_rgb(70, 130, 210)));
                painter.rect_stroke(
                    r,
                    2.0,
                    Stroke::new(1.5, app.palette.accent),
                    egui::StrokeKind::Middle,
                );
                painter.text(
                    r.center(),
                    Align2::CENTER_CENTER,
                    format!("SYM #{}", symbol_id + 1),
                    FontId::proportional(11.0),
                    Color32::WHITE,
                );
            }
        }
        Shape::Group { children } => {
            let masked = obj
                .effects
                .iter()
                .any(|effect| matches!(effect, LiveEffect::MaskGroup { enabled: true, .. }));
            let mask_luminance = obj.effects.iter().any(|effect| {
                matches!(
                    effect,
                    LiveEffect::MaskGroup {
                        enabled: true,
                        luminance: true,
                        ..
                    }
                )
            });
            let mask_invert = obj.effects.iter().any(|effect| {
                matches!(
                    effect,
                    LiveEffect::MaskGroup {
                        enabled: true,
                        invert: true,
                        ..
                    }
                )
            });
            if masked && let Some((lo, hi)) = obj.bounds() {
                let size = (hi - lo).max(Vec2::splat(1.0));
                // Render at screen resolution so the masked preview stays crisp when
                // zoomed in; never below document resolution.
                let scale = zoom.clamp(1.0, 4.0);
                let buffer = (size * scale).ceil();
                let w = buffer.x.max(1.0) as usize;
                let h = buffer.y.max(1.0) as usize;
                // Bound the offscreen buffer; larger groups fall back to normal drawing.
                if w <= 8192 && h <= 8192 {
                    let mut content =
                        image::RgbaImage::from_pixel(w as u32, h as u32, image::Rgba([0, 0, 0, 0]));
                    let mut mask =
                        image::RgbaImage::from_pixel(w as u32, h as u32, image::Rgba([0, 0, 0, 0]));
                    let (mask_child, body) = match children.split_last() {
                        Some((last, rest)) => (Some(last), rest),
                        None => (None, children.as_slice()),
                    };
                    let scaled = |source: &Obj| {
                        let mut copy = source.clone();
                        if let Some((clo, chi)) = copy.bounds() {
                            copy.set_bounds((clo - lo) * scale, (chi - lo) * scale);
                        }
                        copy.width *= scale;
                        if let Shape::Text { size, .. } = &mut copy.kind {
                            *size *= scale;
                        }
                        for effect in copy.effects.iter_mut() {
                            match effect {
                                LiveEffect::DropShadow { distance, blur, .. }
                                | LiveEffect::InnerShadow { distance, blur, .. } => {
                                    *distance *= scale;
                                    *blur *= scale;
                                }
                                LiveEffect::SolidShadow { distance, .. } => {
                                    *distance *= scale;
                                }
                                LiveEffect::Glow { radius, .. }
                                | LiveEffect::GaussianBlur { radius, .. } => *radius *= scale,
                                LiveEffect::Bevel { width, .. } => *width *= scale,
                                _ => {}
                            }
                        }
                        copy
                    };
                    let mask_symbols = app.doc().symbols.clone();
                    for child in body {
                        crate::formats::draw_obj(&mut content, &scaled(child), 255, &mask_symbols);
                    }
                    if let Some(mask_child) = mask_child {
                        crate::formats::draw_obj(
                            &mut mask,
                            &scaled(mask_child),
                            255,
                            &mask_symbols,
                        );
                    }
                    mask_rgba_alpha(content.as_mut(), mask.as_raw(), mask_luminance, mask_invert);
                    if let Some(tex) = FireCraft::bitmap_texture(
                        &app.ctx,
                        &mut app.textures,
                        content.as_raw(),
                        Vec2::new(w as f32, h as f32),
                    ) {
                        let rect = Rect::from_min_size(to_screen(origin, zoom, lo), size * zoom);
                        painter.image(
                            tex.id(),
                            rect,
                            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
                            Color32::from_white_alpha((alpha * 255.0) as u8),
                        );
                    }
                    return;
                }
            }
            for (ci, ch) in children.iter().enumerate() {
                draw_obj(
                    painter,
                    app,
                    ch,
                    origin,
                    zoom,
                    alpha,
                    (layer_index, obj_index * 1000 + ci + 1),
                    preview_mode,
                    single_selection,
                );
            }
        }
    }

    // Draw Inner Bevel / Inner Shadow effects on top
    if let Some((lo, hi)) = obj.bounds() {
        let a = to_screen(origin, zoom, lo);
        let b = to_screen(origin, zoom, hi);
        let base_rect = Rect::from_min_max(a.min(b), a.max(b));
        for eff in &obj.effects {
            if !eff.is_enabled() {
                continue;
            }
            match eff {
                LiveEffect::InnerShadow {
                    distance,
                    blur,
                    color,
                    ..
                } => {
                    let max_band = base_rect.width().min(base_rect.height()) * 0.42;
                    if max_band < 1.0 {
                        continue;
                    }
                    let total_band = ((*distance + *blur * 0.75) * zoom).clamp(1.0, max_band);
                    let steps = 12usize;
                    let weights: Vec<f32> = (0..steps)
                        .map(|s| {
                            let t = s as f32 / (steps - 1).max(1) as f32;
                            (1.0 - t * 0.85).powi(2)
                        })
                        .collect();
                    let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                    for (s, &weight) in weights.iter().enumerate() {
                        let frac = (s + 1) as f32 / steps as f32;
                        let w = (total_band * frac).max(1.0);
                        let inset_c = color.gamma_multiply((alpha * 0.65 * weight / w_sum) * 1.4);
                        paint_inset_contour(painter, obj, base_rect, origin, zoom, w, inset_c);
                    }
                }
                LiveEffect::Glow {
                    radius,
                    color,
                    inner: true,
                    ..
                } => {
                    let max_band = base_rect.width().min(base_rect.height()) * 0.35;
                    if max_band < 1.0 {
                        continue;
                    }
                    let total_bw = (*radius * zoom * 0.85).clamp(1.0, max_band);
                    let steps = 10usize;
                    let weights: Vec<f32> = (0..steps)
                        .map(|s| {
                            let t = s as f32 / (steps - 1).max(1) as f32;
                            (1.0 - t * 0.85).powi(2)
                        })
                        .collect();
                    let w_sum: f32 = weights.iter().sum::<f32>().max(0.001);
                    for (s, &weight) in weights.iter().enumerate() {
                        let frac = (s + 1) as f32 / steps as f32;
                        let bw = (total_bw * frac).max(1.0);
                        let glow_c = color.gamma_multiply((alpha * 0.55 * weight / w_sum) * 1.4);
                        paint_inset_contour(painter, obj, base_rect, origin, zoom, bw, glow_c);
                    }
                }
                LiveEffect::Bevel {
                    width,
                    highlight,
                    shadow,
                    ..
                } => {
                    let bw = (*width * zoom).max(1.0);
                    let hl = highlight.gamma_multiply(alpha);
                    let sh = shadow.gamma_multiply(alpha);
                    match &obj.kind {
                        Shape::Ellipse { .. } => {
                            let c = base_rect.center();
                            let rx = (base_rect.width() * 0.5 - bw * 0.5).max(1.0);
                            let ry = (base_rect.height() * 0.5 - bw * 0.5).max(1.0);
                            let segs = 24;
                            for i in 0..segs {
                                let t0 = (i as f32 / segs as f32) * std::f32::consts::TAU;
                                let t1 = ((i + 1) as f32 / segs as f32) * std::f32::consts::TAU;
                                let p0 = pos2(c.x + rx * t0.cos(), c.y + ry * t0.sin());
                                let p1 = pos2(c.x + rx * t1.cos(), c.y + ry * t1.sin());
                                let mid = (t0 + t1) * 0.5;
                                let col = if mid.cos() + mid.sin() < 0.0 { hl } else { sh };
                                painter.line_segment([p0, p1], Stroke::new(bw, col));
                            }
                        }
                        Shape::Polygon {
                            center,
                            radius,
                            sides,
                            star_inner,
                            angle_rad,
                        } => {
                            let verts = Obj::polygon_vertices(
                                *center,
                                *radius,
                                *sides,
                                *star_inner,
                                *angle_rad,
                            );
                            for i in 0..verts.len() {
                                let v0 = to_screen(origin, zoom, verts[i]);
                                let v1 = to_screen(origin, zoom, verts[(i + 1) % verts.len()]);
                                let d = v1 - v0;
                                let col = if -d.y + d.x > 0.0 { hl } else { sh };
                                painter.line_segment([v0, v1], Stroke::new(bw, col));
                            }
                        }
                        Shape::Path {
                            points,
                            closed,
                            handles,
                        } => {
                            let flat = crate::geometry::flatten_path(points, handles, *closed, 1.5);
                            let seg_count = if *closed {
                                flat.len()
                            } else {
                                flat.len().saturating_sub(1)
                            };
                            if flat.len() >= 2 {
                                for i in 0..seg_count {
                                    let v0 = to_screen(origin, zoom, flat[i]);
                                    let v1 = to_screen(origin, zoom, flat[(i + 1) % flat.len()]);
                                    let d = v1 - v0;
                                    let col = if -d.y + d.x > 0.0 { hl } else { sh };
                                    painter.line_segment([v0, v1], Stroke::new(bw, col));
                                }
                            }
                        }
                        Shape::Line { .. } => {}
                        _ => {
                            painter.line_segment(
                                [base_rect.left_top(), base_rect.right_top()],
                                Stroke::new(bw, hl),
                            );
                            painter.line_segment(
                                [base_rect.left_top(), base_rect.left_bottom()],
                                Stroke::new(bw, hl),
                            );
                            painter.line_segment(
                                [base_rect.left_bottom(), base_rect.right_bottom()],
                                Stroke::new(bw, sh),
                            );
                            painter.line_segment(
                                [base_rect.right_top(), base_rect.right_bottom()],
                                Stroke::new(bw, sh),
                            );
                        }
                    }
                }
                _ => {}
            }
        }
    }

    // Selection highlight:
    // Pointer uses a contour-hugging outline. Scale and Mirror use a transform box.
    if !preview_mode
        && matches!(app.tool, Tool::Select | Tool::Scale | Tool::Mirror)
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
    {
        let sel_col = app.palette.selection;
        let sel_stroke = Stroke::new(1.2, sel_col);
        let draw_vertex_dot = |painter: &egui::Painter, pt: Pos2| {
            let dot = Rect::from_center_size(pt, Vec2::splat(5.0));
            painter.rect_filled(dot, 0.0, sel_col);
        };
        if app.tool == Tool::Select {
            match &obj.kind {
                Shape::Path {
                    points,
                    closed,
                    handles,
                } => {
                    let flat = crate::geometry::flatten_path(
                        points,
                        handles,
                        *closed,
                        0.5 / zoom.max(0.1),
                    );
                    let spts: Vec<Pos2> =
                        flat.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                    if spts.len() >= 2 {
                        if *closed {
                            painter.add(egui::Shape::closed_line(spts, sel_stroke));
                        } else {
                            painter.add(egui::Shape::line(spts, sel_stroke));
                        }
                    }
                    for &pt in points {
                        draw_vertex_dot(painter, to_screen(origin, zoom, pt));
                    }
                }
                Shape::Polygon {
                    center,
                    radius,
                    sides,
                    star_inner,
                    angle_rad,
                } => {
                    let verts =
                        Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad);
                    let spts: Vec<Pos2> =
                        verts.iter().map(|p| to_screen(origin, zoom, *p)).collect();
                    if spts.len() >= 2 {
                        painter.add(egui::Shape::closed_line(spts.clone(), sel_stroke));
                    }
                    for sp in spts {
                        draw_vertex_dot(painter, sp);
                    }
                }
                Shape::Ellipse { center, radius, .. } => {
                    let c = to_screen(origin, zoom, *center);
                    let rr = Vec2::new(radius.x.abs() * zoom, radius.y.abs() * zoom);
                    painter.add(egui::Shape::ellipse_stroke(c, rr, sel_stroke));
                    for pt in [
                        pos2(c.x, c.y - rr.y),
                        pos2(c.x + rr.x, c.y),
                        pos2(c.x, c.y + rr.y),
                        pos2(c.x - rr.x, c.y),
                    ] {
                        draw_vertex_dot(painter, pt);
                    }
                }
                Shape::Line { a, b } => {
                    let sa = to_screen(origin, zoom, *a);
                    let sb = to_screen(origin, zoom, *b);
                    painter.line_segment([sa, sb], sel_stroke);
                    draw_vertex_dot(painter, sa);
                    draw_vertex_dot(painter, sb);
                }
                Shape::Rect {
                    min,
                    max,
                    corner_radius,
                    ..
                } => {
                    let a = to_screen(origin, zoom, *min);
                    let b = to_screen(origin, zoom, *max);
                    let r = Rect::from_min_max(a.min(b), a.max(b));
                    painter.rect_stroke(
                        r,
                        *corner_radius * zoom,
                        sel_stroke,
                        egui::StrokeKind::Middle,
                    );
                    for corner in [
                        r.left_top(),
                        r.right_top(),
                        r.right_bottom(),
                        r.left_bottom(),
                    ] {
                        draw_vertex_dot(painter, corner);
                    }
                }
                _ => {
                    if obj.rotation_rad.abs() > 1e-6
                        && let Some((lo, hi)) = obj.unrotated_bounds()
                    {
                        let c = (lo + hi) * 0.5;
                        let (sin_a, cos_a) = obj.rotation_rad.sin_cos();
                        let rot_doc = |p: Vec2| {
                            let d = p - c;
                            c + Vec2::new(d.x * cos_a - d.y * sin_a, d.x * sin_a + d.y * cos_a)
                        };
                        let corners: Vec<Pos2> =
                            [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)]
                                .into_iter()
                                .map(|p| to_screen(origin, zoom, rot_doc(p)))
                                .collect();
                        painter.add(egui::Shape::closed_line(corners.clone(), sel_stroke));
                        for corner in corners {
                            draw_vertex_dot(painter, corner);
                        }
                    } else if let Some((lo, hi)) = obj.bounds() {
                        let a = to_screen(origin, zoom, lo);
                        let b = to_screen(origin, zoom, hi);
                        let sel = Rect::from_min_max(a.min(b), a.max(b));
                        painter.rect_stroke(sel, 0.0, sel_stroke, egui::StrokeKind::Middle);
                        for corner in [
                            sel.left_top(),
                            sel.right_top(),
                            sel.right_bottom(),
                            sel.left_bottom(),
                        ] {
                            draw_vertex_dot(painter, corner);
                        }
                    }
                }
            }
        }
        if single_selection && let Some((lo, hi)) = obj.bounds() {
            draw_transform_box(painter, app, origin, zoom, lo, hi, app.tool != Tool::Select);
        }
        if let Some((_, doc_h)) = auto_handle_for(obj) {
            let sh = to_screen(origin, zoom, doc_h);
            let r = 5.0;
            painter.add(egui::Shape::convex_polygon(
                vec![
                    pos2(sh.x, sh.y - r),
                    pos2(sh.x + r, sh.y),
                    pos2(sh.x, sh.y + r),
                    pos2(sh.x - r, sh.y),
                ],
                Color32::from_rgb(244, 178, 54),
                Stroke::new(1.2, Color32::from_rgb(32, 24, 12)),
            ));
        }
    }

    // 9-slice guides: draggable lines over the selected bitmap.
    if !preview_mode
        && app.tool == Tool::NineSlice
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
        && let Some((lo, hi)) = obj.bounds()
        && let Some(pixel_size) = obj.bitmap_pixel_size()
    {
        let size = hi - lo;
        let scale = Vec2::new(
            size.x / pixel_size.x.max(1.0),
            size.y / pixel_size.y.max(1.0),
        );
        let insets = obj.nine_slice.unwrap_or([
            pixel_size.x / 3.0,
            pixel_size.y / 3.0,
            pixel_size.x / 3.0,
            pixel_size.y / 3.0,
        ]);
        let a = to_screen(origin, zoom, lo);
        let b = to_screen(origin, zoom, hi);
        let xs = [
            a.x + insets[0] * scale.x * zoom,
            b.x - insets[2] * scale.x * zoom,
        ];
        let ys = [
            a.y + insets[1] * scale.y * zoom,
            b.y - insets[3] * scale.y * zoom,
        ];
        let stroke = Stroke::new(1.0, app.palette.selection);
        for x in xs {
            painter.extend(egui::Shape::dashed_line(
                &[pos2(x, a.y), pos2(x, b.y)],
                stroke,
                4.0,
                3.0,
            ));
        }
        for y in ys {
            painter.extend(egui::Shape::dashed_line(
                &[pos2(a.x, y), pos2(b.x, y)],
                stroke,
                4.0,
                3.0,
            ));
        }
    }

    // Subselection tool (or Lasso / PolygonLasso when path anchor points are selected):
    // contour-hugging selection outline + draggable path/line anchor points
    if !preview_mode
        && (app.tool == Tool::Subselect
            || (matches!(app.tool, Tool::Lasso | Tool::PolygonLasso)
                && !app.selected_path_nodes.is_empty()))
        && ((app.selected_layer == layer_index && app.is_selected(obj_index))
            || app
                .selected_extra_layers
                .contains(&(layer_index, obj_index)))
    {
        let anchor_dot = |painter: &egui::Painter, sp: Pos2| {
            let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
            painter.rect_filled(nr, 1.0, Color32::WHITE);
            painter.rect_stroke(
                nr,
                1.0,
                Stroke::new(1.2, app.palette.selection),
                egui::StrokeKind::Middle,
            );
        };
        match obj
            .nested_child(&app.selected_group_path)
            .unwrap_or(obj)
            .kind
        {
            Shape::Path {
                ref points,
                closed,
                ref handles,
            } => {
                let tol = (0.5 / zoom.max(0.1)).clamp(0.05, 3.0);
                let flat = crate::geometry::flatten_path(points, handles, closed, tol);
                if flat.len() >= 2 {
                    let screen_pts: Vec<Pos2> =
                        flat.iter().map(|&p| to_screen(origin, zoom, p)).collect();
                    if closed {
                        painter.add(egui::Shape::closed_line(
                            screen_pts,
                            Stroke::new(1.2, app.palette.selection),
                        ));
                    } else {
                        painter.add(egui::Shape::line(
                            screen_pts,
                            Stroke::new(1.2, app.palette.selection),
                        ));
                    }
                }
                for (node_idx, p) in points.iter().enumerate() {
                    let handle = handles.get(node_idx).copied().unwrap_or_default();
                    let sp = to_screen(origin, zoom, *p);
                    let is_node_sel = app.selected_path_nodes.contains(&node_idx);
                    if is_node_sel {
                        for offset in [handle.incoming, handle.outgoing] {
                            if offset.length_sq() <= f32::EPSILON {
                                continue;
                            }
                            let control = to_screen(origin, zoom, *p + offset);
                            painter.line_segment(
                                [sp, control],
                                Stroke::new(1.0, app.palette.selection),
                            );
                            let hr = Rect::from_center_size(control, Vec2::splat(6.0));
                            painter.rect_filled(hr, 0.0, app.palette.panel);
                            painter.rect_stroke(
                                hr,
                                0.0,
                                Stroke::new(1.0, app.palette.selection),
                                egui::StrokeKind::Middle,
                            );
                        }
                    }
                    if is_node_sel {
                        let halo = Rect::from_center_size(sp, Vec2::splat(11.0));
                        painter.rect_stroke(
                            halo,
                            2.0,
                            Stroke::new(1.6, app.palette.accent),
                            egui::StrokeKind::Middle,
                        );
                        let nr = Rect::from_center_size(sp, Vec2::splat(8.0));
                        painter.rect_filled(nr, 1.0, app.palette.selection);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.4, Color32::WHITE),
                            egui::StrokeKind::Middle,
                        );
                    } else {
                        let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
                        painter.rect_filled(nr, 1.0, Color32::WHITE);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.2, app.palette.selection),
                            egui::StrokeKind::Middle,
                        );
                    }
                }
            }
            Shape::Line { a, b } => {
                let sa = to_screen(origin, zoom, a);
                let sb = to_screen(origin, zoom, b);
                painter.line_segment([sa, sb], Stroke::new(1.2, app.palette.selection));
                for (node_idx, sp) in [(0usize, sa), (1usize, sb)] {
                    if app.selected_path_nodes.contains(&node_idx) {
                        let halo = Rect::from_center_size(sp, Vec2::splat(11.0));
                        painter.rect_stroke(
                            halo,
                            2.0,
                            Stroke::new(1.6, app.palette.accent),
                            egui::StrokeKind::Middle,
                        );
                        let nr = Rect::from_center_size(sp, Vec2::splat(8.0));
                        painter.rect_filled(nr, 1.0, app.palette.selection);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.4, Color32::WHITE),
                            egui::StrokeKind::Middle,
                        );
                    } else {
                        let nr = Rect::from_center_size(sp, Vec2::splat(6.0));
                        painter.rect_filled(nr, 1.0, Color32::WHITE);
                        painter.rect_stroke(
                            nr,
                            1.0,
                            Stroke::new(1.2, app.palette.selection),
                            egui::StrokeKind::Middle,
                        );
                    }
                }
            }
            _ => {
                let target_obj = obj.nested_child(&app.selected_group_path).unwrap_or(obj);
                if let Some((lo, hi)) = target_obj.bounds() {
                    let a = to_screen(origin, zoom, lo);
                    let b = to_screen(origin, zoom, hi);
                    let sel = Rect::from_min_max(a.min(b), a.max(b));
                    painter.rect_stroke(
                        sel,
                        0.0,
                        Stroke::new(1.0, app.palette.selection),
                        egui::StrokeKind::Middle,
                    );
                }
                // Auto shapes have no explicit node arm above: show the anchors a
                // Subselect edit will grab so handles are visible before dragging.
                match &obj.kind {
                    Shape::Rect { min, max, .. } => {
                        let lo = min.min(*max);
                        let hi = min.max(*max);
                        for corner in [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)] {
                            anchor_dot(painter, to_screen(origin, zoom, corner));
                        }
                    }
                    Shape::Ellipse { center, radius, .. } => {
                        for offset in [
                            Vec2::new(0.0, -radius.y),
                            Vec2::new(radius.x, 0.0),
                            Vec2::new(0.0, radius.y),
                            Vec2::new(-radius.x, 0.0),
                        ] {
                            anchor_dot(painter, to_screen(origin, zoom, *center + offset));
                        }
                    }
                    Shape::Polygon {
                        center,
                        radius,
                        sides,
                        star_inner,
                        angle_rad,
                    } => {
                        for vertex in
                            Obj::polygon_vertices(*center, *radius, *sides, *star_inner, *angle_rad)
                        {
                            anchor_dot(painter, to_screen(origin, zoom, vertex));
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    let fallback_gradient = match &obj.kind {
        Shape::Gradient { from, to, .. } => Some(GradientFill::new(*from, *to)),
        _ => None,
    };
    let active_grad = obj.gradient.as_ref().or(fallback_gradient.as_ref());
    if !preview_mode
        && app.selected_layer == layer_index
        && app.is_selected(obj_index)
        && let Some(gradient) = active_grad
        && let Some((start, end)) = gradient_handle_points(obj, gradient)
    {
        let start_screen = to_screen(origin, zoom, start);
        let end_screen = to_screen(origin, zoom, end);
        let hovered_grad = app
            .cursor_doc_pos
            .and_then(|pos| hit_test_gradient_handle(app, pos));
        let active_drag_grad = app.drag.as_ref().map(|d| d.kind);
        let bar_hot = hovered_grad == Some(GradientHandle::Bar)
            || active_drag_grad == Some(DragKind::GradientBar);
        painter.line_segment(
            [start_screen, end_screen],
            Stroke::new(
                if bar_hot { 3.5 } else { 2.5 },
                Color32::BLACK.gamma_multiply(0.55),
            ),
        );
        painter.line_segment(
            [start_screen, end_screen],
            Stroke::new(
                if bar_hot { 2.2 } else { 1.5 },
                if bar_hot {
                    app.palette.selection
                } else {
                    app.palette.accent
                },
            ),
        );
        let stop_count = gradient.active_stop_count();
        for si in 1..stop_count.saturating_sub(1) {
            let stop = gradient.stop_at(si);
            let pt = start_screen.lerp(end_screen, stop.offset);
            painter.circle_filled(pt, 4.0, Color32::WHITE);
            painter.circle_filled(pt, 2.5, stop.color);
        }
        for (handle_kind, drag_kind, point, color) in [
            (
                GradientHandle::Start,
                DragKind::GradientStart,
                start_screen,
                gradient.start,
            ),
            (
                GradientHandle::End,
                DragKind::GradientEnd,
                end_screen,
                gradient.end,
            ),
        ] {
            let hot = hovered_grad == Some(handle_kind) || active_drag_grad == Some(drag_kind);
            let radius = if hot { 7.5 } else { 6.5 };
            if hot {
                painter.circle_stroke(point, radius + 2.5, Stroke::new(1.5, app.palette.selection));
            }
            painter.circle_filled(point, radius, Color32::WHITE);
            painter.circle_filled(point, radius - 2.0, color);
            painter.circle_stroke(
                point,
                radius,
                Stroke::new(
                    1.2,
                    if hot {
                        app.palette.selection
                    } else {
                        Color32::from_rgb(20, 22, 26)
                    },
                ),
            );
        }
    }
}
