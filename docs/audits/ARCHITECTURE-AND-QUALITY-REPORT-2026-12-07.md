# FireCraft — Architecture, Code-Review & Production-Readiness Report (2026-12-07)

Generated using `improve-codebase-architecture`, `code-review`, and `codebase-design` across `main` (`db65f50`) and open issues `#26`–`#126`.

---

## 1. Architecture Deepening Opportunities (`improve-codebase-architecture` + `codebase-design`)

### Candidate 1 (`Strong` — Top Recommendation): Deepen the Canvas Input & Hit-Test Seam
- **Files:** `app/src/canvas.rs` (`show`, `hit_test*`), `app/src/app.rs` (`on_pointer_down`, `on_pointer_drag`, `on_pointer_up`, `Drag`/`DragKind`).
- **Problem:** Bidirectional coupling across a leaked seam: `canvas::show` mutates `app.doc.pan`, `app.doc.zoom`, `app.selected`, and `app.pen_drag_anchor`, while `app::on_pointer_*` calls back into `canvas::hit_test*`. Neither hit-testing nor the ~1,500-line pointer state machine is testable without an `egui::Context`.
- **Solution:** Extract a pure document-space `interaction` **module** owning hit-testing and pointer/drag/pen transitions behind a narrow **interface** (`hit_test(&Document, view, doc_pos)` and `handle_canvas_event(...) -> CanvasOutcome`), turning `canvas::show` into a thin `egui` **adapter**.
- **Benefits:** High **locality** (tool/hit-test/drag bugs live in one place), **leverage** (egui, `harness.rs`, and headless pointer replay share one interface), and unit **testability** without egui.

### Candidate 2 (`Strong`): Unify Command Dispatch Behind `CommandRegistry` & Replace Hand-Rolled JSON in `mcp.rs`
- **Files:** `app/src/mcp.rs`, `app/src/dialogs/commands.rs`, `app/src/menus.rs`, `app/src/layout.rs`, `app/src/app.rs` (`apply_host_request`).
- **Problem:** Five **adapters** (MCP, Command Palette `PaletteAction`, Menus, Main Toolbar, Shortcuts) duplicate command wiring; `mcp.rs` uses string-slicing JSON helpers (`extract_json_id`, `extract_json_str`) instead of `serde_json::Value`.
- **Solution:** Extract a typed `commands::CommandSpec` registry + `dispatch(app, id, args: Option<&serde_json::Value>) -> Result<CommandOutcome, String>` **interface**, making all 5 surfaces thin adapters and replacing `mcp.rs` string-slicing with `serde_json`.

### Candidate 3 (`Strong`): Encapsulate Document, Selection & Undo Behind `DocumentSession`
- **Files:** `app/src/app.rs`, `app/src/panels/tabs.rs`, `app/src/panels/properties.rs`, `app/src/panels/bodies.rs`.
- **Problem:** Public `app.doc` / `open_docs` fields let panels mutate pages directly (`tabs.rs:57-72`) without `push_undo`, `dirty`, or texture-cache invalidation.
- **Solution:** Introduce `DocumentSession` exposing read-only `&Document` to UI adapters and transactional edit methods enforcing `push_undo`, `dirty`, and selection clamping at one seam.

### Candidate 4 (`Worth exploring`): Share Geometry & Effect Evaluation Between `canvas.rs` and `formats.rs`
- **Files:** `app/src/canvas.rs`, `app/src/formats.rs`, `app/src/formats/raster_shapes.rs`, `app/src/formats/raster_effects.rs`.
- **Problem:** Interactive rendering and flat export independently re-implement shape geometry, gradients, and drop-shadow bounds.
- **Solution:** Extract canonical flattened contour/gradient evaluation behind one pure **module**; `canvas.rs` and `formats.rs` become rendering **adapters**.

