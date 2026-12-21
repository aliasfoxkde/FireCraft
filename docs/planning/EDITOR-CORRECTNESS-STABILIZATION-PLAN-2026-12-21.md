# FireCraft — Editor Correctness, Native Interoperability & Stabilization Plan

**Work branch:** work/editor-correctness-stabilization-2026-12-21  
**Branch base:** PR #329 head 99bf80c98ed4b7cd9f89091cb5a688a71581cf05  
**Production main at branch creation:** 3a8a7d62b48830961f4d6b2bb60ed44a34a6a317  
**Active feature PR:** #329 (keep separate until its disposition is agreed)  
**Detailed audit:** ../audits/EDITOR-CORRECTNESS-STABILIZATION-AUDIT-2026-12-21.md  
**Atomic task ledger:** ../tasks/EDITOR-CORRECTNESS-STABILIZATION-TASKS.md  
**Agent handoff:** ../history/EDITOR-CORRECTNESS-STABILIZATION-ANTIGRAVITY-HANDOFF-2026-12-21.md

## 1. Purpose

Stabilize FireCraft's editing correctness and file fidelity before expanding the feature set or preparing a v1.0 release.

This is not a broad rewrite. Fix observable problems at the smallest correct owner, add focused regression coverage, compare the behavior against genuine Adobe Fireworks CS6, and keep the UI, CLI/MCP and native/WASM behavior consistent where they share an operation.

The application is a Fireworks-inspired graphics editor. Fireworks CS6 is the behavioral and visual reference for compatible existing workflows. FireCraft may modernize the presentation, but it must not silently change document meaning or claim compatibility without evidence.

## 2. Non-negotiable principles

1. **Document safety comes first.** A file that opens but silently loses layers, filters, paths, alpha, effects or editability is not a successful open.
2. **No hidden lossy fallback.** Raster fallback is recovery, not native-format compatibility. Warn when editable structure was not retained.
3. **One editing target.** The object shown as selected, outlined and handled must be the same object mutated by drag, menu, shortcut, inspector, command, CLI and MCP.
4. **One authoritative operation.** Do not implement a separate business rule for UI, CLI or MCP. Reuse the existing operation/session/undo authority.
5. **Fireworks comparison is evidence, not inspiration-only.** For comparable workflows, record Fireworks' observed behavior first, then reproduce it in FireCraft. Where FireCraft intentionally differs, document the reason and expected UX.
6. **Visual results matter.** A parser test is not enough for gradients, masks, paths, text, blend modes or geometry. Use screenshots from both applications at the same viewport/zoom.
7. **No false PASS.** Every task is OPEN, IN_PROGRESS, BLOCKED, or VERIFIED. VERIFIED requires exact source SHA, reproducible commands, regression evidence, and visual/platform evidence when the task is user-visible.
8. **Do not over-engineer.** Trace existing ownership and data structures before adding new types or abstractions. A new interface must solve multiple real callers or isolate a real external variation.
9. **Preserve all work.** Never destructive-reset, clean, rebase over, delete or force-push unreviewed worktrees/branches.
10. **No release or merge approval is implied.** The agent may prepare evidence and a candidate PR; owner approval remains required.

## 3. Scope and dependencies

### P0 — Integrity and editing correctness

- Backward-compatible deserialization for newly added PaintStyle fields.
- Selection/nested Subselection target consistency.
- Geometry scaling and high-zoom path fidelity.
- Paint-mode consistency and validation.
- Exact regression tests for all fixes.

### P1 — Import and vector fidelity

- SVG definition parsing, forward references, inheritance, transforms, gradients and masks.
- Bitmap trace topology, interior holes, alpha and boundary correctness.
- Honest UI status for experimental or lossy operations.

### P1 — Native Fireworks file compatibility

- Validate actual Adobe-produced files and FireCraft-produced files.
- Check GitHub upload/attachment binary integrity.
- Test FireCraft-to-Fireworks and Fireworks-to-FireCraft workflows.
- Preserve opaque native chunks and unknown data through edits.
- Keep the feature compatibility matrix honest.

