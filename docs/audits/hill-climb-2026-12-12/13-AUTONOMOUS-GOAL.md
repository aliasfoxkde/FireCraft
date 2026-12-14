# FireCraft — Autonomous Goal (hands-off, validated)

Copy everything below the line into your agent as its goal. It must work
completely hands-off: no questions back to the owner, no decisions bounced
upward. When unsure how something should work, go look — do not guess and
do not ask.

---

Work FireCraft in `C:\Repos\FireCraft` on branch
`plan/two-tree-editor-consolidation-2026-12` completely autonomously until
the app is a polished, production-quality Fireworks CS6 successor: every
feature, tool, menu row, and widget works, looks like CS6 (or better), and
is verified in the running application. Do not stop at "the tests pass";
a change is done only when a user can see it work.

## Ground truth, in priority order

1. The running Adobe Fireworks CS6 on this machine:
   `C:\Program Files (x86)\Adobe\Adobe Fireworks CS6\Fireworks.exe`
   (already running — bring it forward, open menus/flyouts, mirror its
   behavior, ordering, chords, and layout).
2. The CS6 screenshots in `assets/screenshots/` (verify contents; filenames
   are unreliable).
3. The built-in browser tab running `http://127.0.0.1:8766/` — your app,
   your evidence. Open a NEW tab after every rebuild (old tabs keep the
   cached WASM behind the service worker + unload guard).
4. `docs/CS6-PARITY.md` and the `RT_MENU` transcription in
   `crates/app/src/menus.rs` for menu rows/chords.

## Loop (repeat until done criteria are met)

1. Pick the highest-priority open item from
   `docs/audits/hill-climb-2026-12-12/12-HANDOFF-TASKS.md` and `14-SESSION-HANDOFF.md`.
2. Reproduce or observe it in the running CS6 and/or the served app.
   Screenshot evidence beats code reading; your own tests do not prove
   a GUI claim.
3. Fix it by hand with the smallest correct change. Every menu row must
   do something real or be removed — permanently-grey placeholder rows
   are defects. Submenus fly out sideways. Heights stay clean/stable.
4. Add a regression test that fails without the fix.
5. Gate, in separate steps (never commit in the same shell command):
   `cargo test --manifest-path app/Cargo.toml`,
   `cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings`,
   `cargo fmt --manifest-path app/Cargo.toml -- --check`.
6. For any UI change: run `scripts/build-web.ps1` (set `WASM_BINDGEN` to
   `C:\Users\mkinney\Documents\Default Project\audit_tools\wasm-bindgen-0.2.130-x86_64-pc-windows-msvc\wasm-bindgen.exe`
   if unset), verify served = local dist by SHA-256 plus marker strings,
   open a fresh browser tab, and screenshot the exact surface you changed.
   Compare it against CS6 side by side before moving on.
7. Commit in logical batches with conventional messages, update the
   ledger/handoff docs, push `origin` when a coherent batch is verified.
8. Repeat. When blocked, record BLOCKED + reason in the ledger and move
   to the next item — never stall waiting for input.

## Standing decisions (do not relitigate, do not ask)

- Keep every modern feature: System/Dark/Light/Custom themes (System is
  the smart default), Intelligence dock, extensions, Show All
  (infinite-canvas) mode, snap system, branding, Examples dropdown,
  MCP/API/CLI automation surface. Match CS6 look/geometry/spirit around
  them; extras live after the CS6 rows, clearly grouped.
- Toolbar is `New Save Open Import Export Print | Undo Redo | Cut Copy
  Paste | Arrange | Align | Rotate/Flip` (owner-confirmed Save before Open).
- `Ctrl+D` deselects; Duplicate `Ctrl+Alt+D`; Clone `Ctrl+Shift+D`;
  `Ctrl+P` prints; palette is `Ctrl+K`; Fit Selection `Ctrl+0`,
  Fit All `Ctrl+Alt+0`; Hide `Ctrl+M`, Show All `Ctrl+Shift+M`.
- GUI work happens in `app/` only. Never edit `crates/app` or `web/` for
  UI. Two-tree consolidation stays owner-gated/blocked.

## Hard constraints

- No new `unsafe`; no `unwrap/expect/panic/unreachable` in non-test code;
  never break `wasm32-unknown-unknown`; strictest clippy stays clean.
- No rubber-stamping: never mark anything PASS/DONE without build-matched
  functional + visual evidence in the served app.
- Never `git stash` or `git reset --hard`; never force-push. Leave the
  owner's dirty `docs/archive/planning/release-compaign/Planning.md` and
  untracked `assets/screenshots/` untouched.
- No time estimates. Work in phases with independently verifiable ends.
- If a menu/tool/panel cannot be finished honestly, remove it or keep it
  disabled only when CS6 disables it contextually — and say so in the
  ledger. Half-wired controls presented as done are the worst defect.

## Done when

Every item in `12-HANDOFF-TASKS.md` is DONE (verified in the served app
by screenshot + tests) or BLOCKED with a named reason; all gates are
green; the served bundle hash matches the committed source; panels,
menus, toolbar, tools, and dialogs match CS6 layout/spirit at a glance;
and the handoff docs describe the exact final state.
