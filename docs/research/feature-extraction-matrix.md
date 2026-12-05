# Feature extraction matrix: software references to FireCraft and DesignCraft

**Status:** research-derived planning only. No feature is implemented or approved merely because it appears in this matrix.
**Related docs:** [software reference catalog](graphics-software-reference-catalog.md), [Fireworks CS6 behavior audit](fireworks-cs6-behavior-audit.md), [canvas tools and effects plan](../planning/CANVAS-TOOLS-AND-EFFECTS-PLAN.md), [feature inventory](../features/README.md).

## Product boundary

- **FireCraft:** focused modern Fireworks CS6-style hybrid raster/vector editor for web graphics, UI assets, illustrations, icons, images, pages/states, slices, symbols, practical graphics typography and lightweight prototypes.
- **DesignCraft:** possible future all-in-one creative suite for advanced desktop publishing/prepress, RAW/photo, advanced motion/video, node compositing, presentations and collaboration.
- **Shared core:** candidate common services; not permission to refactor or split the current application prematurely.
- **Reference only:** useful behavior, but no implementation unless a defined workflow warrants it.

## 1. FireCraft feature extraction priorities

| Capability | Best references | Extract for FireCraft | Priority | Required proof |
|---|---|---|---|---|
| Hybrid document model | PixiEditor, LazPaint, Graphite, miniPaint | Editable vector and bitmap objects with consistent page/layer/group/object semantics and stable identity | P0 | Create, transform, group, reorder, save/reopen and export mixed objects |
| Layers and groups | Pinta, GIMP, Krita, Pixelorama | Add/delete/duplicate/reorder, visibility, lock, opacity, blend, grouping and supported masks | P0 | Hidden/locked target matrix, reorder, duplicate, undo/redo and export |
| Selection | Pinta, GIMP, LazPaint | Rectangular/elliptical/freeform/color selection; move/copy/cut/invert/feather/clip as supported | P0 | Pixel fixtures for alpha, feather, edge behavior, paste, transforms and undo |
| Vector paths | Inkscape, SVG-Edit, Graphite | Bezier anchors/handles, open/closed paths, node types, boolean geometry, snapping, fill/stroke and SVG | P0 | Node editing workflow, geometry properties, malformed SVG corpus and exact undo |
| Paint/erase | Pinta, Krita, MyPaint, LazPaint, Darkly | Brush tip/size/spacing/softness/opacity/flow, blend and target rules; pressure-ready input seam | P0 | Deterministic strokes, bitmap coordinate mapping, clipping, cache correctness, one undo per gesture |
| Effects/filters | Pinta.Effects, GIMP, Krita, Graphite, PixiEditor | Real parameterized nondestructive effects, preview, enable/disable, reorder/remove and declared supported targets | P0 | Pixel deltas per object type; canvas/export parity; undo restores exact parameters |
| Gradients | Inkscape, Krita, LazPaint, PixiEditor | Multi-stop linear/radial gradients, handles, interpolation and serialization | P0 | Stop edits, axis degeneracy, transforms, samples, save/reopen and export parity |
| Web export and slices | Fireworks CS6, miniPaint, Penpot, Inkscape | Page/selection/object slices, predictable names, common raster/SVG formats, scale variants and batch presets | P0 | Golden exports, bounds matrix, no off-page leakage, deterministic names |
| Symbols/assets | Penpot, Excalidraw, PixiEditor | Reusable symbols/components, asset libraries, style presets and missing-resource handling | P1 | Create instance/override, import/export library and version migration |
| Pages and states | Fireworks CS6, Penpot, Pixelorama | Multiple pages/artboards and lightweight states; duplicate/rename/reorder | P1 | Page/state switch, object identity, export per page/state |
| Hotspots/prototypes | Fireworks CS6, Penpot, Excalidraw | Object-bound links, targets and preview navigation | P1 | Validated link targets, preview interactions, serialization and keyboard support |
| Palette/swatches | Pinta, Krita, Pixelorama, Penpot | Recent colors, named palettes, sampling and common palette import/export | P1 | Color/alpha round-trip, duplicate handling and local/global scope |
| Tool UX | Pinta, Krita, Inkscape, Excalidraw | Target-aware tools, compact options, selection feedback, shortcuts and accessible panels | P1 | Every visible control changes a tested property; keyboard and responsive evidence |

## 2. FireCraft typography: advanced graphics text, not InDesign

Text belongs in FireCraft because it is a graphic object. The boundary is graphics-grade text, not long-form publication typesetting.

| Feature | Reference | FireCraft target |
|---|---|---|
| Styled character runs | Pinta, Tiptap, Lexical, Parley | Family, size, weight, style, color, underline/strike, baseline, tracking and kerning where supported |
| Text shaping | Parley, COSMIC Text, HarfBuzz | Glyph shaping, ligatures, font fallback, bidi and complex-script layout |
| Paragraph controls | Scribus, Tiptap, Lexical | Alignment, line height, paragraph spacing, indentation and basic lists |
| Text frames | Scribus, Inkscape, Penpot | Editable bounded text, resize/reflow and overflow indication |
| Text on path | Inkscape, SVG-Edit | Follow paths while preserving editable source text |
| Appearance | Fireworks, Inkscape, Krita | Fill, outline, shadow/effects and gradients only where editability is preserved |
| Font management | Fontkit, FontForge | Font discovery, missing-font warning, substitution and metadata |
| Outline conversion | Inkscape, FontForge | Explicit and reversible convert-to-path; preserve original text by default |
| OpenType/variable font | HarfBuzz, Fontkit, Parley | Progressive exposure only when shaping and document serialization are correct |

### Text architecture recommendation

