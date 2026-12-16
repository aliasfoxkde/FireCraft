# Two-tree capability scan (2026-12-15)

> **Status:** first pass of B3.1 in [the remaining-work plan](REMAINING-WORK-PLAN-2026-12-14.md),
> not a verdict. Each "candidate gap" needs a manual audit before anything is ported
> or deleted.

## Method

The legacy editor is `crates/app/src/shell` (34,675 lines over 27 files, launched
from `crates/app/src/main.rs`); the new editor is `app/`. For each shell module I
read its module purpose and searched `app/` for the same concept by symbol
(`rg -l <Concept> app/src`) and by name (`rg -i -l <word> app/src`). A hit means a
counterpart *exists somewhere*, not that it is equivalent.

## Matrix

| Shell module | Lines | Purpose | In `app/` | Status |
|---|---:|---|---|---|
| `mod.rs` | 8743 | the egui face: menus, panels, canvas | `app.rs`, `menus.rs`, `layout.rs` | counterpart, partial |
| `panels.rs` | 6228 | right-hand panel stack | `panels/*.rs` | counterpart, partial |
| `chrome.rs` | 2157 | CS6 workspace chrome | `layout/chrome.rs` | counterpart |
| `vector_icons.rs` | 2157 | line-art painter icons | `icons.rs`, `icons/phosphor.rs` | counterpart, different approach |
| `canvas_ui.rs` | 2126 | canvas and tool surfaces | `canvas.rs`, `layout.rs` | counterpart |
| `panels_web.rs` | 1863 | web-object panels | `panels/*.rs` | counterpart, partial |
| `panel_windows.rs` | 1824 | dock column of stacked panels | `panels/tabs.rs`, `layout.rs` | counterpart, dock structure differs |
| `dialogs.rs` | 1387 | dialog types and import/export plumbing | `dialogs/*.rs` | counterpart, partial |
| `timeline.rs` | 1228 | States panel (animation strip) | `doc/animation.rs`, onion skinning in `canvas.rs` | needs audit: model exists, panel UI unproven |
| `html_preview.rs` | 853 | live HTML preview of the web export | HTML setup only (`dialogs/setup.rs`) | gap, blocked by the split document model |
| `slice_editor.rs` | 738 | slice/hotspot model behind the web panels | slice model in `doc/` and `app.rs` | needs audit: model exists, editor UI unproven |
| `filters_ui.rs` | 565 | Live Filters preset table | filters menu over `LiveEffect` variants (`menus.rs`); no CS6 preset table | candidate gap: preset table |
| `optimize.rs` | 553 | Optimize/export-settings panel | `Optimize` referenced in `app.rs`, `panels/`, `layout/` | needs audit |
| `icons.rs` | 448 | icon rendering | `icons.rs` | counterpart |
| `welcome_overlay.rs` | 442 | Welcome Screen modal | `dialogs/splash.rs`, `Welcome` strings | needs audit |
| `constants.rs` | 420 | workspace constants | `constants.rs` | counterpart |
| `palette.rs` | 416 | command palette | `show_command_palette`, `dialogs/commands.rs` | counterpart |
| `glyphs.rs` | 407 | tool labels, keys, glyphs | `icons/phosphor.rs` | counterpart, different approach |
| `demo.rs` | 407 | showcase document builder | `demo.rs` | counterpart |
| `theme.rs` | 282 | Charcoal Dark / Classic Light | `theme.rs` | counterpart |
| `colors.rs` | 279 | colour maths | `colors.rs` | counterpart |
| `dialog_types.rs` | 243 | shared dialog structs | `dialogs/mod.rs` | counterpart, partial |
| `guides_ui.rs` | 208 | Edit Grid dialog, guide drag-out draft | guides in `canvas/grid_rulers.rs`; drag-out, move and delete in `canvas/guides.rs` (2026-12-15) | partial: Edit Grid dialog still missing |
| `recovery.rs` | 137 | crash-recovery sidecar | `persistence.rs`, `session.rs` | counterpart |
| `text_edit.rs` | 69 | text editing helpers | text model in `doc/text.rs` | needs audit |
| `page.rs` | 22 | page and CSS slug helpers | `page.rs` | counterpart |

Candidate gaps (no counterpart found by scan): live HTML preview, filter presets.

Audit of the live HTML preview (2026-12-15): the shell's panel is the CS6
HTML-and-images export from `crates/webexport`, drawn over the `crates/doc`
document. The app has its own document model in `app/src/doc` (a separate
`Document` from the crate's) and its own inline-SVG HTML writer in
`app/src/formats.rs`; the two models have no conversion between them. Porting the
panel is therefore not a UI move: it needs either the app's own preview over
`formats.rs` output (a different workflow from the shell's), or a consolidation
of the two document models first. The latter is the real prerequisite and is
tracked in the consolidation plan.
The first scan also flagged the command palette and the guide draft UI; the
manual audit found the palette in `dialogs/commands.rs` and the guide drag-out
was implemented on 2026-12-15 (`canvas/guides.rs`), so a symbol scan alone
over-reports gaps and every row still needs the audit.

## Next steps

1. Audit each candidate gap by hand; a symbol scan can miss a feature under
   another name.
2. For every "counterpart, partial" row, record the missing part with the CS6
   reference and the test that would prove the port.
3. Port one capability per commit with a harness test, deleting the shell module
   in the same commit (B3.2), until `crates/app/src/shell` is empty.
