# SVG Import and Rendering Fidelity Audit

**Audit date:** 2026-12-23  
**Repository:** `aliasfoxkde/FireCraft`  
**Audited source baseline:** `main` at `da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba`  
**Standalone app parser:** `app/src/formats/svg_import.rs` (blob `663695ee70f013fa54cffff1e328e44c662bfc80`)  
**Standalone path parser:** `app/src/formats/svg_paths.rs` (blob `30f4b49752de18e398be2f2db0a9cbe463dc0a93`)  
**Related existing work:** [Editor Correctness & Interoperability Stabilization](EDITOR-CORRECTNESS-STABILIZATION-AUDIT-2026-12-21.md), especially the existing STAB-SVG task wave.  
**Scope:** SVG open/import, conversion into the standalone app document model, editable geometry, canvas display, and SVG/raster export comparison.

## 1. Executive finding

The strongest source-backed explanation for incomplete SVG artwork is **loss during import**, before the canvas renderer receives a complete document.

The released standalone app's SVG path is:

`app/src/formats.rs` → `open_svg` / `open_bytes` → `app/src/formats/svg_import.rs::parse_svg_str` → standalone `app::doc::Document` → canvas renderer.

This is a small, custom, permissive parser. It is not the `usvg` parser used by the separate root `crates/io` SVG importer. It translates a subset of SVG tags and attributes into a simpler application model and silently skips many other constructs. The parser currently returns a `Document`, not a `Result` or a document-plus-import-report. Unsupported or malformed source content can therefore disappear while the file still appears to have imported successfully.

The SVG path-data parser has a confirmed algorithmic defect: elliptical arc commands (`A`/`a`) are converted to a fixed eight-segment quadratic approximation. The arc rotation is read and discarded; the SVG endpoint-to-center conversion, radii correction, and sweep/large-arc geometry are not implemented. This can visibly distort icons, logos, diagrams, and traced/vector artwork even when every path element is discovered.

Other source-confirmed high-impact limitations include:
- The root `viewBox` is scaled independently on X/Y; `preserveAspectRatio` is not applied. SVG's default `xMidYMid meet` behavior is therefore not honored when viewport and viewBox aspect ratios differ.
- Rectangles and ellipses/circles are converted using axis-aligned geometry after transforms. Rotation/shear cannot be represented correctly by the current conversion.
- Compound paths are split into child paths, while the local path model has no multi-contour/fill-rule representation. Holes, counters, winding and even-odd behavior can be wrong.
- Clip paths are skipped. Spatial mask alpha is reduced to a single average object opacity.
- Embedded `image`, `use`/symbol, SVG filters, patterns, CSS stylesheets/classes, and substantial text features are not implemented in the standalone importer.
- XML/token/attribute parsing is hand-written and not quote-aware for `>` inside attributes; non-ASCII attribute values are decoded byte-by-byte and can be corrupted.
- Import has no structured loss report, so unsupported constructs are not surfaced to the user.

**Do not start by rewriting the canvas renderer.** First establish what the parser creates for a failing file. If the required objects, geometry, or paint semantics never enter the document, renderer changes cannot restore them. Add a stage-by-stage diagnostic path so each failure can be assigned to parsing, conversion/model, canvas rendering, or export.

## 2. What was and was not reproduced

No customer SVG or failing asset was attached to this request. This is a source audit against the current GitHub main baseline, not a claim that a particular supplied file was reproduced in the running application.

The findings below are classified:
- **SOURCE-CONFIRMED:** directly visible in the current source and its call graph.
- **KNOWN LIMITATION:** intentionally absent from the current model/importer or documented in the separate core importer.
- **REVIEW REQUIRED:** plausible user-visible defect requiring a fixture and actual UI comparison before changing code.
- **FIXED IN CURRENT SOURCE:** an older stabilization finding whose code and focused test are now present. Do not re-implement it.

The next implementation pass must add a real SVG corpus and capture a failing example using the exact app build. The audit deliberately separates guaranteed source behavior from a claim about the user's specific file.

