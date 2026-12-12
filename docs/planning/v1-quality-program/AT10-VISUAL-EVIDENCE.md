# AT-10 visual evidence slice (2026-12-12)

Native build of branch `climb/full-feature-audit-2026-12-12` at commit
`b245016b7a`, captured with
`firecraft --screenshot <file> --size 1200x740 <state>` under Xvfb
(`DISPLAY=:95`, `WGPU_BACKEND=gl`, `LIBGL_ALWAYS_SOFTWARE=1`).

![AT-10 contact sheet](evidence/at10-contact-sheet.png)

| Cell | Command state | Feature families illustrated |
|---|---|---|
| workspace | `--new` | PANEL-* docked panels, CHROME-* |
| menu | `--new --state menu` | MENU-* (File menu open) |
| find-replace | `--new --state find-replace` | DIALOG-* |
| tools-floating | `--new --state tools-floating` | TOOL-* palette, CHROME-* |
| file-dialog | `--new --state file-dialog` | DIALOG-* |
| flyout | `--new --state flyout` | PANEL-* iconic flyout |
| demo | `--demo` | shape rendering (rect/ellipse/line/text/group) |
| about | `--new --about` | DIALOG-ABOUT_DIALOG |
| splash | `--splash` | DIALOG-STARTUP_SPLASH |

The full-size captures stay in the untracked `capture/at10/` scratch
area (the repository ignores screenshots). Functional evidence for the
tool slice is `app/src/harness_tests/at10.rs` (nine passing tests).

No receipt is marked `PASS`: the protocol requires build-matched
functional **and** visual evidence for each of the 99 features, and
per-feature captures for the remaining features are still outstanding.
