# Creative Extension Library — repository audit

**Date:** 2026-12-27 · **Baseline:** `main` at `21827c83297153a5cdbed7dfb1d13a68f607a620` (source v0.4.8)  
**Scope:** GitHub source, extension architecture, branch inventory, public catalogue and documentation. This is not a fresh native/WASM build or hands-on application test.

## Executive assessment

FireCraft is a substantial beta editor, not a blank-slate prototype. It has a Rust vector/bitmap editing foundation, native and WASM targets, CLI/MCP surfaces, an in-app extension manager, searchable documentation, an online extension catalogue and a real Diagram Studio pilot. CI includes cross-platform, Docker, coverage and release workflows.

The largest risk is **consolidation and evidence**, not a shortage of features. Two app trees remain, numerous work branches diverge from main, external Fireworks compatibility is not fully proven, and the extension metadata layer is ahead of the executable runtime. The seven new ideas are appropriate as opt-in roadmap entries, but must not look like working plugins.

## Strengths

- Layered vector/bitmap editing, paths, text, filters/effects, pages/states, symbols, import/export and undo/redo.
- A shared operation-registry direction spanning GUI, CLI, scripting and MCP.
- Native desktop and browser/WASM support with dedicated CI.
- In-app extension manager with global/per-entry controls, search, filters and settings import/export.
- Typed schema-v1 manifest parser with bounded metadata and declared capabilities.
- Diagram Studio pilot: starter types, basic graph editing, rule checks and editable FireCraft vector-group output.
- Markdown-based documentation with two generated portals: the live GitHub Pages portal is built by `scripts/build_docs_site.py` into `site/documentation/`, while `docs/site/build.py` builds an offline portal into the WASM app distribution. Each has separate navigation/build paths and must keep content, screenshots and validation synchronized.

## Material gaps

| Priority | Area | Finding | Required next step |
|---|---|---|---|
| P0 | Branch consolidation | Mobile/tablet branch is 46 commits ahead and 5 behind main; older SimpleSculpt3D branch is 44 ahead and 5 behind. Other branches cover Application Bridge, Orbit/context menus, parity and site work. | Reconcile by exact commit and file ownership; do not merge large divergent branches wholesale. |
| P0 | Fireworks compatibility | Feature inventory records external Fireworks CS6 open/save verification as incomplete. Internal round-trip tests are not proof of external compatibility. | Build golden files and run side-by-side verification in Fireworks. |
| P0 | SVG fidelity | Issue #359 remains open for img2svg/SVG import-edit-save fidelity; gradients, masks/clips, transforms and loss reporting remain key risks. | Close fidelity gaps and disclose unsupported data before broad interchange claims. |
| P1 | Two app trees | Production code has not fully converged on one canonical engine session/command path. | Finish consolidation before introducing another document/session authority. |
| P1 | Extension runtime | `crates/extensions` validates metadata only; it does not load code, sandbox code, grant permissions or dispatch operations. | Approve SDK, dispatcher, permissions, isolation, provenance/signing, updates and rollback before executable community packages. |
| P1 | Extension lifecycle | Restart persistence, revocation, cancellation, owned-UI cleanup and uninstall need stronger end-to-end proof. | Add lifecycle tests on native and WASM. |
| P1 | Diagram Studio | Graph semantics are in-memory; only inserted vector groups persist. The pilot's layout/rules are limited. | Persist diagram data and route mutations through canonical session/undo. |
| P1 | Accessibility | Feature notes indicate the Web accessibility tree is not fully available, even though keyboard workflows exist. | Audit screen-reader semantics separately from keyboard access. |
| P1 | Mobile/tablet | A substantial responsive branch exists but is not merged to main. | Validate both orientations, performance and parity before claiming support. |
| P2 | Documentation | Tutorials note missing workflow-verified screenshots/sample projects; usage/roadmap contain historical versions and figures. | Reconcile claims and mark workflows draft, verified or platform-limited. |
| P2 | Performance evidence | This source review did not establish representative end-user time/memory budgets for large files on native and WASM. | Add open/render/undo/export benchmarks and explicit regression budgets. |

## Extension architecture: three distinct states

1. **Bundled working extension:** implemented in FireCraft, disabled by default, and enable/disable controls real behavior.
2. **Metadata-only manifest:** validated package description; it cannot execute code or obtain host capabilities.
3. **Executable community package:** future functionality requiring approved SDK, host dispatcher, dispatch-time permission checks, isolation, publisher provenance, signing, compatibility, update and rollback.

Current schema-v1 capability names are declarations, not grants. The accepted vocabulary includes document summary/visible reads, active-layer writes, host-managed file open/save, network requests, clipboard and redacted diagnostics. Do not add arbitrary process execution or broad filesystem access until a reviewed host service and explicit prompt/checks exist.

## Branch and release snapshot

- Main source was v0.4.8; the latest published GitHub release remains **v0.4.7**. Do not conflate source version with published release.
- The v0.4.8 cross-platform CI run **52171702927** completed successfully; the Docker run **52171702895** also completed successfully.
- The v0.4.8 Release run **52171703095** failed specifically in **Create draft release** because `docs/releases/v0.4.8.md` was absent. Its artifact build, aggregate validation and Windows archive jobs succeeded; the macOS archive was skipped. This is a release-metadata gate failure, not evidence that the cross-platform build failed.
- A separate branch, `docs/release-v048-notes`, is one commit ahead of main and adds exactly the missing `docs/releases/v0.4.8.md`. Reconcile/merge that change and rerun the tag release workflow before treating v0.4.8 as the published baseline.
- The older SimpleSculpt3D branch only contains an external sculpting-page launcher; it is not the requested Sculta integration.
- Sculta's repository identifies GPL-3.0; FireCraft is Apache-2.0. Keep the planned integration as a separate CLI/MCP process and obtain legal/distribution review before packaging a companion binary or combined distribution.

## Recommended priority order

1. Stabilize release baseline, reconcile branches, verify external Fireworks compatibility and close high-impact SVG/document correctness gaps.
2. Finish two-tree consolidation and establish one document/session/undo authority.
3. Complete extension preference persistence, revocation and a reviewed host API/permission model.
4. Deliver extensions as separate slices: sprite sheet and scoped media manager first; then storyboard/comic; then Godot export and 3D viewer; Sculta after license review.
5. Refresh docs from exact-build workflows and build-matched screenshots.
6. Add measurable performance, accessibility, compatibility and format-fidelity gates.

## Audit limits

This was a GitHub source/metadata/branch review. No local clone, Rust test run, desktop/Web execution, new screenshots or genuine Fireworks comparison was performed. CI and implementation agents must validate this branch by exact commit SHA.
