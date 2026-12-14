# FireCraft - Consolidated Audit (v0.3.19 source, v0.3.18 web build)

Date: 2026-12-12
Method: source review (4 parallel read-only audits), live browser testing of the
deployed web app with OCR-assisted screenshots, native Windows build + full test
suite, MCP/CLI exercises, and git branch review.
Companion reports: `01-menus-commands.md`, `02-tools-canvas.md`,
`03-panels-widgets-dialogs.md`, `04-files-formats-mcp-api.md`,
`05-ai-endpoint-settings-design.md`.

## 1. Build, tests and packaging

- `cargo build --manifest-path app/Cargo.toml` succeeds (debug, Windows MSVC).
- Full suite: **365 tests pass** (339 unit + 12 CLI + 4 hygiene + 10 MCP), 1 ignored
  (canvas frame-time benchmark). No failures.
- Debug binary is a **console-subsystem** executable (PE subsystem 3). Launching the
  GUI therefore leaves a terminal window attached for the app's lifetime. Release
  builds use `windows_subsystem = "windows"` (subsystem 2) because of
  `#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]`.
  **Proposed fix:** compile the GUI as a Windows-subsystem binary in every profile and
  explicitly attach to the parent console only for CLI/MCP verbs (or ship a separate
  console-subsystem CLI binary). This keeps `firecraft mcp` usable over stdio while a
  double-clicked GUI never opens a terminal.

## 2. Live web app (https://aliasfoxkde.github.io/FireCraft/app, v0.3.18)

Verified in the built-in browser: app boots with WASM + WebGPU, dark CS6-inspired
charcoal theme, full menu bar (File Edit View Select Modify Text Commands Filters
Window Help), left tool rail, right docks (Optimize/History/Align/Path;
Pages/States/Layers/Behaviors; Styles/Color Palette/Mixer/Swatches; Info/Special
Chars/Image Editing/Auto Shapes/AutoShapeProps; Document Library/Common Library/
CSS/URL), bottom Properties/Symbol Properties, rulers and status bar.
Synthetic pointer input successfully drew a rectangle ("Rectangle created").
Ctrl+N opens the New Document dialog. One **404 script error** is logged at startup.
Local source is v0.3.19 while the deployed build is v0.3.18 - the audit targets the
local source and treats the web build as the owner-visible baseline.

## 3. Menu and command audit (01)

Counts (top-level rows): REAL 142, STATUS-ONLY 2, INERT 1, NO-OP 1, DUP/WRONG 5,
INFO 4; including submenus about 190 REAL and 8 duplicated/wrong.

Worst issues:
1. `Ctrl+D` contradiction: Select > Deselect advertises it, but Ctrl+D duplicates.
2. Canvas rotation: 90 CW/CCW only swap canvas dimensions without rotating objects;
   180 rotates only the primary selection.
3. 12+ advertised accelerators are not wired (Ctrl+Shift+P, Ctrl+9/7, Ctrl+Alt+T,
   Ctrl+Alt+Shift+G/V/D/X, Shift+F7, F12, Ctrl+Alt+Shift+I).
4. All 16 submenus are unreachable by keyboard navigation.
5. Text > Convert Text to Path is an enabled guaranteed no-op.
6. Four Select commands (Feather, Expand/Contract Marquee, Marquee to Path) act on
   objects instead of the marquee.
7. Text size/font/bold/italic mutate without undo and only affect one object.
8. Check Spelling only counts text objects.
9. Duplicates: MCP console x3, Canvas Size x2, Welcome x2, Copy CSS x2, full screen x2,
   Trim/Fit identical.
10. Full-screen labels disagree (Tab/F4 vs F4/Tab vs "Tab / F11" tooltip while F11 is
    window fullscreen).

**Enhancement direction:** reorganize the 10 menus around CS6's stable groupings
(File: document/lifecycle, import/export, web; Edit: undo/clipboard/transform;
Modify: canvas/arrange/align/path/mask; Window: panels by dock group), remove
duplicates, and add the missing options listed in 01. Every row should have an exact
shortcut sourced from one shared table (menus, tooltips, About and Keyboard
Shortcuts must all read the same data).

## 4. Tools and canvas audit (02)

