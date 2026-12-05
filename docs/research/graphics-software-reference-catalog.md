# Open-source creative software reference catalog

**Reviewed:** 2026-12-04
**Purpose:** discover mature and emerging open-source projects whose workflows, source architecture, data models, rendering, export, typography, print, animation and image-processing behavior can inform FireCraft and a possible future DesignCraft.

This is a research index, not a dependency approval list, compatibility claim or license/legal opinion. No code or assets are imported by this work. Check the exact source host, branch/tag/commit, project maturity, language/framework, tests, root and per-file licenses, bundled resources and transitive dependencies before considering code reuse. FireCraft is clean-room software: do not copy Adobe code, assets, proprietary samples or third-party code without separate provenance and license approval.

## Discovery source

The supplied [Open Source Alternative graphic-design directory](https://opensourcealternative.dev/best/graphic-design-software/) is a discovery index, not a quality ranking. The page reviewed on 2026-12-04 reports 112 tools in the broader category and displays a ranked selection of 30. Some applications are duplicated across GitHub/GitLab mirrors, and the directory includes specialist tools. This catalog deduplicates projects and classifies them by actual use.

## 1. Primary raster, vector and hybrid editor references

| Project | License / source caveat | Features to study | FireCraft relevance |
|---|---|---|---|
| [Pinta](https://github.com/PintaProject/Pinta) | MIT project license; individual assets/dependencies can have separate terms | Layered raster editing, selections, paint tools, effects, adjustments, history, docking, add-ins and reusable widgets. Source is split into Pinta.Core, Pinta.Tools, Pinta.Effects, Pinta.Gui.Widgets, Pinta.Docking, Pinta.Gui.Addins, resources and tests. | **Very high.** Study tool/effect registration, layer and selection semantics, undo boundaries, property widgets, panel architecture and add-in seams. |
| [LazPaint](https://lazpaint.github.io/) | Official docs linked here; verify current source repository and exact license before code adoption | Raster and vector layers, custom brush images, softness/opacity, eraser modes, rectangle/ellipse/polygon/curve/magic-wand selections, antialiasing, merge/flatten, filters and transforms; OpenRaster and PDN import are documented. | **Very high.** Hybrid layer and selection behavior. |
| [miniPaint](https://github.com/viliusle/miniPaint) | MIT | Browser raster editor, layers, selections, filters, transforms, clipboard, import/export and browser file handling. | **Very high.** Direct PWA/browser editing reference. |
| [GIMP](https://github.com/GNOME/gimp) | GPL-3.0-or-later; GitHub is a mirror, upstream is [GNOME GitLab](https://gitlab.gnome.org/GNOME/gimp) | Masks, selections, brushes, paths, filters, plugins, batch operations, large-image processing and color management. | **Very high.** Mature raster behavior and plugin architecture. |
| [Krita](https://github.com/KDE/krita) | GPL-3.0-or-later; upstream [KDE Invent](https://invent.kde.org/graphics/krita) | Brush engines, pressure/tilt, stabilizers, resource presets, layers, vector layers, masks, animation and color management. | **High.** Brush/tablet reference, not a target for full parity. |
| [PixiEditor](https://github.com/PixiEditor/PixiEditor) | LGPL-3.0 listed; verify current manifest and bundled components | Pixel art, raster and vector content, node effects, animation and hybrid documents. Also inspect [Drawie](https://github.com/PixiEditor/Drawie) and [PixiParser](https://github.com/PixiEditor/PixiParser). | **Very high.** Mixed-media document and effect architecture. |
| [Graphite](https://github.com/GraphiteEditor/Graphite) | MIT/Apache-2.0 options by project/file; alpha maturity | Procedural node graph, vector/raster design, nondestructive effects and graph-based processing. | **Very high for architecture research.** Study document graph/evaluation; do not assume alpha code is production-ready. |
| [Inkscape](https://gitlab.com/inkscape/inkscape) | GPL-2.0-or-later; GitHub mirror is not canonical | Bezier nodes/handles, boolean geometry, SVG, text, gradients, filters, alignment, snapping and transforms. | **Very high.** Primary vector and SVG behavior reference. |
| [SVG-Edit](https://github.com/SVG-Edit/svgedit) | MIT | Browser SVG authoring, path/shape tools, text, selection, transforms and serialization. | **High.** Web-native vector editing. |
| [Penpot](https://github.com/penpot/penpot) | MPL-2.0 | Components, variants, design tokens, asset libraries, prototypes, collaboration and SVG/CSS inspection. | **High.** Design-system and prototype workflows; avoid turning FireCraft into a full Figma competitor. |
| [Fabric.js](https://github.com/fabricjs/fabric.js) | MIT | Object canvas, selection controls, transforms, groups, brushes, filters and SVG import/export. | **High as interaction reference.** FireCraft is Rust/egui; transfer concepts, not necessarily library. |
| [Konva](https://github.com/konvajs/konva) | MIT | Scene graph, hit testing, transforms, events, caching and animation. | **High as scene-graph reference.** |
| [Excalidraw](https://github.com/excalidraw/excalidraw) | MIT | Infinite whiteboard, shape manipulation, libraries, connectors, persistence and collaboration. | **Medium-high.** Interaction and reusable-library ideas. |

### Pinta source study checklist

Pinta is worth detailed source inspection. Study:
- Pinta.Core: document/domain abstractions and shared behavior.
- Pinta.Tools: individual tools and pointer interaction.
- Pinta.Effects: effect registration, parameters and processing.
- Pinta.Gui.Widgets: property and reusable widgets.
- Pinta.Docking: panel behavior.
- Pinta.Gui.Addins: extension lifecycle.
- Tests: regression and expected-behavior patterns.

Inspect tool activation, target rules, layer add/delete/duplicate/reorder, visibility/locking, selection transforms/feathering/clipping, effect preview/cancel/commit, undo grouping, keyboard behavior and persistence. Pinta's MIT project license does not automatically cover every icon, font, image, dependency or file in its tree.

## 2. Pixel art, painting, brushes and sprite animation

| Project | License / caveat | Useful capabilities | Disposition |
|---|---|---|---|
| [Pixelorama](https://github.com/Orama-Interactive/Pixelorama) | MIT; Godot/GDScript | Pixel tools, tilemaps, indexed palettes, clipping masks, nondestructive effects, timeline, onion skinning, frame tags, audio sync, sprite sheets, GIF/APNG/video export, autosave and extensions. | FireCraft selective: sprite export/basic frames. DesignCraft: full timeline. |
| [LibreSprite](https://github.com/LibreSprite/LibreSprite) | GPL-2.0; fork of last GPLv2 Aseprite source | Pixel precision, indexed color, layers/cels, frame animation and sprite sheets. | Pixel-art reference; GPL needs compatibility review. |
| [PyDPainter](https://github.com/mriale/pydpainter) | GPL-3.0 | Deluxe Paint-inspired tools, palette cycling, gradient fills, smear/blend/smooth, symmetry, animation and legacy formats. | Historical UX/animation reference. |
| [MyPaint](https://github.com/mypaint/mypaint) | GPL-2.0 | Natural-media brushes, brush dynamics, pressure response and large canvas workflow. | Brush reference. |
| [Drawing](https://github.com/maoschanz/drawing) | GPL-3.0 | Compact paint UX, pressure brushes, pencil, eraser, highlighter, curves, shapes, selections, crop/scale/rotate/skew and filters. | Simple controls and low-friction operations. |
| [PixelCraft](https://github.com/rgab1508/pixelcraft) | MIT listing; directory describes it as dormant around March 2025 | Browser/PWA pixel-art editing and GIF export. | Historical PWA reference only until activity rechecked. |

## 3. Browser suites, collaboration and specialist utilities

| Project | License / caveat | Capabilities | Disposition |
|---|---|---|---|
| [doory](https://github.com/shaongitbd/doory) | BSD-3-Clause; young 0.3.x project in reviewed directory | Browser posters/social graphics/slides, brand kits, templates, animated transitions, collaboration/version history, PNG/JPG/SVG/PDF/video export; directory notes PDF bleed/crop support but no CMYK/ICC. | DesignCraft product/UX reference. Verify maturity and real behavior. |
| [HyCanvas](https://github.com/hyscaler/hycanvas) | AGPL-3.0; early-stage | Graphics, slides, video, whiteboards, docs/sheets, editable projects, comments, collaboration, brand kits and exports. | DesignCraft scope reference; AGPL/maturity review before use. |
| [Drawpile](https://github.com/drawpile/Drawpile) | GPL-3.0 | Real-time collaborative drawing sessions and permissions. | DesignCraft candidate if collaboration is validated. |
| [Chalk.ist](https://opensourcealternative.dev/tools/chalk-ist/) | MIT in directory; narrow purpose | Code/snippet-to-image and shareable visual rendering. | Specialist utility, not core editor. |
| [Gromit-MPX](https://github.com/Gromit-MPX/gromit-mpx) | GPL-2.0 | Desktop-wide drawing/annotation overlays. | Optional review/presentation UX reference. |
| [Gradia](https://github.com/AlexanderVanhee/Gradia) | GPL-3.0 | Screenshot annotation, gradients and polished screenshot export. | Screenshot utility reference. |
| [ASCII Draw](https://opensourcealternative.dev/tools/ascii-draw/) | GPL-3.0 in directory | Text/ASCII-art drawing. | Low relevance. |
| [yft-design](https://opensourcealternative.dev/tools/yft-design/) | MIT in directory | Browser visual-design workflows. | Discovery-only until upstream source/activity/claims are verified. |

## 4. Desktop publishing, typography and printing

| Project | License / source caveat | Capabilities | Disposition |
|---|---|---|---|
| [Scribus](https://github.com/scribusproject/scribus) | GPL-2.0-or-later family; GitHub is community mirror of upstream SVN | Page layout, linked text frames, styles, master pages, CMYK, ICC, spot colors, separations, bleed/crop/registration marks, PDF/X and preflight. | Primary DesignCraft reference. FireCraft retains basic artwork/PDF needs. |
| [FontForge](https://github.com/fontforge/fontforge) | GPL-3.0 | Glyph outlines, kerning, font tables and font production. | Specialist/DesignCraft reference. |
| [Paged.js](https://github.com/pagedjs/pagedjs) | MIT | CSS Paged Media, pagination, page breaks and print preview. | DesignCraft publishing reference. |
| [Vivliostyle](https://github.com/vivliostyle/vivliostyle.js) | AGPL-3.0 | HTML/CSS typesetting, books and paginated publications. | DesignCraft reference; AGPL review. |
| [pdf-lib](https://github.com/Hopding/pdf-lib) | MIT | PDF pages, embedded fonts/images and vector drawing. | Potential export utility after conformance tests. |
| [Little CMS](https://github.com/mm2/Little-CMS) | MIT | ICC profile conversion and color management. | Potential shared color service; evaluate native/WASM. |

For Scribus inspect physical units, page size/orientation, margins, bleed/trim/slug/safe areas, linked stories, text overflow, font embedding/subsetting, CMYK/RGB policies, ICC profiles/rendering intents, spot colors/separations, overprint, PDF/X, registration and calibration marks, and preflight. Do not call a PDF print-ready merely because it opens: validate profile, color space, fonts, raster resolution, transparency/overprint and the relevant PDF standard.

## 5. Animation, motion graphics and compositing

OpenShot is included as an adjacent reference, not classified as a graphic-design application.

| Project | License / architecture | Features | Disposition |
|---|---|---|---|
| [OpenShot GUI](https://github.com/OpenShot/openshot-qt) | GPL-3.0; Python/Qt client using FFmpeg and libopenshot | Keyframes, tracks, transforms, opacity, constant/linear/Bezier interpolation, curve editing, snapping, frame stepping, masks, transitions, overlays, SVG titles and animation export. | DesignCraft candidate; excellent timeline UX reference, not FireCraft core. |
| [libopenshot](https://github.com/OpenShot/libopenshot) | LGPL-3.0-or-later C++ engine, separate from GUI | Multi-layer compositing, effects, curves, time mapping, frame-rate conversion and media I/O. | Architecture reference; separate engine license matters. |
| [Synfig Studio](https://github.com/synfig/synfig) | GPL-3.0 | Vector/bitmap 2D animation, keyframes and interpolation. | DesignCraft candidate. |
| [OpenToonz](https://github.com/opentoonz/opentoonz) | BSD-3-Clause project code; third-party components may vary | 2D animation production, levels, palettes, Xsheet/timeline and effects. | DesignCraft candidate. |
| [Tahoma2D](https://github.com/tahoma2d/tahoma2d) | Per-directory and third-party licensing must be reviewed | Xsheet, animation levels, keyframes/curves, plastic tool, palettes, particles and production UX. | DesignCraft candidate. |
| [Pencil2D](https://www.pencil2d.org/) | GPL-2.0 according to directory | Hand-drawn animation with bitmap and vector layers. | DesignCraft candidate. |
| [Natron](https://github.com/NatronGitHub/Natron) | GPL-2.0; OpenFX/OpenColorIO/OpenImageIO ecosystem | Node compositing, roto/paint, keying, tracking, stabilization and high-bit-depth pipeline. | Advanced DesignCraft candidate. |

Transferable OpenShot concepts: property keyframes, constant/linear/Bezier interpolation, curve/easing editor, timeline zoom/pan/snap, compositing tracks, masks/transitions, SVG titles, preview/render separation, progress and cancellation. Audio tracks, codecs, video ingest, proxies and full video output are outside FireCraft.

## 6. Photo and image-processing references

| Project | License / caveats | Capabilities | Disposition |
|---|---|---|---|
| [darktable](https://github.com/darktable-org/darktable) | GPL-3.0 | Non-destructive RAW workflow, history stack, color management, export recipes and image pipeline. | DesignCraft photo workspace candidate. |
| [PhotoDemon](https://photodemon.org/) | BSD-3-Clause per project; Windows-focused | Image adjustments, layers, selections, content-aware operations, correction and portable workflow. | Raster UX reference, not cross-platform dependency assumption. |
| [libvips](https://github.com/libvips/libvips) | LGPL-2.1-or-later | Image loading, transforms, resizing, filters, color operations and format conversion. | Potential utility; benchmark against Rust/WASM needs. |
| [Sharp](https://github.com/lovell/sharp) | Apache-2.0; Node.js binding to libvips | Resizing, transformations, compression and encoding. | Pipeline reference, not direct Rust dependency. |
| [Exiv2](https://github.com/Exiv2/exiv2) | GPL-2.0 | EXIF, IPTC, XMP and ICC metadata. | Optional metadata reference; review runtime/license. |

## 7. Rich text, shaping and fonts

FireCraft is Rust/egui, so evaluate Rust-native layout engines before adopting browser-first frameworks.

| Project | License / caveat | Capabilities | FireCraft value |
|---|---|---|---|
| [Parley](https://github.com/linebender/parley) | Apache-2.0/MIT dual licensing; check test font/data terms | Rust text layout, shaping, selection/cursor APIs, font fallback, bidi and styled runs. | Top Rust spike for structured graphics text. |
| [COSMIC Text](https://github.com/pop-os/cosmic-text) | Verify current manifest and dependencies | Pure Rust multiline shaping/layout, ligatures, emoji, font fallback and bidirectional text. | Top Rust comparison for native rendering. |
| [HarfBuzz](https://github.com/harfbuzz/harfbuzz) | MIT | OpenType shaping, glyph substitution/positioning and complex scripts. | Foundational shaping reference. |
| [Fontkit](https://github.com/foliojs/fontkit) | MIT | Font parsing, glyph metrics/paths, GSUB/GPOS and subsetting. | Font inspection reference. |
| [opentype.js](https://github.com/opentypejs/opentype.js) | MIT | OpenType parsing, glyph paths and metadata. | Browser/JS reference. |
| [Tiptap](https://github.com/ueberdosis/tiptap) | MIT core; some extensions/services commercial | Rich-text UI, document schema, inline marks, extensions and collaboration. | UX/schema reference, not first-choice native integration. |
| [Lexical](https://github.com/facebook/lexical) | MIT | Editor state, nodes, selections, history, plugins and accessibility. | Rich-text UX reference. |
| [ProseMirror](https://github.com/ProseMirror) | MIT | Structured schemas, transactions, selection and plugins. | Architecture reference underpinning Tiptap. |

Avoid starting a new dependency on archived [rustybuzz](https://github.com/RazrFalcon/rustybuzz); its project points users toward maintained Rust shaping work.

## 8. Directory top-30 discovery list

The directory's displayed 30 entries, deduplicated by product:

| Rank | Project | Directory-listed license | Category |
|---:|---|---|---|
| 1 | FontForge | GPL-3.0-or-later | Fonts |
| 2 | Inkscape | GPL-2.0-or-later | Vector |
| 3 | PixiEditor | LGPL-3.0 | Hybrid graphics |
| 4 | Pinta | MIT | Raster |
| 5 | Graphite | Apache-2.0 | Node graphics |
| 6 | Synfig Studio | GPL-3.0 | Animation |
| 7 | Pixelorama | MIT | Pixel art |
| 8 | doory | BSD-3-Clause | Browser design |
| 9 | Krita | GPL-3.0 | Painting |
| 11 | miniPaint | MIT | Browser raster |
| 12 | LibreSprite | GPL-2.0 | Pixel art |
| 13 | OpenToonz | BSD-3-Clause | Animation |
| 14 | Pencil2D | GPL-2.0 | Animation |
| 16 | GIMP | GPL-3.0 | Raster |
| 17 | MyPaint | GPL-2.0 | Painting |
| 18 | yft-design | MIT | Browser graphics |
| 19 | Chalk.ist | MIT | Code-to-image |
| 20 | Scribus | GPL-2.0-or-later | Publishing |
| 21 | PixelCraft | MIT | Pixel art/PWA; listed as dormant |
| 22 | Gromit-MPX | GPL-2.0 | Annotation |
| 23 | Drawpile | GPL-3.0 | Collaborative drawing |
| 24 | Gradia | GPL-3.0 | Screenshot utility |
| 26 | Drawing | GPL-3.0 | Simple paint |
| 27 | PyDPainter | GPL-3.0 | Retro drawing/animation |
| 28 | HyCanvas | AGPL-3.0 | All-in-one suite |
| 29 | Darkly | AGPL-3.0-or-later | Experimental graphics/brush |
| 30 | ASCII Draw | GPL-3.0 | ASCII art |

Missing rank numbers are duplicate GIMP/Krita mirror entries. The directory is not an independent code audit and does not score maintenance, accessibility, fidelity or suitability. Useful detailed pages include [doory](https://opensourcealternative.dev/tools/doory/), [HyCanvas](https://opensourcealternative.dev/tools/hycanvas/), [Darkly](https://opensourcealternative.dev/tools/darkly/), [PixelCraft](https://opensourcealternative.dev/tools/pixelcraft/), [Gradia](https://opensourcealternative.dev/tools/gradia/), [Drawpile](https://opensourcealternative.dev/tools/drawpile/) and [PyDPainter](https://opensourcealternative.dev/tools/pydpainter/).

## 9. Research order

| Priority | Projects | Research output |
|---|---|---|
| P0 | Pinta, LazPaint, miniPaint, PixiEditor | Layer/selection/effect/brush contract and raster/hybrid test matrix |
| P0 | Inkscape, SVG-Edit, Graphite | Path/node/transform and SVG round-trip contract |
| P0 | Parley, COSMIC Text, HarfBuzz | Rust text-layout spike and graphics-typography matrix |
| P1 | Krita, MyPaint, Pixelorama, LibreSprite | Brush/touch/pixel precision and basic frame study |
| P1 | Scribus, Little CMS, pdf-lib, Paged.js | Print/export matrix and product boundary |
| P1 | Penpot, Excalidraw, doory, HyCanvas | Symbols/assets/prototyping, brand and collaboration UX |
| P2 | OpenShot/libopenshot, Synfig, OpenToonz, Tahoma2D, Pencil2D | Timeline/keyframe/motion study for DesignCraft |
| P2 | darktable, PhotoDemon, Natron | RAW/photo, color and node compositing study |
| P3 | Drawing, Gradia, Gromit-MPX, Chalk.ist, ASCII Draw, PyDPainter | Specialist UX ideas only when justified |

## 10. License and provenance cautions

- Pinta's MIT project license does not automatically cover every icon/resource/dependency.
- OpenShot GUI is GPL-3.0; libopenshot is LGPL-3.0-or-later. They are separate codebases and licenses.
- Inkscape and GIMP GitHub pages may be mirrors; verify canonical upstream.
- Scribus GitHub is a community mirror; use upstream for authoritative development.
- OpenToonz/Tahoma2D may contain third-party components/assets with different licenses.
- AGPL projects such as HyCanvas, Darkly and Vivliostyle require explicit review before integration.
- A permissive license does not establish WASM portability, performance, security or maintenance suitability.
- Font licensing and embedding/subsetting rights must be checked separately from text-engine licensing.

See the [feature extraction matrix](feature-extraction-matrix.md) for proposed FireCraft/DesignCraft dispositions and acceptance tests, and [DesignCraft future scope](../planning/designcraft-future-scope.md) for product boundaries and repository strategy.
