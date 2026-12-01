# Reference audit: PhotoCraft and VectorCraft

**Reviewed:** 2026-11-30
**Purpose:** record verified, code-level findings from the two sibling clean-room ArtCraft repos that
FireCraft should mine for architecture, parity methodology, and the pathing logic needed to fix
FireCraft's broken tooling (glitchy widget dragging, select-through-canvas, unpin cursor loss,
WASM Grid-toggle regression, and the Fireworks-parity gaps). This is a reference audit, not a
FireCraft code review: no files were modified in the reference repos, no code is copied, and no
FireCraft implementation claims are made here.
**Sources (local, read-only):** `/nas/Temp/repos/photocraft` (v0.23.1), `/nas/Temp/repos/vectorcraft` (v0.25.1).
Line anchors point at the current tree; counts come from the reference repos' own docs and code.

---

## 1. PhotoCraft — architecture

**Repo:** clean-room, pure-Rust Photoshop reimplementation; edition 2024, MSRV 1.95. Workspace
`crates/*` + `apps/*` + `xtask`; default-members = crates + `apps/photocraft` + `apps/photocraft-cli` + `xtask`.

| Crate | Role |
|---|---|
| `geom` | geometry (`TILE_SIZE` = 256²) |
| `color` | pixel formats, color modes, blend math |
| `raster` | sparse COW 256² tiles (`Surface`), scratch disk spilling, memory admission |
| `doc` | pure-data document model (layers, masks, effects, adjustments, text, vectors, smart objects) |
| `ops` | history operations |
| `paint` | painting (brushes, strokes) |
| `algo` | tile-aware CPU filters (blur/sharpen/noise/distort/stylize), rayon |
| `text` | type layout (egui-free) |
| `vector` | paths/shapes |
| `compose` | CPU reference compositor (oracle) |
| `gpu` | wgpu GPU compositor + Camera Raw develop |
| `format` | native `.pcraft` bundle (manifest + content-addressed zstd tiles) |
| `io` | Import/export: PSD/PSB, layered TIFF, raw, ORA, KRA, XCF, PDN, Affinity, PDF, SVG, flat rasters |
| `engine` | re-export facade; `Session`, command registry |
| `engine-core` | the engine: Session, commands, history, background jobs, presets, prefs, inspection |
| `engine-paint`, `engine-vector` | paint/vector command groups |
| `ui-egui` | egui/eframe shell over engine commands (thin UI) |
| `automation` | headless engine, MCP server (rmcp), live-GUI bridge, JSON-lines server |
| `testkit` | shared test helpers |

External format crates come from the `craft-libs` git repo (`craft-psd`, `craft-image-codecs`,
`craft-file-formats`, `craft-cms`, `craft-heif`, `craft-pdf`, `craft-ora`, `craft-kra`, `craft-xcf`,
`craft-pdn`, `craft-svg`, `craft-tiff`, `craft-affinity`, `craft-raw`, …). Layering is enforced by
`cargo xtask layers`: no crate below L6 may depend on egui/eframe/winit/rfd.

**Apps:** `apps/photocraft` (desktop; eframe `wgpu,accesskit,wayland,x11,persistence,clipboard`;
loopback JSON-lines control server on `--control <port>`; single instance; print portal).
`apps/photocraft-cli` (headless: convert/inspect/run/batch/serve/mcp). `apps/photocraft-web` +
`apps/photocraft-web-boot` (WASM via trunk, `profile.wasm-release`).

**Rendering:** custom wgpu GPU compositor. Plans a layer tree into linear passes over chunk-sized
buffers; layer/mask surfaces are square GPU pages; RGBA8 tiles upload with zero conversion; COW Arc
tiles → only dirty tiles re-upload; pages evicted LRU over a byte budget; canvas processed page-cell
→ chunk (1024² RGBA32F accumulators) → caller sink (encode into a display texture, no readback).
CPU compositor (`photocraft-compose`) is the reference oracle; GPU falls back to CPU for multichannel
docs and texture-limit regions.