## 3. Import path and renderer boundary

### Standalone application entry points

- `formats::open(path)` calls `open_svg(path)` when the file extension resolves to SVG.
- `formats::open_bytes(name, bytes)` uses `parse_svg_str` for the SVG format.
- `open_raster_bytes` also detects SVG bytes before attempting raster decoding.
- Desktop file open and browser open/import ultimately use these format functions.
- Browser `FileMode::Import` inserts imported top-level objects into the current document; `FileMode::Open` creates a new document session.

Every one of these paths currently reaches the same custom parser. This is useful for behavioral consistency, but it also means parser omissions affect desktop open, browser open, and browser import.

### Renderer boundary

After parsing, objects are stored in the standalone app's local `app/src/doc/shapes.rs` model and rendered through the existing canvas path. The local model supports basic rects, ellipses, lines, polygons, paths, text, bitmaps, groups and related FireCraft objects. It does not currently carry the full SVG scene graph (for example, nested viewports, CSS cascade, clip/mask stacks, pattern servers, filter graphs, full multi-contour fill rules, or arbitrary affine transforms on every object).

The investigation must record four checkpoints for each fixture:
1. **Source:** what elements, style, geometry, IDs and resources exist in the original SVG.
2. **Imported document:** what FireCraft objects and paint/geometry data were actually created.
3. **Canvas:** what the standalone renderer draws from that imported document.
4. **Export:** what FireCraft emits when the document is exported back to SVG and raster.

This provides a decisive fault split:
- Missing after checkpoint 1 → 2: parser/import/model conversion.
- Present in the document but absent/wrong at checkpoint 3: canvas renderer or render-data path.
- Correct on canvas but wrong at checkpoint 4: export/serialization.
- Present and correct at every stage, but different from source: documented approximation or rasterization/color-space mismatch.

## 4. Confirmed findings

### SVG-001 — Incomplete imports report success without a loss report

**Severity:** P0, document-integrity behavior.  
**Status:** SOURCE-CONFIRMED.

`parse_svg_str(text: &str) -> Document` has no parse error channel and no import report. Its second pass ignores unknown tags through the default match arm. Unsupported content can be omitted while the caller receives an apparently successful document.

Consequences:
- A user cannot distinguish “all artwork imported” from “some artwork was skipped”.
- Invalid path data can stop parsing without a useful file/element error.
- Missing gradient references can leave inherited/default solid paint in place.
- The UI has no structured basis for a warning, a review report, or a strict import mode.

Required change:
- Replace the infallible parser contract with a result type such as `Result<SvgImportResult, SvgImportError>`, where the result carries the document and a structured `SvgImportReport`.
- The report must distinguish imported, approximated, rasterized, skipped, and unsupported content, and include element IDs/type and reason.
- Reject malformed or unsafe documents with actionable errors.
- Never silently treat unsupported visible content as a clean, complete import.
- Preserve existing public entry points through a small compatibility wrapper only if there are legitimate internal callers; route the GUI to the report-aware API.

### SVG-002 — Elliptical arc path commands are geometrically wrong

**Severity:** P0 for vector fidelity.  
**Status:** SOURCE-CONFIRMED.

In `app/src/formats/svg_paths.rs::parse_svg_path_data`, the `A`/`a` branch:
- reads the rotation into `_rot` and discards it;
- uses a fixed eight-step approximation;
- uses one midpoint control point and a heuristic sagitta based on `max(rx, ry)`;
- does not perform the SVG endpoint-to-center conversion;
- does not apply the SVG radii correction when the supplied radii are too small;
- does not construct the requested large-arc/sweep branch reliably;
- does not handle zero radii and identical endpoints using the SVG-defined cases.

The output can be visibly non-elliptical, particularly for rotated ellipses, large/small arc combinations, thin radii and short chords.

