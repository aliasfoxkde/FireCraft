//! Image-to-Vector (`img2svg`-inspired) bitmap tracing: auto-detects smooth gradients or
//! quantizes colors, traces region contours, simplifies via Douglas-Peucker, and fits smooth
//! cubic Bézier handles into editable FireCraft `Shape::Path` / `Shape::Group` objects.

use super::*;
use crate::doc::{GradientFill, GradientKind, PathHandles};
use serde::{Deserialize, Serialize};
use std::collections::{HashMap, VecDeque};

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
pub struct TraceOptions {
    pub max_colors: usize,
    pub simplify_tolerance: f32,
    pub smooth_curves: bool,
    pub min_area_px: usize,
}

impl Default for TraceOptions {
    fn default() -> Self {
        Self {
            max_colors: 6,
            simplify_tolerance: 1.5,
            smooth_curves: true,
            min_area_px: 8,
        }
    }
}

impl FireCraft {
    /// Vectorize the currently selected `Shape::Bitmap` into editable vector paths (or a smooth
    /// gradient rectangle when a linear gradient is detected), pushing one Undo step.
    pub fn trace_selected_bitmap_to_vector(&mut self, opts: TraceOptions) -> usize {
        if !self
            .code_workspace
            .extension_enabled("org.firecraft.img2svg")
        {
            self.status = "Enable the img2svg extension to trace bitmaps".to_string();
            return 0;
        }
        let Some(obj) = self.selected_object() else {
            self.status = "Select a Bitmap image first to Trace to Vector".to_string();
            return 0;
        };
        let Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } = &obj.kind
        else {
            self.status = "Trace to Vector requires a selected Bitmap object".to_string();
            return 0;
        };
        let pw = (pixel_size.x.round() as usize).max(1);
        let ph = (pixel_size.y.round() as usize).max(1);
        if pixels.len() < pw * ph * 4 {
            return 0;
        }
        let traced = vectorize_rgba_to_objects(pixels, pw, ph, *at, *size, opts);
        if traced.is_empty() {
            self.status = "Trace to Vector: no visible shapes found in bitmap".to_string();
            return 0;
        }
        let count = traced.len();
        self.push_undo("Trace Bitmap to Vector");
        let new_obj = if traced.len() == 1 {
            traced.into_iter().next().unwrap_or_else(|| {
                Obj::new(
                    Shape::Group {
                        children: Vec::new(),
                    },
                    None,
                    None,
                )
            })
        } else {
            let mut grp = Obj::new(Shape::Group { children: traced }, None, None);
            grp.name = format!("{} (Traced Vector)", obj.name);
            grp
        };
        let new_idx = self.push_object(new_obj);
        self.select_single(Some(new_idx));
        self.status = format!("Traced bitmap into {count} editable vector shape(s)");
        count
    }
}

