# Marketing hero visual review — 2026-12-19

These screenshots show the marketing site from source commit `262d583b`. Firefox 159 with agent-browser 0.45.1 captured the local static site at its rendered viewport dimensions. The Impeccable `shot` command could not create a Chromium page on this host (`Target.createTarget`/broken pipe), so these captures use the already verified Firefox path.

| Capture | Viewport | State |
|---|---:|---|
| [Light desktop](light-desktop.png) | 1280×800 | Light theme, default hero |
| [Light mobile](light-mobile.png) | 390×844 | Light theme, narrow responsive hero |
| [Dark desktop](dark-desktop.png) | 1280×800 | Dark theme, default hero |

The review removed the decorative “CREATE WITHOUT LIMITS” kicker, raised hero metadata and callout text to 14px, raised the theme control to 14px, removed decorative Unicode marks from callouts, and removed the callouts' large shadow and backdrop blur. `site/DESIGN.md` now records the distinct website palette and type/layout rules alongside the editor design reference.

Validation on this source: the six Node site tests pass; the Markdown link check passes for 433 files; Aegis reports zero findings for `site/index.html` and `site/styles.css`; and the Impeccable detector reports zero findings for both files with the site-specific design reference loaded.
