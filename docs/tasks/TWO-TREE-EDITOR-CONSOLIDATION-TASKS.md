# Two-tree FireCraft editor consolidation — atomic task ledger

- **Target:** aliasfoxkde/FireCraft
- **Baseline:** 8ea41ee651f0d778a087dff47e8ecf89e84ee10f
- **Parent plan:** [TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md](../planning/TWO-TREE-EDITOR-CONSOLIDATION-PLAN-2026-12.md)
- **Repository audit:** [TWO-TREE-EDITOR-AUDIT-2026-12-07.md](../audits/TWO-TREE-EDITOR-AUDIT-2026-12-07.md)
- **Reference audit:** [two-tree-reference-project-audit-2026-12-07.md](../research/two-tree-reference-project-audit-2026-12-07.md)
- **Agent contract:** [TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md](../history/TWO-TREE-EDITOR-AGENT-HANDOFF-2026-12-07.md)
- **Status:** Proposed. No implementation task is approved until the owner accepts the architecture and data/license gates.

## Execution contract

- Execute tasks in order and one task per focused commit/PR update. Each task must include proof.
- No app code refactoring before CT-01 through CT-15, the integration design tasks INT-01 through INT-10, and required owner decisions pass.
- Never delete a release source, format reader/writer, UI shell or lockfile during baseline/decision phases.
- Never replace a native Fireworks or standalone FireCraft format with the other format without explicit versioned migration and external fixtures.
- Stop on any unapproved data loss, license/provenance uncertainty or cross-repository authority change.
- Keep all current release tags/assets unchanged. No production release is part of this task plan.
- Record exact SHA, commands, test outcomes, changed paths, evidence artifacts, known gaps and the next task for every closeout.

## Gate 0 — baseline and source ownership