### Candidate 5 (`Worth exploring`): Collapse `show_*` Modal Booleans into `ModalStack` & Clarify `app/` vs `crates/app`
- **Files:** `app/src/app.rs`, `app/src/canvas.rs`, `app/src/layout.rs`, `crates/app/`.
- **Problem:** 13+ independent `show_*` booleans must be enumerated manually for `Esc` and canvas blocking; `crates/app` (`eframe 0.36`) and `app/` (`eframe 0.37`) duplicate shells.
- **Solution:** Replace modal booleans with `ModalStack` (`is_blocking_canvas()`, `dismiss_top()`) and mark `crates/app` legacy/archived in docs.

---

## 2. Two-Axis Code Review (`code-review`, `HEAD~8..HEAD`)

### Standards Axis
1. **Production `.unwrap()` calls (FIXED in `fix/audit-hardening-and-cleanup`):** `app/src/app/object.rs` had 7 `.unwrap()` calls in `join_contours_with_handles` and `clip_polygon_halfplane` (missed because `app` is excluded from workspace clippy). Replaced with safe `Option` guards.
2. **Hostile-input file cap (FIXED in `fix/audit-hardening-and-cleanup`):** `app/src/fonts.rs` `activate_family` and `load_font_file` now enforce a `16 MiB` file-size cap before reading font bytes.
3. **Duplicated raster brush/stamp math (Backlog):** `paint_brush_at` and `stamp_at` in `app/src/app.rs` share identical smoothstep feather and Porter-Duff `over` blending loops — queued for extraction into a shared bitmap kernel helper.
4. **Primitive obsession (Backlog):** `combine_paths_op(&mut self, op: &str)` in `app/src/app/object.rs` and tuple key `(u64, usize, usize)` in `app/src/app.rs`.

### Spec & Production-Readiness Axis
- **Verified Delivered:** CS6 Properties & Web Slicing revamp (`PR #211`), live panel drag preview (`PR #211`), `CowPixels` + dirty texture invalidation (`PR #213`), 99/99 `v1_audit.py` receipts (`PR #219`), `Ctrl+Shift+Y` Repeat Last + CLI/MCP parity + Python/Node SDKs + OS/dynamic Font Catalog (`PR #221`), CodeQL default-setup conflict disabled on GitHub, and all 6 Community Polls live (`#228`–`#233`).
- **Stale Repo Links (FIXED):** Replaced `FireCraft-CraftAnything-Experiment` in `app/src/app.rs`, `app/src/dialogs/about.rs`, `app/src/demo.rs`, and `packaging/linux/io.github.aliasfoxkde.FireCraft.metainfo.xml`.

---

## 3. Open GitHub Issues Audit (`#26`–`#126`)

| Issue | Status | Action / Finding |
|---|---|---|
| `#26`, `#27` | Implemented | CS6 keymap (`CS6_KEYMAP`) and `main_toolbar` implemented in `main`; close with receipt |
| `#36` | Implemented | `.gitforge.yml` uses `CARGO_NET_OFFLINE=false` + cache + `ci_refresh_stale_crates.sh`; close with receipt |
| `#37` | Mis-filed | `gitforge-runner` belongs to `GitForge` repo, not `FireCraft`; close with transfer note |
| `#45`, `#49` | Implemented | DEB verify-install (`debian:12-slim`) + `build-appimage.sh` (`release.yml`); close `#49` & `#45` |
| `#126` | Explained in repo | `.gitforge.yml:455` documents GitForge `TriggerType::Push` behavior + inline tag gate |
| `#31`, `#59`, `#60`, `#96` | Partial | `release.yml` builds Windows ZIP; Inno Setup `.exe` (`firecraft.iss`) & clean-VM lifecycle smoke remain |
| `#62`, `#63`, `#64` | Partial | `release.yml` builds macOS arm64 tarball; Universal `.dmg` + `.icns` + native macOS smoke remain |
| `#50`, `#51`, `#52`, `#53` | Open | Clean-host AppImage functional smoke & Flatpak CI build/sandbox smoke remain |
| `#80`, `#95` | Open | Per-crate coverage floors/`missing_docs` (`#80`) and AVIF decode (`#95`) remain |
