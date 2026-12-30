# Finish program: task ledger

Status: `TODO`, `DOING`, `DONE (sha, evidence)`, `BLOCKED (reason)`. Do tasks in order unless marked parallel. One task per PR.

Read first: [findings](../audits/FINISH-PROGRAM-FINDINGS-2026-12-29.md), [history design](../planning/HISTORY-AND-BITMAP-STORAGE-DESIGN-2026-12-29.md), [spec](../planning/FINISH-PROGRAM-SPEC-2026-12-29.md).

| ID | Status | Task | Done when |
|---|---|---|---|
| FIN-00 | DONE (`3a6e0ff`, inventory in handoff session log) | Fetch; list open PRs, branches, worktrees and who owns which files | Written in the handoff; no overlap with another agent |
| FIN-01 | BLOCKED (open PR #442 and active object-extraction branch overlap source files; compare and port only after they settle) | Resolve unreachable files. For each, diff against the live code, port any missing behavior with a test, then delete the copy. Do **not** just add `mod` lines | `check_unreachable_sources.py` exits 0; clippy and tests pass |
| FIN-01a | BLOCKED (FIN-01 must remove the existing unreachable-file baseline first; PR #445 is changing CI gates) | Run that script in CI | CI fails on a new unreachable file |
| FIN-02 | BLOCKED (open PR #442 edits `app/src/app.rs`; argument-capture privacy test not yet written or run) | Stop passing AI key and body as process arguments (HTTP client, or `curl --config -` on stdin) | Test shows neither appears in arguments; errors never echo the key |
| FIN-03 | BLOCKED (ordered after FIN-01 and FIN-02) | Design Stage A: revision-keyed textures | No whole-buffer hashing on lookup; texture refreshes after every edit |
| FIN-04 | BLOCKED (ordered after FIN-01 through FIN-03) | Design Stage B: history byte budget | Budget test passes on native and wasm settings |
| FIN-05 | BLOCKED (ordered after FIN-01 through FIN-04) | Transaction API: `begin`, `commit`, `abort` | No direct `undo.pop/push` outside the session |
| FIN-06 | BLOCKED (ordered after FIN-01 through FIN-05) | Design Stage C: tile patches | Design acceptance tests pass |
| FIN-07 | BLOCKED (ordered after FIN-01 through FIN-06) | Design Stage D: partial uploads | Before and after timing recorded |
| FIN-08 | BLOCKED (ordered after FIN-01 through FIN-07; copy implementation is also in PR #442) | Pin Copy and Duplicate history behavior with tests | Tests pass |
| FIN-09 | DONE (`7b49f8d`, PR #444 merged; 11 checks passed) | Land or confirm phase-0 UI fixes (owned by that branch) | Merged with tests |
| FIN-10 | BLOCKED (PR #445 is changing the CI and size-gate files) | Run the size check in CI; set a non-zero `app/` coverage floor just below measured | Both gate PRs |
| FIN-11 | BLOCKED (ordered after FIN-10; existing product-completeness ledger is present on main) | Feature validation: **use the existing `PCA-*` ledger**, do not start another | Each row has evidence |
| FIN-12 | BLOCKED (agentic IDE and SimpleSculpt3D branches edit the extension manager/workspace files) | Extensions honesty: planned entries, false "Ran" | Spec section met |
| FIN-13 | BLOCKED (awaiting owner choice of preset data-file format) | Styles as data, then more presets | Spec section met |
| FIN-14 | BLOCKED (PR #442 and object-extraction branch overlap shape/object code) | Shape packs | Spec section met |
| FIN-15 | BLOCKED (SimpleSculpt3D branch edits the glyph library file) | Emoji and glyphs | Spec section met |
| FIN-16 | BLOCKED (open PR #442 edits filter and effect paths) | Filters gap review, then additions | Spec section met |
| FIN-17 | BLOCKED (depends on FIN-02 and FIN-05) | AI actions (after FIN-02, FIN-05) | Preview, confirm, single undo |
| FIN-18 | BLOCKED (ordered after FIN-17; companion app has not been selected) | One companion-app round trip | Demonstrated with evidence |
| FIN-19 | BLOCKED (wait for feature work and UI to settle) | Docs, examples, screenshots (after UI settles) | Docs check passes |
| FIN-20 | BLOCKED (release depends on the unfinished verification and feature tasks above) | Release. Use a plain version such as `0.4.10`; `0.4.9-patch.N` sorts before `0.4.9` | Release verified on each platform |

"Parallel" means safe alongside another agent only after checking that no shared file is being edited.
