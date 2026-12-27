<div align="center">
  <img src="docs/img/logo.png" alt="FireCraft flame mark" width="96" height="96" />
  <h1>FireCraft</h1>
  <p><strong>Open-Source Raster, Vector &amp; Web Graphics Editor</strong></p>
  <p>An independent, clean-room Rust editor inspired by Adobe Fireworks CS6 — running natively on Windows &amp; Linux, and in the browser via WebAssembly &amp; PWA.</p>

  <p>
    <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>Launch Web App ↗</strong></a> ·
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>Download Latest</strong></a> ·
    <a href="https://aliasfoxkde.github.io/FireCraft/"><strong>Website</strong></a> ·
    <a href="docs/USAGE.md"><strong>Usage</strong></a> ·
    <a href="docs/FEATURES.md"><strong>Features</strong></a> ·
    <a href="docs/TASKS.md"><strong>Tasks</strong></a>
  </p>

  <p>
    <a href="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml/badge.svg" /></a>
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/aliasfoxkde/FireCraft?label=release&amp;color=ff8b24" /></a>
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/aliasfoxkde/FireCraft" /></a>
    <a href="https://discord.gg/8uqdfdCc7"><img alt="Discord" src="https://img.shields.io/badge/Discord-Join%20Community-5865F2?logo=discord&amp;logoColor=white" /></a>
    <a href="https://github.com/AIshihzong/awesome-reverse-engineer-anything"><img alt="Featured in Awesome REA" src="https://img.shields.io/badge/Featured%20in-Awesome%20REA-f0b429" /></a>
  </p>
  <p>
    <img alt="Rust Edition 2024" src="https://img.shields.io/badge/Rust-Edition%202024-000000?logo=rust" />
    <img alt="WebAssembly + PWA" src="https://img.shields.io/badge/WebAssembly-WASM%20%2B%20PWA-654FF0?logo=webassembly&amp;logoColor=white" />
    <img alt="Platforms" src="https://img.shields.io/badge/Platforms-Windows%20%7C%20Linux%20%7C%20Web-2F5D8A" />
    <img alt="Automation" src="https://img.shields.io/badge/Automation-CLI%20%7C%20MCP%20%7C%20SDK-3A72A8" />
  </p>
</div>

---

## Live Preview

