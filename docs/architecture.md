# FireCraft Architecture

At the audited revision, FireCraft has two co-existing editor implementations: a layered root Cargo workspace (`crates/*`, `web/`, `xtask/`) and an independently implemented standalone application under `app/`, which is explicitly excluded from the root workspace. This document primarily describes the root workspace architecture; it does not describe the full release topology or imply that standalone `app/` is only a UI shell. See [the exact-SHA two-tree audit](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md) and [the consolidation plan](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md).

---

## 1. Layered Workspace Crates (`crates/*`, `xtask`, `web`)

Enforced by `cargo run -p xtask -- layers`:

| Tier | Crates | Responsibility |
|---|---|---|
| **L0** | `fwpng`, `geom`, `color`, `raster`, `extensions` | Zero-cross-dep foundations: `.fw.png` chunk/node codec, 2D geometry, color math, tiled raster store, side-effect-free extension manifest and capability contract |
| **L1** | `doc` | Editable document model (pages, states, layers, objects, symbols, styles, masks) |
| **L2** | `vector`, `filters`, `text` | Feature engines: vector paths/booleans, live filters/effects, rich text |
| **L3** | `compose`, `engine` | Deterministic CPU compositor, shared command catalog (257 commands) & delta undo |
| **L4** | `io`, `scripting`, `webexport` | Import/export codecs (PNG/JPEG/GIF/WebP/SVG/PSD), `.jsf`/`.fwsteps` scripting, HTML/CSS export |
| **L5** | `app`, `app-cli`, `firecraft-web` | Native/WASM application shell, headless CLI, hosted web shell |
| **L6** | *(reserved)* | No workspace package currently occupies this tier |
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

See [research/fireworks-png-nodes.md](research/fireworks-png-nodes.md) for Fireworks format details and [WEBOS.md](WEBOS.md) for the browser embedding contract.


## 4. Proposed official integration contract

The target architecture is one typed application-operation interface shared by the UI, HTTP API/backend, SDK, CLI and MCP. These are adapters, not separate implementations of document or business behavior.

The reusable policy is [APP-INTEGRATION-CONTRACT.md](standards/APP-INTEGRATION-CONTRACT.md). In local-first mode, the application remains usable in-process and network listeners are disabled by default; MCP should prefer stdio. An optional local HTTP endpoint must be authenticated and loopback-only. A future remote deployment requires TLS, standard OAuth/OIDC resource-server authorization, least-privilege scopes and per-resource authorization. SDK, CLI and MCP operations must pass through the same operation and permission checks as the UI.


## 5. Diagram Studio extension (pilot)

The opt-in Diagram Studio pilot lives in the standalone `app/` tree:
- `app/src/panels/diagram_studio.rs` contains the prototype graph model, 16 starter layouts, basic node/connector interaction, limited validation, one layered layout and in-session subprocess navigation.
- `app/src/panels/code_workspace.rs` registers `core.diagram-studio` as bundled and disabled by default. `app/src/panels/tools.rs`, `app/src/menus.rs` and `app/src/layout.rs` gate its Tools entry and floating window on the enabled state.
- The initial insert path converts the graph into a normal editable `Shape::Group`. It does not persist graph semantics; starter models and subprocess state are transient.

This is a pilot integration, not the target architecture. FireCraft still has two editor/document implementations. [ADR-0139](decisions/0139-diagram-semantic-core-ownership-and-persistence.md) assigns the versioned platform-neutral semantic model and pure algorithms to root `crates/diagram`; canonical `crates/doc::Document` owns its namespaced payload, and `crates/engine::Session` owns all mutations and undo. The current standalone UI remains transitional until CT-40/41/52 provide its canonical adapter. Do not create an app-only permanent graph store or a second undo stack.

The current release-app/root-model ownership and field-fidelity inventory is in the [canonical document audit](audits/APP-CANONICAL-MUTATION-PATH-AUDIT-2026-12-28.md) and [fidelity map](audits/CANONICAL-DOCUMENT-FIDELITY-MAP-2026-12-28.md). Neither is round-trip certification; migration requires the per-variant tests and command-backed production path described there.

Prefer a versioned, namespaced semantic payload embedded in canonical document serialization. A companion sidecar is a fallback only after atomic save/recovery/copy/move/orphan behavior is specified. Extension enablement must become durable; executable community widgets remain blocked until a host dispatcher, capability broker and sandbox exist.

See the [Diagram Studio plan](planning/DIAGRAM-STUDIO-PLAN-2026-12-23.md), [research](research/DIAGRAM-STUDIO-TECHNICAL-RESEARCH-2026-12-23.md), [audit](audits/DIAGRAM-STUDIO-IMPLEMENTATION-AUDIT-2026-12-23.md) and [task ledger](tasks/DIAGRAM-STUDIO-TASKS-2026-12-23.md).
