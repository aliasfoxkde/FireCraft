# CT-53 performance baselines — fwpng pixel paths (2026-12-12)

First slice of CT-53 (performance and code-quality audit with profiling).
Bench harness: `crates/fwpng/benches/roundtrip.rs` (criterion 0.7,
`cargo bench -p fwpng --bench roundtrip`). Synthetic gradient inputs so the
measurement stays on the codec (filter selection, deflate, inflate), not on
document data.

## Environment

- Host: Linux 6.12.107+deb13-amd64, x64, release profile, single run each.
- Toolchain: repository-pinned (`rust-toolchain.toml`).

## Baselines (mean of 100 samples)

| Bench | Mean | 95% CI |
| --- | --- | --- |
| `encode_rgba8/512x512` | 8.03 ms | 7.96–8.10 ms |
| `encode_rgba8/1024x1024` | 28.33 ms | 27.85–28.80 ms |
| `decode_standard_rgba8/512x512` | 2.27 ms | 2.22–2.32 ms |
| `decode_standard_rgba8/1024x1024` | 8.74 ms | 8.48–9.03 ms |
| `encode_mkbt_128x128_tile` | 1.14 ms | 1.13–1.16 ms |

## Observations

- Encode is ~3.5× decode at both sizes: the writer's filter search plus
  deflate dominates. A compression-level or filter-strategy change is the
  first candidate for a measured improvement; the reader is already near
  memcpy-bound for RGBA8 expansion.
- mkbt tile encoding (128×128 plane) is sub-millisecond; a 1024×1024 page
  (64 tiles) encodes in ~73 ms of tile work alone — worth watching once
  document-level save benches exist.

## Next CT-53 slices

1. Document-level save/open bench (fwpng writer + nodetree) on a real
   fixture document.
2. Session undo/redo bench against `crates/engine::History`.
3. Flame graphs (`perf`/`samp`) on a release build driving a scripted
   workload; every fix carries a measured before/after in this ledger.