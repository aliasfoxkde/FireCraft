# Systematic Enhancements — Atomic Task Ledger

Authority: [plan](../planning/SYSTEMATIC-ENHANCEMENTS-PLAN-2026-12-28.md). Scoped ledgers remain authoritative for mobile and Diagram Studio details. Evidence must name the exact source SHA.

| ID | Priority | Depends | Status | Acceptance |
|---|---:|---|---|---|
| SE-001 | P0 | — | VERIFIED | Record isolated branch/worktree, baseline SHA, other worktree preservation and exact-head CI state. Local exact-head CI for the integration branch remains a later gate. |
| SE-002 | P0 | SE-001 | VERIFIED | The reported “15 orphan files” count was not reproducible: it appears only in this ledger's former acceptance text, and no maintained orphan-checker script exists in the scoped tracked source/tools. Fresh `--all-targets` strict Clippy plus the full app test suite compile and exercise the current source tree; no source file was removed or relabeled based on the stale count. |
| SE-003 | P0 | SE-002 | VERIFIED | Reconcile omitted-test claims against source; baseline object tests are already wired through `app/object.rs`. Full app tests and strict Clippy pass. |
| SE-004 | P0 | SE-003 | PARTIAL / ACCEPTANCE OPEN | Native workspace snapshots and migration backups use an atomic same-directory replace with regression tests. Browser autosave now refuses oversized snapshots, preserves the previous stored value, reports the export requirement, and keeps the dirty-state close warning active. Full browser lifecycle recovery acceptance remains open. |
| SE-005 | P0 | SE-003 | IN PROGRESS | The standalone app has one live DocumentSession/history owner, but root doc/engine remains a separate model with a test-only conversion bridge. Field-fidelity and production call-path audit is documented; repository-wide convergence and regression gates remain open. |
| SE-006 | P0 | SE-005 | PARTIAL / ACCEPTANCE OPEN | A bounded upward Tools-nav gesture opens the existing Properties inspector with persisted opt-out and direct controls retained. Touch rotation snaps near common angles with a saved Snap Settings control. RMT-017 and RMT-043 remain acceptance-open; phone/tablet runtime, edge gestures, PWA lifecycle, accessibility, performance, device and exact-head CI gates remain open. |
| SE-007 | P0 | SE-005 | PARTIAL / ACCEPTANCE OPEN | Global extension enablement, community-manifest policy and an inert per-extension JSON settings map persist with backward-compatible defaults. Installed-ID filtering and config export/import are covered. Settings UI/schema ownership, capability enforcement and full permission/revocation acceptance remain open. |
| SE-008 | P1 | SE-007 | PLANNED | Integrate Whiteboard with stable UI identity, touch/keyboard controls, canonical edits, undo and semantic save/reopen. |
| SE-009 | P1 | SE-007 | PLANNED | Integrate Hybrid Notepad/Markdown/Rich Text modes with shared content model, conversion behavior, autosave and persistence tests. |
| SE-010 | P1 | SE-007, SE-009 | PLANNED | Integrate Monaco-based IDE as a separate bundled extension; local asset/build, language styling, completion, preview and configurable 15-minute default autosave. No code execution. |
| SE-011 | P1 | SE-005, SE-007 | PLANNED | Define and implement SimpleSculpt3D native mesh ownership, painter integration and OxyBrush import/export with explicit option/loss mapping. |
| SE-012 | P1 | SE-005, SE-007 | PLANNED | Complete Diagram Studio semantic persistence and editing in DIA dependency order; keep codecs/data/community execution gated. |
| SE-013 | P0 | SE-006..012 | PLANNED | Complete security, fuzz, accessibility, performance and native/WASM certification; reconcile documentation and release claims. |

## Receipts

| Task | Exact source SHA | Evidence |
|---|---|---|
| SE-001 | `817c5f3e99e345a880c3457d3551793e36b7beaf` (base) | Dedicated worktree `/nas/Temp/worktrees/firecraft-systematic-enhancements-2026-12-28`; branch `work/systematic-enhancements-2026-12-28`. |
| SE-002 | `0aa84cd920531379de4290faaa0e6f1808d87d9b` | Scoped source/tool inventory found no maintained orphan checker and no second “15 orphan files” claim. At this exact code SHA, strict all-target Clippy and app tests passed; 817 library tests passed/2 ignored, 12 CLI, 5 hygiene, 10 MCP. No files were deleted. |
| SE-003 | `5729a08698525ca2d4325ad392025a64412d6c51` | Full app suite: library 810 passed/2 ignored, CLI 12 passed, hygiene 5 passed, MCP 10 passed; strict all-target Clippy passed. Baseline object tests were confirmed wired already. |
| SE-007 | `5729a08698525ca2d4325ad392025a64412d6c51` | Extension preference snapshot round-trip and missing-field migration defaults pass. WASM check passed. Docs link check, workspace/app rustfmt, and diff whitespace checks pass on the same integration tree. |
| SE-004 | `35f7a025184299a44cb84228a3c4be6fa09ca089` | Native replacement and rename-failure cleanup tests pass; full app suite (812 library/2 ignored, 12 CLI, 5 hygiene, 10 MCP), strict Clippy, WASM and formatting checks pass. |
| SE-004 | `71ed8e7e26d65a41a27f8dbc305d099220b78181` | Oversized browser snapshot writer-guard test passes; full app suite (813 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict all-target Clippy and WASM check pass. Docs links and app formatting pass on this code tree. Browser runtime quota lifecycle and cross-browser validation remain open. |
| SE-007 | `a8b6b15dfc981498ea69ae607fbc525ce7416a1c` | Per-extension settings export/import, rejection of uninstalled/planned IDs, workspace restore and old-snapshot defaults pass. Full app suite (814 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict all-target Clippy, WASM, formatting and docs links pass. UI/schema and permission/revocation gates remain open. |
| SE-005 | `3a769937ca813365e567096d085c7393d7403ff6` | Source-backed ownership and call-path inventory in [audit](../audits/APP-CANONICAL-MUTATION-PATH-AUDIT-2026-12-28.md). It confirms one app session/history owner and identifies the unresolved second root model. |
| SE-007 | `9aef6522a397f7e5f2601e4680e8cac00ac83ecb` | Workspace signature detects per-extension settings without dirtying the artwork document or undo stack. Full app suite (815 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict Clippy, WASM, formatting and docs links pass. |
| SE-006 | `7df184b919c36f6d1b92d9f9b62a64050fb65583` | Gesture threshold test and full app suite (816 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict Clippy, WASM, formatting and docs links pass. Touch runtime, browser, accessibility, lifecycle, performance and device evidence remain open. |
| SE-006 | `06d929ec1e06db4cbecd957185bace85ed1e1a8e` | Touch angle snapping and persisted Snap Settings tests pass; full app suite (817 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict Clippy, WASM, formatting and docs links pass. Physical/browser validation remains open. |
| SE-006 | `0aa84cd920531379de4290faaa0e6f1808d87d9b` | Six-viewport headless Chromium receipt attached in the responsive task ledger. Full app suite (817 library passed/2 ignored, CLI 12, hygiene 5, MCP 10), strict Clippy, formatting and docs links passed. This is browser emulation; touch traces, PWA lifecycle and physical-device acceptance remain open. |