- [x] **CT-01 — Freeze source and worktree.** Record repository, base/head SHA, branches, worktrees, dirty files, open PRs/issues, agent ownership and release tags. Confirm this task runs in aliasfoxkde/FireCraft. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-01--freeze-source--worktree).
- [x] **CT-02 — Inventory Cargo graphs.** Capture metadata and feature trees for root native, root WASM, standalone native and standalone WASM. Record package names, lockfiles, toolchains, MSRV, duplicate crate versions and native-only dependencies. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-02--cargo-graph-inventory).
- [x] **CT-03 — Map source ownership.** Identify the authoritative type/files/tests for document, geometry, raster, vector, text, rendering, commands, session/history, file formats, persistence, shell, CLI/MCP and host automation in each tree. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-03--source-ownership-matrix).
- [x] **CT-04 — Build cross-tree feature matrix.** Compare tools, gestures, selection, menus, shortcuts, panels, dialogs, multi-tab, formats, import/export, clipboard, drag/drop, scripting, MCP, WebOS and accessibility. Count working workflows, not UI labels. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-04--cross-tree-feature-matrix-verified-workflows).
- [x] **CT-05 — Trace every build/release path.** Follow CI, Pages, Cloudflare, Release, xtask dist and all package helpers to their actual manifests/binaries. Record which source tree produces each artifact and which checks cover it. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-05--build--release-path-trace).
- [x] **CT-06 — Baseline tests and quality separately.** Run root workspace and standalone app tests, strict Clippy, format, coverage, dependency/license/security gates and WASM checks independently. Do not assume root CI covers app/. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-06--baseline-tests--quality-run-independently-on-a0ccb65) (`app/` 327 passed / 1 ignored; `--workspace` 1,841 passed / 1 failed on Windows `/var/tmp` in `app-cli::batch` / 1 ignored; local `wasm32` unavailable).
- [x] **CT-07 — Reconcile existing FireCraft audit documents.** Revisit the 2026-11-30 PhotoCraft/VectorCraft audit, 2026-12-07 architecture report, maintainability report and November 26 cross-repository reset plan. Mark findings current, stale, superseded or unresolved. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-07--audit--planning-document-reconciliation).
- [x] **CT-08 — Investigate the current Release failure.** Retrieve full logs for run 47960740801 and isolate why Generate provenance statement failed. Check whether failure is reproducible and whether source or workflow changes are required. **Proof:** [Gate 0 baseline receipt](../audits/GATE-0-BASELINE-RECEIPT-2026-12-07.md#ct-08--release-47960740801-investigation--resolution) (resolved in `main` `045fcc8`, verified green in `47971997693`).

## Gate 1 — architecture, data and governance decisions

- [x] **CT-09 — Compare candidate shells.** Capture native/browser interaction states, feature coverage, keyboard/pointer workflows, accessibility tree, start/render/open/save performance and build complexity for root and standalone shells. **Proof:** [CT-09 Candidate Shell Comparison](../audits/CT-09-CANDIDATE-SHELL-COMPARISON-2026-12-07.md).
- [x] **CT-10 — Record the shell ADR.** Select the single product shell and list the retained features/behavior from the other shell. Include rejected option, migration sequence, retirement test and rollback. **Owner approval required.** **Proof:** [ADR 0133](../decisions/0133-single-product-shell-and-convergence-target.md) (Option A approved 2026-12-07).
- [x] **CT-11 — Record document-model ADR.** Field-map both document types and define stable IDs, canonical data types, unknown-field preservation and schema versioning. **Proof:** [ADR 0134](../decisions/0134-canonical-document-model-and-format-convergence.md).
- [x] **CT-12 — Record command/session/gesture ADR.** Define the Session authority, command registry, transaction lifecycle, per-document history, preview/cancel behavior, dirty state and automation entry points. **Proof:** [ADR 0135](../decisions/0135-canonical-session-command-registry-and-gesture-lifecycle.md).
- [x] **CT-13 — Record format/persistence ADR.** Define native Fireworks PNG and standalone FireCraft iTXt migration, capability labels, atomic writes, browser quota/recovery and rollback. **Proof:** [ADR 0134](../decisions/0134-canonical-document-model-and-format-convergence.md).
- [x] **CT-14 — Resolve license and clean-room provenance.** Review Apache-2.0 root vs MIT standalone metadata, source/asset provenance and app/MECHANICS.md vs AGENTS.md decompiler statements. Do not change licensing or source history without owner/legal input. **Proof:** [ADR 0136](../decisions/0136-license-unification-clean-room-and-canonical-repo.md) (Owner-approved 2026-12-07).
- [x] **CT-15 — Reconfirm cross-repository scope.** Read the November 26 primary-repo plan and record whether this is an internal consolidation only or an approved change to product canonicality. No cross-repo migration without an explicit owner decision. **Proof:** [ADR 0136](../decisions/0136-license-unification-clean-room-and-canonical-repo.md) (Owner-confirmed 2026-12-07).

## Integration contract track — execute after CT-15 and before CT-16

These tasks establish FireCraft's official integration architecture. They are cross-cutting requirements, not an optional stretch goal. The API listener/backend deployment remains opt-in; the typed operation contract and adapter parity are mandatory.

- [x] **INT-01 — Inventory current integration surfaces.** Trace root CLI/MCP, standalone CLI/MCP, WebOS postMessage bridge, control/JSON paths and any HTTP API behavior. Identify duplicated logic, auth gaps, protocol compatibility and product documentation. **Proof:** [INT-01..INT-10 Integration Spec](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-01--current-integration-surface-inventory).
- [x] **INT-02 — Define canonical application operations.** Map supported queries, mutations, jobs and events onto the canonical document Session/engine; assign stable operation IDs, schemas, typed results/errors, read/write semantics and idempotency. **Proof:** [INT-02 Operation Catalog](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-02--canonical-application-operations).
- [x] **INT-03 — Specify versioned HTTP API.** Choose REST resource/query/command shapes, versioning, OpenAPI contract, pagination, typed errors, idempotency, job endpoints and compatibility/deprecation rules. **Proof:** [firecraft-openapi-v1.yaml](../standards/firecraft-openapi-v1.yaml).
- [x] **INT-04 — Define local opt-in backend mode.** Specify explicit enable/disable, disabled-by-default listener, loopback binding, high-entropy revocable credentials, Origin/Host validation, DNS-rebinding defense, CORS allowlist and status UI. **Proof:** [INT-04 Local Opt-In Threat Model](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-04--local-opt-in-backend-mode--threat-model).
- [x] **INT-05 — Define remote authorization model.** Specify TLS, external OAuth/OIDC authorization server, resource-server token validation, audience/scopes, per-object authorization, token revocation, refresh rotation/sender constraint, Protected Resource Metadata and tenant isolation. **Proof:** [INT-05 Remote AuthZ Model](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-05--remote-authorization-model-security-adr).
- [x] **INT-06 — Define official SDK support.** Choose first-party language(s) based on real app consumers, generated low-level clients where appropriate, typed ergonomic wrappers, auth/errors/retries, version policy and contract tests. **Proof:** [INT-06 SDK Support Policy](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-06--official-sdk-support-policy).
- [x] **INT-07 — Define CLI parity.** Ensure all useful application operations have stable CLI commands, JSON mode, exit codes, typed errors, explicit local/remote selection, secure credentials and dry-run/progress semantics. **Proof:** [INT-07 CLI Parity](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-07--cli-parity-firecraft-cli--unified-cli).
- [x] **INT-08 — Define MCP parity and transport policy.** Map operations to tools/resources/prompts, scopes, read-only/destructive metadata and output schemas. Prefer stdio locally and Streamable HTTP remotely; target current supported spec with an explicit backward-compatibility policy. **Proof:** [INT-08 MCP Parity](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-08--mcp-parity--transport-policy).
- [x] **INT-09 — Define jobs, events and confirmation policy.** Specify progress, cancellation/commit states, request IDs, idempotency, retries, audit events, signed webhooks/event subscriptions and user approval for destructive operations. **Proof:** [INT-09 Jobs, Events & Confirmation](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-09--jobs-events--confirmation-policy).
- [x] **INT-10 — Add cross-transport acceptance.** Prove representative operations yield the same result and authorization outcome through UI, API, SDK, CLI and MCP; verify local integrations remain off until enabled and grants can be revoked. **Proof:** [INT-10 Acceptance Matrix](../standards/APP-INTEGRATION-SPEC-2026-12.md#int-10--cross-transport-acceptance-matrix) (CLI/MCP baseline verified; runtime HTTP acceptance executes at Gate 4 `CT-35`).

## Gate 2 — reference architecture and skill workflow

- [x] **CT-16 — Translate reference patterns into FireCraft requirements.** Use VectorCraft's tool action lifecycle and shared commands, PhotoCraft's headless/session/save model and OxyBrush's bounded extension/QA patterns. Do not copy source code. **Proof:** [Gate 2 Receipt](../audits/GATE-2-ARCHITECTURE-AND-SKILLS-RECEIPT-2026-12-07.md#ct-16--reference-pattern-to-firecraft-task-matrix).
- [x] **CT-17 — Add local codebase-design skill.** Adapt the supplied module/interface/depth/seam/adapter/deletion-test/deepening principles to FireCraft, including dependency categories and replace-not-layer testing. **Proof:** [`.agents/skills/codebase-design/SKILL.md`](../../.agents/skills/codebase-design/SKILL.md) & [Gate 2 Receipt](../audits/GATE-2-ARCHITECTURE-AND-SKILLS-RECEIPT-2026-12-07.md#ct-17ct-19--local-skills--lock-verification).
- [x] **CT-18 — Add local two-axis code-review skill.** Require an exact merge base, source spec, FireCraft standards and separate Standards/Spec findings. **Proof:** [`.agents/skills/code-review/SKILL.md`](../../.agents/skills/code-review/SKILL.md) & [Gate 2 Receipt](../audits/GATE-2-ARCHITECTURE-AND-SKILLS-RECEIPT-2026-12-07.md#ct-17ct-19--local-skills--lock-verification).
- [x] **CT-19 — Refine architecture skill workflow.** Keep the installed improve-codebase-architecture skill, pin provenance, link it from AGENTS/CLAUDE and document when HTML reports are temporary versus when ADRs persist. **Proof:** `skills-lock.json` + [Gate 2 Receipt](../audits/GATE-2-ARCHITECTURE-AND-SKILLS-RECEIPT-2026-12-07.md#ct-17ct-19--local-skills--lock-verification).
- [x] **CT-20 — Establish agent task/review templates.** Define a compact handoff with scope, fixed point, constraints, commands, observable acceptance, non-goals, evidence and closeout. **Proof:** [Gate 2 Receipt](../audits/GATE-2-ARCHITECTURE-AND-SKILLS-RECEIPT-2026-12-07.md#ct-20--compact-agent-task--review-handoff-template).

## Gate 3 — document and format convergence

- [x] **CT-21 — Build legal external Fireworks corpus.** Inventory actual Fireworks-generated files with source/provenance, hashes, format version, known contents and visual references. Never add proprietary files or assets without rights. **Proof:** `corpus/MANIFEST.tsv` (21/21 verified via `xtask corpus --report`) & [Gate 3 Receipt](../audits/GATE-3-CORPUS-AND-FIELD-MAP-2026-12-07.md#ct-21--legal-external--clean-room-fireworks-corpus).
- [x] **CT-22 — Build standalone iTXt corpus.** Include every shipped schema version, multipage/layer/state/raster/vector/text/effect/symbol examples and malformed/oversized cases. **Proof:** `app/src/formats/tests.rs::itxt_corpus_round_trip_and_malformed_cases` & [Gate 3 Receipt](../audits/GATE-3-CORPUS-AND-FIELD-MAP-2026-12-07.md#ct-22--standalone-itxt-corpus--baseline-parse-results).
- [x] **CT-23 — Build document field mapper.** Compare all persistent fields and classify direct/convertible/lossy/unsupported/transient. Define stable ID rules and neutral types. **Proof:** [Gate 3 Field Mapper](../audits/GATE-3-CORPUS-AND-FIELD-MAP-2026-12-07.md#ct-23--document-field-mapper-appdoc---cratesdoc).
- [x] **CT-24 — Implement dual-read format adapters.** Add readers and explicit version detection for both document formats while preserving original bytes/backup. **Proof:** `app/src/formats/fw_adapter.rs` + `app/src/formats/tests.rs::fw_adapter_detect_and_native_fw_png_dual_read_and_opaque_preservation`.
- [x] **CT-25 — Preserve opaque/native unknown data.** Define chunk/node preservation rules and round-trip unknown fields without corrupting known structures. **Proof:** `app/src/doc.rs::Document::unknown_fields` + `fw_adapter::round_trip_fireworks_chunks` + `json_unknown_fields_preserved_across_round_trip`.
- [x] **CT-26 — Harden hostile input.** Add size/depth/entry-count limits, bounds checks, CRC checks, decompression limits, fuzz/property tests and clear parse errors. **Proof:** `app/src/formats/fw_adapter.rs::validate_document_bounds` + `app/src/formats/tests.rs::hostile_input_bounds_and_malformed_fireworks_streams_are_rejected_cleanly`.
- [x] **CT-27 — Prove edit/save/reopen fidelity.** Open real corpus examples, make representative edits, save and reopen in the target format. Compare structural trees and rendered output. **Proof:** `app/src/formats/tests.rs::corpus_fw_png_edit_save_reopen_fidelity` (8 corpus `.fw.png` fixtures edited, saved, reopened, and raster-verified).
- [x] **CT-28 — Implement schema migrations and rollback.** Migrate previous standalone document/workspace snapshots and preserve original recoverable bytes until migration succeeds. **Proof:** `app/src/persistence.rs::restore_str_with_migration` / `backup_and_migrate_file` / `rollback_from_backup` + `v0_snapshot_migrates_to_v1_with_defaults` & `interrupted_migration_preserves_backup_and_rolls_back`.

## Gate 4 — session, mutation and tool convergence

- [x] **CT-29 — Implement one per-document session.** The session owns the only live document, transaction/history, dirty revision and recovery identity. The workspace stores stable tab handles. **Proof:** `app/src/session.rs` (`SessionId`, `DocumentSession`) + `session_tracks_revision_and_dirty_state` & `session_undo_redo_isolated_per_document`.
- [x] **CT-30 — Remove duplicate active document state.** Replace standalone doc/open_docs[active_doc] synchronization with the canonical active session only after close/switch/save/revert tests pass. **Proof:** `sync_active_doc_slot`, `FireCraft.doc`, `FireCraft.open_docs`, `FireCraft.active_doc`, and global `undo`/`redo` deleted; full `app/` suite green.
- [ ] **CT-31 — Unify command registry.** Give document-changing actions stable typed IDs/parameters and enabled/validation/error semantics. Keep UI-only chrome commands separate. **Proof:** same command called by UI/CLI/MCP tests.
- [ ] **CT-32 — Unify mutation/undo/dirty/cache path.** Route menus, panels, shortcuts, canvas and automation through the session executor. Distinguish document settings, workspace preferences and export profiles. **Proof:** no direct-write audit and mutation parity tests.
- [ ] **CT-33 — Adopt explicit gesture lifecycle.** Add Begin/Preview/Commit/Cancel/Exec semantics for chosen gesture families, with snapshot-based previews and one intended undo step. **Proof:** headless replay tests for commit/cancel/focus loss.
- [ ] **CT-34 — Deepen hit testing and selection.** Put document-space hit/marquee geometry behind a testable interface; retain egui only as input/output adapter. **Proof:** property/regression tests for selection and viewport transforms.
- [ ] **CT-35 — Unify automation adapters.** CLI, MCP, WebOS and script invocation use the same command IDs and typed error/result path. Preserve read/write root restrictions and protocol compatibility. **Proof:** cross-surface command conformance suite.
- [ ] **CT-36 — Add background job semantics only where required.** Specify progress, cancellation, committing, result application and undo grouping for long operations. **Proof:** cancel-before-commit and refuse-cancel-after-commit tests.

## Gate 5 — shell consolidation and module deepening

- [ ] **CT-37 — Migrate retained shell behavior.** Port only verified features from the non-selected shell. Separate behavior migration from pure code movement. **Proof:** cross-tree feature matrix updated with evidence.
- [ ] **CT-38 — Consolidate canvas and tool modules.** Extract tool families at real state-machine seams; preserve gesture outcomes and rendering. **Proof:** deletion tests and headless/native UI regression tests.
- [ ] **CT-39 — Consolidate panel/docking/dialog behavior.** Use one panel registry, one workspace state model and consistent modal cancellation/focus semantics. **Proof:** docking, layout, keyboard and accessibility suite.
- [ ] **CT-40 — Decouple document/domain from egui.** Replace UI-specific persistent types with neutral types and explicit conversion. **Proof:** no egui dependency below the selected UI layer and layer gate.
- [ ] **CT-41 — Refactor formats/rendering without duplicating algorithms.** Share geometry/effect evaluation between preview and export where output equivalence is proven. **Proof:** matching goldens and export tests.
- [ ] **CT-42 — Apply module-size and design gates.** Remove stale module-size exemptions only after meaningful deepening and verify each extraction passes deletion test. **Proof:** updated architecture map and size gate.

## Gate 6 — workspace, CI, release and platform acceptance

- [ ] **CT-43 — Unify package/workspace graph.** Resolve package names, workspace membership, toolchain, egui version, features and lockfiles. **Proof:** metadata and target feature graphs.
- [ ] **CT-44 — Cover every shipped package in CI.** Add fmt, Clippy, tests, coverage, dependency/license/security and WASM checks for the selected package graph. **Proof:** exact-SHA complete CI.
- [ ] **CT-45 — Improve CI selection only after graph completeness.** If adding package-selective test shards, declare inter-package file reads and retain a scheduled full cold run. **Proof:** change-selection matrix and cold-run receipt.
- [ ] **CT-46 — Unify package helper inputs.** Fix release/manual script drift, version metadata and stale repository URLs. Every helper consumes the same selected release binary. **Proof:** package-script self-tests.
- [ ] **CT-47 — Unify SBOM, manifest and provenance.** Describe all shipped dependencies and artifact digests from the exact source SHA; repair the provenance failure. **Proof:** schema-validated SBOM, manifest/checksums and independently verified provenance.
- [ ] **CT-48 — Run native/browser install acceptance.** Exercise Linux, Windows, macOS and browser app workflows on actual supported hosts. Distinguish hosted build from interactive acceptance. **Proof:** platform receipt per target.
- [ ] **CT-49 — Run accessibility, performance and data-recovery acceptance.** Test keyboard/focus/tree semantics, real documents, large-file handling, save interruption, quota and performance on named hardware. **Proof:** criterion-level checklist and measurements.
- [ ] **CT-50 — Retire the unused editor tree.** Remove the duplicate shell/build/source paths only after all features, document formats, recovery and releases are migrated. **Proof:** old-path search, deletion tests, clean builds and rollback closure.
- [ ] **CT-51 — Final owner certification.** Reconcile tasks, issues, PRs, documentation, support claims and known gaps; confirm cross-repository authority. **Proof:** final exact-SHA report and maintainer sign-off.

## Completion rule

A task is not complete because source was inspected, a plan was written or a build passed. Complete it only with the proof specified above. If evidence shows a task is already done, attach the current exact-SHA receipt and record the verified implementation rather than redoing it.


## Integration acceptance principles

- API, SDK, CLI and MCP support is an official product requirement, not a set of unrelated examples.
- A local-first app does not need a cloud backend for local use. The operation contract exists independently of HTTP.
- No HTTP listener starts unless the user or administrator enables it.
- Local MCP prefers stdio; remote MCP uses the current supported Streamable HTTP profile and authorization.
- Authentication is not authorization. Check scopes and resource ownership on every operation.
- The same business behavior and policy apply to GUI, CLI, SDK, API and MCP.
