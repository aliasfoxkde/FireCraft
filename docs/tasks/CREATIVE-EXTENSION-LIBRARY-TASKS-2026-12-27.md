# Creative Extension Library — atomic task ledger

**State:** implementation and local application validation are complete on the isolated branch; PR #474 exact-head Windows and Analyze Rust checks are pending. Third-party executable runtime, signing/sandbox certification, and Sculta integration remain gated.
**Acceptance:** exact commit SHA, tests on each claimed target, documentation and catalogue changed together.

| ID | Priority | Status | Task / acceptance |
|---|---|---|---|
| CEL-00 | P0 | Audit complete | Source-backed repository, branch, extension and documentation audit. |
| CEL-01 | P0 | Implemented on work branch | Seven disabled roadmap entries, Planned filter, no enable/run, no profile activation. |
| CEL-02 | P0 | Implemented on work branch | Web catalogue/status/category filters and MVP links for previews. |
| CEL-03 | P0 | In progress | Seven individual MVP specifications, roadmap plan and agent handoff. |
| CEL-04 | P1 | Open | Run format, clippy, app tests, schema/catalog validation, docs build/link checks and web smoke test; record exact SHA. |
| CEL-05 | P1 | Open | Reconcile active branches by exact commit and changed-file ownership; preserve useful work without wholesale stale merges. |
| CEL-06 | P1 | Open | Complete two-tree convergence and canonical session/command ownership. |
| CEL-07 | P1 | Open | Define host SDK, typed operations, scoped permission grants and dispatch-time checks. |
| CEL-08 | P1 | Open | Persist preferences and test enable/disable/restart/revoke/cancel/uninstall. |
| CEL-09 | P1 | Open | Isolation, package provenance, hashes/signatures, compatibility, update and rollback. No executable third-party code before this gate. |
| CEL-10 | P1 | Open | Sprite atlas MVP and deterministic native/WASM export tests. |
| CEL-11 | P1 | Open | Project-scoped media manager with safe traversal, lazy index, tags and recoverable operations. |
| CEL-12 | P2 | Open | Storyboard data model, editor, ordering, preview and export. |
| CEL-13 | P2 | Open | Comic page/panel/balloon model, reading order and print/export checks. |
| CEL-14 | P2 | Open | Godot 4 one-way export package and clean project integration tests. |
| CEL-15 | P2 | Open | GLB/GLTF viewer, interaction, resource limits and native/WASM smoke tests. |
| CEL-16 | P2 | Open | Sculta process adapter, handshake, scoped paths, cancel/timeout, interchange and license review. |
| DOC-20 | P1 | In progress | Beginner/intermediate/advanced tutorial paths, generated references and docs navigation. |
| DOC-21 | P1 | Open | Sample projects and screenshot manifests from exact builds with scenario/platform/viewport/SHA/alt text. |
| DOC-22 | P2 | Open | Release-aligned usage, formats and API references; remove stale version and metric claims. |
| CEL-17 | P0 | Implemented; local validation passed | Add typed extension maturity/source/compatibility/documentation metadata; mark early bundled versions Experimental and provide dedicated pages for shipped and roadmap extensions without promoting previews. Acceptance: registry, app Marketplace, site catalogue and pages agree on maturity and supported functionality. |
| CEL-18 | P0 | Implemented; local validation passed | Enable img2svg, Intelligence, Debug, Terminal, Diagram Studio, SimpleSculpt3D and Notebook for fresh/default profiles. Acceptance: tests prove requested defaults, saved choices survive reload, and default enablement performs no network/process/code/secret action. |
| CEL-19 | P0 | Implemented; local validation passed | Add Marketplace settings for experimental discovery, third-party metadata, catalog/source filters and import policy. Acceptance: default third-party visibility/import disabled, settings survive restart/export/import, and manifest metadata remains inert. |
| CEL-20 | P1 | Partial: submission workflow documented; validation pending | Add a contributor submission workflow with manifest validation, review, compatibility, license, provenance, capability and rollback requirements. Acceptance: local import and catalog PR submission are distinct, documented actions; no auto-upload or unreviewed code execution exists. |
| CEL-21 | P0 | Partial: panels/history preferences implemented; validation pending | Define and implement typed versioned global preferences for panels/features, startup behavior, performance and history bounds. Acceptance: old FireCraft.config/workspace snapshots migrate, settings remain separate from artwork undo, and native/WASM persistence is tested. |
| CEL-22 | P1 | Partial: entry points/options wired; validation pending | Improve img2svg using the in-tree Rust pipeline with Tools entry, context-aware Properties controls, understandable options/results, and safe export/copy. Acceptance: supported options match the algorithm, mutations use normal undo, and no upstream binary/service is fetched or run. |
| CEL-23 | P1 | CEL-17, CEL-21 | Stabilize ADE/IDE and Hybrid Editor as documented extensions with honest persistence/security/mode status. Acceptance: dedicated pages and settings controls correspond to implemented behavior; no duplicate document/settings owner is introduced. |
| CEL-24 | P2 | Implemented; focused mobile menu test passed | Reorganize Help menu into learning, support/integrations, updates and about sections. Acceptance: every existing command remains reachable, keyboard/menu tests pass, and no dead entry is added. |
| CEL-25 | P1 | Research documented | Curate the named Fireworks references as third-party source entries with original API, maintenance and license state. Acceptance: incompatible historical packages are clearly non-installable; no source/assets are copied; any port is independently scoped. |
| CEL-26 | P0 | CEL-18..25 | Certify extension settings/marketplace lifecycle on native and WASM; document exact-head tests, a11y/perf limits, and all remaining trust/security blockers. Acceptance: strict app CI, docs and marketplace checks pass; no signing/sandbox capability is claimed without evidence. |

