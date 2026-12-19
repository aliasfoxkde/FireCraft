# Native component catalog — 2026-12-19

## Scope

The developer review state composes existing shared egui components without changing their source: dialog header, primary action button, keyboard-aware dialog action bar, and collapsible panel/tab chrome. Sample button and tab handlers use local catalog state only. A dark/light theme switch is available. Open it with `--state component-catalog-dark` or `--state component-catalog-light`.

This is the first slice, not a complete inventory. Menus, tool rail states, property controls, full dialog layouts, disabled/focus/hover comparisons, WASM rendering, and keyboard/screen-reader interaction review remain open. The catalog is available through the native developer startup state only.

## Evidence

- Source commit: `5c24668331f2d0e48a73407a8270f6b4f671e90c`
- Capture commands:
  - `scripts/gui-shot.sh docs/audits/visual/component-catalog-2026-12-19/catalog-dark.png 1280x800 -- --state component-catalog-dark`
  - `scripts/gui-shot.sh docs/audits/visual/component-catalog-2026-12-19/catalog-light.png 1280x800 -- --state component-catalog-light`
- Capture method: native Linux app under Xvfb with software OpenGL; app screenshot API.
- Dimensions: 1280×800 for both images.
- Visual review: both themes show the full dialog examples, actions, panel tabs, and sample content without clipping.
- Focused check: `host-build-lease -- cargo test --offline --manifest-path app/Cargo.toml component_catalog::tests::shared_component_catalog_renders_in_both_themes` — 1 passed.
- Input-driven activation was not manually exercised in this capture pass.
- Other checks: `cargo fmt --manifest-path app/Cargo.toml -- --check`, `bash -n scripts/gui-suite.sh`, and `git diff --check` passed.

| Image | SHA-256 |
|---|---|
| [Dark](catalog-dark.png) | `1e7e213ace934e70b59f8964da3d5cc8823a060e7bccbad7e5cbaa9130b24344` |
| [Light](catalog-light.png) | `e4c82e9b767d1a78167b1c15fcd0925ba5f63bb07328d0d8a5b2ad7631d17d36` |

The screenshots are build-matched to the listed source commit. No WASM or non-Linux visual check was run for this slice.