37 palette tools: 18 WORKING, 19 PARTIAL, 0 broken/missing/stub; **Smudge is absent**.
Worst: rotate 90 CCW only swaps bounds; CW math turns content counter-clockwise and
leaves bitmap/text unrotated; gradient handles cannot be dragged on tool-created
gradients; 2-Up/4-Up hit testing disagrees with the rendered panes; Path corner/smooth
and most Select Points buttons are stubs or mislabeled; bold/italic never render;
selection lacks subtract/intersect, wand tolerance, feather, save/restore and
select-behind; Crop does not trim content; text/style edits bypass undo while a plain
click records a no-op undo step; no text-on-path, text-to-path, 9-slice, skew/distort.

**Owner-reported:** "When creating an object that is not a square, the bounding box
around the object is still just a 4 point square... it should be a proper polygon
where all points can be edited."
Source truth: the Pointer/Scale/Mirror overlay always paints the 8-handle
axis-aligned bound box (`app/src/canvas.rs:3000-3043`), while the Subselect tool only
paints and hit-tests anchors for `Shape::Path` and `Shape::Line`
(`app/src/canvas.rs:3045-3135`, `app/src/app.rs:3070-3125`). Auto shapes
(Rectangle/Ellipse/Polygon/Star) therefore show no editable vertices; the polygon is
only reachable through Modify > Convert to Path.
**Proposed fix:** under Subselect, render each vector shape's real vertices
(Polygon: `Obj::polygon_vertices`; Ellipse: axis points; Rect: corners) and, on the
first vertex drag, convert the object to an editable path in the same undo step
(reuse `convert_selected_to_path`, `app/src/app/object.rs:642`), then drag the nearest
resulting node. This must be shape-aware, not a generic rectangle.

## 5. Panels, widgets and dialogs audit (03)

21 panels: roughly one third fully working, most partial, none stubs. P0/P1 issues:
Enter in New Document / Canvas Size / HTML Setup triggers the first button
(Template/Fit/Preview) instead of the primary action. Cancel is not a cancel in
Canvas Size (DPI applied immediately) and Page Setup / HTML Setup / Export HTML edits
live state. Page/state/style/text-style/corner-radius/URL edits bypass undo, while
color and gradient drags create dozens of undo entries. Panel shortcut metadata
disagrees with the real key table, Window menu and About. Path panel buttons map to
the same or wrong actions. Color Mixers tab duplicates Selector.
Widget polish: 10-16 px hit targets, clipped tab labels, nested scroll areas,
overlapping fill/stroke wells, mixed emoji/vector icons.

**Owner-reported:** "When I move/pull out the tools widget, I can move it slightly
(to unsnap it) but focus goes off the grab and I have to re-select to move it."
This is a pointer-capture problem in the panel drag/reparent path
(`app/src/panels/geometry.rs`, `app/src/layout.rs`, `app/src/panels/mod.rs`): when the
tools group changes zone from docked to floating mid-drag, the interactive widget is
re-created under a new id/rect and loses the active drag. **Proposed fix:** keep a
single persistent drag state keyed by panel id (not by dock instance), keep painting
the drag ghost while the pointer is down, and only commit the zone change on pointer
release; never recreate the dragged widget's id mid-gesture.

**Owner-reported:** "If I have a project open, go to the welcome screen and select a
preset... it just overwrites my canvas without a warning... correct behavior is to
open in a new tab."
Root cause found: the Welcome overlay's "Load FireCraft Demo" called
`load_demo_showcase()` directly, which pushes demo objects into the active document
(`app/src/app.rs:5331`). **Fixed in this pass:** added
`load_demo_showcase_preserving_work()` and `start_blank_canvas_preserving_work()`
which reuse the active tab only when it is a single untouched blank document and
otherwise open a new tab; the Welcome buttons now call them
(`app/src/dialogs/splash.rs`). Regression test
`demo_and_blank_canvas_preserve_existing_work_by_opening_a_new_tab` passes.

## 6. Files, formats, MCP and API audit (04)

