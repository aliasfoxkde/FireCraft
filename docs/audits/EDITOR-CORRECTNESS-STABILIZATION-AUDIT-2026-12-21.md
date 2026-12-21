# Editor Correctness & Interoperability Stabilization — Baseline Audit

**Audit date:** 2026-12-21  
**Repository:** aliasfoxkde/FireCraft  
**Production baseline:** main at 3a8a7d62b48830961f4d6b2bb60ed44a34a6a317  
**Active feature integration:** PR #329, branch feat/consolidate-2026-12-21  
**Feature integration head at audit:** 99bf80c98ed4b7cd9f89091cb5a688a71581cf05  
**Stabilization branch:** work/editor-correctness-stabilization-2026-12-21  
**Stabilization branch base:** 99bf80c98ed4b7cd9f89091cb5a688a71581cf05  
**Published release:** v0.4.5 (2026-12-18)

## Executive assessment

FireCraft has made strong progress in repository consolidation, geometry operations, native Fireworks parsing/writing, and engineering infrastructure. The current work is not merely cosmetic. The recent changes address meaningful editor workflows.

The immediate risk is that several new capabilities are broader than their demonstrated correctness. In particular:

1. New persisted paint fields may make older journals or saved model data fail to deserialize.
2. Nested-group Subselection identifies child objects in some hit tests but does not consistently route all editing operations to that child.
3. SVG gradient and mask import silently approximates or loses supported-looking input.
4. Bitmap tracing can lose alpha, interior contours, and sharp boundaries.
5. Geometry changes have interacting resize paths that need regression coverage.
6. Native Fireworks compatibility remains externally unverified, despite real progress on chunk structure and color encoding.
7. The live task ledger and roadmap contain stale integration snapshots.

The next milestone should therefore be **document integrity, deterministic editing, file fidelity, and exact-build verification**, not additional broad feature expansion.

This document is a point-in-time audit, not a claim that all findings are defects. Each candidate must be reproduced against the exact branch head before implementation. Where an automated review finding is stale or incorrect, record the reason and close it with evidence.

## 1. Repository and PR state

### Main and release

- GitHub main: 3a8a7d62b48830961f4d6b2bb60ed44a34a6a317.
- Source manifest version: 0.4.5.
- Latest published release: v0.4.5, published 2026-12-18.
- v0.4.5 contains 11 published assets. The audited assets include Linux native packages and a Web bundle; there are no Windows or macOS application packages in that release.
- Do not infer platform support from source compilation alone. A release package must be produced, installed/launched, and tested on its target platform.

### PR #329

PR: https://github.com/aliasfoxkde/FireCraft/pull/329

- Base: main at 3a8a7d62.
- Head at this audit: 99bf80c98ed4b7cd9f89091cb5a688a71581cf05.
- 22 commits.
- 78 changed files.
- Approximately +3,090 / -484 lines.
- Open and reported mergeable.
- Consolidates work associated with PRs #324–#328 and adds grouped Subselection, tool fixes, SVG gradient/mask import, bitmap vectorization/TraceDraw, Fireworks encoding changes, opt-in extension changes, and paint-model work.

PR #329 is not a small patch. It must be reviewed as multiple work packages with separate acceptance evidence.

### Exact-head workflow state

Latest runs observed for head 99bf80c:

| Workflow | Run | Observed state |
|---|---:|---|
| CI (cross-platform) | 50776808265 | Queued |
| CodeQL | 50776808612 | In progress (latest recheck) |
| Code coverage | 50776808684 | In progress |
| CI (backup) | 50776809082 | In progress |

No final green result was available for this exact head at the audit snapshot.

For context only, the previous PR head 07e1648 had coverage and CodeQL success, while backup CI failed at the full xtask gate and cross-platform CI concluded failure after macOS ARM64 was cancelled and Windows passed. Those are historical previous-head results, not the verdict for 99bf80c. Re-run and judge only exact-head results after subsequent changes.

