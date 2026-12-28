# Responsive Mobile & Tablet Workload Corpus

This corpus is the repeatable workload index for RMT performance receipts. Fixtures must be generated locally or from committed synthetic test data; receipts must not include artwork pixels, layer names, filenames or document content.

| Fixture ID | Document profile | Interactions |
|---|---|---|
| `rmt-empty-v1` | Default empty page | Cold/warm launch, fit, idle, zoom in/out, rotate viewport. |
| `rmt-vector-v1` | Synthetic vector-heavy page with paths, gradients and nested groups | Select, drag, transform, tool changes, zoom/pan, undo/redo. |
| `rmt-raster-v1` | Large raster plus mixed vector and effects | Open, render, zoom/pan, switch tabs, close/reopen; preserve source/export fidelity. |
| `rmt-layers-v1` | Long synthetic layer tree with multiple pages and states | Scroll Layers/Pages/States/More, switch tabs, open/close overlays repeatedly. |
| `rmt-mixed-v1` | Mixed text, vector, raster and effects across multiple open documents | Tool shelf scroll, overflow chooser, panel transitions, save, switch document, sustained editing. |

## Run protocol

1. Record exact source SHA, clean/dirty state, release/debug profile, viewport, scale, device/runtime, browser, OS, GPU/renderer and foreground/background state.
2. Start from a fresh process for cold startup. Use the same preloaded fixture and interaction sequence for warm and post-change runs.
3. Warm up for 10 seconds, collect for at least 60 seconds per interaction workload, repeat five times, and record the median run plus p50/p95/p99 samples. Physical-device thermal state must be stable and recorded where available.
4. Measure RAF/frame-time distribution, dropped/stalled frames, pointer/touch-to-next-frame latency, shelf scroll event-to-frame latency, panel open/close duration, CPU, resident memory and GPU texture/cache where instrumentation exists. Distinguish a next-frame proxy from true input-to-visible latency.
5. Repeat document open/close, tab switch, panel open/close and background/resume cycles at least 25 times. Memory and texture residency should reach a stable plateau; retain screenshots/traces only for UI state and never include document content in benchmark receipts.
6. Record browser emulation separately from actual phone/tablet hardware. Never infer battery lifetime or physical device support from emulation.
