<div align="center">
  <img src="docs/img/logo.png" alt="FireCraft flame mark" width="96" height="96" />
  <h1>FireCraft</h1>
  <p><strong>Open Source Raster, Vector &amp; Web Graphics Editor</strong></p>
  <p>An independent, clean-room Rust editor inspired by Adobe Fireworks CS6 — running natively on Windows, Linux, macOS, and in the browser via WebAssembly &amp; PWA.</p>
  <p>
    <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>▶ Launch Web App</strong></a> ·
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>⬇ Downloads</strong></a> ·
    <a href="docs/USAGE.md"><strong>📖 Usage</strong></a> ·
    <a href="docs/FEATURES.md"><strong>✨ Features</strong></a> ·
    <a href="docs/PROJECT-STATUS.md"><strong>📊 Project Status</strong></a> ·
    <a href="docs/UI-AND-PARITY-WORK.md"><strong>🎨 UI &amp; Parity</strong></a>
  </p>
  <p>
    <a href="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml"><img alt="CI" src="https://github.com/aliasfoxkde/FireCraft/actions/workflows/ci.yml/badge.svg" /></a>
    <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><img alt="Release" src="https://img.shields.io/github/v/release/aliasfoxkde/FireCraft?label=release&color=blue" /></a>
    <a href="LICENSE"><img alt="License" src="https://img.shields.io/github/license/aliasfoxkde/FireCraft" /></a>
    <a href="https://discord.gg/firecraft"><img alt="Discord" src="https://img.shields.io/badge/Discord-invite-7289DA" /></a>
  </p>
</div>

---

## Navigation

| Section | Document | Summary |
|---|---|---|
| **Getting Started** | [Usage Guide](docs/USAGE.md) · [Tutorials](docs/tutorials/getting-started.md) | Launch, keyboard shortcuts, CLI, browser bridge, MCP |
| **Wiki** | [FireCraft Wiki](https://github.com/aliasfoxkde/FireCraft/wiki) | Community guides, workflows, format notes, and troubleshooting |
| **Features** | [Features](docs/FEATURES.md) | Vector, raster, live effects, formats, scripting, web export |
| **Project Status** | [Project Status](docs/PROJECT-STATUS.md) · [Changelog](docs/CHANGELOG.md) | Release status, live URLs, capabilities, and history |
| **UI &amp; Parity** | [Current UI &amp; Parity Work](docs/UI-AND-PARITY-WORK.md) · [CS6 Parity](docs/CS6-PARITY.md) | Active v1 fit-and-finish audit, panels, tools, and 9/10 rubric |
| **Architecture** | [Architecture](docs/architecture.md) · [Toolchains](docs/TOOLCHAINS.md) | 17-crate L0–L7 engine, `app/` shell, WASM &amp; native packaging |
| **Brand &amp; Assets** | [Brand, Assets &amp; Marketing Kit](docs/BRAND-AND-ASSETS.md) | Flame mark, `Fc` tile, color tokens, and media guidelines |
| **Tasks &amp; Contributing** | [Task Board](docs/TASKS.md) · [Public Roadmap](docs/PUBLIC-ROADMAP.md) · [Contributing](CONTRIBUTING.md) | Authoritative live task ledger, roadmap, and dev setup |

---

## Getting Started & Usage

<table>
  <tr>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/app/"><strong>▶ FireCraft Web App</strong></a><br>
      <sub>Run in browser (WASM + PWA installable)</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://github.com/aliasfoxkde/FireCraft/releases/latest"><strong>⬇ Download Release</strong></a><br>
      <sub>Linux, macOS, Windows &amp; Web bundle</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://aliasfoxkde.github.io/FireCraft/documentation/"><strong>📖 Docs &amp; Tutorials</strong></a><br>
      <sub>Walkthroughs, shortcuts &amp; API reference</sub>
    </td>
    <td align="center" valign="top" width="25%">
      <a href="https://github.com/aliasfoxkde/FireCraft/issues/new/choose"><strong>🐛 Feedback &amp; Issues</strong></a><br>
      <sub>Report bugs or request features</sub>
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

| [FireCraft Web App](https://aliasfoxkde.github.io/FireCraft/app/) | [ArtCraft WebOS](https://artcraft-webos.pages.dev/) |
| :---: | :---: |
| [![FireCraft workspace](docs/testing/evidence/hero-workspace.png)](https://aliasfoxkde.github.io/FireCraft/app/) | [![ArtCraft WebOS desktop](docs/img/screenshots/artcraft-webos-desktop.png)](https://artcraft-webos.pages.dev/) |

*Left: **FireCraft Web App** running the CS6-inspired studio workspace (tool palette, canvas, docked Optimize &amp; Layers panels). Right: **ArtCraft WebOS** hosting FireCraft inside the browser desktop shell.*

---

<details>
<summary>Full Documentation Index</summary>

| Document | Purpose |
|---|---|
| [Documentation Map](docs/README.md) | Complete repository documentation index |
| [Tutorials](docs/wiki/Tutorials.md) | Keyboard-oriented walkthroughs |
| [Keyboard Shortcuts](docs/SHORTCUTS.md) | Generated shortcut reference |
| [Next / Roadmap](docs/NEXT.md) · [Post-MVP Roadmap](docs/POST-MVP-ROADMAP.md) | Phase criteria and future roadmap |
| [Product &amp; UX Roadmap](docs/PRODUCT-UX-ROADMAP.md) | Phased UX and command-discovery plan |
| [Releasing](docs/RELEASING.md) · [Toolchains](docs/TOOLCHAINS.md) | Packaging recipes and release procedures |
| [WebOS Embedding](docs/WEBOS.md) | Browser `postMessage` bridge contract |
| [Engineering Handoff](docs/HANDOFF.md) · [Repository Rules](AGENTS.md) | Clean-room policy and contributor workflow |
| [Attribution](docs/ATTRIBUTION.md) | Third-party assets and license ledger |

</details>

<details>
<summary>Clean-Room Notice &amp; License</summary>

FireCraft is an independent, clean-room open-source project licensed under the [Apache License 2.0](LICENSE). It is **not** affiliated with, sponsored by, or endorsed by Adobe Inc. "Adobe", "Fireworks", "Photoshop", "Illustrator", and "Macromedia" are trademarks of Adobe Inc. and are referenced solely to describe compatible workflows and file formats.

</details>
