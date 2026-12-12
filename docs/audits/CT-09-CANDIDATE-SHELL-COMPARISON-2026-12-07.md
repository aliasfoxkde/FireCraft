# CT-09 — Candidate Shell Comparison (`crates/app` + `web/` vs `app/`)

- **Baseline branch HEAD:** `a0ccb65` (`plan/two-tree-editor-consolidation-2026-12`)
- **Purpose:** Same-scenario architectural, UX, accessibility, performance/build, and risk comparison between the two candidate FireCraft shells before Owner Shell Selection (`CT-10`).

---

## 1. Same-Scenario Comparison Matrix

| Dimension | Option A: Standalone Shell (`app/`, `eframe 0.37`) | Option B: Root Workspace Shell (`crates/app` + `web/`, `eframe 0.36`) |
|---|---|---|
| **Live Production Deployment** | **Yes** — shipped to GitHub Pages (`/app/`) and Cloudflare Pages (`firecraft-web.pages.dev`) for `v0.3.18` (`pages.yml` + `release.yml`). | **Web bundle (`web/`) is NOT deployed** by `pages.yml` or `release.yml`; root `crates/app` + `app-cli` currently supply Linux/macOS/Windows native binaries in `release.yml`. |
| **Desktop File & Clipboard UX** | Real in-app File Browser dialog (`dialogs/file_browser.rs`), OS clipboard (`arboard 3.7` + Windows shell `windows 0.101`), drag/drop, MRU multi-tab (`open_docs`), workspace persistence (`workspace.json` / `localStorage`, `MAX_DOC_BYTES = 4.5 MB`). | `EnvDialogs` (`crates/app/src/shell/dialogs.rs`) reads `FIRECRAFT_DOC` env var (default `untitled.fw.png`) instead of an interactive file picker. |
| **Workspace Chrome & Multi-Document** | 10 CS6 menus, collapsible Left Tools rail, Fill/Stroke popovers, docked/floating/stacked panels (`panels/`), Original/Preview/2-Up/4-Up, Find & Replace, Preferences (`Ctrl+U`), Image Size, Image Preview (`Ctrl+Shift+X`), Keyboard Shortcuts, AI Chat, Splash, About. | `crates/app/src/shell/chrome.rs` already ports the CS6 Studio visual chrome (10 menus, toolbar, tools palette, document tab strip, rulers, footer, inspector dock, status bar) onto `Editor` + `Session::apply`, though many `crates/app/src/menus.rs` entries remain `Action::Inert`. |
| **Mutation, Undo & Session Boundary** | **Weakest seam:** `FireCraft.doc` + `open_docs[active_doc]` dual copy; global `undo`/`redo: Vec<Snapshot>` across tabs; some panels/dialogs mutate `doc` directly without `Session` or `Delta`. | **Strongest seam:** Every mutation routes through `Editor::apply` -> `engine::Session::apply` with typed commands, inverse `Delta`s, per-document `History`, and deterministic `Journal` replay. |
| **Document Format & Effects** | Custom `doc.rs` (coupled to `egui::{Color32, Vec2}`), JSON-in-PNG `iTXt`, `image 0.25.10`, native SVG/HTML5 (`Behaviors`), raster live effects (`DropShadow`, `InnerShadow`, `Glow`, `GaussianBlur`, `ColorAdjust`, `Bevel`); `Avif`/`Heic`/`Psd`/`Ai` stubbed. | Lossless native Fireworks `.fw.png` node tree (`fwpng` + `doc::fwmap`, preserving unknown nodes byte-for-byte), `io` (PNG/JPEG/GIF/WebP/TIFF/BMP/WBMP/SVG/PSD read+write), `webexport` (9 workflows), `compose` CPU reference renderer. |
| **Scripting, CLI & MCP** | Embedded `firecraft info/export/batch/list-commands/mcp` (`2025-06-18`, 6 tools + `document://current`). No `.jsf` JS engine. `mcp.rs` uses string-slicing JSON helpers. | Dedicated `firecraft-cli` (`info`, `convert`, `apply`, `export`, `import`, `batch`, `export-web`, `run-script` JSF via `boa_engine`, `serve`, `mcp`), driving the exact same `Session` as GUI. |
| **WebOS `postMessage` Bridge** | Origin-pinned bidirectional `host_client.rs` (`webos-host` <-> `firecraft`, `64 MiB` byte cap, `requestId` correlation, `event.source() == parent` check). | `web/src/main.rs` posts replies with `"*"` wildcard `targetOrigin` (security gap vs `host_client.rs`). |
| **Accessibility** | `egui 0.37` defaults + `every_alt_mnemonic_opens_its_menu_and_escape_closes_it` harness test. | `eframe` `accesskit` feature explicitly enabled (`accesskit 0.24.1` + `accesskit_windows`/`accesskit_winit`). |
| **Automated Test & Lint Baseline** | `327 passed, 0 failed, 1 ignored`; Clippy (`-D warnings`) clean, `unsafe_code = "deny"`, excludes root `xtask ci` & `unwrap_used` deny. | `1,841 passed, 1 failed (Windows /var/tmp in app-cli::batch), 1 ignored`; Clippy clean, `unsafe_code = "forbid"`, `unwrap_used`/`expect_used`/`panic` = `"deny"`, enforced by `xtask ci` & `layers`. |
| **Build Complexity** | Single crate (`app/Cargo.toml`), fast standalone build (~33s test build), separate `app/Cargo.lock`, toolchain `1.100.0` in `pages.yml`. | 17-crate layered workspace (`L0`–`L7`), ~3m full test build, `rust-toolchain.toml` `1.99.1`, `xtask` governance (`layers`, `aegis`, `stamps`, `provenance`, `sbom`, `corpus`). |

---

## 2. Engineering Tradeoff Summary for `CT-10`

- **If Option A (`app/` shell) is kept as the UI face:** Users keep the exact shipped CS6 UI, interactive file browser, WebOS origin-pinned bridge, and `v0.3.18` web UX immediately, while we incrementally replace `app/` internals (`FireCraft.doc` + `formats.rs` + `mcp.rs`) with `crates/{doc,engine,io,fwpng,compose}` behind `DocumentSession` and `CommandRegistry`.
- **If Option B (`crates/app` shell) is kept as the UI face:** We keep the strict `L0`–`L7` layering and `Session::apply` discipline directly, but must port `app/`'s interactive dialogs (File Browser, Preferences, Image Preview, Keyboard Shortcuts, AI, Find & Replace), live effects UI, `host_client.rs` origin pinning, and switch `pages.yml` + `release.yml` web targets from `app/` to `web/`.

**Next gate:** Owner approval of `CT-10` (Single Product Shell ADR), `CT-14` (Apache-2.0 vs MIT & `app/MECHANICS.md` provenance), and `CT-15` (Cross-repository canonicality confirmation).
