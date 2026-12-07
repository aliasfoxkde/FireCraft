# v0.3.11 live release browser receipt — 2026-11-28

## Release identity and deployment

- GitHub Release: [FireCraft - Open Source Raster and Vector Graphics Editor v0.3.11](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.11)
- Annotated tag `v0.3.11` points to source `324a6fdbae1327bcbdc5e1fb366ede4ac7dbae31` (PR #71 merge).
- Release workflow [46164453614](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/actions/runs/46164453614) completed successfully: release quality, Windows x86_64, universal macOS, Linux packages, WASM, GitHub Release publication, GitHub Pages deployment, and Cloudflare review deployment all passed.
- The release contains Windows ZIP, universal macOS ZIP/DMG, Linux tar/AppImage/DEB/Flatpak, WASM ZIP, package/release manifests, checksums, and source SHA. Every distributable asset in `SHA256SUMS.txt` was downloaded and passed `sha256sum --check`.
- Windows review bundle: [download the v0.3.11 Windows x86_64 ZIP](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/download/v0.3.11/firecraft-v0.3.11-windows-x86_64.zip), SHA-256 `87a116031866d04cc4235784f45a2b48bcd21c7ff22e0292c8fcd730a26860f8`. A local copy is at `output/review-v0.3.11/firecraft-v0.3.11-windows-x86_64.zip`. The ZIP reports `0.3.11`; `BUILD-INFO.txt` embeds source `324a6fdbae1327bcbdc5e1fb366ede4ac7dbae31`. CI built and smoke-tested it; native Windows 11 GUI acceptance remains pending.
- Cloudflare review app: <https://wasm-review-v0-3-11.firecraft-web.pages.dev/>. Its `BUILD-INFO.txt` reports version `0.3.11` and the same source SHA. The deployed WASM returns HTTP 200 as `application/wasm`, is 12,603,169 bytes, and matches the WASM release ZIP byte for byte; SHA-256 `7ee49914abdf7b1aaae7c677c6cfae2adab2891980a8fde13992fbcb4b903486`.
- GitHub Pages root and `/documentation/` returned HTTP 200. The release's documentation catalog contains 82 articles. The production marketing site was not changed by this release.

## Headed browser check of the dock-label fix

- Fedora, headed Chromium 154 on Xvfb `:96`, SwiftShader; the deployed v0.3.11 app was used directly, at a 1360×860 CSS viewport.
- The right-dock tab renders as `Props` without clipping. Hovering it displays the full `Auto Shape Properties` tooltip. Clicking the tab was accepted and the UI remained responsive.
- Screenshots: [right dock at 1360×860](../testing/evidence/release-v0.3.11-live/1360x860.png), [full-name hover tooltip](../testing/evidence/release-v0.3.11-live/props-tooltip.png), and [tab after click](../testing/evidence/release-v0.3.11-live/props-tab-selected.png). SHA-256 values respectively: `4495345684e50ed67cabeef8ef8f1e7a103831a38587ff2210f86ae4712b605d`, `e68b61f686e5926acb305c3d0d7acd86f90e0877ed333ce45af43dcb669138f3`, and `f1fe9a29390cb8948b616e9056fc40d53565fbbdbc9517799a8455a862ba8c29`.
- Console output contained one failed optional Cloudflare Insights beacon request and six warnings: “No available adapters,” a Canvas2D readback recommendation, and SwiftShader `ReadPixels` stalls. No other console errors were observed; the app initialized and accepted the tested input. The network error and renderer warnings are retained rather than suppressed.
- This pass verifies only the changed dock label and the tested default view at 1360×860. Earlier v0.3.10 browser receipts cover menus, compact Tools actions, Brush/Pencil flyout, and repeated Tab toggles. The screenshots and release CI do not establish native Windows/macOS GUI behavior, touch/stylus support, native dialogs, GPU performance, or complete Fireworks CS6 parity.

## Quality status

- PR #71 exact-head GitHub gates passed, including full tests, strict Clippy, docs, WASM, Windows smoke, Rust coverage, and CodeQL. Release-tag workflow 46164453614 passed again on the merged/tagged source.
- The hosted Cobertura report attached to PR #71 records 20,587 / 28,574 lines = **72.05%**. It records 0/0 branches, so branch coverage is unavailable. The requested 99% coverage target remains unmet.
- The Windows 11 checklist is intentionally unsigned until the user reviews the artifact on Windows 11.
