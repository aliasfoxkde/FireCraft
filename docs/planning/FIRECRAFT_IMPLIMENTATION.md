\# Agent 1 — FireCraft Implementation



\*\*Repository:\*\* \[aliasfoxkde/FireCraft-CraftAnything-Experiment](https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment)



\*\*Start from branch:\*\* `docs/quality-and-webos-roadmap-2026-11-27`



\*\*Read these first:\*\*

\- `docs/planning/QUALITY-AND-WEBOS-ROADMAP-2026-11-27.md`

\- `docs/planning/WEBOS-HOST-INTEGRATION.md`

\- `docs/TASKS.md`

\- `docs/planning/PRODUCT_ROADMAP.md`



\## Objective



Bring FireCraft to a stable, polished, production-ready state. Improve the engineering quality, complete missing features, strengthen automated validation, and implement a reliable autonomous bug-fix and staged-release pipeline.



\## Execution steps



1\. \*\*Audit and establish a baseline.\*\* Inspect the current code, open PRs, branches, CI workflows, tests, linting, coverage, security advisories, and release process. Verify the findings in the roadmap against the current repository state.



2\. \*\*Fix quality-gate weaknesses.\*\* Ensure PR, staging, merge-queue, and release validation run against the exact same commit SHA. Make required checks fail closed. Fix misleading local CI scripts, improve coverage reporting, and add missing platform, browser, WASM, and format-validation tests.



3\. \*\*Resolve identified defects.\*\* Investigate and fix the format-handling edge cases, updater responsiveness and safety, credential exposure risks, platform compatibility issues, and other verified findings in the quality roadmap. Add regression tests for every fix.



4\. \*\*Improve test coverage and reliability.\*\* Add property-based and fuzz testing where appropriate, format import/export acceptance tests, browser E2E coverage, platform smoke tests, and performance/memory regression checks. Eliminate flaky tests and unexpected warnings.



5\. \*\*Implement the WebOS integration.\*\* Follow `docs/planning/WEBOS-HOST-INTEGRATION.md`. Build the FireCraft-side Rust/WASM host client and conformance tests. Preserve standalone operation; do not introduce WebOS-only dependencies into the core application.



6\. \*\*Build the autonomous support pipeline.\*\* Implement privacy-conscious bug and feature intake, deterministic triage, reproducible test cases, agent-driven fixes, isolated branches and PRs, and automated validation. Require regression tests before fixes progress.



7\. \*\*Implement staged delivery.\*\* Keep experimental features disabled by default and explicitly opt-in. Support stable/nightly channels, staging deployments, controlled cohorts, health checks, automatic rollback, and release provenance. Avoid routine human approval gates, but never bypass required safety or quality checks.



8\. \*\*Consolidate and document.\*\* Review existing PRs and branches, merge or close completed work, update `docs/TASKS.md`, the roadmap, and release documentation. Keep the default branch buildable throughout.



\## Working rules



\- Work through the roadmap in dependency order; do not attempt a giant rewrite.

\- Create focused implementation branches and PRs.

\- Run relevant tests after each change and full required CI before merging.

\- Fix root causes rather than weakening tests, suppressing warnings, or lowering quality thresholds.

\- Do not claim a feature is complete until it is implemented, tested, and documented.

\- Commit and push working changes regularly. Continue through the plan without pausing for routine approval.

\- Report blockers with evidence and a concrete proposed resolution.



\*\*Definition of done:\*\* FireCraft has reliable quality gates, meaningful regression coverage, safe releases and rollback, a working WebOS host integration, and an operational autonomous support-to-fix pipeline.



\---



\# Agent 2 — ArtCraft WebOS Implementation



