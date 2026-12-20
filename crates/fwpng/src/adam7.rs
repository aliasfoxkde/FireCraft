//! Adam7 pass geometry and filtering for RGBA8 PNG output.
//!
//! The PNG encoder crate can decode Adam7 streams but cannot write them.
//! This module emits the filtered rows in specification order into a
//! caller-owned writer, so the image encoder can compress them as a stream
//! without holding a second full-size image in memory.

use std::io::{self, Write};

const BYTES_PER_PIXEL: usize = 4;

const PASSES: [(u32, u32, u32, u32); 7] = [
    (0, 0, 8, 8),
    (4, 0, 8, 8),
    (0, 4, 4, 8),
    (2, 0, 4, 4),
    (0, 2, 2, 4),
    (1, 0, 2, 2),
    (0, 1, 1, 2),
];

/// Writes all non-empty Adam7 passes as filtered RGBA8 scanlines.
///
/// The caller validates the source buffer length before calling. Each pass
/// starts with a zero previous row, as required by the PNG filter format.
pub(crate) fn write_scanlines<W: Write>(
    width: u32,
    height: u32,
    rgba8: &[u8],
    output: &mut W,
) -> io::Result<()> {
    for &(x_start, y_start, x_step, y_step) in &PASSES {
        let pass_width = pass_extent(width, x_start, x_step);
        let pass_height = pass_extent(height, y_start, y_step);
        if pass_width == 0 || pass_height == 0 {
            continue;
        }

        let row_len = pass_width as usize * BYTES_PER_PIXEL;
        let mut prior = vec![0; row_len];
        let mut current = vec![0; row_len];
        let mut filtered = vec![0; row_len];
        let mut candidate = vec![0; row_len];
        for row in 0..pass_height {
            let y = y_start + row * y_step;
            gather_pass_row(width, rgba8, y, x_start, x_step, pass_width, &mut current);
            let filter = filter_row(&current, &prior, &mut filtered, &mut candidate);
            output.write_all(&[filter])?;
            output.write_all(&filtered)?;
            std::mem::swap(&mut current, &mut prior);
        }
    }
    Ok(())
}

fn pass_extent(extent: u32, start: u32, step: u32) -> u32 {
    if extent <= start {
        0
    } else {
        (extent - start).div_ceil(step)
    }
}

fn gather_pass_row(
    width: u32,
    rgba8: &[u8],
    y: u32,
    x_start: u32,
    x_step: u32,
    pass_width: u32,
    output: &mut [u8],
) {
    for pixel in 0..pass_width {
        let source_x = x_start + pixel * x_step;
        let source_offset = (y as usize * width as usize + source_x as usize) * BYTES_PER_PIXEL;
        let output_offset = pixel as usize * BYTES_PER_PIXEL;
        output[output_offset..output_offset + BYTES_PER_PIXEL]
            .copy_from_slice(&rgba8[source_offset..source_offset + BYTES_PER_PIXEL]);
    }
}

/// Chooses the lowest-scoring PNG filter, keeping the lower filter number on
/// ties. The candidate bytes are written into the reusable output buffer.
fn filter_row(current: &[u8], prior: &[u8], output: &mut [u8], candidate: &mut [u8]) -> u8 {
    let mut best_filter = 0;
    apply_filter(0, current, prior, output);
    let mut best_score = filter_score(output);
    for filter in 1..=4 {
        apply_filter(filter, current, prior, candidate);
        let score = filter_score(candidate);
        if score < best_score {
            best_score = score;
            best_filter = filter;
            output.copy_from_slice(candidate);
        }
    }
    best_filter
}

fn apply_filter(filter: u8, current: &[u8], prior: &[u8], output: &mut [u8]) {
    for index in 0..current.len() {
        let left = if index >= BYTES_PER_PIXEL {
            current[index - BYTES_PER_PIXEL]
        } else {
            0
        };
        let up = prior[index];
        let up_left = if index >= BYTES_PER_PIXEL {
            prior[index - BYTES_PER_PIXEL]
        } else {
            0
        };
        let predictor = match filter {
            1 => left,
            2 => up,
            3 => ((u16::from(left) + u16::from(up)) / 2) as u8,
            4 => paeth(left, up, up_left),
            _ => 0,
        };
        output[index] = current[index].wrapping_sub(predictor);
    }
}

fn paeth(left: u8, up: u8, up_left: u8) -> u8 {
    let estimate = i16::from(left) + i16::from(up) - i16::from(up_left);
    let left_distance = (estimate - i16::from(left)).abs();
    let up_distance = (estimate - i16::from(up)).abs();
    let up_left_distance = (estimate - i16::from(up_left)).abs();
    if left_distance <= up_distance && left_distance <= up_left_distance {
        left
    } else if up_distance <= up_left_distance {
        up
    } else {
        up_left
    }
}

fn filter_score(bytes: &[u8]) -> u64 {
    bytes
        .iter()
        .map(|byte| u64::from((*byte as i8).unsigned_abs()))
        .sum()
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    #[test]
    fn pass_extents_follow_the_adam7_geometry() {
        assert_eq!(pass_extent(9, 0, 8), 2);
        assert_eq!(pass_extent(7, 4, 8), 1);
        assert_eq!(pass_extent(4, 4, 8), 0);
        assert_eq!(pass_extent(16, 0, 4), 4);
    }

    #[test]
    fn a_one_pixel_image_writes_one_unfiltered_pass_row() {
        let pixels = [3, 5, 7, 255];
        let mut rows = Vec::new();
        write_scanlines(1, 1, &pixels, &mut rows).expect("writes one pass");
        assert_eq!(rows, [0, 3, 5, 7, 255]);
    }

    #[test]
    fn scanlines_include_every_nonempty_pass_row() {
        let width = 9;
        let height = 7;
        let pixels: Vec<u8> = (0..width * height * 4).map(|n| n as u8).collect();
        let mut rows = Vec::new();
        write_scanlines(width, height, &pixels, &mut rows).expect("writes every pass");
        let expected: usize = PASSES
            .iter()
            .map(|&(x, y, xs, ys)| {
                let pass_width = pass_extent(width, x, xs) as usize;
                let pass_height = pass_extent(height, y, ys) as usize;
                pass_height * (1 + pass_width * BYTES_PER_PIXEL)
            })
            .sum();
        assert_eq!(rows.len(), expected);
    }

    #[test]
    fn filter_predictors_match_png_paeth_tie_order() {
        assert_eq!(paeth(10, 20, 15), 15);
        assert_eq!(paeth(10, 20, 10), 20);
        assert_eq!(paeth(10, 20, 30), 10);
    }
}
