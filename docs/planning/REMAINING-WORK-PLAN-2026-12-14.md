# Remaining Work Plan

Status: active planning document. Last reviewed 2026-12-14.

This is the consolidated plan for finishing FireCraft: closing the AT-10 audit, the
CS6 parity rows, the architectural debt listed in
`HILL-CLIMB-CRITIQUE-AND-PLAN-2026-12-13.md`,
the two-tree consolidation
([TWO-TREE-EDITOR-CONSOLIDATION-TASKS](../tasks/TWO-TREE-EDITOR-CONSOLIDATION-TASKS.md)),
and the quality gates. It does not redefine any existing decision record.

## Where the code stands

- The full repository gate (`cargo run -p xtask -- ci`) is green: fmt, clippy, test,
  coverage, svg-roundtrip, web-golden, perf, fuzz, reachability, audit,
  panel-snapshot, icon-survey, shortcuts, parity, scorecard, changelog.
- The standalone app `app/` is the product target and has its own headless UI harness.
- AT-10: 93 of 99 feature ids have functional evidence; the rest are listed in
  [TASKS.md](../TASKS.md) with the reason each one is gated.
- The shell `crates/app` still contains the legacy editor; the consolidation plan
  moves capabilities into `app/` and retires it.

## Verification environment

- Run the gate with an isolated `CARGO_TARGET_DIR` outside the worktree. With the
  shared target directory, concurrent sessions contaminate llvm-cov profile data
  (coverage reads ~37%) and a target dir inside the worktree trips the Aegis scan on
  generated fingerprint JSON.
- Native screenshots need a display with software GL:
  `DISPLAY=:95 WGPU_BACKEND=gl LIBGL_ALWAYS_SOFTWARE=1`.

## Phase A - Correctness and the AT-10 audit

- [ ] A1. Finish the drivable AT-10 ids. The right-outer dock panels (Info, Auto Shape
      Properties) run their body but never enter the accessibility tree; either fix
      the headless dock exposure or give those panels a testable operation method.
- [ ] A2. Complete the panel undo-discipline audit: every `doc_mut()` in `app/src/panels`
      must push undo or be a documented view-only mutation. Page, state-delay, opacity
      and width are done.
- [ ] A3. Interaction sweep with the harness (real pointer and key events): gradient
      handles, knife, lasso, pen/pencil paths, layer rename/reorder, text formatting.
- [ ] A4. Visual sign-off of the committed captures (needs a human or vision review).

## Phase B - Architecture convergence

- [ ] B1. One command registry: a typed `Command` enum dispatched by menus, toolbar,
      palette, CLI, API and MCP adapters (decisions 0188/0126). No parallel
      implementations.
- [ ] B2. Partition the `FireCraft` god struct into editor, tools, document history,
      panels and sessions, as C-05 of the critique proposes.
- [ ] B3. Retire one editor tree per the consolidation tasks; every capability that
      stays moves into `app/` with a test. Measured 2026-12-15: the legacy tree is
      `crates/app/src/shell` (34,675 lines over 27 files), still launched from
      `crates/app/src/main.rs`; the new tree is `app/`.

## Phase C - CS6 parity

- [ ] C1. Shell rows that are not platform-bound: dock structure, saved-commands
      manager, inside-a-slice editing, scripting, CSS Properties editing.
- [ ] C2. App rows: editable CSS Properties, CS6 dock structure.
- [ ] C3. Formats: AVIF and HEIC only with approved codec dependencies (policy gate);
      FORMAT-AI stays proprietary.

The shortcut editor was completed in `app/` this session (model, dispatcher, UI,
persistence, round trip). The shell row remains open until the consolidation decides
whether the shell keeps its keymap.

## Phase D - Quality gates and standards

- [ ] D1. Strict lints in tiers: enable clippy `cargo`, then `pedantic`, then selected
      `nursery` groups, with a bounded allowlist that shrinks every release.
      Measured 2026-12-14 on `app/`: `clippy::pedantic` reports 1598 warnings, about
      70% of them cast lints (`cast_possible_truncation`, `cast_sign_loss`,
      `cast_precision_loss`, `cast_possible_wrap`). Tier 1 therefore allows the cast
      group and fixes the rest in batches; each batch lowers the allowlist.
- [ ] D2. Coverage: the enforced gate is 80% lines / 77% funcs (ratcheted to
      80.5 in this branch). Measured 2026-12-14: lines 80.7%, functions 76.7%.
      The largest uncovered surfaces are tooling and the legacy shell, not the
      new editor: xtask/src/corpus.rs (25%), xtask/src/dist.rs (48%),
      app/src/shell/panels_web.rs (21%), app/src/shell/mod.rs (56%, 1320 lines
      missed), app/src/shell/chrome.rs (60%). Conclusion: the way to raise
      coverage on the product is to finish the two-tree consolidation and delete
      the duplicated shell, not to add tests for code that is being retired.
      Raise the ratchet (80.5 -> 85 -> 90 -> 95 -> 99) only as each measurement
      supports it.
- [ ] D3. WCAG 2.2 AA audit of the web surfaces: keyboard access, focus order, names
      and roles, contrast, reduced motion, zoom. Record findings and fixes.
- [ ] D4. Aegis: keep the baseline reconciled and the scan in the gate; never bless
      wholesale.
- [ ] D5. E2E: run the GitForge Actions workflows locally where the tool exists, and
      keep `xtask ci` as the local equivalent. `gitforge check --fast` runs here and
      formats clean, but its clippy/test steps call cargo directly, and this host
      refuses workspace-wide cargo outside the managed build queue (exit 75), so
      they cannot complete here by policy; `xtask ci` is the supported equivalent
      and is green. GitForge pipelines themselves need a server.

## Phase E - Release

- [ ] E1. Owner-gated release: version bump, release notes, GitHub release and Pages
      deploy. Agents never bump versions or publish on their own.

## Immediate next steps

1. A1: unblock or document the two dock panels.
2. A2: finish the panel undo audit.
3. D1: prototype the lint tier on the app crate and record the allowlist size.
4. D2: measure per-crate coverage and pick the first crate to raise.
5. B1: scope the command registry against the existing dispatch.

## Working rules

- No placeholders, stubs, simulated data or narrowed tests. Planning documents are the
  only place for sketches.
- Every change is verified with the cheapest gate that covers it, then the full
  `xtask ci` at the end of a batch.
- Commit and push at the start and end of each work batch.