Evaluate **Parley** and **COSMIC Text** first because FireCraft is Rust/egui. Compare using a real corpus: mixed weights, variable fonts, ligatures, Arabic/Hebrew and other bidirectional scripts, combining marks, emoji, fallback fonts, long strings, line wrapping, text transforms and SVG/PDF export.

Keep a FireCraft-owned serializable text model. Do not make a UI widget or DOM contenteditable node the authoritative project format. Separate editing state, layout/shaping and final canvas/export rendering. A text object must remain editable after save/reopen; do not flatten text into pixels merely to simplify initial rendering.

## 3. Printing: FireCraft basics versus DesignCraft prepress

| Capability | FireCraft | DesignCraft candidate | References |
|---|---|---|---|
| Physical units/custom dimensions | Yes where useful for artwork | Extend to publication layout | Scribus |
| DPI/resolution metadata | Yes | Reuse | Scribus, GIMP |
| Basic PDF artwork export | Yes, when fidelity is validated | Advanced PDF output | Scribus, pdf-lib |
| Multi-page artwork/artboards | Yes within existing pages model | Long-form publications | Scribus, Paged.js |
| Basic guides/margins | Useful where they improve graphics placement | Full margin/bleed/trim/slug/safe-area model | Scribus |
| CMYK/ICC profile workflow | Do not claim full prepress by default | Candidate full subsystem | Scribus, Little CMS, Krita |
| Soft proof/output simulation | Not a core requirement | Candidate | Scribus, Krita, darktable |
| Spot colors/separations/overprint | No initial requirement | Advanced candidate | Scribus |
| PDF/X and professional preflight | No | Candidate if real printing demand exists | Scribus |
| Crop/registration marks and color bars | No | Candidate | Scribus |
| Font embedding/subsetting | Required as supported for basic PDF | Advanced management/substitution | Scribus, pdf-lib, Fontkit |
| Resolution/missing font/overflow warnings | Basic warnings where possible | Full preflight report | Scribus |

A PDF file is not automatically print-ready. The output profile, color space, fonts, raster resolution, transparency/overprint and PDF conformance must be stated and tested.

## 4. DesignCraft candidate workstreams

| Workstream | References | Potential features | Entry gate |
|---|---|---|---|
| Advanced typography and publishing | Scribus, FontForge, Parley, COSMIC Text, Paged.js, Vivliostyle | Linked stories, master pages, columns, advanced hyphenation, publication styles and font management | Validated publication workflow and text engine proof |
| Professional prepress | Scribus, Little CMS, pdf-lib | CMYK, ICC, soft proof, spot colors, separations, overprint, bleed/trim/crop marks, PDF/X and preflight | Color-management ADR, real profiles and print-output fixtures |
| RAW/photo development | darktable, PhotoDemon, GIMP, Krita, libvips | Non-destructive adjustments, RAW import, tone curves, white balance, denoise, lens correction and HDR | User need, sample corpus, color pipeline and benchmarks |
| Timeline/motion | OpenShot/libopenshot, Synfig, Pixelorama, Tahoma2D | Keyframe tracks, interpolation, curve editor, onion skin, animated transforms/effects, SVG titles and sequences | Separate timeline model and deterministic renderer contract |
| Video production | OpenShot/libopenshot, Natron | Media ingest, codecs, audio, proxies, compositing and rendering | Dedicated product case, dependency/platform matrix and performance budget |
| Node compositing | Graphite, Natron | Typed node graph, evaluation, caching, procedural effects and preview | Two real consumers and proven graph execution model |
| Collaboration | Drawpile, Penpot, HyCanvas | Sessions, permissions, comments, versioning and conflict handling | Threat model, sync design and actual user demand |
| Presentation/brand | doory, HyCanvas, Penpot | Slides, posters, templates, brand kits and full presentation mode | Product discovery and separate workspace ownership |
| 3D/advanced VFX | Natron, OpenToonz | 2.5D, model preview, tracking, keying and node compositing | Bounded workflow and target-hardware tests |

OpenShot is an adjacent reference for animation curves, keyframes, tracks, transitions and compositing. Its GUI is GPL-3.0 and libopenshot is LGPL-3.0-or-later. Neither is part of FireCraft's core scope.

## 5. Shared architecture: only extract after proof

Keep boundaries clear:

1. **Document model:** source of truth for objects, pages, layers, text, effects, assets and export intent.
2. **Commands/transactions:** validated operations, undo grouping and structured errors.
3. **Rendering:** viewport and export renderers consume document state; a canvas library must not dictate the permanent file format.
4. **Typography:** structured text state and layout/shaping are independent of UI widgets.
5. **Color:** explicit color space/profile conversion semantics precede CMYK/ICC claims.
6. **Export:** raster/SVG/PDF adapters report fidelity and losses.
7. **Optional media:** timeline, RAW, video and node compositing remain isolated until there is a real consumer.

Do not split the existing app into crates because an architecture diagram suggests it. Extract a library only when there are at least two actual consumers or a clearly justified independent runtime/versioning need, stable contracts, tests, and acceptable dependency/license/platform cost.

## 6. Research record template

For each project, capture URL, source host, exact revision, research date, maturity/activity, language/framework, relevant modules, license and asset exceptions, workflow observed, current FireCraft state, transferable behavior, target product, acceptance tests, performance/platform limits and a keep/prototype/reference/reject decision.

## 7. Next deliverables

Phase 53 in [TASKS.md](../TASKS.md) tracks the work. The next step is a source-level audit of current FireCraft against this matrix. Classify every row as implemented, partial, missing, unverified, DesignCraft candidate, reference-only or rejected before creating implementation tasks.
