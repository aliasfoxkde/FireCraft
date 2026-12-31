# Release roadmap — v0.4.9 through v0.5.0

**Updated:** 2026-12-30  
**Starting baseline:** published `v0.4.9` (2026-12-28) + 20 commits on `origin/main` (`b0474132`, live on GitHub Pages)  
**Status:** `v0.4.8`, `v0.4.9`, and `v0.4.10` are published (tag `v0.4.10` on `e09f02f1`). `v0.5.0` is held until the v0.4.10–v0.4.13 gates pass.

> **SemVer note on `v0.4.9.2`:** Cargo, `xtask stamp`, and `.github/workflows/release.yml` enforce 3-part SemVer (`X.Y.Z`), and `app/src/product_copy.rs` reserves the 4th segment (`.N`) for git-commit patch counts since the last tag. Do not stamp `0.4.9.2` into `Cargo.toml`; use `v0.4.9-patch.2` (pre-release on the `v0.4.9` line) or promote directly to `v0.4.10`.

## Baseline gate — v0.4.8 & v0.4.9 status

- [x] `docs/releases/v0.4.8.md` is tracked on `origin/main` and GitHub release `v0.4.8` is published (2026-12-27).
- [x] `docs/releases/v0.4.9.md` is tracked on `origin/main` and GitHub release `v0.4.9` is published (2026-12-28).
- [x] Post-`v0.4.9` UX, shapes, tooling, upscaler, Application Bridge MVP, File Info, and movable-dialog wave (PRs `#424`–`#437`) is merged on `origin/main` (`b0474132`) and deployed live to GitHub Pages (`52506735204`).
- [ ] Reconcile remaining open PRs (`#419`, `#422`) and audit branches listed in [BRANCH-AND-WORKTREE-AUDIT-2026-12-29.md](../audits/BRANCH-AND-WORKTREE-AUDIT-2026-12-29.md) before cutting the next desktop/binary release.
- [ ] Record supported-platform truth: Windows x64, Linux x86_64, Web/WASM and explicit macOS deferral. Verify artifact signatures/checksums on the actual published assets.

Source and published release are different states. The tag/source version is not considered released merely because its compilation passed.

---

## v0.4.9 — Extensions & Integrations

**Theme:** Make the opt-in ecosystem useful while consolidating the integration surfaces.

### Scope

**Extension platform**
- Define and enforce lifecycle: disabled by default, enable, disable, settings persistence, restart, cancellation, revocation and uninstall.
- Keep roadmap previews separate from working bundled entries and metadata-only manifests.
- Establish a stable typed host API over the canonical document/session/undo/command registry.
- Design dispatch-time capability checks and a permission model. Do not execute community code until the sandbox/isolation, signing, provenance, compatibility, update and rollback design is accepted.
- Keep the marketplace and public web catalogue in sync.

**First functional creative MVPs**
1. Sprite & Character Sheet Creator: page/state/layer frames, deterministic atlas packing, trim/padding/pivots, preview, PNG and JSON metadata.
2. File Manager & Media Organizer: explicit project root, lazy directory browsing, thumbnails, metadata/tags/search, import/place and recoverable rename/move.

**Additional integrations**
- Storyboard Creator: persistent shot boards, sequence order and PDF/PNG/JSON export foundation.
- Manga & Comic Creator: page/panel model, editable balloons, reading order and print-safe export foundation.
- Godot 4: deterministic one-way export package, manifest and optional EditorPlugin/import helper.
- Intuitive 3D Viewer: renderer/format decision and a bounded read-only GLB/GLTF proof of concept. Promote only when native/WASM feasibility is proven.
- Sculta: native-first, separately installed CLI/MCP bridge, version negotiation and GLB handoff. Keep the process boundary; complete GPL-3.0 distribution review before bundling or shipping binaries.
- Complete/align companion app integrations: img2svg, ClearOCR and Application Bridge. Reconcile the existing Application Bridge branch rather than duplicating its work.

### Explicit non-goals

- Do not promise all seven complete, production-grade extensions in one patch release.
- Do not execute arbitrary community extensions or infer permission from manifest capability names.
- Do not introduce a second document model or independent undo stack.
- Do not merge the old SimpleSculpt3D launcher as a substitute for Sculta.
- Do not add global filesystem indexing or background scanning to the media organizer MVP.

### Exit criteria

- Extension state survives restart/import/export; disabling/revoking reliably removes UI and stops owned tasks.
- Planned entries cannot be enabled or executed, including by settings import.
- At least the first two creative MVPs pass end-to-end acceptance on each claimed target.
- Integrations have compatibility matrices, explicit data flow, error handling and recoverable export.
- Extension catalogue, feature docs, tutorials and screenshots match the actual implementation status.
- No executable third-party code ships before the approved host security gates.

---

## v0.4.10 — Code Quality Refinement & Audit Pass

