# DesignCraft — future product scope and separation plan

- **Status:** concept and future scope only. No second application, feature implementation, branch, dependency or public product commitment is authorized here.
- **Working name:** DesignCraft; not trademark/domain/package-name cleared.
- **Prepared:** 2026-12-04.
- **Current working repository:** [FireCraft-CraftAnything-Experiment](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment).
- **Intended future FireCraft repository:** [aliasfoxkde/FireCraft](https://github.com/aliasfoxkde/FireCraft), after owner-directed polish and cleanup.

## 1. Recommendation

Keep **FireCraft focused** on being a modern, high-quality replacement for the Adobe Fireworks CS6 workflow. Treat **DesignCraft** as a possible future all-in-one creative studio for workflows that would otherwise turn FireCraft into an overloaded combination of Photoshop, Illustrator, InDesign, After Effects, Premiere and Canva.

- **FireCraft:** fast hybrid raster/vector graphics editor for web graphics, UI assets, illustrations, icons, images, pages/states, slices, reusable symbols, practical graphics typography and lightweight prototypes.
- **DesignCraft:** a future broader design/publishing environment for advanced typography, desktop publishing, professional prepress, RAW/photo development, motion graphics, advanced compositing, presentation and collaboration workflows.
- **Shared core:** candidate reusable services, not an instruction to extract crates or build a plugin platform before a second consumer exists.

Do not begin building DesignCraft now. Complete FireCraft polish, cleanup, tests, release evidence and its planned repository transition first.

## 2. FireCraft product boundary

FireCraft's focus is the productive Fireworks-style workflow:

- Raster and vector objects in one editable document.
- Layers, groups, masks, selections, paths, transforms and compositing.
- Practical brushes, eraser, gradients, fills, strokes and nondestructive effects.
- Graphics-grade text: proper shaping, character/paragraph styling, text frames, text on path and safe outline conversion.
- Pages/states, symbols/components, styles and asset libraries.
- Slices, hotspots, batch export and web-oriented formats.
- UI mockups and lightweight link/hotspot prototypes.
- Basic physical dimensions, DPI metadata and reliable artwork/PDF export where supported.
- Desktop and PWA/WASM experiences with shared document behavior.
- Local-first editing, keyboard accessibility, predictable undo/redo and automation.

FireCraft non-goals:

- Full book, magazine or long-form publication layout.
- Professional prepress with CMYK separations, spot inks, overprint, PDF/X and complete production preflight.
- Full RAW photo-development suite.
- Full video/audio editor or compositing workstation.
- General-purpose 2D animation studio.
- Full slide/presentation, spreadsheet or whiteboard suite.
- Full vector-illustration parity with every feature in Inkscape/Illustrator.
- Mandatory cloud accounts, collaboration or hosted AI services.

These are scope guardrails, not a prohibition on adding individual features that directly improve a Fireworks-style workflow.

## 3. DesignCraft product concept

Potential workspaces:

1. **Design:** FireCraft-style hybrid raster/vector editing and assets.
2. **Typography and publishing:** linked text stories, master pages, columns, advanced styles and multi-page publications.
3. **Print/prepress:** ICC/CMYK, soft proof, spot colors, separations, bleed/trim, PDF/X and preflight.
4. **Photo:** RAW decode, non-destructive image processing, exposure/tone/color, denoise, lens correction and high-bit-depth/HDR.
5. **Motion:** timeline tracks, keyframes, easing, curves, transitions, animated titles and image sequences.
6. **Compositing:** node graphs, masks, tracking, keying and advanced filters.
7. **Presentation and brand:** slides, posters, templates, brand kits and reusable design systems.
8. **Collaboration:** shared sessions, comments, permissions, review/version history and synchronization.

These are candidates, not a commitment to build every workspace. Video, audio, 3D, collaboration and hosted services have substantial performance, dependency, security and support costs and require separate product decisions.

## 4. Product boundary matrix

| Capability | FireCraft | DesignCraft |
|---|---|---|
| Hybrid raster/vector graphics | Core | Reuse |
| Layers, groups, masks and blend modes | Core | Reuse/extend |
| Paths, bezier nodes and SVG | Core | Reuse/extend |
| Gradients, filters and live effects | Core | Reuse/extend |
| Practical paint/selection tools | Core | Reuse/extend |
| Rich graphics typography | Core | Advanced publishing typography |
| Text on path and editable text frames | Core | Linked stories, columns and long documents |
| Pages/artboards/states | Core | Publication-page model |
| Symbols, styles and assets | Core | Brand systems and extended libraries |
| Slices, hotspots and web exports | Core | Reuse |
| Lightweight interactive mockups | Core | Advanced prototyping/presentation may be considered |
| Basic artwork PDF export | Core where validated | Extended PDF workflows |
| Dimensions and DPI | Core | Reuse/extend |
| CMYK/ICC soft proof, spot/separation/overprint | Not full prepress | Candidate workspace |
| PDF/X and professional preflight | No | Candidate workspace |
| Books, magazines and complex page layout | No | Candidate workspace |
| RAW photography/high-bit-depth HDR | No | Candidate workspace |
| Advanced timeline and motion graphics | No; preserve basic states/limited animation output if useful | Candidate workspace |
| Video/audio editing | No | High-cost, independent decision |
| Procedural node compositing | Basic effect stack only | Advanced candidate |
| Real-time collaboration | No initial requirement | Candidate after threat model |
| 3D | No | Research-only |

## 5. Research mapping

Use the expanded [graphics software reference catalog](../research/graphics-software-reference-catalog.md) and [feature extraction matrix](../research/feature-extraction-matrix.md).

| Reference | Useful study | Likely destination |
|---|---|---|
| Pinta | Layer/selection/effect/tool architecture and practical raster UX | FireCraft |
| LazPaint, miniPaint | Hybrid layers and browser/raster editing | FireCraft |
| PixiEditor | Mixed-media documents and nondestructive effects | FireCraft selective / DesignCraft advanced |
| Inkscape, SVG-Edit | Vector paths, nodes, SVG and text | FireCraft |
| Graphite, Natron | Procedural graphs and compositing | DesignCraft candidate; shared effects only after proof |
| Krita, MyPaint, Darkly | Brush engines, pressure, tablet and presets | FireCraft selective / DesignCraft advanced |
| Pixelorama, LibreSprite, PyDPainter | Pixel precision, frames/cels, palettes and sprite export | FireCraft basic animation/export / DesignCraft timeline |
| Penpot, Excalidraw | Components, libraries, prototyping and collaboration | FireCraft symbols/hotspots / DesignCraft brand/collab |
| Scribus, Paged.js, Vivliostyle | Text flow, page layout, print and prepress | DesignCraft |
| Parley, COSMIC Text, HarfBuzz | Text shaping and layout | Shared typography service; graphics subset in FireCraft |
| FontForge | Font production | DesignCraft/specialist |
| OpenShot/libopenshot, Synfig, OpenToonz, Tahoma2D | Keyframes, curves, tracks, transitions and animation pipeline | DesignCraft |
| darktable, PhotoDemon, GIMP | Photo/RAW, non-destructive image processing and metadata | DesignCraft photo candidate |
| doory, HyCanvas | All-in-one suite scope, brand kits, publishing and collaboration | Product discovery only |

## 6. Shared architecture strategy

Potential future reusable services:

- Document and command layer: stable document operations, validation, transaction/undo semantics and serialization.
- Graphics services: geometry, vector paths, raster operations, compositing, image IO and resource metadata.
- Typography: font enumeration, shaping, line breaking, text layout and glyph rendering.
- Color: explicit color spaces, profiles, conversion, rendering intents and soft proofing primitives.
- Export: raster/SVG/PDF adapters, metadata, batch presets and conformance checks.
- Product workspaces: FireCraft's focused editor and DesignCraft's specialized publishing/photo/motion/presentation workflows.

Extraction gates:

1. Capability is implemented and tested, or has a concrete documented contract.
2. At least two actual consumers exist, or a clear independent runtime/versioning requirement justifies extraction.
3. API does not leak UI state or mutable app internals.
4. Both consumers can test and release against the contract.
5. Dependency graph, target platforms, license and maintenance cost are acceptable.
6. Shared code reduces duplication instead of making FireCraft carry dependencies only DesignCraft needs.

Do not split the existing app into crates because a diagram looks tidy. Native and WASM compatibility must be evaluated before a shared dependency is selected.

## 7. Repository and branch strategy

### Current stage: one working repository

- Continue FireCraft polish and cleanup in [FireCraft-CraftAnything-Experiment](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment).
- Keep DesignCraft research and planning here under docs only.
- Use short-lived branches for bounded technology spikes when explicitly needed.
- Do not create a permanent DesignCraft branch. A long-lived branch is not a sound product boundary and accumulates merge divergence.
- Do not add speculative DesignCraft runtime dependencies, hidden menus, UI toggles or scaffolding to FireCraft.

### Planned FireCraft repository migration

The owner has directed that after the current repository has completed polish and cleanup, the product will be migrated to the existing [aliasfoxkde/FireCraft](https://github.com/aliasfoxkde/FireCraft) repository.

This is an intended future transition, not authorization to alter the destination now. The migration plan must choose explicitly among GitHub repository transfer/rename, history-preserving migration or selective source-tree transition. Do not assume unrelated histories should be merged. Do not overwrite the destination main branch, delete its existing history/tags/releases, or change repository settings before a reviewed migration plan and rollback path are approved.

The migration audit must inventory both repositories' default branches, SHAs, local worktrees, branches, tags, releases, unique code/tests/docs, issues/PRs, workflows, secrets, Actions permissions, Pages sites/domains, package IDs, version history and redirects. It must record exact tree/source identities, release/tag collisions, destination protections, a rollback plan and owner acceptance. Keep the current working source intact until the destination can build, release and serve its docs/site from the accepted source.

### When DesignCraft may deserve a separate repository

Do not create a separate DesignCraft repository yet. Revisit only after:

- FireCraft polish/cleanup and the planned repository transition are accepted.
- At least two distinct, validated workflows justify the broader product.
- There is an owner-approved product brief, user audience, feature boundary and MVP.
- Shared-core/API decisions are backed by real consumers.
- There is maintenance capacity for a separate release stream.
- Trademark, domain and package-name checks are complete.

A separate repository is appropriate when DesignCraft has a distinct release lifecycle, audience, dependency graph, product UX, support model and issue backlog. Keep common capabilities in stable libraries only where they are genuinely shared.

## 8. Staged future plan

| Stage | Work | Exit gate |
|---|---|---|
| 0. Protect focus | Document FireCraft boundary and classify expansive ideas | Roadmap separates core from candidates |
| 1. Complete FireCraft | Close core defects; validate raster/vector/text/export/PWA/desktop/a11y/release | Owner accepts polish/cleanup checklist |
| 2. Repository transition | Audit and migrate current working state to existing FireCraft destination | Destination builds/releases with rollback and retained history |
| 3. Observe needs | Collect repeated user workflows not served by FireCraft | At least two validated high-value workflows |
| 4. Technology spikes | Isolate typography, color/prepress, RAW and timeline experiments | Exact revisions, license review, benchmarks and target-platform results |
| 5. Product proposal | Define workspaces, audience, MVP, repository and staffing | Owner-approved brief and ADR |
| 6. Separate implementation | Implement only validated workspaces against proven contracts | Independent tests, docs, packages, release and rollback |

## 9. Rules

- A proposed FireCraft feature must directly improve a Fireworks-style raster/vector/web-graphics workflow.
- Otherwise classify as DesignCraft candidate or reference-only.
- A feature does not become planned merely because another editor offers it.
- No placeholder controls or "coming soon" UI.
- No source import before license/provenance review.
- No shared crate before a stable API and real consumer exist.
- No permanent DesignCraft branch.
- No destructive repository migration or unreviewed unrelated-history merge.
- No public DesignCraft branding until name clearance.
- Every approved feature requires atomic tasks, tests, documentation and measurable exit criteria.

## 10. Immediate next action

Phase 53 in [TASKS.md](../TASKS.md) tracks this research. Next, audit the current FireCraft implementation against the [feature extraction matrix](../research/feature-extraction-matrix.md). Classify each capability as implemented, partial, missing, unverified, DesignCraft candidate, reference-only or rejected. Create implementation tasks only for real gaps that pass the product-focus test.
