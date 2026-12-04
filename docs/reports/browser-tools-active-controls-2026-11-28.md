# Active shape controls browser receipt — 2026-11-28

## Build and environment

- Source: `551afbe6c47fb47b9e55cc8a055cfd315f9b93e8` (`fix/tool-flyout-hit-area`)
- Local optimized WebAssembly build, followed by `wasm-bindgen --target web --no-typescript`
- `firecraft_bg.wasm` SHA-256: `1838ba9a2313873b9c95d21adb03bb522d8a7d1f3a37b4ce423ef1a963180959`
- Fedora workstation, Chromium 154, headed under Xvfb; SwiftShader/WebGL
- Viewports: 1050×793 and 800×600 CSS pixels
- Browser console: zero errors; six warnings (one expired external-instance reference, Canvas2D readback advisory, and SwiftShader readback stalls)

## Steps and observed results

1. Opened the exact local build. Pointer was active; no Polygon/Star settings or instructional copy occupied the tool rail.
2. Opened Auto Shapes using its corner target. The flyout rendered icons and labels for Rectangle, Rounded Rectangle, Ellipse, Polygon, and Star.
3. Selected Polygon. The rail showed `Sides` and `Drag to draw`; the Star-only inner-radius control was absent.
4. Selected Star. The rail showed `Points`, `Inner`, and `Drag to draw`.
5. Dragged on the canvas. A five-point orange star appeared with the expected alternating outline, was added as `Star [Star]` in Layers, and exposed its object properties. No stray point-to-point spokes appeared.
6. Switched to Iconic Mode and resized the browser to 800×600. The Star remained editable and the tool rail remained scrollable. The Star controls were below the visible rail viewport until scrolling; after scrolling, `Points` and `Inner` labels and values were visible and usable.

## Screenshots

| State | Screenshot | SHA-256 |
| --- | --- | --- |
| Pointer with no inactive shape settings | [pointer-default.png](../testing/evidence/v0.3.10-candidate/tool-controls/pointer-default.png) | `84bd77fd0ee9321359b0f5d39a4e78ea3ea4f546ec2b79ad08ea71ff5d71f71b` |
| Auto Shapes flyout with icon-and-label rows | [auto-shapes-flyout.png](../testing/evidence/v0.3.10-candidate/tool-controls/auto-shapes-flyout.png) | `19d7b7678359a9d9319827325e05836f36ce0b5322e387d34f6c4d91f199fb0a` |
| Polygon-specific controls | [polygon-controls.png](../testing/evidence/v0.3.10-candidate/tool-controls/polygon-controls.png) | `08f8aaed27ad31bd9240f3f3b407df888526ce07a80f0de8dceb694bf8b11d7d` |
| Created Star and object properties | [star-created.png](../testing/evidence/v0.3.10-candidate/tool-controls/star-created.png) | `6fb6ee0d92cf7f75a003264d639321d8ae667a6daa96c61a858bb39c1d72f3ef` |
| Star controls after scrolling at 800×600 | [star-controls-800x600.png](../testing/evidence/v0.3.10-candidate/tool-controls/star-controls-800x600.png) | `eee412fb080a1af96a785684b70a173ffaea2ab658f022fc2d8de4a1dcf98f4f` |

## Scope

This verifies active Polygon/Star control visibility and a Star creation scenario in the WebAssembly build. It does not prove all tool behaviors, native desktop input, every resize boundary, or full Fireworks CS6 parity. At short heights, the tool rail requires scrolling to reach the active shape controls; the main Properties panel also exposes Star geometry controls. Exhaustive direct-selection/flyout checks for every grouped tool remain open under task 51.2.
