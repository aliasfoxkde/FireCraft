# FireCraft Roadmap

**To Beta and Beyond**

> **Current source snapshot (2026-12-27):** main is at source version 0.4.8; the latest published release visible during this audit was v0.4.7 while the v0.4.8 release workflow was still running. See the [creative extension audit](audits/CREATIVE-EXTENSION-LIBRARY-AUDIT-2026-12-27.md) for branch/CI context. This milestone list is not a real-time release dashboard.


This roadmap outlines the journey from the current MVP through to the 1.0 release and beyond. The focused [v0.4.9–v0.4.12 release plan](planning/RELEASE-ROADMAP-v0.4.9-to-v0.4.12-2026-12-27.md) defines scope and exit criteria for the next four beta milestones.

---

## Version Milestones

### ✅ v0.1.0 — Initial Foundation
- [x] Planning to develop detailed spec
- [x] Building the core backend foundation

### ✅ v0.2.0 — Experimentation
- [x] Ran two projects in parallel: front-end and backend
- [x] Hashed out all features and finalized design, direction, and scope

### ✅ v0.3.0 — MVP
- [x] Working version that is "usable" with solid foundation
- [x] Initial Fireworks-inspired workflows are present; current coverage is tracked in [the CS6 parity matrix](CS6-PARITY.md), not a global percentage.
- [x] Foundation for all modernized features

