# Live App and Local Checkout Smoke Audit — 2026-12-29

## Target and setup

- URL: [GitHub Pages app](https://aliasfoxkde.github.io/FireCraft/app/)
- `BUILD-INFO.txt`: FireCraft `0.4.9`, source `3fafbbbf84965d73a289e527178feb78ea06e553`.
- Browser: Chromium through the Playwright CLI at 1440×900. The page rendered the editor shell and blank 1920×1080 document. Console: zero errors, six warnings (no available adapter, one Canvas2D readback advisory, four WebGL readback-stall warnings).
- The Windows desktop build was unavailable. This is a v0.4.9 live smoke of the merged #424–#437 surface, not build-matched validation of a v0.4.10 package.

The requested PR range is merged: #424 dynamic Chars sizing; #425 site/docs; #426 toolbar/chrome; #427 Align popup and glyph count; #428 Properties polish; #429 color picker; #430 CSS panel and SVG download; #431 9-Slice and img2svg; #432 swatches; #433 document preview and toolbar tear-off; #434 zero-ratchet Extensions card sizing; #435 Smart Shapes; #436 Escape/percentage fields; #437 Image Upscaler, Application Bridge, File Info, and movable dialogs.

## Visual evidence

- [Initial 1440×900 app view](visual/live-smoke-v0.4.9-2026-12-29.png): shell and canvas render, no visible startup error, dock tabs and toolbars fit in the initial docked state.
- [Detached toolbar state](visual/pwa-detached-toolbar-clipping-2026-12-29.png): after dragging the Main Toolbar grip into the workspace, the floating toolbar extends beyond the right viewport edge. Its right-side controls and Dock affordance are clipped.

## Results and reproducible steps

| Surface | Result | Repro / next check |
|---|---|---|
| Properties / Symbol Properties tab height creep | Not established in this run. The initial dock is visible, but repeated tab switching was not confirmed from this canvas-only accessibility snapshot. | At 1440×900, select Properties → Symbol Properties → Properties 20 times. Compare the bottom dock top edge and content height after each switch; a monotonic movement is a failure. Capture the first and final view at the same viewport. |
| `Chars` missing `≡` group menu | Not established in this run. Prior handoff identifies `app/src/panels/mod.rs` tab-bar menu wiring as the source area. | Open Window → Chars, inspect the Chars group header for `≡`, then open a second panel group and compare. Missing menu should be reported with exact group creation path and screenshot. |
| Extensions card gap | Not established in this run. PR #434 describes zero-ratchet card sizing; the Extensions cards were not opened for this smoke. | Open the Extensions panel, capture the full card stack, and check whether top/bottom padding or inter-card gaps grow after resize and tab switches. Repeat at 1024×640 and 1440×900. |
| Movable dialogs | Not established in this run. | Open a movable dialog from Commands, drag its title bar by a known offset, and verify it remains at the new position after one redraw and after resizing the browser viewport. |
| Image Upscaler | Not functionally exercised. Source exposes 2×/4× processing and a 4096 px per-side output cap. | Import/select a bitmap, open Commands → Image Upscaler & Detail Restore, run 2× and 4× separately, and verify output dimensions plus Undo. Use a 1024×1024 source for uncapped 2048×2048 and 4096×4096 results. |
| Application Bridge MVP | Not functionally exercised. | Open Window → Application Bridge, confirm the dialog moves, then send one supported bridge message from a same-origin host and verify the visible queue/acknowledgement. No external host integration was available in this run. |
| Smart Shapes | Not functionally exercised. | Create Gear, Spiral, Pie, and Pinwheel; drag each exposed handle and verify geometry changes without losing selection or producing a console error. |
| 9-Slice scaling | Not functionally exercised. | Select a bitmap or supported vector, set all four insets, activate the 9-Slice tool, scale in both axes, and inspect corner preservation and Undo. Use a fixed source asset and screenshot before/after. |
| Detached Main Toolbar clipping in PWA | **Failure reproduced.** | At 1440×900, grab the Main Toolbar grip at the left edge of the top toolbar, drag it into the center of the canvas, and release. The detached bar is wider than the viewport and clipped at the right edge. It is visible in the evidence screenshot linked above. This is a browser viewport repro; no narrower zoom or window workaround was used. |

Because egui’s app surface is exposed to the accessibility tree as a canvas, Playwright’s text snapshot yielded only the canvas and one textbox. Coordinate-based interaction was used for the toolbar repro. The remaining rows are marked not established, not passed.

## Local worktree and dirty-checkout diff report

The host path used for this audit is Linux. The requested Windows roots and worktrees are unavailable, and there are no local/remotes for the named `fix/css-copy-gradients` branch in this checkout. The existing inventory at [BRANCH-AND-WORKTREE-AUDIT-2026-12-29.md](BRANCH-AND-WORKTREE-AUDIT-2026-12-29.md) gives the known file counts and proposed review priorities, but does not include the actual working-tree hunks. Therefore this receipt does not invent a keep/discard verdict:

| Checkout | Inventory visible from repository handoff | Hunk verdict |
|---|---|---|
| `C:\Repos\FireCraft` / `fix/css-copy-gradients` | Six modified source files: `app/src/app/find_replace.rs`, `app/src/canvas.rs`, `app/src/dialogs/find_replace.rs`, `app/src/doc/effects.rs`, `app/src/formats.rs`, `app/src/panels/properties.rs`; +384/−30 reported, plus untracked `assets/screenshots/`. | Not inspectable from this host. Keep/discard each hunk only after comparing with `origin/main`; source-level uniqueness is unknown. |
| `C:\Repos\FireCraft-wt-audit` / `audit/handoff-2026-12-10` | One modified archived planning document. | Not inspectable. The prior inventory suggests checking whether its content is already superseded, but no safe-discard claim is made. |
| `C:\Repos\FireCraft-wt-polish2` / `docs/release-v048-notes` | `Cargo.lock` and `app/Cargo.lock` modified. | Not inspectable. Lockfile hunks need dependency/manifest comparison; do not discard from the summary alone. |
| `C:\Repos\FireCraft-wt-textures-tools` / `fix/edit-stroke-and-narrow-properties` | `app/src/panels/properties.rs` modified. | Not inspectable. Review color-picker/filter-border changes against main before deciding. |

No checkout was modified or removed. A hunk-level report requires mounting those specific worktrees or supplying `git diff origin/main` output from each one.
