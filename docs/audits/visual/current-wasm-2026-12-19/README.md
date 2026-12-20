# Current WASM cursor and selection evidence — 2026-12-19

This evidence was built from exact source commit
`c485bc804d65f056a9f938bf8bd4d38e6c9bcfe6`. The release WASM target was
built with Rust 1.99.1, then bound with `wasm-bindgen 0.2.130`. Firefox was
driven by `agent-browser 0.45.1` under a fresh Xvfb display with software
WebGL2 at 1280×800. The live capture command waited for
`html[data-firecraft-state='ready']` before saving the image.

| Capture | State and evidence |
|---|---|
| [Workspace](workspace.png) | Current WASM editor starts and renders successfully |
| [Pen path](pen-path-created.png) | A triangle created with the real Pen tool in the browser |
| [Pointer over path](pointer-over-selected-path.png) | Selected contour and dark Pointer cursor with a light outline |
| [Subselection hover](subselection-node-hover.png) | White Subselection cursor over an editable path anchor |
| [Selected anchor](subselection-node-selected.png) | Selected anchor is blue; unselected anchors remain white; cursor moved aside |
| [Resize handle hover](resize-handle-hover.png) | Resize affordance appears at the selected path's actual corner bound |
| [Rotation handle hover](rotation-handle-hover.png) | Rotation affordance and cursor feedback at the rotation handle |
| [Rotated path](rotated-path-after-drag.png) | Dragging the rotation handle rotates the path 90°; the status bar reports the angle |
| [Resized rotated path](resized-rotated-path-after-drag.png) | Dragging a corner handle resizes the rotated path while preserving its selected contour |

The triangle was drawn by clicking Pen tool `(43,355)`, then canvas points
`(300,280)`, `(440,280)`, `(370,200)`, and `(300,280)`. Pointer and
Subselection were selected at `(16,120)` and `(43,120)` respectively. The
app's own DOM canvas rendered all geometry; no image fixtures or simulated
editor state were injected. The rotation handle at `(370,178)` was dragged to
`(420,240)`; the top-right resize handle was then dragged from `(410,170)` to
`(470,150)`.

Rebuild and serve the artifact, then capture it with the real Firefox-backed
wrapper. Pick a free loopback port if `8765` is occupied:

```sh
host-build-lease -- cargo build --offline --manifest-path app/Cargo.toml \
  --release --target wasm32-unknown-unknown --bin firecraft
browser_dir="$PWD/app/target/browser-capture-current"
mkdir -p "$browser_dir"
wasm-bindgen --target web --no-typescript --out-dir "$browser_dir" \
  app/target/wasm32-unknown-unknown/release/firecraft.wasm
cp app/index.html app/sw.js app/manifest.webmanifest app/favicon.png "$browser_dir/"
python3 -m http.server 8765 --bind 127.0.0.1 --directory "$browser_dir"
# In another terminal, run:
scripts/firecraft-browser capture \
  http://127.0.0.1:8765/ output.png 1280 800 \
  --webgl --ready-selector "html[data-firecraft-state='ready']"
```

The capture was run against the actual local release WASM app in Firefox; no
stub browser or fabricated editor data was used. The wrapper manages Firefox,
WebGL preferences, an isolated Xvfb display, readiness and nonempty output.
These captures verify Linux WASM cursor and geometry rendering. They do not
replace native Windows/macOS input checks, screen-reader review, or full
document open/edit/save/export browser E2E acceptance.