### P1 — Visual and platform comparison

- Use Antigravity computer-use to operate Fireworks CS6 and FireCraft on the same Windows environment when possible.
- Use the integrated browser for GitHub issue attachments, source references, browser builds, and WebAssembly comparisons.
- Capture full-window and canvas-focused screenshots from exact builds.
- Test Windows/macOS/Linux native packages and WASM separately; do not infer support from compilation.

### P2 — Broader quality and roadmap

- Reconcile the 99-feature AT-10 audit.
- Ratchet app coverage from measured baselines.
- Complete the shared UI/theme/accessibility review without redesigning the Fireworks-style workbench.
- Keep extension runtime work opt-in and separately gated.
- Defer new AI, marketplace, cloud and mobile scope until the correctness gates are met.

## 4. Execution method

### Phase 0 — Freeze and understand the target

1. Read AGENTS.md and the relevant code-review, codebase-design, QA, format and architecture skills.
2. Confirm the work branch, its base SHA, worktree status, local changes, all five worktrees if they still exist, and active agent ownership.
3. Record PR #329 status and whether it is still open or already merged. If it has merged, update the integration base without rewriting history.
4. Re-run exact-head checks and capture the current baseline for app, workspace and WASM.
5. Classify every PR #329 review observation as confirmed, fixed, stale, not-a-bug or deferred.
6. Establish test fixtures. Preserve the original file, record SHA-256, and use copies for all destructive operations.
7. Make no product-code changes until each P0 task has a reproduction or a clear evidence-based explanation.

Exit: a pinned baseline, task classification, reproducible test inputs, and no unknown ownership of the current worktree.

### Phase 1 — Persisted data compatibility

Start with PaintStyle because incompatible deserialization can prevent users from reopening documents or replaying journal operations.

Trace every serialization path. Add explicit defaults only where old data legitimately omitted the new field. Keep default values semantically aligned with the old behavior. Add fixtures representing the old schema, including journal replay. Test both older and current data.

Do not change the document schema version unless the repository's schema migration contract requires it. If a version bump is needed, implement a forward migration and preserve unknown fields.

Exit: old saved examples and journals load and replay, new round trips remain stable, malformed data fails safely and clearly.

### Phase 2 — Nested selection and geometry correctness

Map every operation that replaces selection and every operation that reads or mutates the selected object.

Make the nested target part of the same selection invariant. Avoid storing a nested path independently from the selected top-level object without validation. On selection replacement, update or clear nested state atomically.

Test an outer Group containing a Rectangle, Path and sibling object. Select the child with Subselection. Drag a primitive outline, move an anchor, marquee-select anchors, invoke Corner/Smooth/Delete Point, then undo and redo. Only the intended child may change. Siblings and parent transforms remain stable.

Test grouped groups at more than one nesting depth. Test ungroup, duplicate, deletion, undo/redo, click-away and switching tools. Stale group paths must not display handles or mutate a different child.

Also fix radius scaling and flattening tolerance through shared geometry invariants. Include Image Size's scale-styles option because it is a separate caller from ordinary object resize.

Exit: the canvas outline, pointer hit test, selection state and operation target all identify the same object; geometry remains visually correct at 100%, 400%, 800% and 1600% zoom.

### Phase 3 — SVG import fidelity

Do not patch the importer blindly. First specify the parser state and resolution phases.

Recommended high-level flow:
1. Tokenize and parse the SVG document structure.
2. Collect defs, gradients, masks, clip paths and IDs without modifying live drawing styles.
3. Resolve href/xlink:href chains with cycle detection and inheritance rules.
4. Walk drawable elements with an explicit style/transform stack.
5. Resolve local and inherited paint references independent of element order.
6. Transform user-space coordinates correctly.
7. Build output shapes and apply masks using an honest supported representation.
8. Emit structured import warnings for unsupported constructs.

Use minimal fixtures where each file changes one semantic rule. Keep a combined regression fixture only after the isolated cases pass.

