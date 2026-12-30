# Finish program: task ledger

Status: `TODO`, `DOING`, `DONE (sha, evidence)`, `BLOCKED (reason)`. Do tasks in order unless marked parallel. One task per PR.

Read first: [findings](../audits/FINISH-PROGRAM-FINDINGS-2026-12-29.md), [history design](../planning/HISTORY-AND-BITMAP-STORAGE-DESIGN-2026-12-29.md), [spec](../planning/FINISH-PROGRAM-SPEC-2026-12-29.md).

| ID | Status | Task | Done when |
|---|---|---|---|
| FIN-00 | DONE (`3a6e0ff`, inventory in handoff session log) | Fetch; list open PRs, branches, worktrees and who owns which files | Written in the handoff; no overlap with another agent |
| FIN-01 | BLOCKED (PR #442 and #444 edit live parent files needed for parity review; re-fetch after they settle) | Resolve unreachable files. For each, diff against the live code, port any missing behavior with a test, then delete the copy. Do **not** just add `mod` lines | `check_unreachable_sources.py` exits 0; clippy and tests pass |
| FIN-01a | TODO | Run that script in CI | CI fails on a new unreachable file |
| FIN-02 | BLOCKED (PR #442 and #444 edit `app/src/app.rs`; privacy test not yet written or run) | Stop passing AI key and body as process arguments (HTTP client, or `curl --config -` on stdin) | Test shows neither appears in arguments; errors never echo the key |
| FIN-03 | TODO | Design Stage A: revision-keyed textures | No whole-buffer hashing on lookup; texture refreshes after every edit |
| FIN-04 | TODO | Design Stage B: history byte budget | Budget test passes on native and wasm settings |
| FIN-05 | TODO | Transaction API: `begin`, `commit`, `abort` | No direct `undo.pop/push` outside the session |
| FIN-06 | TODO | Design Stage C: tile patches | Design acceptance tests pass |
| FIN-07 | TODO | Design Stage D: partial uploads | Before and after timing recorded |
| FIN-08 | TODO | Pin Copy and Duplicate history behavior with tests | Tests pass |
| FIN-09 | TODO | Land or confirm phase-0 UI fixes (owned by that branch) | Merged with tests |
| FIN-10 | TODO | Run the size check in CI; set a non-zero `app/` coverage floor just below measured | Both gate PRs |
| FIN-11 | TODO | Feature validation: **use the existing `PCA-*` ledger**, do not start another | Each row has evidence |
| FIN-12 | TODO, parallel | Extensions honesty: planned entries, false "Ran" | Spec section met |
| FIN-13 | TODO, parallel | Styles as data, then more presets | Spec section met |
| FIN-14 | TODO, parallel | Shape packs | Spec section met |
| FIN-15 | TODO, parallel | Emoji and glyphs | Spec section met |
| FIN-16 | TODO | Filters gap review, then additions | Spec section met |
| FIN-17 | TODO | AI actions (after FIN-02, FIN-05) | Preview, confirm, single undo |
| FIN-18 | TODO | One companion-app round trip | Demonstrated with evidence |
| FIN-19 | TODO | Docs, examples, screenshots (after UI settles) | Docs check passes |
| FIN-20 | TODO | Release. Use a plain version such as `0.4.10`; `0.4.9-patch.N` sorts before `0.4.9` | Release verified on each platform |

"Parallel" means safe alongside another agent only after checking that no shared file is being edited.
