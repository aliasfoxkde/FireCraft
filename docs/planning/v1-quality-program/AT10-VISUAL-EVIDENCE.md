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
area (the repository ignores screenshots).

## Dialog captures

Native build of the branch at `3c98b5fed5`, same environment, captured
with `firecraft --screenshot <file> --size 1200x740 --new --state <state>`.

![Dialog contact sheet](evidence/at10-dialog-contact-sheet.png)

| State | Feature id |
|---|---|
| new-document | DIALOG-NEW_DOCUMENT_DIALOG |
| canvas-size | DIALOG-CANVAS_SIZE_DIALOG |
| html-setup | DIALOG-HTML_SETUP_DIALOG |
| page-setup | DIALOG-PAGE_SETUP_DIALOG |
| commands | DIALOG-SAVED_COMMANDS_DIALOG |
| update | DIALOG-UPDATE_DIALOG |
| quit-confirm | DIALOG-QUIT_CONFIRM_DIALOG |
| ai-settings | DIALOG-AI_SETTINGS_DIALOG |
| ai-chat | DIALOG-AI_CHAT_WIDGET |
| custom-theme | DIALOG-CUSTOM_THEME_DIALOG |
| unsaved-changes | DIALOG-UNSAVED_CHANGES_DIALOG |
| welcome | DIALOG-WELCOME_OVERLAY |
| about | DIALOG-ABOUT_DIALOG |
| preferences, image-size, shortcuts, mcp, image-preview | UI surfaces without a feature id |

## Not captured

- **Mobile-width chrome** (`CHROME-MOBILE-VERSION-SWITCHER`): the native
  root viewport enforces a 960×640 minimum (`app/src/main.rs`), so the
  mobile layout only exists in the wasm/mobile embed. Requesting
  `--size 420x860` clamps to the minimum and the headless capture did
  not complete within 90 s, so there is no mobile screenshot yet; it
  needs the wasm build driven in a browser.
- **Startup splash** is captured with the standalone `splash` flag in
  the first sheet.
- **Tools in action** (drawing, dragging, painting) are not captured:
  the screenshot states set up static UI states only.

Functional evidence for the tool slice is
`app/src/harness_tests/at10.rs` (106 passing tests, covering 93 of the
99 feature ids so far). No receipt is marked `PASS`: the protocol
requires build-matched functional **and** visual evidence for each of
the 99 features, and per-feature captures for the remaining features
are still outstanding.

## Harness limits (measured 2026-12-14)

- Right-outer dock panels (Info, Auto Shape Properties) execute their body with a
  selected object, but their widgets never enter the accesskit tree, even as the
  only dock group at 1200x2000. They cannot be driven headlessly this way.
- Reachable through the tree: the Color Palette space tabs, Swatches cells,
  Blender ramp cells, Image Editing actions, the Auto Shapes gallery, and every
  native dialog control tested above.
- The Info panel shows plain text labels only (colour, cursor, width, height);
  egui exposes no accesskit node for static text, so PANEL-INFO stays covered by
  the panel unit tests rather than a harness test (probed 2026-12-15: the tree
  carries only interactive widgets).
- Tool palette buttons were icon-only allocations exposed under role `Unknown`
  (their tooltip was the label). Since 2026-12-15 they declare `Role::Button` with
  the tooltip as the accessible name, so CHROME-TOOL-PALETTE-SPACING is asserted
  through the tree in `app/src/harness_tests/at10.rs`.

## Receipt integrity gate

Run `python3 scripts/validate_feature_receipts.py` to validate the inventory and
all per-feature receipts. The gate requires exactly 99 unique inventory rows,
one tracked receipt per row, matching source references and statuses, valid
commit identifiers, complete score fields, and no orphan receipt files. Its
regression tests run with `python3 scripts/test_validate_feature_receipts.py`.

A receipt may remain `UNVERIFIED_NEEDS_AUDIT`, `IN_PROGRESS`, or `BLOCKED`
without evidence being complete and must state why it is not a `PASS`. A `PASS`
is rejected unless all six scores have reviewed values, its invalidation reason
is empty, and it includes tracked functional test output and a valid PNG
screenshot under this directory's `evidence/` folder. Each artifact records its
SHA-256, command, environment, and source commit; artifacts are limited to
50 MiB each. Both artifacts must match the receipt's source commit; the `app/`
tree must not have changed since that build. This gate checks evidence integrity
and build matching, not whether the reviewer judged the feature correctly. The
current inventory remains 99/99 not yet passing.

## Follow-up evidence — Subselection anchors (2026-12-19)

At source commit `4d05d524e6dd250fde1dba5fba6eca925e45249f`, added a native screenshot state for a real editable FireCraft path with one selected anchor. The 1280×800 Linux/Xvfb capture is [here](evidence/subselect-node-2026-12-19/linux-native-subselect-node.png); its tracked functional log records the passing `at10_subselect_click_selects_a_path_node` regression. The [`TOOL-SUBSELECT.json`](receipts/TOOL-SUBSELECT.json) receipt remains `IN_PROGRESS`: this evidence does not cover Windows/macOS or mobile input, cross-platform cursor behavior, keyboard accessibility, or independent review of the full feature. The receipt validator therefore continues to report 99 features not yet verified.

The existing `transform` capture state also records the Select tool on a selected editable path with handles; its focused marquee interaction log and 1280×800 Linux screenshot are attached to the [`TOOL-SELECT.json`](receipts/TOOL-SELECT.json) receipt, also `IN_PROGRESS` because this slice does not audit the complete Select feature.

The `scale-handles` fixture captures the selected Scale tool and its corner handles on that same path. Its passing UI resize regression and 1280×800 Linux screenshot are attached to [`TOOL-SCALE.json`](receipts/TOOL-SCALE.json), which remains `IN_PROGRESS` pending pointer-hover cursor and broader platform/feature review.
