# SVG Import and Render Fidelity — Execution Plan

**Branch:** `work/svg-import-render-fidelity-2026-12-23`  
**Base:** `da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba` (`main`, v0.4.7 source baseline)  
**Audit:** [SVG Import and Rendering Fidelity Audit](../audits/SVG-IMPORT-AND-RENDER-FIDELITY-AUDIT-2026-12-23.md)  
**Atomic ledger:** [Editor Correctness Stabilization Tasks](../tasks/EDITOR-CORRECTNESS-STABILIZATION-TASKS.md)  
**Related work:** [existing stabilization plan](EDITOR-CORRECTNESS-STABILIZATION-PLAN-2026-12-21.md)

## Objective

Make SVG opening/import trustworthy: visible source content must either be represented accurately in the editable document, rasterized in a controlled and reported way, or explicitly rejected/reported. Prevent silent partial imports. Verify the full path from source SVG to imported model, canvas rendering, save/reopen and SVG/raster export.

This plan does not authorize a full renderer rewrite. The strongest source evidence points to parser/model conversion loss. Establish the failing stage before changing the canvas renderer.

## Non-negotiable rules

1. The standalone app path (`app/src/formats.rs` and `app/src/formats/svg_import.rs`) is the release path under audit. Do not confuse it with the separate `crates/io::svgimport` implementation.
2. Do not blindly replace the app importer with `io::svgimport::decode` + `fw_adapter::from_core_document`; current `convert_path` takes only the first contour.
3. No successful silent partial import. Emit a structured report with imported, approximated, rasterized, skipped and unsupported elements.
4. Preserve document meaning. Do not drop holes, clip/mask geometry, group compositing, stroke semantics or paint references silently.
5. Use the smallest correct owner. Extend the document model only where the importer and renderer both require the semantics.
6. Never fetch arbitrary remote URLs during import. Embedded data and explicitly chosen local resources only, under resource limits.
7. Do not rasterize the entire document to work around one unsupported subtree. Keep unrelated geometry editable.
8. Every fix gets an isolated regression fixture and a realistic combined fixture.
9. Keep browser/WASM and native app behavior consistent.
10. Never claim complete SVG support from a few curated examples.

## Phase 0 — Establish exact reproduction and parser-state map

- Confirm current branch/main SHA, toolchain, app build and no uncommitted source state.
- Create or obtain one failing SVG. Record byte length and SHA-256; retain an untouched original.
- Build a minimal fixture from the visible missing/incorrect element while keeping a copy of the original real-world SVG.
- Trace both desktop `open(path)` and `open_bytes(name, bytes)`, and browser FileMode::Open/Import.
- Record source SVG → token/tree → app Document → canvas → exported SVG/raster.
- Reconcile STAB-SVG-002..016 against current source/tests. Mark fixed items fixed and keep real remaining gaps open.
- Establish build-matched baseline screenshots and document-object inventory.

**Exit:** exact baseline and one reproducible missing/incorrect element; no parser rewrite yet.

## Phase 1 — Stop silent data loss and define import contract (P0)

- Introduce `SvgImportResult { document, report }` and structured issue codes/severity/source element provenance.
- Separate malformed XML, unsupported semantics, deliberate approximation, raster fallback and hard failure.
- Keep all entry points on the same result contract.
- Present a concise import summary in the UI with details available for inspection.
- Provide strict mode for workflows that must not accept a lossy import.
- Add tests proving unsupported visible source elements cannot disappear without a report.

**Exit:** every input either imports with an accurate report or fails clearly.

## Phase 2 — Replace/normalize parsing with a standards-aware tree (P0/P1)

- Prototype reuse of `crates/io::svgimport::decode` / `usvg::Tree` and compare supported output against the current app parser.
- Build a loss-aware adapter/IR before using it in the standalone app.
- First fix multi-contour preservation and fill rules in `app/src/formats/fw_adapter.rs` and app document/render paths, or bypass the lossy adapter with a direct tree-to-app conversion.
- Preserve group hierarchy, transforms, opacity, paint and source IDs.
- Define XML, CSS, reference-resolution, image-resource and depth/size budgets.
- Keep the import report through conversion; never drop warnings at the adapter boundary.

**Decision gate:** retain the current parser only if a proper XML tree + bounded style resolution is materially worse for compatibility/maintainability than usvg and there is a written reason. Do not build a parallel XML/CSS implementation without evidence.

**Exit:** malformed XML produces clear errors; complex structure is represented by a stable normalized tree and loss-aware conversion.

## Phase 3 — Geometry correctness (P0)

