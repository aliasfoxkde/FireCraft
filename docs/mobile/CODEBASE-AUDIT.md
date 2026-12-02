# Mobile and Responsive Codebase Audit

**Audit date:** 2026-12-01  
**Current experiment baseline:** 01aac06d1112dc284097e25410377ff6cff6eb53  
**Reference release:** v0.3.13, 2026-11-28  
**Destination main inspected:** fdc0e282751527e3fe43133e8d0477c9317539e1  
**Audit type:** GitHub source/document inspection; not a local build, runtime test, physical-device test or security review.

## 1. Executive assessment

The experiment already has a real WASM application, a professional editor shell, useful compact-width fixes and an egui test harness. It is nevertheless desktop-first.

The principal gap is not CSS. The browser editor is an eframe/egui application rendered into a single HTML canvas. Menus, panels, dialogs, tool palettes and canvas controls are drawn by Rust/egui. CSS can size the canvas and browser-owned overlays, but cannot independently reflow controls inside the canvas.

The correct solution is an adaptive egui workspace plus a small browser-platform adapter for capabilities egui does not expose, or does not expose with sufficient fidelity.

Do not create a second HTML/React editor. Do not treat smaller fixed desktop panels as a phone UX.

## 2. Repository identity and migration risk

### Current experiment implementation

Repository: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment

The inspected main revision is 01aac06d1112dc284097e25410377ff6cff6eb53. Its app manifest declares eframe 0.37 and egui 0.37. The current release observed is v0.3.13.

Key paths:

| Path | Current responsibility |
|---|---|
| app/Cargo.toml | eframe/egui and WASM-specific dependencies |
| app/src/main.rs | Native startup and eframe WebRunner startup |
| app/index.html | Browser canvas shell, viewport meta, canvas CSS and WASM bootstrap |
| app/src/app.rs | FireCraft state, document view, workspace fields, fit calculation and commands |
| app/src/app/edit.rs | Editing helpers and existing full-screen canvas toggle |
| app/src/layout.rs | Workspace composition and keyboard shortcuts |
| app/src/layout/chrome.rs | Document tabs and canvas footer controls |
| app/src/menus.rs | Ten CS6 menus and dropdown rendering |
| app/src/canvas.rs | Canvas rendering, pointer processing, selection, drawing and context menu |
| app/src/panels/tools.rs | Tool strip, grouped tools and flyouts |
| app/src/panels/ | Existing docked panel implementations |
| app/src/dialogs/ | New-document, file, settings and other dialogs |
| app/src/harness.rs | Headless layout/interaction harness |

Source links:

- [App manifest](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/Cargo.toml)
- [App state](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/app.rs)
- [Layout](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/layout.rs)
- [Menus](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/menus.rs)
- [Canvas](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/canvas.rs)
- [WASM startup](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/src/main.rs)
- [Browser shell](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/blob/main/app/index.html)

### Destination repository architecture

Repository: https://github.com/aliasfoxkde/FireCraft

The inspected destination main is fdc0e282751527e3fe43133e8d0477c9317539e1. Its architecture is not path-identical to the experiment. It has a multi-crate Rust workspace under crates/, including app, engine, doc, compose, io, vector, raster, scripting and supporting crates, plus a web crate under web/src/.

PR #189 was confirmed merged on 2026-11-26. Do not treat older task-board wording saying it is in flight as current status.

**Required migration rule:** mobile implementation targets the post-consolidation application architecture. The experiment source is the behavioral/implementation reference until the migration crosswalk proves where each behavior now lives. Do not blindly port app/src paths or merge a second document model.

### WebOS is separate

Repository: https://github.com/aliasfoxkde/ArtCraft-WebOS

WebOS is a React/Vite browser desktop with its own app registry, shell, iframe integration, app lifecycle, IndexedDB-backed Files service and permissions boundary. It is not the FireCraft frontend and is not part of the FireCraft Rust workspace.

Relevant references:
- docs/architecture/overview.md
- docs/architecture/bridge.md
- docs/planning/INTEGRATION-MOBILE-AGENT-PLAN.md
- issue #37, local-first productivity beta

The WebOS shell's phone presentation and FireCraft's own mobile presentation are separate responsibilities. WebOS decides how the app window occupies the host workspace. FireCraft decides how its editor adapts inside the app viewport.

