# Agent Handoff — SVG Import and Render Fidelity

**Work only on branch:** `work/svg-import-render-fidelity-2026-12-23`  
**Base:** `main` at `da53f8bdd55369df5aa0d36f6ea8ac87e203c8ba`.

## Read first

1. `AGENTS.md`
2. [SVG Import and Rendering Fidelity Audit](../audits/SVG-IMPORT-AND-RENDER-FIDELITY-AUDIT-2026-12-23.md)
3. [SVG Import and Render Fidelity Execution Plan](../planning/SVG-IMPORT-RENDER-FIDELITY-PLAN-2026-12-23.md)
4. [Editor Correctness Stabilization task ledger](../tasks/EDITOR-CORRECTNESS-STABILIZATION-TASKS.md), Wave 4 and new SVG tasks STAB-SVG-019 onward.
5. [Existing editor correctness audit](../audits/EDITOR-CORRECTNESS-STABILIZATION-AUDIT-2026-12-21.md) and plan.
6. `app/src/formats/svg_import.rs`, `app/src/formats/svg_paths.rs`, `app/src/formats.rs`, `app/src/doc/shapes.rs`, `app/src/formats/fw_adapter.rs`.
7. `crates/io/src/svgimport.rs`, `crates/io/Cargo.toml`, and `xtask/src/svggolden.rs`.

## Assignment

Audit and repair the standalone SVG workflow end to end. Do not assume the canvas renderer is responsible. Trace the exact SVG through parsing, conversion, document storage, canvas display and export. The source audit confirms substantial loss occurs in the standalone importer and local model before rendering.

### Required first steps

1. Inspect `git status`, worktrees, branches and remotes. Preserve all existing work; do not switch or force-update other workstreams.
2. Confirm the exact branch base and current main head. Rebase is not authorized; report divergence and coordinate instead.
3. Ask for/locate the actual failing SVG if it is available in the working tree or as a user-provided attachment. Never invent a reproduction asset.
4. Record its SHA-256, size and source application/version if known. Keep the original immutable.
5. Reproduce desktop open, browser open and browser import. Capture exact build SHA and app viewport/zoom.
6. For one failing element, record: source element/style → imported object/model → FireCraft canvas → exported SVG/raster. Determine the first stage at which it disappears or changes.
7. Reconcile old STAB-SVG rows. Several earlier tasks are fixed; do not re-open them unless a regression is demonstrated.

### Implementation contract

- No successful silent partial imports. Add a structured import result/report and surface losses in the UI.
- Fix SVG arc geometry, viewBox preserveAspectRatio, affine shape conversion and stroke semantics.
- Preserve compound contours and fill rules before adopting the existing usvg parser.
- Never blindly route `io::svgimport::decode` through `fw_adapter::from_core_document`: `convert_path` currently imports only the first contour.
- Preserve clip/mask/group-opacity semantics or rasterize only the smallest affected subtree with a clear report.
- Support embedded resources and local `use` references safely. External/network resource loading is deny-by-default.
- Implement CSS/text/style features through usvg or a bounded, standards-aware layer. Do not grow another ad-hoc parser.
- Set explicit budgets for bytes, element depth/count, reference depth, path commands, canvas pixels, embedded image pixels and object count.
- Keep native and WASM import behavior aligned.

### Test requirements

Add minimal isolated SVG fixtures and realistic combined documents. At minimum test:
- Elliptical arcs with rotation and both large/sweep flags.
- Root viewBox aspect ratio, preserveAspectRatio meet/slice/none, and non-zero viewBox origin.
- Nested transforms, rotated/skewed rects/ellipses and transformed strokes.
- Compound paths with holes/counters and both fill rules.
- Overlapping translucent group children.
- Clip paths, alpha/luminance masks and gradients in masks.
- Embedded image/data URI, use/symbol, patterns and reference cycles.
- Stylesheets, class/inherited/inline precedence, currentColor, XML entities, Unicode, tspan and textPath.
- Malformed XML, quoted greater-than signs, deep nesting, huge dimensions, long paths and oversized resources.

Compare source SVG against a browser or independent standards renderer, FireCraft canvas, and FireCraft SVG/PNG exports. Parser unit tests alone are insufficient.

## Do not

- Do not rewrite the canvas renderer before proving the document model is correct.
- Do not merely add a dependency bump and assume the importer now uses it.
- Do not treat the root `crates/io` importer as the standalone app path.
- Do not silently skip unsupported objects or paint servers.
- Do not accept average alpha as a substitute for spatial mask semantics.
- Do not flatten every unsupported feature to one full-document bitmap.
- Do not mark existing STAB-SVG tasks complete without exact-SHA test/evidence receipts.
- Do not claim full SVG support from a small happy-path test set.

## Completion

Update the audit, task ledger, support matrix, tests, screenshot receipts and docs as each atomic task closes. Run standalone app tests, strict Clippy, root CI, WASM release build, browser E2E, native smoke tests and the differential corpus. Use an independent review pass to inspect imported artwork for missing pieces.

Open a PR only after implementation and validation. Leave external blockers explicit; do not merge as part of this assignment.
