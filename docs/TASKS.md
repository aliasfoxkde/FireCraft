# Tasks — active work list

Single source of truth for **open** work. Plan and rationale: [PLAN.md](planning/PLAN.md). Measured baseline:
[AUDIT.md](audits/AUDIT-2026-11-25.md). Completed polish pass and its history: [ROADMAP.md](planning/ROADMAP.md).
Dated log of what actually changed: [PROGRESS.md](PROGRESS.md).

Legend: `[ ]` todo · `[~]` blocked (needs a decision or external access) · `[x]` done.
Every task names its proof. A task without proof is not done.

## Definition of done

- `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` pass in `app/`.
- The behavior has a test at its seam, or a documented reason it cannot have one.
- Affected docs updated; no new claim without evidence.
- One commit, conventional message, plus a [PROGRESS.md](PROGRESS.md) line.

## Decisions outstanding

- [x] **D1** MIT, with an Adobe trademark disclaimer (`LICENSE`).
- [x] **D2** `0.3.0`: this pass adds release engineering and evidence, not a small patch.
- [x] **D3** Keep `checks/` as evidence and `investigation.cany/` as the CS6 mechanic record; both are excluded from bundles and the docs gate, and are never shipped. No deletion without owner approval.
- [x] **D4** No Windows desktop available in this environment; GNU binary built and inspected, behaviour recorded as unverified where a real shell is needed.
- [x] **D5** Deferred: Phase 20 features (AVIF/HEIC, PSD/AI, Bridge, animation timeline, video) are out of this milestone; ADRs record the decision.

---



## Phase files

Each active phase lives in its own file under the [tasks folder](tasks/README.md). Index by file:

| Phase | File | Status |
|-------|------|--------|
| Phase 13 | [Truth and hygiene](tasks/phase-13-truth-and-hygiene.md) | done |
| Phase 14 | [Gates and automation](tasks/phase-14-gates-and-automation.md) | done |
| Phase 15 | [Test foundation (logic)](tasks/phase-15-test-foundation-logic.md) | done |
| Phase 16 | [Interaction harness](tasks/phase-16-interaction-harness.md) | done |
| Phase 17 | [Architecture deepening](tasks/phase-17-architecture-deepening.md) | done |
| Phase 18 | [Functional verification and defect burn-down](tasks/phase-18-functional-verification-and-defect-burn-down.md) | done |
| Phase 19 | [Release engineering](tasks/phase-19-release-engineering.md) | done |
| Phase 20 | [Product gaps (needs D5)](tasks/phase-20-product-gaps-needs-d5.md) | done |
| Phase 21 | [UI interaction, iconography, and review build (2026-11-26)](tasks/phase-21-ui-interaction-iconography-and-review-build.md) | 2 open |
| Phase 22 | [Baseline audit and documentation system](tasks/phase-22-baseline-audit-and-documentation-system.md) | 2 open |
| Phase 23 | [Reliability, feedback, and updates](tasks/phase-23-reliability-feedback-and-updates.md) | 6 open |
| Phase 24 | [Help, search, and accessible workflow](tasks/phase-24-help-search-and-accessible-workflow.md) | 6 open |
| Phase 25 | [Extension API and Extension Library](tasks/phase-25-extension-api-and-extension-library.md) | 10 open |
| Phase 26 | [Brushes, touch, and mobile exploration](tasks/phase-26-brushes-touch-and-mobile-exploration.md) | 5 open |
| Phase 27 | [Photo, HDR, animation, video, and CorridorKey](tasks/phase-27-photo-hdr-animation-video-and-corridorkey.md) | 8 open |
| Phase 28 | [Repository, CI, release, and deployment](tasks/phase-28-repository-ci-release-and-deployment.md) | 7 open |
| Phase 29 | [v0.3.0 public multi-platform release](tasks/phase-29-v0-3-0-public-multi-platform-release.md) | 2 open |
| Phase 30 | [Remaining explicitly requested product scope](tasks/phase-30-remaining-explicitly-requested-product-scope.md) | 4 open |
| Phase 31 | [FireCraft extension ecosystem](tasks/phase-31-firecraft-extension-ecosystem.md) | 5 open |
| Phase 32 | [UI fit, dialogs, clipboard, and Web performance follow-up](tasks/phase-32-ui-fit-dialogs-clipboard-and-web-performance-follow-up.md) | 6 open |
| Phase 33 | [Experiment-first repository reset and legacy migration](tasks/phase-33-experiment-first-repository-reset-and-legacy-migration.md) | 9 open |
| Phase 34 | [v0.3.1 cross-platform release](tasks/phase-34-v0-3-1-cross-platform-release.md) | 1 open |
| Phase 35 | [Expanded product scope and architecture decisions](tasks/phase-35-expanded-product-scope-and-architecture-decisions.md) | 10 open |
| Phase 36 | [v0.3.3 clipboard fix and review release](tasks/phase-36-v0-3-3-clipboard-fix-and-review-release.md) | 1 open |
| Phase 37 | [Tool navigation](tasks/phase-37-tool-navigation.md) | 8 open |
| Phase 38 | [Architecture opportunities from the 2026-11-27 review](tasks/phase-38-architecture-opportunities-from-the-2026-11-27-review.md) | 6 open |
| Phase 39 | [v0.3.4 hidden-layer eraser fix and review release](tasks/phase-39-v0-3-4-hidden-layer-eraser-fix-and-review-release.md) | 2 open |
| Phase 40 | [v0.3.5 path-join reliability release](tasks/phase-40-v0-3-5-path-join-reliability-release.md) | 1 open |
| Phase 41 | [post-release correctness and audit closure](tasks/phase-41-post-release-correctness-and-audit-closure.md) | 2 open |
| Phase 42 | [post-v0.3.5 audit and marketing-site publication](tasks/phase-42-post-v0-3-5-audit-and-marketing-site-publication.md) | 3 open |
| Phase 43 | [v0.3.6 raster export reliability release](tasks/phase-43-v0-3-6-raster-export-reliability-release.md) | 1 open |
| Phase 44 | [interaction regressions and collapsed Tools rail](tasks/phase-44-interaction-regressions-and-collapsed-tools-rail.md) | 6 open |
| Phase 45 | [v0.3.7 cross-platform review release](tasks/phase-45-v0-3-7-cross-platform-review-release.md) | 2 open |
| Phase 46 | [documentation map and visual workflow evidence](tasks/phase-46-documentation-map-and-visual-workflow-evidence.md) | 6 open |
| Phase 47 | [pull request and branch cleanup](tasks/phase-47-pull-request-and-branch-cleanup.md) | done |
| Phase 48 | [concave path geometry regression](tasks/phase-48-concave-path-geometry-regression.md) | 2 open |
| Phase 49 | [published documentation site and Wiki navigation](tasks/phase-49-published-documentation-site-and-wiki-navigation.md) | done |
| Phase 50 | [compact Tools rail controls](tasks/phase-50-compact-tools-rail-controls.md) | done |
| Phase 51 | [grouped tool click and flyout hit targets](tasks/phase-51-grouped-tool-click-and-flyout-hit-targets.md) | 1 open |
| Phase 52 | [documentation sanitizer maintenance](tasks/phase-52-documentation-sanitizer-maintenance.md) | 1 open |
| Phase 53 | [unresolved product interaction complaints (2026-11-28)](tasks/phase-53-unresolved-product-interaction-complaints.md) | 6 open |
| Phase 54 | [interaction polish, themes, export & AI intelligence (2026-11-30)](tasks/phase-54-interaction-polish-themes-export-ai-intelligence.md) | blocked |
| Reference | [Carried over from ROADMAP.md (unchecked there, tracked here)](tasks/carried-over-from-roadmap-md-unchecked-there-tracked-here.md) | blocked |
| Reference | [Completed in the 2026-11-25 GUI / architecture pass](tasks/completed-in-the-2026-11-25-gui-architecture-pass.md) | done |
| Reference | [Open GUI defects found by the 2026-11-25 review](tasks/open-gui-defects-found-by-the-2026-11-25-review.md) | done |