**Tiles / memory:** `Surface` = infinite 256² tiles, `Arc`-shared COW (cloning O(tiles); mutation copies
touched tiles only); scratch disk spilling; process-wide memory admission (ceiling = 8 GiB absolute or
percent-of-RAM; effective = ceiling − system headroom; transient reservation pool 1–2 GiB; tile
budget; `try_reserve` with bounded waits and cancel-safe semantics).

**Threading / jobs:** synchronous `Session::execute` inline; `Session::start` runs job-capable
commands on worker threads (max 16 background jobs), result applied on UI thread as one undo step;
cancellation via `Interrupt` flag; WASM uses cooperative stepped jobs (~8 ms slices); documents cloned
per job (COW, O(layers)); commit-then-cancel refused (`CancelRefused::Committing`). Filters parallelize
via rayon on native; WASM stays single-threaded.

**Atomic save:** `photocraft_format::atomic_write` (same-dir temp, fsync, rename, Windows-retry,
Unix dir fsync; failure-injected tests; every document write routes through it).

---

## 2. PhotoCraft — features

**Tools.** ~70-variant Tool enum (`crates/ui-egui/src/state/tool.rs:4-70`): Move, Artboard, RectMarquee,
EllipseMarquee, SingleRow/ColumnMarquee, Lasso, PolygonLasso, MagneticLasso, MagicWand, Crop,
PerspectiveCrop, Eyedropper, ColorSampler, Ruler, Note, Count, Brush, Pencil, MixerBrush,
ColorReplacement, Eraser, BackgroundEraser, MagicEraser, Gradient, PaintBucket, Type, VerticalType,
Horizontal/Vertical TypeMask, Hand, RotateView, Zoom, Remove, SpotHealing, Healing, Patch,
ContentAwareMove, RedEye, CloneStamp, PatternStamp, HistoryBrush, ArtHistoryBrush, Blur, Sharpen,
Smudge, AdjustmentBrush, Dodge, Burn. Toolbar layout is `TOOL_SECTIONS` in `crates/ui-egui/src/panels.rs`
(14 slot groups, ~78 entries; one egui slot per tool). Measured scorecard status: **36 done, 9 partial, 0 missing**;
the historical self-report went 56/68 → 67/68 → measured. Target reference: Photoshop's 67 `.kys` tools +
Remove, Triangle, Curvature Pen = 68 (`docs/target-app-parity.md:65`). Art History Brush is the one partial
tool (TOOL-213-20: 8/10 styles, Area scales spacing, no Mode on options bar). Brush engine in
`crates/paint/src/brush.rs`, Brush Settings UI in `crates/ui-egui/src/brush_sections.rs`; parity measured in `docs/brush-parity.md`.

**Panels / docks.** Registry in `crates/ui-egui/src/panels/registry.rs:24-27` (`PanelEntry { id, label, icon, least, body, heights, min, float_size, rows, states, run }`); constructors `panel()` (line 73) and `floating()` (line 78); `PANELS` (~line 103); `PANEL_BY_ID` map. 30 registered panels vs Photoshop's 35 window-menu panels. Panel implementations under `crates/ui-egui/src/panels/` (~40 files). Dock framework in `crates/ui-egui/src/dock.rs` (dock = panel groups; floating, split-size, workspace-aware); panels dispatch command ids. Workspace layout is state in `craft-framework` / `dock.rs`. Scorecard Workspace/UI: UI-217-5 (**panel groups can float**) = **missing** ("No floating groups in dock.rs/panels.rs"); UI-217-6 (tab overflow), -20 (rulers), -15, -14, -17 done.

