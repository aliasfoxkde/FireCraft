# Two-Tree Editor Consolidation — Gate 0 Baseline Receipt

- **Date:** 2026-12-07
- **Repository:** `aliasfoxkde/FireCraft` (`C:/Repos/FireCraft`)
- **Consolidation branch HEAD:** `a0ccb65` (`plan/two-tree-editor-consolidation-2026-12`, PR #244 DRAFT)
- **Production `main` HEAD:** `045fcc8` (tag `v0.3.18` published via workflow run `47971997693`)
- **Active Toolchain:** `rustc` / `cargo` pinned to `1.99.1` via `rust-toolchain.toml` (`x86_64-pc-windows-msvc` installed locally; `wasm32-unknown-unknown` not installed locally; `.github/workflows/pages.yml` installs `1.100.0` + `wasm32-unknown-unknown`)

---

## CT-01 — Freeze Source & Worktree

- **Repository verified:** `aliasfoxkde/FireCraft`.
- **Worktrees:**
  - `C:/Repos/FireCraft` (`plan/two-tree-editor-consolidation-2026-12` @ `a0ccb65`)
  - `C:/Repos/FireCraft-wt-10x-lab` (`7223b05`)
  - `C:/Repos/FireCraft-wt-maintainability` (`03bc488`)
- **Open PRs at baseline:** `#244` (DRAFT, `plan/two-tree-editor-consolidation-2026-12`), `#242`, `#202`.
- **Open Issues at baseline:** `#126`, `#96`, `#95`, `#80`, `#64`, `#63`, `#62`, `#60`, `#59`, `#53`, `#52`, `#51`, `#50`, `#31`.
- **Release tags:** `v0.3.18` (re-tagged on `045fcc8` and published) through `v0.3.11`.
- **Case-sensitivity note (NTFS):** `docs/archive/planning/release-compaign/Planning.md` vs `PLANNING.md` shows case-collision dirtiness on Windows NTFS; excluded from all commits.

---

## CT-02 — Cargo Graph Inventory

| Axis | Root Workspace (`Cargo.toml` + `Cargo.lock`) | Standalone (`app/Cargo.toml` + `app/Cargo.lock`) |
|---|---|---|
| Membership | 17 members: `crates/{app,app-cli,color,compose,doc,engine,filters,fwpng,geom,io,raster,scripting,text,vector,webexport}`, `xtask`, `web` (`exclude = ["app"]`) | Single crate: `firecraft` `0.3.18` |
| Edition / MSRV | `edition = "2024"`, `rust-version = "1.95"` | `edition = "2024"`, no `rust-version` pinned |
| License | `Apache-2.0` | `MIT` |
| `eframe` / `egui` | `0.36.2` (`egui_extras 0.36.2`, `accesskit 0.24.1`) | `0.37.0` (`glow`, `persistence`, `serde`) |
| `image` | `0.25.9` | `0.25.10` (`png`, `jpeg`, `gif`, `webp`, `tiff`, `bmp`, `ico`) |
| `base64` | `0.22` | `0.23` |
| Vector/Text/JS | `resvg 0.45.1`, `tiny-skia 0.11.4`, `vello_cpu 0.1.0` & `0.3.0`, `rustybuzz 0.20.1`, `boa_engine 0.20.0` | `geo 0.33.1`, custom SVG/raster/text modules |
| Native-only deps | `arboard 3.6.1`, `app-cli` (`scripting` / `lossy-webp`) | `arboard 3.7`, `windows 0.101` (`shell_windows.rs`) |
| WASM deps | `web/Cargo.toml`: `wasm-bindgen 0.2`, `web-sys`, `js-sys`, `serde-wasm-bindgen 0.6` | `app/Cargo.toml` target `wasm32`: `wasm-bindgen 0.2`, `wasm-bindgen-futures 0.4`, `js-sys 0.3`, `web-sys 0.3` |
| Lints | `unsafe_code = "forbid"`, `unwrap_used`/`expect_used`/`panic`/`todo`/`unimplemented`/`unreachable` = `"deny"` | `unsafe_code = "deny"`, `clippy::correctness = "deny"`, style/perf/suspicious = `"warn"` |

---

## CT-03 — Source Ownership Matrix

| Subsystem | Root Workspace (`crates/*`, `web/`) | Standalone (`app/src/*`) |
|---|---|---|
| **Document Model** | `crates/doc/src/{lib.rs,model.rs,registry.rs,fwmap.rs,library.rs}` (`Document`, `Registry`, `ObjectData`, `Page`, `Layer`, `Cell`, `fwmap`) | `app/src/doc.rs` (`Document`, `Obj`, `Shape`, `LiveEffect`, uses `egui::{Color32, Vec2}`), `app/src/page.rs` |
| **Geometry** | `crates/geom/src/` | `app/src/geometry.rs`, `app/src/formats/svg_paths.rs` |
| **Raster / Color / Filters** | `crates/color`, `crates/raster`, `crates/filters`, `crates/compose` | `app/src/colors.rs`, `app/src/formats/raster_shapes.rs`, `app/src/formats/raster_effects.rs` |
| **Vector & Text** | `crates/vector`, `crates/text` | `app/src/doc.rs`, `app/src/canvas.rs`, `app/src/fonts.rs` |
| **Rendering / Canvas** | `crates/compose`, `crates/app/src/{canvas.rs,editor.rs,shell/canvas_ui.rs}` | `app/src/canvas.rs`, `app/src/formats.rs` |
| **Commands & Session/History** | `crates/engine/src/{lib.rs,session.rs,registry.rs,catalog/*,history.rs,delta.rs,journal.rs}` (`Session::apply`, inverse `Delta`, per-doc `History`) | `app/src/app.rs` (`FireCraft.doc` + `open_docs[active_doc]`, global `undo`/`redo: Vec<Snapshot>`), `app/src/mcp.rs` (`COMMAND_CATALOG`), `app/src/dialogs/commands.rs` |
| **File Formats** | `crates/fwpng`, `crates/io`, `crates/webexport` | `app/src/formats.rs` (`image` crate + JSON-in-PNG `iTXt` + native SVG/HTML5), `app/src/app/files.rs` |
| **Persistence** | `crates/app/src/shell/recovery.rs` | `app/src/persistence.rs` (`WorkspaceSnapshot` v1, `MAX_DOC_BYTES = 4_500_000`, `localStorage` on WASM, `workspace.json` on native) |
| **UI Shell / Menus / Panels / Dialogs** | `crates/app/src/{main.rs,menus.rs,keymap.rs,toolstrip.rs,shell/*}` (`mod.rs` + 26 submodules) | `app/src/{main.rs,app.rs,layout.rs,layout/chrome.rs,menus.rs,theme.rs,icons/*,panels/*,dialogs/*}` |
| **CLI & MCP** | `crates/app-cli/src/{main.rs,mcp.rs,ops.rs,channel.rs,info.rs,io.rs}` (`firecraft-cli`, `serve`, `mcp`, `run-script`) | `app/src/mcp.rs` + `app/src/main.rs` (`firecraft info/export/batch/list-commands/mcp`, JSON-RPC `2025-06-18`) |
| **WebOS / Host Automation** | `web/src/main.rs` + `crates/app` | `app/src/host_client.rs` (`webos-host` <-> `firecraft` `postMessage`, `MAX_HOST_BYTES = 64 MiB`) + `app/src/harness.rs` |
| **Test Suites** | `crates/*/tests/` + unit `#[cfg(test)]` | `app/src/harness.rs` (`#[cfg(test)]`), `app/tests/{cli.rs,hygiene.rs,mcp.rs}` |

---

## CT-04 — Cross-Tree Feature Matrix (Verified Workflows)

| Capability | Root Workspace (`crates/app` + `app-cli` + `web`) | Standalone (`app/`) |
|---|---|---|
| **Tools & Gestures** | `Editor` + `Tool` enum covering Select (Pointer, Subselect, Scale, Skew, Distort, Crop), Bitmap Selection (Marquee, Elliptical, Lasso, Polygonal, MagicWand, SelectSimilar), Paint/Retouch (Paintbrush, Pencil, Eraser, Blur, Sharpen, Smudge, Dodge, Burn, RubberStamp, RedEyeRemoval, ReplaceColor), Vector, Web, Colors, View; routed through `Session::apply`. | Full CS6-style tool palette + interactive canvas (`canvas.rs`) + `app/src/app/{arrange,edit,files,find_replace,object}.rs`, including Pen handles, Subselect anchor editing, Brush/Stamp raster painting, Crop, Eyedropper, Slice/Hotspot editing. |
| **Menus & Shortcuts** | `crates/app/src/menus.rs` (4,468 lines; CS6 `RT_MENU` 128 layout; unwired rows marked `Action::Inert`). | `app/src/menus.rs` + `app/src/layout.rs` (10 menus, shortcuts including `Ctrl+Shift+Y` Repeat Last, `Ctrl+U` Preferences, `Ctrl+K` Command Palette). |
| **Panels & Multi-tab** | `crates/app/src/shell/{panels.rs,panels_web.rs,panel_windows.rs,timeline.rs,slice_editor.rs,optimize.rs,filters_ui.rs}` | Docking panels (`panels/{mod,bodies,color,geometry,properties,tabs,tools}.rs`), MRU multi-tab (`open_docs`), Original/Preview/2-Up/4-Up views, splash/setup/about/AI/MCP/Find-Replace/Confirm/Commands dialogs. |
| **Formats & Export** | Lossless Fireworks `.fw.png` node tree (`fwpng` + `doc::fwmap`), `io` encoders/decoders, `webexport` workflows (`images|html|css|sprites|properties|pages|states|layers|gif`). | `formats.rs` (`Png`, `Jpeg`, `Gif`, `WebP`, `Tiff`, `Bmp`, `Ico`, `Svg`, `Html`; `Avif`/`Heic`/`Psd`/`Ai` enum variants stubbed/unsupported), JSON-in-PNG `iTXt`, scale 25–400% Lanczos3, live effects (`DropShadow`, `InnerShadow`, `Glow`, `GaussianBlur`, `ColorAdjust`, `Bevel`). |
| **CLI / MCP / Scripting** | `firecraft-cli` (`info`, `convert`, `apply`, `export`, `import`, `batch`, `export-web`, `run-script` JSF via `boa_engine`, `serve`, `mcp`). | `firecraft` binary includes headless `info`, `export`, `batch`, `list-commands`, `mcp` (`2025-06-18`, 6 tools + `document://current`); no `.jsf` JS engine. |
| **WebOS & Live Deploy** | `web/` (`firecraft-web`, `postMessage` bridge) — NOT deployed by `pages.yml`. | Deployed live to GitHub Pages (`/app/`) & Cloudflare Pages (`firecraft-web.pages.dev`); verified `v0.3.18` with `host_client.rs` origin-pinned `postMessage` bridge. |
| **Accessibility** | `eframe` `accesskit` feature enabled in `crates/app/Cargo.toml`. | `egui` 0.37 built-in accessibility + `every_alt_mnemonic_opens_its_menu_and_escape_closes_it` harness test; no explicit `accesskit` feature override. |

---

## CT-05 — Build & Release Path Trace

| Pipeline / Script | Manifest / Binary Built | Source Tree Consumed | Gates Covered |
|---|---|---|---|
| `.github/workflows/ci.yml` (`CI (backup)`) | Root workspace (`xtask ci`) | `crates/*`, `web/`, `xtask` | Action SHA pins, release-script selftest, `aegis` secret scan, `xtask ci` (skips `app/`). |
| `.github/workflows/pages.yml` | `app/` WASM (`wasm-bindgen`, `wasm32-unknown-unknown`, Rust `1.100.0`) + `site/` | `app/` + `site/` | Builds & curls `index.html`, `firecraft.js`, `firecraft_bg.wasm`, `BUILD-INFO.txt` on GH Pages. |
| `.github/workflows/deploy-site.yml` | `site/` static Cloudflare preview (`marketing-review`) | `site/` | `node --test tests/site-release-loader.test.mjs`, basic `grep` checks. |
| `.github/workflows/release.yml` | **Hybrid:** `xtask dist --native` (Debian 12 DEB + tarball from root `crates/app` & `app-cli`), `packaging/build-appimage.sh`, `app/` WASM (`firecraft-web-<ver>.zip` + Cloudflare Pages production deploy), `xtask dist --source/--sbom/--provenance/--manifest`, macOS + Windows archives | **Both:** native/DEB/CLI/source/SBOM from root workspace; web bundle from `app/` | DEB install smoke (`packaging/deb/verify-install.sh`), SBOM, SHA256 (`set -o pipefail` added in `045fcc8`), `xtask dist --verify-provenance`, `xtask dist --verify-manifest`. |
| `packaging/build-appimage.sh` | `FireCraft-<ver>-x86_64.AppImage` | Root `target/release/{firecraft,firecraft-cli}` | Packages desktop entry + icon; output path fixed in `8ea41ee`. |

---

## CT-06 — Baseline Tests & Quality (Run Independently on `a0ccb65`)

- **Formatting (`cargo fmt --all -- --check`):** **pass**.
- **Standalone `app/` (`--manifest-path app/Cargo.toml`):**
  - `cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings`: **pass** (zero warnings).
  - `cargo test --offline --manifest-path app/Cargo.toml`: **327 passed, 0 failed, 1 ignored**
    - Unit + harness (`src/main.rs`): **301 passed, 0 failed, 1 ignored**
    - `tests/cli.rs`: **12 passed, 0 failed**
    - `tests/hygiene.rs`: **4 passed, 0 failed**
    - `tests/mcp.rs`: **10 passed, 0 failed**
- **Root Workspace (`--workspace`):**
  - `cargo clippy --offline --workspace --all-targets -- -D warnings`: **pass** (zero warnings).
  - `cargo test --offline --workspace --no-fail-fast`: **1,841 passed, 1 failed, 1 ignored** across **88** test suites (`xtask` unit test 1 ignored; `app-cli` `tests/batch.rs::batch_options_accept_a_file_path` **failed** on Windows because `crates/app-cli/tests/batch.rs:252` hardcodes `/var/tmp/firecraft-batch-options.json`, returning `Os { code: 3, kind: NotFound }`).
  - `cargo run --offline -p xtask -- layers`: **pass** (`[xtask] layers ok`).
  - `cargo run --offline -p xtask -- stamps`: **pass** (`17 manifests, packaging/deb/control and Cargo.lock agree on 0.3.18`, license + version stamps verified).
- **Unavailable locally:** `wasm32-unknown-unknown` target is not installed on this Windows host (covered by `.github/workflows/pages.yml` and `.github/workflows/release.yml`).

---

## CT-07 — Audit & Planning Document Reconciliation

| Document | Baseline / Date | Current Status | Notes |
|---|---|---|---|
| `docs/audits/AUDIT-2026-11-30.md` | 2026-11-30 (`fix/product-copy-claims`) | **Superseded / Historical** | Pre-merge standalone snapshot (285 tests); WASM fixes, theme, export scale, and WebOS origin pinning all landed on `main`. |
| `docs/planning/PRIMARY-REPO-RESET-AND-CONSOLIDATION-PLAN.md` | 2026-11-26 (`e415a33`) | **Superseded** | Treated `FireCraft-CraftAnything-Experiment` as canonical; both trees now live inside `aliasfoxkde/FireCraft` (`CT-15` owner confirmation pending). |
| `docs/audits/ARCHITECTURE-AND-QUALITY-REPORT-2026-12-07.md` | 2026-12-07 (`db65f50`) | **Current (with updates)** | Candidates 1–5 (`canvas`/`interaction`, `CommandRegistry`, `DocumentSession`, `formats` geometry sharing, `ModalStack` + `crates/app` clarity) remain open; `.unwrap()` and font `16 MiB` fixes landed; stale repo URLs fixed. |
| `docs/planning/v1-quality-program/MAINTAINABILITY-REPORT.md` | `3c89f23` | **Current** | F-01..F-10 (`app/src/app.rs` now 7,967 lines, dual `doc`/`open_docs`, `doc.rs` -> `egui`, global `undo`/`redo`, fragmented commands) remain open and directly motivate `CT-09`..`CT-42`. |

---

## CT-08 — Release `47960740801` Investigation & Resolution

- **Failure:** Workflow run `47960740801` failed at `Generate provenance statement` (`release artifact missing: firecraft-web-0.3.18.zip`).
- **Root Cause:** `.github/workflows/release.yml` executed `Zip web bundle` with `working-directory: app/dist/wasm` (3 levels below repo root) and wrote to `../../dist/firecraft-web-${VERSION}.zip` (`app/dist/` instead of repo root `dist/`). `Generate checksums` also lacked `set -o pipefail`, masking missing-file exit codes before `xtask dist --provenance` caught the missing artifact.
- **Resolution & Proof:** Fixed on `main` in commit `045fcc8` (PR #245: `../../../dist/firecraft-web-${VERSION}.zip` + `set -o pipefail`). Re-tagged `v0.3.18` on `045fcc8`; workflow run `47971997693` passed `Zip web bundle`, `Generate checksums`, `Generate provenance statement`, `create draft release`, macOS/Windows builds, and Cloudflare Pages deploy, and `v0.3.18` was published with all 14 assets.
