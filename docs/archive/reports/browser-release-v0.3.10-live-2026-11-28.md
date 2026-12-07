# v0.3.10 live release browser receipt — 2026-11-28

## Build and deployment identity

- GitHub Release: [FireCraft - Open Source Raster and Vector Graphics Editor v0.3.10](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.10)
- Release source: merge commit `35eb1941d51f48bbaf53f9762cee6caa6d918eb5`; tag `v0.3.10` points to that commit.
- Release workflow [46158529135](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/actions/runs/46158529135) passed its quality, Windows, universal macOS, Linux, WebAssembly, release-publish, GitHub Pages, and Cloudflare review deploy jobs.
- Cloudflare review app: <https://wasm-review-v0-3-10.firecraft-web.pages.dev/>. `BUILD-INFO.txt` reports version `0.3.10` and source `35eb1941d51f48bbaf53f9762cee6caa6d918eb5`.
- The deployed `firecraft_bg.wasm` returns HTTP 200 with `application/wasm`, is 12,603,024 bytes, and has SHA-256 `082ba4e9e4e9d61455f6b3b41fbea70936b5c34098747473b794663619f37aa6`.
- The GitHub Pages deployment serves the same build marker and WebAssembly MIME type. Its documentation catalog returns HTTP 200 with 79 article entries.
- Fedora, headed Chromium 154 on Xvfb display `:96`, SwiftShader/WebGL. Tested CSS viewports: 800×600, 960×640, and 1360×860. Each viewport screenshot was inspected; the 1360×860 image is 1360×860 pixels.

## Interaction results

1. Loaded the deployed editor and confirmed the canvas initialized at each viewport. The ten CS6 menu labels remained visible at 800×600; the full header controls remained visible at 960×640 and 1360×860.
2. At 960×640, collapsed the Tools rail with its header control. Opened the compact footer action menu and confirmed all four actions were visible. The release still showed the long `Shape Props` tab clipped in the lower right dock; this was captured as a defect and fixed in follow-up commit `a5e3f76` (see the [panel-label receipt](browser-panel-tab-label-2026-11-28.md)).
3. In the collapsed rail, clicked the Brush icon center and observed `Brush selected`; clicked its corner arrow and saw the Brush/Pencil icon-and-label flyout; selected Pencil and observed `Pencil selected from Brush group`.
4. Opened Full-Screen Canvas from the compact footer menu. Tab restored the panels and the next Tab re-entered canvas mode without pointer refocus.
5. The separate 800×600 header check opened and changed the Mode menu, opened Demos, and opened Palette. The 800, 960, and 1360 screenshots show the current published release UI.

## Screenshots

| State | Evidence | SHA-256 |
| --- | --- | --- |
| Release at 1360×860 | [1360x860.png](../testing/evidence/release-v0.3.10-live/1360x860.png) | `3db354254bf00c8696bd1b8493171a98ae11050671e7754bb89b553c79f78022` |
| Release at 960×640 | [960x640.png](../testing/evidence/release-v0.3.10-live/960x640.png) | `291a44e1a30aad6143abe6842670f7024d81bed0e8171e8eb83b0af073e1e2a3` |
| Release at 800×600 | [800x600.png](../testing/evidence/release-v0.3.10-live/800x600.png) | `8fe4ac94d8b9d614992d9c8c68ff8d51c2b8befcb60380724b6696a4d15f5fff` |
| Collapsed Tools actions | [collapsed-tools-actions.png](../testing/evidence/release-v0.3.10-live/collapsed-tools-actions.png) | `6226b28be3f2eebb39271512a71370cf1500d905038b1ad38eef8e13c88706de` |
| Brush/Pencil flyout | [collapsed-brush-flyout.png](../testing/evidence/release-v0.3.10-live/collapsed-brush-flyout.png) | `a2885f2d75ccba9614e08114232a3b53815015038d64fb9027ba331ca83489a0` |
| Pencil selected | [pencil-selected.png](../testing/evidence/release-v0.3.10-live/pencil-selected.png) | `c2052f40fd23eda69194384a749beb2e490a10473709aab89dd57d987cd4b031` |
| Tab restored panels | [tab-restored.png](../testing/evidence/release-v0.3.10-live/tab-restored.png) | `ff09ef4c3f9048f43c700888855f2c042465e2ea34411faf0451530557f22a1b` |
| Tab re-entered canvas mode | [tab-reentered.png](../testing/evidence/release-v0.3.10-live/tab-reentered.png) | `89416cefda73881d9038ceb2135c263371e7590920ca2fd84ccbc4d6c1b96f5a` |

## Console and limits

- No application `pageerror` exceptions occurred. Chromium logged one connection refusal for the optional `static.cloudflareinsights.com/beacon.min.js` request, plus six warnings: one “No available adapters” warning, a Canvas2D readback advisory, and SwiftShader `ReadPixels` stalls. The application remained interactive; these browser/network warnings are retained rather than suppressed.
- This is a WASM/Chromium check under software rendering. It does not establish Windows 11, native OS file dialog, macOS, Linux GPU, touch/stylus, or full Fireworks CS6 parity. The release is a user review build, not a sign-off that all tools are complete.
- An initial headed Chromium attempt on Xvfb `:99` stalled before the browser created a renderer. That process was stopped; the successful run used the existing working Xvfb `:96` display.
