# FireCraft Marketing Site Design

This is the visual reference for the marketing website under `site/`. The editor's compact workspace system remains documented in [`docs/DESIGN.md`](../docs/DESIGN.md); do not use its graphite panels, 2px corner radius, or 11–15px control scale as website tokens.

The site keeps FireCraft's dark graphite and amber identity, with an optional warm light theme. `site/styles.css` is the implementation source for these values.

## Color tokens

| Role | Dark theme | Light theme |
|---|---|---|
| Page background | `#0F1117` | `#F8F6F3` |
| Secondary background | `#171A22` | `#EFECE7` |
| Panel surface | `#1E222D` | `#FFFFFF` |
| Divider | `#2D3240` | `#D7D2C9` |
| Primary text | `#F5F3EF` | `#1A1C20` |
| Muted text | `#9CA0AB` | `#535862` |
| FireCraft orange | `#FF8B24` | `#FF8B24` |
| Warm amber | `#F4B45C` | `#F4A64D` |

Use the solid orange and amber values for brand emphasis. Keep body copy on the theme's primary or muted text roles. Do not use gradients on text.

## Typography

- Family: DM Sans, weights 400, 500, and 700, with the system sans stack as the loading fallback.
- Body copy: 16px with 1.6 line height.
- Hero heading: `clamp(52px, 7vw, 82px)`, 700 weight, 0.95 line height, and `-0.025em` tracking.
- Hero description: 18px with 1.8 line height.
- Hero metadata, feature callouts, and theme control: 14px minimum. Compact monospace annotations inside the editor artwork may use 12px when they remain readable at the shipped mobile size.
- Actions: 14px bold.

Keep headings self-contained. Do not add an eyebrow or kicker above them. Decorative uppercase microcopy does not replace a useful heading or product explanation.

## Layout and components

- Main content maximum width: 1400px; desktop outer gutter: 24px.
- Section vertical padding: 100px; top navigation height: 72px.
- Hero: two-column copy and mark at wide widths, with responsive stacking on narrow screens.
- Buttons use an 8px radius and a clear border or solid accent surface. The primary action uses the FireCraft orange treatment.
- Artwork callouts use solid dark surfaces and readable labels. Keep their surface visually flat; do not add a large blurred shadow or decorative backdrop blur.
- The flame mark and thin elliptical orbital lines carry the hero artwork. Keep the surrounding lighting subtle and neutral.
- Dark and warm light themes must both preserve text contrast and avoid clipping at mobile widths.

## Review evidence

The 2026-12-19 desktop and mobile screenshots are retained in `docs/audits/visual/site-hero-2026-12-19/`. They record the hero in the light theme at 1280×800 and 390×844 and in the dark theme at 1280×800.