- Implement exact SVG elliptical arc endpoint-to-center conversion and tolerance-bounded cubic conversion.
- Implement preserveAspectRatio mapping for root viewBox.
- Convert transformed rectangles/ellipses to paths or preserve explicit transforms.
- Implement skewX/skewY, correct transform order and stroke scaling/vector-effect behavior.
- Parse SVG length units/percentages with correct viewport context and validate finite coordinates.
- Fix line no-stroke/fill behavior, zero-width and linecap/join/dashes.
- Add geometry property and pixel-differential tests.

**Exit:** geometry/path fixtures match independent renderer within recorded tolerances.

## Phase 4 — Fill, contour, clip and compositing semantics (P0/P1)

- Extend path model/render/export for multiple contours and fill-rule semantics.
- Preserve hole/counter/winding behavior under edit/transform/save/reopen.
- Preserve group opacity by retaining compositing groups or rasterize a smallest unsupported group.
- Add clip-path representation or explicit subtree raster fallback.
- Replace average-opacity masks with spatial alpha/luminance mask representation or bounded subtree raster fallback.
- Complete gradientTransform, radial focus, spreadMethod and supported interpolation; report anything not supported.
- Reject/report unresolved paint references rather than using inherited/default color.

**Exit:** compound paths, overlap opacity, masks/clips and gradients match the reference behavior; unsupported cases are explicit.

## Phase 5 — Resources, symbols, patterns, text and CSS (P1)

- Add embedded image/data URI import with MIME validation and pixel/decode limits.
- Implement local `use`/symbol instance resolution and reference-cycle/depth guards.
- Add raster-backed pattern import; report vector pattern limitations.
- Resolve CSS stylesheet/class/inheritance/cascade correctly, or use usvg's computed values.
- Decode XML entities, Unicode and nested text spans; preserve editable text when supported, otherwise outline/rasterize the smallest text subtree with explicit report.
- Handle filters through native effects only where semantic mapping is proven; otherwise render the affected subtree and report.
- Keep external resource policy deny-by-default.

**Exit:** common real-world design-tool exports retain visible appearance and provide honest editability/approximation reports.

## Phase 6 — Differential corpus and renderer diagnosis (P1)

- Build corpus of minimal fixtures plus realistic mixed-feature SVGs.
- Use a browser/standards renderer as reference with fixed viewport/background/DPR.
- Capture imported FireCraft document model and canvas.
- Compare pixel diffs; report max/mean delta, worst location, changed area and object-count deltas.
- Compare FireCraft SVG and raster exports separately.
- Test small icon and large canvas workflows at several zoom scales.
- Add CI parser/import tests. Keep expensive visual differential tests as an explicit release gate if CI budget requires.

**Exit:** each supported feature has a passing source→model→canvas→export receipt; every exception is listed.

## Phase 7 — Performance, resource limits and hardening (P1)

- Benchmark parse, tree normalization, document conversion and first render separately.
- Measure 1 MB, 10 MB and bounded large-document fixtures plus many-path and many-image cases.
- Add limits for source bytes, depth, nodes, paths/commands, gradient/use references, decoded images, total pixels and object count.
- Cache resolved definitions and decoded data URIs per import transaction.
- Avoid repeated full token scans, per-element attribute cloning and unbounded recursion.
- Check allocations/checked arithmetic and cancellation behavior for long imports.
- Verify no filesystem or network resource access occurs without a deliberate local/consented path.

**Exit:** no unbounded resource path; common and large fixtures remain responsive within recorded budgets.

## Phase 8 — Documentation, release and validation

- Update the SVG support matrix with exact implemented/partial/unsupported semantics and links to fixtures.
- Document import warnings and raster fallback behavior.
- Run standalone app tests, strict Clippy, root CI, WASM release build, real-browser test, native smoke test and SVG differential corpus.
- Have an independent reviewer try real SVGs without being told what was dropped.
- Verify open, import, save/reopen and SVG/PNG export on the same source set.
- Update STAB-SVG task statuses only when proof is recorded.

**Exit:** no silent content loss, all P0/P1 defects fixed or explicitly blocked, and no release claim exceeds the tested feature matrix.

## Recommended implementation order

1. Reproduce current missing-content case and add parser result/report.
2. Fix arc geometry and viewBox aspect mapping.
3. Solve multi-contour/fill-rule representation before integrating usvg output.
4. Normalize affine transforms and stroke semantics.
5. Implement masks/clips/group compositing with native model or subtree fallback.
6. Add images/use/pattern/text/CSS coverage by real-world corpus frequency.
7. Profile and harden after semantics stabilize.

This ordering prevents investment in faster parsing of content that still cannot be represented by the document model.
