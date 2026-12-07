# FireCraft Architecture

FireCraft is a Rust-based hybrid vector and raster graphics editor combining a layered, clean-room 17-crate engine (`crates/*`) with an interactive `egui`/`eframe` studio shell (`app/`), a WebAssembly browser host (`web/`), and verification tooling (`xtask/`).

---

## 1. Layered Workspace Crates (`crates/*`, `xtask`, `web`)

Enforced by `cargo run -p xtask -- layers`:

| Tier | Crates | Responsibility |
|---|---|---|
| **L0** | `fwpng`, `geom`, `color`, `raster` | Zero-cross-dep foundations: `.fw.png` chunk/node codec, 2D geometry, color math, tiled raster store |
| **L1** | `doc` | Editable document model (pages, states, layers, objects, symbols, styles, masks) |
| **L2** | `vector`, `filters`, `text`, `ops` | Feature engines: vector paths/booleans, live filters/effects, rich text, document operations |
| **L3** | `compose`, `gpu`, `engine` | Deterministic CPU compositor, GPU renderer, shared command catalog (257 commands) & delta undo |
| **L4** | `io`, `scripting`, `webexport` | Import/export codecs (PNG/JPEG/GIF/WebP/SVG/PSD), `.jsf`/`.fwsteps` scripting, HTML/CSS export |
| **L5** | `app`, `app-cli`, `automation` | Native/WASM engine shell, headless CLI, MCP JSON-RPC & automation |
| **L6** | `testkit` | Shared test fixtures & golden comparison harness |
| **L7** | `xtask` | CI gates (`ci`, `layers`, `wasm`, `corpus`, `reachability`, `dist`) |

---

## 2. Studio Application Shell (`app/`)

`app/` (`firecraft`) provides the CS6-inspired studio UI over `egui`/`eframe` 0.37 for Windows, Linux, macOS, and WebAssembly (`pages.yml` & `release.yml`):

- **Tools & Canvas (`app/src/canvas.rs`, `app/src/panels/tools.rs`):** 36 tools across 6 CS6 categories (Select, Bitmap, Vector, Web, Colors, View), adaptive grid/rulers/guides, 2-Up/4-Up preview, and context menus.
- **Panels & Docks (`app/src/layout.rs`, `app/src/panels/`):** 21 dockable/floating panels (`Optimize`, `History`, `Align`, `Path`, `Pages`, `States`, `Layers`, `Styles`, `ColorPalette`, `ColorMixer`, `Swatches`, `Info`, `SpecialChars`, `ImageEditing`, `AutoShapes`, `AutoShapeProps`, `DocumentLibrary`, `CommonLibrary`, `CssProperties`, `Url`, `Behaviors`) plus Desktop, Tablet, and Mobile workspace presets.
- **Menus & Dialogs (`app/src/menus.rs`, `app/src/dialogs/`):** 10-menu bar with keyboard mnemonics, command palette (`Ctrl+K`), file browser, setup/export dialogs, and PWA/fullscreen integration (`app/index.html`, `app/manifest.webmanifest`, `app/sw.js`).
- **Automation (`app/src/mcp.rs`, `app/src/host_client.rs`):** Built-in CLI, MCP server, and `postMessage` WebOS host bridge.

---

## 3. Design Principles

- **Clean-room implementation:** No proprietary Adobe code or assets; behavioral parity is verified against public docs, user-observed workflows, and corpus fixtures.
- **Safety & hostile-input discipline:** Core crates forbid `unsafe` and avoid panics (`Result`-based error handling with bounded allocations).
- **WASM-first portability:** Core crates avoid C toolchains and OS-thread assumptions so desktop and browser builds share identical logic.
- **Deterministic verification:** `xtask ci` and `tools/v1_audit.py` enforce layering, formatting, tests, corpus digests, and fail-closed feature receipts.

See [`docs/PLANNING.md`](PLANNING.md) for the format specification and [`docs/WEBOS.md`](WEBOS.md) for the browser embedding contract.
