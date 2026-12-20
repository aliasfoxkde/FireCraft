# WASM cursor verification — 2026-12-19

These captures show the standalone app built from source commit `ae9b4a11` and loaded from a local HTTP server. The triangle is a real path drawn with the Pen tool during the browser session; each image records the visible app state and pointer feedback.

| Capture | What it verifies |
|---|---|
| [Pointer over selected path](pointer-over-selected-path.png) | Dark Pointer cursor with a light outline over canvas content |
| [Subselection node hover](subselection-node-hover.png) | Light Subselection cursor and visible path nodes |
| [Subselection node selected](subselection-node-selected.png) | Selected anchor has a distinct blue fill from unselected anchors; the cursor is moved aside so the point remains visible |
| [Resize handle hover](resize-handle-hover.png) | Resize affordance at the selected path's actual bounds |
| [Rotation handle hover](rotate-handle-hover.png) | Rotation affordance at the selected path's rotation handle |

Build and bindgen commands:

```sh
cargo build --offline --manifest-path app/Cargo.toml --release --target wasm32-unknown-unknown
wasm-bindgen --out-dir /tmp/firecraft-wasm-ae9b4a11 --target web --no-typescript app/target/wasm32-unknown-unknown/release/firecraft.wasm
```

The captures use `agent-browser` 0.45.1 with Firefox 159 under Xvfb at 1280×800. The Firefox profile enables `webgl.force-enabled`, `webgl.enable-webgl2`, and software WebRender; the host has no usable hardware GL context. The capture tool waits for `html[data-firecraft-state="ready"]`; the FireCraft console had no startup errors in the successful session. A stale inherited display was detected and replaced with a fresh temporary Xvfb display. Default headless Firefox did not create WebGL2. Chromium with SwiftShader opened the app but its screenshot operation timed out after 30 seconds, so it was not used for visual evidence.

These Linux WASM screenshots verify the cursor states listed above. They do not replace native Windows, Linux, or macOS input/cursor checks, or the broader viewport/theme audit.
