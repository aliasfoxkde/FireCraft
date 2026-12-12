# Gate 3 — Corpus Inventory & Document Field Mapper (`CT-21`..`CT-23`)

- **Baseline:** `plan/two-tree-editor-consolidation-2026-12` (`b65560a`)

---

## CT-21 — Legal External & Clean-Room Fireworks Corpus

- **Authoritative Manifest:** [`corpus/MANIFEST.tsv`](../../corpus/MANIFEST.tsv) (`26` pinned entries; `21` active `.fw.png`/`.png`/`.stl` fixtures verified by `cargo run --offline -p xtask -- corpus --report`).
- **Verification Result:** `21 file(s) verified, round-trip 21/21 (floor 100%)`.
- **Clean-Room Policy:** `corpus/fixtures/` and `assets/library/` contain clean-room generated `.fw.png` files with pinned SHA-256 digests (`minimal.fw.png`, `tiles-split.fw.png`, `legacy-drift.fw.png`, `composed.fw.png`, `scripted.fw.png`, `filtered.fw.png`, `text.fw.png`, `textpath.fw.png`, `rich.fw.png`, `sliced.fw.png`, `plain.png`, `families.fw.png`, `composites.fw.png`, `gradient.fw.png`, `styles.fw.png`, `Animations.fw.png`, `Bullets.fw.png`, `Buttons.fw.png`, `HaloLite.fw.png`, `Themes.fw.png`, `firecraft-core.stl`). External operator-supplied Fireworks files belong in gitignored `corpus/incoming/`.

---

## CT-22 — Standalone `iTXt` Corpus & Baseline Parse Results

- **Format:** PNG `iTXt` chunk with keyword `firecraft-document` carrying UTF-8 JSON of `app::doc::Document`.
- **Test Harness Coverage (`app/src/formats/tests.rs::itxt_corpus_round_trip_and_malformed_cases`):**
  1. **Multipage + Layers + Animation States:** 2 pages, 2 layers (incl. Web Layer), 2 animation states.
  2. **Vector + Raster + Text + Live Effects + Symbols:** `Rect`, `Path` with `PathHandles`, `Bitmap` (`CowPixels`), `Text`, `DropShadow`/`InnerShadow`/`Glow`/`GaussianBlur`/`ColorAdjust`/`Bevel`, and `SymbolDef`.
  3. **Malformed & Hostile Inputs:** Truncated PNG, corrupt `iTXt` JSON payload (falls back cleanly to flat raster `Bitmap` import without panic), and oversized `iTXt` chunk length (`MAX_ITXT_PAYLOAD` + `checked_add` guard).

---

## CT-23 — Document Field Mapper (`app::doc` -> `crates/doc`)

### Stable ID & Neutral Type Rules
- **Neutral Types:** Replace `egui::Color32` -> `color::Rgba8` / `doc::PaintStyle`, `egui::Vec2` / `egui::Pos2` -> `geom::Point` / `geom::Rect` (ADR 0134).
- **Stable IDs:** Map positional `Vec<Obj>` indices to `doc::Registry` `ObjectId`s; assign monotonic IDs to pages, layers, states, and symbols during migration.

### Field Classification Table

| Standalone (`app/src/doc.rs`) | Target (`crates/doc/src/model.rs`) | Classification | Migration Rule |
|---|---|---|---|
| `Document.pages: Vec<Page>` | `Document.pages: Vec<Page>` | **Direct** | Preserve order & page count |
| `Document.active_page: usize` | `Session` / `View` state | **Transient** | Move to `DocumentSession` active page index |
| `Document.symbols: Vec<SymbolDef>` | `Document.symbols: Vec<SymbolDefinition>` | **Convertible** | Convert `Vec<Obj>` members into `Registry` + `SymbolType` |
| `Document.styles: Vec<StylePreset>` | `Document.styles: Vec<StyleEntry>` | **Convertible** | Map fill/stroke/effect preset fields |
| `Document.title / path / dirty` | `DocumentSession` metadata | **Transient** | Owned by `DocumentSession`, not persistent `.fw.png` |
| `Page.width / height / dpi` | `PageInfo` / `Canvas` | **Direct** | Neutral `f64` dimensions & resolution |
| `Page.bg_color / transparent_bg` | `PageInfo.matte` | **Convertible** | `Color32` -> `Rgba8` / transparent matte |
| `Page.layers: Vec<Layer>` | `LayerList` (`layers: Vec<Layer>`) | **Convertible** | Map `Layer.objects` into `Cell.elements: Vec<ObjectId>` |
| `Page.states: Vec<AnimationState>` | `Layer.cells: Vec<Cell>` + delays | **Convertible** | Map per-state visibility/objects to `Cell` slots |
| `Page.guides_x / guides_y / grid_*` | `Page.guides` / `Page.grid` | **Direct** | Preserve guide positions & grid spacing |
| `Page.optimize: OptimizeSettings` | `ExportOptions` | **Direct** | Map format, quality, scale, matte |
| `Obj.kind: Shape` (`Rect`/`Ellipse`/`Line`/`Path`/`AutoShape`/`Text`/`Bitmap`/`Slice`) | `ObjectData` (`Path`/`Text`/`Image`/`Slice`/`SymbolInstance`/`Group`) | **Convertible** | `Rect`/`Ellipse`/`Line`/`AutoShape` -> `PathObject` (preserving shape metadata or contour); `Slice { is_hotspot: true }` -> `SliceObject` hotspot mode |
| `Obj.fill / stroke / gradient` | `PaintStyle` / `Fill` / `Gradient` | **Convertible** | `Color32` -> `Rgba8`, `GradientFill` -> `Gradient` |
| `Obj.effects: Vec<LiveEffect>` | `Vec<Effect>` (`EffectProperty`) | **Convertible** | Map `DropShadow`, `InnerShadow`, `Glow`, `GaussianBlur`, `ColorAdjust`, `Bevel` |
| `Obj.blend_mode / opacity / visible / locked` | `ObjectData` common attributes | **Direct** | Map `BlendMode` enum & `0..=100` opacity |
| `Snapshot` (`undo` / `redo`) | `engine::Delta` + `History` | **Transient** | Replaced by `DocumentSession` inverse deltas |
