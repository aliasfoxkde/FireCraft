# Systematic Enhancements Plan — 2026-12-28

**Execution branch:** `work/systematic-enhancements-2026-12-28`  
**Worktree:** `/nas/Temp/worktrees/firecraft-systematic-enhancements-2026-12-28`  
**Baseline:** `main` at `817c5f3e99e345a880c3457d3551793e36b7beaf`  
**Scope:** close verified quality gaps, then integrate and accept the requested mobile, Whiteboard, IDE/Hybrid Editor, SimpleSculpt3D and Diagram Studio work in dependency order.

This plan is the cross-workstream index. Existing specialized plans and ledgers remain authoritative for their detailed acceptance criteria. A status is closed only with evidence tied to the exact source SHA.

## Integration findings

- The baseline tree is clean and the branch is unique to this worktree. Other worktrees and their uncommitted changes remain untouched.
- The IDE/mobile reference branch (`b488c63a0707f3307011673c3c51dc0810e1af95`) is 20 commits behind main and 69 commits ahead. A dry-run merge conflicts in shared application files, Pages workflow and task ledgers; it is not a safe atomic merge. Review changes by feature and interface instead.
- Mobile code has useful implementation and browser evidence, but its latest ledger still leaves P0 browser, accessibility, lifecycle, physical-device and performance acceptance open. Older evidence does not close the latest branch head.
- IDE and Hybrid Editor are bundled and disabled by default on their branch, with local browser smoke evidence. Remote exact-head CI and accessible/mobile acceptance are missing; “agentic” execution, project trees and LSP are not implemented and must not be advertised as such.
- The separately named Whiteboard POC worktree was inspected read-only at `086869c340d12641bad6eeebba931f8ebc64e1a2`; its commits contain no Whiteboard module, manifest or UI implementation. SE-008 is being built on this integration branch as a thin toolbar over the existing app tool/session/document authorities.
- SimpleSculpt3D is currently a launcher integration. FireCraft-native canonical mesh editing and round-trip fidelity are not implemented. SculptGL Pages deployment is live, but GitHub Actions were blocked by account billing and the output still needs device/accessibility/performance acceptance.
- Diagram Studio PR #344 is merged. Its exact-head pilot/undo/lifecycle checks exist, but semantic save/reopen, complete editing, later format support, data adapters and sandbox certification remain open in its task ledger.
- The v0.4.10 quality branch’s latest module extraction (`d569b60275b5a4db2c069ac505a739e9a58849cb`) fails a fresh `cargo test --offline --manifest-path app/Cargo.toml --no-run`: `app/edit/mod.rs` has an inner-doc-comment placement error and `app/edit/edit_ops.rs` has an unclosed delimiter. Its static orphan scan also flags `app/object_tests.rs`, which is wired on the baseline through `app/object.rs`; a duplicate inclusion in this branch was caught by strict Clippy and removed. Treat the checker's results as candidates until path resolution is cross-checked with the actual module declaration and a fresh compiler run. Do not transplant the extraction until fixed and retested.

## Ordered execution gates