### 🚧 v0.4.x — Core *(source version: 0.4.8; publication status tracked separately)*
- [x] Publish v0.4.5 from the existing tag after verifying all 11 manifest assets; Linux x86_64 and WebAssembly packages are available.
- [ ] Audit the CS6 parity matrix feature by feature; there is no verified overall parity percentage.
- [ ] Validate API, CLI and MCP behavior against the shared integration contract; do not claim SDK parity until a supported SDK and its tests are documented.
- [ ] Complete the v1 evidence program; all 99 current feature receipts remain unverified.
- [ ] Move the existing inline terminal behind the bundled-but-disabled extension model; define the opt-in architecture for intelligence, debugging and notebook capabilities before expanding their default UI surface.
- [ ] Roll out Nightly/Experimental channels with explicit build identity and rollback behavior.
- [ ] Automate staging deployments only after build-matched browser and artifact checks pass.
- [x] Non-destructive bitmap filters with a live effect stack are implemented.
- [x] Popup windows close on outside click.
- [ ] Repository consolidation and WASM deployment reliability remain in progress; see the two-tree audit and release ledger.
- [ ] **Correctness and interoperability stabilization is a release gate.** Complete the [stabilization plan](planning/EDITOR-CORRECTNESS-STABILIZATION-PLAN-2026-12-21.md) and [atomic task ledger](tasks/EDITOR-CORRECTNESS-STABILIZATION-TASKS.md): backward-compatible data loading, nested-group editing, geometry, SVG fidelity, bitmap tracing, and native Fireworks verification.
- [ ] Verify supported .fw.png workflows in both directions against genuine Adobe Fireworks CS6. Internal parser tests and successful flattened-raster fallback do not prove layered interoperability; keep issue [#289](https://github.com/aliasfoxkde/FireCraft/issues/289) open until external tests pass.
- [ ] Do not tag the next stable release until exact-SHA native/WASM tests, Windows/macOS packages, side-by-side Fireworks comparisons, format/round-trip checks and artifact provenance are complete.

### v0.4.9 — Extensions & Integrations
- [ ] Complete the extension host lifecycle: persistence, enable/disable, cancellation, revocation and capability enforcement.
- [ ] Deliver first working creative MVPs (Sprite & Character Sheet Creator; project-scoped File Manager & Media Organizer).
- [ ] Advance Storyboard and Manga/Comic foundations; add deterministic one-way Godot 4 export.
- [ ] Prove the native/WASM feasibility of a read-only GLB/GLTF viewer.
- [ ] Implement Sculta as a separate native CLI/MCP integration after GPL-3.0 distribution review.
- [ ] Consolidate img2svg, ClearOCR and Application Bridge integrations without duplicate bridges.
- [ ] Keep unfinished concepts in the marketplace as disabled, non-executable Roadmap Previews.

### v0.4.10 — Code Quality Refinement & Audit Pass
- [ ] Reconcile active branches and finish two-tree convergence.
- [ ] Review module boundaries, state ownership, error handling, unsafe/user-input paths and obsolete/duplicate code.
- [ ] Audit dependencies, licenses, vulnerabilities and supply-chain provenance.
- [ ] Expand regression, integration, property/fuzz and end-to-end coverage; improve CI reproducibility.
- [ ] Reconcile documentation and feature claims against verified implementation.
- [ ] Close or explicitly disposition critical architecture, correctness and technical-debt findings.

### v0.4.11 — Windows & Linux Platform Qualification
- [ ] Verify clean install, upgrade, repair/uninstall and portable modes on clean Windows/Linux test environments.
- [ ] Validate MSI/portable ZIP and the explicitly supported Linux package formats, app IDs, icons, desktop entries and file associations.
- [ ] Verify Windows Authenticode signatures and Linux package/artifact signatures/provenance; do not treat checksums as signatures.
- [ ] Test GPU/software fallback, fonts, clipboard, file dialogs, shortcuts, printing, permissions, Wayland/X11 and DPI/window behavior.
- [ ] Publish a concrete supported-OS/distribution matrix and document platform differences.
- [ ] Keep macOS unsupported/deferred unless it passes an independent qualification cycle.

### v0.4.12 — Performance Overhaul & Refinement
- [ ] Establish reproducible startup, load/save, render, zoom/pan, undo/redo, import/export and peak-memory baselines.
- [ ] Add lazy initialization/loading and bounded, invalidation-aware caches.
- [ ] Optimize render invalidation, batching, image/texture upload, serialization and large-document traversal.
- [ ] Profile hot paths before applying SIMD and parallelism; retain portable scalar fallbacks and deterministic output.
- [ ] Improve CPU/GPU resource lifetimes and WebAssembly bundle, memory and main-thread responsiveness.
- [ ] Add representative performance budgets and before/after evidence without sacrificing correctness or compatibility.

### v0.4.13 — Documentation Audit & Overhaul
- [ ] Audit every user, developer, API, file-format, extension, installation and troubleshooting page for accuracy and ownership.
- [ ] Refresh beginner, intermediate and advanced learning paths with tested workflows, sample projects and build-matched screenshots.
- [ ] Reconcile the website, docs portal, README, Wiki, in-app help, version numbers and platform/format claims.
- [ ] Improve documentation search, navigation, mobile reading, accessibility and broken-link/asset validation.
- [ ] Generate and validate tools, shortcuts, menus, panels, formats, CLI and MCP references.
- [ ] Freeze the v0.5.0 documentation set against the exact release-candidate SHA.

### v0.5.0 — Public Beta Launch
- [ ] Complete release gates from v0.4.9–v0.4.13 or explicitly accept and document any remaining non-blocking limitations.
- [ ] Freeze scope and publish a verified Windows/Linux/Web release with notes, checksums, SBOM, provenance and verified signatures where configured.
- [ ] Ensure installers, portable builds, supported OS matrix, website, README, download links and docs describe the same tested release.
- [ ] Prepare a real product walkthrough, screenshots, quick-start guides, known-issues page and contributor onboarding.
- [ ] Publish the GitHub Release, website announcement and coordinated community/social outreach.
- [ ] Invite users to test actual workflows, report reproducible defects, contribute docs/code and share safe sample files.
- [ ] Establish first-72-hour triage and first-30-day feedback/roadmap review.

### v0.6.0 — AI Integration & Extended Platform Support
- [ ] Expand opt-in AI workflows with secure provider configuration, explicit consent and clear data-flow controls.
- [ ] Implement image generation/editing features only after their model/provider integration and UX pass acceptance.
- [ ] Advance notebook/Monaco automation with a reviewed execution boundary and no unintended access to local secrets/files.
- [ ] Expand mobile/tablet support based on the responsive branch and device/browser qualification, including both orientations.
- [ ] Define and verify additional hardware/browser targets; Android remains deferred until separately qualified.
- [ ] **Stretch goals:** native console/TV hardware support only after a concrete user need and viable maintenance path are demonstrated.

### v0.6.0 — Platform Support
- [ ] Confirm support across hardware
- [ ] Fully mobile friendly and responsive across devices
- [ ] Define and verify support per platform against [the artifact matrix](release/ARTIFACT-MATRIX.md); Android is deferred, and Windows/macOS artifacts require their platform-specific verification.
- [ ] **Stretch goals:**
  - [ ] Native support for PS5, Xbox, etc.
  - [ ] Support for TV hardware (side-loading or fallback to browser support)

### v0.7.0 — Fit, Finish & User Feedback
- [ ] Refine look, feel, and "taste"

### v0.8.0 — Advanced Tooling
- [ ] Rich text editing, spell check, autocomplete
- [ ] Improve text tools with floating editing menu
- [ ] Integrate font library with FontCraft
- [ ] Refine existing tooling "function and form"

### v0.9.0 — Bug Bounty & Fine-tuning
- [ ] Optimization pass and audit to reduce and enhance code
- [ ] Find and fix all bugs introduced by "fixing" other features
- [ ] Final code quality pass with strictest standards
- [ ] Cleanup structure, dead and redundant code

### v1.0.0 — Stable Release & Compatibility
- [ ] Complete stable-format compatibility and migration policy
- [ ] Publish stable API/extension contracts where supported
- [ ] Close release-blocking correctness, accessibility, security and platform gaps
- [ ] Maintain the documentation, support and community processes established during the public beta

---

## Planned Features

### Post-1.0 Vision
After the v1.0.x release, the project will **freeze scope** and fork to an experimental project to create the ultimate design app that deviates from the "spirit" of Adobe Fireworks CS6:
- 3D Modelling
- Advanced Printing
- Web Development
- Integrated ADE (Adobe Experience)
- And more…

### Feature Additions
- **Social media sharing** — Direct export and share to social platforms
- **Cloud storage integration** — Optional cloud sync for projects and assets

### Optional bundled extensions

The following seven concepts are **Roadmap Preview** entries, not working or installable modules. See the [MVP library](extensions/README.md), [implementation plan](planning/CREATIVE-EXTENSION-LIBRARY-PLAN-2026-12-27.md) and [task ledger](tasks/CREATIVE-EXTENSION-LIBRARY-TASKS-2026-12-27.md):

- Intuitive 3D Viewer — read-only GLB/GLTF inspection.
- Godot 3D Game Engine Integration — deterministic one-way project asset export.
- Sprite & Character Sheet Creator — frame selection, atlas packing and metadata.
- Storyboard Creator — sequenced shot cards and export.
- Manga & Comic Creator — page/panel composition, balloons, reading order and print-safe output.
- Sculta 3D Integration — separate CLI/MCP process bridge, subject to GPL-3.0 distribution review.
- File Manager & Media Organizer — user-selected project root, media indexing and safe asset operations.


The first extension cohort is planned to ship with FireCraft but remain disabled until enabled in the Extension Manager. Each entry needs a standard description, capability/permission summary and build-matched screenshots before it is offered:

- **Intelligence** — Bring-your-own-key AI workflows.
- **Terminal** — DOM, JavaScript and application CLI access with explicit capability grants.
- **Debugging** — Opt-in diagnostics, verbose traces and change logging.
- **Notebook** — Jupyter-style automation and repeatable document workflows.
- **Rich Text / Document Editor** — Markdown-capable authoring with a later path to advanced image editing in FireCraft.
- **Sculta** — Evaluate the headless Rust polyhedral engine and its CLI/WASM/MCP surfaces.
- **Blender Connect** — Evaluate a two-way bridge for characters, sprite sheets and map exports.
- **Diagram Studio** — Optional Visio-style semantic vector diagrams: flowcharts, BPMN, org charts, mind maps, UML, ERD, network/cloud architecture, rack/floor plans, timelines and data visualizations. The pilot is on PR #344; planned Visio/SVG codecs, persistent diagrams, live data sources and community runtime are not shipped capabilities.

The marketplace, lifecycle, security model and compatibility rules are design work, not completed features; see the [repository audit](audits/REPO-STATE-AND-EXECUTION-AUDIT-2026-12-18.md) under EXT-01. Diagram Studio's current pilot and remaining gates are tracked under [DIA-01](tasks/DIAGRAM-STUDIO-TASKS-2026-12-23.md) and its [implementation audit](audits/DIAGRAM-STUDIO-IMPLEMENTATION-AUDIT-2026-12-23.md).

EXT-01 also includes a checked-in `extensions/template/` package for developers and AI agents. It will include a validated manifest, capability declarations, a small working example, `README.md` and `AGENTS.md` authoring instructions, and local packaging/verification commands. Build the template against the stable extension contract, then use it for a first-party optional extension and maintain it as the SDK evolves. Third-party packages must not add default UI or weaken the core editing workflow.

### Open Source Collaboration
Use other open-source projects as references for independently designed improvements to FireCraft's features, workflows and quality:
- **Krita** — Mobile, touch, and paint brush support
- **InkStudio** — Various features and approaches ([github.com/praisesora/inkstudio](https://github.com/praisesora/inkstudio))
- **SVG-Edit** — Powerful SVG editor for the browser ([github.com/SVG-Edit/svgedit](https://github.com/SVG-Edit/svgedit))
- **GIMP** — Read-only mirror of [gitlab.gnome.org/GNOME/gimp](https://gitlab.gnome.org/GNOME/gimp)
- **photocraft** — Clean-room photo editor ([github.com/storytold/photocraft](https://github.com/storytold/photocraft))
- **KookaPictura** — Rust image editor with a spec-led, agent-aware development workflow ([github.com/KookaStudio/KookaPictura](https://github.com/KookaStudio/KookaPictura))
- **vectorcraft** — Vector graphics engine ([github.com/storytold/vectorcraft](https://github.com/storytold/vectorcraft))
- **designcraft** — Design tool architecture ([github.com/storytold/designcraft](https://github.com/storytold/designcraft))

### Reference Material (Future Scope)
**Open Source:** Graphite, Akira, Karbon, Aktivisda, sK1, DrawBerry, Gimp, Krita, Animatron Studio

**Closed Source (reference):** Figma, Linearity Curve, Vectr, Drawtify, Pixso, Inkpad

**Additional references:**
- [github.com/daijro/paint.rs](https://github.com/daijro/paint.rs)
- [github.com/replicraft/PaintCraft](https://github.com/replicraft/PaintCraft)
- [github.com/JFLibrary/JFPainter](https://github.com/JFLibrary/JFPainter)
- [github.com/kylejckson/PaintFE](https://github.com/kylejckson/PaintFE)

### 3D Party Apps Integration
Integration with Adobe, ArtCraft, Blender, etc.:
- "Send to" feature across all apps
- Starter templates including sprite sheets, heatmaps, etc.
- Shared libraries across all compatible "Craft" apps

---

## Current Status

**Source version:** 0.4.8 (tag `v0.4.8` exists).

**Latest published release verified at this checkpoint:** v0.4.7 (published 2026-12-21). The v0.4.8 cross-platform CI and artifact builds passed, but the Release workflow failed at draft-release creation because the required `docs/releases/v0.4.8.md` file was missing. A separate release-notes branch contains that file; reconcile it and rerun publication before treating v0.4.8 as released. See the [release audit and exact workflow details](audits/CREATIVE-EXTENSION-LIBRARY-AUDIT-2026-12-27.md).

**Roadmap intent:** v0.4.9–v0.4.13 are readiness and refinement milestones; v0.5.0 is the first coordinated public beta launch. See the [full release roadmap](planning/RELEASE-ROADMAP-v0.4.9-to-v0.4.12-2026-12-27.md), [v0.4.13 documentation overhaul](planning/V0.4.13-DOCUMENTATION-OVERHAUL-PLAN-2026-12-27.md), and [v0.5.0 launch plan](planning/V0.5.0-PUBLIC-BETA-LAUNCH-PLAN-2026-12-27.md).

## License

FireCraft is licensed under the [Apache License 2.0](../LICENSE).

This is an independent, clean-room open-source project. It is **not** affiliated with, sponsored by, or endorsed by Adobe Inc. "Adobe", "Fireworks", "Photoshop", "Illustrator", and "Macromedia" are trademarks of Adobe Inc. and are referenced solely to describe compatible workflows and file formats.