## 2. Source-backed findings

### STAB-DATA — Persisted PaintStyle compatibility

**Relevant source:** crates/doc/src/model.rs, PaintStyle and its Serde attributes.  
**Observed:** PaintStyle now includes eight new persisted fields:

- fill_edge
- fill_feather
- fill_texture
- fill_texture_amount
- fill_texture_transparent
- stroke_position
- stroke_style
- stroke_edge

PaintStyle derives Serialize/Deserialize and Default, but the current struct definition does not declare struct-level or per-field Serde defaults for the new fields.

Deriving Default alone does not cause Serde to fill absent fields during deserialization. Older serialized values can therefore fail when a new required field is absent. The PR review specifically identifies replay of older style.importLibrary journal entries as a failure scenario.

**Required analysis:** Trace every serialization path before selecting the fix. Determine whether PaintStyle is embedded in journals, style libraries, documents, IPC payloads, or fixtures. Use explicit semantic defaults that preserve old behavior. Do not hide missing required fields on unrelated model types.

**Reference pattern:** app/src/doc/mod.rs has field-level Serde defaults for paint fields on Obj. Consider the same explicit compatibility pattern, but confirm the correct semantic defaults for the core PaintStyle model.

### STAB-SEL — Nested-group Subselection is not one coherent editing target

**Relevant source:** app/src/app.rs, app/src/app/edit.rs, app/src/app/object.rs, app/src/canvas/hit_test.rs, app/src/panels/bodies.rs / Path panel operations.

The branch adds selected_group_path and nested-child hit testing. Source review found several paths that still use the top-level selected_object or with_selected_mut:

- Selection replacement can leave selected_group_path / selected_path_nodes referring to an old object (for example ungroup_selected and sibling selection-replacement paths).
- Primitive outline editing can recognize a child in a group but then inspect the top-level Group and start a whole-group move instead of editing the child.
- Marquee selection's keep-path decision still checks the top-level object. Release-time anchor collection also uses top-level selection.
- Path actions such as Corner, Smooth, Sharpen Corner, Delete Point and related operations need to resolve the same nested child as the canvas anchor-drag path.

**Impact:** visual selection/handles can describe one target while the mutation or drag applies to another. This is a data-integrity and trust issue, not merely a UI defect.

**Required design:** Define a single path/target resolution contract for selection, hit testing and mutation. Avoid separate ad-hoc nested traversal in each button handler. Define the behavior for nested groups, nested groups containing groups, stale paths, deleted children, ungroup, duplicate, undo/redo, selection toggles, and multi-selection.

### STAB-GEO — Geometry operations need cross-path invariants

**Relevant source:** app/src/doc/mod.rs, app/src/app.rs, app/src/app/arrange.rs, app/src/canvas.rs.

Candidate findings from the PR review:

- Rounded-rectangle corner radius may be scaled in Obj::set_bounds and then scaled again by apply_image_size_advanced when scale_styles is enabled. A 2× image resize with initial radius 10 can incorrectly produce 40 rather than 20.
- The radius must still scale during ordinary object resizing. The correct fix belongs at the caller/operation contract; do not simply remove radius scaling globally.
- flatten_path tolerance must remain bounded in screen space at high zoom. A fixed document-space tolerance can visibly flatten a cubic at 1600% zoom. Review every call site, not just one.

Test ordinary resize, group resize, image-size resize with scale-styles on/off, non-uniform scale, rotation, undo/redo and save/reload.

### STAB-SVG — SVG import currently loses or approximates important semantics

**Relevant source:** app/src/formats/svg_import.rs, app/src/formats/tests.rs, app/src/doc/gradient.rs, app/src/canvas.rs.