**File formats.** Photoshop 2026 exposes 31 formats; PhotoCraft: **13 fully supported + 4 partial = 17 of 31 (~48%)**; weighted by use ~80% presence, ~60% ready-for-real-work (PSD 40%, JPEG 15%, PNG 15%, TIFF 10%, raw 8%, WebP/AVIF/HEIF/JXL 6%, PDF 3%).
Read+write: PSD/PSB, TIFF (BigTIFF, layered, 8/16/32f), JPEG (quality 0–12, baseline/optimized/progressive), PNG (8/16-bit, palette-as-indexed, APNG first frame), GIF (first frame), BMP (8-bit, palette), WebP (lossless + lossy VP8), OpenEXR (f16/f32, deep EXR + Cryptomatte readers), Radiance HDR (f32), PBM/PGM/PPM/PNM/PFM/PAM (8/16/32f), FITS (8/16/32f), Targa (8-bit). Read-only/partial: HEIF (read only; write missing), Photoshop PDF (read; write = one flattened page; no multipage/editable vector layers yet), Camera raw (R partial: DNG/CR2/NEF/ARW/RAF decode), DICOM (R/W declared, read only), AVIF (no read, #463), JPEG XL (no), Cloud PSD (.psdc) out of scope. PSD fidelity gap (G1): Filter Gallery Halftone Pattern round-trip (#8940); PDF/AVIF-read/JPEG XL missing (gap G10).
Scorecard file-compat floors (measured, not hand-editable): io corpus oracle ≥ 148/170, round trip ≥ 169/170; psd-tools corpus oracle ≥ 249/309, round trip ≥ 308/309; Photoshop oracles oracle ≥ 190/258, round trip ≥ 258/258.

**Performance.** Baseline 2026-10-05 (Apple M4 Pro, 48 GB). Budgets in `perf/budgets.toml`; baseline in `perf/baseline.json`. **3 within budget, 22 over budget or failing, 9 tracked only, 55 not run, 4 not measurable** out of 93 scenarios. Representative: P1 move-layer-styles p50 321 ms / p95 535 ms (target ≤ 25 ms p95); P12 4 GB+ arrow-key nudge = missing (`wgpu error: Validation Error` in `Queue::write_buffer`). GPU compositing (Metal/Vulkan/DX12/GL), paged residency for > texture-limit docs; filters are CPU (rayon); Camera Raw preview fragment passes (~17–24 ms vs 222 ms CPU). Fallible allocation (REL-212-1) covers paste/erase/fill/transform/save/import.

**MCP / automation.** `docs/mcp.md` + `docs/control-protocol.md`: loopback control on 127.0.0.1 (no external bind); token file `agent-control.token` (mode 0600) published via `agent-connection.json` beside it (no secret; `pid` + `port` + `tokenFile` + app version). Connects via the **ArtCraft Launcher AI-MCP flag** (one consent; `integrations.connectAgents`, default off) or explicit `--control 7878 --control-token-file` / `--automation-read-root` / `--automation-write-root`.

**Automation scorecard:** 6 done / 4 partial / 2 missing; menu wiring 663/663 live; AUTO-1 done; AUTO-219-2 (actions panel) done; AUTO-219-3 done (CLI/MCP/panel share actions_cmds.rs, `.atn` import with 90 events mapped, rest kept verbatim); control protocol `ui.set`/`ui.inspect`/`ui.move` (e.g. `ui.menu.invoke` for Select Layer Under Cursor); automation sets dialogs via `DialogHost::set_json_field`.

**Type:** 5 done / 6 partial / 0 missing.

**Reliability:** 5 done / 2 partial / 0 missing; never-crash enforced crate-wide (`#![forbid(unsafe_code)]` + `#![deny(clippy::unwrap_used, expect_used, panic, unimplemented, todo, unreachable)]` in `ui-egui`, `io`, `automation`, etc.). Atomic save as described above.

**Distribution:** 5 done / 5 partial / 1 missing.

**xtask / scorecard methodology.** `cargo xtask scorecard` regenerates `docs/scorecard.md` from `perf/budgets.toml` + `perf/baseline.json` + `crates/io/tests/it/corpus.rs` + `xtask/*-corpus.sha256` + `scorecard/*.toml` + source tree; CI runs `cargo xtask scorecard --check` to fail on staleness. Per-area TOML checklists with statuses verified against the code: Tools (36/9/0), Workspace and UI (15/6/2), File compatibility (11/14/2), Automation (6/4/2), Type (5/6/0), Reliability (5/2/0), Distribution (5/5/1), Open bugs (31/1/0). `cargo xtask parity` generates `docs/parity-checklist.md` by invoking an example with `--write`, not by hand-maintained counts.

**GPU/perf details.** Fallible allocation failure coverage (REL-212-3) still open; Camera Raw fragment-pass preview (~17–24 ms vs 222 ms CPU); flat-page streaming (TIFF flat pages up to 300k px/side, group-of-rows decode, no full-size copy).

**Dock / workspace UI details.** 12 themes (Pro/Pro Medium/Studio/Studio Light/Classic/Adwaita/Adwaita Dark/Solarized Dark/Breeze Light/Breeze Dark/Soft Dark/Soft Light), fonts Inter/JetBrains Mono, tokens enforced (`Tokens::get`), Lucide SVGs embedded (`assets/icons`, `icon_data.rs`), toolbar stroke grammar, options-bar colon labels. Documented interaction models in `ui-design.md`: Free Transform mesh (⇧ frees axes, ⌥ scales about reference, ⌘ corner distorts, ↩/double-click commits via `edit.transform`), Quick layer pick (⌘⌥⌃ on macOS only), Layers double-click (name → rename; Background → normal layer; adjustment/fill thumbnail → Properties; smart object → Edit Contents), layer masks (walk targeting; adjustments/fill layers auto-target), channels selection, path thumbnails.

---

## 3. VectorCraft — architecture

**Repo:** clean-room, pure-Rust vector illustration ("Illustrator-class") app; v0.25.1, edition 2024, `rust-version 1.95`. Workspace `crates/*` + `apps/*` + `xtask`; default-members = crates + `apps/vectorcraft` + `apps/vectorcraft-cli` + `xtask`. Lints: `unsafe_code = "deny"`, no `unwrap`/`expect`/`panic!` outside tests, max 1 comment per line. ~30 library crates + 5 apps. Apps: `vectorcraft` (desktop, winit + eframe), `vectorcraft-web` (WASM/Trunk), `vectorcraft-cli`, `vectorcraft-thumbnail-handler`, `vectorcraft-plugin-worker`.

**Load-bearing crates:**
- `geom` — the editable path model (`PathData` = list of `SubPath`; `SubPath` = list of `Anchor`s; absolute in/out handle positions; converts to `kurbo::BezPath` at render/algorithm time; document points, 1/72 in, y-down).
- `pathops` — booleans, Pathfinder, Shape Builder, Live Paint, offset/stroke, simplify/smooth, edit (boolean 1793 lines, edit 1941, fit 964, offset 848, thickness 573).
- `doc` — document (nodes, node kinds, `Document`, `Selection`, hit-testing in `crates/doc/src/hit.rs`).
- `tools` — **every tool is headless**: `Tool` trait, pointer events in → `Action`s out (`Begin`/`Preview`/`Commit`/`Exec`), never mutates the doc directly. **The single most valuable pattern for fixing tools in FireCraft.**
- `engine` — command registry (`cmd/*`), session (undo/redo, `session/undo.rs`), history, preferences, MCP.
- `render` — `vello_cpu` (SIMD, sparse strips) — pure-CPU raster, no GPU. View transform in, `Pixmap` out.
- `ui-egui` — egui 0.37 frontend; canvas, panels, toolbar, menus, shortcuts; `panel_docking.rs` for dock/float; uses `craft` facade (`craft::behavior::dock`, `craft::ui::*`) for framework behavior — not plain egui docking.

**How objects are stored:** `Document` holds a tree of `Node`s (`crates/doc/src/node/kind.rs`, `node.rs`); `NodeKind::Path` carries `PathData`; groups, compounds, symbols, blends, pattern-filled art, etc. `Selection` (`crates/doc/src/selection.rs`) holds object ids + anchors + guides.

**Rendering model:** vector documents render via `vello_cpu` at paint time (cached rasters), not through egui's GPU path. UI widgets via egui 0.37 (patched git ref `storytold/egui`). Text through skrifa/harfrust.

---

## 4. VectorCraft — pathing / vectors (the core reference for FireCraft's tooling)

**Path model** (`crates/geom/src/path.rs`):
- `Anchor` (`path.rs:34`): position + `h_in`/`h_out` (absolute handle points), `AnchorKind` (corner vs smooth). `Anchor::set_handle` (`path.rs:148`) and `link_handle` (`path.rs:182`) handle broken/linked handles (the Alt broken-handle behavior).
- `Anchors` (`crates/geom/src/anchors.rs:39`): a **custom flat vector container** (not `Vec<Anchor>`) — `to_vec`/`get_range`/`push`/`insert`/`remove`/`drain`/`splice`, `chunk_allocations`, `table_bytes`.
- `SubPath` (`path.rs:310`): `segment(i)` → `CubicBez` (`:346`), `segment_is_line` (`:353`), `to_bezpath_into` (`:372`), `bend_segment`, `insert_anchor` (`:523`), `cut_at` (`:567`), `area` (`:598`).
- `PathData` (`path.rs:607`): `to_bezpath` (`:624`), `from_bezpath` (`:632`), `bounds` (`:700`), `transform` (`:753`). Every method returns `Option`/no panic.
- `Anchors::reversed`, `SubPath::reverse`, `SubPath::signed_area` (`path.rs:395`).

**Geometry helpers** (`crates/geom/src/lib.rs`): `flatten` (`:52`) — bounded, kurbo-overriding flattener that caps per-curve segments and refuses far-out/huge curves by emitting a line; `constrain_angle_from`/`constrain_axes`/`rotate_deg` (`:90`-`180`) — exact quarter-turn handling; `reference_point` (`:163`) — Illustrator's 9-point reference-point locator.

**Hit-testing** (`crates/geom/src/hit.rs`): `fill_contains(path, rule, p)` (`:42`) — closes open subpaths explicitly (implicit close) then kurbo winding (`NonZero`/`EvenOdd`); `distance_to_outline` (`:97`) via `ParamCurveNearest`; `stroke_contains` (`:103`) with quick-bbox reject; `intersects_rect` (`:120`) — marquee: an anchor inside the rect, OR a segment crossing the 4 edges via `intersect_line`; `polygon_covers_rect` (`:10`, signed turning-number test, robust to self-intersecting stars).

Doc-wide hit-testing in `crates/doc/src/hit.rs`: `Hit`/`HitKind`/`HitOptions`/`hit_test` (`:16`, `:57`, `:632`) — top-to-bottom with scope/outline/skip-guides flags; `marquee`/`marquee_in_view`/`enclosure_candidates` (`:2693`-`2708`) — Illustrator-style "touch vs enclose" marquee selection. Tests in `crates/doc/src/hit/` (202KB) — hit-testing is heavily tested.

**Pen tool** (`crates/tools/src/pen.rs`):
- `Tool` trait (`crates/tools/src/lib.rs:130`): pointer events in → `Vec<Action>` out; `Action` = `Begin(label)` / `Preview(cmd, params)` / `Commit` / `Cancel` / `Exec(cmd, params)` (`crates/tools/src/input.rs:227-237`). `Begin` opens an undo group (snapshot); `Preview` re-applies the command onto the snapshot; `Commit` records the last preview as one undo step; `Exec` runs immediately as its own step. **Tools never mutate the document** — everything replays through the control channel and MCP.
- Engine side (`crates/engine/src/tooling.rs:1856-1960`): `apply_tool_actions` — `Begin` opens `begin_interaction` (snapshot, `tool=true`); `Preview` remembers `(cmd, params)` into `interaction.preview` and applies once on Commit (except `guide.add`/`guide.move`/9-slice guides, which show during the drag); `Commit` applies the deferred preview then `commit_interaction()`; `Cancel` → `cancel_interaction()`. Undo groups in `session/undo.rs` (per-document `UndoGroup`; cancelled groups restore doc/selection from the snapshot).
- Pen behavior: click → corner anchor; click-drag → smooth anchor with symmetric handles; `DRAG_THRESHOLD=3.0px` (`pen.rs:85`); Alt held keeps the incoming handle at `in_h` (broken handles); Shift snaps to 45° via `constrain_angle_from(ev.pos - a, 45.0, cx.constrain_angle)`; closer = mirrors pointer; Space moves the anchor; Alt+handle/anchor/segment → `AnchorTool` (`draw2/`); clicking an open end continues/joins a path. Hover routing: `snap.press`/`hover` via `DrawSnap` (`guides/snap.rs:358`).

**Direct Selection** (`crates/tools/src/direct.rs:245`): huge state machine (`State`, `spine`, `spine_more`, `mesh`, `guides`, `anchor_snap`, `handle_snap`, `move_snap`, `partial_snap`, `partial_grid`, `frame`, `handles`, `click`, `click_segment`, `click_group`, `lent_cmd`) — group selection, multi-anchor moves, handle drags with Cmd/Ctrl mirroring, smart guides, type-area frames, 9-slice guides, object-global-edit.

**Selection tool** (`crates/tools/src/select.rs:183`): marquee/object-move; `MarqueeMode` = Touching/Enclosed/Directional (`select.rs:85-87`); marquee → `hit_test`/`marquee` in `crates/doc/src/hit.rs:2693-2708`; `selection_bounds` (`:645`), `selection_box` (`:651`), `hit_center` (`:709`), `bbox_handle_points` (`:805`), `selects_behind_at` (`:1581`), `isolates` (`:1769`); `PreviewMemo` (`:501`) caches repeated overlays.

**Quick pen** (`crates/tools/src/quickpen.rs`): `Stroke` enum, `Piece`, `arc_circle`, `tick_end`, `close`, `build(base, pieces, closed)` — the QuickPen/Brush-adjacent segment builder.

**Pathops** (`crates/pathops/src/lib.rs`): booleans (`boolean.rs`, 1793 lines), click/edit (`edit.rs`, 1941), fit (`fit.rs`, 964), offset (`offset.rs`, 848), thickness (`thickness.rs`, 573), pathfinder (`pathfinder.rs`, 1821), live-paint, Shape Builder, planar geometry (`planar.rs`), sweep-axis (`sweep_axis.rs`), trap (`trap.rs`), addons (`addons.rs`, `addons/`).

**Docking / floating panels** (`crates/ui-egui/src/panel_docking.rs`):
- Framework: `craft::behavior::dock` (`Layout`, `Workspace`, `Node::{Split,Dock,Tabs}`, `Column`, `Floating<String>`, `Permissions`); `ui.dock_workspace` in `UiState`; `default_workspace` = Tools rail + Canvas + dock (Properties·Layers·Libraries + icon column). `CANVAS` is protected (`panel_docking.rs:38`); tool rails never collapse to icons and never share a column.
- `apply` (`:192`): commands update the `Arc` workspace through `request_actions(ctx, …)`; on failure falls back to `apply_all`; `settle` drops stale flyouts/raises/rails.
- `show` (`:1327`): the one draw pass. `refresh_specs(app)`; `DockArea::new(...).hide(HidePanels::{All|Except(rails)|None}).flyout(..)`, optional `.continue_move((panel, grab))` for the hand-over-move (`:1319-1326`), optional `.auto_collapse()`. Events come back as `output.requested` (re-applied after the pass), `output.events`, `output.window_files` (place drops), `output.float_space`, `output.focused/columns/windows`.
- `show_panel`/`place_panel` (`:477`, `:1808`): flyout vs float vs dock-front vs hidden; Presentation Mode (screen_mode>=3) refuses. `float_or_dock` (`:661`) → `shared_command_with`. `ui.dock` (`:543`) accepts `open/activate/close/move/float/moveFloating/setStackOpen`; `resizeStack`/`resizeSplit` explicitly refused (`:573`). `continue_move` — `hand_over = Some((panel, grab))` → `.continue_move(...)` next pass.
- **Drag/float/unpin all live in the `DockArea` gesture machinery**, not in VectorCraft code — VectorCraft only wires specs, events, raise/hand_over. Any unpin/active-cursor loss lives in the craft framework + this wiring (`panel_docking.rs:1327-1400`), evidence: the raise/hand-over/flyout dance around the single `show()` pass and the `requested` post-pass apply.

**Engine / undo / shortcuts** (`crates/engine/src/lib.rs`, `session/`):
- `Session` holds `docs: Vec<DocState>`, `journal: Journal`, undo groups, `paint`. Commands in `crates/engine/src/cmd/*` (`CommandSpec { id, label, menu: &[path], shortcut: Option<&'static str>, params doc, enabled, run }`, `cmd.rs:139`, built via `cmd!` at `cmd.rs:285`/`:288`); UI-only commands in `crates/ui-egui/src/menus.rs` (`UI_COMMANDS`). Registry lives in `cmd.rs:419` (`v.extend(shortcutset::specs())`).
- Shortcuts: default shortcuts like `Cmd+Shift+]` are platform-mapped at runtime by the UI (`crates/ui-egui/src/keymap.rs:44` `command_of`, `:111` `entry_key`, `:126` `stored_key`, `:157` `chord_of_press` — egui `Key` + `Modifiers` → `Chord`, with `Platform` mapping). User-rebindable via `shortcut_editor.rs`/`shortcut_sheet.rs` (`shortcuts/`); stored in preferences (`stored`/`profiles` modules, `keymap.rs:265`).
- Key handling: egui input → `chord_of_press` (egui keys → Chord) → `command_of` → `Session::execute`; `claims_key`/`claims_key_with` (tools/lib.rs) let tools eat keys ahead of shortcuts; `ends_on_escape` lets a tool claim Escape; tools with `composing`/`wants_text` suppress shortcuts.
- Session/undo: per-document `UndoGroup` (first edit, journal indices, batch steps); cancelled groups restore doc/selection from the snapshot (`session/undo.rs:108-175`). `Session::execute` runs a command with undo/redo.

**Testing / xtask** (evidence for FireCraft's test plan):
- All test code is per-crate `#[test]` + integration suites at `crates/<crate>/tests/it/main.rs` (one integration binary per crate).
- `crates/geom`: property tests via `proptest` (`path.rs:992-1011`, `tests/prop_geom.rs:5-14`) plus large `#[test]` modules (`anchors/arc/corners/curvature/lib/path/projective/recognize/shapes/snap`) — fill_contains, marquee, flatten bounds, quarter-turn rotation, constrain_angle; 2000-case props.
- `crates/doc/src/hit.rs` + `hit/tests.rs` (202KB) — hit_test, marquee, marquee_in_view, enclosure_candidates with explicit regressions.
- `crates/pathops/tests/it/`: `main.rs`, `ops.rs`, `prop_pathops.rs`, `props.rs`, `regressions.rs`, `hostile_params.rs` — booleans/Pathfinder/Shape Builder/Live Paint + proptest with failure-persistence regressions.
- `crates/tools/src/*`: inline test modules (pen/draw2/select/direct/draw2: 66KB/177KB/171KB/188KB test files), driven headless through `Session` + `Action` streams.
- `crates/engine/tests/`: 237+ files; `import_fuzz`, `command_sweep`, hostile inputs.
- `xtask`: `cargo xtask test` = `nextest run` over shards + doctests + i18n report (`main.rs:82`); `cargo xtask ci` = fmt check + clippy `-D warnings` + test + layers; `cargo xtask layers` enforces no crate below L6 depends on egui/eframe/winit/rfd; `cargo xtask wasm` checks `wasm32-unknown-unknown`. Integration gate = `cargo nextest run -p <crate>` (`.config/nextest.toml`).

---

## 5. Recommendations for FireCraft (evidence-based, not implemented here)

Mapped to FireCraft's known gaps: glitchy widget dragging, select-through-canvas, unpin cursor loss,
WASM Grid-toggle regression, and the overdue parity work.

1. **Adopt the headless tool layer.** FireCraft's in-place tool state machine (no replay) is the root
   of the drag-jitter bug class. Port VectorCraft's `Tool` trait + `Action::{Begin,Preview,Commit,Exec}`
   (`crates/tools/src/lib.rs:130`, `input.rs:227-237`) with snapshot-owning Begin and deferred-Preview-on-Commit
   undo grouping (`tools/src/tooling.rs:1856-1960`). Every gesture then replays through the control channel
   and the command registry — fixable on one seam.
2. **Copy `hit.rs` + `doc/src/hit.rs` semantics exactly** — implicit-close open subpaths, `fill_contains`
   with NonZero/EvenOdd winding, `intersects_rect` (anchor-inside OR segment-crosses-edge) for marquee,
   `polygon_covers_rect` convex/star rejection, `marquee`/`marquee_in_view`/`enclosure_candidates`
   ("touch vs enclose"). This is the missing selection-bug piece.
3. **Adopt `DrawSnap` + `constrain_angle_from` + `constrain_axes`** (exact quarter-turn math — no float noise
   at 0/90/180/270) and `reference_point` (9-point locator). Cheap, exact, testable.
4. **Copy the `Anchors` flat container** (`anchors.rs:39`) + `Anchor::set_handle`/`link_handle`
   (broken vs linked handles) for path anchor storage — not `Vec<Anchor>`.
5. **Booleans on `linesweeper`** (curve-preserving sweep; sliver refit; `try_boolean`/`try_normalize`
   non-panicking) — rewrite FireCraft's boolean tools on it.
6. **Docking: don't hand-roll.** Use the framework's `DockArea` (`craft::ui::patterns::dock::DockArea`) and
   the VectorCraft wiring (`panel_docking.rs`: `apply` post-pass apply, `hand_over`/continue_move, `settle`,
   `raise`) — the unpin/active-cursor-loss class lives in the raise/hand-over bookkeeping per frame.
7. **Keyboard/shortcut layer**: `cmd!` → `CommandSpec` → `chord_of_press` → user-rebindable registry —
   replace per-tool key capture; tools declare `claims_key`/`ends_on_escape`/`composing`; everything else flows
   through the registry.
8. **PhotoCraft methodology**: `cargo xtask scorecard` + `--check` gate (never hand-typed counts);
   per-area TOML checklists verified against the code; one command id per action across UI/CLI/MCP;
   floating panels designed in from the start; historical self-report as the trap to avoid.
9. **Test like they do**: one integration binary per crate (`tests/it/main.rs`), proptests over anchors/curves,
   hostile-input sweeps, `xtask layers` (no egui leakage below L6), `xtask wasm` for WASM checks. The 202KB
   hit test and 177KB direct test are how the selection behavior survived refactors.
10. **WASM regression**: keep everything below L6 free of egui/eframe/winit/rfd (enforced by
    `cargo xtask layers`). FireCraft's WASM grid/docking regression likely comes from a lib-level crate leaking
    a native dependency — move docking decisions to the app crate; keep gesture/undo/geometry crates pure.

**Explicit non-goals in this audit:** none of this is implemented; the bugs above are not fixed by this document.
