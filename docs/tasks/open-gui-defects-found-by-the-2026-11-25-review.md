# Open GUI defects found by the 2026-11-25 review

- [x] **G-1** Right dock's first header strip renders as an empty bar (`»` + grip dots) above the tab row.
- [x] **G-2** Color Mixer's last control is clipped when its panel group is short.
- [x] **G-3** Top-right workspace cluster has no spacing at 960 px.
- [x] **G-4** Toolbar Bridge button is a text label (`Br`) among icons.
- [x] **G-5** Capture interactive states (menus, flyouts, drag/stack) so the loop can review them. *(Done 2026-11-26: `--state <menu|flyout|find-replace>` flag + `scripts/gui-suite.sh`; pixel evidence in `checks/gui-suite-2026-11-26/` — File menu open, iconic flyout expanded, find-replace dialog. Drag/stack states remain gesture-code-asserted in `harness.rs`, not pixel-captured.)*
