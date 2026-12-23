# CGC Runtime Evidence

**Source SHA:** `9ba2dae1e05ee251c264d820a072538c19834a44`

## Native Linux

- Release build: `cargo build --offline --manifest-path app/Cargo.toml --release` through `host-build-lease`.
- Runtime: Xvfb, 1360×860, DPR 1, Linux x86_64.
- Capture: [`native-editor-1360x860.png`](native-editor-1360x860.png), via `scripts/gui-shot.sh` and the release binary.
- Result: app launched and rendered without startup failure. This is a startup capture, not a gradient or cursor interaction capture.

## WASM Chromium

- Build: `CARGO_PROFILE_RELEASE_STRIP=debuginfo cargo build --offline --manifest-path app/Cargo.toml --release --target wasm32-unknown-unknown` through `host-build-lease`.
- Bundle: `wasm-bindgen --target web --no-typescript`, then `scripts/optimize-wasm.sh` using its checksum-pinned Binaryen 133 archive.
- Runtime: Chromium 154.0.8037.92, Playwright 1.65.1, 1360×860, DPR 1.
- Result: WebGL2 initialized; no page or console errors; browser Clipboard API wrote and read FireCraft JSON, SVG and PNG from one `ClipboardItem`.
- Capture: [`wasm-editor-1360x860.png`](wasm-editor-1360x860.png). This is a startup capture, not an interaction capture.

## Acceptance boundary

These captures show native and WASM startup at source SHA `9ba2dae1e05ee251c264d820a072538c19834a44`. The later `2c77e206832c0c887ff297a2c52fdc5f11219619` commit only expands the `#[cfg(test)]` native child-process gradient fixture. They do not prove full UI-to-UI clipboard paste, cursor target accuracy across DPI/zoom, stop double-click/save-reopen, or cross-platform acceptance. Those gaps remain in the atomic ledger.
