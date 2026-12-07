# FireCraft Live Task Ledger

All active work is broken into atomic tasks in [AUDIT-AND-ATOMIC-TASKS.md](AUDIT-AND-ATOMIC-TASKS.md).

## Active Waves

### Wave A — P0 Shell, Fonts, Dialogs, Menus & Shortcuts (`fix/p0-fonts-dialogs-menus-shortcuts`)
- [ ] **AT-01** — Fix `FontCatalog::sync_to_egui` wiping `FireCraft Phosphor` icon font + wire real `font_family`/`bold`/`italic` rendering (`app/src/fonts.rs`, `canvas.rs`)
- [ ] **AT-02** — Fix modal draft/Cancel reverts (`CustomTheme`, `AISettings`, `CanvasSize`, `HTMLSetup`, `PageSetup`), remove duplicate File Browser format combo, fix `.fw.png` stem stripping, fix global `Escape` handling (`app/src/dialogs/`, `layout.rs`)
- [ ] **AT-03** — Fix broken menu/context-menu handlers (`Close All`, `Save All`, `Revert`, `Select Similar`, `Align Selection`, `Rotate Canvas/Selection`, `Brightness/Contrast`, `Window` toggle + 10 panel hotkeys, `CS6 Dual-Column` preset, `Ctrl+Shift+C`, `Ctrl+Shift+P`, `Ctrl+D` collision, Slice/Hotspot behaviors)

### Wave B — P0 Tools, Properties, Layers, Styles, Chrome & Canvas (`fix/p0-tools-properties-layers-canvas`)
- [ ] **AT-04** — Fix Left Tools rail (`compact < 58`, Fill/Stroke color picker popovers, Web 1-col stack, flyout clamp, `Pencil` pixel stamping, Retouch undo + cursor radius)
- [ ] **AT-05** — Fix Properties Inspector (Document brush vertical wrap, `ScrollArea::both`, `bottom_height = 168`, `push_undo` on edits, `selected_extra_layers` multi-select, Aspect Lock, `Line::set_bounds`, Blend Mode row, Hotspot Shape/Color)
- [ ] **AT-06** — Fix Layers, States, Behaviors & Styles (remove double `ScrollArea`, CS6 columns + Lock + disclosure + drag-reorder + double-click rename, Web Layer protection, per-Slice `behaviors`, Styles thumbnail/apply/save/reset/import/export)
- [ ] **AT-07** — Fix Panel Chrome & Canvas (`panel_collapsible` chevron/tab truncation, right-dock clipping, splitter double-click, `2-Up`/`4-Up` hit-test, inline text click-outside, Slice/Hotspot badge, Knife vector-only, Subselect nodes)

### Wave C — P1 Missing CS6 Dialogs, Full Live Effects & Per-Feature Visual Audit
- [ ] **AT-08** — Implement `Image Size…`, `Preferences…` (`Ctrl+U`), `Image Preview…` (`Ctrl+Shift+X`), `Keyboard Shortcuts…`, and real `Behaviors` HTML export
- [ ] **AT-09** — Implement `InnerShadow`, `InnerGlow`, `GaussianBlur`, `ColorAdjust`, shape-masked `Bevel`, and `blend_mode` compositing in `canvas.rs` + `formats/`
- [ ] **AT-10** — Execute genuine per-feature functional + visual screenshot audit for all 99 features in `docs/planning/v1-quality-program/`

## Open GitHub Issues (Tracked)
- `#31`, `#50`–`#53`, `#59`–`#64`, `#80`, `#95`, `#96`, `#126` (cross-platform packaging/DMG/Flatpak/AVIF/CI throughput).
