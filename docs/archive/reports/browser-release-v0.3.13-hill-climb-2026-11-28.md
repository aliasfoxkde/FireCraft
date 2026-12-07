# v0.3.13 live browser hill-climb receipt — 2026-11-28

## Artifact and environment

- Product: FireCraft 0.3.13 Cloudflare review deployment: https://wasm-review-v0-3-13.firecraft-web.pages.dev/
- Embedded build marker: source `01aac06d1112dc284097e25410377ff6cff6eb53`.
- Deployed `firecraft_bg.wasm` SHA-256: `46ba2888b42c600317c9bf83a35da3b41992250ae7514dc2418af2c221e024ab`.
- Fedora-hosted headed Chromium 154 under Xvfb/SwiftShader; viewport 1050×793, then 800×600; device scale factor 1.
- Browser title: `FireCraft — Open Source Raster and Vector Graphics Editor`; startup status visibly read `Ready — FireCraft`.
- Console: Cloudflare Insights beacon request was refused (`ERR_CONNECTION_REFUSED`); the WASM adapter and Canvas/WebGL readback emitted warnings. No browser page exception was observed during the editor actions below. These third-party/renderer warnings were not treated as application workflow failures.

## User workflows exercised

1. **Open a raster document:** File → Open invoked Playwright's real browser file chooser; selecting the repository asset `app/assets/logo.png` opened `logo.png` as a 512×512 bitmap document. The active tab, canvas, layer list, and document properties updated.
2. **Internal object clipboard:** selected the opened bitmap, pressed Ctrl+C and Ctrl+V, and observed a second Bitmap object in Layers, a selected duplicate on the canvas, and status `Pasted 1 object(s) from clipboard`. This proves the app's internal selected-object clipboard. It does not prove arbitrary browser-page/desktop OS clipboard image paste.
3. **Export form:** File → Export opened a compact `Export Document` modal at 1050×793. The format menu showed PNG, JPEG, GIF, WebP, SVG, HTML5, TIFF, and BMP. The observed dialog remained within the viewport at this size.
4. **Small viewport regression:** after changing the browser viewport to 800×600 and reloading the same browser profile, File → Export reused a stale position around x=240 and its right edge met/clipped against the viewport edge. This is a reproducible stored-window-position defect. The screenshot is diagnostic evidence; it does not represent a passing 800×600 dialog state.
5. **Vector and path tools:** at 800×600, the rectangle tool created a filled rectangle; Pen clicks created a closed three-node path; Subselection drag moved its lower node; Ctrl+Z then Ctrl+Y returned to the edited state. The small Auto Shapes flyout exposed named Rectangle/Rounded Rectangle/Ellipse/Polygon/Star choices, and a five-point Star rendered with a clean contour rather than radial lines. This is a basic shape/path smoke, not coverage of open curves, handles, compound paths, boolean operations, or save/reopen/export fidelity.
6. **Raster export:** exported that live test artwork through File → Export. Chromium reported a completed `export.png` download; the file is a valid 1920×1080 RGBA PNG (50 KiB), SHA-256 `947e5ec679ed649cb2f83a5757f286ad050663959333c62a3b0fa13992d180b0`. Visual inspection shows the rectangle, filled path contour, and star in the downloaded pixels.
7. **Gradient edit:** selected the Star, chose Properties → `+ Gradient`, and saw the two-color orange→black fill. Pressing `G` exposed the on-canvas start/end handles; dragging the black endpoint changed the direction and the Star's rendered fill, with status `Gradient direction updated`. Clicking the first color opened the palette/HEX/RGB/opacity editor. This confirms two endpoint colors and a draggable axis only; the gradient was not part of the downloaded PNG above.
8. **Drop Shadow:** added the live filter from Properties and inspected it at 100% zoom. Its 5px distance/45°/5px blur produced a clearly visible gray shadow beyond the Star's lower/right edge. Filter Settings expands to show parameter controls; at 1050×793 only the first rows were in view, so access to the complete editor at short window heights still needs testing.

## Captures

- [Editor ready at 1050×793](../testing/evidence/release-v0.3.13-live/editor-ready.png)
- [Opened logo document](../testing/evidence/release-v0.3.13-live/opened-logo.png)
- [Internal Ctrl+C/Ctrl+V duplicate](../testing/evidence/release-v0.3.13-live/internal-clipboard-paste.png)
- [Export modal at 1050×793](../testing/evidence/release-v0.3.13-live/export-dialog-1050x793.png)
- [Export modal clipped at 800×600](../testing/evidence/release-v0.3.13-live/export-dialog-clipped-800x600.png)
- [Pen-created closed path](../testing/evidence/release-v0.3.13-live/pen-path-created.png)
- [Path node moved with Subselection](../testing/evidence/release-v0.3.13-live/subselection-node-moved.png)
- [Five-point Star shape](../testing/evidence/release-v0.3.13-live/star-shape-created.png)
- [Downloaded PNG output](../testing/evidence/release-v0.3.13-live/exported-test-artwork.png)
- [Two-color gradient on a Star](../testing/evidence/release-v0.3.13-live/gradient-two-colors.png)
- [On-canvas gradient handles](../testing/evidence/release-v0.3.13-live/gradient-axis-handles.png)
- [Changed gradient direction](../testing/evidence/release-v0.3.13-live/gradient-axis-edited.png)
- [Gradient color palette and HEX/RGB controls](../testing/evidence/release-v0.3.13-live/gradient-color-picker.png)
- [Drop Shadow visible at 100% with Filter Settings expanded](../testing/evidence/release-v0.3.13-live/drop-shadow-at-100-percent.png)

## Change and acceptance status

The app has a focused correction on `fix/product-copy-claims`: center the file dialog when it opens and whenever the viewport changes, while retaining drag movement between those events. A regression test reuses an egui context across 1360×860 → 800×600 and asserts the dialog rectangle remains inside the viewport and horizontally centered. The same deployed browser scenario must be rerun against the merged/tagged candidate before this behavior is marked accepted.

The Windows v0.3.13 executable was separately run under Wine for `--version`; that is a CLI smoke only, not Windows GUI validation. Native Windows 11, macOS, and Linux desktop dialog behavior remain unverified by this receipt.
