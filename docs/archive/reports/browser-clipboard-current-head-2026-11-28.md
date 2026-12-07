# Browser Ctrl+V image paste — PR #77 candidate

## Exact candidate and result

- Source head: `67c44c343ff5380be2c1a05d9c79e75e35a30015`.
- WASM: optimized local build with the repository's `wasm-bindgen 0.2.130`; served from
  `app/target/review-wasm` at `http://127.0.0.1:8772/`. `BUILD-INFO.txt` records the same source
  SHA.
- Browser: Chromium 154, headless browser session through CDP, 1360×860, device scale factor 1.
- Clipboard permissions: `clipboard-read` and `clipboard-write` granted for localhost.
- Input: the repository's actual 14,007-byte `app/favicon.png`, written as an `image/png` clipboard
  item through the browser Clipboard API. The test clicked the editor canvas and sent a real
  `Control+V` keyboard event.
- Browser `paste` event: one `Files` item. FireCraft visibly created and selected the 128×128
  “Pasted Bitmap” on the canvas. No page or console errors were recorded.

![Exact PR candidate with the pasted bitmap selected](../testing/evidence/clipboard-current-67c44c3/pasted-image.png)

## What this establishes

Ctrl+V image paste works in this specific optimized WASM build under Chromium 154 when the browser
grants clipboard access and the editor canvas has been clicked. This does not reproduce the user's
reported failure.

## Still open

Task 53.3 remains open. This run does not verify native Windows 11/macOS/Linux OS clipboards,
browser permission denial, other browsers/origins, copying from arbitrary applications, image/text
fallback precedence, malformed or large clipboard data, focused text inputs, or detached windows.
The hosted Cloudflare deployment is also a separate build and was not tested here.