## 3. Verified current implementation details

### Canvas sizing and fit

In experiment app/src/canvas.rs, the canvas renderer assigns the live canvas rectangle size to app.canvas_size. It then consumes app.pending_fit and calls apply_fit_from_canvas() when a fit is pending.

This is the correct measurement point: the application knows the actual available canvas dimensions after surrounding panels and toolbars have been composed.

In experiment app/src/app.rs:
- fit_in_window() calls apply_fit() and updates status.
- apply_fit() computes zoom from page width/height and canvas width/height.
- The fit uses a 90% content margin.
- It resets view pan to zero.
- apply_fit_from_canvas() calls the same calculation once the live canvas rectangle is known.

The calculation is equivalent to:

~~~rust
let zoom = ((canvas_width * 0.90) / page_width)
    .min((canvas_height * 0.90) / page_height);

self.set_zoom(zoom);
self.doc.pan = Vec2::ZERO;
~~~

**This is the mandatory initial zoom/reflow foundation.** Do not replace it with 50%, 75%, a device-specific factor or a second mobile-only formula.

Two similarly named commands have different semantics:

- Fit in Window changes view zoom/pan to fit the existing page inside the available viewport.
- Fit Canvas to Contents computes object bounds, moves objects and changes page/document width and height.

The second operation is a document edit. It must never be used as responsive viewport fitting.

Current experiment startup initializes the first document at zoom 0.50. Replace that fixed initial policy with a first-frame fit request after the actual canvas rectangle is measured.

### Document dimensions

Experiment app/src/constants.rs declares DEFAULT_WIDTH 1920 and DEFAULT_HEIGHT 1080. This is landscape 16:9.

The mobile portrait equivalent is **1080×1920**, not 1920×1080. The latter is landscape.

New-document defaults may follow workspace profile. Existing documents must never be silently rotated, resized, cropped or rewritten when a user rotates the device or changes profile.

### Existing menus

Experiment app/src/menus.rs declares ten top-level menus: File, Edit, View, Select, Modify, Text, Commands, Filters, Window and Help.

The compact-header test is a simple width check below 900 logical points. The compact header removes some utility controls but still uses all ten menu labels.

Menu rows are approximately 20 points high. Popup width is forced into a 252–268 point range. The File menu includes document, import/export, preview, page, print, console and exit commands.

This is not a reliable phone menu. File needs grouped navigation and a viewport-bounded scroll area or dedicated mobile sheet, while preserving every command.

### Workspace composition

Experiment app/src/layout.rs currently composes:
- 26-point top menu panel.
- 28-point main toolbar.
- 22-point status bar.
- Bottom Properties inspector, typically 118–340 points.
- Tools rail, 40 points collapsed or 90 points expanded.
- Right dock and stacked groups with desktop-oriented widths.
- Central tabs, canvas and 24-point canvas footer.
- Optional floating panels and canvas windows.

There are existing compact-width fixes and a Netbook Mode preset. They are useful foundations, not a complete phone/tablet profile.

The headless layout harness covers 1360×860 and 960×640. Keep those tests; add the phone/tablet matrix.

### Canvas-only restoration defect

Experiment app/src/app/edit.rs has toggle_full_screen_canvas(). Entering hides tools, right panels, bottom inspector and main toolbar.

Exiting unconditionally restores those four widgets as visible. That loses the user's previous workspace configuration.

Replace this with a snapshot of the pre-immersive workspace and restore it exactly. Include new mobile presentation controls in the snapshot.

### Canvas pointer path and long-press conflict

Experiment app/src/canvas.rs reads primary pressed/down/released, decided drag, secondary click, middle-button state, pointer delta/position, modifiers, Space, scroll delta and egui zoom delta.

The code starts the active tool on primary pointer-down, routes drag/release, and separately reacts to secondary click to open the rectangular context menu.

That ordering creates a long-press conflict: a touch press may already start a Brush, Path or selection operation before the later secondary-click/hold recognition is processed.

A mobile long-press feature must not be bolted onto the current secondary-click condition without changing input arbitration.

### Existing context menu

The current canvas menu is rendered by canvas_context_menu() as a foreground egui Area anchored to context_menu_pos. It is a traditional vertical list with a 256-point minimum width and selection-aware action branches.

