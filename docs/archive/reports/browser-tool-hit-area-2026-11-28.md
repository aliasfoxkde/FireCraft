# Grouped tool hit-target workflow receipt — 2026-11-28

## Build and environment

- Application version: 0.3.10 review candidate; base source: `69366992f2b9b1fff68c8860694735958a9082ce`
  (v0.3.9 main).
- The receipt covers the hit-target fix and v0.3.10 version metadata on top of that base.
- Built with `cargo build --locked --release --target wasm32-unknown-unknown`, then bound for
  web with `wasm-bindgen --target web --no-typescript` and served locally at `127.0.0.1:8771`.
- Chromium 154.0.8022.0, headed under Xvfb display `:96`, SwiftShader WebGL; viewports 1360×860
  and 960×640.
- Browser runs reported no page errors or console errors.
- Rust target WASM SHA-256: `c22c34020ea3ad7cd655b93988d5d192ea556578071dd87f5f9130d1bb58ff58`.
- Browser bundle `firecraft_bg.wasm` SHA-256:
  `fa811548ce93ecbe2075582c80c369783ecbbeb237e21af02e006af00fd3c005`.
- Generated `firecraft.js` SHA-256:
  `76a20906dc017f8d33aee9b0c31daa3aca2982fd4a346125d45c9c06662f09e7`.

## Reproduction and result

In the expanded left Tools rail, the Pen group is around `(42, 318)` in this viewport. Before the
fix, clicking the center of its displayed Pen glyph opened the Pen / Freeform Path flyout. The old
12-pixel corner hit box included the icon center, so direct tool selection was unreliable.

The first adjustment made the corner region 10px, which fixed 24px buttons. A 960×640 compact-rail
run then showed the center of a 20px Brush button still opened the flyout. A red test failed at
20px before the final adjustment. The target now scales to 40% of the button's smaller dimension,
clamped to 8–10px. The focused Rust test proves centers do not trigger the flyout and lower-right
corners do at both 20px and 24px.

The browser interaction sequence against the exact local WASM build was:

1. Click the Pen glyph center. The status bar reports **Pen selected** and no flyout appears.
2. Click its lower-right corner arrow. The **Pen / Freeform Path** flyout appears with icons and
   labels.
3. Dismiss the flyout, click three canvas anchors, and click the first anchor to close the path.
4. Press **A**, select an anchor, and drag it. The filled path remains coherent and the anchor
   changes position.
5. At 960×640, collapse the Tools rail, scroll the tool list, and click the compact Brush and
   Auto Shapes centers; both select their displayed tools. Click the lower-right corner on each to
   open its flyout. The compact Auto Shapes flyout lists Rectangle, Rounded Rectangle, Ellipse,
   Polygon, and Star.
6. In the expanded rail, repeat center-select and corner-flyout checks for Brush/Pencil and
   Rectangle/Auto Shapes. The rail's abbreviated category labels remain visible when scrolled.

## Evidence

- [Pen center selects the tool](../testing/evidence/tool-hit-area-2026-11-28/pen-center-selects.png)
- [Corner arrow opens the flyout](../testing/evidence/tool-hit-area-2026-11-28/pen-corner-opens-flyout.png)
- [Closed path after anchor edit](../testing/evidence/tool-hit-area-2026-11-28/closed-path-anchor-edited.png)
- [Expanded Brush center selects](../testing/evidence/tool-hit-area-2026-11-28/expanded-brush-center-selects.png)
- [Expanded Brush/Pencil flyout](../testing/evidence/tool-hit-area-2026-11-28/expanded-brush-flyout.png)
- [Expanded Auto Shapes flyout](../testing/evidence/tool-hit-area-2026-11-28/expanded-auto-shapes-flyout.png)
- [Collapsed rail with scrolled tool sections](../testing/evidence/tool-hit-area-2026-11-28/compact-scrolled-tools-960x640.png)
- [Compact Brush center selects](../testing/evidence/tool-hit-area-2026-11-28/compact-brush-center-selects.png)
- [Compact Brush/Pencil flyout](../testing/evidence/tool-hit-area-2026-11-28/compact-brush-flyout.png)
- [Compact Auto Shapes center selects](../testing/evidence/tool-hit-area-2026-11-28/compact-shape-center-selects.png)
- [Compact Auto Shapes flyout](../testing/evidence/tool-hit-area-2026-11-28/compact-auto-shapes-flyout.png)

## Additional path and custom-star visual check

On the same exact v0.3.10 candidate bundle, I created and closed a three-anchor Pen path, switched
to Subselection, dragged an anchor, and used undo/redo. The path stayed filled and coherent. I also
opened the labeled Auto Shapes flyout, selected Star, and drew a five-point star. Its visible edges
were the expected alternating polygon edges; no extra spokes to the points appeared in this
scenario. This does **not** prove general path correctness or resolve the reported intermittent
artifact; curve handles are not implemented in the current `Shape::Path` model, and more path
operations and shape sizes still need coverage.