Required change:
- Implement the SVG 1.1 endpoint-to-center arc conversion, including radii normalization/correction, rotation, large-arc and sweep flags, coincident endpoints and zero-radius line behavior.
- Convert the resulting ellipse arc to one or more cubic Bézier segments with a documented error bound, or retain an arc primitive if the app model is deliberately extended to support one.
- Tolerance must be bounded in document or screen space by a stated policy; do not hard-code eight segments for every size/curvature.
- Add minimal fixtures for all flag combinations, positive/negative radii normalization, rotated ellipses, large radii, zero radii, coincident endpoints, repeated arcs and relative commands.
- Compare the generated path geometry and rendered pixels to an independent SVG renderer.

### SVG-003 — Root viewBox mapping ignores preserveAspectRatio

**Severity:** P0 for layout/scale correctness.  
**Status:** SOURCE-CONFIRMED.

The root `<svg>` handling computes:
`sx = viewport_width / viewBox_width` and `sy = viewport_height / viewBox_height`,
then applies both independently. It ignores `preserveAspectRatio`, including SVG's default `xMidYMid meet`.

When the viewport and viewBox aspect ratios differ, source content is stretched instead of uniformly fitted with the required alignment/letterboxing. Explicit `preserveAspectRatio="none"` should permit non-uniform scaling; it must not be the accidental default.

Required change:
- Implement the full alignment and `meet`/`slice` mapping policy, including `none`, x/y alignment and optional `defer` semantics where applicable.
- Handle non-zero viewBox origins and root viewport dimensions consistently.
- Add fixtures with wide, tall and square viewBoxes in wide, tall and square viewports, plus explicit `none`, `meet`, and `slice`.
- Compare key landmarks and the whole-canvas screenshot with a browser or usvg/resvg reference.

### SVG-004 — Affine transforms are not preserved by basic shape conversion

**Severity:** P0/P1 depending on artwork.  
**Status:** SOURCE-CONFIRMED.

The parser accumulates translation/scale/rotation/matrix into `SvgAffine`, but the destination shape model is axis-aligned for `Rect` and `Ellipse`.

- A transformed rectangle is reduced by transforming two opposite corners and taking min/max. A rotated or skewed rectangle becomes an axis-aligned bounding rectangle, not the original quadrilateral.
- A transformed circle/ellipse transforms its center and measures transformed X/Y basis lengths, but drops the orientation/shear relationship. A rotated ellipse cannot be represented correctly as the resulting axis-aligned ellipse.
- `skewX` and `skewY` are not implemented in `parse_svg_transform`.
- Stroke width is retained as a scalar and is not transformed consistently with the geometry. `stroke-width` is also forced through a minimum of 0.5 in the object emission path.

Required change:
- Normalize arbitrary affine-transformed simple shapes to editable path geometry when the app has no transform-aware primitive model, or add an explicit transform spine only if multiple real consumers justify it.
- Preserve affine transform order according to SVG matrix composition.
- Handle skewX/skewY.
- Define stroke transformation for uniform/non-uniform scale, rotation, skew, and `vector-effect="non-scaling-stroke"`; otherwise produce a clear approximation note.
- Add transform composition tests for nested groups and basic shapes, including negative scale and rotation around a non-origin point.

### SVG-005 — Multi-contour paths and fill rules cannot round-trip through the local shape model

**Severity:** P0 for logos, typography outlines, icons and compound illustrations.  
**Status:** SOURCE-CONFIRMED model limitation.

The custom parser converts each subpath from one SVG `<path>` element into a separate child object and wraps multiple subpaths in a `Shape::Group`. The local `Shape::Path` stores one point list, one closed flag, and one list of cubic handles. It has no representation for:
- multiple contours owned by one filled path;
- `fill-rule="evenodd"` versus `nonzero`;
- per-contour winding needed to represent counters/holes;
- the relationship between a compound fill and its interior holes.

Separating contours into independent filled shapes is not equivalent to one SVG path. Letter counters, rings, cutouts, compound logos and overlapping winding shapes can be filled incorrectly.

