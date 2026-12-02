# FireCraft Mobile and Adaptive Workspace

**Status:** detailed proposal for review; this branch changes documentation only.  
**Planning branch:** plan/mobile-adaptive-workspace  
**Destination repository:** aliasfoxkde/FireCraft  
**Current implementation reference:** aliasfoxkde/FireCraft-CraftAnything-Experiment  
**Reference baseline:** experiment main 01aac06d1112dc284097e25410377ff6cff6eb53; v0.3.13, 2026-11-28  
**Separate host:** aliasfoxkde/ArtCraft-WebOS

This package specifies how FireCraft becomes a first-class creative editor on desktop, tablet, phone and installed PWA, while remaining independently usable and integrable into ArtCraft WebOS.

It is implementation-oriented: current source seams, observed behavior, defects, proposed data models, interaction rules, acceptance evidence, migration boundaries and agent execution order are documented.

## Product decision

FireCraft must provide **equal editing capability and quality across devices**. It must not become a reduced phone companion, viewer, annotator or export-only application.

Equal capability does not require identical layouts:

- Desktop retains the professional Fireworks-inspired workspace, dockable panels, menus, shortcuts and precision pointer workflows.
- Tablet gets an adaptive professional workspace with compact tool navigation, contextual panels and excellent portrait/landscape behavior.
- Phone gets a canvas-first interface with all permanent docks collapsed, grouped tool access, contextual inspectors, large touch targets, radial context actions, multitouch and immersive drawing.
- Installed PWA runs in a dedicated application window where supported, handles rotation and safe areas, and supports offline launch and local recovery.
- ArtCraft WebOS hosts the same FireCraft editor and document engine while retaining ownership of its shell, Files service, app lifecycle and permissions.

The canvas is the primary work surface. Application chrome consumes only the space required for the current task.

## Governing decisions

1. Use the existing FireCraft editor and document engine. Do not create a second mobile editor or rewrite the interface in React.
2. Reuse the existing Fit in Window calculation for initial zoom and fit-to-viewport behavior. Never use a hard-coded percentage as the initial desktop or mobile policy.
3. Keep viewport dimensions separate from document dimensions. Rotation, PWA resizing, dock collapse and device changes must not resize or rotate a document.
4. Phone mode collapses all permanent dock widgets and replaces them with contextual navigation and sheets. All tools and panels remain reachable.
5. Standard radial context menu is the default. Traditional list mode remains fully supported in settings.
6. Long-press must not accidentally create a brush dot, path node, selection mutation or other edit before the system classifies the gesture.
7. Canvas-only/immersive mode saves and restores the exact pre-existing workspace state.
8. PWA uses flexible orientation. Do not lock the app to portrait.
9. WebOS remains a separate host repository. FireCraft owns the editor; WebOS owns its shell, storage, app permissions and lifecycle.
10. No platform support claim is made without device-level workflow evidence.

## Documentation map

| Document | Purpose |
|---|---|
| [Codebase audit](CODEBASE-AUDIT.md) | Current source, exact behavior, gaps and migration caveats |
| [Product requirements](PRODUCT-SPEC.md) | Equal-capability goal, scope, invariants and definitions |
| [Responsive workspace](RESPONSIVE-UX.md) | Profiles, breakpoints, phone/tablet/desktop layouts and menus |
| [Canvas zoom and presentation](CANVAS-ZOOM-AND-PRESENTATION.md) | Fit-in-Window reuse, reflow and immersive restoration |
| [Input and context menus](INPUT-AND-CONTEXT-MENU.md) | Gesture arbitration, radial/list menu and touch behavior |
| [Stylus and text input](STYLUS-AND-TEXT-INPUT.md) | Pressure, tilt, sample handling, IME and text editing |
| [PWA and WebOS](PWA-AND-WEBOS.md) | Installed app, offline lifecycle and host integration |
| [Implementation roadmap](IMPLEMENTATION-ROADMAP.md) | Dependency-ordered phases and exit gates |
| [Testing and acceptance](TESTING-AND-ACCEPTANCE.md) | Viewport matrix, device workflows and certification |
| [Research references](RESEARCH-REFERENCES.md) | Upstream APIs, platform constraints and related source |
| [Task decomposition](TASKS.md) | Proposed candidate tasks, not yet the repository's live task ledger |
| [Agent handoff](AGENT-HANDOFF.md) | Copy/paste execution instructions and stop conditions |

## Repository and migration boundary

The experiment repository is the current reference implementation for the richer Rust/egui editor inspected for this plan. Its key source paths are under app/src/, including app.rs, layout.rs, menus.rs, canvas.rs, dialogs/, panels/ and the WASM entrypoint in main.rs.

The established FireCraft repository is the requested documentation destination and community repository. Its current architecture is a separate Rust workspace with engine and application crates under crates/, plus a web crate under web/. Its current main is not path-identical to the experiment.

Therefore this package is migration-aware:

- Use experiment source links as the current behavior reference.
- Do not assume experiment app/src paths exist in the destination.
- The consolidation owner must produce a reviewed source-path and behavior crosswalk before mobile implementation begins.
- Mobile work must not fork or reimplement editing commands already provided by the destination's shared engine.
- Do not change consolidation history as part of the responsive design work.

## Scope boundary

This is a browser/PWA-first mobile project with ArtCraft WebOS integration. A native Android application, native iOS application, native shell/ROM and Linux guest are separate feasibility and delivery tracks. They must not dilute PWA acceptance criteria or delay the shared responsive editor.

## Status language

- **Observed:** directly present in inspected source or repository documentation.
- **Proposed:** a design decision in this plan, not yet implemented.
- **Needs verification:** requires local build, browser run or physical device.
- **Blocked by migration:** the relevant code has not yet been reconciled into the destination architecture.

This package is a planning baseline, not evidence that mobile support already exists.
