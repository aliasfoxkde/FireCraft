# Local browser verification — 2026-12-31

The standalone app was built from the `work/extensions-marketplace-settings-2026-12-30` worktree with the WASM target and served from a temporary local HTTP directory. Chromium ran at 1360×860.

- `defaults-tab.png`: Preferences → Defaults shows the starter presets and canvas defaults.
- `extensions-panel.png`: Extensions panel shows the active count and global controls.
- `marketplace.png`: Marketplace shows source/maturity filters, categories, featured content and extension cards.
- `version-switcher.png`: Version menu shows v0.4.10 as the current stable release and v0.4.9 as the previous version.
- `update-dialog.png`: Check for Updates reports v0.4.10 as current and the latest GitHub Release as v0.4.10.

The v0.4.10 menu action navigated to the live GitHub Pages app root. Its installed historical path was checked independently: `/app/versions/v0.4.9/` returned HTTP 200 and `/app/versions/v0.4.10/` returned HTTP 404, so the current stable entry intentionally routes to `/app/`.

The temporary local HTTP host did not contain `BUILD-INFO.txt`; its expected 404 appeared in the browser console and did not affect the update result, which read the GitHub release API successfully.
