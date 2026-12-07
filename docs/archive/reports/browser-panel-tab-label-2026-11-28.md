# Right dock tab label clipping — browser and regression receipt — 2026-11-28

## Reproduction and root cause

The published v0.3.10 release screenshot at 1360×860 showed the final tab in the lower right group clipped as `Shape Pro`. That group has five tabs in a roughly 286px dock column; each tab receives about 40px of text space. `PanelId::AutoShapeProps.short_tab()` returned a 57.9px `Shape Props` label, so the renderer clipped the label at the tab boundary.

## Change

- Shortened the grouped tab label to `Props`; the active tab body still uses the full panel title.
- Added the full panel title as a hover tooltip to every right-dock tab.
- Added `auto_shape_properties_short_tab_fits_the_default_right_dock`, which measures the rendered label and fails above the 40px tab-label budget.

The regression failed before the fix with `57.9px wide; default dock only allocates about 40px`. It passed after the change. Exact follow-up source commit: `a5e3f76f8415f9c173456da9cb7e9f208035105e` (tree `b735073aa31f4ecb25ded2007927f13863b8a6e9`).

## Browser validation

- Built the local optimized WASM bundle with Rust `1.100.0` and wasm-bindgen `0.2.130`; `firecraft_bg.wasm` SHA-256 is `ecb2008c4a1096e96b2dfb16777cbc9cd5325b9160280c81b24c23b56f8ebd5f`.
- Served that bundle locally and used headed Chromium 154 under Fedora Xvfb at 1360×860.
- The final label rendered as `Props` without clipping. Hovering it displayed the full `Auto Shape Properties` tooltip. The page produced no JavaScript `pageerror` exceptions.
- Before/after screenshots: [release label before fix](../testing/evidence/panel-tab-label-fix-2026-11-28/before-clipped-label.png), [fixed label](../testing/evidence/panel-tab-label-fix-2026-11-28/after-label-fix.png), [full-name hover tooltip](../testing/evidence/panel-tab-label-fix-2026-11-28/hover-full-panel-name.png).

## Validation limits

- Focused regression passed after demonstrating the red failure; strict Clippy (`--all-targets --quiet -- -D warnings`) and formatting passed.
- Full post-fix suite passed through managed harness job `bee3f2df-687d-4ce4-8ed1-6a3bfa444a9a`: 230 unit tests passed, one existing timing test ignored, and 12 CLI, 5 hygiene, and 10 MCP tests passed. The exact application source commit was checked out in a disposable local copy under the harness-allowed `/home/...` workspace. Because that path is nested beneath another Cargo workspace, an empty `[workspace]` table was appended only to the disposable copy's `app/Cargo.toml`; the FireCraft source, tests, and `Cargo.lock` were unchanged. Two earlier runner attempts against the NAS worktree failed before compilation with `EROFS` creating Cargo's build lock; they were not test failures.
- The screenshots validate only the tested default right-dock group at 1360×860. Narrower custom/floating docks and native Windows/macOS acceptance remain unverified.