If the app cannot represent a spatial mask or compound-path gradient exactly, do not fake it by averaging opacity or applying a group property the renderer does not inherit. Design the smallest compatible representation or use an explicit visual-preserving raster fallback for that affected subtree, with a warning that editability was reduced.

Exit: the SVG fixture matrix passes functional, structural and visual comparisons. Definitions before/after shapes, nested groups, user-space transforms, percentage values, masks on solid/gradient fills and compound paths all behave as specified.

### Phase 4 — Bitmap vectorization

Define the trace contract before improving the algorithm:
- Supported input modes and alpha handling.
- Palette quantization behavior.
- Minimum area and filtering.
- Gradient detection criteria.
- Boundary topology and holes.
- Simplification and curve fitting tolerance.
- Expected output object count and layer ordering.
- Explicit cases where exact tracing is not possible.

A gradient candidate must be compared against the sampled source pixels. A sharp edge should fail gradient reconstruction and fall back to separate vector regions. Carry source alpha into the output. Build outer and interior contours; test donut/ring, L-shape, C-shape, islands, holes and narrow channels.

Do not claim “img2svg quality” based on a couple of rectangles. Use a small labeled benchmark corpus and compare original raster and traced output side by side. Keep original bitmap untouched and make tracing one undoable transaction.

Exit: tests prove topology and alpha preservation for the supported cases; output screenshots are visually compared. Unsupported cases are explicitly described as experimental or refused with an actionable message.

### Phase 5 — Fireworks as source of truth

Build a private, uncommitted reference corpus of genuine Fireworks CS6 documents. For each sample, record:
- source application/version/platform;
- file name or anonymized ID;
- original SHA-256 and byte size;
- known objects/layers/effects;
- tested operations;
- expected behavior;
- observed Fireworks result;
- observed FireCraft result;
- structural differences and visual differences;
- screenshot evidence;
- whether the source file is permitted to be retained/shared.

Never commit user/customer proprietary samples or Adobe binaries. Store only permitted fixtures. Keep a metadata manifest with hashes and feature labels where samples cannot be committed.

Run these directions:

**Fireworks → FireCraft**
1. Create/open a reference document in Fireworks.
2. Record its layers, groups, objects, text, gradients, filters, masks, alpha, dimensions and color values.
3. Save a copy as native Fireworks PNG.
4. Open the copy in FireCraft.
5. Compare visible output and object structure.
6. Edit a representative object and save under a new path.
7. Reopen in FireCraft and verify edits persist.
8. Record any unsupported or flattened properties.

**FireCraft → Fireworks**
1. Create a layered FireCraft document containing the supported test elements.
2. Save a copy as .fw.png.
3. Open that copy in Fireworks CS6. Do not overwrite the only original.
4. Record errors verbatim, editable structure, layers, text, gradients, filters and visual results.
5. Edit a layer/object in Fireworks and save under a new path.
6. Reopen in FireCraft and verify the native edit wins over stale FireCraft metadata when the freshness marker indicates a newer native tree.
7. Record all fields and features that remain lossy.

**GitHub attachment integrity**
1. Obtain the sender's original SHA-256 (or request a ZIP containing a SHA-256 manifest).
2. Download the exact GitHub attachment without re-saving it in an image editor.
3. Hash the downloaded bytes.
4. Compare exact SHA-256 and size.
5. If they differ, compare the ZIP path and original file hash to determine whether upload/download processing or user-side repackaging changed the bytes.
6. Never conclude GitHub preserves every file type without this test.

Exit: both directions pass for each feature marked compatible; issue #289 remains open until the external verification protocol has real evidence.

### Phase 6 — User-visible polish and evidence

Fix the Pencil preview color and the Freeform/Reshape control visibility. Review the full tool/inspector path with selected and unselected objects.

Use same-build screenshots. A capture must launch the binary produced by the same explicit target directory used by the build. Do not rely on an existing app/target/debug binary if CARGO_TARGET_DIR points elsewhere.

For every screenshot, record:
- exact commit SHA;
- command and build profile;
- binary path/hash where practical;
- OS, architecture, scale/DPI and screen resolution;
- application version;
- active tool, selected object, zoom and relevant panel state.

