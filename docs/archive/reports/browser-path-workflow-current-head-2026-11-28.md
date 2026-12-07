# Browser Pen path workflow — current PR head, 2026-11-28

## Build and environment

- Runtime source commit: `9e8902a08d6200eed694eb91ef82286816a0475b` (PR #77).
- Local source build: `cargo build --locked --release --target wasm32-unknown-unknown` from `app/`, then
  `wasm-bindgen --out-dir ... --target web --no-typescript target/wasm32-unknown-unknown/release/firecraft.wasm`.
- Generated `firecraft_bg.wasm` SHA-256: `471eeb8bc99c2a84a185e7c611e7cd373f71f986eabc2884bc20b50544aeb183`.
- Browser: Chromium 154, headed under `xvfb-run`, viewport 1360×860, SwiftShader WebGL.
- Automation: the existing `path-roundtrip.mjs` workflow, updated only for current save-dialog coordinates.
- A test-only change made after this runtime build adds a headless regression for the pointer path; it does not change the WASM application binary.

## Workflow exercised

1. Place three Pen anchors and click the first to close the contour.
2. Verify one selected Path with exactly three anchors; the closing click does not append a duplicate.
3. Move the first anchor with Subselection, then verify undo and redo in the real app.
4. Save as layered `.fw.png`, reopen it, and verify the saved project contains the FireCraft payload and an editable Path layer.
5. Export PNG and inspect the result.

The exported PNG is 1920×1080. Pixel `(1000, 500)` is orange `(232, 163, 61, 255)` and `(100, 100)` is white `(255, 255, 255, 255)`. Chromium reported no page or application console errors. The export image hash is `c23ba905dea38160ecd4f828d9df42a161be7313f454b508b9ff19b123576f21`.

## Pointer snapping regression

`harness::tests::canvas_pen_clicks_snap_anchors_and_close_one_path` drives clicks through the real `egui` frame at 1360×860, with a 10px grid. It checks closure, three anchors, exactly one new object, and grid-aligned document coordinates. The test passes on the current implementation. In a controlled mutation, removing `snap_pos` from `pen_add_node` made it fail with anchors `[896.9, 428.5]`, `[1207.7, 428.5]`, `[1111.3, 675.1]`; restoring the implementation made it pass again.

## Evidence

- [Before node edit](../testing/evidence/path-wasm-head-9e8902a-2026-11-28/path-before-edit.png)
- [After node edit](../testing/evidence/path-wasm-head-9e8902a-2026-11-28/path-after-edit.png)
- [After undo](../testing/evidence/path-wasm-head-9e8902a-2026-11-28/path-after-undo.png)
- [After redo](../testing/evidence/path-wasm-head-9e8902a-2026-11-28/path-after-redo.png)
- [After layered save/reopen](../testing/evidence/path-wasm-head-9e8902a-2026-11-28/path-after-reopen.png)
- [Raster export](../testing/evidence/path-wasm-head-9e8902a-2026-11-28/export.png)

## Limits

This verifies a simple closed triangle and the pointer/snap/undo/save/export path. It does not verify Bézier handles or curves, compound Boolean paths, self-intersecting edit behavior, every grouped path tool, native Windows/macOS input, or zoom/DPI variants. Those remain open under TASKS 48.4 and 51.2.
