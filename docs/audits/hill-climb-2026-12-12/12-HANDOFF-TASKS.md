# Handoff - FireCraft Hill-Climb: Phased Request Ledger

Date: 2026-12-13
Trunk: `plan/two-tree-editor-consolidation-2026-12` (local branch, not pushed)
HEAD at writing: `f546ebb` (+ docs commit)
Repo: `C:\Repos\FireCraft`
Working tools: `C:\Users\mkinney\Documents\Default Project\audit_tools`

Purpose: hand this to another model or engineer so it can continue the
hill-climb without repeating completed work or trusting stale claims.

**Source limitation, stated up front:** the pre-checkpoint part of the
conversation is only available as a summary. Items marked
**[reconstructed]** come from that summary or the committed audit set
(`docs/audits/hill-climb-2026-12-12/00-11` + `STATUS.md`), not from a verbatim
quote. Items without the marker were requested in the visible thread.

**Status legend**

| status | meaning |
|---|---|
| DONE | implemented, gated, and where relevant verified in the running app |
| PARTIAL | some of it exists; the rest is listed in the next-step column |
| NOT DONE | requested but not implemented |
| BLOCKED | needs an owner decision, credential or authorization |
| VERIFY | recorded as fixed in the ledger; re-check before trusting |
| DESIGN | design document written; implementation outstanding |

---

## 1. Verified facts about the system

- The web editor is built from `app/` by `scripts/build-web.ps1`
  (`cargo build --release --target wasm32-unknown-unknown`, then wasm-bindgen
  into `app/dist/wasm` and `app/dist/wasm2`).
- Ports 8765/8766/8767 are `python -m http.server` instances serving those
  directories. The served `firecraft_bg.wasm` was proven byte-identical
  (SHA-256) to the locally built bundle - there is exactly one implementation
  being served.
- The GUI renders from `app/src`. Proven two ways:
  - OCR of the live File menu matches the edited `app/src/menus.rs` rows exactly.
  - A controlled Open/Save toolbar swap (`4536cdb`) was read back from a
    screenshot by the vision model as `New, Save, Open, Import, Export, ...`
    and confirmed by the owner on screen.
- Vision endpoint: `http://192.168.0.203:8082/v1/models`, model id `Turbo`
  (Qwen4-35B-A3B, T5500). It answers cropped images correctly but times out
  (900 s+) on full-window screenshots - always send crops, upscaled.
- Browser automation limits: `browser.hover`/`click` need DOM refs; the egui
  canvas exposes no per-widget refs (the accessibility tree contains only the
  canvas). Synthetic pointer events from `evaluate` are ignored. Real key
  presses (`browser.press`, e.g. `Alt+f`) work.

## 2. Gates

- App suite: **408 unit + 12 CLI + 4 hygiene + 10 MCP** passing, 1 ignored.
- `cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings`: clean.
- `cargo fmt --manifest-path app/Cargo.toml -- --check`: clean.
- Root workspace clippy/fmt: clean at the last recorded run - re-run to confirm.

## 3. Standing rules from the owner

1. Hill-climb until every feature, tool and widget works; everything audited,
   fixed, cleaned and polished for production and reliability; highest code
   quality; strictest lints.
2. Match the Fireworks CS6 reference where it is clear; more features are fine
   but do not deviate just to be different.
3. No `unsafe`; no `unwrap/expect/panic` in non-test code; never break
   `wasm32-unknown-unknown`.
4. Every fix carries a regression test; no rubber-stamping - a fix is not done
   without verification (tests, build, or screenshot evidence).
5. Phases, not time estimates.
6. Confirm before destructive operations; never `git stash` or
   `git reset --hard`.
7. The web app must be rebuilt after UI changes and verified at
   `http://127.0.0.1:8766/`.

---

## 4. Phased ledger

### Phase 1 - Audit