| Gate | Dependencies | Work | Exit evidence |
|---|---|---|---|
| G0 — provenance and baseline | none | Keep this branch isolated; pin the base and every candidate SHA; reconcile ledgers against current main; preserve dirty worktrees. | Clean-tree receipt, branch/worktree inventory, exact-head CI links. |
| G1 — source/test integrity | G0 | Validate the orphan checker; restore only source-backed tests or modules confirmed absent from the live module tree; fix persistence/data-loss defects before UI expansion. | Fresh app test/Clippy evidence; checker self-test and exact scan; regression cases for each fix. |
| G2 — shared architecture | G1 | Reuse `crates/doc`, `crates/engine::Session`, `History`, `Delta` and `CommandRegistry`; keep one canonical document, session, mutation and undo authority. | Production call-path audit and cross-surface undo/save/reopen tests; no parallel stores. |
| G3 — mobile acceptance | G2 | Reconcile mobile changes into small commits, then finish responsive UI, gestures, PWA lifecycle, viewport/orientation, accessibility, performance and device acceptance. | RMT ledger closed only with exact-SHA native/WASM/browser/device receipts and no desktop regressions. |
| G4 — extension foundations | G2 | Add persistent extension settings; ensure every bundled extension is disabled by default; define capability and persistence contracts before expanding UI. | Default-disabled lifecycle tests, revocation tests, permission review and saved-document compatibility evidence. |
| G5 — Whiteboard and Hybrid Editor | G4 | Integrate Whiteboard and Hybrid Notepad/Markdown/Rich Text first; then Monaco-based IDE as a separate extension. Keep editor content in canonical documents and use local assets. | Focused UI/undo/save/reopen/browser tests; autosave settings default to 15 minutes; no code execution or remote dependency surprises. |
| G6 — SimpleSculpt3D | G2, G4 | Integrate the separately owned Rust/WASM companion as a truthful opt-in FireCraft launcher, then close its OxyBrush interoperability and mobile/accessibility gaps. Design any native mesh object only after FireCraft owns a canonical 3D model, persistence and undo interface. | Exact format/option matrix, official OxyBrush 6 fixture interoperability, hostile-input tests and mobile/desktop receipts; never claim unimplemented mesh or FireCraft-native capabilities. |
| G7 — Diagram Studio | G2, G4 | Complete semantic persistence before broad editing; then pages/layers/ports, layouts/rules, subprocesses, interchange, data and SDK phases in the scoped ledger’s order. | DIA-020 onward acceptance with format-specific fixtures; no VBA/SVG/community code execution. |
| G8 — release certification | G3–G7 | Fuzzing, performance, accessibility, native/WASM parity, supply chain and documentation review. | Exact-SHA CI and platform receipts; claims match demonstrated support; no unresolved P0 data-loss/security defects. |

The first source-backed canonical mutation-path inventory is in [the standalone app audit](../audits/APP-CANONICAL-MUTATION-PATH-AUDIT-2026-12-28.md). It confirms that the release app has one live session/history authority but that the repository still has a separate root document/engine tree. G2 stays open until a fidelity map and safe convergence gates close that gap.

G1 orphan-count reconciliation: the “15 orphan files” statement was not present in tracked source or any maintained checker; it existed only in the initial SE-002 wording. No code was removed. Strict all-target Clippy and the full app suite provide current compile/test evidence at `0aa84cd920531379de4290faaa0e6f1808d87d9b`.

## G1 persistence slice design and implementation

The native workspace snapshot writer previously called `std::fs::write` on the live file, which truncates it before the new JSON is fully written. The same helper was used by migration rollback; migration backups were also written directly. The implementation now replaces the writer behind the existing `write_stored_to` seam with a same-directory, uniquely named temporary file, `create_new`, `write_all`, `sync_all`, atomic rename and best-effort cleanup. Unix temp files use mode `0600`; no new dependency or caller-facing API was added. The backup path uses the same writer.

Failure behavior: a failed temp write or rename returns an error and leaves the prior snapshot/backup intact. Tests cover replacement, rename failure against an existing directory with a marker, and temp cleanup. Browser `localStorage` now refuses autosave when the serialized documents exceed its configured size cap. The serialization helper can still produce a workspace-only candidate for bounded handling, but the storage adapter does not write it; it preserves the previous snapshot, reports that the document must be exported before closing, and leaves the dirty-state close warning active. Tests cover that the writer is not called for this candidate. End-to-end browser storage lifecycle acceptance remains open.

Rejected approaches: truncate-and-rewrite (the current failure mode) can destroy the last valid snapshot; deleting/replacing the destination before writing creates a gap; adding a temp-file dependency is unnecessary for one same-directory replace operation.

## G4 extension preference slice

