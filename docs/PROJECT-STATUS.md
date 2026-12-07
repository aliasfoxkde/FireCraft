# FireCraft Project Status

**Current Release:** [`v0.3.16`](https://github.com/aliasfoxkde/FireCraft/releases/tag/v0.3.16) (published 2026-12-06) · **Workspace Version:** `0.3.16`

FireCraft is functional, actively developed software—combining a clean-room 17-crate Rust document/compositor engine with an egui/eframe CS6-inspired studio shell (`app/`).

---

## Live Deployments

- **FireCraft Web App (Production Pages):** <https://firecraft-web.pages.dev/>
- **FireCraft Web App (GitHub Pages):** <https://aliasfoxkde.github.io/FireCraft/app/>
- **Review Preview (`v0.3.16`):** <https://wasm-review-v0-3-16.firecraft-web.pages.dev/>
- **Documentation Site:** <https://aliasfoxkde.github.io/FireCraft/documentation/>
- **Companion ArtCraft WebOS:** <https://artcraft-webos.pages.dev/>

---

## What Is Implemented

- **Native Document Format:** Fireworks PNG (`.fw.png`) read/write, preserving unrecognized document nodes and chunks in `crates/fwpng`.
- **Import & Export:** PNG, JPEG, GIF (including animated GIF), BMP, TIFF, WebP, WBMP, SVG, HTML5+CSS, and PSD workflows.
- **Vector Editing:** Paths, Bézier handles, primitives (Rectangle, Rounded Rectangle, Ellipse, Polygon, Star, Line), Knife cutting, Join Paths, boolean operations, fills, strokes, gradients, alignment, and arrangement.
- **Bitmap Editing:** Raster Paint Brush (size, feather, opacity, tip shape), Eraser (size, feather, tip shape), Rubber Stamp (`Alt+Click` pixel cloning), Pencil, Blur/Sharpen/Dodge/Burn filters, Replace Color, Red Eye Removal, and Paint Bucket.
- **Canvas & Multi-Document:** Multi-document tabs, Two-Up / Four-Up image preview, adaptive grid, guides, rulers, snapping, zooming and panning, and mobile/tablet/desktop workspace presets with PWA install & fullscreen support.
- **Text, Symbols & Effects:** In-canvas text editing, symbol definitions/instances, nine-slice guides, and live effects (Drop Shadow, Inner Shadow, Glow, Bevel, Blur, Color Adjustments).
- **Automation & Embedding:** 257 registered engine commands (`crates/engine`), ExtendScript-compatible `.jsf` / `.fwsteps` scripting, headless CLI (`app-cli`), browser `postMessage` bridge, and MCP JSON-RPC server.

---

## Authoritative Trackers

- **Live Task Board:** [`docs/TASKS.md`](TASKS.md)
- **Phase Roadmap:** [`docs/NEXT.md`](NEXT.md)
- **v1 Quality Audit Tool:** [`tools/v1_audit.py`](../tools/v1_audit.py)
- **Feature Surface:** [`docs/FEATURES.md`](FEATURES.md)
- **UI & Parity Work:** [`docs/UI-AND-PARITY-WORK.md`](UI-AND-PARITY-WORK.md)