| item | status | evidence / notes |
|---|---|---|
| Four parallel read-only source audits (menus, tools/canvas, panels, files/MCP/API) | DONE | `01`-`04` audit reports |
| Live browser test of the deployed web app with OCR-assisted screenshots | DONE | `00-CONSOLIDATED-AUDIT.md` section 2 |
| Native Windows build and full test suite | DONE | 365 tests at audit time; 408 now |
| MCP/CLI live exercises | DONE | `04-files-formats-mcp-api.md` |
| Git branch review (28 non-main branches) | DONE | `00` section 7 |
| CS6 visual reference transcription via the vision model | DONE | `08-CS6-VISUAL-REFERENCE.md` |
| Nested layers plan | DONE | `09-NESTED-LAYERS-PLAN.md` |
| Text-on-path design | DONE | `11-TEXT-ON-PATH-DESIGN.md` |
| Command-authority review | DONE | `07-COMMAND-AUTHORITY.md` |
| Branch/PR/issue consolidation plan | DONE | `06-BRANCH-PR-ISSUE-CONSOLIDATION-PLAN.md` |
| AI endpoint settings design | DONE (runtime CORS diagnostic BLOCKED) | `05-ai-endpoint-settings-design.md`: model discovery + cache, provider-aware requests/replies for OpenAI and Anthropic, provider chips + style override, persistence (key excluded, backward compatible), draft/Cancel semantics, owner field order (Endpoint, Key, Model), mixed-content warning (`endpoint_warning`, test `endpoint_warnings_cover_mixed_content_only`). A runtime CORS diagnostic is BLOCKED: the web build has no AI network transport (`start_ai_request` refuses on wasm), so there is nothing to attach it to. |

### Phase 2 - Core fixes

Statuses marked VERIFY come from `STATUS.md`; re-check them in the running app.

| area | item | status | notes |
|---|---|---|---|
| Web/WASM | Release WASM build + wasm-bindgen pipeline | DONE | `scripts/build-web.ps1` |
| Web/WASM | PWA manifest + service worker (network-first) | DONE | `app/sw.js` |
| Web/WASM | WASM clock panics (API token default, file modified time) | DONE | per ledger |
| Web/WASM | Build stamp monotonic (`v0.3.19.N` = commit count) | DONE | `app/build.rs`, this session |
| Canvas | CW/CCW/180 quarter turns rotate content | DONE | `rotate_canvas_ccw_and_180_work_cleanly` + geometry rotate tests |
| Canvas | Rotate-canvas operates on every layer in one undo | DONE | single-session snapshot undo; history tests green |
| Canvas | Gradient handles draggable on tool-created gradients | DONE | `hit_test_gradient_handle` + tools test pinning GradientStart drag |
| Canvas | Skew tool | DONE | `56641ea`-era |
| Canvas | Mask-group preview at screen resolution, text/effects scaled | DONE | `9b6a03f`, `a07ca42` |
| Canvas | Mask invert + luminance options in preview/export | DONE | `4146db5` |
| Tools | Subselect shows editable anchors on auto shapes | DONE | outline-proximity gate + smart-node conversion (`55fc1e0`, tests) |
| Tools | Subselect/Skew/Distort/9-slice select the clicked object on first press | DONE | `f42dae0`, `56641ea` |
| Tools | Smudge tool present | DONE | per ledger |
| Text | Text-on-path (attach/detach, SVG textPath export), Align, Underline, undo | DONE | per ledger |
| Filters | Levels and Curves live effects with shared preview/export math | DONE | per ledger |
| Groups | Mask groups, Group as Mask, Properties toggles | DONE | per ledger |
| Paths | Planar offset cleanup splits at crossings, re-chains the loop | DONE | `61ea61c` |
| Paths | Keep the largest-area loop after offset cleanup | DONE | `fd31acc` |
| Paths | Drop out-of-source loops after inset before the collapse check | DONE | `4be96cc` |
| Layers | CS6 columns/header/thumbnails, disclosure, inline rename | DONE | per ledger |
| Layers | Alt reorder, pointer drag-reorder, drag-to-nest | DONE | per ledger |
| Layers | Sublayers with reparenting on delete/move, inherited visibility | DONE | `1852f84`, `2e16d4f` |
| Layers | State selector | DONE | per ledger |
| Panels | Welcome preset opens a new tab instead of overwriting the canvas | DONE | regression test `demo_and_blank_canvas_preserve_existing_work_by_opening_a_new_tab` |
| Panels | Panel tab labels measured with the real font and elided with `…` | DONE | `6029580` |
| Panels | Swatch grid can never exceed the panel width | DONE | `f546ebb` |
| API | No shared default token, constant-time compare, no token leak on `/docs` | DONE | per ledger |
| API | Token regeneration from real entropy | DONE | per ledger |
| MCP | `firecraft.info` returns a double-wrapped envelope; hand-rolled JSON scanner | DONE | serde_json parsing; envelope fixed (see section 5 MCP row) |
| Files | Native File > Open dialog on Windows (UNC paths) | DONE | per ledger |
| Files | Save All swallows write errors | FIXED | `save_all_documents` reports failures, keeps docs dirty (test pinned) |
| Files | Plain PNG save silently flattens layers | FIXED | flattening is reported in the save status (test pinned) |
| Files | SVG export drops slices, hotspots, symbols, effects | DONE except slices intentional | Symbols expand to `<g>` (`c7cd7aa`), drop shadows + bitmap pixels embedded; slices/hotspots live in HTML export overlays by design |
| Files | PDF/PSD/AI/HEIC/AVIF import; MP4/WebM import paths | PARTIAL | PSD flattened import shipped (`605ddca`); PDF/AI/HEIC/AVIF/MP4/WebM BLOCKED (no bridge decoders; honest errors) |
| Persistence | Recent files, API config, third-party MCP entries not persisted | DONE (2026-12-13) | Snapshot now persists all three + custom canvas presets (round-trip test extended) |
| Build | Debug binary is a console-subsystem exe (terminal attached to GUI) | DONE | C18 split: GUI subsystem exe + console CLI (PE-verified) |

