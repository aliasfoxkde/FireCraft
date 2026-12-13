//! CT-53 performance baselines for the fwpng pixel paths.
//!
//! Synthetic gradient inputs keep the measurement on the codec itself
//! (filter selection, deflate, inflate) rather than on document data.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn gradient(w: u32, h: u32) -> Vec<u8> {
    let mut rgba = Vec::with_capacity((w * h * 4) as usize);
    for y in 0..h {
        for x in 0..w {
            rgba.push((x % 256) as u8);
            rgba.push((y % 256) as u8);
            rgba.push(((x / 4 + y / 4) % 256) as u8);
            rgba.push(255);
        }
    }
    rgba
}

fn bench_encode(c: &mut Criterion) {
    let mut group = c.benchmark_group("encode_rgba8");
    for size in [512u32, 1024] {
        let rgba = gradient(size, size);
        group.bench_function(format!("{size}x{size}"), |b| {
            b.iter(|| fwpng::image::encode_rgba8(size, size, black_box(&rgba)).expect("encode"))
        });
    }
    group.finish();
}

fn bench_decode(c: &mut Criterion) {
    let mut group = c.benchmark_group("decode_standard_rgba8");
    for size in [512u32, 1024] {
        let png = fwpng::image::encode_rgba8(size, size, &gradient(size, size)).expect("encode");
        group.bench_function(format!("{size}x{size}"), |b| {
            b.iter(|| fwpng::image::decode_standard_rgba8(black_box(&png)).expect("decode"))
        });
    }
    group.finish();
}

fn bench_mkbt(c: &mut Criterion) {
    // mkbt tiles are 128x128 planes (65536 RGBA8 bytes each).
    let rgba = gradient(128, 128);
    c.bench_function("encode_mkbt_128x128_tile", |b| {
        b.iter(|| fwpng::tile::encode_mkbt(0, black_box(&rgba)).expect("mkbt"))
    });
}

/// CT-53 phase split: where the 1024x1024 encode time goes — deflate
/// level vs per-row filter selection.
fn bench_encode_knobs(c: &mut Criterion) {
    let size = 1024u32;
    let rgba = gradient(size, size);
    let mut group = c.benchmark_group("encode_knobs_1024x1024");
    for (label, compression, filter) in [
        (
            "balanced_adaptive",
            png::Compression::Balanced,
            png::Filter::Adaptive,
        ),
        (
            "fast_adaptive",
            png::Compression::Fast,
            png::Filter::Adaptive,
        ),
        (
            "fastest_adaptive",
            png::Compression::Fastest,
            png::Filter::Adaptive,
        ),
        (
            "balanced_nofilter",
            png::Compression::Balanced,
            png::Filter::NoFilter,
        ),
        (
            "fast_nofilter",
            png::Compression::Fast,
            png::Filter::NoFilter,
        ),
    ] {
        group.bench_function(label, |b| {
            b.iter(|| {
                let mut out = Vec::new();
                let mut encoder = png::Encoder::new(&mut out, size, size);
                encoder.set_color(png::ColorType::Rgba);
                encoder.set_depth(png::BitDepth::Eight);
                encoder.set_compression(compression);
                encoder.set_filter(filter);
                {
                    let mut writer = encoder.write_header().expect("header");
                    writer.write_image_data(black_box(&rgba)).expect("data");
                }
                out
            })
        });
    }
    group.finish();
}

criterion_group!(
    benches,
    bench_encode,
    bench_decode,
    bench_mkbt,
    bench_encode_knobs
);
criterion_main!(benches);
