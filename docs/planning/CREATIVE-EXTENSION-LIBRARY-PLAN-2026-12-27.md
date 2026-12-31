# Creative Extension Library — delivery plan

**Date:** 2026-12-27; scope refreshed 2026-12-30 · **Status:** Seven roadmap previews are catalogued; several bundled extensions exist, while marketplace, settings and trust-model acceptance remains open.

## Objective

Expand and organize FireCraft's extension ecosystem while keeping feature state honest and third-party code inert until reviewed. This plan also governs bundled extension maturity, Marketplace and its settings, global preferences, img2svg workflow integration, extension documentation, contribution intake and Help-menu organization. Each runnable feature must have an implementation and evidence; metadata-only concepts remain previews.

## Shared rules

1. FireCraft's canonical document/session/undo stack remains authoritative. No extension creates a second document model.
2. Disabled means no menus, Tools entries, windows, shortcuts, watchers, background work or startup cost.
3. Each MVP defines data scope, formats, capability requests, compatibility and target support.
4. File operations are user initiated, scoped and recoverable. Never silently overwrite/delete source artwork.
5. Native and WASM share deterministic data/packing logic; filesystem/process access lives behind host adapters.
6. Roadmap cards have no Enable/Run action. Promote status only after implementation and evidence pass.
7. Screenshots must come from the tested build. Do not present a mock-up as a working UI capture.
8. Capability declarations are not grants; every operation is checked by the host at dispatch time.
9. Executable community packages remain blocked until SDK, permission broker, isolation, signing, update and rollback are approved.
10. The user-selected bundled default set is img2svg, Intelligence, Debug, Terminal, Diagram Studio, SimpleSculpt3D and Notebook. Enabling these modules exposes their built-in UI only; startup does not call a remote service, launch a process, execute community code or request secrets.
11. “Experimental” describes maturity, not granted authority. Early modules show the badge and their limitations. GPU acceleration, external integrations and new experimental capabilities remain separately off until enabled in Settings.
12. Third-party catalogue entries are source references or imported metadata only. Historical ZIP/MXP/JSF/SWF/FLA content is not a FireCraft package and is never installed or executed by this plan.

## Phases

### Phase 0 — roadmap catalogue
- [x] Create a branch from current main.
- [x] Add seven non-runnable in-app roadmap entries and a separate Planned filter.
- [x] Add matching web catalogue entries with MVP links.
- [ ] Finish documentation/navigation and exact-branch validation; the new workstream adds shipped detail pages and maturity states.

### Phase 1 — shared platform prerequisites
- [ ] Complete two-tree convergence and define canonical session/command ownership.
- [ ] Define host APIs for document reads, transactional writes, assets, file pickers, export and notifications.
- [ ] Persist global/per-extension preferences; prove restart, import/export, disable, cancellation, revocation and uninstall.
- [ ] Add dispatch-time scoped permissions and explicit native/WASM differences.
- [ ] Design isolation, provenance, hashes/signatures, compatibility, update and rollback before third-party execution.

### Phase 2 — independent MVP sequence

| Order | Extension | MVP outcome |
|---:|---|---|
| 1 | Sprite & Character Sheet Creator | Select frames from pages/states/layers; trim, padding, pivots, atlas pack, preview and JSON metadata. |
| 2 | File Manager & Media Organizer | User-selected project root, folder tree, thumbnails, metadata, tags, search and safe reversible operations. |
| 3 | Storyboard Creator | Ordered shot cards with sketches, camera/action/dialogue/timing notes and PDF/PNG/JSON export. |
| 4 | Manga & Comic Creator | Page presets, panels/gutters, editable balloons, SFX, reading order and print-safe export. |
| 5 | Godot Integration | Deterministic one-way asset bundle for Godot 4, manifests and import helper. |
| 6 | Intuitive 3D Viewer | Read-only GLB/GLTF viewer with orbit/drag/zoom, wireframe/material view and scene metadata. |
| 7 | Sculta Integration | Native-first separate CLI/MCP bridge and GLB exchange after process/security and GPL-3.0 review. |
| 8 | Procedural Pattern, Spiral & Texture Generator | Parametric vector spirals/rosettes/spirographs (hypotrochoid/epitrochoid sphere webs, guilloché, radial arrays) and seamless raster textures (halftones, noise/grain, grids, waves) inserted as editable paths or bitmap layers. |

### Phase 3 — measured expansion

Add reusable asset collections, more atlas profiles, two-way Godot synchronization, more 3D formats, user polls and richer templates only after MVPs prove demand and the host model is stable. Do not turn all seven previews into one monolithic implementation.

## MVP boundaries