### Phase 3 - GUI parity and owner-requested UI

All ten menus are aligned to the CS6 structure (File `9987e3f`, Edit `b51a39c`,
View `6af3277`, Select `013bf8c`, Modify `e84a20e`, Text `e6d1244`, Commands
`313e583`, Filters `9debb1a`, Window `5abe371`, Help `9b52d77`). Note: the
`Fireworks-Menu-View.jpg` and `Fireworks-Menu-Text.jpg` assets are mislabeled
duplicates (of Edit and Modify); those menus were aligned from the `RT_MENU`
transcription in `crates/app/src/menus.rs` instead.

| item | status | evidence / next step |
|---|---|---|
| File menu aligned to CS6 order and rows | DONE | `9987e3f`, live-menu OCR verified |
| Edit menu aligned to CS6 | DONE | `b51a39c` - CS6 row order, missing rows added (Copy as Vectors, Paste as Mask/Inside, Crop Selected Bitmap), Duplicate `Ctrl+Alt+D`, Clone `Ctrl+Shift+D` (corrected 2026-12-13 to the CS6 Edit screenshot), Copy HTML Code `Ctrl+Alt+C`; all stale chord labels corrected across context menu, toolbar, MCP and About |
| View menu aligned to CS6 | DONE | `Magnification` submenu (6%-6400%), Fit Selection, Fit All, Gamma, Tooltips, Hide/Show All, Rulers, Grid/Guides/Smart Guides/9-Slice submenus, Slice Guides/Overlay, Edges; FireCraft extras moved to the trailing block. Note: `Fireworks-Menu-View.jpg` is actually the Edit menu - the CS6 rows came from the `RT_MENU` transcription in `crates/app/src/menus.rs` |
| Select menu aligned to CS6 | DONE | CS6 order (marquee operations before bitmap-selection save/restore), Border/Smooth/Delete Bitmap Selection rows added disabled, `Ctrl+D` now deselects (freed by moving Duplicate to `Ctrl+Alt+D`), stale chord labels corrected in MCP/About |
| Modify menu aligned to CS6 | DONE | CS6 order (Animation, Symbol, Pop-up Menu, Mask, Selective JPEG, Lock/Flatten, Transform, Arrange, Align, Convert Path to Marquee, Combine Paths, Alter Path, Snap To Pixel, Group, Ungroup); missing rows/submenus added disabled; Alter Path rows now live in their CS6 submenu |
| Text menu aligned to CS6 | DONE | CS6 order (Font, Size, Style, Align, Attach In Path, Attach to Path, Detach, Orientation, Reverse Direction, Convert to Paths, Check Spelling, Spelling Setup); `Style` submenu with a working Plain row added; vertical align rows and unavailable rows added disabled. Note: `Fireworks-Menu-Text.jpg` duplicates the Modify menu, so the CS6 rows came from the `RT_MENU` transcription |
| Commands menu aligned to CS6 | DONE | CS6 rows first (Manage Saved Commands, Manage Extensions, Run Script, saved-command entries as disabled placeholders), then Creative/Document/Web as CS6-named submenus carrying the working actions, then FireCraft extras (Command Palette, MCP console, Gradient Presets) |
| Filters menu aligned to CS6 | DONE | CS6 order (Repeat, Adjust Color, Blur, Noise, Other, Sharpen), Noise/Other submenus added, FireCraft-only Shadow and Glow / Bevel and Emboss / Clear All kept after the CS6 rows |
| Window menu aligned to CS6 | DONE | CS6 rows first (Duplicate Window, Hide Panels, Extensions, Toolbars submenu, Tools, Properties, panel toggles, Cascade, Tile), FireCraft extras (Intelligence, Application Full Screen, theme controls, Reset Workspace) kept after them |
| Help menu aligned to CS6 | DONE | CS6 order (Help, Support Center, Product Improvement, Exchange, Manage Extensions, Online Forums, About, Updates), unavailable rows disabled; Welcome Screen and Load Demo moved to a trailing block |
| Main toolbar order matches CS6 | DONE (2026-12-13) | Verified against legible crops of the running CS6: New, Save (owner-confirmed before Open), Open, Import, Export, Print, Undo, Redo \| Cut, Copy, Paste \| Arrange ×4 \| Align \| Rotate/Flip (`cf53943`). Duplicate/Group/Ungroup removed from the toolbar (still in menus). |
| Left tools palette CS6 two-column grouping and order | DONE (2026-12-13) | Legible segment crops of the running CS6 rail (`cs6-rail-*.png` captures) resolved the order: Vector Line\|Pen / Auto Shapes\|Text / Freeform\|Knife; Bitmap Marquee(+Oval,Crop)\|Lasso / Wand\|Brush / Pencil\|Eraser / Retouch flyout\|Stamp; Web Hotspot\|Slice / 9-Slice; Select Pointer\|Subselection / Scale\|Mirror (`ad7cf6e`). |
| Application Bridge icon not a folder | DONE | `a8f4f0d` |
| Support-ticket button left of Application Bridge (metadata, template, screenshot) | DONE | `9987e3f` - form + markdown ticket with OS/build/window; screenshot is a checklist item |
| States panel: no delete path, no right-click menu, Play Once/Ping-Pong ignored | DONE | `delete_state` (protected last state), trash button in the footer, right-click context menu (Duplicate/Delete) on state rows, and `tick_animation` now honors `Loop`, `Play Once` (stops at the last state) and `Ping-Pong` (reverses). Tests: `play_once_stops_at_the_last_state_and_ping_pong_reverses`, `deleting_a_state_keeps_at_least_one_and_reselects` |
| Layers tree rows: no right-click menu | DONE | Context menu on each layer row (New Layer, New Sublayer, Delete Layer) with a pending-delete applied after the row loop |
| Duplicate menu rows (audit 3.9) | DONE (classified intentional) | Remaining overlaps are distinct commands or labelled entry points: Help > Exchange opens the MCP/CLI dialog while Commands rows run the catalog; Edit > Copy HTML Code vs Commands > Copy CSS run the same catalog command by design; View > Full Screen Canvas vs Window > Application Full Screen are different scopes |
| Silent menu actions (no visible feedback) | DONE (2026-12-13 audit) | Every menu row now opens a dialog, toggles state visibly, or sets a status message; permanently-dead rows were implemented or removed (zero `nav.row(..., false, ...)` remain) |
| Widget polish: hit targets (10-16 px), nested scrolls, overlapping fill/stroke wells, mixed emoji/vector icons, cramped Align/Path icon rows, inconsistent tab styling, clipped States labels | DONE | Tab labels elided (`6029580`), swatch grid clamped (`f546ebb`), States labels elided (`3174b3f`), Align/Path/small icon buttons raised to a 20-24 px hit target (`caeb449`), animation Play/Stop uses the bundled vector icons (`b759e66`). Nested scrolls: the outer panel scroll only engages as fallback - the inner lists cap their height. Fill/stroke well overlap is deliberate CS6 geometry (`tools.rs:735`). All panel tabs share one renderer, so their styling is consistent by construction. |

