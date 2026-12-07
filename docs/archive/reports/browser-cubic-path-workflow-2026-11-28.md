# Cubic path browser workflow — 2026-11-28

## Build and environment

- Source: active local worktree, including cubic path model and interaction changes.
- Build: optimized `wasm32-unknown-unknown` release build, converted with `wasm-bindgen 0.2.130`.
- Browser: Chromium 154, headed under Xvfb, viewport 1360×860, device scale factor 1.
- Server: local Python static server on `127.0.0.1:8772`; this was not a deployed build.
- Driver: Playwright script at `output/playwright/hill-climb-2026-11-28/path-workflow/cubic-live.mjs`.

## User flow exercised

1. Place corner anchors with Pen clicks and create a symmetric cubic control by click-dragging an
   anchor.
2. Close the contour on its first anchor.
3. Use Subselection to drag the visible control handle.
4. Save the edited document as a layered `.fw.png`; inspect the saved payload for path `handles`.
5. Open the saved file in a second document tab and confirm the curve remains visible after reload.

Result: all actions completed, `handles` were present in the 49,283-byte saved project, the reopened
document displayed the edited contour, and the browser reported no page or console errors. The same
worktree passed 246 unit, 12 CLI, 5 hygiene, and 10 MCP tests (273 passed; one timing benchmark
ignored), strict all-target Clippy, formatting, documentation/link checks, and the WASM target check.

## Screenshots

![Cubic path created with the Pen](../testing/evidence/cubic-path-workflow-2026-11-28/created.png)

![Cubic control handle edited with Subselection](../testing/evidence/cubic-path-workflow-2026-11-28/handle-edited.png)

![Saved cubic path reopened as a second document tab](../testing/evidence/cubic-path-workflow-2026-11-28/reopened.png)

## Limits

This is local browser evidence for one closed path workflow. It does not prove native Windows/macOS
input, system clipboard behavior, zoom/high-DPI control hit testing, boolean/knife curve fidelity,
all transform/format combinations, or full Fireworks compatibility. Hosted exact-head CI and the
Windows 11 review package must be built from the committed source separately.
