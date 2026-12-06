<div align="center">
  <img src="docs/img/logo.png" alt="FireCraft flame mark" width="112" height="112" />
  <h1>FireCraft</h1>
  <p><strong>FireCraft — Open Source Raster and Vector Graphics Editor.</strong></p>
  <p>A modern, open-source editor inspired by the workflows of Adobe Fireworks CS6.</p>
  <p>
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest">Downloads</a> ·
    <a href="https://firecraft-web.pages.dev">Try the web build</a> ·
    <a href="docs/USAGE.md">Documentation</a> ·
    <a href="docs/PUBLIC-ROADMAP.md">Public roadmap</a> ·
    <a href="docs/PRODUCT-UX-ROADMAP.md">Product and UX plan</a> ·
    <a href="docs/FEATURES.md">Feature list</a>
  </p>
  <p>
    <a href="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml/badge.svg" /></a>
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/aliasfoxkde/FireCraft?label=release&color=blue" /></a>
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/aliasfoxkde/FireCraft" /></a>
    <img alt="Localization" src="https://img.shields.io/badge/localization-English-lightgrey" />
    <a href="https://github.com/AIshihzong/awesome-reverse-engineer-anything"><img alt="Featured in Awesome REA" src="https://img.shields.io/badge/Featured%20in-Awesome%20REA-f0b429" /></a>
    <a href="https://discord.gg/firecraft"><img alt="Discord" src="https://img.shields.io/badge/Discord-invite-7289DA" /></a>
  </p>
</div>

---

## About

FireCraft is an independent, clean-room reimplementation of the hybrid vector-and-bitmap graphics editor workflow associated with Adobe Fireworks. It is written in **Rust** and built around a shared document engine and command registry used by the desktop application, WebAssembly build, command-line interface, scripting host, and Model Context Protocol (MCP) server.

The goal is not to reproduce Adobe's code or redistribute its assets. The goal is to preserve the productive Fireworks-style workflow—precise vector and bitmap editing, layered documents, web-oriented export, and an integrated creative workspace—while improving portability, performance, automation, and long-term maintainability.

> **Trademark and independence notice:** Adobe, Fireworks, Photoshop, Illustrator, and Macromedia are trademarks or registered trademarks of Adobe Inc. FireCraft is an independent open-source project and is not affiliated with, sponsored by, or endorsed by Adobe. Those names are used only to describe compatible workflows and file formats.

## Project status

<strong>Latest published release: <a href="https://github.com/aliasfoxkde/FireCraft/releases/tag/v0.3.14">v0.3.14</a> · 5 December 2026</strong>

The workspace version is 0.3.16. Development continues beyond that release: the active roadmap includes editor reachability, daily-driver canvas workflows, and a dedicated CS6-inspired shell-fidelity campaign. FireCraft is functional software under active development—not yet a feature-complete replacement for every Fireworks CS6 workflow.

The current documented engine surface includes **257 registered commands** and a CS6 DOM parity matrix of **268 carried, 3 partial (evidence-gated), and 0 missing**. These figures describe the engine/DOM surface, not complete GUI parity: some commands are available through the command palette or automation surfaces before they have a corresponding menu or polished inspector workflow.

### What is implemented

- **Native document format:** Fireworks PNG (`.fw.png`) read/write, including preservation of unrecognized document nodes and chunks.
- **Import and export:** PNG, JPEG, GIF, BMP, TIFF, WebP, WBMP, SVG, and PSD workflows, with animated GIF import/export and web-oriented export workflows.
- **Vector editing:** paths, contours, Bézier handles, primitive shapes, boolean operations, gradients, fills, strokes, alignment, and arrangement.
- **Bitmap editing:** paint and retouch tools, pixel-selection modes, bitmap objects, and raster composition.
- **Canvas interaction:** transform handles, numeric transforms, path-node editing, gradient handles, guides, grid, snapping, zoom, and selection controls.
- **Text and symbols:** text objects and rich text attributes, symbol definitions and instances, nested symbol workflows, and nine-slice guides. In-canvas text editing landed 2026-11-06.
- **Effects:** live effects and a filter surface backed by the compositor.
- **Automation:** a shared command registry, journal/replay, ExtendScript-compatible `.jsf` execution, headless CLI, browser `postMessage` bridge, and MCP server.
- **Web application:** a WebAssembly build using the same editor shell and engine as the native application.

