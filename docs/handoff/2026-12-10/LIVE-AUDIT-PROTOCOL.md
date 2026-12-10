# Live Audit Protocol (Phase H1)

URL: https://aliasfoxkde.github.io/FireCraft/app/ — UI is an egui `<canvas>`; use screenshots, coordinate clicks and keyboard. Use Playwright (`playwright.config.js` exists at repo root) or a browser agent.

## Setup
1. Fetch `https://aliasfoxkde.github.io/FireCraft/app/BUILD-INFO.txt`; record version and source SHA. Compare with `git rev-parse main`.
2. Open DevTools console + network; record every error/warning verbatim and any non-2xx request.
3. Viewports: 1280x800, 1920x1080, 420x800.
4. Output: `docs/handoff/2026-12-10/live-audit/FINDINGS.md` plus screenshots in `.../live-audit/shots/NN-slug.png`.

## Finding row format (one row per observation)
`ID | Section | Area | PASS/FAIL/PARTIAL/UNVERIFIED | Severity (blocker/major/minor/cosmetic) | Repro steps (numbered, exact) | Expected | Actual | Screenshot`

## Sections (all mandatory)
1. **Load**: time to interactive, console errors, failed requests, tab title, About dialog version, favicon.
2. **Menus**: open File, Edit, View, Select, Modify, Text, Commands, Filters, Window, Help. List every item; click each; record dead, greyed, or status-only items.
3. **Tools (36)**: for every tool in `features.json` family `tools`: select, perform the primary action on a 800x600 doc, confirm result visible, undo it.
4. **Panels (21)**: open each; interact with each control.
5. **Dialogs (15 + Image Size, Preferences, Shortcuts, Image Preview)**: open, edit, Cancel and Escape must revert; OK/Apply must commit.
6. **Formats (13)**: export each format; open the exported file externally; record failures (AVIF, HEIC, PSD, AI are likely partial).
7. **Live effects**: Drop Shadow, Inner Shadow, Glow, Inner Glow, Blur, Bevel, color adjust, blend modes — on a rectangle and on a bitmap.
8. **Views**: Original, Preview, 2-Up, 4-Up pointer accuracy and render parity.
9. **Shortcuts**: V M L W P T B E G Z H, Ctrl+N/O/S/Z/Y/C/V/A/D/U, Ctrl+Shift+Z/X/C/P, Ctrl+0/1/=/-, Tab, F2..F12 panel keys, F4.
10. **Visual**: missing glyph squares, clipped text, overlap, contrast, HiDPI blur, panel chrome.
11. **Mobile 420px**: usability, tap targets, panel access.
12. **Performance**: 4000x4000 doc; draw, zoom, pan; record frame stalls and memory.

Every FAIL becomes a task in `PLAN.md` Phase H3 (append, do not renumber existing IDs).
