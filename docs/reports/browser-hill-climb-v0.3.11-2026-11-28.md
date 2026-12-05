# Live browser hill-climb receipt — v0.3.11

This is a bounded interaction pass against the published review app. It is evidence for these
specific paths, not a sign-off for every tool, menu, native platform, or Fireworks feature.

## Environment

- URL: <https://wasm-review-v0-3-11.firecraft-web.pages.dev/>
- Build marker: FireCraft 0.3.11, source `324a6fdbae1327bcbdc5e1fb366ede4ac7dbae31`
- Host: Fedora, headed Chromium 154 under Xvfb
- Viewport: 1360×860 CSS pixels
- Browser automation: Playwright CLI, using real pointer and keyboard input

## Observed workflows

| Workflow | Result | Evidence |
|---|---|---|
| Pen tool: click three anchors, press Enter | One open vector path was created. The path rendered as the expected straight segments. | [Path created](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/path-created.png) |
| Subselection: drag a path anchor | The selected anchor moved while the other anchors stayed in place. The path bounds updated with it. | [Path anchor edited](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/path-node-edited.png) |
| Auto Shapes flyout: select and draw Star | The flyout selected Star and the drag created a filled five-point shape. The final outline had no extra spokes or stray construction lines. | [Star created](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/star-created.png) |
| File → Open: choose `app/assets/logo.png` | A `logo.png` document tab opened; its bitmap rendered at 512×512 without the dialog taking over or growing across the editor. | [Opened bitmap document](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/opened-logo.png) |
| File → Import: choose `app/assets/splash.png` | The bitmap was inserted into the active document as one selected bitmap object (1536×1024). | [Imported bitmap](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/imported-bitmap.png) |
| Select the imported bitmap and press Ctrl+Down | The bitmap moved one level backward in the layer stack and remained intact; the underlying objects were not replaced or recolored. | [Bitmap reordered](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/bitmap-reordered.png) |
| File → Browse in Bridge… | **Defect reproduced:** this enabled row opened the same FireCraft file chooser as Open. There is no Bridge process integration. | [File menu before fix](../testing/evidence/browser-hill-climb-v0.3.11-2026-11-28/file-menu-before-fix.png); browser modal state reported a file chooser after activation. |

## Limits and next checks

- The Pen model stores straight anchor points. Bézier control handles and curved segments are not
  implemented, so this pass confirms linear path creation/editing only; it does not establish CS6
  Pen parity. Keep that work open in the feature roadmap.
- The Star check covered one five-point shape and one normal drag. It does not cover every custom
  shape, extreme aspect ratio, snap state, or undo/redo path.
- Open and Import were exercised in the WebAssembly app. Native Windows/macOS/Linux file dialogs,
  external clipboard interoperability, touchscreen/stylus input, and native floating windows were
  not tested here.
- Chromium logged one refused optional Cloudflare Insights beacon request and the known adapter,
  Canvas2D readback, and SwiftShader `ReadPixels` warnings. No application page error was observed.
- The Bridge menu mismatch is being corrected in source. Its post-fix behavior must be verified in
  the CI-built/published candidate before this defect can be marked fixed.
