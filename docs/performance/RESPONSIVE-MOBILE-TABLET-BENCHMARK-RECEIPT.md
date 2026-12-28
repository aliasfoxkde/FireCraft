# Responsive Mobile & Tablet Performance Receipt

## Receipt identity

| Field | Value |
|---|---|
| Source SHA | `f7be549b93cf56db159b70530b7d3e87c9a85274` (checked-out HEAD; no benchmark run) |
| Worktree state | Dirty; includes unrelated changes carried from `work/orbit-context-menu-extension-2026-12-26` and this responsive patch. This is not a clean-source measurement. |
| Rust toolchain | `rustc 1.99.1 (58cf8f9c3 2026-10-13)`; `cargo 1.99.1 (5f94df478 2026-08-27)` |
| Build profile | Pending managed native/WASM build receipts |
| Test host | Linux x86_64, container workspace; physical device and GPU details not available |
| Browser/runtime | Chromium and Google Chrome binaries present; version and physical-device profile pending |
| Viewport / scale | Pending per run |
| Corpus | Pending deterministic fixtures |
| Run policy | Pending warm-up, duration and repetition values |

## Measurements

| Workload | p50/p95/p99 frame ms | Input p95 ms | Scroll p95 ms | Panel p95 ms | CPU | RSS | GPU/cache | Startup cold/warm | Notes |
|---|---:|---:|---:|---:|---:|---:|---|---:|---|
| Empty/default document | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | No comparable app build or browser trace captured yet. |
| Vector-heavy | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | Fixture not yet pinned. |
| Large raster / effects | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | Fixture not yet pinned. |
| Many layers / pages / states | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | Fixture not yet pinned. |
| Mixed content / multi-document | N/A | N/A | N/A | N/A | N/A | N/A | N/A | N/A | Fixture not yet pinned. |

## Limitations and next run

This file defines the receipt fields and records the available host/toolchain. It contains no performance result and closes no performance acceptance task. Run the same fixture and interaction sequence before and after UI changes on named low-tier phone, mid/high-tier phone, tablet and desktop profiles. Record unavailable GPU, thermal and battery metrics as unavailable rather than estimating them. Use the exact built SHA and do not include artwork pixels, filenames or document content in receipts.