There is a second adapter risk if reusing the separate `crates/io` SVG importer: `app/src/formats/fw_adapter.rs::convert_path` currently reads only `p.contours.first()`. A naive core-document → app-document conversion would discard every additional contour.

Required change:
- Choose a model representation that can preserve multiple closed/open contours, fill rule and contour winding as one paint operation.
- Update the renderer, hit testing, editing, transform and serialization paths consistently.
- Fix the core-to-app conversion boundary to preserve every contour before attempting to use `io::svgimport::decode`.
- Add fixtures for holes/counters, overlapping subpaths, same-winding and opposite-winding contours, even-odd and nonzero fills, open strokes mixed with closed fills, and nested compound groups.
- Verify editing one contour does not turn a compound fill into multiple independent fills.

### SVG-006 — Clip paths are dropped and masks are flattened to average opacity

**Severity:** P0 for clipping and masked illustrations.  
**Status:** SOURCE-CONFIRMED.

The custom parser skips `<clipPath>` and `<mask>` subtrees during drawable-object emission. For a recognized gradient-backed mask, it reduces the first and last stop alpha to their average and multiplies the entire object opacity. This destroys spatial mask information. A horizontal fade, circle mask or complex alpha stencil cannot be represented by one scalar opacity.

Required change:
- Decide and document how clip/mask data will be represented in the standalone app model.
- Preferred native-editable path: retain a clip/mask stack or masked group/subtree with explicit coordinate space and alpha semantics.
- Acceptable bounded fallback: rasterize only the unsupported masked/clipped subtree at an explicitly chosen resolution while keeping the rest of the imported document editable, and report exactly which subtree was rasterized.
- Strict mode must reject unsupported visible clip/mask constructs rather than silently change their meaning.
- Never substitute average alpha for spatial clipping/masking.
- Test objectBoundingBox/userSpaceOnUse, nested clips, intersecting clips, alpha/luminance masks, gradients in masks, transformed masks, groups with masks, and a mask on a solid-fill object.

### SVG-007 — Embedded images, use/symbol references and pattern paint servers are not handled

**Severity:** P1; P0 when they account for most of the artwork.  
**Status:** SOURCE-CONFIRMED.

The standalone parser has no drawable branches for `<image>`, `<use>`, `<symbol>` or `<pattern>`. These are common in exported UI assets, icon sets, logos and design-tool SVGs. The default branch skips the elements and their rendered contribution.

Required change:
- Implement local fragment reference expansion for `use` and `symbol`, with reference-cycle/depth protection and transform/style inheritance.
- Import embedded data-URI raster images. Support external file resources only through an explicit, bounded, user-consented resource policy; never fetch arbitrary network URLs by default.
- Implement raster-backed patterns when possible; rasterize only an unsupported pattern subtree when editable representation is impossible, with a report note.
- Keep nested SVG, missing resource, bad data-URI and cyclic reference behavior deterministic and testable.

### SVG-008 — CSS and presentation-attribute cascade is incomplete and can choose the wrong value

**Severity:** P1, often visible across an entire file.  
**Status:** SOURCE-CONFIRMED.

`merge_style_attr` only copies inline `style` properties when the presentation attribute is absent. Consequently, a same-element presentation attribute can override its inline `style` value, contrary to the CSS cascade. The importer also does not parse document-level `<style>` rules, class selectors or the full inherited presentation-property set. `class`, `id`-based selectors, `:root`, `currentColor`, CSS variables, display/visibility and related style semantics are not resolved.

Required change:
- Use a standards-aware style resolver (prefer the existing usvg tree) or define a deliberately bounded CSS subset with explicit unsupported reporting.
- Respect stylesheet, presentation attribute, inheritance and inline-style precedence.
- Add test fixtures for inline-vs-presentation conflicts, class rules, grouped inherited fill/stroke, CSS visibility, `currentColor`, opacity, font styles and specificity/ordering.
- Do not create a second hand-written CSS parser unless the supported subset is deliberately small, documented and fully tested.

