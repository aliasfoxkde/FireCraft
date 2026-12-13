//! Minimal PSD import: the flattened composite image only (no layers).
//!
//! Supports PSD v1, 8/16-bit depth, color modes RGB (3/4 channels),
//! Grayscale, Bitmap (1-bit), and CMYK (naive Adobe inversion), with raw
//! or PackBits (RLE) image data. Layered files open as their flattened
//! composite. PSB (v2), Indexed, Duotone, and Lab return a clear error.

use super::{Document, Obj, Shape};
use eframe::egui::Vec2;

const MAX_PIXELS: u64 = 100_000_000;

struct Reader<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> Reader<'a> {
    fn take(&mut self, n: usize) -> Result<&'a [u8], String> {
        let end = self
            .pos
            .checked_add(n)
            .filter(|e| *e <= self.bytes.len())
            .ok_or_else(|| "PSD data is truncated".to_string())?;
        let out = &self.bytes[self.pos..end];
        self.pos = end;
        Ok(out)
    }
    fn u16(&mut self) -> Result<u16, String> {
        let b = self.take(2)?;
        Ok(u16::from_be_bytes([b[0], b[1]]))
    }
    fn u32(&mut self) -> Result<u32, String> {
        let b = self.take(4)?;
        Ok(u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
    }
    fn skip_section(&mut self) -> Result<(), String> {
        let len = self.u32()? as usize;
        self.take(len)?;
        Ok(())
    }
}

fn packbits_decode(src: &[u8], expected: usize) -> Result<Vec<u8>, String> {
    let mut out = Vec::with_capacity(expected);
    let mut i = 0usize;
    while i < src.len() && out.len() < expected {
        let header = src[i] as i8;
        i += 1;
        if header >= 0 {
            let n = header as usize + 1;
            if i + n > src.len() {
                return Err("PSD PackBits data is truncated".to_string());
            }
            out.extend_from_slice(&src[i..i + n]);
            i += n;
        } else if header != -128 {
            let n = (1 - i32::from(header)) as usize;
            if i >= src.len() {
                return Err("PSD PackBits data is truncated".to_string());
            }
            let v = src[i];
            i += 1;
            out.extend(std::iter::repeat_n(v, n));
        }
    }
    if out.len() < expected {
        return Err("PSD PackBits data produced too few bytes".to_string());
    }
    out.truncate(expected);
    Ok(out)
}