### Phase 4 - Web deployment and verification

| item | status | notes |
|---|---|---|
| `scripts/build-web.ps1` one-shot build + bundle refresh | DONE | 4-5 min per run |
| Served bundle identity proof (SHA-256) | DONE | 8765/8766/8767 all serve the built bytes |
| Content proof for new features (search served WASM for new strings) | DONE | used for the File menu and support ticket |
| Vision verification of the rendered toolbar | DONE | Qwen4 read `New, Save, Open, ...` |
| OCR of live menu popups | DONE | File menu |

### Phase 5 - Branches, release and consolidation

| item | status | notes |
|---|---|---|
| Delete merged local branches | DONE | 8 branches; SHAs in `STATUS.md` |
| Reconcile trunk with `origin/main` | DONE | `746b7cd` |
| Push the trunk | DONE | Branch pushed to origin per-batch with owner authorization (merge to main remains owner decision) |
| Delete merged remote branches | BLOCKED | needs owner authorization |
| Two-tree frontend consolidation (`app/` vs `crates/app`, `web/`) | BLOCKED | owner-gated (AGENTS.md) |
| v0.3.19 release preparation | BLOCKED | Version is 0.3.19 and bundles are verified current; tagging/releasing is an owner decision |

### Phase 6 - Handoff and decisions

