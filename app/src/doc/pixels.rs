use serde::{Deserialize, Serialize};

/// Copy-on-write pixel buffer backed by `Arc<Vec<u8>>`.
///
/// Cloning (such as during `Document::snapshot` for undo/redo) is an O(1)
/// atomic reference-count increment; mutation via `DerefMut` calls
/// `Arc::make_mut` so untouched bitmaps share storage across snapshots.
#[derive(Clone, Debug, Eq, Default)]
pub struct CowPixels(std::sync::Arc<Vec<u8>>);

impl PartialEq for CowPixels {
    fn eq(&self, other: &Self) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &other.0) || *self.0 == *other.0
    }
}

impl PartialEq<Vec<u8>> for CowPixels {
    fn eq(&self, other: &Vec<u8>) -> bool {
        *self.0 == *other
    }
}

impl From<Vec<u8>> for CowPixels {
    fn from(v: Vec<u8>) -> Self {
        Self(std::sync::Arc::new(v))
    }
}

impl std::ops::Deref for CowPixels {
    type Target = Vec<u8>;
    fn deref(&self) -> &Self::Target {
        &self.0
    }
}

impl std::ops::DerefMut for CowPixels {
    fn deref_mut(&mut self) -> &mut Self::Target {
        std::sync::Arc::make_mut(&mut self.0)
    }
}

impl Serialize for CowPixels {
    fn serialize<S: serde::Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let bytes = self.0.as_slice();
        if bytes.len() >= 1024 && bytes.len().is_multiple_of(4) {
            // Compact RGBA run-length encoding ("fc:rle1:<hex>"): compresses mostly-transparent
            // 1920x1080 Paint Layers from ~25 MB JSON arrays down to a few KB.
            let mut out = String::from("fc:rle1:");
            let mut i = 0usize;
            while i < bytes.len() {
                let px = [bytes[i], bytes[i + 1], bytes[i + 2], bytes[i + 3]];
                let mut run = 1u32;
                while i + (run as usize) * 4 < bytes.len() && run < 65_535 {
                    let j = i + (run as usize) * 4;
                    if [bytes[j], bytes[j + 1], bytes[j + 2], bytes[j + 3]] == px {
                        run += 1;
                    } else {
                        break;
                    }
                }
                use std::fmt::Write;
                let _ = write!(
                    out,
                    "{:04x}{:02x}{:02x}{:02x}{:02x}",
                    run, px[0], px[1], px[2], px[3]
                );
                i += (run as usize) * 4;
            }
            return serializer.serialize_str(&out);
        }
        self.0.serialize(serializer)
    }
}

impl<'de> Deserialize<'de> for CowPixels {
    fn deserialize<D: serde::Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        #[derive(Deserialize)]
        #[serde(untagged)]
        enum Repr {
            Encoded(String),
            Raw(Vec<u8>),
        }
        match Repr::deserialize(deserializer)? {
            Repr::Raw(v) => Ok(Self(std::sync::Arc::new(v))),
            Repr::Encoded(s) => {
                let payload = s.strip_prefix("fc:rle1:").ok_or_else(|| {
                    serde::de::Error::custom("unsupported CowPixels encoding prefix")
                })?;
                if !payload.len().is_multiple_of(12) {
                    return Err(serde::de::Error::custom("malformed CowPixels RLE length"));
                }
                let mut out = Vec::new();
                let (chunks, _) = payload.as_bytes().as_chunks::<12>();
                for chunk in chunks {
                    let hex_str = std::str::from_utf8(chunk)
                        .map_err(|e| serde::de::Error::custom(format!("utf8: {e}")))?;
                    let run = u16::from_str_radix(&hex_str[0..4], 16)
                        .map_err(|e| serde::de::Error::custom(format!("run: {e}")))?;
                    let r = u8::from_str_radix(&hex_str[4..6], 16)
                        .map_err(|e| serde::de::Error::custom(format!("r: {e}")))?;
                    let g = u8::from_str_radix(&hex_str[6..8], 16)
                        .map_err(|e| serde::de::Error::custom(format!("g: {e}")))?;
                    let b = u8::from_str_radix(&hex_str[8..10], 16)
                        .map_err(|e| serde::de::Error::custom(format!("b: {e}")))?;
                    let a = u8::from_str_radix(&hex_str[10..12], 16)
                        .map_err(|e| serde::de::Error::custom(format!("a: {e}")))?;
                    for _ in 0..run {
                        out.extend_from_slice(&[r, g, b, a]);
                    }
                }
                Ok(Self(std::sync::Arc::new(out)))
            }
        }
    }
}

