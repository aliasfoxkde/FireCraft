# Krita Brush Engine Audit & FireCraft Asset Expansion Plan

**Date:** 2026-12-24  
**Branch:** `feat/textures-and-krita-brush-expansion`  
**Scope:** Open-source Krita brush engine audit (parameters, dynamics, sensors, touch/pressure) mapped onto FireCraft's pure-Rust raster brush engine, plus expansion of Fill Textures, Styles, Auto Shapes, and Fonts.

---

## 1. Krita Brush Engine Capability Matrix vs. FireCraft

| Krita Capability | Krita Behavior | FireCraft Before | FireCraft After (This PR) | Next Phase |
|---|---|---|---|---|
| **Spacing** | Distance between dabs as % of brush diameter (5%–10% smooth line, >100% dashed/stamped). | Hardcoded `brush_size * 0.25`. | Configurable `brush_spacing` (`0.05..=2.0`, default `0.25`). | Curve-driven spacing |
| **Flow vs. Opacity** | `Opacity` caps max alpha per stroke; `Flow` controls paint build-up per dab. | Only `brush_opacity`. | Separate `brush_flow` (`0.05..=1.0`) per dab alongside `brush_opacity`. | Stroke-buffer alpha accumulation |
| **Scatter** | Organic displacement of each dab perpendicular/radial to the stroke. | None. | Deterministic `brush_scatter` (`0.0..=2.0`) jitter along stroke. | Pressure/Fuzzy-Dab sensors |
| **Rotation & Roundness** | Tip angle + elliptical ratio for flat calligraphy nibs & shaped brushes. | Only `Round` / `Square` (`1:1`). | `brush_angle_deg` (`0°..=360°`) + `brush_roundness` (`0.1..=1.0`). | `Drawing Angle` auto-rotation |
| **Brush Presets** | Named presets combining engine, tip, spacing, flow, scatter, and ratio. | Single `Brush` tool. | 5 quick presets (`Soft Round`, `Hard Ink`, `Flat Calligraphy`, `Charcoal Scatter`, `Airbrush Mist`). | Custom preset saving / import |
| **Pressure & Tilt Sensors** | `Pressure`, `X-Tilt`, `Y-Tilt`, `Tilt Direction`, `Barrel Rotation` with sensitivity curves. | Not wired yet. | Documented contract for `egui` / `winit` / PointerEvent `pressure` & `tilt`. | Phase 2: `PointerEvent` + curve editor |
| **Airbrush Mode** | Continuous spray accumulation while holding stationary. | None. | Preset `Airbrush Mist` (low flow + wide feather + scatter). | Phase 2: timer-driven stationary spray |
| **Bristle & Color Smudge** | Individual bristle trails; `Color Rate` + `Smudge Length`. | Basic `smudge_at`. | Verified bitmap targeting. | Phase 3: multi-bristle & color-rate mix |
| **Touch Controls** | Two-finger viewport drag/zoom/rotate, palm rejection, tap undo/redo. | Wheel/Space viewport drag & zoom. | Documented UX spec. | Phase 3: multi-touch gesture layer |

---

## 2. Asset Expansion Plan

### Fill Textures (`FillTexture`: 8 → 14, all shape-clipped via `TextureClip`)
- **Existing (8):** `None`, `Grain`, `Parchment`, `Lines`, `Grid`, `Wood`, `Canvas`, `Dots`
- **Added in this PR (6):** `Crosshatch`, `DiagonalLines`, `Brick`, `Hexagon`, `Marble`, `Checker`
- **Serialization:** Shared enum across `crates/doc/src/model.rs` and `app/src/doc/mod.rs` with serde round-trip compatibility.

### Styles, Shapes & Fonts (Follow-on Waves)
- **Styles:** Add **Glass/UI**, **Blueprint**, **Paper/Print**, and **Neon/Cyber** preset packs alongside `Chrome Styles` and `Dark Chrome Styles`.
- **Auto Shapes:** Add `Diamond`, `Trapezoid`, `Parallelogram`, `Badge`, `Ribbon`, `Cylinder` to `AutoShapeKind::ALL` (automatically laid out by the responsive `Shapes` grid landed in PR `#345`).
- **Fonts:** Wire bundled open-source font families (sans, serif, mono, display) with live preview swatches inside the Text Properties font picker.

---

## 3. Touch, Pressure & Stylus Roadmap (Phase 2)
1. **Input abstraction:** Add `PointerSample { pos, pressure, tilt_x, tilt_y, twist, timestamp_ms }` feeding both desktop (`winit` tablet/touch) and Web (`PointerEvent.pressure` / `tiltX` / `tiltY`).
2. **Response curves:** Reuse `LiveEffect::curves_lut` (already implemented in `app/src/doc/effects.rs`!) to map `Pressure -> Size`, `Pressure -> Flow`, and `Pressure -> Opacity` without duplicating curve math.
3. **Palm rejection:** Ignore touch contacts while a stylus contact (`pointer_type == Pen`) is active.
