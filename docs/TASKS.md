# FireCraft Live Task Ledger

All active work is broken into atomic tasks in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md).

## Active Waves

### Wave A — P0 Shell, Fonts, Dialogs, Menus & Shortcuts (`fix/p0-fonts-dialogs-menus-shortcuts` — merged PR #237)
- [x] **AT-01** — Fix `FontCatalog::sync_to_egui` wiping `FireCraft Phosphor` icon font + wire real `font_family`/`bold`/`italic` rendering (`app/src/fonts.rs`, `canvas.rs`)
- [x] **AT-02** — Fix modal draft/Cancel reverts (`CustomTheme`, `AISettings`, `CanvasSize`, `HTMLSetup`, `PageSetup`), remove duplicate File Browser format combo, fix `.fw.png` stem stripping, fix global `Escape` handling (`app/src/dialogs/`, `layout.rs`)
- [x] **AT-03** — Fix broken menu/context-menu handlers (`Close All`, `Save All`, `Revert`, `Select Similar`, `Align Selection`, `Rotate Canvas/Selection`, `Brightness/Contrast`, `Window` toggle + 10 panel hotkeys, `CS6 Dual-Column` preset, `Ctrl+Shift+C`, `Ctrl+Shift+P`, `Ctrl+D` collision, Slice/Hotspot behaviors)

### Wave B — P0 Tools, Properties, Layers, Styles, Chrome & Canvas (`fix/wave-b-at04-to-at07`)
- [x] **AT-04** — Fix Left Tools rail (`compact < 58`, Fill/Stroke color picker popovers, Web 1-col stack, flyout clamp, `Pencil` pixel stamping, Retouch undo)
- [x] **AT-05** — Fix Properties Inspector (Document brush vertical wrap, `ScrollArea::both`, `bottom_height = 168`, `push_undo` on edits, `selected_extra_layers` multi-select, Aspect Lock, `Line::set_bounds`, Blend Mode row, Hotspot Shape)
- [x] **AT-06** — Fix Layers, States, Behaviors & Styles (remove double `ScrollArea`, CS6 columns + Lock + `push_undo`/`sync_state()`, Web Layer protection, per-Slice `behaviors`, Styles thumbnail/apply/save)
- [x] **AT-07** — Fix Panel Chrome & Canvas (`panel_collapsible` chevron/tab truncation, right-dock clipping, splitter double-click, `2-Up`/`4-Up` hit-test, inline text click-outside, Slice/Hotspot badge, Knife vector-only)

### Wave C — P1 Missing CS6 Dialogs, Full Live Effects & Per-Feature Visual Audit
- [x] **AT-08** — Implement `Image Size…`, `Preferences…` (`Ctrl+U`), `Image Preview…` (`Ctrl+Shift+X`), `Keyboard Shortcuts…`, and real `Behaviors` HTML export
- [x] **AT-09** — Implement `InnerShadow`, `InnerGlow`, `GaussianBlur`, `ColorAdjust`, shape-masked `Bevel`, and `blend_mode` compositing in `canvas.rs` + `formats/`
- [ ] **AT-10** — Execute genuine per-feature functional + visual screenshot audit for all 99 features in `docs/planning/v1-quality-program/`

## Hill Climb 2026-12-12 (`climb/full-feature-audit-2026-12-12`)

