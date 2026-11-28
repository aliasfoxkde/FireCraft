# Browser image clipboard paste — current branch

## Environment and result

- Source code: `f2fd702` (the following `72e2711` commit changes documentation only).
- Build: optimized local WASM release; served from `127.0.0.1:8772`.
- Browser: Chromium 154, headed under Xvfb, 1360×860, device scale factor 1.
- Permissions: `clipboard-read` and `clipboard-write` granted for the local test origin.
- Input image: the repository's actual 14,007-byte `app/favicon.png`, written as `image/png` through
  `navigator.clipboard.write` and pasted with a real `Control+V` keyboard event.
- Result: the paste event exposed one `Files` item; FireCraft created and selected a 128×128 Bitmap
  named “Pasted Bitmap”; no browser page or console errors occurred.

![The pasted 128×128 bitmap is selected on the canvas](evidence/clipboard-current-head-2026-11-28/pasted-image.png)

Repeatable driver: `output/playwright/hill-climb-2026-11-28/path-workflow/clipboard-current-f2fd702.mjs`.

## What this does not verify

This proves the browser Clipboard API PNG path with granted permission on local Chromium. Native OS
clipboard on Windows/macOS/Linux, clipboard permission denial, other browsers/origins, copied image
content from arbitrary applications, external text variants, malformed/large payloads, and detached
window focus remain separate checks. The Cloudflare deployment is not this local build.
