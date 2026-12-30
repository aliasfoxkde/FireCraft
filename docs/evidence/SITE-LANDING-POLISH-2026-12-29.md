# Marketing Landing Page Polish — 2026-12-29

## Source

- Exact source: `dad4c0f35fffb268ecab1997caac30f878088e1f`
- Branch: `work/systematic-enhancements-2026-12-28`
- PR: <https://github.com/aliasfoxkde/FireCraft/pull/419>

## Changes

- Removed a zero-offset blue halo from the hero status indicator.
- Removed the 11px route eyebrow; the route heading now carries the section on its own, consistent with the site design direction.
- Raised hero frame metadata and format labels to 12px. `site/DESIGN.md` records the compact embedded-art annotation exception to its general 14px metadata size.
- Replaced the phone breakpoint's fixed 260px hero-art height with content-driven height and a 260px minimum, preventing the preview frame from overlapping the headline when format labels wrap.

## Verification

- Marketing validation commands from `deploy-site.yml` passed.
- `node --test tests/site-release-loader.test.mjs`: 7 passed.
- Docs link checker passed for 615 Markdown files.
- `git diff --check` passed.
- Impeccable detector no longer reports `dark-glow`, `tiny-text`, or `undersized-ui-text` on `site/index.html`. It still reports 17 existing `icon-tile-stack` patterns; these were not among the eight current stop-hook findings and were not suppressed.
- Impeccable screenshots regenerated at 1440×900 and 390×844. The mobile hero preview and headline no longer overlap.

This visual pass does not close the remaining mobile PWA, accessibility, performance, physical-device, or exact-head CI acceptance gates.
