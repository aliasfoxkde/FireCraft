# Workspace panel collapse browser receipt — 2026-11-28

## Build and environment

- Source: `551afbe6c47fb47b9e55cc8a055cfd315f9b93e8` (`fix/tool-flyout-hit-area`)
- Local optimized WASM, same `firecraft_bg.wasm` SHA-256 as the active-controls receipt:
  `1838ba9a2313873b9c95d21adb03bb522d8a7d1f3a37b4ce423ef1a963180959`
- Fedora workstation, Chromium 154, headed Xvfb/SwiftShader, viewport 1360×860
- Browser reported zero errors; WebGL/Canvas startup warnings are recorded in the active-controls receipt.

## Interaction result

1. Clicked the chevron in the Properties header once. The bottom Properties content collapsed.
2. Clicked the chevron in the right Panels header once. The panel stack changed to its narrow
   icon/name strip while keeping the toggle in the top bar.
3. Clicked the right Panels toggle once to restore the panel stack, then clicked the Properties
   chevron once to restore its content. Both returned to the original layout.

This reproduces neither the previously reported need for a double-click nor a separate collapse
button region on the right panel in this WebAssembly build. The panel toggles work with a single
click at 1360×860. This does not verify native Windows/macOS pointer behavior, keyboard access,
other window sizes, or drag-resize persistence.

## Screenshots

| State | Screenshot | SHA-256 |
| --- | --- | --- |
| Initial workspace | [initial.png](../testing/evidence/v0.3.10-candidate/workspace-panels/initial.png) | `507ee294b92aacbe9314aadd6d29ab17130c4108d328186d5deea0cf63cb577a` |
| Properties collapsed | [properties-collapsed.png](../testing/evidence/v0.3.10-candidate/workspace-panels/properties-collapsed.png) | `b14e1e3a1bd7bf67e8ed80dee3eac855412ba0d02d1b009aa2013208c1b53ec9` |
| Right panels collapsed | [right-panels-collapsed.png](../testing/evidence/v0.3.10-candidate/workspace-panels/right-panels-collapsed.png) | `785c138a89eb8fecc495a7794a17f3f41d8c5287a117c7323760ca6609dd8c4e` |
| Both expanded/restored | [restored.png](../testing/evidence/v0.3.10-candidate/workspace-panels/restored.png) | `507ee294b92aacbe9314aadd6d29ab17130c4108d328186d5deea0cf63cb577a` |