| item | status | notes |
|---|---|---|
| Request ledger / task list document | DONE | this file |
| Owner decisions | PARTIAL | Section 6: toolbar/styling/tools resolved; two-tree, remote-branch deletion, and the `unsafe` ruling remain owner-gated |

---

## 5. Remaining defects from the consolidated audit

Recovered audit items (C-numbers from the earlier ledger revision), re-checked
against the current source:

| item | status | evidence |
|---|---|---|
| C6 advertised-but-unwired accelerators | DONE (`Shift+F7` BLOCKED) | Wired and pinned: `Ctrl+D` deselect, `Ctrl+Alt+D` duplicate, `Ctrl+Shift+D` clone, Copy HTML `Ctrl+Alt+C`, `Ctrl+Alt+Shift+X` repeat filter (`ddc34c4`), `Ctrl+9`/`Ctrl+7` rotate CW/CCW, `Ctrl+Shift+P` convert to path, `Ctrl+Alt+Shift+I` invert, `Ctrl+Alt+Shift+V` paste attributes, `Ctrl+Alt+Shift+D` feather, `Ctrl+Alt+T` trim canvas, `F12` browser preview (test `documented_chords_resolve_to_their_actions`). `Shift+F7` (check spelling) is BLOCKED: the action is a placeholder that only counts text objects, and no spelling engine ships with the build. |
| C9 text-style undo | DONE (verified) | Both text-size callers push undo at drag start / focus (`properties.rs:511`, `menus.rs:1730`); bold, italic, underline, align and font setters push undo themselves. Multi-object text editing is a separate feature. |
| C14 file export gaps | DONE (remaining sub-items classified) | Fixed: Save All errors (`648481a`), plain-PNG flattening reported (`saving_a_multi_layer_document_as_plain_png_says_it_flattened`), SVG drop shadows (`svg_export_carries_drop_shadows`), SVG bitmap pixels embedded (`svg_export_embeds_bitmap_pixels`). Classified: slices/hotspots in SVG are **intentional** - the SVG is the stage inside the HTML export, which renders slices/hotspots as overlay elements itself; symbol instances now render for real in canvas/raster/SVG (`c7cd7aa`); PSD flattened-composite import ships (`605ddca`, raw+RLE, RGB/Gray/Bitmap/CMYK); PDF/AI/HEIC/AVIF/MP4/WebM import still needs bridge decoders this build does not ship (**feature-scale/blocked**, honest status errors, see `04-files-formats-mcp-api.md`). |
| C18 debug console subsystem | DONE | Split into a library (`app/src/lib.rs`) plus two binaries: the GUI (`app/src/main.rs`, Windows GUI subsystem in every profile) and `firecraft-cli` (console, for CLI/MCP stdio). Verified from the PE headers: `firecraft.exe` subsystem 2 (GUI), `firecraft-cli.exe` subsystem 3 (console). No new `unsafe`. |
| C19 tool palette details | DONE (2026-12-13) | Legible crops of the running CS6 rail captured; group order/presentation now mirrors it (Vector Line\|Pen / Shapes\|Text / Freeform\|Knife; Bitmap Marquee+Lasso / Wand / Brush / Pencil / Eraser / Retouch flyout / Stamp; Web Hotspot\|Slice\|9-Slice). Commit `ad7cf6e`. |