pub fn vectorize_rgba_to_objects(
    pixels: &[u8],
    pw: usize,
    ph: usize,
    at: Vec2,
    size: Vec2,
    opts: TraceOptions,
) -> Vec<Obj> {
    if pw == 0 || ph == 0 || pixels.len() < pw * ph * 4 {
        return Vec::new();
    }
    // Downsample very large bitmaps to <= 160px longest side for responsive interactive tracing.
    let max_dim = pw.max(ph);
    let step = (max_dim / 160).max(1);
    let gw = pw.div_ceil(step);
    let gh = ph.div_ceil(step);
    let mut grid = vec![[0u8; 4]; gw * gh];
    for gy in 0..gh {
        let sy = (gy * step).min(ph - 1);
        for gx in 0..gw {
            let sx = (gx * step).min(pw - 1);
            let off = (sy * pw + sx) * 4;
            grid[gy * gw + gx] = [
                pixels[off],
                pixels[off + 1],
                pixels[off + 2],
                pixels[off + 3],
            ];
        }
    }

    // 1. Detect clean horizontal or vertical gradient (img2svg gradient fast-path).
    if let Some(grad) = detect_linear_gradient(&grid, gw, gh) {
        let mut o = Obj::new(
            Shape::Rect {
                min: at,
                max: at + size,
                corner_radius: 0.0,
                filled: true,
            },
            Some(grad.start),
            None,
        );
        o.gradient = Some(grad);
        o.name = "Traced Gradient".to_string();
        return vec![o];
    }

    // 2. Quantize opaque pixels to top-K palette colors (5-bit bucketed histogram).
    let palette = extract_palette(&grid, opts.max_colors.clamp(2, 16));
    if palette.is_empty() {
        return Vec::new();
    }

    let mut labels = vec![usize::MAX; gw * gh];
    for (i, px) in grid.iter().enumerate() {
        if px[3] < 24 {
            continue;
        }
        let rgb = [px[0], px[1], px[2]];
        let mut best_idx = 0usize;
        let mut best_d = u32::MAX;
        for (pi, &pal) in palette.iter().enumerate() {
            let dr = rgb[0] as i32 - pal[0] as i32;
            let dg = rgb[1] as i32 - pal[1] as i32;
            let db = rgb[2] as i32 - pal[2] as i32;
            let d = (dr * dr + dg * dg + db * db) as u32;
            if d < best_d {
                best_d = d;
                best_idx = pi;
            }
        }
        labels[i] = best_idx;
    }

    // 3. Connected-component extraction + outer contour tracing per color.
    let scale_x = size.x / gw as f32;
    let scale_y = size.y / gh as f32;
    let mut visited = vec![false; gw * gh];
    let mut objects = Vec::new();

    for y in 0..gh {
        for x in 0..gw {
            let start = y * gw + x;
            let color_idx = labels[start];
            if color_idx == usize::MAX || visited[start] {
                continue;
            }
            let mut component = Vec::new();
            let mut queue = VecDeque::new();
            visited[start] = true;
            queue.push_back((x, y));
            let mut min_x = x;
            let mut min_y = y;
            let mut max_x = x;
            let mut max_y = y;
            while let Some((cx, cy)) = queue.pop_front() {
                component.push((cx, cy));
                min_x = min_x.min(cx);
                min_y = min_y.min(cy);
                max_x = max_x.max(cx);
                max_y = max_y.max(cy);
                for (nx, ny) in [
                    cx.checked_sub(1).map(|v| (v, cy)),
                    (cx + 1 < gw).then_some((cx + 1, cy)),
                    cy.checked_sub(1).map(|v| (cx, v)),
                    (cy + 1 < gh).then_some((cx, cy + 1)),
                ]
                .into_iter()
                .flatten()
                {
                    let ni = ny * gw + nx;
                    if !visited[ni] && labels[ni] == color_idx {
                        visited[ni] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
            if component.len() < opts.min_area_px {
                continue;
            }
            let rw = max_x - min_x + 1;
            let rh = max_y - min_y + 1;
            let mut mask = vec![false; rw * rh];
            for &(cx, cy) in &component {
                mask[(cy - min_y) * rw + (cx - min_x)] = true;
            }
            let raw_loop = trace_outer_boundary(&mask, rw, rh);
            if raw_loop.len() < 3 {
                continue;
            }
            let to_doc_pts = |loop_pts: Vec<(f32, f32)>| -> Vec<Vec2> {
                loop_pts
                    .into_iter()
                    .map(|(px, py)| {
                        Vec2::new(
                            at.x + (min_x as f32 + px) * scale_x,
                            at.y + (min_y as f32 + py) * scale_y,
                        )
                    })
                    .collect()
            };
            let doc_pts = to_doc_pts(raw_loop);
            let tol = opts.simplify_tolerance.max(0.25);
            let simplified = douglas_peucker_closed(&doc_pts, tol);
            if simplified.len() < 3 {
                continue;
            }
            let handles = if opts.smooth_curves {
                fit_smooth_handles(&simplified)
            } else {
                vec![PathHandles::default(); simplified.len()]
            };
            // Extract enclosed interior holes so rings/donuts stay transparent inside.
            let hole_loops = extract_interior_holes(&mask, rw, rh);
            let path_holes: Vec<Vec<Vec2>> = hole_loops
                .into_iter()
                .filter_map(|hl| {
                    let hd = douglas_peucker_closed(&to_doc_pts(hl), tol);
                    (hd.len() >= 3).then_some(hd)
                })
                .collect();
            let rgb = palette[color_idx];
            let avg_alpha = (component
                .iter()
                .map(|&(cx, cy)| u64::from(grid[cy * gw + cx][3]))
                .sum::<u64>()
                / component.len() as u64) as u8;
            let mut obj = Obj::new(
                Shape::Path {
                    points: simplified,
                    closed: true,
                    handles,
                },
                Some(Color32::from_rgba_unmultiplied(
                    rgb[0], rgb[1], rgb[2], avg_alpha,
                )),
                None,
            );
            obj.path_holes = path_holes;
            obj.name = format!("Traced #{}", objects.len() + 1);
            objects.push((component.len(), obj));
        }
    }

    // Paint larger background regions first, smaller foreground details on top.
    objects.sort_by_key(|a| std::cmp::Reverse(a.0));
    objects.into_iter().map(|(_, o)| o).collect()
}

fn detect_linear_gradient(grid: &[[u8; 4]], gw: usize, gh: usize) -> Option<GradientFill> {
    if gw < 8 || gh < 8 {
        return None;
    }
    let avg_col = |xs: &[usize], ys: &[usize]| -> Option<[u8; 3]> {
        let mut r = 0u64;
        let mut g = 0u64;
        let mut b = 0u64;
        let mut n = 0u64;
        for &y in ys {
            for &x in xs {
                let px = grid[y * gw + x];
                if px[3] < 240 {
                    return None;
                }
                r += u64::from(px[0]);
                g += u64::from(px[1]);
                b += u64::from(px[2]);
                n += 1;
            }
        }
        (n > 0).then_some([(r / n) as u8, (g / n) as u8, (b / n) as u8])
    };
    let all_x: Vec<usize> = (0..gw).collect();
    let all_y: Vec<usize> = (0..gh).collect();
    let left = avg_col(&[0], &all_y)?;
    let right = avg_col(&[gw - 1], &all_y)?;
    let top = avg_col(&all_x, &[0])?;
    let bottom = avg_col(&all_x, &[gh - 1])?;

    let diff = |a: [u8; 3], b: [u8; 3]| -> i32 {
        (a[0] as i32 - b[0] as i32).abs()
            + (a[1] as i32 - b[1] as i32).abs()
            + (a[2] as i32 - b[2] as i32).abs()
    };
    let lr = diff(left, right);
    let tb = diff(top, bottom);
    if lr < 24 && tb < 24 {
        return None;
    }
    let horizontal = lr >= tb;
    let max_err = if horizontal {
        // Check columns are nearly uniform vertically.
        let mut err = 0i32;
        for x in [0, gw / 2, gw - 1] {
            let p0 = grid[x];
            let p1 = grid[(gh - 1) * gw + x];
            err = err.max(diff([p0[0], p0[1], p0[2]], [p1[0], p1[1], p1[2]]));
        }
        err
    } else {
        let mut err = 0i32;
        for y in [0, gh / 2, gh - 1] {
            let p0 = grid[y * gw];
            let p1 = grid[y * gw + (gw - 1)];
            err = err.max(diff([p0[0], p0[1], p0[2]], [p1[0], p1[1], p1[2]]));
        }
        err
    };
    if max_err > 28 {
        return None;
    }
    let c0 = if horizontal { left } else { top };
    let c2 = if horizontal { right } else { bottom };
    // Verify the candidate linear gradient actually fits sampled interior slices
    // (rejects hard two-color splits such as half-red / half-blue).
    for frac in [0.25_f32, 0.5_f32, 0.75_f32] {
        let sampled = if horizontal {
            let x = ((gw - 1) as f32 * frac).round() as usize;
            avg_col(&[x], &all_y)?
        } else {
            let y = ((gh - 1) as f32 * frac).round() as usize;
            avg_col(&all_x, &[y])?
        };
        let expected = [
            (c0[0] as f32 + (c2[0] as f32 - c0[0] as f32) * frac).round() as u8,
            (c0[1] as f32 + (c2[1] as f32 - c0[1] as f32) * frac).round() as u8,
            (c0[2] as f32 + (c2[2] as f32 - c0[2] as f32) * frac).round() as u8,
        ];
        if diff(sampled, expected) > 36 {
            return None;
        }
    }
    let mid = if horizontal {
        avg_col(&[gw / 2], &all_y)?
    } else {
        avg_col(&all_x, &[gh / 2])?
    };
    let mut g = GradientFill::with_stops(
        GradientKind::Linear,
        &[
            (0.0, Color32::from_rgb(c0[0], c0[1], c0[2])),
            (0.5, Color32::from_rgb(mid[0], mid[1], mid[2])),
            (1.0, Color32::from_rgb(c2[0], c2[1], c2[2])),
        ],
    );
    if horizontal {
        g.start_pos = Vec2::new(0.0, 0.5);
        g.end_pos = Vec2::new(1.0, 0.5);
    }
    Some(g)
}

fn extract_palette(grid: &[[u8; 4]], k: usize) -> Vec<[u8; 3]> {
    let mut buckets: HashMap<u32, (u64, u64, u64, u64)> = HashMap::new();
    for px in grid {
        if px[3] < 24 {
            continue;
        }
        let key = ((px[0] >> 4) as u32) << 8 | ((px[1] >> 4) as u32) << 4 | (px[2] >> 4) as u32;
        let entry = buckets.entry(key).or_insert((0, 0, 0, 0));
        entry.0 += u64::from(px[0]);
        entry.1 += u64::from(px[1]);
        entry.2 += u64::from(px[2]);
        entry.3 += 1;
    }
    let mut list: Vec<(u64, [u8; 3])> = buckets
        .into_values()
        .map(|(r, g, b, n)| (n, [(r / n) as u8, (g / n) as u8, (b / n) as u8]))
        .collect();
    list.sort_by_key(|a| std::cmp::Reverse(a.0));
    let mut chosen: Vec<[u8; 3]> = Vec::with_capacity(k);
    for (_, rgb) in list {
        let too_close = chosen.iter().any(|c| {
            let dr = c[0] as i32 - rgb[0] as i32;
            let dg = c[1] as i32 - rgb[1] as i32;
            let db = c[2] as i32 - rgb[2] as i32;
            dr * dr + dg * dg + db * db < 900
        });
        if !too_close || chosen.is_empty() {
            chosen.push(rgb);
            if chosen.len() >= k {
                break;
            }
        }
    }
    chosen
}

fn trace_outer_boundary(mask: &[bool], w: usize, h: usize) -> Vec<(f32, f32)> {
    // Walk directed boundary edges on the pixel grid starting from the top-leftmost filled cell.
    let mut start_cell = None;
    'outer: for y in 0..h {
        for x in 0..w {
            if mask[y * w + x] {
                start_cell = Some((x, y));
                break 'outer;
            }
        }
    }
    let Some((sx, sy)) = start_cell else {
        return Vec::new();
    };
    let is_filled = |x: isize, y: isize| -> bool {
        x >= 0
            && y >= 0
            && (x as usize) < w
            && (y as usize) < h
            && mask[y as usize * w + x as usize]
    };
    // Trace clockwise around cell corners starting at (sx, sy) heading East (dx=1, dy=0).
    let mut x = sx as isize;
    let mut y = sy as isize;
    let (mut dx, mut dy) = (1isize, 0isize);
    let start_pos = (x, y);
    let start_dir = (dx, dy);
    let mut pts = Vec::new();
    let limit = (w + 2) * (h + 2) * 4;
    for _ in 0..limit {
        pts.push((x as f32, y as f32));
        x += dx;
        y += dy;
        // Turn left/straight/right to keep filled pixels on the right side of the directed edge.
        let left_dir = (dy, -dx);
        let right_dir = (-dy, dx);
        let check_cell = |cx: isize, cy: isize, dir: (isize, isize)| -> bool {
            // Cell to the right of directed edge from (cx,cy) along dir:
            match dir {
                (1, 0) => is_filled(cx, cy),
                (0, 1) => is_filled(cx - 1, cy),
                (-1, 0) => is_filled(cx - 1, cy - 1),
                (0, -1) => is_filled(cx, cy - 1),
                _ => false,
            }
        };
        if check_cell(x, y, left_dir) {
            dx = left_dir.0;
            dy = left_dir.1;
        } else if check_cell(x, y, (dx, dy)) {
            // keep going straight
        } else {
            dx = right_dir.0;
            dy = right_dir.1;
        }
        if (x, y) == start_pos && (dx, dy) == start_dir {
            break;
        }
    }
    pts
}

fn extract_interior_holes(mask: &[bool], rw: usize, rh: usize) -> Vec<Vec<(f32, f32)>> {
    let pw = rw + 2;
    let ph = rh + 2;
    let mut exterior = vec![false; pw * ph];
    let mut queue = VecDeque::new();
    exterior[0] = true;
    queue.push_back((0usize, 0usize));
    while let Some((x, y)) = queue.pop_front() {
        for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
            let nx = x as isize + dx;
            let ny = y as isize + dy;
            if nx < 0 || ny < 0 || nx >= pw as isize || ny >= ph as isize {
                continue;
            }
            let (ux, uy) = (nx as usize, ny as usize);
            if exterior[uy * pw + ux] {
                continue;
            }
            let is_filled =
                ux >= 1 && uy >= 1 && ux <= rw && uy <= rh && mask[(uy - 1) * rw + (ux - 1)];
            if !is_filled {
                exterior[uy * pw + ux] = true;
                queue.push_back((ux, uy));
            }
        }
    }
    let mut seen = vec![false; rw * rh];
    let mut holes = Vec::new();
    for y in 0..rh {
        for x in 0..rw {
            let idx = y * rw + x;
            if mask[idx] || seen[idx] || exterior[(y + 1) * pw + (x + 1)] {
                continue;
            }
            let mut hole_mask = vec![false; rw * rh];
            let mut q = VecDeque::new();
            seen[idx] = true;
            hole_mask[idx] = true;
            q.push_back((x, y));
            while let Some((cx, cy)) = q.pop_front() {
                for (dx, dy) in [(1isize, 0isize), (-1, 0), (0, 1), (0, -1)] {
                    let nx = cx as isize + dx;
                    let ny = cy as isize + dy;
                    if nx < 0 || ny < 0 || nx >= rw as isize || ny >= rh as isize {
                        continue;
                    }
                    let (ux, uy) = (nx as usize, ny as usize);
                    let nidx = uy * rw + ux;
                    if !mask[nidx] && !seen[nidx] && !exterior[(uy + 1) * pw + (ux + 1)] {
                        seen[nidx] = true;
                        hole_mask[nidx] = true;
                        q.push_back((ux, uy));
                    }
                }
            }
            let pts = trace_outer_boundary(&hole_mask, rw, rh);
            if pts.len() >= 3 {
                holes.push(pts);
            }
        }
    }
    holes
}

fn douglas_peucker_closed(pts: &[Vec2], tol: f32) -> Vec<Vec2> {
    if pts.len() <= 4 {
        return pts.to_vec();
    }
    let mut out = douglas_peucker_open(pts, tol);
    if out.len() > 3 && (out[0] - *out.last().unwrap_or(&out[0])).length() < tol {
        out.pop();
    }
    out
}

fn douglas_peucker_open(pts: &[Vec2], tol: f32) -> Vec<Vec2> {
    if pts.len() <= 2 {
        return pts.to_vec();
    }
    let a = pts[0];
    let b = pts[pts.len() - 1];
    let ab = b - a;
    let len_sq = ab.length_sq();
    let mut max_d = 0.0f32;
    let mut idx = 0usize;
    for (i, &p) in pts.iter().enumerate().skip(1).take(pts.len() - 2) {
        let d = if len_sq <= 1e-6 {
            (p - a).length()
        } else {
            ((p.x - a.x) * ab.y - (p.y - a.y) * ab.x).abs() / len_sq.sqrt()
        };
        if d > max_d {
            max_d = d;
            idx = i;
        }
    }
    if max_d > tol {
        let mut left = douglas_peucker_open(&pts[..=idx], tol);
        let right = douglas_peucker_open(&pts[idx..], tol);
        left.pop();
        left.extend(right);
        left
    } else {
        vec![a, b]
    }
}

fn fit_smooth_handles(pts: &[Vec2]) -> Vec<PathHandles> {
    let n = pts.len();
    if n < 3 {
        return vec![PathHandles::default(); n];
    }
    let mut out = Vec::with_capacity(n);
    for i in 0..n {
        let prev = pts[(i + n - 1) % n];
        let curr = pts[i];
        let next = pts[(i + 1) % n];
        let tangent = (next - prev) * 0.16;
        let max_in = (curr - prev).length() * 0.35;
        let max_out = (next - curr).length() * 0.35;
        let incoming = if tangent.length() > max_in && tangent.length() > 1e-4 {
            -tangent.normalized() * max_in
        } else {
            -tangent
        };
        let outgoing = if tangent.length() > max_out && tangent.length() > 1e-4 {
            tangent.normalized() * max_out
        } else {
            tangent
        };
        out.push(PathHandles { incoming, outgoing });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vectorize_rgba_traces_shape_and_detects_gradient() {
        // 16x16 horizontal red->blue gradient should trace to 1 gradient Rect.
        let mut grad_px = Vec::with_capacity(16 * 16 * 4);
        for _y in 0..16 {
            for x in 0..16 {
                let t = x as f32 / 15.0;
                grad_px.extend_from_slice(&[((1.0 - t) * 255.0) as u8, 0, (t * 255.0) as u8, 255]);
            }
        }
        let grad_objs = vectorize_rgba_to_objects(
            &grad_px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(160.0, 160.0),
            TraceOptions::default(),
        );
        assert_eq!(grad_objs.len(), 1);
        assert!(grad_objs[0].gradient.is_some());

        // 16x16 solid square on transparent background should trace to a closed Path.
        let mut box_px = vec![0u8; 16 * 16 * 4];
        for y in 4..12 {
            for x in 4..12 {
                let off = (y * 16 + x) * 4;
                box_px[off..off + 4].copy_from_slice(&[20, 200, 80, 255]);
            }
        }
        let path_objs = vectorize_rgba_to_objects(
            &box_px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(160.0, 160.0),
            TraceOptions::default(),
        );
        assert_eq!(path_objs.len(), 1);
        assert!(matches!(
            path_objs[0].kind,
            Shape::Path { closed: true, .. }
        ));
    }

    #[test]
    fn trace_preserves_alpha_and_traces_l_shape_concave_corner() {
        // Semitransparent 8x8 block (alpha=128) must retain alpha ~128 instead of becoming opaque.
        let mut alpha_px = vec![0u8; 16 * 16 * 4];
        for y in 4..12 {
            for x in 4..12 {
                let off = (y * 16 + x) * 4;
                alpha_px[off..off + 4].copy_from_slice(&[20, 120, 220, 128]);
            }
        }
        let traced = vectorize_rgba_to_objects(
            &alpha_px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(160.0, 160.0),
            TraceOptions::default(),
        );
        assert_eq!(traced.len(), 1);
        let fill_a = traced[0].fill.expect("fill").a();
        assert!(
            (fill_a as i16 - 128).abs() <= 2,
            "expected alpha near 128, got {fill_a}"
        );

        // Concave L-shape boundary must include the inner corner (2, 2).
        let mask = [
            true, true, false, false, true, true, false, false, true, true, true, true, true, true,
            true, true,
        ];
        let loop_pts = trace_outer_boundary(&mask, 4, 4);
        assert!(
            loop_pts
                .iter()
                .any(|&(x, y)| (x - 2.0).abs() < 0.01 && (y - 2.0).abs() < 0.01),
            "concave L-shape contour must visit inner corner (2, 2), got {loop_pts:?}"
        );
    }

    #[test]
    fn hard_two_color_split_is_not_detected_as_linear_gradient() {
        let mut split_px = vec![0u8; 16 * 16 * 4];
        for y in 0..16 {
            for x in 0..16 {
                let off = (y * 16 + x) * 4;
                let col = if x < 8 {
                    [255, 0, 0, 255]
                } else {
                    [0, 0, 255, 255]
                };
                split_px[off..off + 4].copy_from_slice(&col);
            }
        }
        let objs = vectorize_rgba_to_objects(
            &split_px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(160.0, 160.0),
            TraceOptions::default(),
        );
        assert!(
            objs.iter().all(|o| o.gradient.is_none()),
            "hard two-color split must fall back to separate vector regions, not a gradient"
        );
        assert_eq!(objs.len(), 2);
    }

    #[test]
    fn trace_donut_emits_interior_path_hole() {
        let mut px = vec![0u8; 16 * 16 * 4];
        for y in 2..14 {
            for x in 2..14 {
                if (6..10).contains(&x) && (6..10).contains(&y) {
                    continue;
                }
                let off = (y * 16 + x) * 4;
                px[off..off + 4].copy_from_slice(&[240, 120, 40, 255]);
            }
        }
        let objs = vectorize_rgba_to_objects(
            &px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(160.0, 160.0),
            TraceOptions::default(),
        );
        assert_eq!(objs.len(), 1);
        assert_eq!(
            objs[0].path_holes.len(),
            1,
            "donut/ring trace must preserve its transparent interior hole in path_holes"
        );
    }

    #[test]
    fn trace_selected_bitmap_preserves_original_and_is_single_undo_step() {
        let mut px = vec![0u8; 16 * 16 * 4];
        for y in 2..14 {
            for x in 2..14 {
                let off = (y * 16 + x) * 4;
                px[off..off + 4].copy_from_slice(&[30, 140, 220, 255]);
            }
        }
        // Determinism: tracing identical pixels twice yields identical object count and bounds.
        let run1 = vectorize_rgba_to_objects(
            &px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(64.0, 64.0),
            TraceOptions::default(),
        );
        let run2 = vectorize_rgba_to_objects(
            &px,
            16,
            16,
            Vec2::ZERO,
            Vec2::new(64.0, 64.0),
            TraceOptions::default(),
        );
        assert_eq!(run1.len(), run2.len());
        assert_eq!(run1[0].bounds(), run2[0].bounds());

        let mut app = FireCraft::new(None);
        let bm = Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: px.into(),
                size: Vec2::new(64.0, 64.0),
                pixel_size: Vec2::new(16.0, 16.0),
            },
            None,
            None,
        );
        let idx = app.push_object(bm);
        app.select_single(Some(idx));
        let added = app.trace_selected_bitmap_to_vector(TraceOptions::default());
        assert!(added >= 1);
        assert_eq!(app.doc().page().layers[0].objects.len(), 1 + added);
        assert!(matches!(
            app.doc().page().layers[0].objects[0].kind,
            Shape::Bitmap { .. }
        ));
        app.undo_action();
        assert_eq!(
            app.doc().page().layers[0].objects.len(),
            1,
            "single undo must remove all traced vector objects and keep the original bitmap"
        );
    }

    #[test]
    fn trace_action_is_unavailable_when_img2svg_is_disabled() {
        let mut app = FireCraft::new(None);
        app.code_workspace
            .set_extension_enabled("org.firecraft.img2svg", false);
        assert_eq!(
            app.trace_selected_bitmap_to_vector(TraceOptions::default()),
            0
        );
        assert!(app.status.contains("Enable the img2svg extension"));
    }
}