## Definition of done

A manifest/card is not an implementation. A written procedure is not proof that a workflow passed. A screenshot is evidence only when it matches the tested build. Document format loss, permissions, external dependencies and unsupported targets. Keep CI receipts with each task.

## 2026-12-30 audit baseline

Scope audit is recorded in [EXTENSION-ECOSYSTEM-SETTINGS-AUDIT-2026-12-30.md](../audits/EXTENSION-ECOSYSTEM-SETTINGS-AUDIT-2026-12-30.md) at baseline `9fcb6c0835d1f498507b855a362ad0a4de6b80ac`. Current source has a metadata-only community manifest path, persisted extension settings in workspace snapshots, general preferences in `FireCraft.config`, a local Rust img2svg tool with a Properties launch path, and a flat Help menu. No test, screenshot, runtime sandbox, third-party compatibility or signing claim is implied by this baseline. CEL-17, CEL-18 and CEL-19 have implementation changes on the isolated branch; CEL-20, CEL-21 and CEL-22 are partial. CEL-24 is implemented and CEL-25 research is documented. Build/test certification and remaining security/runtime gates are open; statuses must not advance until exact-head evidence is recorded.

## 2026-12-30 validation receipt

Code was validated at `78a803e7508530eeb71cbe886408e411def216ac` on branch `work/extensions-marketplace-settings-2026-12-30` in `/nas/Temp/worktrees/firecraft-extension-marketplace-settings-2026-12-30`. `cargo fmt --manifest-path app/Cargo.toml --all -- --check`, `bash scripts/module-size.sh`, `git diff --check`, and `python3 scripts/check_docs.py` passed. App tests passed: 827 library tests (2 ignored), 12 CLI tests, 5 hygiene tests, 10 MCP tests, and doc tests. Targeted checks passed for the exact fresh-profile extension set, opt-in gating, mobile extension manager/Whiteboard menu access, and detached Tools palette sizing. The site catalogue assertion verified 25 unique catalog IDs, exact seven fresh-profile defaults, and existing detail pages for every catalog item. At receipt time PR #474 checks `fmt`, `wasm32`, `Rust coverage`, `Agentic IDE local bundle`, `Validate marketing site`, and `classify-change` passed; Windows, Analyze Rust, and aggregate `gate` were still running. This receipt records validation, not completion of CEL-04/26 or unsupported runtime capabilities; update the pending CI results before merge.
