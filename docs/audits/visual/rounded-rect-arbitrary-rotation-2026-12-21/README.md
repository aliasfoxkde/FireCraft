# Rounded-rectangle arbitrary rotation — 2026-12-21

This is build-matched Linux WASM evidence for the rotation fix in source commit
`6bc32ba7040c0c4e0a42ff9406bb1c09b08b821c`. The app was built from the
standalone `app/` manifest with Rust 1.99.1, the release profile, and target
`wasm32-unknown-unknown`. The WASM artifact SHA-256 is
`77e6c36993c31ef3137c208d1e2b32f20c7a26de8b5a3f03c45d069f002d2747` and was
bound with `wasm-bindgen 0.2.130`.

Firefox 159 with software WebGL2 was driven by `agent-browser 0.45.1` at
1280×800. After `html[data-firecraft-state="ready"]` appeared, the rectangle
tool (`U`) was cycled to Rounded Rectangle (`U` again). A rounded rectangle
was created by dragging from `(330,290)` to `(550,450)`, then selected with
Pointer (`V`). The rotation handle at `(442,267)` was dragged to `(486,277)`;
the app status reported `25.3°`. `Ctrl+0` fitted the selected geometry in the
canvas. No document fixture or injected editor state was used.

| Capture | Evidence |
|---|---|
| [Rounded rectangle selected](rounded-rect-selected.png) | The actual rounded rectangle and Pointer selection state before rotation. |
| [Rotated 25.3°](rounded-rect-rotated-25deg.png) | App status reports the arbitrary rotation angle while the selected shape follows its rotated contour. |
| [Rotation handle hover](rotation-handle-hover.png) | The post-rotation selection and rotation-handle cursor affordance at fit-selection zoom. |

This verifies one Linux WASM interaction and its rendering on the exact source
build. It does not establish Windows/macOS/native input behavior or full
geometry coverage for every object type; those acceptance items remain open.