### SVG-009 — Text import truncates or changes structured text

**Severity:** P1.  
**Status:** SOURCE-CONFIRMED limitations.

Text tokenization collects bytes up to the first closing-tag prefix. Nested `tspan` content and styles are not resolved as structured text runs. XML entities are not decoded. The app's simple text object also cannot express all SVG text layout features, such as text anchoring, per-span positioning, text paths, baseline shifts and complex shaping.

Required change:
- Import the supported editable subset into FireCraft text objects.
- For unsupported rich text, convert glyphs to editable path outlines through the standards-aware renderer/parser or rasterize the smallest text subtree, and report the loss of editability.
- Preserve visible text content; do not silently truncate at a nested `</tspan>`.
- Test XML entities, non-ASCII, nested spans, font weight/style/family, anchoring, baseline, transforms, textPath and whitespace.

### SVG-010 — XML tokenization and attribute decoding are not robust

**Severity:** P1 for real-world SVG compatibility; P0 if malformed import can panic or corrupt content.  
**Status:** SOURCE-CONFIRMED.

The custom tokenizer:
- finds the next `>` without respecting quoted attribute values;
- implements only a small subset of XML tokenization and does not produce parse errors;
- does not handle CDATA/doctype semantics as a real XML parser would;
- parses text content with a special-case scan rather than a tree;
- decodes attribute values byte-by-byte as `char`, corrupting non-ASCII UTF-8 values;
- does not XML-decode text/attribute entities.

A valid attribute such as `aria-label="A > B"` can terminate the token early. Non-ASCII values in attributes can be mojibaked.

Required change:
- Prefer `usvg::Tree::from_str` through the existing `crates/io::svgimport` parser boundary. If a custom tree/parser remains, use a proper XML parser and explicit parse errors.
- Add malformed XML, quotes, comments, CDATA, entity, Unicode attribute/text, namespaces and long-content fixtures.
- Ensure the parser never panics on invalid UTF-8, malformed structure or unexpected tag nesting.

### SVG-011 — Length units and numeric validation are too narrow

**Severity:** P1.  
**Status:** SOURCE-CONFIRMED.

`num_or` accepts bare numbers and a trailing `px`; other valid SVG/CSS units silently fall back. Root dimensions or geometry expressed in `mm`, `cm`, `in`, `pt`, `pc`, percentages, `em` or `rem` can resolve to defaults or zero, depending on the attribute. The parser does not provide a consistent DPI/reference context for CSS absolute units or percentage geometry. Numeric values also need explicit finite/range validation before they reach bounds and render math.

Required change:
- Implement the SVG/CSS length conversion rules against the root viewport and document DPI/reference context.
- Treat percentages according to the specific attribute's reference box, not as a generic numeric suffix.
- Reject or report non-finite and out-of-range geometry; never silently coerce valid source lengths to zero.
- Test root lengths, x/y/width/height, radius, stroke width, font size, percentages and nested viewport units.

### SVG-012 — Line paint defaults and stroke handling can create incorrect strokes

**Severity:** P1.  
**Status:** SOURCE-CONFIRMED.

The line conversion uses `stroke_col.or(fill_col)`. SVG lines are stroked open geometry; an absent stroke is not replaced by the inherited/default fill. Since the parser initializes fill to black, a line with no explicit stroke may be imported as a visible black stroke. The parser also applies a minimum width of 0.5 to the scalar stroke width and does not consistently handle width zero, cap/join, dash, opacity or transform effects.

Required change:
- Make `<line>` paint semantics stroke-only.
- Preserve zero-width/no-stroke behavior.
- Import linecap, linejoin, miterlimit, dasharray/dashoffset and stroke opacity where supported; otherwise report the specific approximation.
- Apply transforms consistently or convert the stroke outline to a path if that is the only faithful route through the local model.
- Test unstroked lines, fill-only line attributes, inherited stroke, zero width and nested scaled/rotated lines.