\*\*Repository:\*\* \[aliasfoxkde/ArtCraft-WebOS](https://github.com/aliasfoxkde/ArtCraft-WebOS)



\*\*Start from branch:\*\* `docs/firecraft-wasm-package-runtime-roadmap-2026-11-27`



\*\*Read these first:\*\*

\- `docs/planning/FIRECRAFT-WASM-PACKAGE-AND-RUNTIME-HANDOFF-2026-11-27.md`

\- `docs/planning/HANDOFF.md`

\- `docs/planning/PHASES.md`

\- `docs/planning/PROGRESS.md`

\- `docs/planning/QUALITY-PROGRAM.md`

\- `docs/development/quality.md`



\## Objective



Implement a secure, locally installed WASM application runtime in WebOS, with FireCraft as the first fully integrated application. Preserve WebOS as an independent project with its own lifecycle, package management, quality gates, and release process.



\## Execution steps



1\. \*\*Audit and establish a baseline.\*\* Verify the handoff against current source, CI, tests, app registry, packaging, iframe bridge, storage APIs, and release workflows.



2\. \*\*Fix the existing security issue first.\*\* Validate `event.origin` as well as `event.source` and message identity in the FireCraft iframe bridge. Remove wildcard destinations for data-bearing messages. Add hostile-navigation and data-non-disclosure regression tests. Do not proceed with local package execution until this is resolved.



3\. \*\*Fix existing quality defects.\*\* Resolve invalid nested buttons in the Files app, unexpected React/test warnings, and asynchronous test cleanup issues. Ensure external services are mocked where needed.



4\. \*\*Strengthen CI and release validation.\*\* Make PR, merge-queue, and release workflows run the same required quality gates against the exact commit SHA. Include Aegis, ShellCheck, documentation/contrast validation, browser sweeps, CodeQL, and other required checks. Do not treat `npm run ci` as the complete validation suite.



5\. \*\*Implement verified application packages.\*\* Define and validate manifests containing application identity, version, release channel, source commit, artifact hashes, entrypoint, WebOS compatibility, API requirements, document compatibility, and requested capabilities. Reject invalid, untrusted, incompatible, or tampered packages.



6\. \*\*Build the isolated WASM runtime.\*\* Implement the sandboxed runtime, Content Security Policy, MessageChannel handshake, session-bound protocol, and explicit capability broker. Do not expose raw filesystem paths, arbitrary shell access, or unrestricted network access to applications.



7\. \*\*Implement package lifecycle management.\*\* Add installation, verification, content-addressed caching, upgrades, stable/nightly channels, feature flags, offline operation, pinning, and rollback to the previous known-good version.



8\. \*\*Integrate FireCraft.\*\* Use the FireCraft host contract in its separate repository. Download and verify the complete WASM release package, not just the `.wasm` binary. Support document opening, editing, saving, export, and application lifecycle operations through explicit host capabilities.



9\. \*\*Add deterministic integration tests.\*\* Use a local FireCraft package fixture for required CI/E2E tests. A live public FireCraft deployment may be an additional health probe, but must not be required for a deterministic passing test suite.



10\. \*\*Consolidate and document.\*\* Update the task index, phase plan, progress board, quality documentation, app catalog, and release documentation. Keep existing remote applications working.



\## Working rules



\- Work through H8–H12 and P14 in the planning documents, respecting dependencies.

\- Keep WebOS implementation in this repository; do not move WebOS runtime code into FireCraft.

\- Keep existing remote-app behavior compatible while introducing verified local packages.

\- Keep experimental capabilities disabled by default.

\- Add regression tests for security, package validation, permissions, storage isolation, lifecycle, and rollback.

\- Use focused branches and PRs; run required CI before merging.

\- Commit and push working changes regularly. Continue without pausing for routine approval.

\- Never weaken security boundaries or quality checks to make a test pass.



\*\*Definition of done:\*\* WebOS can securely install, run, update, and roll back a verified local FireCraft WASM package, with deterministic integration tests and release-grade validation.



\---



\# Coordination rules — Both agents



1\. \*\*Keep repository ownership separate.\*\* FireCraft owns its application, WASM build, and host client. WebOS owns package distribution, sandboxing, permissions, runtime, and installation.

2\. \*\*Use the shared host contract.\*\* Coordinate protocol and manifest changes through the two planning documents. Do not independently invent incompatible message formats or package metadata.

3\. \*\*Integrate incrementally.\*\* Agree on a minimal working package and handshake first, then expand document, file, export, and lifecycle capabilities.

4\. \*\*Preserve compatibility.\*\* Standalone FireCraft and existing WebOS remote applications must continue working.

5\. \*\*Keep a verifiable trail.\*\* Every implementation PR must include tests, validation results, documentation updates, and linked task IDs.

6\. \*\*Do not stop at documentation.\*\* The goal is completed, tested implementation—not another planning exercise.


---

## Progress log — 2026-11-30 (first systematic pass)

**Agent 1 (FireCraft) — completed and verified locally:**

- Phase 1 (audit/baseline): current repository state inspected against this plan and the DEV planning document; findings recorded in `docs/audits/AUDIT-2026-11-30.md` and `docs/TASKS.md` Phase 54.
- Phase 2 (quality gates): `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test` (258 + 12 + 5 + 10 = 285 pass, 1 ignored), and `cargo check --target wasm32-unknown-unknown` all green on the current tree (working-tree changes, uncommitted).
- Phase 3 (defect fixes, mostly): theme dropdown restored and grouped right of the menu bar; custom-theme editor; export-scale/format-picker/size-estimate; Intelligence strip + AI Chat widget + popup menus; px/mm/in/pt/% canvas-size units with dpi-aware conversion; clipboard-prefilled New Document; widget-drag hide/dim original + cursor reset + select-through fix; broken WASM build repaired (three compile errors); GitHub link in the header; "(+) Add Page…" in the page dropdown; unpin-click cursor fix.
- Not done (honest gaps): browser/WASM runtime verification of Grid toggle, widget drag, AI chat widget, clipboard-fit, and canvas-size dialogs (headless session cannot drive a real browser); CI gates do not run hosted here (no CI access in this session).

**Agent 2 (WebOS, `ArtCraft-WebOs`) — completed and verified locally:**

- Iframe `postMessage` origin pinning: host and app each pin postMessage targets to the known peer origin; unknown origins refuse to send and surface an error; replies are checked against the pinned origin and the expected `source`/`requestId`. New regression `webos/tests/embed-frame-origin-security.test.jsx`; full WebOS test suite and type/lint checks pass.
- Not done: the shared host package/handshake protocol (manifest formats, document/file/export lifecycle, end-to-end FireCraft WASM package install/run) is **not implemented**. WebOS coordination continues on its own branch.

**Shared (Phase 4) — not started:** coordinated protocol/manifest changes, end-to-end package integration, staged release pipeline. Remaining work is tracked in `docs/TASKS.md` Phase 54 (54.11) and the WebOS planning documents.

**Honest bottom line:** the FireCraft working tree is verified green locally but uncommitted; the two agents' branches carry their respective work; the end-to-end package integration and staged release remain open. Nothing in this log claims hosted CI, browser runtime behavior, or a release that has not been produced and checked.

---

## Progress log — 2026-12-03 (second systematic pass)

**Agent 1 (FireCraft) — verified green locally, working tree uncommitted:**

- Phase 1/3 hardening: widget-over-canvas selection guard now also consults state-derived fresh floating rects (`FireCraft::floating_group_rects()`), so a freshly-unpinned floating window blocks canvas gestures in its very first frame, before the Area publishes its rect back to `floating_window_rects`. Regression test `floating_group_rects_reports_unpinned_group_without_published_rects` added (unpinned group is reported, docked groups excluded, rect disappears once re-docked). `canvas.rs` clamps `pending_fit` to the live canvas rect.
- Launch fix: `FireCraft::new` now sets `pending_fit: true` (with the old hardcoded `initial_doc.zoom = 0.50` corrected to a one-frame fallback) so the canvas opens fitted to the window instead of at a fixed zoom.
- Verified (native, `app/` dir): `cargo test` — 280 + 12 + 5 + 10 (1 ignored) green incl. the new regression; `cargo clippy --all-targets -- -D warnings` — exit 0; `cargo check --target wasm32-unknown-unknown` — exit 0. `cargo fmt --check` reports two pre-existing diffs in `layout.rs`/`panels/mod.rs` from the in-flight dialogs refactor (left untouched; not introduced by this pass).

**Agent 2 (WebOS, `ArtCraft-WebOs`) — security fix verified:**

- `webos/src/shell/EmbedFrame.jsx`: type-less correlated replies carrying bytes are now normalized through `appBytePayload()` before any action; invalid/oversized payloads are dropped. `webos/tests/shell-low-branches.test.jsx` gained 3 regression tests; `webos/tests/os-bridge.test.js` gained an assertion. Full WebOS suite green (1496/1496, up from 1493). No commits/pushes in either repo.

**Shared (Phase 4) — protocol coordination verified, package integration not started:**

- The FireCraft ↔ WebOS protocol is consistent on both sides: host→app envelopes carry `source: 'webos-host'` + `requestId` (FireCraft validates marker/type/ids/bytes in `host_client::parse_request`); app→host replies/notifications carry `source: 'firecraft'`, gated host-side by `event.origin === app origin` + `event.source === the exact iframe window` + declared marker; both directions refuse to send when the origin cannot be pinned (never `*`).
- Not done: the end-to-end package integration (manifest formats, end-to-end package build, handshake, browser E2E) remains open, tracked in `docs/TASKS.md` Phase 54 (54.11). Runtime Grid toggle in a browser remains unverified (code paths sound, `cargo check --target wasm32-unknown-unknown` clean; deployed Pages bundle not refreshed from this repo).

---

## Progress log — 2026-12-04 (third systematic pass)


**Agent 1 (FireCraft) — verified green locally, released, handoff written:**

- Phase 2/3 closure: all Phase 54 items 54.1–54.10 are implemented, tested, and natively
  green; the phase is merged to `main` via PR #77 and released as `v0.3.14` (2026-12-04).
- Phase 8 (consolidate & document): PR #83 (docs audit cleanup) merged; branch consolidation
  completed (local main advanced to origin/main; PR #84 closed as redundant — zero delta vs
  main, Phase 54 already in main via #77); stale `release/prepare-v0.3.*` branches left in
  place (tags reference them).
- 54.11 re-check (2026-12-04): the upstream WebOS `host.html` smoke fixture (shipped in the
  v0.2.3 release zip) posts without the `source: 'webos-host'` marker to target origin `*` —
  the app refuses it by design, so the handshake never greens. Working-tree fix applied in the
  (git-ignored) `apps/firecraft/` cache of `ArtCraft-WebOs` (marker + pinned origin +
  origin/source gate on replies + regenerated MANIFEST.sha256). The fixture file is a
  git-ignored cache, so the fix must still be baked into the upstream zip by its release
  pipeline. The `__FIXTURE_B64__` placeholder is unfilled — browser E2E is not verifiable here.
- Verified: fmt/clippy/test (280+12+5+10)/wasm-check green; coverage 71.24% vs 67.61% floor;
  docs gate OK (174 files). `v0.3.14` release workflow green (quality → Linux → macOS →
  WASM → Windows → publish → Pages). Release: https://github.com/aliasfoxkde/FireCraft-CraftAnything-Experiment/releases/tag/v0.3.14

**Agent 2 (WebOS, `ArtCraft-WebOs`) — security fix verified, packages open:**

- Iframe `postMessage` origin/source/marker gating + payload normalization (2026-12-03)
  verified; full suite green (1496/1496). Not re-audited this session: quality defects,
  CI/release validation, package validation, runtime, lifecycle, FireCraft integration.

**Shared (Phase 4) — protocol coordination verified, package integration NOT started:**

- FireCraft ↔ WebOS protocol consistent on both sides (2026-12-03); host client side done
  and tested. Remaining for 54.11: manifest formats, end-to-end package build, handshake
  fixture (valid fixture document), browser E2E, compatibility matrix.
- Not done: autonomous support pipeline (step 6), staged delivery (step 7).

**Honest bottom line:** FireCraft is released and green; the end-to-end FireCraft package
integration into ArtCraft WebOS is open and gated on the upstream fixture fix + E2E. The
handoff document (`docs/history/AGENT-HANDOFF-2026-12-04.md`) records the full state, the
migration path and all honest gaps.