/// Applies an affine transform to an RGBA bitmap.
///
/// `matrix` is `[a, b, c, d, e, f]` meaning `x' = a x + b y + c`,
/// `y' = d x + e y + f`. Sampling is bilinear and pixels outside the source are
/// transparent. Returns `(pixels, width, height, min_x, min_y)` where the last
/// two are the transformed origin in source units.
pub fn transform_bitmap_pixels(
    pixels: &[u8],
    w: usize,
    h: usize,
    matrix: [f32; 6],
) -> Option<(Vec<u8>, usize, usize, f32, f32)> {
    if w == 0 || h == 0 || pixels.len() < w * h * 4 {
        return None;
    }
    let [a, b, c, d, e, f] = matrix;
    let det = a * e - b * d;
    if det.abs() < 1e-6 {
        return None;
    }
    let corners = [
        (0.0, 0.0),
        (w as f32, 0.0),
        (w as f32, h as f32),
        (0.0, h as f32),
    ]
    .map(|(x, y)| (a * x + b * y + c, d * x + e * y + f));
    let min_x = corners.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let min_y = corners.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let max_x = corners.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let max_y = corners.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    let nw = (max_x - min_x).ceil().max(1.0) as usize;
    let nh = (max_y - min_y).ceil().max(1.0) as usize;
    if nw.saturating_mul(nh) > 64_000_000 {
        return None;
    }
    let inv = [e / det, -b / det, -d / det, a / det];
    let tx = -(inv[0] * c + inv[1] * f);
    let ty = -(inv[2] * c + inv[3] * f);
    let mut out = vec![0u8; nw * nh * 4];
    for j in 0..nh {
        for i in 0..nw {
            let px = i as f32 + 0.5 + min_x;
            let py = j as f32 + 0.5 + min_y;
            let sx = inv[0] * px + inv[1] * py + tx;
            let sy = inv[2] * px + inv[3] * py + ty;
            if sx < 0.0 || sy < 0.0 || sx >= w as f32 || sy >= h as f32 {
                continue;
            }
            let ux = sx - 0.5;
            let uy = sy - 0.5;
            let x0 = ux.floor().clamp(0.0, (w - 1) as f32) as usize;
            let y0 = uy.floor().clamp(0.0, (h - 1) as f32) as usize;
            let x1 = (x0 + 1).min(w - 1);
            let y1 = (y0 + 1).min(h - 1);
            let fx = (ux - x0 as f32).clamp(0.0, 1.0);
            let fy = (uy - y0 as f32).clamp(0.0, 1.0);
            let di = (j * nw + i) * 4;
            for channel in 0..4 {
                let p00 = pixels[(y0 * w + x0) * 4 + channel] as f32;
                let p10 = pixels[(y0 * w + x1) * 4 + channel] as f32;
                let p01 = pixels[(y1 * w + x0) * 4 + channel] as f32;
                let p11 = pixels[(y1 * w + x1) * 4 + channel] as f32;
                let top = p00 + (p10 - p00) * fx;
                let bottom = p01 + (p11 - p01) * fx;
                out[di + channel] = (top + (bottom - top) * fy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Some((out, nw, nh, min_x, min_y))
}

/// Warps an RGBA bitmap into an arbitrary quad.
///
/// `quad` is `[top-left, top-right, bottom-right, bottom-left]` in source pixel
/// coordinates. Each output pixel inside the quad is mapped back with inverse
/// bilinear interpolation (Newton iterations) and sampled bilinearly from the
/// source. Returns `(pixels, width, height, min_x, min_y)`.
pub fn warp_bitmap_quad(
    pixels: &[u8],
    w: usize,
    h: usize,
    quad: [(f32, f32); 4],
) -> Option<(Vec<u8>, usize, usize, f32, f32)> {
    if w == 0 || h == 0 || pixels.len() < w * h * 4 {
        return None;
    }
    let [a, b, c, d] = quad.map(|(x, y)| (x, y));
    let min_x = a.0.min(b.0).min(c.0).min(d.0);
    let min_y = a.1.min(b.1).min(c.1).min(d.1);
    let max_x = a.0.max(b.0).max(c.0).max(d.0);
    let max_y = a.1.max(b.1).max(c.1).max(d.1);
    let nw = (max_x - min_x).ceil().max(1.0) as usize;
    let nh = (max_y - min_y).ceil().max(1.0) as usize;
    if nw.saturating_mul(nh) > 64_000_000 {
        return None;
    }
    let origin = (a.0, a.1);
    let edge_u = (b.0 - a.0, b.1 - a.1);
    let edge_v = (d.0 - a.0, d.1 - a.1);
    let bend = (a.0 - b.0 + c.0 - d.0, a.1 - b.1 + c.1 - d.1);
    let mut out = vec![0u8; nw * nh * 4];
    for j in 0..nh {
        for i in 0..nw {
            let target = (i as f32 + 0.5 + min_x, j as f32 + 0.5 + min_y);
            let (mut u, mut v) = (0.5_f32, 0.5_f32);
            for _ in 0..10 {
                let px = origin.0 + edge_u.0 * u + edge_v.0 * v + bend.0 * u * v;
                let py = origin.1 + edge_u.1 * u + edge_v.1 * v + bend.1 * u * v;
                let error = (target.0 - px, target.1 - py);
                let ju = (edge_u.0 + bend.0 * v, edge_u.1 + bend.1 * v);
                let jv = (edge_v.0 + bend.0 * u, edge_v.1 + bend.1 * u);
                let det = ju.0 * jv.1 - ju.1 * jv.0;
                if det.abs() < 1e-9 {
                    break;
                }
                let du = (error.0 * jv.1 - error.1 * jv.0) / det;
                let dv = (ju.0 * error.1 - ju.1 * error.0) / det;
                u += du;
                v += dv;
                if du.abs() < 1e-5 && dv.abs() < 1e-5 {
                    break;
                }
            }
            if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                continue;
            }
            let sx = u * w as f32;
            let sy = v * h as f32;
            if sx < 0.0 || sy < 0.0 || sx >= w as f32 || sy >= h as f32 {
                continue;
            }
            let ux = sx - 0.5;
            let uy = sy - 0.5;
            let x0 = ux.floor().clamp(0.0, (w - 1) as f32) as usize;
            let y0 = uy.floor().clamp(0.0, (h - 1) as f32) as usize;
            let x1 = (x0 + 1).min(w - 1);
            let y1 = (y0 + 1).min(h - 1);
            let fx = (ux - x0 as f32).clamp(0.0, 1.0);
            let fy = (uy - y0 as f32).clamp(0.0, 1.0);
            let di = (j * nw + i) * 4;
            for channel in 0..4 {
                let p00 = pixels[(y0 * w + x0) * 4 + channel] as f32;
                let p10 = pixels[(y0 * w + x1) * 4 + channel] as f32;
                let p01 = pixels[(y1 * w + x0) * 4 + channel] as f32;
                let p11 = pixels[(y1 * w + x1) * 4 + channel] as f32;
                let top = p00 + (p10 - p00) * fx;
                let bottom = p01 + (p11 - p01) * fx;
                out[di + channel] = (top + (bottom - top) * fy).round().clamp(0.0, 255.0) as u8;
            }
        }
    }
    Some((out, nw, nh, min_x, min_y))
}

/// Warps an RGBA bitmap through a `cols x rows` mesh.
///
/// `handles` holds `(cols + 1) * (rows + 1)` destination positions in source
/// pixel coordinates, row-major. Each cell maps its source sub-rectangle with
/// inverse bilinear interpolation, so dragging one mesh point bends only the
/// neighbouring quadrants.
pub fn warp_bitmap_grid(
    pixels: &[u8],
    w: usize,
    h: usize,
    handles: &[(f32, f32)],
    cols: usize,
    rows: usize,
) -> Option<(Vec<u8>, usize, usize, f32, f32)> {
    if w == 0 || h == 0 || pixels.len() < w * h * 4 || cols == 0 || rows == 0 {
        return None;
    }
    if handles.len() < (cols + 1) * (rows + 1) {
        return None;
    }
    let min_x = handles.iter().map(|p| p.0).fold(f32::MAX, f32::min);
    let min_y = handles.iter().map(|p| p.1).fold(f32::MAX, f32::min);
    let max_x = handles.iter().map(|p| p.0).fold(f32::MIN, f32::max);
    let max_y = handles.iter().map(|p| p.1).fold(f32::MIN, f32::max);
    let nw = (max_x - min_x).ceil().max(1.0) as usize;
    let nh = (max_y - min_y).ceil().max(1.0) as usize;
    if nw.saturating_mul(nh) > 64_000_000 {
        return None;
    }
    let mut out = vec![0u8; nw * nh * 4];
    for row in 0..rows {
        for col in 0..cols {
            let base = row * (cols + 1) + col;
            let quad = [
                handles[base],
                handles[base + 1],
                handles[base + cols + 2],
                handles[base + cols + 1],
            ];
            let source_x0 = col as f32 / cols as f32 * w as f32;
            let source_x1 = (col + 1) as f32 / cols as f32 * w as f32;
            let source_y0 = row as f32 / rows as f32 * h as f32;
            let source_y1 = (row + 1) as f32 / rows as f32 * h as f32;
            let cell_min_x = quad.iter().map(|p| p.0).fold(f32::MAX, f32::min).max(min_x);
            let cell_min_y = quad.iter().map(|p| p.1).fold(f32::MAX, f32::min).max(min_y);
            let cell_max_x = quad.iter().map(|p| p.0).fold(f32::MIN, f32::max).min(max_x);
            let cell_max_y = quad.iter().map(|p| p.1).fold(f32::MIN, f32::max).min(max_y);
            let origin = quad[0];
            let edge_u = (quad[1].0 - origin.0, quad[1].1 - origin.1);
            let edge_v = (quad[3].0 - origin.0, quad[3].1 - origin.1);
            let bend = (
                origin.0 - quad[1].0 + quad[2].0 - quad[3].0,
                origin.1 - quad[1].1 + quad[2].1 - quad[3].1,
            );
            for j in (cell_min_y.floor() as isize).max(0) as usize
                ..=(cell_max_y.ceil() as usize).min(nh - 1)
            {
                for i in (cell_min_x.floor() as isize).max(0) as usize
                    ..=(cell_max_x.ceil() as usize).min(nw - 1)
                {
                    let target = (i as f32 + 0.5, j as f32 + 0.5);
                    let (mut u, mut v) = (0.5_f32, 0.5_f32);
                    for _ in 0..10 {
                        let px = origin.0 + edge_u.0 * u + edge_v.0 * v + bend.0 * u * v;
                        let py = origin.1 + edge_u.1 * u + edge_v.1 * v + bend.1 * u * v;
                        let error = (target.0 - px, target.1 - py);
                        let ju = (edge_u.0 + bend.0 * v, edge_u.1 + bend.1 * v);
                        let jv = (edge_v.0 + bend.0 * u, edge_v.1 + bend.1 * u);
                        let det = ju.0 * jv.1 - ju.1 * jv.0;
                        if det.abs() < 1e-9 {
                            break;
                        }
                        let du = (error.0 * jv.1 - error.1 * jv.0) / det;
                        let dv = (ju.0 * error.1 - ju.1 * error.0) / det;
                        u += du;
                        v += dv;
                        if du.abs() < 1e-5 && dv.abs() < 1e-5 {
                            break;
                        }
                    }
                    if !(0.0..=1.0).contains(&u) || !(0.0..=1.0).contains(&v) {
                        continue;
                    }
                    let sx = source_x0 + u * (source_x1 - source_x0);
                    let sy = source_y0 + v * (source_y1 - source_y0);
                    if sx < 0.0 || sy < 0.0 || sx >= w as f32 || sy >= h as f32 {
                        continue;
                    }
                    let ux = sx - 0.5;
                    let uy = sy - 0.5;
                    let x0 = ux.floor().clamp(0.0, (w - 1) as f32) as usize;
                    let y0 = uy.floor().clamp(0.0, (h - 1) as f32) as usize;
                    let x1 = (x0 + 1).min(w - 1);
                    let y1 = (y0 + 1).min(h - 1);
                    let fx = (ux - x0 as f32).clamp(0.0, 1.0);
                    let fy = (uy - y0 as f32).clamp(0.0, 1.0);
                    let di = (j * nw + i) * 4;
                    for channel in 0..4 {
                        let p00 = pixels[(y0 * w + x0) * 4 + channel] as f32;
                        let p10 = pixels[(y0 * w + x1) * 4 + channel] as f32;
                        let p01 = pixels[(y1 * w + x0) * 4 + channel] as f32;
                        let p11 = pixels[(y1 * w + x1) * 4 + channel] as f32;
                        let top = p00 + (p10 - p00) * fx;
                        let bottom = p01 + (p11 - p01) * fx;
                        out[di + channel] =
                            (top + (bottom - top) * fy).round().clamp(0.0, 255.0) as u8;
                    }
                }
            }
        }
    }
    Some((out, nw, nh, min_x, min_y))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn identity_transform_preserves_pixels() {
        let source = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        let (pixels, w, h, x, y) =
            transform_bitmap_pixels(&source, 2, 2, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0])
                .expect("identity is invertible");
        assert_eq!((w, h), (2, 2));
        assert_eq!((x, y), (0.0, 0.0));
        assert_eq!(pixels, source);
    }

    #[test]
    fn ninety_degree_rotation_moves_pixels_exactly() {
        // red(0,0), green(1,0), blue(0,1), white(1,1)
        let source = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        // Clockwise: x' = -y + 2, y' = x.
        let (pixels, w, h, _, _) =
            transform_bitmap_pixels(&source, 2, 2, [0.0, -1.0, 2.0, 1.0, 0.0, 0.0])
                .expect("rotation is invertible");
        assert_eq!((w, h), (2, 2));
        assert_eq!(
            pixels,
            vec![
                0, 0, 255, 255, // blue
                255, 0, 0, 255, // red
                255, 255, 255, 255, // white
                0, 255, 0, 255, // green
            ]
        );
    }

    #[test]
    fn degenerate_matrix_is_rejected() {
        assert!(transform_bitmap_pixels(&[0; 16], 2, 2, [0.0; 6]).is_none());
        assert!(transform_bitmap_pixels(&[], 0, 0, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0]).is_none());
    }

    #[test]
    fn quad_warp_identity_preserves_pixels() {
        let source = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        let (pixels, w, h, _, _) = warp_bitmap_quad(
            &source,
            2,
            2,
            [(0.0, 0.0), (2.0, 0.0), (2.0, 2.0), (0.0, 2.0)],
        )
        .expect("identity quad");
        assert_eq!((w, h), (2, 2));
        assert_eq!(pixels, source);
    }

    #[test]
    fn quad_warp_covers_the_stretched_quad_bounds() {
        let source = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        let (_, w, h, min_x, min_y) = warp_bitmap_quad(
            &source,
            2,
            2,
            [(0.0, 0.0), (4.0, 0.0), (4.0, 4.0), (0.0, 4.0)],
        )
        .expect("stretched quad");
        assert_eq!((w, h), (4, 4));
        assert_eq!((min_x, min_y), (0.0, 0.0));
    }

    #[test]
    fn grid_warp_identity_preserves_pixels() {
        let source = vec![
            255, 0, 0, 255, 0, 255, 0, 255, 0, 0, 255, 255, 255, 255, 255, 255,
        ];
        let handles = [
            (0.0, 0.0),
            (1.0, 0.0),
            (2.0, 0.0),
            (0.0, 1.0),
            (1.0, 1.0),
            (2.0, 1.0),
            (0.0, 2.0),
            (1.0, 2.0),
            (2.0, 2.0),
        ];
        let (pixels, w, h, _, _) =
            warp_bitmap_grid(&source, 2, 2, &handles, 2, 2).expect("identity grid");
        assert_eq!((w, h), (2, 2));
        assert_eq!(pixels, source);
    }

    #[test]
    fn grid_warp_rejects_a_short_handle_list() {
        assert!(warp_bitmap_grid(&[0; 16], 2, 2, &[(0.0, 0.0)], 1, 1).is_none());
    }
}
