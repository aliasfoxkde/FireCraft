<div align="center">
  <img src="docs/img/logo.png" alt="FireCraft flame mark" width="96" height="96" />
  <h1>FireCraft</h1>
  <p><strong>Open Source Raster, Vector &amp; Web Graphics Editor</strong></p>
  <p>An independent, clean-room Rust editor inspired by Adobe Fireworks CS6 — running natively on Windows, Linux, macOS, and in the browser via WebAssembly &amp; PWA.</p>
  <p>
    <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>Launch Web App</strong></a> ·
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>Downloads</strong></a> ·
    <a href="docs/USAGE.md"><strong>Usage</strong></a> ·
    <a href="docs/FEATURES.md"><strong>Features</strong></a> ·
    <a href="docs/TASKS.md"><strong>Tasks</strong></a> ·
    <a href="docs/AUDIT-AND-ATOMIC-TASKS.md"><strong>UI &amp; Parity</strong></a>
  </p>
  <p>
    <a href="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml/badge.svg" /></a>
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/aliasfoxkde/FireCraft?label=release&color=blue" /></a>
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/aliasfoxkde/FireCraft" /></a>
    <a href="https://discord.gg/8uqdfdCc7"><img alt="Discord" src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?logo=discord&logoColor=white" /></a>
    <a href="https://github.com/AIshihzong/awesome-reverse-engineer-anything"><img alt="Featured in Awesome REA" src="https://img.shields.io/badge/Featured%20in-Awesome%20REA-f0b429" /></a>
  </p>
  <p>
    <img alt="Rust" src="https://img.shields.io/badge/Rust-Edition%202024%20%7C%20Pure%20Rust-000000?logo=rust" />
    <img alt="WebAssembly" src="https://img.shields.io/badge/WebAssembly-WASM%20%2B%20PWA-654FF0?logo=webassembly&logoColor=white" />
    <img alt="Platforms" src="https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20macOS%20%7C%20Web-2F5D8A" />
    <img alt="MCP Ready" src="https://img.shields.io/badge/Automation-CLI%20%2B%20MCP%20%2B%20Python%2FNode%20SDK-3A72A8" />
  </p>
  <p>
    <code>rust</code> · <code>egui</code> · <code>wasm</code> · <code>vector-graphics</code> · <code>bitmap-editor</code> · <code>adobe-fireworks</code> · <code>clean-room</code> · <code>mcp</code> · <code>artcraft</code> · <code>storytold</code>
  </p>
</div>

---

## Feature List

<details>
<summary><strong>FireCraft Feature Inventory</strong> — click to expand (vector, bitmap, text, effects, formats, scripting, automation)</summary>

### Canvas & Editing
- Transform handles: scale, rotate, skew, mirror with live preview + Numeric Transform dialog
- Subselect path-node editing: anchors, bezier handles, contour editing
- Gradient fill editing with on-canvas handles (linear, radial, conical, satin, pinch)
- Guides + grid with drag-out from rulers, snapping, smart guides
- Selection bounding box with CS6 handles; marquee, lasso, polygonal marquee, magic wand
- Command palette (Ctrl+P) over the full command registry (257+ commands)
- Undo/redo history, rewind, journal ("Save Steps As Command" + replay)

### Vector Tools
- Primitives: rect, ellipse, line, polygon, star, spiral, smart polygon (live source params)
- Paths with contours and curve handles; simplify; boolean ops (union, intersect, punch, crop)
- Stroke and fill: solid, gradients, pattern fills; align/arrange; z-order

### Bitmap Tools
- Paint family: brush, pencil, erase, fill; retouch tools
- Pixel selection with add/subtract/intersect/replace modes
- Bitmap filters: blur, sharpen, color correction, noise, and more (26 exposed via menus)
- Non-destructive live effects: drop shadow, glow, bevel variants, emboss, inner shadow

### Text
- Text objects: font, size, style, color, alignment; text styles; rich text attributes
- Text-on-path, text rectangles, multi-run markup model
- In-canvas text editor (Phase 20.1)

### Symbols & Layers
- Symbol definitions/instances: graphic, button, movie clip; nested editing
- Nine-slice guides with draggable insets; symbol instance transforms
- Layers: opacity, blend, lock, visibility; pages with export presets
- Animation states per layer with per-state fill

