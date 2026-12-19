# Repository State, Release and Execution Audit — 2026-12-18

## Scope and baseline

Reviewed the FireCraft checkout at `64f3c8f35da494ea59226afd78710aa071411659` on `fix/panel-ux-improvements`, GitHub releases and pull requests, local and remote refs, worktrees, release workflows, the active task ledger, the design refactor plan, the v1 quality program, and the product roadmap. The checkout was clean before this audit's documentation edits. No application tests were run for this documentation and repository-state audit.

The published release is v0.4.5. Source manifests and `docs/CHANGELOG.md` are at v0.4.5. Three open pull requests (#279, #280, #281) still need check triage. Four worktrees exist: the root checkout is PR #280's head; two correspond to #281 and `work/ui-craft-consistency`; the marketing refresh now has a named local branch and contains its preserved site work plus accessibility and release-copy fixes.

## Follow-up execution update — 2026-12-18

The initial audit has now driven implementation work on `fix/panel-ux-improvements`; the ledger above remains the source of outstanding work. This section records only verified results from this follow-up, not completion of the larger quality program.

- Corrected both container build contexts to include the repository icon assets; the desktop context also includes `web/`, which the image build requires. Applied Rust formatting to the panel change and the Aegis gate fix.
- Fixed the marketing and documentation links to point at the deployed web app, corrected stale roadmap links and release availability copy, and added regression coverage for the current site URLs. `node --test tests/site-release-loader.test.mjs` passes (6/6); `python3 scripts/check_docs.py` passes (414 files); `actionlint` and `scripts/validate_workflow_pins.py` pass (68 action references); the Impeccable scan reports zero findings after two evidence-backed, file-scoped false-positive suppressions. Desktop and mobile browser checks completed without console errors.
- Updated the Aegis gate to filter Git-ignored scratch paths and the self-referential baseline, imported from the open nightly PR. The exact local command `cargo run --locked --package xtask -- aegis` passes under `host-build-lease`; the baseline dropped the obsolete keys and no new false-positive entry remains.
- `gitforge` is not authenticated in this environment (`pipeline --list` returns 401 and `auth --status` reports no token). Pushes to its Git remote succeed, but pipeline receipts cannot yet be queried. GitHub Actions for the latest branch head are still the authoritative pending checks.
- PRs #279, #280 and #281 remain open, and PR #282 overlaps site work. No PR has been merged or closed in this follow-up. The broad application audit remains incomplete: AT-10 screenshot receipts, editor selection/transform defects, interoperability behavior, extension architecture, recovered swap review, coverage ratchets, and 99-feature evidence are still open.

## Findings

### RLS-01 — v0.4.5 release published and verified

- **Severity/confidence:** resolved; verified.
- **Evidence:** the original workflow run [49775276509](https://github.com/aliasfoxkde/FireCraft/actions/runs/49775276509) built Linux, Windows, macOS and Web artifacts; its 11-file manifest aggregate passed before draft creation failed on the missing in-tag release note. The exact 11-file manifest set was downloaded and validated locally, attached to the existing v0.4.5 tag without moving the tag, downloaded again from the draft and revalidated, then published. The release is [v0.4.5](https://github.com/aliasfoxkde/FireCraft/releases/tag/v0.4.5) and is marked Latest. Windows/macOS outputs were excluded because they are not in the checksum manifest. The exact Web artifact was deployed to Cloudflare review and production; both served `FireCraft 0.4.5` with source SHA `0273c2c2a604bfdf0695eba625c2b52d4d159560`.
- **Resolved:** tracked release notes are in [`docs/releases/v0.4.5.md`](../releases/v0.4.5.md); the immutable tag was neither moved nor reused.

### RLS-02 — v0.4.4 release page is now internally consistent

- **Severity/confidence:** resolved; verified.
- **Evidence:** v0.4.4 remains published with 11 assets that pass `scripts/validate_release_aggregate.sh` and the attached checksums; v0.4.5 now supersedes it as Latest. Three extras absent from the v0.4.4 manifest/checksum set (macOS archive, Windows ZIP, MSI) were removed. The GitHub body no longer repeats the version/date heading.
- **Resolved in this audit:** the tracked [`docs/releases/v0.4.4.md`](../releases/v0.4.4.md) now matches the published body and does not repeat the version/date heading or claim unverified Windows/macOS assets.

### PR-01 — Three open PRs need check triage before merge or closure

- **Severity/confidence:** P1; high.
- **Evidence:** #279 has 3 failures and 1 cancelled check; #280 has 2 failures; #281 has 3 failures. All are reported `UNSTABLE`. Their branches are active; #280 is this checkout, and #281 has a worktree.
- **Acceptance:** for each PR, classify every failed check as a product defect, flaky/infrastructure failure, or obsolete workflow; fix or rerun only with evidence; review the exact diff; merge only when the repository's required checks pass. Close a PR only after its unique work is merged elsewhere or explicitly superseded.

### BR-01 — Release branch refs are protected; useful recovery refs remain

- **Severity/confidence:** P2; high.
- **Evidence:** deletion of five old GitHub `release/*` refs was rejected by the repository ruleset (GH013). Four correspond to merged PRs #193, #207, #235 and #241; `release/v0.2.5` has the same tree as tag `v0.2.5`. The merged PR heads remain fetchable at `refs/pull/{193,207,235,241}/head`; tag v0.2.5 remains fetchable. No GitHub branch was deleted. The GitForge-only `feat/experiment-merge` ref was safely deleted after confirming its tip was already reachable from `gitforge/main` and no local worktree used it. The local `main` pointer was aligned to `origin/main`; its former tip remains on the PR #280 branch.
- **Acceptance:** retain branch protection; classify refs by PR state, reachability, worktree use, tags, deployment use and unique commits. Delete only when allowed by the ruleset and every needed commit has another durable ref. Review the 118 remaining GitForge remote refs with a machine-generated inventory before proposing more deletion.

### DOC-01 — Planning and status sources disagree or are stale

- **Severity/confidence:** P1; high.
- **Evidence:** initially, `docs/TASKS.md` described AT-01..AT-09 as complete and AT-10 as the only active wave, omitting release, PR, design-system, transformation, extension and automation work. The detailed atomic catalog does not record those statuses. `docs/ROADMAP.md` called v0.4.5 the latest release and claimed broad parity/platform support not established by the release matrix. The v1 quality plan still gives a historical Phase-0 handoff as its first instruction. `docs/planning/` contains overlapping roadmaps and audits with different baseline dates. `DESIGN_REFACTOR_PLAN.md` had escaped Markdown.
- **Resolved in this audit:** the live ledger now has a current execution queue, the roadmap distinguishes source version from latest publication, the documentation map links the active audit/design plan, and the design plan renders as Markdown with current status. Historical plan consolidation remains open.
- **Acceptance:** dated audits remain immutable evidence; superseded plans are labeled or archived only after their unique content is mapped. No stale status is copied forward as a completion claim.

### DOC-02 — A stale Vim swap file may contain newer unsaved planning work

- **Severity/confidence:** P2; high.
- **Evidence:** ignored file `docs/planning/.PRODUCTION_READINESS_FIT_AND_FINISH.md.swp` is dated 2026-12-17, identifies a modified buffer and a dead PID, while its target document is dated earlier. No Vim/Neovim executable or matching editor process was found. The swap was preserved because it may contain unsaved work.
- **Acceptance:** recover to a separate file using a compatible Vim swap reader, compare against the tracked target, merge useful content, then remove the swap. Do not discard it before recovery review.
- **Resolved 2026-12-19:** Recovered with Vim 9.1 `vim.tiny` to `/tmp/PRODUCTION_READINESS_FIT_AND_FINISH.recovered.md`; the tracked target was not written. The recovered 150-line buffer contains no unique planning content: it stops at the FC-012 heading and ends with literal `:q!`/`:Q!` lines, while the tracked 172-line target contains the complete FC-012 section and Phase 3 checklist. The swap records PID 3210; that PID has exited and `fuser` reported no holder. After reviewing the diff, removed the stale swap and temporary recovered copy.

### VIS-01 — The visual design system has not been established from current-build evidence

- **Severity/confidence:** P1; high.
- **Evidence:** no root `DESIGN.md` or `taste/firecraft-current/` exists. Eleven `docs/media/screenshots/` images and two AT-10 contact sheets exist, but the contact sheets identify older build SHAs. The design plan now records this as incomplete. Project skills currently cover architecture and review, not taste extraction or component-catalog generation.
- **Acceptance:** capture representative native and WASM states from one recorded build SHA; extract measured tokens and interaction states; reconcile brand/runtime colors; create the reference canvas and `DESIGN.md`; review the first shared-component batch with before/after screenshots.

### VIS-02 — The feature evidence program is not a pass ledger yet

- **Severity/confidence:** P1; high.
- **Evidence:** 99 feature receipt files all report `UNVERIFIED_NEEDS_AUDIT`. The historical AT-10 note reports functional harness coverage for 93/99 IDs, but its screenshot sheets are not matched to this checkout. It also records untested interactions such as mobile-width WASM, drawing/dragging and some dock panels. No deterministic script that enforces receipt completeness, evidence SHA matching and score floors was found in the documented scripts.
- **Acceptance:** implement a deterministic audit command that fails on missing/invalid receipts, stale build hashes, missing functional or visual evidence, sub-threshold dimensions and open P0/P1 issues. Do not grant PASS until the feature's acceptance path and same-build screenshots are reviewed.

### EDIT-01 — Reported selection and transform defects need a single reproducible acceptance suite

- **Severity/confidence:** P1; user-reported, not yet revalidated in this audit.
- **Evidence:** the requested behaviors cover multi-object resize, group scale preserving relative positions, true object bounds, corner rotate/scale handles and cursors, pointer/subselect/node selection colors, visible layer selection, and toolbar pop-out/reset. Existing parity and tool plans cover parts of this, but there is no one current issue list with reproduction steps and evidence links.
- **Acceptance:** reproduce each report on the current native and WASM build; add focused harness tests for geometry/commands and interaction tests for cursor/selection; verify mixed shapes, bitmap alpha bounds, nested groups, aspect lock, undo/redo and save/reopen; record screenshots and close each symptom only when all relevant cases pass.

### INT-01 — Fireworks document and clipboard interoperability remains a research/format boundary

- **Severity/confidence:** P1; high.
- **Evidence:** `app/src/app/edit.rs` keeps selected objects in an internal clipboard but publishes rasterized pixels through `arboard`; paste also accepts SVG text, raster images, text, and file paths. `.fw.png` file output carries a FireCraft JSON payload plus native Fireworks `mkTS`/`mkBT` chunks, with structural tests for layers/text. Adobe's CS6 guide lists PNG, Illustrator, DIB/BMP, EPS, text and RTF Clipboard inputs but does not specify a private editable-object Clipboard contract. The local reference executable stopped with Adobe configuration error 1 under Wine, before any copy/paste behavior could be tested. Detailed evidence and limits are in [Fireworks.md](../research/Fireworks.md).
- **Acceptance:** inventory system clipboard MIME/registered formats on supported OSes; inspect clean-room fixtures and documented behavior; specify a versioned FireCraft internal representation plus SVG/PNG fallback; prove vector/text/group/effect roundtrips and explicitly report unsupported or flattened features. Never claim editable Fireworks roundtrip without cross-application evidence.

### EXT-01 — Extension requests lack a shared lifecycle and trust model

- **Severity/confidence:** P1 architecture decision; high.
- **Evidence:** the requested Intelligence, Terminal, Debugging, Notebook, Rich Text/Document Editor, Sculta and Blender integrations span UI, native code, WASM, CLI/MCP and external processes. The current integration contract covers app APIs, but there is no extension manifest, permission model, lifecycle, update source, compatibility policy or Marketplace record contract.
- **Acceptance:** research Fireworks extension ecosystems and current open-source editor references; decide whether extensions are bundled feature modules or third-party code (the first requested cohort is bundled and disabled by default); define activation, permissions, version compatibility, capability grants, failure isolation, settings migration, accessibility, offline behavior and screenshot/description metadata before implementing extensions. Include a checked-in `extensions/template/` package with agent instructions, validation, and a minimal first-party example against the stable extension SDK; maintain the template as the SDK evolves. The core editing workflow remains complete and uncluttered when optional extensions are absent or disabled.

### INF-01 — Browser and local CI tools exist, but are not yet a maintained project contract

- **Severity/confidence:** P2; medium-high.
- **Evidence:** a lightweight `firecraft-browser` wrapper was committed and pushed in the UI work branch for screenshot automation. Lightpanda and `agent-browser` were evaluated in the prior tooling work, but this audit did not verify cross-platform behavior, browser-version pinning, rendered-pixel fidelity, WebGL support, Aegis integration or CI fallback policy. GitForge remote push works; the user-wide tool layer and this repo's checked-in workflow still have distinct lifecycles.
- **Acceptance:** document a capability matrix and deterministic command interface; keep Chromium/WebDriver fallback for visual fidelity and WebGL; measure memory/time on target hardware; make Aegis consume stable output contracts; exercise the GitForge pipeline locally with an exact SHA and preserve run receipts.

### MKT-01 — The in-progress marketing site has stale release copy and visual accessibility defects

- **Severity/confidence:** resolved locally; preview review pending integration.
- **Evidence:** the preserved marketing changes were attached to `fix/marketing-refresh-a11y-copy`. The release feed now uses the official FireCraft repository and v0.4.5, and all 19 initial Impeccable findings were addressed: orange CTA text now uses a high-contrast dark foreground; functional labels are at least 11px; section/footer contents have explicit insets; kickers were removed; and display typography uses the existing DM Sans family. Impeccable detector now reports zero findings across `site/index.html`, `site/extensions.html` and `site/styles.css`. Desktop and 390px full-page browser captures show the published v0.4.5 release card and working links. No findings were suppressed.
- **Acceptance:** run the site's CI validation, push the named branch, deploy its Cloudflare preview if checks pass, inspect that preview, then integrate the marketing work only through its reviewed PR.

### QUAL-01 — “99% coverage” is not currently a measured or staged quality target

- **Severity/confidence:** P1; high.
- **Evidence:** current receipts are unverified, required PR checks are unstable, and no current-SHA line/function/doc coverage report was found in this checkout. The historical quality plan itself says coverage should rise by measured ratchets and warns against vanity coverage. Repository rules require native/WASM compatibility and clean-room behavior.
- **Acceptance:** record line, function and branch coverage by package and critical subsystem at a pinned SHA; add behavior-oriented tests for persistence, geometry, file roundtrips, commands, clipboard and extension permissions; ratchet thresholds per stable package; measure documentation claims/link/reference coverage separately. Treat 99% as a destination requiring a feasibility and exclusion policy, not as a reported current fact.

## Dependency-ordered execution plan

Each task should be a small PR or a bounded group of closely related commits. Keep receipts tied to source SHAs. The task IDs below are copied into the live ledger; this document carries the detailed acceptance conditions.

The documentation link check passed after these edits: `python3 scripts/check_docs.py` reported 412 files. Application tests were not run because this audit made documentation and repository-state changes only.

### Phase 0 — Stabilize release and repository state

1. **RLS-01:** complete. Published the existing v0.4.5 tag with tracked notes and 11 validated assets; deployed the exact WASM artifact to review and production.
4. **PR-01a:** triage and repair checks on #280 first because it contains the active canvas/panel work; then #281 and #279. Record blocker, owner and next action per failing check.
5. **BR-01a:** generate a GitHub/GitForge/worktree/PR/tag/release ref inventory. Keep protected refs and unmerged work. Request a ruleset change only as a separately reviewed repository-policy task.
6. **DOC-02a:** recover the ignored swap to a separate file and reconcile it with its target before deletion.

**Exit:** release state is unambiguous and published bytes match the tag manifest. PR disposition and protected-ref inventory remain open; no potentially useful local work was discarded.

### Phase 1 — Restore a single, truthful project record

1. Completed: updated v0.4.4 release notes and added verified v0.4.5 notes.
2. Completed: separated source version from latest published release and removed unsupported parity/platform claims.
3. Completed: added the live queue and linked this audit; AT-01..AT-10 history remains distinct from feature verification.
4. In progress: map overlapping historical plans before marking or moving archive content.
5. Completed: `python scripts/check_docs.py` passed after documentation edits; preserve unrelated archive content.

**Exit:** a contributor can locate one live task ledger, one product roadmap, one release authority and one evidence authority without reconciling contradictory dates/statuses.

### Phase 2 — Design language and shared component quality

1. **VIS-01a:** capture a current-SHA baseline across menus, toolbars, docks, inspectors, dialogs, themes and WASM widths; include platform, viewport, scale and capture tool.
2. **VIS-01b:** measure palette, type, density, spacing, border, focus, selected, disabled and error treatments; build `taste/firecraft-current/` from these captures.
3. **VIS-01c:** write `DESIGN.md` and tokens from actual Rust/egui usage; resolve semantic brand/selection color and radius discrepancies rather than flattening them.
4. **VIS-01d:** build `component-canvas` for shared component variants; fix shared menus, panels, controls, popovers and dialogs in high-reach batches.
5. **VIS-02a:** build fail-closed receipt/evidence validation; perform human visual review after automated functional coverage.
6. **A11Y-01:** assess WCAG 2.1 AAA criterion by criterion for web/front-end surfaces; record exceptions and required platform-specific behavior. Do not declare whole-app AAA conformance without evidence.

**Exit:** shared treatments follow a documented design system, screenshots match the reviewed build, and all claims have a traceable criterion and evidence link.

### Phase 3 — Selection geometry and editing correctness

1. **EDIT-01a:** create minimal fixtures for rectangle, ellipse, rotated bitmap with transparency, line, text, path, nested group and mixed selections.
2. **EDIT-01b:** define bounds semantics per object (geometric, visible alpha, stroke/effect-expanded) and make hit-test, handles, inspector and transforms use the same authority.
3. **EDIT-01c:** implement group/multi-selection resize as one affine transform around a defined anchor; test non-overlap/relative spacing, aspect lock, negative coordinates, undo/redo and persistence.
4. **EDIT-01d:** add corner rotate/scale affordances with cursor feedback; distinguish Pointer, Subselect and node-selection states in color, cursor and accessibility name.
5. **EDIT-01e:** highlight the selected layer and its selected child consistently, including multi-selection and hidden/locked cases.
6. **EDIT-01f:** verify detached toolbar movement and Reset Workspace against the same layout-state authority; test popup close/reopen and restart persistence.

**Exit:** all user-reported symptoms have a reproducible test, no geometry drift or overlap, and current-build screenshots cover each interaction state.

### Phase 4 — Interchange and document safety

1. **INT-01a:** document native Fireworks PNG metadata and clipboard behavior from permitted fixtures/references; establish a clean-room compatibility matrix.
2. **INT-01b:** implement clipboard formats by capability (native structured object, SVG, text, raster fallback), preserving editability when possible and signaling flattening/loss.
3. **INT-01c:** test both FireCraft-to-Fireworks and Fireworks-to-FireCraft with real app versions, representative objects, effects and roundtrip screenshots.
4. **INT-02:** cover autosave, discard/quit, crash recovery, file write failure, backups and project reopen with persistence tests.

**Exit:** no silent data loss; unsupported object features are explicit; save/reopen and clipboard behavior are evidenced per platform.

### Phase 5 — Optional extension platform and research

1. **EXT-01a:** inventory Fireworks extensions and user requests from primary community sources; add citations, license/maintenance notes and demand signals.
2. **EXT-01b:** specify bundled-but-disabled modules, marketplace metadata, version/capability compatibility, settings and enable/disable lifecycle.
3. **EXT-01c:** threat-model code execution, network, filesystem, clipboard and document access; separate trusted built-ins from third-party extensions; make permissions visible and revocable.
4. **EXT-01d:** create `extensions/template/` with agent-facing instructions, a minimal example, manifest/capability declarations and reproducible local verification; start only after the public operation/SDK contract is stable.
5. Implement one narrow first-party optional pilot from the template (Debugging or Intelligence BYOK) only after the contract is tested in native and WASM; feed improvements back into the template.
6. Split Terminal, Notebook, Rich Text/Document Editor, Sculta and Blender integration into independent acceptance plans with screenshots and failure/permission behavior.

**Exit:** the extension manager can describe, preview, enable, disable, update and diagnose a bundled extension without loading any optional surface by default.

### Phase 6 — Browser, Aegis, GitForge and CI/CD reliability

1. **INF-01a:** pin browser capability requirements and versions; compare Lightpanda, `agent-browser` and Chromium for startup, memory, DOM automation, WebAssembly, canvas/WebGL and screenshot fidelity.
2. **INF-01b:** keep one stable browser wrapper contract and capability-based fallback; verify deterministic screenshot dimensions, cursor/state setup and artifact metadata.
3. **INF-01c:** integrate the scanner/browser result schema with Aegis and GitForge jobs; run the local pipeline against a pinned commit and record each job result.
4. **CI-01:** review workflows for permissions, action pinning, concurrency, artifact retention, cancellation, required status checks, release/tag permissions, secrets exposure and supply-chain attestations.
5. **MKT-01:** local fixes and screenshot review are complete; push the named branch, pass CI, and verify its preview before integration.

**Exit:** the same command contracts work on the MiniPC/server and CI; failures point to a specific job and artifact; visual smoke uses a browser capable of the target rendering path.

### Phase 7 — Quality gates, architecture and release maturity

1. **QUAL-01a:** capture fresh coverage and lint baselines by package, using isolated target/profile directories and exact toolchain versions.
2. **QUAL-01b:** add tests at the authoritative command/document/codec boundary; avoid duplicate UI-only logic and tests that only assert labels.
3. **QUAL-01c:** ratchet coverage, clippy tiers, documentation links/claims and accessibility checks after each package meets its exit bar.
4. Continue the two-tree consolidation only through the existing audit, owner decision and migration gates; preserve both trees until gates pass.
5. Audit module size and dependency direction against the source modularization plan; refactor by cohesive responsibility with compatibility tests.

**Exit:** CI, GitForge and local gates agree on a pinned SHA; all deferred platforms are labeled honestly; release assets are built, tested and independently verified before publication.

