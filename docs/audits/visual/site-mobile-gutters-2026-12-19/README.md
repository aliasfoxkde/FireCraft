# Mobile section gutter verification

- Source commit: `e3ee66c` (site CSS unchanged by this evidence commit)
- Browser: Firefox through `scripts/firecraft-browser` / agent-browser
- Viewport: 390 × 844 CSS pixels
- Theme: light
- Capture date: 2026-12-19
- Purpose: verify that mobile feature and community section content retains
  18px horizontal gutters inside full-width section backgrounds.

| Screenshot | SHA-256 |
|---|---|
| `features-light-390x844.png` | `77393e7ecd2008ef7141dc7d976602e6bd496193059b9af4e197421d35e5b4e9` |
| `community-light-390x844.png` | `57d7ba7bcb413558455859d2d4cfd87ff2b7e955610955937977fd2856ea77f9` |

Both captures were visually reviewed. The section backgrounds remain full
width, while cards, text and actions sit inside the intended 18px mobile
content gutter. This is visual verification of the layout only; it is not a
WCAG conformance claim.