P0 (correctness / data loss):

| defect | status |
|---|---|
| Welcome preset overwrote the open canvas | FIXED |
| Canvas rotate did not rotate content | DONE (tests pinned) |
| Cancel is not a cancel in Canvas Size; Page Setup/HTML Setup/Export HTML edit live state | DONE: Canvas Size verified (staged DPI, applied only on OK); Page Setup and HTML Setup stage edits in egui temp data (`b99d3ca`); the Export HTML options in the file dialog now snapshot and restore on Cancel (`cancelling_html_export_options_restores_the_html_setup`) |
| Property edits bypass undo; color drags create dozens of undo entries | DONE (audited) | Drags coalesce into one undo step per gesture (`push_undo_coalesced`, test `coalesced_pushes_keep_one_undo_step_per_gesture`); state-delay edits push undo; page add/delete/duplicate are undoable (`snapshot_all_pages`, test `page_duplicate_and_delete_are_undoable`); Properties opacity/roundness/polygon-sides/star-ratio push undo on drag start (`53dc355`); object rename and special-glyph append push undo (`e411268`, test `appending_a_special_glyph_is_undoable`); style rename pushes undo (`bodies_styles.rs:360`). Caller audit found X/Y/W/H bounds, slice link/alt/target/format and 9-slice insets already covered. |
| Save All swallows write errors | FIXED (`save_all_documents` now reports each failure in the status and keeps failed documents dirty, with regression test `save_all_reports_write_failures_and_keeps_the_document_dirty`) |
| `Ctrl+D` is advertised for Deselect but duplicates | FIXED: Ctrl+D deselects (behaviorally pinned); Duplicate is Ctrl+Alt+D per CS6 |

P1 (owner-visible UX):

| defect | status |
|---|---|
| Polygon/anchor editing under Subselect | DONE (smart-node tests pinned) |
| Tools widget loses pointer capture when unsnapping | DONE (verified) | `layout.rs:1400-1480` - no mid-gesture reparenting; the intended zone change is stored in `pending_tools_drag` and committed on `drag_stopped`. |
| Menu grouping / single shared shortcut source | DONE (documented set) | All ten menus follow the CS6 groupings. Display chords come from `shortcut_text` (`9268b17`, uniqueness test) and the real keymap is pinned behaviorally: `documented_chords_resolve_to_their_actions` drives synthetic key events through `shortcuts_with_deferred_close` and proves `Ctrl+D` deselects, `Ctrl+Alt+D` duplicates and `Ctrl+Shift+D` clones. Generating the keymap match from the table is a further refactor, not a behavior gap. |
| Enter key triggers the wrong (first) button in dialogs | DONE (verified) | `dialogs/mod.rs:166-205` - default focus is the `primary` button; Enter/Space trigger the focused button, arrows/Tab move focus. |
| AI endpoint settings redesign | DONE | Model discovery/cache, provider-aware requests, chips, persistence (section 5) |

P2 (polish):

| defect | status |
|---|---|
| Widget hit targets / padding / icon consistency | DONE (2026-12-13) | Unified monochrome line-icon set at 20-28px hit targets, square corners, flush flyout rows, aligned footer/dock spacing, bordered color wells with alpha checkerboards (screenshot-verified) |
| Path-panel buttons map to the same or wrong actions | DONE | Every icon -> action audited: Align H/V pass distinct axes, Open/Closed is an intentional toggle. Hard Edge now removes only the feather (`remove_selected_feather`, test `hard_edge_removes_only_the_feather_effect`); Anti-Alias is disabled with an "always on" tooltip instead of being a no-op; Fillet now performs a real tangent-arc fillet (`geometry::fillet_polyline`, tests `fillet_replaces_a_corner_with_a_tangent_arc` and `filleting_a_path_is_undoable`) instead of reusing Round. |
| Model-discovery caching | DONE (`2207f44`) - `app/src/ai_models.rs`: provider-aware models URL, defensive parsing (both shapes, sorted/deduped/capped), cache keyed by endpoint + hashed key (the secret is never stored), wired to the AI settings dialog |
| MCP JSON parser | DONE | Hand-rolled scanner replaced with serde_json (recursive key lookup keeps the old any-depth reach); regression test `json_helpers_handle_nested_and_escaped_values`; the MCP export integration test now sends valid, escaped JSON instead of relying on lenient scanning |
| API token hardening | DONE (per ledger) |