The action set already contains common editing commands and object-type-specific actions. Extract a shared context action model, then render it through radial and list views. Do not duplicate the action implementation.

### Multitouch and stylus foundation

egui 0.37 exposes InputState::multi_touch(), including gesture center, translation delta, zoom delta, rotation delta and touch count. It also exposes has_touch_screen(), which becomes true after touch input has been observed.

The current canvas uses ordinary pointer delta, wheel/scroll and egui zoom delta. It does not yet have an explicit, tested canvas gesture-arbitration layer for two-finger pan/pinch across the tool system.

The WASM app uses eframe::WebRunner. The current web-sys feature set includes canvas, clipboard and file APIs, but no dedicated PointerEvent/pressure adapter is installed in main.rs.

Do not assume the generic pointer path automatically delivers reliable pressure, tilt, twist and coalesced pen samples on every supported browser/device.

### Browser shell and PWA

Experiment app/index.html has a basic viewport meta tag, a full-window canvas, basic body/canvas sizing, WASM bootstrap and startup error display.

The inspected file does not currently contain a web manifest link or FireCraft-specific service worker/offline cache implementation. WASM release packaging exists, but installability/offline PWA behavior must be separately engineered and verified.

### Accessibility limitations

The experiment accessibility documentation records keyboard shortcuts and contrast behavior, but identifies unverified browser focus rendering, partial reduced-motion behavior and screen-reader limitations in the current egui build.

Do not silently turn these known limits into a conformance claim. Add browser and assistive-technology tests.

## 4. Strengths to preserve

- One Rust editor and document model shared by native and WASM.
- Substantial CS6-inspired menu and tool surface.
- Grouped tool flyouts.
- Existing panel registry and dock system.
- Existing fit-in-window calculation.
- Existing pointer-based tool interaction.
- Selection-aware context actions.
- Keyboard shortcuts and command palette.
- Browser file pickers and image paste path.
- WASM startup error handling.
- Headless egui harness and browser evidence workflow.

## 5. Critical gaps

| Priority | Gap | Required response |
|---|---|---|
| P0 | Fixed 0.50 initial zoom | First-frame Fit in Window using measured canvas size |
| P0 | No unified responsive workspace profile | Add viewport-driven layout policy independent of document data |
| P0 | Desktop docks remain in primary layout | Collapse docks in phone mode; expose all panels through navigator/sheet |
| P0 | File menu overflow | Grouped, scrollable, safe-viewport menu |
| P0 | Pointer-down precedes long-press menu | Gesture arbitration and pending/provisional input |
| P0 | Full-screen exit resets visibility | Snapshot and restore exact previous workspace state |
| P0 | No mobile viewport/real-device suite | Automated tests plus physical-device certification |
| P1 | No explicit canvas multitouch controller | Integrate egui multitouch into canvas interaction |
| P1 | No stylus metadata adapter | Browser PointerEvent adapter and normalized pen samples |
| P1 | Mobile IME/text behavior unverified | Real keyboard tests; DOM overlay fallback if required |
| P1 | No PWA offline/update path | Manifest, service worker, asset cache and recovery |
| P1 | WebOS protocol generations differ | Joint protocol decision and shared fixtures |

## 6. Non-goals

- Replacing egui before measuring the current architecture.
- Rewriting the editor in React.
- Maintaining a second phone-only document model.
- Hiding editing capabilities because of screen size.
- Automatically rotating/resizing existing documents.
- Forcing phones to portrait orientation.
- Bundling native Android/iOS into the initial PWA milestone.
- Claiming universal palm rejection or pressure/tilt.
- Globally enabling cross-origin isolation or changing WebOS iframe permissions without compatibility/security review.

## 7. Mandatory next inspection

This audit is not a local runtime test. Before code changes, the agent must:

1. Fetch both repositories and inspect current branch heads.
2. Read AGENTS.md, docs/TASKS.md, docs/NEXT.md, docs/HANDOFF.md and current decision records.
3. Inspect current destination code and merged consolidation work.
4. Run desktop, WASM and browser gates before changes.
5. Produce a source-path and behavior crosswalk.
6. Build and run the exact WASM artifact in a browser before claiming browser behavior.

This audit is a technical baseline, not proof of runtime acceptance.