### SVG-013 — Missing or unsupported paint references can silently use stale/default fill

**Severity:** P1.  
**Status:** SOURCE-CONFIRMED.

When a fill is set to a `url(#id)`, the parser records a gradient reference but leaves the previous/default solid fill in `cur.fill`. If the reference is unresolved or points to an unsupported paint server (for example a pattern), the final object can retain that solid fallback without a warning. The result may look like a valid solid fill instead of clearly reporting the lost paint server.

Required change:
- Represent unresolved paint references explicitly through the import build phase.
- Apply standards-defined fallback paint only when it is explicitly present in the SVG.
- Otherwise report/drop/refuse the affected paint rather than leaking inherited black or a previous ancestor color.
- Test missing IDs, cyclic references, wrong definition types, pattern IDs, CSS fallback lists and explicit fallback color syntax.

### SVG-014 — Group opacity is flattened onto children, changing overlap compositing

**Severity:** P1.  
**Status:** SOURCE-CONFIRMED semantic mismatch.

Ordinary `<g opacity="...">` groups are flattened into individual objects. The opacity value is multiplied into each child. SVG group opacity is composited on the rendered group as a whole. For overlapping children, applying opacity independently to each child produces different overlap alpha/color than rendering the children together and applying group opacity once.

Required change:
- Preserve a group node for non-default opacity/blend/effect semantics.
- If the destination model cannot represent the group compositing contract, rasterize that smallest group subtree and report it; do not distribute opacity across children.
- Add a test with two overlapping opaque objects inside a translucent group and compare overlap pixels to a standards renderer.

### SVG-015 — Shape IDs and source-to-import provenance are lost

**Severity:** P2.  
**Status:** SOURCE-CONFIRMED / REVIEW REQUIRED.

Only a limited subset of IDs/names are transferred to the app model. Most generated shapes do not retain their source element ID, class, title/description or source location. This makes warnings, selection mapping, debugging, and targeted unsupported-subtree fallback harder.

Required change:
- Retain a stable import provenance key (source element ID plus deterministic generated ID where none exists) in import metadata.
- Preserve accessible title/description as object metadata where the model has a home, or include it in the import report.
- Ensure duplicate IDs and repeated `use` instances receive deterministic distinct instance identities.

### SVG-016 — Resource and complexity limits are not defined

**Severity:** P0 for untrusted imports.  
**Status:** SOURCE-CONFIRMED absence of importer-level budgets.

The custom tokenizer builds a complete token vector; attributes are cloned during definition collection; the gradient inheritance resolver recurses; path data can create arbitrarily many anchors; image references have no defined decode budget because the path is not implemented. There is no consistent cap for source bytes, element count/depth, reference depth, command count, object count, dimensions or output pixel area.

Required change:
- Define limits for SVG source bytes, XML element depth/count, reference-chain depth, path commands/anchors, object count, coordinate magnitude, canvas dimensions and any embedded image decoded pixels.
- Use checked arithmetic before allocating pixel buffers or large vectors.
- Reject cyclic/excessive references and deeply nested/oversized input deterministically.
- Keep remote URL loading disabled unless a future explicit, sandboxed user action is added.
- Add adversarial tests for deeply nested groups, long gradient-reference chains, huge viewBox/dimensions, many path commands, malformed tokens and large data URIs.

## 5. Existing fixes verified in source/task ledger

Do not re-open these as new bugs without finding a regression:

| Existing STAB-SVG task | Current disposition |
|---|---|
| STAB-SVG-002 | The close-tag guard is present in the current parser. |
| STAB-SVG-003 / 004 | Percentage `stop-opacity` and percentage gradient coordinates are parsed and covered by a focused test. |
| STAB-SVG-005 / 006 | Gradient href/xlink:href inheritance, cycles and local overrides have a resolver and tests. |
| STAB-SVG-007 / 008 | Group inherited gradients and explicit solid/none overrides are handled and tested. |
| STAB-SVG-009 | Gradient definitions are collected before geometry emission; forward references are covered. |
| STAB-SVG-010 / 011 | userSpaceOnUse gradient endpoints incorporate the accumulated geometry transform and have a translation regression. |
| STAB-SVG-012 / 014 | Mask handling was decoupled from gradient fill and the artificial opacity floor removed; zero-alpha result is tested. This does **not** establish spatial mask fidelity. |
| STAB-SVG-015 / 016 | Shared compound-path gradient is propagated to child subpaths; this does **not** fix compound path fill-rule/holes semantics. |