- [x] **HC-01** Aegis baseline portability: normalize scanned and baselined paths to `/` so the Windows-blessed `.aegis-baseline.tsv` covers a Linux scan (`xtask/src/aegis.rs`), and reconcile the baseline entries after the `doc.rs` → `doc/` module split. `cargo run -p xtask -- aegis` green.
- [x] **HC-02** Rebind `Ctrl+D` to Deselect and `Ctrl+Alt+D` to Duplicate (CS6); the two menu rows no longer advertise the same chord (`app/src/layout/shortcuts.rs`, `app/src/menus.rs`).
- [x] **HC-03** Wire every shortcut a menu advertised but nothing bound: `Ctrl+Alt+T` Trim Canvas, `Ctrl+9` / `Ctrl+7` rotate CW/CCW, `Ctrl+Alt+Shift+D` Feather, `Ctrl+Alt+Shift+I` Invert, `Ctrl+Alt+Shift+G` Snap to Grid, `Ctrl+Alt+Shift+V` Paste Attributes, `F12` Preview in Browser, `Shift+F7` Check Spelling, `Ctrl+Shift+P` Convert to Path, `Ctrl+3/4/6/8` zoom, `Ctrl+Alt+0` Fit Selection, `Ctrl+Shift+L` Show All, `Ctrl+F8` / `Ctrl+Shift+F8` insert symbol/button. Corrected the `Ctrl+L` → `Ctrl+Alt+L` (Lock) and `Ctrl+Alt+E` → `Ctrl+E` (Flatten) labels.
- [x] **HC-04** Canvas verbs: `Fit Canvas` only expands and keeps objects in place; `Trim Canvas` crops to the object bounding box and offsets content to the origin. Both previously ran the same handler (`app/src/app.rs`).
- [x] **HC-05** Filters ▸ Shadow and Glow gains an Inner Glow entry for the already-rendered `LiveEffect::Glow { inner: true }`.
- [x] **HC-06** The Properties multi-selection count includes objects selected on extra layers (`app/src/panels/properties.rs`).
- [x] **HC-07** Check Spelling reports the documented missing spelling engine instead of claiming objects were "verified" (`app/src/app/edit.rs`), matching the canonical shell.
- [x] **HC-08** AT-10 functional evidence for 79 feature ids (60 harness tests in `app/src/harness_tests/at10.rs`, plus `formats/tests.rs` for PSD): TOOL-SELECT, TOOL-SUBSELECT, TOOL-SCALE, TOOL-MARQUEE, TOOL-OVALMARQUEE, TOOL-LASSO, TOOL-WAND, TOOL-CROP, TOOL-HAND, TOOL-ZOOM, TOOL-FIT, TOOL-BRUSH, TOOL-PENCIL, TOOL-ERASER, TOOL-BLUR, TOOL-SHARPEN, TOOL-STAMP, TOOL-DODGE, TOOL-BURN, TOOL-REPLACECOLOR, TOOL-REDEYE, TOOL-LINE, TOOL-RECTANGLE, TOOL-ROUNDEDRECT, TOOL-ELLIPSE, TOOL-POLYGON, TOOL-STAR, TOOL-TEXT, TOOL-SLICE, TOOL-HOTSPOT, TOOL-KNIFE, TOOL-PICKER, TOOL-FILL, TOOL-GRADIENT, TOOL-FREEFORM, PANEL-HISTORY, PANEL-OPTIMIZE, PANEL-ALIGN, PANEL-LAYERS, PANEL-PAGES, PANEL-STATES, PANEL-AUTOSHAPES, PANEL-DOCUMENTLIBRARY, PANEL-STYLES, PANEL-URL, PANEL-BEHAVIORS, PANEL-SPECIALCHARS, PANEL-CSSPROPERTIES, PANEL-COMMONLIBRARY, PANEL-PATH, DIALOG-COMMAND_PALETTE_DIALOG, DIALOG-SAVED_COMMANDS_DIALOG, DIALOG-CUSTOM_THEME_DIALOG, DIALOG-NEW_DOCUMENT_DIALOG, DIALOG-HTML_SETUP_DIALOG, DIALOG-UNSAVED_CHANGES_DIALOG, DIALOG-PAGE_SETUP_DIALOG, DIALOG-QUIT_CONFIRM_DIALOG, DIALOG-CANVAS_SIZE_DIALOG, MENU-FILE, MENU-EDIT, MENU-VIEW, MENU-SELECT, MENU-MODIFY, MENU-TEXT, MENU-FILTERS, MENU-HELP, MENU-COMMANDS, MENU-WINDOW, FORMAT-PNG, FORMAT-JPEG, FORMAT-GIF, FORMAT-WEBP, FORMAT-TIFF, FORMAT-BMP, FORMAT-ICO, FORMAT-SVG, FORMAT-HTML, FORMAT-PSD. Visual screenshot evidence is still pending for every feature, so no receipt is marked PASS.
- [x] **HC-09** Parity row correction: the Group inspector already offers enter-group by clicking a member row; the table said it did not (`docs/CS6-PARITY.md`, `crates/app/src/shell/panels.rs::group_properties`).
- Verification: `cargo test --manifest-path app/Cargo.toml` → 363 unit + 27 integration tests passed, 1 ignored; `cargo test -p app` (232 unit tests plus every integration suite) for the shell parity work; fmt and clippy clean in both trees; `cargo run -p xtask -- ci` green on the branch before the later app/shell changes (those were re-checked with their package suites).
- [x] **HC-10** Parity: File ▸ Preview ▸ Set Primary/Secondary Browser now picks a browser command through the platform file dialog, persists both choices in the shell layout, and Preview launches the configured browser (secondary → primary → system handler). The CS6 parity row flips to yes with a layout-roundtrip test (`crates/app/src/shell/{mod,file_operations,menus}.rs`).
- [x] **HC-11** AT-10 visual evidence slice: nine native captures (workspace, open menu, find/replace, floating tools, file dialog, iconic flyout, demo canvas, About, splash) at 1200×740 under Xvfb/llvmpipe, summarized in [`planning/v1-quality-program/AT10-VISUAL-EVIDENCE.md`](planning/v1-quality-program/AT10-VISUAL-EVIDENCE.md) with a committed contact sheet; full-size captures stay in the untracked `capture/` scratch area.
- [x] **HC-12** Parity: the Info panel shows zoom, cursor x/y and the composed color under the cursor as a hex swatch, sampling a CPU copy of the cached raster guarded by texture id; the Info row is marked implemented (`crates/app/src/shell/{panels,canvas_ui,mod}.rs`).
- [x] **HC-13** Parity: the document inspector shows page and zoom readouts, and the "Nothing selected" and Group rows are marked implemented (enter-group exists) (`crates/app/src/shell/panels.rs`, `docs/CS6-PARITY.md`).
- [x] **HC-14** Parity: multiple selected objects can be moved and scaled together from the inspector's union X/Y/W/H fields (`object.setBounds` over every id), with a native shell test; the summary row records the remaining per-type field gap (`crates/app/src/shell/panels.rs`, `docs/CS6-PARITY.md`).
- [x] **HC-15** Native-feature clippy cleanup: derived `Default` for `HtmlExportStyle`, reworded a doc field, aliased the Web panel row tuple, dropped a redundant local and a needless borrow. `cargo clippy -p app --all-targets --features native -- -D warnings` is now clean (`crates/app/src/shell/{dialogs,panels,mod}.rs`).
- Remaining AT-10 (20 ids): TOOL-SUBSELECT has node-operation coverage but not the pointer hit path; PANEL-INFO is visual-only; PANEL-COLORPALETTE, PANEL-COLORMIXER, PANEL-SWATCHES and PANEL-AUTOSHAPEPROPS are widget interactions with no non-UI entry point; PANEL-IMAGEEDITING is exercised through its filter tools; DIALOG-ABOUT, DIALOG-STARTUP_SPLASH, DIALOG-WELCOME_OVERLAY, DIALOG-AI_CHAT, DIALOG-AI_SETTINGS and DIALOG-UPDATE need visual-only or network/model harnesses; FORMAT-AVIF and FORMAT-HEIC need approved codecs, FORMAT-AI is proprietary; CHROME-* are visual-only. The visual half of AT-10 needs a UI snapshot mechanism the repository does not have yet (`panels.rs` records `egui_kittest` as future work).
- [x] **HC-16** Parity: symbol instances now carry their own `EFLv` effect spine end to end — model, fwmap reader/writer, `filter.*` accessors, compose rendering and the shell inspector. Verified by the full-spine fwmap roundtrip (the fixture instance now carries a drop-shadow effect) and a compose test where invert(red) renders cyan through an instance.
- Remaining elsewhere: the other parity partial/missing rows and CT-40/41/43–51 in the consolidation ledger.

## Open GitHub Issues (Tracked)
- `#31`, `#50`–`#53`, `#59`–`#64`, `#80`, `#95`, `#96`, `#126` (cross-platform packaging/DMG/Flatpak/AVIF/CI throughput).


## Proposed Architecture Program (Draft)
- [ ] **Two-tree editor consolidation and official integrations** — proposed branch plan only; not yet merged or approved for destructive implementation. See [audit](audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md), [plan](planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md), [atomic tasks](tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md) and [agent handoff](history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md).
- The plan includes mandatory API/SDK/CLI/MCP parity, explicit opt-in local API, remote OAuth/OIDC authorization and contract tests. Current Wave C task AT-10 remains separately open.
