# CT-53 performance baselines — codec and history paths (2026-12-12)

First slices of CT-53 (performance and code-quality audit with profiling).
Bench harnesses: `crates/fwpng/benches/roundtrip.rs` and
`crates/engine/benches/undo_redo.rs` (criterion 0.7). Synthetic gradient
inputs keep the codec measurement on the codec itself (filter selection,
deflate, inflate), not on document data.

## Environment

- Host: Linux 6.12.107+deb13-amd64, x64, release profile, single run each.
- Toolchain: repository-pinned (`rust-toolchain.toml`).

## fwpng baselines (mean of 100 samples)

| Bench | Mean | 95% CI |
| --- | --- | --- |
| `encode_rgba8/512x512` | 8.03 ms | 7.96–8.10 ms |
| `encode_rgba8/1024x1024` | 28.33 ms | 27.85–28.80 ms |
| `decode_standard_rgba8/512x512` | 2.27 ms | 2.22–2.32 ms |
| `decode_standard_rgba8/1024x1024` | 8.74 ms | 8.48–9.03 ms |
| `encode_mkbt_128x128_tile` | 1.14 ms | 1.13–1.16 ms |

## Engine undo/redo baselines (mean of 100 samples)

| Bench | Mean | 95% CI |
| --- | --- | --- |
| `record_1000_steps` | 259.7 µs | 254.6–264.9 µs |
| `transaction_fold_10_calls` | 8.05 µs | 7.43–9.12 µs |
| `undo_redo_cycle` | 210 ns | 204–216 ns |

## Encode phase split (`encode_knobs_1024x1024`, 1024×1024 gradient)

| Knobs | Mean | 95% CI |
| --- | --- | --- |
| `balanced_adaptive` (crate default) | 17.00 ms | 16.74–17.27 ms |
| `fast_adaptive` | 4.36 ms | 4.30–4.43 ms |
| `fastest_adaptive` | 4.61 ms | 4.51–4.73 ms |
| `balanced_nofilter` | 203.06 ms | 200.76–205.51 ms |
| `fast_nofilter` | 19.63 ms | 19.27–20.01 ms |

Reading: the per-row `Adaptive` filter is a large win (without it, deflate
sees near-incompressible raw rows and the encode costs 12× more); the
deflate level is the second lever (`Fast` is ~4× faster than the
`Balanced` default at some size cost). Switching the writer's default
compression is a file-size/compatibility behavior change — owner decision,
not a silent tweak.

## Profiling-tool blocker

`perf record` is unavailable in this container: `perf_event_paranoid=3`
and no `CAP_PERFMON` (non-root), software events included; `samp` has no
installable binary. Flame graphs are therefore out of reach here; CT-53
profiling evidence is criterion phase-split benches plus targeted
micro-measurement until a host with PMU access runs the flame-graph slice.

## Observations

- Encode is ~3.5× decode at both sizes: the writer's filter search plus
  deflate dominates. A compression-level or filter-strategy change is the
  first candidate for a measured improvement; the reader is already near
  memcpy-bound for RGBA8 expansion.
- mkbt tile encoding (128×128 plane) is sub-millisecond; a 1024×1024 page
  (64 tiles) encodes in ~73 ms of tile work alone — worth watching once
  document-level save benches exist.
- The history stacks are amortized-O(1); the undo/redo cycle cost is
  dominated by the `Step` clone the caller performs when filing across
  stacks. No bottleneck here at editor-scale step counts (hundreds, not
  millions).

## Next CT-53 slices

1. Document-level save/open bench (fwpng writer + nodetree) on a real
   fixture document.
2. Flame graphs (`perf`/`samp`) on a release build driving a scripted
   workload; every fix carries a measured before/after in this ledger.