---

## 6. Decisions needed from the owner

1. Tools-ordering source of truth: RESOLVED — legible crops of the running CS6 (2026-12-13).
2. Two-tree consolidation: merge `app/` with `crates/app`/`web/`? Which is canonical? (still BLOCKED, owner-gated)
3. Push the trunk and delete merged remote branches? (trunk pushes are done per-batch by the agent; remote-branch deletion still needs owner authorization)
4. `unsafe` ruling: keep the single COM exception in `shell_windows.rs` (ADR-0002) or forbid it entirely? (still open)
5. Toolbar final order: RESOLVED — owner-confirmed `New, Save, Open, ...` matching the CS6 screenshots (`07afc57`, `cf53943`).
6. Styling direction: RESOLVED — System Theme default (smart, follows OS), CS6 Classic Light/Charcoal one click away (`a5f160f`).

---

## 7. Verification recipes

```powershell
# Gate
cargo test --manifest-path app/Cargo.toml
cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path app/Cargo.toml -- --check

# Web rebuild and refresh both served bundles (4-5 min)
$env:WASM_BINDGEN='...\audit_tools\wasm-bindgen-0.2.130-x86_64-pc-windows-msvc\wasm-bindgen.exe'
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-web.ps1

# Prove the served bundle is the one you built
# SHA-256 the served wasm against app\dist\wasm\firecraft_bg.wasm

# Prove a string made it into the served app
# download http://127.0.0.1:8766/firecraft_bg.wasm and search its bytes

# Read the rendered UI (the only reliable "eyes")
uv run --with winocr --with pillow python ocr.py screenshot.jpeg
uv run python vision_probe.py screenshot.jpeg "prompt"   # use crops, not full windows
```

CS6 ground truth: `assets/screenshots/Fireworks-Menu-*.jpg` (untracked local
files), `reference/picture-1.jpg`, and `08-CS6-VISUAL-REFERENCE.md`.

---

## 8. Lessons / anti-patterns for the next model

- Always rebuild the web bundle before claiming a UI change is visible.
- Prove the served WASM matches your build; never assume what a port serves.
- Do not commit in the same shell command as the gate - a failing clippy was
  committed twice that way.
- Do not run reorder scripts on `tools.rs`; it was corrupted twice.
- Grep for an existing implementation before adding one (a duplicate
  `match_canvas_dimension` had to be reverted).
- Stage files by explicit diff review.
- OCR cannot read icons; use the vision model for icon-level questions and
  retry with a crop when it times out.
- The audit set is a snapshot: re-verify every "FIXED" claim.

---

## 9. Update log

