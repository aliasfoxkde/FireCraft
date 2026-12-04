# FireCraft

[![Featured in Awesome REA](https://img.shields.io/badge/Featured%20in-Awesome%20REA-f0b429)](https://github.com/AIshihzong/awesome-reverse-engineer-anything)

**FireCraft — Open Source Raster and Vector Graphics Editor.** A clean-room, modern reimagining of Adobe Fireworks CS6, built in Rust with egui/eframe. It combines raster and vector editing, web graphics, animation states, live effects, MCP automation, and a portable desktop workflow.

> FireCraft is not affiliated with Adobe. It contains no Adobe code.

## Screenshots

Side by side: FireCraft and the companion ArtCraft WebOS.

| FireCraft | ArtCraft WebOS |
| :---: | :---: |
| ![FireCraft workspace with the flame emblem open and the Optimize and Layers panels docked](docs/testing/evidence/hero-workspace.png) | ![ArtCraft WebOS desktop](screenshots/artcraft-webos-desktop.png) |

*FireCraft: flame emblem, docked Optimize and Layers panels. WebOS: the desktop shell with its app grid and window chrome. Screenshots prove appearance, not interaction — see the [workflow evidence process](docs/planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md).*

## Download and try FireCraft

- **[Download the latest release](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/latest)** — Windows, macOS, Linux, and WebAssembly. Linux packages include AppImage, DEB, and Flatpak.
- **[Open the Web app on GitHub Pages](https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/)** — the live WASM build; check the served `BUILD-INFO.txt` for its exact source revision.
- **[Browse the hosted documentation site](https://aliasfoxkde.github.io/FireCraft-CraftAnything-Experiment/documentation/)** — searchable guide index, tutorials, feature references, roadmap, and engineering notes.
- Explore the companion [ArtCraft WebOS](https://artcraft-webos.pages.dev/) — its [source](https://github.com/aliasfoxkde/ArtCraft-WebOS) and [README](https://github.com/aliasfoxkde/ArtCraft-WebOS#readme).
- Browse the [documentation](docs/README.md).

## Features

Detailed inventory and per-feature behavior: [Feature Surface](docs/features/README.md).

- **CS6-style workspace**: 10 menus, tool palette, dual dock, collapsible/floating/snapping panel groups, multi-document tabs, Original/Preview/2-Up/4-Up, full-screen canvas.
- **36 tools**, including oval marquee, freeform vector paths, Replace Color, and Red Eye Removal.
- **God-view infinite canvas** that extends the page background, reveals off-page objects, and ghosts hidden layers while keeping flat exports page-bounded.
- **Find & Replace** for text/names **and colors** (fills, strokes, gradient stops, live-effect colors), with live match counts and Find Next.
- **Layered `.fw.png`** round-trip: normal PNG plus embedded project data for pages, layers, symbols, styles, and out-of-page objects.
- **Real Intelligence panel** using any OpenAI-compatible endpoint; it reports setup/errors instead of inventing output.
- **MCP JSON-RPC 2.0 server** and headless CLI (`info`, `export`, `convert`, `batch`, `apply`, `list-commands`).
- **In-app file browser** with editable address bar, compact type filters, and smooth dragging.
- **Themes** (Dark/Light/System/Custom with a live-tuning dialog), export-only raster scale (25–400%, Lanczos3), an expanded export dialog, and px/mm/in/pt/% canvas sizing.
- **Windows integration**: AppUserModelID and best-effort Jump List for recent documents and tasks.

Current status, limitations, and verification limits are in the [latest audit](docs/audits/AUDIT-2026-11-30.md) and the [feature inventory](docs/features/README.md). Bridge process integration is unavailable; the menu entry is disabled.

## Documentation

All docs live in [`docs/`](docs/README.md). The documentation map lists every page with a short description; the [roadmap](docs/planning/PRODUCT_ROADMAP.md) tracks planned work and exit criteria.

- **Learn:** [Tutorials](docs/tutorials/README.md) and [Keybindings](docs/tutorials/keybindings.md)
- **Features:** [Feature inventory](docs/features/README.md), [Infinite canvas](docs/features/infinite-canvas.md), [Find & Replace](docs/features/find-replace.md), [File browser](docs/features/file-browser.md), [Vector paths](docs/features/vector-paths.md), [Gradients](docs/features/gradients.md)
- **Reference:** [GLOSSARY](docs/GLOSSARY.md), [Keybindings](docs/tutorials/keybindings.md), [MCP and CLI](docs/features/README.md#automation)
- **Develop:** [Architecture](docs/architecture.md), [Build & release](docs/build-release.md), [Architecture decisions](docs/adr/README.md), [Contributing guide](.github/CONTRIBUTING.md)
- **Evidence:** [Latest audit](docs/audits/AUDIT-2026-11-30.md), [Active tasks](docs/TASKS.md), [Progress log](docs/PROGRESS.md), [Reports](docs/REPORTS.md)
- **Conventions:** [Repository conventions](docs/CONVENTIONS.md)
- **Planning:** [Roadmap](docs/planning/PRODUCT_ROADMAP.md), [GLOSSARY](docs/GLOSSARY.md), [Documentation plan](docs/planning/DOCUMENTATION-AND-WORKFLOW-EVIDENCE.md)

## Quick start

```sh
cd app
cargo test
cargo clippy --all-targets -- -D warnings
cargo run --release -- --demo
```

Windows release build:

```sh
rustup target add x86_64-pc-windows-gnu
cargo build --release --target x86_64-pc-windows-gnu
```

The release profile uses LTO, one codegen unit, aborting panics, and stripped symbols. See [Build & Release](docs/build-release.md) for the distribution layout and why FireCraft ships one portable executable rather than a directory of DLLs.

## CLI examples

```sh
firecraft info --demo
firecraft export --demo showcase.svg
firecraft batch ./assets --format webp --out ./dist
firecraft list-commands
firecraft mcp --demo
```

## License

FireCraft is released under the [MIT License](LICENSE). It is a clean-room project and is not
affiliated with Adobe; see the trademark note at the end of the license.
