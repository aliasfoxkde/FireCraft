# WCAG 2.2 AA audit - web surface

Date: 2026-12-14. Status: static audit only; a browser and assistive-technology
pass is still required before claiming conformance.

The follow-up criterion-level request inventory is in
[WCAG-REQUEST-MATRIX-2026-12-20.md](WCAG-REQUEST-MATRIX-2026-12-20.md). This
earlier static audit does not satisfy its browser, keyboard or screen-reader
evidence gates.

## Scope

- `app/index.html` (standalone wasm build)
- `web/index.html` (trunk build)
- `packaging/webos/host.html` (hosting shell)
- `docs/site/index.html`, `site/index.html` (documentation pages)

## Method

Static inspection of the HTML and CSS in the worktree, plus an automated scan for
`lang`, `<title>`, viewport meta and `<img alt>`. No browser session or screen
reader is available in this environment, so conformance is not claimed.

## Criteria checked

| Criterion | Result | Evidence |
|---|---|---|
| 1.1.1 Non-text content | Pass (static) | The canvas has `aria-label` and a readable fallback; images carry `alt` (scan found none missing). |
| 1.4.3 Contrast (minimum) | Pass (computed) | Body text `#f3f3f3` on `#282828` is about 13:1; the focus ring `#E8A33D` on the same background is about 6.8:1. |
| 2.1.1 Keyboard | Improved | The canvas is now `tabindex="0"` with `role="application"`, and the webOS iframe is titled. |
| 2.4.7 Focus visible | Pass | `:focus-visible` outlines are defined for the canvas. |
| 3.1.1 Language of page | Pass | `lang="en"` on every page (the webOS host was fixed today). |
| 4.1.2 Name, role, value | Improved | Canvas name/role set; the startup error region is `role="alert"` with `aria-live="assertive"`. |
| 4.1.3 Status messages | Pass (static) | Startup failures are announced through the alert region. |

## Fixes applied in this audit

- `packaging/webos/host.html`: added `lang="en"`, the viewport meta and a title on
  the iframe.
- `app/index.html` and `web/index.html`: the canvas is keyboard-focusable and
  declared as an application region.

## Still needed

- A real browser pass with NVDA, VoiceOver or Orca over the egui/accesskit tree.
- Keyboard traversal of every widget, zoom to 200%, reflow, reduced motion.
- Contrast of the full palette (dark and light themes), not just the page shell.
- The documentation pages (`docs/site`, `site`) were only scanned for the basic
  prerequisites, not audited.
