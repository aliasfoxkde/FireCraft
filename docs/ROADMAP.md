# FireCraft Roadmap

**To Beta and Beyond**

This roadmap outlines the journey from the current MVP through to the 1.0 release and beyond.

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
- [x] Most feature parity with Fireworks is in place
- [x] Foundation for all modernized features

### 🚧 v0.4.x — Core *(Current: v0.4.5)*
- [x] All features are in place, 80% feature parity with Fireworks
- [x] Modern features in the "spirit" of Adobe Fireworks CS6
- [x] Backend API, CLI, SDK, and MCP support validated
- [x] Flush out in-app Issue/Bug/Request Ticket Support
- [ ] Flush out phased rollout to "Nightly" and "Experimental" users
- [ ] Setup simi-Dark-Factory pipeline for building branches/PRs per issue
- [ ] Setup Staging environment for auto-deployment/testing of AI patches
- [x] Non-destructive bitmap filters with live effect stack
- [x] Inline terminal with DOM/JS/API/MCP commands
- [x] Popup window management (close on outside click)
- [x] Repository structure cleanup and consolidation
- [x] WASM build fixes and deployment pipeline stabilization

### v0.5.0 — AI Integration
- [ ] Work out giving AI full control of API plane with auth (opt-in)
- [ ] Implement image generation/editing features into canvas
- [ ] Jupiter style notebooks with Monaco editor (VS Code like)
- [ ] Validate config/setup, that chat fully works

### v0.6.0 — Platform Support
- [ ] Confirm support across hardware
- [ ] Fully mobile friendly and responsive across devices
- [ ] All pre-built binaries work across Windows, Linux, Mac, Web, iOS, and Android
- [ ] **Stretch goals:**
  - [ ] Native support for PS5, Xbox, etc.
  - [ ] Support for TV hardware (side-loading or fallback to browser support)

### v0.7.0 — Fit and Finish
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

### v1.0.0 — Documentation & Release
- [ ] Free marketing campaign through socials, outreach
- [ ] Interactive tutorials, troubleshooting, and updated reference
- [ ] Improve README.md, documentation, and Wiki
- [ ] Polish website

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

### Open Source Collaboration
Extract features/insights from other open source projects:
- **Krita** — Mobile, touch, and paint brush support
- **InkStudio** — Various features and approaches ([github.com/praisesora/inkstudio](https://github.com/praisesora/inkstudio))
- **SVG-Edit** — Powerful SVG editor for the browser ([github.com/SVG-Edit/svgedit](https://github.com/SVG-Edit/svgedit))
- **GIMP** — Read-only mirror of [gitlab.gnome.org/GNOME/gimp](https://gitlab.gnome.org/GNOME/gimp)
- **photocraft** — Clean-room photo editor ([github.com/storytold/photocraft](https://github.com/storytold/photocraft))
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

**Latest Release:** v0.4.5 (2026-12-16)

**Active Branch:** `main`

**Recent Milestones:**
- v0.4.5: Repository restructure, WASM fixes, dependency updates
- v0.4.4: Hill-climb integration, non-destructive filters, inline terminal
- v0.4.3: Bug fixes, dependency updates, documentation

See [CHANGELOG.md](CHANGELOG.md) for detailed release history and [TASKS.md](TASKS.md) for the live task ledger.

---

## License

FireCraft is licensed under the [Apache License 2.0](../LICENSE).

This is an independent, clean-room open-source project. It is **not** affiliated with, sponsored by, or endorsed by Adobe Inc. "Adobe", "Fireworks", "Photoshop", "Illustrator", and "Macromedia" are trademarks of Adobe Inc. and are referenced solely to describe compatible workflows and file formats.