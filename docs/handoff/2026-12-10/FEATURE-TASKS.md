# H2 — Per-Feature Receipt Tasks (99)

Generated from `docs/planning/v1-quality-program/inventory/features.json`. **One task = one feature = one receipt JSON + artifacts.** Do not batch.

## Procedure for EVERY row

1. Build the app (native `cargo run --manifest-path app/Cargo.toml --release` or wasm bundle) and record `git rev-parse HEAD` → receipt `source_sha`.
2. Perform the family acceptance test below. Capture ≥1 functional screenshot (the feature working) and ≥1 visual screenshot (the surrounding UI) into `docs/planning/v1-quality-program/artifacts/<ID>/NN-name.png`.
3. Fill the receipt `docs/planning/v1-quality-program/receipts/<ID>.json`: `scores` {functionality, interaction, visual, consistency, robustness, evidence} each 0–10 (integers); `artifacts` = list of relative paths; `reviewer` = your agent name; remove `invalidation_reason`.
4. `status`: `PASS` only if every score ≥ 8 AND artifacts exist AND acceptance fully met; else `FAIL` and list defect IDs (finding IDs from `live-audit/FINDINGS.md`) in `defects`. Mirror status+defects in `features.json`.
5. Commit: `docs(audit): receipt <ID> <PASS|FAIL>`.

## Family acceptance tests

- **tools** — Select the tool via rail click AND its shortcut key. Perform its primary gesture on a new 800x600 doc. Confirm (a) expected result is visible on canvas, (b) Layers/Properties/status bar update, (c) Ctrl+Z removes it and Ctrl+Y restores it, (d) Properties options for this tool (see GUI-CHECKLIST §4) each change the result, (e) tool cursor/status text correct, (f) no console error.

- **panels** — Open the panel via Window menu, via its F-key (GUI-CHECKLIST §6) and via the right-dock tab. Operate EVERY control listed for it in GUI-CHECKLIST §6. Confirm each control changes document/app state (not just status text), is undoable where it edits the document, tab can be collapsed/expanded/undocked/re-docked, and text/icons are not clipped at 1280x800 and at default dock width.

- **menus** — Open the menu by click and by Alt+mnemonic. Click EVERY item listed in GUI-CHECKLIST §1. Confirm greyed state is correct for no-selection vs selection, the action really mutates the document/app (not only status text), and the shortcut shown in the menu works and matches the real binding.

- **dialogs** — Open via every entry point listed in GUI-CHECKLIST §7. Change every control. Verify: Cancel and Escape revert everything; OK/Apply commits; reopening shows committed values; dialog centered, fully visible at 1280x800 and 800x600; Enter/Tab keyboard behavior sane; no stuck modal.

- **formats** — Export a document containing text, a vector shape with a live effect, a gradient, a bitmap and a slice to this format (and import/open where supported). Re-open the output in an independent viewer. Record fidelity (size, colors, transparency, text, effects). Unsupported => status must say so clearly and the UI must not offer a silent no-op.

- **chrome** — Inspect at 1280x800, 1920x1080 and 420x800. Confirm layout, alignment, hover/tooltips, click targets, no clipping or overlap, and that behavior matches the description in the source ref.

## Task table

### tools (36)