### Import / Export
- **Import:** PNG, JPEG, GIF (static/animated), BMP, TIFF, WebP, WBMP; `.fw.png` native; `.fw.stl` libraries
- **Export:** PNG, JPEG (baseline/progressive, matte/quality), BMP, TIFF, WBMP, WebP, GIF (animated)
- **Vector/other:** SVG (layered), PSD (layered/merged), GIF
- **Web:** `export-web` workflows — images, HTML, CSS, sprites, pages, states, layers, animated GIF

### Scripting & Automation
- CS6 ExtendScript dialect runs headless (`.jsf` corpus); sandboxed by limits
- CLI: inspect, convert, export, import, batch, replay, script, MCP server mode
- Browser bridge: `postMessage` over wasm bundle; every mutation through the same registry
- MCP (Model Context Protocol) server for AI/agent integration

### Platforms
- **Web (wasm32):** primary release target; PWA installable; <https://firecraft-web.pages.dev>
- **Desktop:** native Linux/Windows/macOS shell (egui + wgpu)
- **CLI:** headless automation + MCP server

### Document Format
- `.fw.png` read/write: `mkTS` node tree round-trips; `mkBT` tile rasters; unknown-chunk preservation
- 128×128 ARGB and 256×256 grayscale tile banks; `TIDi`/`TMCi` references

</details>

---

## Navigation