The standalone app's workspace snapshot remains the owner for global extension policy and enablement. A deterministic per-extension JSON settings map now lives beside those preferences, with backward-compatible empty defaults. Settings are filtered to installed, non-planned IDs on config import and workspace restore. They remain inert values and do not authorize or execute extensions. [ADR-0140](../decisions/0140-extension-settings-live-in-workspace-preferences.md) records why these user preferences stay in the current workspace store while the two-tree app convergence remains open. A settings UI/schema contract and capability broker are still required before extension permission/revocation gates can close.

## Whiteboard POC design

The Whiteboard extension reuses the standalone app's existing `Tool`, canvas pointer flow, `DocumentSession` undo/redo and document serializers. Its stable bundled manifest ID is `core.whiteboard`, disabled by default. The optional window is a presentation adapter with drawing/text tool shortcuts and note colors; it introduces no private board object list, second history, or persistence format. See the [Whiteboard POC design](WHITEBOARD-POC-IMPLEMENTATION-2026-12-29.md). The capability broker remains open under SE-007.

## Hybrid Editor POC design

The Hybrid Editor adds one shared note source across Notepad, Markdown and the existing supported formatted preview. It is a bundled, disabled-by-default extension and writes its versioned state into the existing workspace extension-settings map. It flushes on orderly shutdown; abrupt browser/PWA lifecycle acceptance remains open. See the [Hybrid Editor POC design](HYBRID-EDITOR-POC-IMPLEMENTATION-2026-12-29.md).

## Agentic IDE POC design

The IDE is a browser-only extension because Monaco requires a DOM host. It loads a pinned local build in a same-origin iframe, uses an explicit sandboxed preview for authored code, and leaves FireCraft documents/history alone. Native launch reports the browser-only limit. The web dependency and preview boundary are in the [Agentic IDE POC design](AGENTIC-IDE-POC-IMPLEMENTATION-2026-12-29.md).

## Current-main module-size integration design

The current-main CI gate added a size-budget check after this branch's existing exact-head run. At the merged source, it rejected app, canvas, menus, dialogs, layouts and tests whose changed files crossed their frozen per-file ceilings. The module owners and callers are the standalone `app/src` UI adapters; canonical document/session/history authority remains unchanged.

The accepted seam keeps each caller's observable behavior while putting cohesive responsibilities behind existing module paths: code workspace state/configuration in `panels/code_workspace/state.rs`; pinned palette controls in `panels/tools/footer.rs`; canvas pointer normalization and touch long-press in `canvas/pointer_input.rs` and `canvas/touch_context.rs`; texture tests and semantic adapter tests in workflow-named test modules; setup draft state in `dialogs/setup/drafts.rs`; and Window menu rows in `menus/window.rs`. The existing panel geometry module now owns bounded popover placement, while layout delegates extension-window composition to `panels::show_extension_windows`.

Dependencies are in-process UI and geometry logic. No new runtime adapter, persistence owner, dependency or external service was introduced. Call flow remains layout/menu/panel/canvas -> focused sibling implementation -> the same `FireCraft`, workspace settings, document and session. Acceptance requires full app tests, strict Clippy, formatting, WASM checking, `scripts/module-size.sh`, docs/Aegis checks, and exact-head CI.

Rollback is a single revert of the focused module moves; each moved function keeps its existing behavior and signature unless it is private to the new module. The deletion test is positive: removing each module would put its distinct state, pointer, geometry, panel or test responsibility back into a larger mixed owner and restore a failed current-main CI gate. Rejected approaches were raising the frozen allowlist, deleting behavior/tests, or creating a new crate; each would weaken the gate or add ownership without a reuse boundary.

## Non-negotiable invariants

- `app/` is the product GUI tree; root crates remain shared domain/engine/codec authorities.
- There is one canonical document model and one undo/history authority.
- Extensions remain bundled and disabled by default unless the owner changes that policy.
- Save/reopen preserves supported semantic data; lossy conversions report what was lost.
- SVG scripts, VBA and untrusted community code are never executed.
- Do not add a dependency or claim format/platform support without review and independent evidence.
- Update the scoped ledger and documentation in the same phase as source changes.
- A task is `VERIFIED` only when the acceptance evidence names the exact tested commit.