Compare Fireworks and FireCraft in matched viewports. Do not use generated mockups as acceptance evidence.

### Phase 7 — Full gates and release readiness

Run the documented authoritative gates from the repository root:

- cargo fmt --all -- --check
- cargo clippy --offline --workspace -- -D warnings
- cargo test --offline --workspace
- cargo fmt --manifest-path app/Cargo.toml -- --check
- cargo clippy --offline --manifest-path app/Cargo.toml --all-targets -- -D warnings
- cargo test --offline --manifest-path app/Cargo.toml
- cargo run --locked --offline -p xtask -- ci
- python scripts/check_docs.py

Run commands separately where different workspaces require separate invocation. Do not leave the shell in app/ when later root scripts are expected to run. Use subshells such as (cd app && cargo test --offline).

Also complete:
- WASM build and browser smoke;
- Windows x86_64 build, installer/package, install/launch and editing smoke;
- macOS ARM64 build, package, launch and editing smoke;
- Linux package install/launch;
- real Fireworks side-by-side tests;
- per-feature AT-10 evidence for affected features;
- release manifest, checksums, SBOM, provenance and artifact validation.

Do not lower coverage floors or security checks. Root measured coverage has been around 80.9% lines / 77.2% functions; standalone app around 68.1% lines / 72.8% functions with current app floors at zero. Re-measure at the final candidate SHA and set a reasoned ratchet plan. The 99% project target remains unmet.

Exit: all release-critical checks pass on one immutable candidate SHA; each unsupported area is explicitly documented and not advertised as compatible; owner reviews and approves release.

## 5. Fireworks comparison rules

Fireworks CS6 is the compatibility reference, not a source of code. Use it to observe and record behavior. Implement the behavior independently under FireCraft's clean-room rules.

For each comparable feature:
- capture the Fireworks result first;
- state what is visible and what is editable;
- identify keyboard/mouse actions;
- note default values and geometry;
- perform the same action in FireCraft;
- compare screenshots at matched zoom and window size;
- inspect the resulting document structure;
- save/reopen both;
- record the exact differences;
- decide whether FireCraft matches, intentionally modernizes, or lacks support.

Do not award a pass when only the screenshot looks similar if the resulting objects or editability differ.

## 6. Definition of done

The stabilization program is complete only when:

- Every P0 task is VERIFIED.
- Every P1 issue is either VERIFIED or explicitly deferred with a user-visible limitation and owner acceptance.
- Old PaintStyle/journal/document fixtures still deserialize and replay.
- Grouped Subselection and all point commands mutate the intended nested object.
- Geometry operations have tests covering ordinary, grouped and Image Size paths.
- SVG import has isolated regressions and side-by-side evidence for the supported subset.
- Vectorization preserves holes, alpha and hard boundaries for the supported subset.
- Fireworks-to-FireCraft and FireCraft-to-Fireworks tests have genuine CS6 evidence for all claimed capabilities.
- GitHub attachment byte preservation is answered with hash evidence.
- UI/commands/docs match actual behavior.
- Cross-platform artifacts are built and tested, not just compiled.
- AT-10 receipts and the live roadmap/task ledger reflect reality.
- Exact SHA, commands, test outcomes, screenshots and limitations are recorded.
- Owner approval is obtained before merge/release.

## 7. Work management

Use the atomic ledger as the execution authority. Do one atomic task at a time. Each task must name dependencies, touched files, tests, screenshots, and stop conditions. Use separate focused commits; do not bundle data migration, SVG rewrite, vector tracing, and UI copy changes into one large commit.

After each task:
1. Run its focused regression test.
2. Run relevant neighboring tests.
3. Run formatting and relevant strict lint.
4. Inspect the diff.
5. Update the task ledger with exact SHA and evidence path.
6. Recheck any previously open review finding affected by the change.
7. Stop if the data model or file format requires a new ADR or owner decision.

Do not start low-priority polish or feature expansion while any P0 integrity task is open.