# Marketing Site Accessibility Check — Limited Automated Subset

Status: **partial automated evidence only; no WCAG conformance claim.**

## Reproduction record

- Source: `6e6c2f0a59c84c83a90de372732fefa14ed6ade8` (`site/` served directly from this checkout).
- Browser: Chromium `154.0.8037.92`, Playwright already installed in the repository.
- Rule engine: axe-core `4.10.3`, SHA-256 `880970c081707360e64f34cea25ff91892f5bc95675b0776925b9709dd8a68bb`.
- Pages: `/index.html`, `/documentation/`, `/extensions.html`.
- States: widths 390px and 1280px, each with explicit light and dark theme preference: 12 page/state combinations.
- Rules: `autocomplete-valid` (1.3.5), `avoid-inline-spacing` (1.4.12), `css-orientation-lock` (1.3.4), `html-has-lang` (3.1.1), `meta-viewport` (1.4.4), `target-size` (2.5.8), and `valid-lang` (3.1.2).
- Result: zero violations and zero incomplete results for these selected rules across all 12 states.
- Firefox accessibility-tree smoke: at source `1cdc11d8`, the isolated `scripts/firecraft-browser` session opened `/index.html` and `/extensions.html`. Their heading names, including line-broken display headings, retained readable spaces (for example, “Design without boundaries.”). This is a browser-tree check, not a screen-reader test.

## Limits and follow-up

- This was a deliberately limited seven-rule axe run. It does not evaluate all WCAG A/AA/AAA criteria, the editor WASM surface, any native application controls, every interaction state, or assistive-technology behavior.
- The axe `color-contrast` rule did not return within the 15-second bounded run on the homepage. No result is inferred for WCAG 1.4.3 or 1.4.6. The existing 7:1 automated editor-theme test is separate and is not evidence for the marketing site.
- Full axe review, contrast measurements with a reliable bounded method, keyboard-only navigation, screen-reader announcements, text spacing, zoom/reflow, motion, link purpose, form/error behavior, and route interaction states remain open. Continue in the [WCAG criterion register](WCAG-2.2-ACCESSIBILITY-MATRIX.md).
- An earlier Chrome-backed `agent-browser a11y` call timed out with `EAGAIN` while the shared `/tmp` filesystem was full. After stopping the isolated browser process tree, 8.7 GB became available and the Firefox-backed wrapper's page-open/accessibility-tree commands completed. This correlation is operational evidence only; the full Chrome axe timeout is still unresolved.
- The structured run output is retained outside the repository at `/nas/Temp/firecraft-a11y-assets/site-axe-subset.json`; it is temporary machine output rather than a release artifact.
