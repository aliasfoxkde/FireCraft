# Brush Input and Performance Audit — 2026-12-29

**Scope:** read-only audit of the standalone `app/` editor at `origin/main` commit `3fafbbbf84965d73a289e527178feb78ea06e553`. No source changes were made. The app crate at this commit reports version `0.4.9`.

## Input-to-pixel path

1. On the web, `run_wasm` starts `eframe::WebRunner` on `#firecraft-canvas`; eframe/winit owns browser event translation and frame scheduling ([`app/src/lib.rs`](../../app/src/lib.rs), lines 1041–1089). Native builds use the same egui canvas path through eframe. The application source does not install a separate browser pointer listener for drawing.
2. `canvas::show_canvas` reads egui pointer state, maps screen coordinates into document coordinates using the active pane origin and zoom, then dispatches press, move, and release into `FireCraft::on_pointer_*` ([`app/src/canvas.rs`](../../app/src/canvas.rs), lines 391–442 and 700–734).
3. For an active Paint or Lasso drag, the canvas collects every `egui::Event::PointerMoved` in the current `InputState.events`, transforms each point to document coordinates, and invokes `on_pointer_drag` for each. If the event list is empty it sends only the current position ([`app/src/canvas.rs`](../../app/src/canvas.rs), lines 703–727). This preserves multiple events that eframe supplies in a frame. There is no app-level call to the browser Pointer Events `getCoalescedEvents()` API, so samples already coalesced or dropped before egui receives them cannot be recovered here. Native input likewise depends on the events delivered by eframe/winit.
4. `on_pointer_drag` applies a one-pole smoothing step to Brush and Pencil only, then enforces a minimum coordinate distance before appending a path sample. It dispatches Brush/Pencil to the segment rasterizer and Eraser to `erase_segment` ([`app/src/app.rs`](../../app/src/app.rs), lines 7225–7266).
5. Brush segment rasterization computes dab spacing from brush size and spacing, places dabs along the segment, and blends each dab into the bitmap’s RGBA buffer ([`app/src/app.rs`](../../app/src/app.rs), lines 6187–6305 and 6307–6373). A dab visits a rectangle bounded by its radius and blends covered pixels. Eraser segment spacing is `(brush_size * 0.25).clamp(0.5, 8.0)` ([`app/src/app.rs`](../../app/src/app.rs), lines 6126–6134).
6. A changed bitmap invalidates its old content-keyed texture entry after the segment. On the next draw, the bitmap renderer copies the RGBA pixels into `effective_pixels`, hashes the full content to form a cache key, converts the full buffer to `ColorImage`, and calls `load_texture` on a cache miss ([`app/src/app.rs`](../../app/src/app.rs), lines 3130–3172; [`app/src/canvas/draw_obj.rs`](../../app/src/canvas/draw_obj.rs), lines 808–827). The renderer does not retain a mutable texture and upload a dirty sub-rectangle.

## Specific performance findings

### Full bitmap work after edits

For each changed segment, `paint_brush_segment_with_feather` invalidates the texture key after mutating pixels. The following canvas draw hashes the bitmap’s entire pixel slice and reconstructs a full-size color image/texture. On any frame that renders a bitmap, the current draw path also creates an owned `effective_pixels` copy even when there are no pixel effects. These are O(width × height) operations per invalidated bitmap and per rendered bitmap, independent of the small brush footprint. They are the strongest source-backed candidates for large-canvas brush stalls. This is a full texture rebuild on the render after a changed segment; it should not be described as a GPU upload on every raw pointer event when no rendered frame occurs.

### Event gaps and stroke smoothing

The sample collector handles all `PointerMoved` values present in one egui frame, but cannot ask the browser or OS for samples discarded before that list was formed. A long movement represented by only its latest event is rasterized as a single segment; spacing interpolation fills that segment for dabs, but it cannot restore the actual curved path between missing points.

For each accepted Brush/Pencil sample, smoothing is:

```text
filtered[n] = filtered[n - 1] + (raw[n] - filtered[n - 1]) * (1 - s)
error[n]    = s * (error[n - 1] + raw[n] - raw[n - 1])
```

`s` is `stroke_smoothing.clamp(0.0, 0.9)` and defaults to `0.35`. At `s=0.35`, 35% of the previous lag remains after each accepted input step; at `s=0.9`, 90% remains. The value is not adjusted for time or pointer speed, and there is no explicit endpoint catch-up on release. Small successive movements can therefore feel delayed at high smoothing, while the same value has different spatial behavior at different sample rates. The `min_step` check is strict `> 0.75` for Brush/Pencil and strict `> 2.0` for other paint/lasso drag kinds, including Eraser. The latter can suppress short Eraser updates before its own finer stamp spacing is reached. These lines are the requested `app.rs:7225–7244` hotspot.

### CPU cost within each dab

Each dab scans a footprint rectangle and performs per-pixel distance, falloff, and alpha blend work. Segment dab count is proportional to segment length divided by configured spacing. A wide brush, dense input, soft edge, or long coalesced segment therefore multiplies CPU work before texture recreation. `sync_state` and texture invalidation happen once per segment after the dabs rather than once per dab, which is a useful existing boundary to retain.

## Reference architecture comparison

- **Krita:** the Freehand Brush tool exposes no smoothing, basic/weighted smoothing, and a stabilizer with an intentionally visible cursor-to-stroke delay. The manual distinguishes input correction from stroke rendering and describes stroke ending behavior. This supports making the current single numeric smoothing setting explicit as modes, including a zero-lag mode and a delayed stabilizer mode. [Krita Freehand Brush Tool manual](https://docs.krita.org/en/reference_manual/tools/freehand_brush.html#smoothing)
- **GIMP:** the Paint Tools manual describes spacing as successive brush marks and Smooth Stroke as changing the stroke shape with separate Quality and Weight settings; paint dynamics can map parameters to device input. FireCraft already has dab spacing and simple smoothing, but does not expose a distinct quality/weight stabilizer policy or device dynamics in this path. [GIMP 3.2 Paint Tools manual](https://docs.gimp.org/3.2/en/gimp-tools-paint.html)
- **MyPaint:** brushlib accepts each motion event with position, pressure, tilt, and elapsed time, then interpolates between events and estimates speed/direction for brush settings. This is a useful longer-term model for timestamped input; porting a full engine is outside the smallest post-release fix. [MyPaint libmypaint brushlib guide](https://github.com/mypaint/libmypaint/wiki/Using-Brushlib)

## Small post-0.4.10 phases

1. **Make current behavior measurable and selectable.** Keep the existing fast path, add explicit `None`, `Weighted`, and delayed `Stabilizer` modes, and document response/endpoint behavior. Add a deterministic input trace fixture with timestamped points so smoothing math and release completion can be compared without a GPU.
2. **Preserve available input samples.** Add a narrow input adapter that delivers coalesced browser pointer events where supported and keeps the existing eframe event list as fallback. Keep native pressure/tilt enrichment as a separate concern. Measure event count and largest inter-sample distance before changing interpolation.
3. **Track edited bitmap bounds and update only changed regions.** First make bitmap texture ownership stable across draws and remove unconditional per-frame pixel cloning where effects/color management do not require it. Then accumulate the union of modified dab bounds for a gesture and update the existing egui texture with an image delta for that rectangle. A tile-backed CPU bitmap can follow if measurements show broad edits still bottleneck; it is not needed to validate the first dirty-upload improvement.

## Evidence limits

The hosted app was available only as `0.4.9`; browser startup and rendering evidence is recorded in [the live smoke receipt](LIVE-SMOKE-AUDIT-2026-12-29.md). The Chromium host reported no GPU adapter and WebGL readback stalls, so no cross-device frame-time or brush-latency claim is made here.