The current importer adds definitions, gradients, masks and url(#id) references. The source and PR review identify these candidate defects:

1. Definition/mask group nesting can corrupt the live style stack when a skipped open tag is later closed.
2. Percentage-valued x1/y1/x2/y2/cx/cy/r attributes are parsed with numeric fallbacks; values such as y2="100%" can become zero.
3. stop-opacity="50%" is not interpreted as 0.5.
4. Gradient href/xlink:href inheritance is not resolved before default stops are created.
5. Gradient paint references inherited through groups are not carried consistently in SvgState.
6. Forward references (shape before gradient/mask definition) can fail because references are resolved during the same traversal.
7. userSpaceOnUse gradient endpoints need the effective geometry transform before normalization against transformed bounds.
8. Mask processing is currently coupled to successful gradient-fill resolution, so a mask on a solid-filled shape can be ignored.
9. Spatial mask alpha is reduced to average object opacity, with an artificial minimum. This changes the visual result.
10. Compound-path gradients are assigned to the parent group but the renderer draws children; the child paths can remain solid-filled.

Do not patch these as ten unrelated conditionals without first specifying the parser stages and state invariants. A small two-pass design (collect definitions, then resolve/build geometry) may be appropriate, but prove it with concrete tests and avoid overengineering.

**Mask policy:** Preserve spatial opacity if the existing document representation supports it. If it does not, do not silently average it. Either provide a clearly reported fidelity fallback (for example rasterize only the affected masked subtree while preserving the rest of the document) or defer/reject that construct with an explicit import warning. Choose after inspecting the existing model and its visual semantics.

### STAB-TRACE — Bitmap vectorization is experimental

**Relevant source:** app/src/app/vectorize.rs, app/src/doc/mod.rs, app/src/canvas.rs.

Candidate problems visible in the current implementation:

- Only an exterior boundary is emitted; enclosed transparent holes are not represented in path_holes.
- Palette extraction stores RGB and traced fills use opaque Color32::from_rgb, dropping partial alpha.
- Gradient detection can accept a sharp two-color boundary as a smooth three-stop gradient because its current checks compare insufficient samples.
- Boundary-walk direction/adjacency logic can miss an L-shaped region.
- TraceDraw's UI description can promise canvas insertion although the current action sends a request and displays generated SVG text in chat.

**Product rule:** A trace operation must not silently alter transparency, fill holes, merge hard boundaries into gradients, or claim to insert artwork when it only generated text.

Until the fidelity cases pass, label the function Experimental/Preview and make its output reversible. Preserve the original bitmap and use a single undo transaction for any inserted vector result.

### STAB-PAINT — New paint operations and validation

**Relevant source:** crates/engine/src/catalog/path.rs, crates/doc/src/model.rs, app/src/canvas.rs.

Candidate issues:

- New Pencil drawing uses the stroke color, but the live preview still appears to select app.fill in the Pencil branch.
- Fill edge and feather metadata may not be synchronized with the chosen hard/soft paint mode in both new-paint and existing-paint branches.
- PaintStyle::validate uses f64::clamp. NaN remains NaN; values that are documented as bounded can still be invalid. Define a policy: finite in-range values pass unchanged, infinities clamp to the appropriate endpoint, NaN maps to the documented default (or is rejected if the surrounding API is fallible).

### STAB-UI — Properties controls should not disappear during an active tool gesture

The PR review notes that Tool Size and Intensity controls are inside the no-selection inspector branch. Switching to Freeform/Reshape while a path remains selected can therefore hide the controls the tool needs.

Move the controls to a tool-context area that remains visible with an object selected, without duplicating the same settings in multiple inspector branches.

### STAB-DOC — Handoff and evidence commands must be executable as written

The PR review identifies command/path defects in newly added supporting docs:

- A visual capture handoff builds to an explicit CARGO_TARGET_DIR but launches a binary from a different target directory; the capture can accidentally use a stale binary.
- A handoff uses sequential cd app commands in one persistent shell; the second cd app fails and later scripts execute from the wrong directory.
- A CS6 reference handoff uses cargo run -p app, which launches the root workspace package rather than the standalone app that owns the adapter being verified. Use the standalone manifest explicitly.

These are small fixes but they undermine trust in evidence. All copied commands must be tested from the stated working directory.

### STAB-FW — Fireworks interop remains externally unverified

**Relevant documentation:** docs/features/native-fireworks-interop.md; issue #289.

Recent genuine CS6 sample inspection identified and corrected:
- MKBv VRSi/VRMi fields and transparent BGCi.
- Missing mkBF on fresh native saves.
- Fireworks chunk ordering relative to IDAT.
- ARGB channel ordering.

These are meaningful improvements. However, the compatibility matrix still correctly records no completed bidirectional CS6 verification.

Known lossy boundaries include:
- multi-contour paths;
- rich text runs;
- native effects parameter editing;
- gradient kinds without direct native equivalents;
- spatial masks and incomplete gradient UI;
- unknown-node association based on container path and child index, which can be fragile after structural changes.

Issue #289 is OPEN. The reporter also asked whether GitHub attachment handling damages the internal Fireworks data. Do not answer based on assumption. Compare the sender's original file SHA-256 with the downloaded attachment bytes. If the sender cannot supply a digest, request the original file as a ZIP with a SHA-256 manifest and compare both downloads. Do not commit customer-provided files or publicly redistribute proprietary samples.

## 3. Review comment disposition

PR #329 has 29 inline review observations at the audit snapshot. The important current-source groups are:

- Nested selection state and grouped path operations.
- PaintStyle backwards compatibility and NaN validation.
- SVG definition, inheritance, coordinate and mask fidelity.
- Bitmap vectorization topology and alpha.
- Geometry radius scaling and high-zoom flattening.
- Pencil preview color and Freeform/Reshape control visibility.
- Fill-edge metadata synchronization.
- Evidence handoff command correctness.

The automated review is a source of candidate defects, not a mandate. For each item, record one of:
- CONFIRMED — reproduced or directly proven by current source and a failing regression.
- FIXED — verified on current target SHA with a regression.
- STALE — later code has already fixed it; cite the exact commit and test.
- NOT_A_BUG — explain the actual behavior and test.
- DEFERRED — accepted product limitation with user-visible warning and a tracked follow-up.

Do not leave the review's valid data-integrity findings unresolved because they were labelled “Minor” by an automated reviewer.

## 4. Current quality and release evidence

The live repository quality ledger's latest recorded full workspace coverage is approximately:
- Root workspace: 80.9% lines / 77.2% functions.
- Standalone app: 68.1% lines / 72.8% functions.

These are recorded historical measurements, not a freshly measured result for PR #329 head. Root configured thresholds are 80% lines / 77% functions; standalone-app thresholds are currently zero. The 99% project goal is not met. Do not inflate coverage with trivial assertions or change exclusions to improve the headline.

The 99-feature AT-10 visual/functional inventory remains incomplete; features need build-matched evidence and independent verification.

The current release v0.4.5 does not contain Windows or macOS packages. Platform build success alone does not close packaging, install, launch or functional verification.

## 5. Audit conclusion

PR #329 is useful, but it should not be merged on the basis of its current feature summary or the earlier test count. The new branch is intended to turn the outstanding correctness and interoperability risks into a dependency-ordered, reproducible stabilization program.

The release acceptance bar is not “all tests green.” It is:
- old documents still open;
- edit operations target exactly the selected object;
- geometry remains correct through every supported transform path;
- imported SVG looks right and has honest fidelity reporting;
- traced bitmaps preserve essential topology and alpha;
- genuine Fireworks files open, remain editable, save, and round-trip as claimed;
- Fireworks is used as the behavioral/visual source of truth for comparable operations;
- native, WASM, and platform packages are tested on exact builds;
- no unsupported capability is marketed as complete.

No application code, PR #329, issue #289, release, or production branch was modified by this audit.