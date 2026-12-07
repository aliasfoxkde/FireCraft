# v0.3.12 live release browser receipt — 2026-11-28

## Build identity and release

- Release: [v0.3.12](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.12)
- Release workflow: [46171281165](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/actions/runs/46171281165), passed all quality, Windows, macOS, Linux, WASM, publication, GitHub Pages, and Cloudflare deployment jobs.
- Source commit: `11007200a23a110eca4b1db55c55b1a0631fea2a`.
- Cloudflare review URL: <https://wasm-review-v0-3-12.firecraft-web.pages.dev/>
- The deployed `BUILD-INFO.txt` reports FireCraft 0.3.12 and that exact source commit. The WASM response uses `application/wasm`.
- Release title is `FireCraft - Open Source Raster and Vector Graphics Editor v0.3.12`; the release contains eight platform archives/installers plus package/release manifests, source SHA, and SHA-256 sums.
- Downloaded Windows x86_64 archive: `output/review-v0.3.12/firecraft-v0.3.12-windows-x86_64.zip`; its published SHA-256, `65d4e1607773696ee1f09010308a1317608a65af155d74716ea0d6bf59c0293a`, passed `sha256sum -c`. The embedded `BUILD-INFO.txt` identifies v0.3.12 and the source commit above. GitHub CI's Windows build and CLI smoke passed. This Fedora host did not run the GUI binary on Windows 11.

## Browser environment

- Fedora host, headed Chromium 154.0.8037.92 under Xvfb/SwiftShader.
- Browser context viewport 1360×860 CSS pixels.
- Real keyboard and pointer input; clipboard scenario granted Chromium `clipboard-read` and `clipboard-write` permissions and wrote the repository's actual `app/favicon.png` through the browser Clipboard API.

## Observed workflows

| Scenario | Result |
|---|---|
| File → Browse in Bridge… | The row was visually disabled as “not available”. Clicking it emitted no `filechooser` event, left the File menu open, and raised no page error. Before/after screenshots are byte-identical. |
| File → Open… → `app/assets/logo.png` | Chromium's file chooser supplied the actual PNG; a `logo.png` document tab opened and displayed the 512×512 bitmap without an app-sized expanding dialog. No page error occurred. |
| Clipboard image → Ctrl+V | Chromium delivered a `Files` paste event containing one image; FireCraft inserted and selected `Pasted Bitmap (128×128)`. The Layers panel and status text confirmed insertion. There were no page errors or application console errors. |

Screenshots: [disabled Bridge row after click](../testing/evidence/browser-release-v0.3.12-2026-11-28/bridge-disabled-after-click.png), [opened logo](../testing/evidence/browser-release-v0.3.12-2026-11-28/opened-logo.png), and [pasted clipboard image](../testing/evidence/browser-release-v0.3.12-2026-11-28/clipboard-paste.png).

## Limits and follow-up

- The Bridge menu behavior is verified on the exact tagged release. This does not mean Adobe Bridge integration exists; the entry stays disabled.
- Clipboard proof covers a permission-granted browser Clipboard API path with a PNG. Copy from arbitrary desktop applications, denied permissions, other browsers, native Windows/macOS/Linux clipboard bridges, text paste, and large/malformed payloads still need their own scenarios.
- Browser console showed one refused optional Cloudflare Insights beacon request and the known adapter, Canvas2D readback, and SwiftShader `ReadPixels` warnings. These were not application page errors; they remain visible in the captured session log.
- The v0.3.12 WASM shell still displays the old `Adobe Fireworks CS6 Edition` document title. That false product claim was removed from main by PR #75 after the v0.3.12 tag was cut; it is scheduled for the next patch release and must be verified on that deployed build.
- This is a bounded release check, not a sign-off of all menu actions, tools, native platforms, or complete Fireworks CS6 behavior.