- [Created five-point star on v0.3.10 candidate](../testing/evidence/v0.3.10-candidate/star-created.png),
  SHA-256 `1ce17369630376e1947537aebe29bfeeea5cd681b336242d46abe1f02e57515e`.
- Closed path and edited-anchor screenshots are linked above and carry the same WASM bundle hash.

### Browser clipboard image paste

In the same local WASM build, Chromium's Clipboard API wrote the repository's actual `app/favicon.png`
(14,007 bytes) to the system clipboard. With the canvas focused, Ctrl+V inserted and selected a
`Pasted Bitmap (128×128)` object; the Layers panel and status bar both showed the inserted bitmap.
The event exposed one clipboard file with type `Files`; no page errors were observed. This verifies
the browser clipboard event path on Fedora Chromium only; it does not cover native desktop clipboard
bridges, other browsers, or clipboard permissions on deployed origins.

- [Clipboard image pasted and selected on canvas](../testing/evidence/clipboard-image-paste-v0.3.10.png)
- Screenshot SHA-256: `d66fee70fef004a89a202931ed2cce289ad177a1f259595fc4c68353b7c413aa`
- WASM bundle SHA-256: `fa811548ce93ecbe2075582c80c369783ecbbeb237e21af02e006af00fd3c005`

Screenshot SHA-256 values:

| Capture | SHA-256 |
| --- | --- |
| Pen center selects | `eff1afc803375f5678092f59d5768e79b11a0a8192925cd13159f254d89ee3d5` |
| Pen corner flyout | `c4ae53a22d8b0be881c55f634d8b0e70cfb1336c2ec27ea3600ab1e959da2fbd` |
| Edited closed path | `f6372380a19f09390ec54f0924810ab60860425086fdc1d01c9f1b45374dca97` |
| Expanded Brush center | `cd97cd96110b5cddc9d1465f606beae472acee24a89e6b7a751bfe73a94c41ba` |
| Expanded Brush flyout | `9821f18141bab67dfd6d3bc5243ec7afe201fe689d92c1a9578b4ca1f434bd0e` |
| Expanded Auto Shapes flyout | `3d7035f7c8c96a61e565f77eb37b9871d9d7a889396f8d57f0b04fb650ac3e0d` |
| Compact scrolled rail | `68cd1fb0de578d80e56214fcc6b1d7e17af42067e3a9bddd478c7fee89e24a6a` |
| Compact Brush center | `71bd7970001f02d27d8f7a1bcdd53b82ed4a8e1cbf90dd8393f832d52773683f` |
| Compact Brush flyout | `9c039db133bc98657526501cc0b6913428550a71b94be61ed300ef15c21a2c0b` |
| Compact Auto Shapes center | `5f6dcffaaf3ae0f83e902d26f83d7264ec10f4854e768c71b676b0021980e2ca` |
| Compact Auto Shapes flyout | `07bedcdf2358b208257b894cd76223d27cfdc5d2a3521a70dc0ee35187905980` |

## Validation and limits

- Focused regression: `grouped_tool_center_selects_tool_and_corner_opens_flyout` passed.
- `cargo fmt --all -- --check`, `cargo clippy --all-targets --quiet -- -D warnings`, and full
  `cargo test --quiet` passed: 227 unit tests, 12 CLI, 5 hygiene, and 10 MCP passed; one existing
  timing test is ignored.
- `scripts/check-docs.sh`, macOS plist test, module-size check, and `git diff --check` passed.
- Full LLVM coverage on the same Rust source before the version-only metadata bump: 20,933 / 29,172 lines (**71.76%**),
  1,342 / 1,784 functions (75.22%), and 27,069 / 36,735 regions (73.69%). No branch counters
  are emitted. This remains below the
  99% goal and above the repository's current ratchet floor.
- `cargo deny check` passes, with duplicate-version/dependency-tree warnings in its verbose output.
  `cargo audit --quiet` exits successfully with 13 allowed warnings: nine `heapless 0.8.0`
  unsoundness advisories and four unmaintained transitive dependencies. These existing warnings
  remain open under tasks 38.6 and 44.10; passing the configured gate is not a clean dependency
  audit.
- A local release WASM build and real Chromium pointer workflow passed. `wasm-bindgen` emitted its
  existing warning that stripped release output has no `target_features` custom section.
- Browser proof covers Pen, Brush/Pencil, and Auto Shapes at 1360×860, and Brush plus Auto Shapes
  at 960×640 with the Tools rail collapsed and scrolled. Remaining groups, keyboard/pointer
  accessibility, native Windows/macOS input, and the complete toolset are not covered; task 51.2
  remains open. This correction does not establish complete Fireworks CS6 tool parity.