- File I/O largely working. Layered `.fw.png` round-trips through FireCraft's own
  iTXt payload; native Fireworks interop is lossy (first contour only, text runs
  flattened, bitmaps/polygons/symbols become rectangles, opaque chunks dropped).
  Plain `.png` save silently flattens layers. Save All swallows write errors.
  SVG export drops slices, hotspots, symbols and effects; HTML export emits one
  inline SVG stage with slice anchors, not sliced images. PDF/PSD/AI/HEIC/AVIF and
  MP4/WebM import are missing; MP4/WebM export shells out to ffmpeg.
- Persistence: workspace and documents autosave every 2.5 s with migration backups,
  but recent files, API config and third-party MCP entries are not persisted;
  "crash recovery" is the periodic snapshot.
- CLI (live-tested): `--version`, `--help`, `list-commands` (135 commands),
  `info`, `export`/`convert`, `batch`, `apply` all work. Exported PNG/SVG/HTML from
  the demo document and converted SVG back to PNG successfully.
- MCP (live-tested over stdio): initialize (protocol 2025-06-18), 7 tools
  (info/apply/runScript/export/undo/redo/listCommands), 1 resource
  (`document://current`), command execution, undo/redo, export and error paths all
  work. Two defects: `firecraft.info` returns a nested JSON-RPC envelope as its text
  content instead of the summary (double wrap), and the hand-rolled JSON scanner is
  fragile. MCP also grants unrestricted file read/write and command execution.
- API backend: loopback-only (127.0.0.1) with bearer auth and revocation, disabled by
  default, covered by unit tests. Security issues: a hard-coded default token
  (`fc_local_dev_token`), the token is echoed unauthenticated on `/docs`, token
  regeneration is a predictable XOR of a seed, comparison is not constant-time, and
  the webhook route is a stub.

## 7. Branches

28 non-main branches exist; virtually none are merged into main. The current branch
(`plan/two-tree-editor-consolidation-2026-12`, v0.3.19) is 59 commits ahead and 0
behind main and already contains every release branch (v0.3.17, v0.3.18, 0.3.0,
preview-brand) - those are redundant.

Unmerged work that exists nowhere else (patch-equivalent count vs the current HEAD):
- `feat/post-mvp-execution` / `review/post-mvp-execution`: 21 (old, Nov 24)
- `feat/experiment-merge`: 18 (MCP tests, extension plan)
- `plan/v1-quality-fit-finish`: 16 (docs/plan)
- `work/v1-fit-finish`: 12 (menu grouping, context menu, path handles)
- `research/tooling-reference-audit`: 6 (docs)
- `audit/handoff-2026-12-10`: 4 (GUI checklist / 99 feature tasks)
- `experiment/10x-performance-and-features` and `perf/cow-pixels-and-textures`: 3 each
  (CowPixels, texture cache invalidation)
- `fix/ui-menus-taste-and-quality`: 2 (UI polish)
- `audit/maintainability`: 2
- single-commit branches: startup tab restore, mobile adaptive workspace, dependabot
  graphics bump.

Recommendation: keep the current line as the trunk; cherry-pick or merge the
performance experiment (CowPixels) and the menu/UI polish branches after review;
archive the rest once their docs are harvested. Working tree also has an uncommitted
edit to `docs/archive/planning/release-compaign/Planning.md` and untracked
`assets/screenshots/`.

## 8. AI settings design (05)

Owner asked for endpoint first, key second, Anthropic + OpenAI presets with editable
custom endpoints, and a model dropdown populated from the endpoint. Full design is in
`05-ai-endpoint-settings-design.md`; headline decisions: provider chips only fill the
endpoint (never lock it), model control is an editable combo fed by `GET /models`
(OpenAI) or `GET /v1/models` (Anthropic), request/headers/body are built per API style,
the key stays memory-only (optional OS credential store), and CORS limits in the web
build are diagnosed explicitly. Planned in 5 phases with unit-testable request
builders.

## 9. Suggested priority order

P0 (correctness/data loss): welcome preset overwrite (fixed), canvas rotate content,
Cancel semantics in dialogs, undo coverage for property edits, Save All error
swallowing, Ctrl+D conflict.
P1 (owner-visible UX): polygon/anchor editing under Subselect, tools-drag capture,
menu grouping/shortcut single source, Enter-key primary action, AI endpoint redesign.
P2 (polish): widget hit targets/padding/icon consistency, path-panel button mapping,
model discovery caching, MCP JSON parser and API token hardening.