| Section | Document | Summary |
|---|---|---|
| **Getting Started** | [Usage Guide](docs/USAGE.md) · [Tutorials](docs/tutorials/getting-started.md) | Launch, keyboard shortcuts, CLI, browser bridge, MCP |
| **Wiki** | [FireCraft Wiki](https://github.com/aliasfoxkde/FireCraft/wiki) | Community guides, workflows, format notes, and troubleshooting |
| **Features** | [Features](docs/FEATURES.md) | Vector, raster, live effects, formats, scripting, web export |
| **Project Status** | [Tasks](docs/TASKS.md) · [Changelog](docs/CHANGELOG.md) · [Roadmap](docs/ROADMAP.md) | Active atomic work waves, release status, history, and version milestones |
| **UI &amp; Parity** | [Audit &amp; Atomic Tasks](docs/AUDIT-AND-ATOMIC-TASKS.md) · [CS6 Parity](docs/CS6-PARITY.md) | Source-backed CS6 audit, P0/P1/P2 defects, and 9/10 rubric |
| **Architecture** | [Architecture](docs/architecture.md) · [Toolchains](docs/TOOLCHAINS.md) | 17-crate L0–L7 engine, `app/` shell, WASM &amp; native packaging |
| **Brand &amp; Assets** | [Brand, Assets &amp; Marketing Kit](docs/BRAND-AND-ASSETS.md) | Flame mark, `Fc` tile, color tokens, and media guidelines |
| **Tasks &amp; Contributing** | [Task Board](docs/TASKS.md) · [Repository Rules](AGENTS.md) · [Contributing](.github/CONTRIBUTING.md) | Authoritative live task ledger and dev setup |

---

## Getting Started & Usage

<table>
  <tr>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>FireCraft Web App</strong></a><br>
      <sub>Run in browser (WASM + PWA installable)</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>Download Release</strong></a><br>
      <sub>Linux, macOS, Windows &amp; Web bundle</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/documentation/"><strong>Docs &amp; Tutorials</strong></a><br>
      <sub>Walkthroughs, shortcuts &amp; API reference</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://discord.gg/8uqdfdCc7"><strong>Community Discord</strong></a><br>
      <sub>Support, showcase &amp; contributor chat</sub>
    </td>
  </tr>
</table>

### Build from Source

Requires a Rust toolchain matching [`rust-version`](Cargo.toml) (see [`docs/TOOLCHAINS.md`](docs/TOOLCHAINS.md)):

```sh
git clone https://github.com/aliasfoxkde/FireCraft.git
cd FireCraft

# Run the studio application
cargo run --manifest-path app/Cargo.toml --release

# Run the full workspace CI gate
cargo run -p xtask -- ci

# Build the headless CLI
cargo build --release -p app-cli
```

<details>
<summary>CLI, Scripting &amp; MCP Examples</summary>

```sh
# Inspect a Fireworks PNG document
cargo run -p app-cli -- info artwork.fw.png

# Canonically re-emit a Fireworks PNG document
cargo run -p app-cli -- convert input.fw.png output.fw.png

# Export to WebP / PNG / SVG / HTML
cargo run -p app-cli -- export artwork.fw.png output.webp

# Import a raster image into a Fireworks PNG document
cargo run -p app-cli -- import photograph.jpg new-document.fw.png

# Start the MCP JSON-RPC server
cargo run -p app-cli -- mcp artwork.fw.png
```

See [`docs/USAGE.md`](docs/USAGE.md) for the complete CLI, shortcut, browser-bridge, and MCP reference.

</details>

---

## Live Preview

| [FireCraft Web App](https://aliasfoxkde.github.io/FireCraft/app/) | [ArtCraft WebOS](https://artcraft-webos.pages.dev/) \| [GitHub](https://github.com/aliasfoxkde/ArtCraft-WebOS) |
| :---: | :---: |
| [![FireCraft Web App](docs/img/firecraft-webapp-preview.png)](https://aliasfoxkde.github.io/FireCraft/app/) | [![ArtCraft WebOS desktop](docs/img/screenshots/artcraft-webos-desktop.png)](https://artcraft-webos.pages.dev/) |

*Left: **FireCraft Web App** running the CS6-inspired studio workspace (`v0.4.2` WASM). Right: **ArtCraft WebOS** hosting FireCraft inside the browser desktop shell.*

---

## Author & Related Ecosystem

| [More Projects by @aliasfoxkde](https://github.com/aliasfoxkde) | [StoryTold / ArtCraft Organization](https://github.com/storytold) |
| :---: | :---: |
| [![aliasfoxkde GitHub profile](docs/img/aliasfoxkde-profile.png)](https://github.com/aliasfoxkde) | [![StoryTold GitHub organization](docs/img/storytold-org.png)](https://github.com/storytold) |
| **@aliasfoxkde** — Local-first AI infrastructure, deterministic developer tools (`Amortyx`, `OpenCodifier`, `GitForge`, `Aegis`), and open-source graphics apps. [View all projects](https://github.com/aliasfoxkde?tab=repositories). | **StoryTold / ArtCraft** — Clean-room creative tools and engines (`photocraft`, `figcraft`, `craft-anything`) whose architecture and discipline FireCraft builds upon. [Explore StoryTold](https://github.com/storytold). |

---

<details>
<summary>Full Documentation Index</summary>

| Document | Purpose |
|---|---|
| [Documentation Map](docs/README.md) | Complete repository documentation index |
| [Tutorials](docs/wiki/Tutorials.md) | Keyboard-oriented walkthroughs |
| [Keyboard Shortcuts](docs/SHORTCUTS.md) | Generated shortcut reference |
| [Task Board](docs/TASKS.md) · [Audit &amp; Atomic Tasks](docs/AUDIT-AND-ATOMIC-TASKS.md) | Active waves and source-backed CS6 defect catalog |
| [Quality Program](docs/planning/QUALITY_AND_FIT-AND-FINISH_PLAN.md) | v1 9/10 per-feature quality bar |
| [Releasing](docs/RELEASING.md) · [Toolchains](docs/TOOLCHAINS.md) | Packaging recipes and release procedures |
| [WebOS Embedding](docs/WEBOS.md) | Browser `postMessage` bridge contract |
| [Repository Rules](AGENTS.md) | Clean-room policy and contributor workflow |
| [Attribution](docs/ATTRIBUTION.md) | Third-party assets and license ledger |
| [Roadmap](docs/ROADMAP.md) | Version milestones, planned features, and future scope |

</details>

<details>
<summary>Clean-Room Notice &amp; License</summary>

FireCraft is an independent, clean-room open-source project licensed under the [Apache License 2.0](LICENSE). It is **not** affiliated with, sponsored by, or endorsed by Adobe Inc. "Adobe", "Fireworks", "Photoshop", "Illustrator", and "Macromedia" are trademarks of Adobe Inc. and are referenced solely to describe compatible workflows and file formats.

</details>

---

## Roadmap & License

**[View the FireCraft Roadmap](docs/ROADMAP.md)** — Version milestones from v0.1.0 through v1.0.0, planned features, open source collaboration, and future scope.

FireCraft is licensed under the [Apache License 2.0](LICENSE). This is an independent, clean-room open-source project. It is **not** affiliated with, sponsored by, or endorsed by Adobe Inc. "Adobe", "Fireworks", "Photoshop", "Illustrator", and "Macromedia" are trademarks of Adobe Inc. and are referenced solely to describe compatible workflows and file formats.