Remaining old ledger gaps:
- STAB-SVG-001 parser-state note remains open.
- STAB-SVG-013 spatial mask alpha remains partially implemented.
- STAB-SVG-017 regression corpus remains open.
- STAB-SVG-018 actual UI/browser visual comparison remains open.

## 6. Existing usvg importer: reuse opportunity, not a drop-in fix

The repository already contains a standards-aware parser path in `crates/io/src/svgimport.rs`:
- `usvg::Tree::from_str` parses SVG into a normalized tree.
- It enforces an element-depth ceiling.
- It returns `ImportedSvg { document, report }` instead of silently pretending full fidelity.
- It can represent more complex groups, paths, gradient fills, raster-backed patterns, embedded images and text outlines than the standalone custom parser.
- It explicitly reports current unsupported cases such as clips/masks (unmasked) and filters (unfiltered).

However, it targets the root `crates/doc` registry model, not the standalone app's local `app::doc::Document`.

**Do not blindly swap in `io::svgimport::decode` plus `fw_adapter::from_core_document`.** The current adapter's `convert_path` reads only `p.contours.first()`, so a multi-contour imported path loses every later contour. The standalone app model also lacks several semantics that the usvg tree can represent. A safe reuse strategy must first close the model/adapter gaps and preserve the importer report.

Recommended architecture:
1. Parse once using the existing usvg-based importer, with network access disabled and explicit resource/depth/size limits.
2. Produce a loss-aware intermediate representation or extend the app/core adapter so geometry/style semantics survive conversion.
3. Preserve all contours, fill rules, source IDs and required grouping/mask/clip semantics before reducing to local app objects.
4. For unsupported subtrees, choose a reported editable/raster fallback or reject in strict mode.
5. Keep the imported document plus structured report as one result flowing through desktop open, browser open and browser import.
6. Verify the standalone canvas renderer against the resulting app document; do not compare only the core importer output.

A second acceptable route is a full-featured XML/Tree parser feeding a shared import IR. It is not acceptable to continue adding isolated tag-string conditionals to the current tokenizer without addressing the representation/report contract.

## 7. Algorithm and performance recommendations

These are priorities after correctness, not premature optimization:

- **Avoid duplicated parsing.** Prefer the existing usvg tree parser as the standards front end, but only after its data can be converted without dropping contours or hiding unsupported features.
- **Build definitions once.** Keep the existing two-pass gradient/definition pattern. Extend it to IDs, styles, clip paths, masks, symbols and references; resolve references with an explicit depth/cycle budget and memoization.
- **Use an explicit scene/import tree.** A nested tree preserves group compositing, inherited style, clip/mask context, transforms, and source provenance more naturally than flattening everything while parsing.
- **Transform geometry once.** Compose parent and local affine transforms, validate the matrix, then bake into geometry once when required by the app model. Avoid applying transforms again during export or render.
- **Use SVG arc-to-cubic conversion with an error bound.** Segment count should respond to sweep angle and approximation tolerance rather than being fixed at eight.
- **Cache reusable work.** Cache decoded embedded image data and resolved definitions within one import transaction; avoid re-decoding the same data URI or re-resolving the same gradient/use reference.
- **Bound memory before allocation.** Check dimensions × bytes-per-pixel, element counts, path anchor totals and image pixels with checked arithmetic. Avoid building duplicate copies of very large token/attribute buffers.
- **Report parse/import metrics.** Capture source bytes, parse duration, node/element count, produced object count, rasterized subtree count and warning count. Metrics must not leak source content or remote resources.
- **Use raster fallback surgically.** If an SVG filter or clip/mask cannot be represented, rasterize only the affected subtree at a documented resolution/DPI, not the entire document.
- **Keep renderer parity measurable.** Differentially compare reference-browser pixels, imported FireCraft canvas pixels and export pixels. Report max/mean error and the location/area of the worst differences; do not accept a single whole-image average that hides missing small objects.