**Theme:** Consolidate, reduce risk and improve maintainability after the extension/integration expansion.

**Status (2026-12-30):** Released. PR #477 squash-merged (`e09f02f1`) on exact-head green CI; annotated tag `v0.4.10` cut and pushed; release workflow producing desktop + web artifacts. Version stamped to `0.4.10` across 19 manifests, changelog regenerated (145 entries), release notes at `docs/releases/v0.4.10.md`. Stale branches pruned (`work/application-bridge-foundation-2026-12-26`, `work/mobile-experience-2026-12-26`, `work/orbit-context-menu-extension-2026-12-26`, `work/orbit-context-menu-integration-2026-12-29`).

### Scope

- Reconcile parallel work branches and worktrees; record a disposition for each branch.
- Finish two-app-tree architecture convergence and identify the single source of truth for document state, rendering, commands and undo/redo.
- Remove duplicated/obsolete modules only after reference and behavior checks.
- Review module boundaries, ownership, state mutation, error handling, logging and API consistency.
- Review panic/unwrap/expect usage on user-controlled input and failure paths.
- Audit dependencies, licenses, unsafe blocks, supply-chain/provenance and vulnerability advisories.
- Strengthen unit, property, fuzz, integration, regression and end-to-end tests.
- Improve CI determinism, build reproducibility, flaky-test diagnosis and artifact validation.
- Reconcile docs, feature inventories, version claims, examples and release notes against the actual code.
- Audit Diagram Studio persistence and remaining core correctness/interoperability gaps.

### Exit criteria

- Architecture decision records identify the canonical app/document/session boundaries.
- Each active feature branch is merged, retained with an owner, or explicitly closed; no valuable work is silently discarded.
- Critical user-facing flows have regression coverage and reproducible tests.
- No unresolved critical/high security issue without an explicit, reviewed exception and expiry.
- Static checks and CI are green on the exact candidate SHA.
- Technical debt and deferred items are measured and ranked rather than described as a generic cleanup.

---

## v0.4.11 — Windows & Linux Platform Qualification

**Theme:** Prove the desktop products are installable, recognizable, updateable, secure and functionally consistent.

### Windows qualification

- Clean x64 install, upgrade, repair and uninstall.
- MSI/portable ZIP contents, install paths, user data paths and permissions.
- Authenticode signing of executables/installers when release certificate secrets are configured; verify signer, timestamp and signature after packaging.
- Application icon, file association, Start menu shortcut, uninstall metadata, taskbar identity and DPI/window behavior.
- Clipboard, fonts, file dialogs, shortcuts, GPU fallback, printing and external app/browser handoff.
- Non-admin and standard-user behavior; portable mode and upgrade/migration paths.
- Security software false positives and installer trust/publisher metadata where practical.

### Linux qualification

- Explicitly define supported distributions/versions and architecture.
- Validate chosen package set (for example DEB/RPM plus portable archive/AppImage where maintained); do not promise every packaging format by default.
- Install, upgrade, remove and reinstall with user data retained appropriately.
- Desktop entry, icon sizes, MIME/file associations, app ID, theme integration and launch-from-menu behavior.
- Wayland and X11 input, clipboard, file picker, GPU/driver fallback, font discovery, printing and browser handoff.
- Package signatures/checksums and release provenance. A checksum is integrity evidence, not a publisher signature.
- Validate runtime libraries, permissions and clean installs on supported distribution images.

### Shared release engineering

- Produce SBOM, build provenance, checksums and a signed release manifest for every platform artifact.
- Test from a clean VM/snapshot, not only a developer workstation with cached libraries and toolchains.
- Record install/upgrade/uninstall evidence, actual signatures, hashes and OS build details.
- Document feature differences and known limitations; macOS remains explicitly unsupported/deferred until separately qualified.

### Exit criteria

Windows and Linux both pass their declared support matrix on clean test environments. Installers, portable builds, icons, file associations, upgrade/uninstall, signatures/provenance and core workflows are verified. Platform differences are documented and signed artifacts are independently checked.

---

## v0.4.12 — Performance Overhaul & Refinement

**Theme:** Improve responsiveness, throughput and memory without changing correct behavior.

### Phase A — establish baselines

Measure cold/warm startup, document open/save, canvas frame time, zoom/scroll, selection/transform, undo/redo, large SVG/raster import, thumbnail generation and export. Record document size/object count/texture dimensions, hardware, OS, browser and peak memory.

### Phase B — targeted optimization