- **3D Viewer:** read-only GLB/GLTF, scene tree, orbit/drag/zoom/fit, grid/axes, wireframe/material view, metadata and optional PNG capture. No modeling, rigging or sculpting.
- **Godot:** one-way export of PNG/SVG/GLB assets, atlases, versioned metadata and import settings. No live project mutation or arbitrary script execution in MVP.
- **Sprite sheets:** ordered frames, deterministic packing, trim, pivot, transparent padding, animation preview, PNG atlas and JSON metadata. No AI generation or skeletal rigging.
- **Storyboard:** persistent boards, sketch area, shot/camera/action/dialogue/timing fields, reorder, preview and PDF/PNG/JSON export. No video editing or cloud collaboration.
- **Manga/Comic:** page presets, panels/gutters, balloons/narration/SFX, reading order, trim/bleed and PDF/PNG export. Advanced RTL/vertical typesetting and professional imposition are deferred.
- **Sculta:** separate CLI, version handshake, per-task work folder, structured output, timeout/cancel/cleanup and GLB exchange. No bundled/static-linked engine or unattended process execution.
- **File/Media:** user-selected project root, lazy folder tree, thumbnails, metadata, tags/favourites/search and safe rename/move/import/export. No global drive crawl, cloud sync or automatic deletion.
- **Procedural Pattern, Spiral & Texture Generator:** deterministic pure-Rust generator dialog with live preview for (a) vector geometry: Archimedean/golden/logarithmic spirals, spirograph/hypotrochoid/epitrochoid loops and sphere-web rosettes, guilloché ribbons, radial line/polygon arrays, starbursts, and concentric rings emitted as editable `Shape::Path` objects; (b) seamless raster textures: dot/line halftones, Perlin/value noise, paper/film grain, carbon weave, checker/hatch, and concentric ripples emitted as `Shape::Bitmap` layers or Fireworks texture swatches. Preset save/load, seed control, stroke/gradient binding, and Undo-grouped insertion. No AI generation or external network dependencies.

## Promotion gates

A roadmap listing becomes a Working MVP only when implementation is in mainline, uses the canonical host/session, passes enable/disable/restart/revoke tests, has unit/integration/UI and end-to-end coverage, documents platform/format/permission limits, passes accessibility/performance checks, includes build-matched screenshots/tutorials and has matching app/catalogue/docs status.

## Phase 4 — Extension ecosystem and settings (current workstream)

1. **Catalogue truth and detail pages:** add typed maturity/source/compatibility metadata; mark early bundled entries Experimental; add a dedicated usage, status, support, platform and permission page for each shipped or separately planned extension. Keep installed, enabled, experimental, third-party, metadata-only and roadmap states distinct.
2. **Safe startup defaults:** enable only the user-requested bundled integrations for new/default profiles. Preserve explicit saved choices and existing migrated profiles. Startup must not execute an extension, connect to a provider, launch a process or fetch a package.
3. **Marketplace settings:** add persisted settings for experimental discovery, third-party metadata, source filters, install policy and reset/import/export. Third-party metadata is off by default and remains non-executable. Make import, submit and install labels state accurately what each action does.
4. **Submission workflow:** document a curated catalogue PR with manifest validation, source/license review, owner contact, API compatibility, provenance/hash, capability justification, security review and rollback. Provide an issue fallback. Do not make the app upload packages or open an unreviewed PR automatically.
5. **Unified user preferences:** add typed, versioned global preferences for interface/panel visibility, startup behavior and bounded history/performance choices; preserve old `FireCraft.config` and workspace snapshots with migration tests. Keep settings as user data; settings edits do not dirty artwork or add undo entries.
6. **img2svg usability:** make the existing local Rust tracing pipeline easy to open from Tools and relevant Properties states; show selected bitmap context, preview/trace controls, supported quality/color/detail/background options, results and safe export/copy actions. Add limits/errors and undo/persistence tests. Do not silently download or run an upstream service.
7. **ADE/IDE and Hybrid Editor:** give each a dedicated page, stable Marketplace metadata and clear mode/persistence/security descriptions; improve missing workflows through acceptance tests. Do not duplicate the canonical document or settings store.
8. **Help organization:** group learning, support, tools/integrations, updates and about actions without removing or changing existing handlers.
9. **Third-party references:** add the named historical sources behind explicit third-party discovery. Identify their original target/API and license/maintenance state. Implement clean-room FireCraft ports only when independently scoped and reviewed; never claim compatibility with Fireworks packages.
10. **Certification:** run native/WASM settings migration, enable/disable/restart/revoke, keyboard/accessibility, Marketplace UI, docs, strict Clippy and exact-head CI checks. Keep unavailable physical-device, runtime sandbox and publisher-signing evidence open.

### Acceptance boundary for the requested defaults

The explicitly requested bundled features may be enabled for a fresh profile because their implementations ship inside the trusted FireCraft build. That does not mean the Experimental badge is a security approval or that optional network/process actions are enabled. User-installed executable extensions remain blocked until the host dispatcher, permission broker, isolation, provenance, update and rollback gates pass.