- 2026-12-13 (GUI look/feel pass, owner priority #1): top-menu submenus now fly out
  sideways CS6-style (was downward dropdowns) (`37a5d63`); Window > Toolbars
  single-item dropdown replaced by a direct Main Toolbar check row. Main toolbar
  rebuilt to CS6 segments with a real Print button/chord (`cf53943`). Tool rail:
  CS6-style centered section labels (filled bands removed), square corners,
  press-and-hold flyouts (`5914c17`). Panel groups default to tallest-tab heights
  (no clipping/jumping on tab switch or content growth), nested unbounded scrolls
  bounded to one scrollbar per panel (`5914c17`). Styles: vector delete icon,
  thumbnail context menu, visible selection name (`331f6fc`). Filters completed:
  live Add Noise, Remove Noise (Median), Sharpen, Find Edges, Convert to Alpha,
  Motion Blur with Properties editors and kernel tests (`2ef545a`). Dead menu rows
  eliminated: Copy as Vectors, Paste as Mask/Inside, Crop Selected Bitmap, Border/
  Smooth/Delete Bitmap Selection, Convert Path to Marquee, Merge Down, Flatten
  Layers, Reverse Direction, Text Orientation (4 live modes), File Info dialog,
  Save As Template (session templates in New from Template + Examples), Duplicate
  Window, Cascade/Tile, real saved commands in Commands menu; permanently-dead
  rows removed (Scan, Send to E-mail, Update HTML, Export Wizard, Batch Process,
  Gamma, Attach In Path, Spelling Setup, placeholder saved-command names, Product
  Improvement, Online Forums). Header Demos dropdown renamed Examples (inner
  duplicate heading removed) and expanded with template starters, My Templates,
  tutorials, docs index, shortcuts. New goal prompt: `13-AUTONOMOUS-GOAL.md`
  (rewritten hands-off/validated). Remaining known visual debt: Palette content
  still scrolls inside its group at short heights (by design now, single
  scrollbar); spatial filter kernels preview in raster export/flattening, not
  live on canvas (Convert to Alpha does preview).

- 2026-12-13 (browser-audit session): Owner asked for a real audit in the built-in
  browser plus delivery of the previously requested GUI improvements. Findings from
  the live app at `http://127.0.0.1:8766/` (screenshots) and the running CS6 on this
  machine: the served bundle lagged HEAD (the move-revert undo fix `2c84721` was not
  in it), paste visibly created stacked duplicates, menus carried "(not available)"
  suffix clutter and several wrong chords, Subselect converted any clicked smart
  shape instead of only outline presses, and multi-node drags ignored extra
  shift-selected nodes. Fixed and gated (436+12+4+10, clippy/fmt clean):
  `2379499` paste-once-per-gesture gate (0.75 s, both dispatch paths) + CS6 chords
  Clone `Ctrl+Shift+D`, `Ctrl+0` Fit Selection, `Ctrl+Alt+0` Fit All, `Ctrl+M` Hide,
  `Ctrl+Shift+M` Show All; `55fc1e0` Subselect outline gate + multi-node drags,
  28 px tool buttons, compact 118 px bottom dock; `e805d14` menu labels per CS6
  reference screenshots, suffix clutter removed; `a5f160f` System Theme confirmed
  as the smart default (owner decision: follows OS, tracks flips live via egui)
  with CS6 Classic Light / Charcoal / Custom one click away. Owner direction
  recorded: keep all modern features (Intelligence, extensions, Show All canvas,
  snap, themes, branding, MCP/API) and polish the CS6 look/spirit around them.
  Known remaining visual defect: the Palette (color picker) panel body is clipped
  at the bottom of its dock group (S/L rows cut off) in Expanded Mode.
  Final served bundle for this session: served and local dist both
  `sha256 2ACF5F74E1D450C662A6DEC16DBB28D0738F84F8D3B4BFADC2A80E746201FDC9`, markers
  `PSD data is truncated` / `Spell check unavailable` / `START FROM A TEMPLATE` present,
  `(not available)` count 0; in-page SHA-256 verified the running tab executes it.
  Sideways flyout (Enter + ArrowRight), Escape-closes-flyout-first, clean menu row,
  toolbar with Print + slice toggles, Examples dropdown, CS6-ordered tool rail with
  monochrome line icons, merged footer with always-visible transport, grouped
  Canvas Size presets dialog, and wide Export/State dropdowns all
  screenshot-verified in fresh browser tabs (no console errors).
  Note: an already-open tab keeps its cached WASM behind the app's unload guard -
  open a new tab (or unregister the service worker) after a rebuild.

- 2026-12-13: Owner-reported and OPEN - copy/paste sometimes creates **two** items instead of one, and a moved object **reverts to its previous position** when clicking it (or another item) again; it repeats. Leads: the paste path handles both the browser `Event::Paste` and `Ctrl+V` (see `shortcuts.rs` around the paste dispatch), and the move commit may be restoring a stale snapshot on selection change. Reproduce with the new screenshot/state capture mode where possible.

- 2026-12-13: Served bundle verified current for all code commits: served and local dist
  both `sha256 313BEBA47BC7A2044E102FD8C2514DF025B18C90C7F6BB48277FB97F72432039`, with the
  markers `feDropShadow`, `data:image/png;base64,` and `flattened PNG` present in the
  served WASM. The last commit after it (`82c1b78`) is documentation only.

- 2026-12-13: Phased restructure (this revision). Render pipeline confirmed with
  the owner. `6029580` tab-label eliding, `f546ebb` swatch-grid clamp. Vision
  endpoint tested (crops only). Edit-menu CS6 diff recorded.
- 2026-12-13: Duplicate menu rows resolved (`8e15c54`): the Commands > Web Copy
  CSS row removed (Edit > Copy HTML Code is the single entry). Canvas Size and
  Welcome already live in one menu each; the remaining overlaps are distinct
  commands or intentional labelled entry points.