- **Startup/lazy load:** defer optional extensions, panels, heavy inspectors, format handlers and expensive resources until requested.
- **Caching:** bounded caches for thumbnails, decoded images, textures, fonts, geometry, path tessellation and repeated export intermediates; define keys, invalidation and memory-pressure behavior.
- **Rendering:** reduce unnecessary redraws, avoid redundant conversion/upload, improve batching/dirty regions and large-document traversal.
- **CPU:** profile hot loops; apply SIMD to suitable pixel, path, geometry and image operations; provide runtime/compile-time feature detection and safe scalar fallbacks.
- **Parallelism:** parallelize independent raster/geometry/export work with explicit thread/memory limits and deterministic output.
- **Memory:** reduce cloning/allocations, use compact representations where justified, stream large file operations and release unused GPU/CPU resources.
- **GPU:** optimize texture uploads, resource lifetime and supported render paths; preserve software/fallback behavior.
- **WASM:** reduce bundle/init cost, control browser memory and avoid main-thread stalls with supported worker/offscreen strategies.
- **I/O:** incremental import/export, efficient serialization and bounded thumbnail/cache indexing.

### Exit criteria

- Every optimization is justified by an identified profile/benchmark regression or measurable improvement.
- Before/after data is published for representative small, medium and stress documents.
- No correctness, determinism, file compatibility, memory safety or platform regressions.
- Caches have size limits and tested invalidation; SIMD/parallel code has portable fallback coverage.
- Performance budgets are added to CI for stable measurable hot paths, with noisy benchmarks treated appropriately.
- User-visible startup, interaction, large-document and export improvements are documented with exact measurements.

---

## v0.4.13 — Documentation Audit & Overhaul

**Theme:** Make the product understandable, learnable and accurately documented before inviting a larger user base.

This is the final documentation reconciliation milestone, not the first time docs are improved. Keep documentation current throughout v0.4.9–v0.4.12.

- Inventory every user, developer, reference, API, CLI/MCP, platform, format, extension, wiki and in-app help page.
- Remove stale/duplicate/orphaned material only after unique information and inbound links are preserved.
- Build task-oriented beginner/intermediate/advanced paths with prerequisites, expected results, undo/recovery, limitations and related references.
- Verify all screenshots against the actual release-candidate build; attach scenario, commit SHA, OS/browser, viewport, capture date and alt text.
- Add sample projects and expected outputs for core editing, file formats, animation, CLI/MCP and supported integrations.
- Document actual tool/shortcut/menu/panel behavior, format fidelity, platform matrix, installation, troubleshooting, security and permissions.
- Reconcile README, Wiki, docs portal, landing page, extension catalogue, in-app help, release notes and download links.
- Improve docs search/navigation, mobile reading, keyboard/screen-reader access, contrast and broken-link/image checks.
- Build the static docs site from a clean checkout in CI; validate links, code examples, screenshots and generated references.

**Exit criteria:** no critical contradiction about release/platform/format/feature status; every core user workflow has a reviewed guide or documented limitation; docs site passes clean build/link/accessibility checks; final docs are signed off against the exact v0.5.0 release-candidate SHA.

See [the v0.4.13 Documentation Overhaul Plan](V0.4.13-DOCUMENTATION-OVERHAUL-PLAN-2026-12-27.md).

---

## v0.5.0 — Public Beta Launch

**Theme:** Ship a coherent, supportable public beta and proactively attract testers, users and contributors.

- Close the v0.4.8 publication blocker and use a known-good published baseline.
- Complete or explicitly disposition the exit gates from v0.4.9–v0.4.13.
- Freeze v0.5.0 scope; verify exact-SHA CI, security/dependency checks, format regression, docs, platform installs and release artifacts.
- Publish Windows, Linux and Web assets only for targets that pass qualification; independently verify checksums, SBOM, provenance and signatures.
- Ensure README, release notes, website, docs, in-app About/version and download links agree.
- Prepare a real demo, build-matched screenshots, install guides, known issues and contributor onboarding.
- Publish GitHub Release plus website announcement and coordinated, community-rule-compliant outreach.
- Request targeted testing and actionable feedback; staff issue triage for the first 72 hours and first 30 days.

**Exit criteria:** v0.5.0 is published from a verified immutable tag, artifacts and signatures are checked, docs/site point to live downloads, the announcement reflects only verified behavior, and issue/feedback triage has owners.

See [the v0.5.0 Public Beta Launch Plan](V0.5.0-PUBLIC-BETA-LAUNCH-PLAN-2026-12-27.md) and [announcement draft](V0.5.0-PUBLIC-BETA-ANNOUNCEMENT-DRAFT-2026-12-27.md).

---

## Cross-release discipline

- Use entry, exit and non-goal lists for every milestone; do not let roadmap scope expand silently.
- Maintain a single atomic task ledger and link feature-specific plans.
- Each release candidate gets exact-SHA CI, install/upgrade smoke tests, file-format regression checks, docs build, screenshots and release artifact verification.
- The public catalogue status, in-app marketplace state, documentation and release notes move together.
- Separate release blockers from nice-to-have work; do not publish a new milestone merely because its version number was bumped.
