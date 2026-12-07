# FireCraft UI follow-up verification — 2026-11-28

This receipt records the limited changes made after the user reported inconsistent product
identity, a crowded Tools widget, inconsistent Open/Import/Export windows, and broken clipboard,
path, and menu behavior. It distinguishes verified interactions from work that remains open.

## Source and build under review

- Repository: `FireCraft-CraftAnything-Experiment`
- Branch: `fix/product-copy-claims`
- Base commit before this follow-up: `997e44828df739a7ad08190807f13d9daa60233c`
- The screenshots and WASM repro below came from the then-uncommitted working tree. They are not a
  tagged release and do not establish that a published artifact contains these changes.

## Verified in this follow-up

### Product identity

Current app UI and CLI strings were changed to **FireCraft** and the requested tagline
“Open Source Raster and Vector Graphics Editor”. Regression tests cover shared product copy and CLI
help. Historical docs may retain old names when describing the old defect.

### Tools palette and layout

Pencil, Color Picker, Paint Bucket, and Gradient are separate visible tools. Expanded rail width is
76px, the footer keeps color wells and actions together in one compact row, and the detached
in-workspace palette wraps its content instead of filling the viewport. Added UI/layout tests cover
direct tool visibility, footer reachability at narrow widths, and floating content sizing.

Native Linux screenshots captured at 960×640, 1360×860, and the in-workspace floating state:

- `evidence/fireworks-ui-followup-2026-11-28/tools-compact.png`
- `evidence/fireworks-ui-followup-2026-11-28/tools-wide.png`
- `evidence/fireworks-ui-followup-2026-11-28/tools-floating.png`

These screenshots show the in-app palette. They do **not** prove that a panel can leave the main
application window. That desktop OS-level detachment remains open (TASK 53.8).

### Shared file browser sizing

Open, Import, Save, and Export use the same file-browser shell. A regression test first demonstrated
that Import widened the window by 4.8px; fixed-size operation labels/actions and responsive width
constraints make the shell width equal across the four modes. The regression now passes. Captured
native Linux Open view:

- `evidence/fireworks-ui-followup-2026-11-28/file-browser.png`

The screenshot and sizing test do not validate every mode's controls or operating-system picker
behavior. Those acceptance checks remain open.

### Browser image clipboard

Built release WASM from the working tree, served it locally, then drove headed Chromium 154 under
Xvfb at 1360×860. The browser Clipboard API supplied a 14,007-byte image. Ctrl+V delivered a
one-file `Files` paste event, FireCraft inserted and selected a visible `Pasted Bitmap (128×128)`,
and Chromium reported no page errors. Before/after screenshots and the repro script are retained at:

- `output/playwright/hill-climb-2026-11-28/followup-working-tree/clipboard-current-before.png`
- `output/playwright/hill-climb-2026-11-28/followup-working-tree/clipboard-current-after.png`
- `output/playwright/hill-climb-2026-11-28/followup-working-tree/clipboard-repro.mjs`

This proves browser Clipboard API image paste with granted permission only. Native desktop clipboard,
Windows 11, copied images from arbitrary applications, text paste, focused inputs, and floating-canvas
focus are not validated. The native X11 attempt did not produce usable evidence. TASK 53.3 remains
open.

## Commands and results recorded for this working tree

- `cargo test --manifest-path app/Cargo.toml`: 266 passed, 0 failed, 1 ignored (unit, CLI, hygiene,
  MCP suites combined).
- `cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings`: passed.
- `cargo fmt --manifest-path app/Cargo.toml --all -- --check`: passed.
- `cargo build --manifest-path app/Cargo.toml --release --target wasm32-unknown-unknown`: passed.
- `scripts/check-docs.sh`: passed before this receipt was added; rerun after the receipt edit.
- `scripts/module-size.sh`: no file exceeded its hard budget; existing advisory warnings remain.
- `git diff --check`: passed before this receipt was added; rerun after the receipt edit.

These are local results for the working tree, not hosted exact-head CI results.

## Still open; do not claim product sign-off

- TASK 53.3: native/system clipboard and platform/focus matrix.
- TASK 53.4: usable Pen/Subselection/Bezier model and full vector-operation matrix. Existing simple
  snapped polygon workflow is not Fireworks-grade path editing; FireCraft's path model has no curve
  handles.
- TASK 53.6: Text menu/type controls and complete menu behavior matrix. A captured Text menu is
  `output/playwright/hill-climb-2026-11-28/followup-working-tree/text-menu.png`; it shows the
  limited current menu rather than full character controls.
- TASK 53.7: control-to-model/render/export/undo matrix for Properties.
- TASK 53.8: true OS-level detached panels.
- TASK 53.9: responsive/right-dock and high-DPI input matrix.
- Windows 11 GUI acceptance, exact-head hosted CI, branch/PR cleanup, release and deployment of
  this uncommitted source are not established by this receipt.

The Adobe reference comparison and the source-model limitation are documented in
[`FIREWORKS-REFERENCE-GAP-AUDIT-2026-11-28.md`](../audits/FIREWORKS-REFERENCE-GAP-AUDIT-2026-11-28.md).