## 8. Required fixture corpus

Create a small hand-maintained corpus with source SVG, feature labels, expected report and expected output evidence. Every fixture must be minimal enough to identify one defect; include a few realistic combined examples as end-to-end tests.

Minimum groups:
- Viewport: viewBox origin, default aspect-ratio meet, slice, none, non-square viewport.
- Path: every command M/L/H/V/C/S/Q/T/A/Z; absolute/relative; rotated/large/small arcs; repeated groups; malformed and degenerate commands.
- Geometry: nested translate/scale/rotate/matrix/skew; rotated rect/ellipse; transformed stroke.
- Fill/stroke: solid, none, currentColor, fill/stroke opacity, linecap/join/dash, zero width, fill-rule evenodd/nonzero.
- Definitions: forward references, gradient inheritance, radial focus, gradientTransform, spreadMethod, pattern, use/symbol and cycles.
- Clipping/compositing: nested groups, opacity overlap, clipPath, alpha/luminance mask, transformed mask and mask over solid paint.
- Resources: embedded PNG/JPEG/WebP data URI, missing image, external file URI refusal, remote URL refusal, nested SVG image.
- Text/CSS: stylesheet, class, inline style precedence, inherited declarations, entities, Unicode, tspan, textPath, font variants, text anchor.
- Security/limits: deep nesting, many nodes, long refs, oversized dimensions, large data URI, NaN/Inf, invalid XML.

For each supported feature compare:
1. Browser/standards-renderer source appearance.
2. FireCraft imported document structure and properties.
3. FireCraft canvas appearance.
4. FireCraft exported SVG/raster appearance.

Record each unsupported or approximated feature explicitly; a browser-looking screenshot alone does not prove editability.

## 9. Validation gates

A source fix is not complete until it passes:
- Focused importer/parser unit test.
- Path/geometry model and conversion tests.
- Existing standalone app test suite and strict Clippy.
- Desktop file-open and browser open/import paths.
- Real browser comparison against the original SVG.
- Native FireCraft build and WASM release/browser test.
- Save/reopen and SVG/raster export round-trip.
- Performance/memory checks on the fixture corpus and adversarial limits.
- A user-facing report review for skipped, rasterized and approximated subtrees.

Each evidence receipt records exact source SHA, app build, OS/browser, viewport, zoom, DPR, source SVG SHA-256, steps, test command/output, screenshot paths and report contents.

## 10. Current disposition

No code was changed in this audit. No customer SVG was available for reproduction. The findings are based on the current source and existing regression tests. The next agent should start with Phase 0 and the atomic ledger, then reproduce each high-impact case with isolated fixtures before changing the importer. Do not label a parser, renderer, or round-trip fix complete without evidence at all relevant stages.


## 11. Execution tracking

Implementation tasks are tracked in the [Editor Correctness Stabilization task ledger](../tasks/EDITOR-CORRECTNESS-STABILIZATION-TASKS.md), new rows **STAB-SVG-019 through STAB-SVG-037**. Follow the [SVG Import and Render Fidelity Execution Plan](../planning/SVG-IMPORT-RENDER-FIDELITY-PLAN-2026-12-23.md) and the [agent handoff](../history/SVG-IMPORT-RENDER-FIDELITY-HANDOFF-2026-12-23.md).

No importer, model or renderer code has been changed as part of this audit. The first implementation task is exact reproduction with a real SVG and stage-by-stage evidence; subsequent fixes must be committed and validated atomically.