### Current UI and parity work

The editor is being brought closer to the Fireworks CS6 workspace rather than treated as a generic graphics canvas. The active shell-fidelity work covers:

- A CS6-style menu and panel workflow, including movable, resizable, collapsible panels and persisted layout.
- Selection-aware canvas context menus.
- A CS6-oriented tool strip and panel inventory.
- A selection-aware Properties inspector with engine-backed editing.
- Remaining panel work, including Optimize, Common Library, CSS Properties, Find and Replace, and Slices.
- UI snapshot and interaction gates to prevent visual and behavioral regressions.

Some of these items are partially implemented or still planned. The authoritative, task-level status is the live ledger in [`docs/TASKS.md`](docs/TASKS.md); [`docs/NEXT.md`](docs/NEXT.md) carries the Phase 22 shell-fidelity campaign's acceptance criteria for additional detail.

## Start here

- **Try the app:** [usage guide](docs/USAGE.md)
- **See what works and what is incomplete:** [feature list](docs/FEATURES.md) · [CS6 parity matrix](docs/CS6-PARITY.md)
- **See what is planned:** [public roadmap](docs/PUBLIC-ROADMAP.md) · [detailed post-MVP plan](docs/POST-MVP-ROADMAP.md)
- **See the phased UX plan:** [product and UX roadmap](docs/PRODUCT-UX-ROADMAP.md)
- **Understand WASM and extension packaging:** [measured modular delivery plan](docs/tasks/T31-modular-packaging-and-wasm-size.md)
- **Learn the editor:** [wiki tutorials](docs/wiki/Tutorials.md) · [keyboard shortcuts](docs/SHORTCUTS.md)
- **Report a bug or request a feature:** [GitHub issue templates](https://github.com/aliasfoxkde/FireCraft/issues/new/choose)
- **Browse all project docs:** [documentation index](docs/README.md)
- **Current work and next tasks:** [task board](docs/TASKS.md)
- **Contributing or handing off work:** [agent handoff](docs/HANDOFF.md) · [repository rules](AGENTS.md)

## Screenshots

Quick links: [Open the live app](https://aliasfoxkde.github.io/FireCraft/app/) · [Browse the documentation site](https://aliasfoxkde.github.io/FireCraft/documentation/) · [ArtCraft WebOS](https://artcraft-webos.pages.dev/) · [GitHub release](https://github.com/aliasfoxkde/FireCraft/releases/latest)

**FireCraft in the app** — a live workspace at 63% zoom with the flame artwork selected, the Optimize panel showing a PNG-24 estimate, the Layers panel open with one vector layer, and the Editor Status bar and toolbar at the foot. Taken from the actual application build:

<p align="center">
  <img src="docs/img/screenshot-preview.png" alt="FireCraft editor with the flame mark selected on the canvas, Optimize, Layers, Styles, and Info panels docked" width="960" />
</p>

Side by side: FireCraft and the companion ArtCraft WebOS.

| FireCraft | ArtCraft WebOS |
| :---: | :---: |
| ![FireCraft workspace with the flame emblem open and the Optimize and Layers panels docked](docs/testing/evidence/hero-workspace.png) | ![ArtCraft WebOS desktop](docs/img/screenshots/artcraft-webos-desktop.png) |

*FireCraft: flame emblem, docked Optimize and Layers panels. WebOS: the desktop shell with its app grid and window chrome. Screenshots prove appearance, not interaction — see the [workflow evidence process](docs/planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md).*

**FireCraft app capture** — a 1280×800 frame of the shell with a vector object selected, taken from the optimized web bundle. It is evidence for that build and state, not a general parity claim — see the [screenshot audit](docs/tasks/T22-screenshot-ui.md) for the captures, measurements, and their limits.

<p align="center">
  <img src="docs/img/app-main.png" alt="FireCraft application workspace" width="960" />
</p>

**Dark theme mock-up** — the FireCraft flame mark under edit with live path nodes on a transparent canvas:

<p align="center">
  <img src="docs/img/app-preview-dark.svg" alt="FireCraft in dark mode: the Tools panel down the left edge, the flame mark selected on a transparent 800×600 canvas with live path nodes on its outline, and the Optimize panel showing a PNG-24 preview at 100% quality." width="960" />
</p>

The dark-mode image is original vector artwork — a mock-up of the shell, not a screen capture — so the mark on the canvas is the project's own. The capture above it is the real one, and it is evidence for the build it came from, not a general parity claim.

## Get started

<table>
  <tr>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>▶ Try the live app</strong></a><br>
      <sub>Editor in your browser — the same WASM build as the native shell</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>⬇ Download</strong></a><br>
      <sub>Latest release — Linux, macOS, Windows, Web bundle, DEB, AppImage, Flatpak</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/documentation/"><strong>📖 Documentation</strong></a><br>
      <sub>Searchable guide — tutorials, feature references, roadmap</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://github.com/aliasfoxkde/FireCraft"><strong>⌨ View source</strong></a><br>
      <sub>Rust + egui/eframe, 17 workspace crates + standalone app</sub>
    </td>
  </tr>
</table>

### Download a release

Use the [latest GitHub release](https://github.com/aliasfoxkde/FireCraft/releases/latest) for published binaries and the WebAssembly bundle. The v0.3.14 release includes Linux x86_64 desktop and CLI archives, a Debian package, macOS and Windows packages, an AppImage, an AppImage-adjacent Flatpak, and the WebAssembly/web bundle, with release manifests and checksums. Other platform packaging scripts are available in the repository, but a build recipe is not the same as a tested, published binary.

### Build from source

Requirements: a Rust toolchain compatible with the workspace's `rust-version`, plus the platform dependencies described in [`docs/TOOLCHAINS.md`](docs/TOOLCHAINS.md).

```sh
git clone https://github.com/aliasfoxkde/FireCraft.git
cd FireCraft

# Run the repository's full CI gate
cargo run -p xtask -- ci

# Build the native editor and CLI
cargo build --release -p app
cargo build --release -p app-cli

# Build the browser distribution
cargo run -p xtask -- dist --web
```

### Quick commands

```sh
cargo run -p xtask -- ci
cargo run -p app-cli -- info document.fw.png
cargo run -p app-cli -- convert input.fw.png output.fw.png
```

### CLI examples

```sh
# Inspect a document
cargo run -p app-cli -- info artwork.fw.png

# Canonically re-emit a Fireworks PNG document
cargo run -p app-cli -- convert input.fw.png output.fw.png

# Export a document
cargo run -p app-cli -- export artwork.fw.png output.webp

# Import a raster image into a new Fireworks PNG document
cargo run -p app-cli -- import photograph.jpg new-document.fw.png

# Start the MCP server for an existing document
cargo run -p app-cli -- mcp artwork.fw.png
```

See [`docs/USAGE.md`](docs/USAGE.md) for the complete CLI, GUI shortcut, browser-embedding, and MCP reference.

## Architecture

FireCraft is organized around one document model and one command authority:

- **Engine and document model:** document state, editing commands, history, and serialization.
- **Composition and rendering:** deterministic CPU reference rendering and GPU-accelerated interactive canvas rendering.
- **I/O:** Fireworks PNG plus raster, vector, and layered interchange formats.
- **Application shell:** native and WebAssembly editor UI.
- **Automation surfaces:** CLI, scripting, journal/replay, browser bridge, and MCP.

The GUI and automation interfaces are intended to drive the same engine commands; this avoids maintaining separate editing semantics for each frontend.

## Documentation

| Document | Purpose |
|---|---|
| [Features](docs/FEATURES.md) | Implemented feature surface and evidence/gates |
| [Public roadmap](docs/PUBLIC-ROADMAP.md) | User-facing summary of shipped capabilities and planned work |
| [Post-MVP roadmap](docs/POST-MVP-ROADMAP.md) | Detailed product direction, proposed features, dependencies and acceptance criteria |
| [WASM delivery and extension packages](docs/tasks/T31-modular-packaging-and-wasm-size.md) | Raw/compressed size budgets, lazy feature loading, and a capability-limited extension design |
| [Tutorials](docs/wiki/Tutorials.md) | Practical, keyboard-oriented walkthroughs |
| [Usage](docs/USAGE.md) | Build instructions, CLI, shortcuts, browser bridge, MCP |
| [Next / Roadmap](docs/NEXT.md) | Active phases, acceptance criteria, and open tasks |
| [Gaps](docs/GAPS.md) | Historical audit of what was missing (2026-10-21); current work is on the [task board](docs/TASKS.md) |
| [Doc index](docs/README.md) | The full documentation map |
| [Releasing](docs/RELEASING.md) | Artifact build and deployment procedures |
| [Marketing site roadmap](docs/MARKETING-SITE-ROADMAP.md) | Public website scope, Cloudflare Pages deployment, and launch gates |
| [FireCraft 1.0 consolidation and release handoff](docs/planning/FIRECRAFT-1.0-CONSOLIDATION-AND-RELEASE-HANDOFF.md) | MVP integration, feedback, marketing launch, staging, and release execution |
| [End-to-end 1.0 execution and release closeout](docs/planning/FIRECRAFT-1.0-END-TO-END-EXECUTION-AND-RELEASE-CLOSEOUT.md) | Phase gates from repository audit through platform validation and release closeout |
| [Product expansion roadmap](docs/planning/FIRECRAFT-PRODUCT-ROADMAP-AND-EXPANSION.md) | Future feature horizons and cross-cutting product quality strategy |
| [Creative-app benchmark](docs/research/creative-app-benchmark.md) | Cross-product synthesis from Krita, Photopea, Pixlr, and Graphite |
| [Graphite product benchmark](docs/research/graphite-product-benchmark.md) | Graphite's current alpha, procedural layer/node approach, transferable ideas, and FireCraft fit |
| [Progress](docs/PROGRESS.md) | Session-level status and historical progress |
| [Planning](docs/PLANNING.md) | Product plan, file-format notes, and architecture |
| [Handoff](docs/HANDOFF.md) | Engineering handoff and agent runbook |
| [Task board](docs/TASKS.md) | Active tasks, priority, and status |
| [Toolchains](docs/TOOLCHAINS.md) | Platform toolchains and packaging recipes |
| [WebOS](docs/WEBOS.md) | Browser embedding contract |
| [Attribution](docs/ATTRIBUTION.md) | Third-party asset and license ledger |
| [Repository rules](AGENTS.md) | Clean-room policy, repository rules, and workflow |

## Brand and assets

FireCraft uses the approved flame artwork as its single visual identity. The same supplied image—with its red-to-orange flame gradient, blue Bézier nodes and handles, gradient-direction indicator, and transparent background—is reused throughout the project. The README, website, favicon, and desktop application icon use identical artwork; there are no separately redrawn logo variants.

The canonical vector artwork is stored at [`assets/branding/firecraft-brand-study.svg`](assets/branding/firecraft-brand-study.svg) (designed in Adobe Illustrator). The README, website, favicon, and desktop application icons are transparent exports rendered from that same SVG — one source, no separately redrawn variants.

<p align="center">
  <img src="docs/img/logo.png" alt="The approved FireCraft flame artwork shown in vector-editing mode, with Bézier nodes, curve handles, and gradient direction controls" width="256" />
</p>

Third-party assets must retain their license notices and be recorded in [`docs/ATTRIBUTION.md`](docs/ATTRIBUTION.md). FireCraft's source is licensed under Apache-2.0.

## License

Licensed under the [Apache License 2.0](LICENSE).


## 1.0 launch and release planning

The phase-by-phase 1.0 integration, full cross-platform release, documentation/wiki, GitHub issue closeout and publication plan is in the [End-to-End 1.0 Execution Plan](docs/planning/FIRECRAFT-1.0-END-TO-END-EXECUTION-AND-RELEASE-CLOSEOUT.md). The [1.0 Consolidation Handoff](docs/planning/FIRECRAFT-1.0-CONSOLIDATION-AND-RELEASE-HANDOFF.md) and [Product Expansion Roadmap](docs/planning/FIRECRAFT-PRODUCT-ROADMAP-AND-EXPANSION.md) provide the companion product scope.

The README and download claims must be refreshed from verified release artifacts. Planned Windows/macOS/Linux package formats are not available until the corresponding target build and runtime receipts exist.