/// Opens PSD bytes as a document with one flattened bitmap object.
pub fn open_psd(name: &std::path::Path, bytes: &[u8]) -> Result<Document, String> {
    let mut r = Reader { bytes, pos: 0 };
    if r.take(4)? != b"8BPS" {
        return Err("Not a PSD file (missing 8BPS signature)".to_string());
    }
    let version = r.u16()?;
    if version != 1 {
        return Err(
            "PSB (v2) files are not supported yet; save as PSD (v1) or export PNG".to_string(),
        );
    }
    r.take(6)?; // reserved
    let channels = r.u16()? as usize;
    let height = r.u32()?;
    let width = r.u32()?;
    let depth = r.u16()?;
    let color_mode = r.u16()?;
    if width == 0 || height == 0 {
        return Err("PSD canvas is empty".to_string());
    }
    if u64::from(width) * u64::from(height) > MAX_PIXELS {
        return Err("PSD canvas exceeds the 100MP import limit".to_string());
    }
    let bitmap_mode = color_mode == 0;
    if !(depth == 8 || depth == 16 || (bitmap_mode && depth == 1)) {
        return Err(format!(
            "PSD bit depth {depth} is not supported (use 8 or 16 bit)"
        ));
    }
    if !matches!(color_mode, 0 | 1 | 3 | 4) {
        return Err(format!(
            "PSD color mode {color_mode} is not supported (use RGB, Grayscale, Bitmap, or CMYK)"
        ));
    }
    // Color mode data, image resources, layer & mask info (skipped: we
    // import the flattened composite).
    r.skip_section()?;
    r.skip_section()?;
    r.skip_section()?;

    let compression = r.u16()?;
    let (w, h) = (width as usize, height as usize);
    let bytes_per_sample = if depth == 16 { 2 } else { 1 };
    // Bitmap mode packs rows of 1-bit pixels, padded to byte boundary.
    let row_samples = if bitmap_mode { w.div_ceil(8) } else { w };
    let row_bytes = row_samples * bytes_per_sample;
    let plane_len = row_bytes * h;

    let planes: Vec<Vec<u8>> = match compression {
        0 => {
            let mut v = Vec::with_capacity(channels);
            for _ in 0..channels {
                let raw = r.take(plane_len)?;
                if bytes_per_sample == 2 {
                    v.push(raw.iter().step_by(2).copied().collect());
                } else {
                    v.push(raw.to_vec());
                }
            }
            v
        }
        1 => {
            let total_rows = channels * h;
            let mut counts = Vec::with_capacity(total_rows);
            for _ in 0..total_rows {
                counts.push(r.u16()? as usize);
            }
            let mut v: Vec<Vec<u8>> = Vec::with_capacity(channels);
            for c in 0..channels {
                let mut plane = Vec::with_capacity(plane_len);
                for row in 0..h {
                    let n = counts[c * h + row];
                    let seg = r.take(n)?;
                    plane.extend(packbits_decode(seg, row_bytes)?);
                }
                v.push(plane);
            }
            v
        }
        _ => {
            return Err(format!(
                "PSD compression {compression} is not supported (use None or RLE)"
            ));
        }
    };

    let mut rgba = vec![0u8; w * h * 4];
    let at = |plane: usize, x: usize, y: usize| -> u8 {
        if bitmap_mode {
            let row = y * (w.div_ceil(8));
            let byte = planes[plane][row + x / 8];
            let bit = (byte >> (7 - (x % 8))) & 1;
            if bit == 1 { 0 } else { 255 }
        } else {
            planes[plane][y * w + x]
        }
    };
    for y in 0..h {
        for x in 0..w {
            let i = (y * w + x) * 4;
            match color_mode {
                3 => {
                    // RGB or RGBA (planar).
                    rgba[i] = at(0, x, y);
                    rgba[i + 1] = at(1.min(channels - 1), x, y);
                    rgba[i + 2] = at(2.min(channels - 1), x, y);
                    rgba[i + 3] = if channels >= 4 { at(3, x, y) } else { 255 };
                }
                1 => {
                    let g = at(0, x, y);
                    rgba[i] = g;
                    rgba[i + 1] = g;
                    rgba[i + 2] = g;
                    rgba[i + 3] = if channels >= 2 { at(1, x, y) } else { 255 };
                }
                4 => {
                    // Adobe CMYK is stored inverted (255 = no ink).
                    let c = 255 - at(0, x, y);
                    let m = 255 - at(1.min(channels - 1), x, y);
                    let ye = 255 - at(2.min(channels - 1), x, y);
                    let k = 255 - at(3.min(channels - 1), x, y);
                    rgba[i] = (255 - c) * (255 - k) / 255;
                    rgba[i + 1] = (255 - m) * (255 - k) / 255;
                    rgba[i + 2] = (255 - ye) * (255 - k) / 255;
                    rgba[i + 3] = 255;
                }
                _ => {
                    // Bitmap (mode 0): black/white from packed bits.
                    let g = at(0, x, y);
                    rgba[i] = g;
                    rgba[i + 1] = g;
                    rgba[i + 2] = g;
                    rgba[i + 3] = 255;
                }
            }
        }
    }

    let file_name = name
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or("Flattened.psd")
        .to_string();
    let mut doc = Document::new(w as f32, h as f32);
    doc.name = file_name;
    doc.file_path = None;
    doc.dirty = false;
    let bmp = Obj::new(
        Shape::Bitmap {
            at: Vec2::ZERO,
            pixels: rgba.into(),
            size: Vec2::new(w as f32, h as f32),
            pixel_size: Vec2::new(w as f32, h as f32),
        },
        None,
        None,
    );
    doc.page_mut().layers[0].objects.push(bmp);
    Ok(doc)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn psd_header(channels: u16, w: u32, h: u32, depth: u16, mode: u16) -> Vec<u8> {
        let mut b = Vec::new();
        b.extend_from_slice(b"8BPS");
        b.extend_from_slice(&1u16.to_be_bytes());
        b.extend_from_slice(&[0u8; 6]);
        b.extend_from_slice(&channels.to_be_bytes());
        b.extend_from_slice(&h.to_be_bytes());
        b.extend_from_slice(&w.to_be_bytes());
        b.extend_from_slice(&depth.to_be_bytes());
        b.extend_from_slice(&mode.to_be_bytes());
        for _ in 0..3 {
            b.extend_from_slice(&0u32.to_be_bytes());
        }
        b
    }

    #[test]
    fn psd_raw_rgb_round_trips_pixels() {
        let mut bytes = psd_header(3, 2, 1, 8, 3);
        bytes.extend_from_slice(&0u16.to_be_bytes()); // raw
        bytes.extend_from_slice(&[255, 0]); // R plane
        bytes.extend_from_slice(&[0, 255]); // G plane
        bytes.extend_from_slice(&[128, 64]); // B plane
        let doc = open_psd(std::path::Path::new("t.psd"), &bytes).expect("opens");
        assert_eq!((doc.page().width, doc.page().height), (2.0, 1.0));
        let obj = &doc.page().layers[0].objects[0];
        let Shape::Bitmap { pixels, .. } = &obj.kind else {
            panic!("expected bitmap");
        };
        assert_eq!(&pixels[0..4], &[255, 0, 128, 255]);
        assert_eq!(&pixels[4..8], &[0, 255, 64, 255]);
    }

    #[test]
    fn psd_rle_packbits_decodes() {
        let mut bytes = psd_header(1, 4, 1, 8, 1);
        bytes.extend_from_slice(&1u16.to_be_bytes()); // RLE
        bytes.extend_from_slice(&2u16.to_be_bytes()); // row0 compressed bytes = 2
        // PackBits: header 0x83 = repeat next byte 4 times -> 200,200,200,200
        bytes.extend_from_slice(&[0x83, 200]);
        let doc = open_psd(std::path::Path::new("g.psd"), &bytes).expect("opens");
        let obj = &doc.page().layers[0].objects[0];
        let Shape::Bitmap { pixels, .. } = &obj.kind else {
            panic!("expected bitmap");
        };
        assert_eq!(&pixels[0..4], &[200, 200, 200, 255]);
    }

    #[test]
    fn psd_truncated_and_bad_signature_error() {
        assert!(open_psd(std::path::Path::new("x.psd"), b"NOPE").is_err());
        let mut bytes = psd_header(3, 4, 4, 8, 3);
        bytes.extend_from_slice(&0u16.to_be_bytes());
        bytes.extend_from_slice(&[1, 2, 3]); // far too few pixels
        assert!(open_psd(std::path::Path::new("x.psd"), &bytes).is_err());
    }
}
