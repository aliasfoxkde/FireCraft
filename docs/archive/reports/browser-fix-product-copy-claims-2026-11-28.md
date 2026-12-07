# Product copy and resize-fix browser receipt — 2026-11-28

## Build identity

- Branch: `fix/product-copy-claims`, based on `01aac06d1112dc284097e25410377ff6cff6eb53`.
- Version: `0.3.13` local candidate; this is not a tagged release or deployment.
- Rust: `1.100.0`; target: `wasm32-unknown-unknown`; `wasm-bindgen`: `0.2.130`.
- App source patch digest at browser build time (tracked diff from base plus the new
  `app/src/product_copy.rs` file):
  `7e6ac3571c44f94c61f662a61f3c97bbaef3f088c6516feb5eb9079edeac5d4d`.
- WASM SHA-256: `6aef37b3fb9a6d179435ecc1a05ab62d3db10c07c6b0d9dec11272d0895da876`.
- Browser: Chromium `154.0.8037.92`, headed under Fedora Xvfb with SwiftShader WebGL.
- Build: `cargo build --locked --release --target wasm32-unknown-unknown`, then
  `wasm-bindgen --target web --no-typescript` and the checked-in `app/index.html` served locally.

## Scenarios and results

1. Opened the local WASM page. The title was `FireCraft — Open Source Raster and Vector Graphics
   Editor`; the editor reached its ready state with a real canvas and controls.
2. Used File → Open and Playwright's actual browser file chooser to open
   `app/assets/logo.png`. The app displayed a 512×512 bitmap document and a Bitmap layer. This
   verifies browser file-input handling, not the operating-system-owned picker UI.
3. Used File → Export on that opened document. At 1050×793, the Export Document modal was centered
   over the editor with its format selector, filename, transparency option, estimate, Export and
   Cancel controls visible.
4. Resized the same page to 800×600 while Export remained open. The modal recentered to x=120–680,
   y=208–391 (800×600 viewport), remained fully visible, and retained its controls. It did not
   animate or grow to fill the page. This reproduces the prior stale-position scenario against the
   changed WASM source and passes.
5. Chromium reported zero page errors. It emitted six console warnings: an external accessibility
   instance reference, Canvas2D `getImageData` readback guidance, and SwiftShader/WebGL `ReadPixels`
   GPU-stall messages. Those warnings are recorded, not suppressed. They did not prevent the tested
   workflows; their causes have not been fully traced.

## Evidence

- [Opened repository logo](../testing/evidence/browser-fix-product-copy-claims-2026-11-28/opened-logo.png)
- [Export modal at 1050×793](../testing/evidence/browser-fix-product-copy-claims-2026-11-28/export-open-1050x793.png)
- [Same modal after resize to 800×600](../testing/evidence/browser-fix-product-copy-claims-2026-11-28/export-resized-800x600.png)

The browser bundle and `BUILD-INFO.txt` are retained locally under
`output/playwright/hill-climb-2026-11-28/fix-product-copy-claims/` and are not release artifacts.

## Gates and limits

- `cargo fmt --all -- --check`: pass.
- `cargo clippy --locked --workspace --all-targets --all-features -- -D warnings`: pass through the
  managed job runner.
- Managed `cargo test --locked --workspace --all-features -- --test-threads=2`: 262 passed, 0
  failed, 1 ignored (the existing isolated frame-time benchmark).
- `/bin/bash scripts/coverage.sh`: **71.78% lines**, **75.40% functions**, **73.73% regions**
  (29,341 lines, 1,801 functions, 36,934 regions); branch counters are unavailable (0/0). This
  passes the current 67.61% ratchet floor but misses the requested 99% line target by 27.22 points.
- Managed Aegis source scan `e4502400-bee6-49ce-97dd-a05e0d7ea56d` covered 40 `app/src` files with
  0 skipped/failed and reported 45 lexical findings (34 high, 11 low). Review found the matches
  were FireCraft's canvas `pan` terminology, numeric ranges/JSON-RPC text, the public contact email,
  and the masked API-key input label; no credential or payment value was present. A whole-workspace
  scan `8144bd8e-fbc2-452d-8fc7-f5c380200f5c` exited 3 and its output exceeded the manager's 16 MiB
  log limit because nested historical `.worktrees` evidence was also scanned. Aegis is not clean;
  exact-head whole-repository triage remains open under TASK 41.2.
- `cargo fmt --all -- --check`, `scripts/check-docs.sh` (100 tracked Markdown files),
  `scripts/module-size.sh` (no file above hard budget), and staged `git diff --check`: pass.
- This receipt verifies one real Chromium/WASM path only. It does not verify native Windows 11 GUI,
  macOS, Linux desktop, browser cancellation/permissions, other browsers, all menus, full export
  fidelity, or the remaining graphics-tool backlog. The branch still needs hosted exact-head checks,
  merge/release, and a retest of the published artifact before release claims change.