| Task | Feature ID | Priority | Source ref | Receipt | Status now | Done when |
|---|---|---|---|---|---|---|
| H2-001 | `TOOL-SELECT` | P0 | `app/src/app.rs::Tool::Select` | `docs/planning/v1-quality-program/receipts/TOOL-SELECT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-002 | `TOOL-SUBSELECT` | P0 | `app/src/app.rs::Tool::Subselect` | `docs/planning/v1-quality-program/receipts/TOOL-SUBSELECT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-003 | `TOOL-SCALE` | P0 | `app/src/app.rs::Tool::Scale` | `docs/planning/v1-quality-program/receipts/TOOL-SCALE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-004 | `TOOL-MARQUEE` | P0 | `app/src/app.rs::Tool::Marquee` | `docs/planning/v1-quality-program/receipts/TOOL-MARQUEE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-005 | `TOOL-OVALMARQUEE` | P0 | `app/src/app.rs::Tool::OvalMarquee` | `docs/planning/v1-quality-program/receipts/TOOL-OVALMARQUEE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-006 | `TOOL-LASSO` | P0 | `app/src/app.rs::Tool::Lasso` | `docs/planning/v1-quality-program/receipts/TOOL-LASSO.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-007 | `TOOL-WAND` | P0 | `app/src/app.rs::Tool::Wand` | `docs/planning/v1-quality-program/receipts/TOOL-WAND.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-008 | `TOOL-CROP` | P0 | `app/src/app.rs::Tool::Crop` | `docs/planning/v1-quality-program/receipts/TOOL-CROP.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-009 | `TOOL-HAND` | P0 | `app/src/app.rs::Tool::Hand` | `docs/planning/v1-quality-program/receipts/TOOL-HAND.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-010 | `TOOL-ZOOM` | P0 | `app/src/app.rs::Tool::Zoom` | `docs/planning/v1-quality-program/receipts/TOOL-ZOOM.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-011 | `TOOL-FIT` | P0 | `app/src/app.rs::Tool::Fit` | `docs/planning/v1-quality-program/receipts/TOOL-FIT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-012 | `TOOL-BRUSH` | P0 | `app/src/app.rs::Tool::Brush` | `docs/planning/v1-quality-program/receipts/TOOL-BRUSH.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-013 | `TOOL-PENCIL` | P0 | `app/src/app.rs::Tool::Pencil` | `docs/planning/v1-quality-program/receipts/TOOL-PENCIL.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-014 | `TOOL-ERASER` | P0 | `app/src/app.rs::Tool::Eraser` | `docs/planning/v1-quality-program/receipts/TOOL-ERASER.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-015 | `TOOL-BLUR` | P0 | `app/src/app.rs::Tool::Blur` | `docs/planning/v1-quality-program/receipts/TOOL-BLUR.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-016 | `TOOL-SHARPEN` | P0 | `app/src/app.rs::Tool::Sharpen` | `docs/planning/v1-quality-program/receipts/TOOL-SHARPEN.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-017 | `TOOL-DODGE` | P0 | `app/src/app.rs::Tool::Dodge` | `docs/planning/v1-quality-program/receipts/TOOL-DODGE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-018 | `TOOL-BURN` | P0 | `app/src/app.rs::Tool::Burn` | `docs/planning/v1-quality-program/receipts/TOOL-BURN.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-019 | `TOOL-STAMP` | P0 | `app/src/app.rs::Tool::Stamp` | `docs/planning/v1-quality-program/receipts/TOOL-STAMP.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-020 | `TOOL-REPLACECOLOR` | P0 | `app/src/app.rs::Tool::ReplaceColor` | `docs/planning/v1-quality-program/receipts/TOOL-REPLACECOLOR.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-021 | `TOOL-REDEYE` | P0 | `app/src/app.rs::Tool::RedEye` | `docs/planning/v1-quality-program/receipts/TOOL-REDEYE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-022 | `TOOL-LINE` | P0 | `app/src/app.rs::Tool::Line` | `docs/planning/v1-quality-program/receipts/TOOL-LINE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-023 | `TOOL-RECTANGLE` | P0 | `app/src/app.rs::Tool::Rectangle` | `docs/planning/v1-quality-program/receipts/TOOL-RECTANGLE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-024 | `TOOL-ROUNDEDRECT` | P0 | `app/src/app.rs::Tool::RoundedRect` | `docs/planning/v1-quality-program/receipts/TOOL-ROUNDEDRECT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-025 | `TOOL-ELLIPSE` | P0 | `app/src/app.rs::Tool::Ellipse` | `docs/planning/v1-quality-program/receipts/TOOL-ELLIPSE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-026 | `TOOL-POLYGON` | P0 | `app/src/app.rs::Tool::Polygon` | `docs/planning/v1-quality-program/receipts/TOOL-POLYGON.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-027 | `TOOL-STAR` | P0 | `app/src/app.rs::Tool::Star` | `docs/planning/v1-quality-program/receipts/TOOL-STAR.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-028 | `TOOL-PATH` | P0 | `app/src/app.rs::Tool::Path` | `docs/planning/v1-quality-program/receipts/TOOL-PATH.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-029 | `TOOL-FREEFORM` | P0 | `app/src/app.rs::Tool::Freeform` | `docs/planning/v1-quality-program/receipts/TOOL-FREEFORM.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-030 | `TOOL-KNIFE` | P0 | `app/src/app.rs::Tool::Knife` | `docs/planning/v1-quality-program/receipts/TOOL-KNIFE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-031 | `TOOL-TEXT` | P0 | `app/src/app.rs::Tool::Text` | `docs/planning/v1-quality-program/receipts/TOOL-TEXT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-032 | `TOOL-SLICE` | P0 | `app/src/app.rs::Tool::Slice` | `docs/planning/v1-quality-program/receipts/TOOL-SLICE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-033 | `TOOL-HOTSPOT` | P0 | `app/src/app.rs::Tool::Hotspot` | `docs/planning/v1-quality-program/receipts/TOOL-HOTSPOT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-034 | `TOOL-PICKER` | P0 | `app/src/app.rs::Tool::Picker` | `docs/planning/v1-quality-program/receipts/TOOL-PICKER.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-035 | `TOOL-FILL` | P0 | `app/src/app.rs::Tool::Fill` | `docs/planning/v1-quality-program/receipts/TOOL-FILL.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-036 | `TOOL-GRADIENT` | P0 | `app/src/app.rs::Tool::Gradient` | `docs/planning/v1-quality-program/receipts/TOOL-GRADIENT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |

### panels (21)

| Task | Feature ID | Priority | Source ref | Receipt | Status now | Done when |
|---|---|---|---|---|---|---|
| H2-037 | `PANEL-OPTIMIZE` | P1 | `app/src/app.rs::PanelId::Optimize` | `docs/planning/v1-quality-program/receipts/PANEL-OPTIMIZE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-038 | `PANEL-HISTORY` | P1 | `app/src/app.rs::PanelId::History` | `docs/planning/v1-quality-program/receipts/PANEL-HISTORY.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-039 | `PANEL-ALIGN` | P1 | `app/src/app.rs::PanelId::Align` | `docs/planning/v1-quality-program/receipts/PANEL-ALIGN.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-040 | `PANEL-PATH` | P1 | `app/src/app.rs::PanelId::Path` | `docs/planning/v1-quality-program/receipts/PANEL-PATH.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-041 | `PANEL-PAGES` | P1 | `app/src/app.rs::PanelId::Pages` | `docs/planning/v1-quality-program/receipts/PANEL-PAGES.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-042 | `PANEL-STATES` | P1 | `app/src/app.rs::PanelId::States` | `docs/planning/v1-quality-program/receipts/PANEL-STATES.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-043 | `PANEL-LAYERS` | P1 | `app/src/app.rs::PanelId::Layers` | `docs/planning/v1-quality-program/receipts/PANEL-LAYERS.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-044 | `PANEL-STYLES` | P1 | `app/src/app.rs::PanelId::Styles` | `docs/planning/v1-quality-program/receipts/PANEL-STYLES.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-045 | `PANEL-COLORPALETTE` | P1 | `app/src/app.rs::PanelId::ColorPalette` | `docs/planning/v1-quality-program/receipts/PANEL-COLORPALETTE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-046 | `PANEL-COLORMIXER` | P1 | `app/src/app.rs::PanelId::ColorMixer` | `docs/planning/v1-quality-program/receipts/PANEL-COLORMIXER.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-047 | `PANEL-SWATCHES` | P1 | `app/src/app.rs::PanelId::Swatches` | `docs/planning/v1-quality-program/receipts/PANEL-SWATCHES.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-048 | `PANEL-INFO` | P1 | `app/src/app.rs::PanelId::Info` | `docs/planning/v1-quality-program/receipts/PANEL-INFO.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-049 | `PANEL-SPECIALCHARS` | P1 | `app/src/app.rs::PanelId::SpecialChars` | `docs/planning/v1-quality-program/receipts/PANEL-SPECIALCHARS.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-050 | `PANEL-IMAGEEDITING` | P1 | `app/src/app.rs::PanelId::ImageEditing` | `docs/planning/v1-quality-program/receipts/PANEL-IMAGEEDITING.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-051 | `PANEL-AUTOSHAPES` | P1 | `app/src/app.rs::PanelId::AutoShapes` | `docs/planning/v1-quality-program/receipts/PANEL-AUTOSHAPES.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-052 | `PANEL-AUTOSHAPEPROPS` | P1 | `app/src/app.rs::PanelId::AutoShapeProps` | `docs/planning/v1-quality-program/receipts/PANEL-AUTOSHAPEPROPS.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-053 | `PANEL-DOCUMENTLIBRARY` | P1 | `app/src/app.rs::PanelId::DocumentLibrary` | `docs/planning/v1-quality-program/receipts/PANEL-DOCUMENTLIBRARY.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-054 | `PANEL-COMMONLIBRARY` | P1 | `app/src/app.rs::PanelId::CommonLibrary` | `docs/planning/v1-quality-program/receipts/PANEL-COMMONLIBRARY.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-055 | `PANEL-CSSPROPERTIES` | P1 | `app/src/app.rs::PanelId::CssProperties` | `docs/planning/v1-quality-program/receipts/PANEL-CSSPROPERTIES.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-056 | `PANEL-URL` | P1 | `app/src/app.rs::PanelId::Url` | `docs/planning/v1-quality-program/receipts/PANEL-URL.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-057 | `PANEL-BEHAVIORS` | P1 | `app/src/app.rs::PanelId::Behaviors` | `docs/planning/v1-quality-program/receipts/PANEL-BEHAVIORS.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |

### menus (10)

| Task | Feature ID | Priority | Source ref | Receipt | Status now | Done when |
|---|---|---|---|---|---|---|
| H2-058 | `MENU-FILE` | P0 | `app/src/menus.rs::MENU_TITLES::File` | `docs/planning/v1-quality-program/receipts/MENU-FILE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-059 | `MENU-EDIT` | P1 | `app/src/menus.rs::MENU_TITLES::Edit` | `docs/planning/v1-quality-program/receipts/MENU-EDIT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-060 | `MENU-VIEW` | P1 | `app/src/menus.rs::MENU_TITLES::View` | `docs/planning/v1-quality-program/receipts/MENU-VIEW.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-061 | `MENU-SELECT` | P1 | `app/src/menus.rs::MENU_TITLES::Select` | `docs/planning/v1-quality-program/receipts/MENU-SELECT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-062 | `MENU-MODIFY` | P1 | `app/src/menus.rs::MENU_TITLES::Modify` | `docs/planning/v1-quality-program/receipts/MENU-MODIFY.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-063 | `MENU-TEXT` | P1 | `app/src/menus.rs::MENU_TITLES::Text` | `docs/planning/v1-quality-program/receipts/MENU-TEXT.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-064 | `MENU-COMMANDS` | P1 | `app/src/menus.rs::MENU_TITLES::Commands` | `docs/planning/v1-quality-program/receipts/MENU-COMMANDS.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-065 | `MENU-FILTERS` | P1 | `app/src/menus.rs::MENU_TITLES::Filters` | `docs/planning/v1-quality-program/receipts/MENU-FILTERS.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-066 | `MENU-WINDOW` | P1 | `app/src/menus.rs::MENU_TITLES::Window` | `docs/planning/v1-quality-program/receipts/MENU-WINDOW.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-067 | `MENU-HELP` | P1 | `app/src/menus.rs::MENU_TITLES::Help` | `docs/planning/v1-quality-program/receipts/MENU-HELP.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |

### dialogs (15)

| Task | Feature ID | Priority | Source ref | Receipt | Status now | Done when |
|---|---|---|---|---|---|---|
| H2-068 | `DIALOG-ABOUT_DIALOG` | P1 | `app/src/dialogs/mod.rs::about_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-ABOUT_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-069 | `DIALOG-AI_CHAT_WIDGET` | P1 | `app/src/dialogs/mod.rs::ai_chat_widget` | `docs/planning/v1-quality-program/receipts/DIALOG-AI_CHAT_WIDGET.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-070 | `DIALOG-AI_SETTINGS_DIALOG` | P1 | `app/src/dialogs/mod.rs::ai_settings_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-AI_SETTINGS_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-071 | `DIALOG-CANVAS_SIZE_DIALOG` | P1 | `app/src/dialogs/mod.rs::canvas_size_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-CANVAS_SIZE_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-072 | `DIALOG-COMMAND_PALETTE_DIALOG` | P1 | `app/src/dialogs/mod.rs::command_palette_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-COMMAND_PALETTE_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-073 | `DIALOG-CUSTOM_THEME_DIALOG` | P1 | `app/src/dialogs/mod.rs::custom_theme_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-CUSTOM_THEME_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-074 | `DIALOG-HTML_SETUP_DIALOG` | P1 | `app/src/dialogs/mod.rs::html_setup_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-HTML_SETUP_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-075 | `DIALOG-NEW_DOCUMENT_DIALOG` | P1 | `app/src/dialogs/mod.rs::new_document_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-NEW_DOCUMENT_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-076 | `DIALOG-PAGE_SETUP_DIALOG` | P1 | `app/src/dialogs/mod.rs::page_setup_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-PAGE_SETUP_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-077 | `DIALOG-QUIT_CONFIRM_DIALOG` | P1 | `app/src/dialogs/mod.rs::quit_confirm_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-QUIT_CONFIRM_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-078 | `DIALOG-SAVED_COMMANDS_DIALOG` | P1 | `app/src/dialogs/mod.rs::saved_commands_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-SAVED_COMMANDS_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-079 | `DIALOG-STARTUP_SPLASH` | P1 | `app/src/dialogs/mod.rs::startup_splash` | `docs/planning/v1-quality-program/receipts/DIALOG-STARTUP_SPLASH.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-080 | `DIALOG-UNSAVED_CHANGES_DIALOG` | P1 | `app/src/dialogs/mod.rs::unsaved_changes_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-UNSAVED_CHANGES_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-081 | `DIALOG-UPDATE_DIALOG` | P1 | `app/src/dialogs/mod.rs::update_dialog` | `docs/planning/v1-quality-program/receipts/DIALOG-UPDATE_DIALOG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-082 | `DIALOG-WELCOME_OVERLAY` | P1 | `app/src/dialogs/mod.rs::welcome_overlay` | `docs/planning/v1-quality-program/receipts/DIALOG-WELCOME_OVERLAY.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |

### formats (13)

| Task | Feature ID | Priority | Source ref | Receipt | Status now | Done when |
|---|---|---|---|---|---|---|
| H2-083 | `FORMAT-PNG` | P1 | `app/src/formats.rs::Format::Png` | `docs/planning/v1-quality-program/receipts/FORMAT-PNG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-084 | `FORMAT-JPEG` | P1 | `app/src/formats.rs::Format::Jpeg` | `docs/planning/v1-quality-program/receipts/FORMAT-JPEG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-085 | `FORMAT-GIF` | P1 | `app/src/formats.rs::Format::Gif` | `docs/planning/v1-quality-program/receipts/FORMAT-GIF.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-086 | `FORMAT-WEBP` | P1 | `app/src/formats.rs::Format::WebP` | `docs/planning/v1-quality-program/receipts/FORMAT-WEBP.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-087 | `FORMAT-TIFF` | P1 | `app/src/formats.rs::Format::Tiff` | `docs/planning/v1-quality-program/receipts/FORMAT-TIFF.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-088 | `FORMAT-BMP` | P1 | `app/src/formats.rs::Format::Bmp` | `docs/planning/v1-quality-program/receipts/FORMAT-BMP.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-089 | `FORMAT-ICO` | P1 | `app/src/formats.rs::Format::Ico` | `docs/planning/v1-quality-program/receipts/FORMAT-ICO.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-090 | `FORMAT-SVG` | P1 | `app/src/formats.rs::Format::Svg` | `docs/planning/v1-quality-program/receipts/FORMAT-SVG.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-091 | `FORMAT-HTML` | P1 | `app/src/formats.rs::Format::Html` | `docs/planning/v1-quality-program/receipts/FORMAT-HTML.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-092 | `FORMAT-AVIF` | P1 | `app/src/formats.rs::Format::Avif` | `docs/planning/v1-quality-program/receipts/FORMAT-AVIF.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-093 | `FORMAT-HEIC` | P1 | `app/src/formats.rs::Format::Heic` | `docs/planning/v1-quality-program/receipts/FORMAT-HEIC.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-094 | `FORMAT-PSD` | P1 | `app/src/formats.rs::Format::Psd` | `docs/planning/v1-quality-program/receipts/FORMAT-PSD.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-095 | `FORMAT-AI` | P1 | `app/src/formats.rs::Format::Ai` | `docs/planning/v1-quality-program/receipts/FORMAT-AI.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |

### chrome (4)

| Task | Feature ID | Priority | Source ref | Receipt | Status now | Done when |
|---|---|---|---|---|---|---|
| H2-096 | `CHROME-GITHUB-ICON` | P1 | `app/src/layout/chrome.rs` | `docs/planning/v1-quality-program/receipts/CHROME-GITHUB-ICON.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-097 | `CHROME-FC-BADGE` | P1 | `app/src/menus.rs` | `docs/planning/v1-quality-program/receipts/CHROME-FC-BADGE.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-098 | `CHROME-TOOL-PALETTE-SPACING` | P1 | `app/src/panels/tools.rs` | `docs/planning/v1-quality-program/receipts/CHROME-TOOL-PALETTE-SPACING.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
| H2-099 | `CHROME-MOBILE-VERSION-SWITCHER` | P1 | `app/src/layout/chrome.rs` | `docs/planning/v1-quality-program/receipts/CHROME-MOBILE-VERSION-SWITCHER.json` | UNVERIFIED_NEEDS_AUDIT | receipt PASS/FAIL with artifacts; features.json updated |