| [FireCraft Web App (GitHub Pages)](https://aliasfoxkde.github.io/FireCraft/app/) | [ArtCraft WebOS](https://artcraft-webos.pages.dev/) |
| :---: | :---: |
| [![FireCraft Web App](docs/img/firecraft-webapp-preview.png)](https://aliasfoxkde.github.io/FireCraft/app/) | [![ArtCraft WebOS desktop](docs/img/screenshots/artcraft-webos-desktop.png)](https://artcraft-webos.pages.dev/) |

*Left: **FireCraft Web App** running the CS6-inspired studio workspace in WebAssembly (also mirrored at [firecraft-web.pages.dev](https://firecraft-web.pages.dev)). Right: **ArtCraft WebOS** hosting FireCraft inside a browser desktop shell.*

---

## Highlights

<table>
  <tr>
    <td valign="top" width="25%">
      <strong>Vector + Bitmap Hybrid</strong><br />
      <sub>Layered paths, Bézier curves, smart shapes, multi-stop gradients, SVG import/export, painting, and non-destructive live effects.</sub>
    </td>
    <td valign="top" width="25%">
      <strong>Native <code>.fw.png</code> Interop</strong><br />
      <sub>Reads/writes <code>mkTS</code> trees and <code>mkBT</code> tiles with unknown-chunk preservation. Full CS6 parity is actively tracked in <a href="https://github.com/aliasfoxkde/FireCraft/issues/289">issue #289</a>.</sub>
    </td>
    <td valign="top" width="25%">
      <strong>Cross-App Web Handoff</strong><br />
      <sub>Accepts SVG, PNG, JPEG, WebP, and <code>.fw.png</code> files directly from companion web apps (e.g. <code>img2svg</code>) via <code>window.postMessage</code> or URL hash fragments.</sub>
    </td>
    <td valign="top" width="25%">
      <strong>Scriptable &amp; Opt-In</strong><br />
      <sub>Shared command registry powers the GUI, headless CLI, MCP server, SDK, and opt-in extensions (Intelligence, Notebook, Terminal, Debug).</sub>
    </td>
  </tr>
</table>

---

## Quick Start

<table>
  <tr>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>Launch Web App</strong></a><br />
      <sub>No install · WASM + PWA</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>Download Release</strong></a><br />
      <sub>Windows, Linux &amp; Web bundles</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/documentation/"><strong>Docs &amp; Tutorials</strong></a><br />
      <sub>Guides, shortcuts &amp; API reference</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://discord.gg/8uqdfdCc7"><strong>Community Discord</strong></a><br />
      <sub>Support, feedback &amp; showcase</sub>
    </td>
  </tr>
</table>

### Build from Source

Requires a Rust toolchain matching [`Cargo.toml`](Cargo.toml) (see [`docs/TOOLCHAINS.md`](docs/TOOLCHAINS.md)):

```sh
git clone https://github.com/aliasfoxkde/FireCraft.git
cd FireCraft

# Run the desktop studio application
cargo run --manifest-path app/Cargo.toml --release

# Build the headless CLI & MCP server
cargo build --release -p app-cli

# Run the workspace CI gate
cargo run -p xtask -- ci
```

<details>
<summary><strong>CLI, Scripting &amp; MCP Examples</strong></summary>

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

Dockerfiles for web and desktop containers live under [`packaging/docker/`](packaging/docker/). See [`docs/USAGE.md`](docs/USAGE.md) for the complete CLI, shortcut, browser-bridge, and MCP reference.

</details>

---

## Feature Inventory

<details>
<summary><strong>Expand full feature list</strong> — canvas, vector, bitmap, text, layers, formats, automation, and extensions</summary>

- **Canvas & Editing:** scale/rotate/skew/mirror handles, corner-hover rotation, Numeric Transform, Subselection nested-group editing, on-canvas gradient handles, guides/rulers/snapping, marquee/lasso/wand, Command Palette (`Ctrl+P`), undo/redo/rewind, and journal replay.
- **Vector Tools:** rectangles (with rounded corners), ellipses, lines, polygons, stars, spirals, smart shapes, Bézier paths, knife tool, simplify, and boolean operations (`union`, `intersect`, `punch`, `crop`).
- **Bitmap Tools:** brush, pencil, eraser, fill, retouch tools, pixel selections (add/subtract/intersect/replace), bitmap filters, and non-destructive Live Effects (drop shadow, glow, bevel, emboss, inner shadow).
- **Text:** font/size/style/alignment controls, text-on-path, text rectangles, and multi-run markup model.
- **Symbols, Layers & Animation:** graphic/button/movie-clip symbols, nine-slice guides, layer opacity/blend/lock/visibility, pages, animation states, and motion tweening.
- **Import / Export:** PNG, JPEG, GIF (static/animated), BMP, TIFF, WebP, WBMP, SVG (two-pass `<defs>` gradients, inheritance, masks, compound paths), PSD, `.fw.png` (native `mkTS`/`mkBT` + unknown-chunk preservation), `.fw.stl`, and `export-web` (HTML/CSS/sprites).
- **Automation & Extensions:** ExtendScript (`.jsf`) headless runner, CLI, MCP JSON-RPC server, browser `postMessage` bridge (`external_import.rs`), and opt-in bundled extensions (`core.intelligence`, `core.notebook`, `core.terminal`, `core.debug`) plus a schema-v1 manifest template under [`extensions/template-hello-firecraft/`](extensions/template-hello-firecraft/).

</details>

---

## Next Release Milestones

The proposed sequence is **v0.4.9 Extensions & Integrations**, **v0.4.10 Code Quality & Audit**, **v0.4.11 Windows/Linux Qualification**, and **v0.4.12 Performance Overhaul**. See the [detailed release plan](docs/planning/RELEASE-ROADMAP-v0.4.9-to-v0.4.12-2026-12-27.md) and [creative extension MVP library](docs/extensions/README.md).

## Next Release Milestones

- **v0.4.9:** Extensions & Integrations
- **v0.4.10:** Code Quality & Architecture Audit
- **v0.4.11:** Windows & Linux Platform Qualification
- **v0.4.12:** Performance Overhaul
- **v0.4.13:** Documentation Audit & Overhaul
- **v0.5.0:** Public Beta Launch — release announcement, downloads and user/contributor outreach

See the [detailed release plan](docs/planning/RELEASE-ROADMAP-v0.4.9-to-v0.4.12-2026-12-27.md), [documentation overhaul](docs/planning/V0.4.13-DOCUMENTATION-OVERHAUL-PLAN-2026-12-27.md) and [public beta launch checklist](docs/planning/V0.5.0-PUBLIC-BETA-LAUNCH-PLAN-2026-12-27.md).

## Navigation

| Area | Links |
|---|---|
| **Getting Started** | [Usage Guide](docs/USAGE.md) · [Getting Started Tutorial](docs/tutorials/getting-started.md) · [Keyboard Shortcuts](docs/SHORTCUTS.md) |
| **Product & Parity** | [Features](docs/FEATURES.md) · [CS6 Parity](docs/CS6-PARITY.md) · [Native `.fw.png` Interop](docs/features/native-fireworks-interop.md) · [Issue #289](https://github.com/aliasfoxkde/FireCraft/issues/289) |
| **Planning & Status** | [Tasks](docs/TASKS.md) · [Roadmap](docs/ROADMAP.md) · [Changelog](docs/CHANGELOG.md) · [Audit &amp; Atomic Tasks](docs/AUDIT-AND-ATOMIC-TASKS.md) |
| **Architecture & Design** | [Architecture](docs/architecture.md) · [Design System](docs/DESIGN.md) · [Marketing Site Design](site/DESIGN.md) · [Toolchains](docs/TOOLCHAINS.md) |
| **Ecosystem & Community** | [GitHub Wiki](https://github.com/aliasfoxkde/FireCraft/wiki) · [WebOS Embedding](docs/WEBOS.md) · [Brand &amp; Assets](docs/BRAND-AND-ASSETS.md) · [Contributing](.github/CONTRIBUTING.md) · [Repo Rules](AGENTS.md) |

---

## Author & Related Ecosystem

| [@aliasfoxkde](https://github.com/aliasfoxkde) | [StoryTold / ArtCraft](https://github.com/storytold) |
| :---: | :---: |
| [![aliasfoxkde GitHub profile](docs/img/aliasfoxkde-profile.png)](https://github.com/aliasfoxkde) | [![StoryTold GitHub organization](docs/img/storytold-org.png)](https://github.com/storytold) |
| Local-first AI infrastructure, deterministic developer tools (`Amortyx`, `OpenCodifier`, `GitForge`, `Aegis`), and open-source graphics apps. [View all projects →](https://github.com/aliasfoxkde?tab=repositories) | Clean-room creative tools and engines (`photocraft`, `figcraft`, `craft-anything`) whose architecture and discipline FireCraft builds upon. [Explore StoryTold →](https://github.com/storytold) |

---

## License & Clean-Room Notice

FireCraft is licensed under the [Apache License 2.0](LICENSE) (including third-party and trademark notices; see also [NOTICE](NOTICE) and [docs/ATTRIBUTION.md](docs/ATTRIBUTION.md)).

FireCraft is an independent, clean-room open-source project. It is **not** affiliated with, sponsored by, or endorsed by Adobe Inc. Adobe, Fireworks, Photoshop, Illustrator, and Macromedia are trademarks of Adobe Inc. and are referenced solely to describe compatible workflows and file formats.