## Evidence log

| Date | Source SHA | Result |
|---|---|---|
| 2026-12-28 | `817c5f3e99e345a880c3457d3551793e36b7beaf` | Clean mainline baseline and branch point. Existing main CI has successful exact-SHA runs; no open PRs were found at audit time. |
| 2026-12-28 | `9533fca3ac1dc005658572eb5a8edc54a175df7f` | Main advanced through PR #417 after branch creation. The commit was reviewed and merged without conflicts before opening an integration PR. |
| 2026-12-28 | `b488c63a0707f3307011673c3c51dc0810e1af95` | IDE/mobile integration reference; local checks reported by its ledger, no remote exact-head CI; merge dry-run conflict set spans shared UI, Pages and task docs. |
| 2026-12-28 | `d569b60275b5a4db2c069ac505a739e9a58849cb` | Quality branch module extraction build failed with E0753 in `src/app/edit/mod.rs` and an unclosed delimiter in `src/app/edit/edit_ops.rs`; output was from `cargo test --no-run` under the managed host lease. |
| 2026-12-28 | `4b4af64ff7f595b64295b18614190ce30070ba7f` | App suite passed (810 library, 12 CLI, 5 hygiene, 10 MCP; 2 library tests ignored); strict app Clippy passed; app WASM check passed cleanly; workspace/app rustfmt and docs links passed. Remote exact-head CI has not run yet. |
| 2026-12-28 | `5729a08698525ca2d4325ad392025a64412d6c51` | After merging #417, the full app suite passed again (810 library, 12 CLI, 5 hygiene, 10 MCP; 2 library tests ignored), strict all-target app Clippy passed, and the app WASM target checked cleanly. Draft PR exact-head CI is still pending. |
| 2026-12-28 | `35f7a025184299a44cb84228a3c4be6fa09ca089` | Atomic native snapshot replacement and failure cleanup tests pass; full app suite (812 library/2 ignored, 12 CLI, 5 hygiene, 10 MCP), strict all-target Clippy, app WASM, format and docs checks pass. Remote validation for this new commit has not run yet. |

| 2026-12-29 | `bab4b2670dd24842ef698b3a224f6c138fa10c98` | Whiteboard POC source: app suite passed (832 library/2 ignored, 12 CLI, 5 hygiene, 10 MCP); strict all-target Clippy, wasm32 check, app format, Aegis and 607-file docs-link check passed. New exact-head CI is pending. |
| 2026-12-29 | `00c56ca9d4568ae5201a18863e5d956100121fd8` | Hybrid Editor POC: full app suite passed (835 library/2 ignored, 12 CLI, 5 hygiene, 10 MCP); strict all-target Clippy, wasm32 check, app format, Aegis and 608-file docs-link check passed. Autosave shutdown durability and exact-head CI remain open. |
| 2026-12-29 | `8e2a5adec4d8df6cbce40970b2a7b3d2d4e1730d` | Hybrid Editor now flushes before orderly app shutdown as well as editor close/Save and timer; the latest full suite (835 library/2 ignored, 12 CLI, 5 hygiene, 10 MCP), strict all-target Clippy, wasm32, format, Aegis and 608-file docs-link checks passed. Abrupt browser/PWA lifecycle and exact-head CI remain open. |
| 2026-12-29 | `27abed67eabc4fdb54f0878b912d04c0e6259f9b` | Agentic IDE opt-in Monaco extension, host lifecycle, local bundle, restrictive sandbox preview and DOMPurify HTML sanitization. App suite (836/2 ignored, CLI 12, hygiene 5, MCP 10), strict Clippy, wasm32, format, Aegis, docs, workflow pins and npm tests/build/audit pass. Mobile browser smoke and blocked external-resource probes are attached; remote exact-head CI, deployment, accessibility and device acceptance remain open. |
