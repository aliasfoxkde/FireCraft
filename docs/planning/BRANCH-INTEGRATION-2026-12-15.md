# Branch integration: `climb/full-feature-audit-2026-12-12` into `main`

Status on 2026-12-15: **blocked on a large manual merge**. This document records
the measured state so the integration starts from evidence.

## Measured

- `gh pr view 250` reports `"mergeable":"CONFLICTING"` (state OPEN).
- `git fetch origin main` then `git rev-list --count`:
  - main has **15** commits the branch lacks; the branch has **281** main lacks.
- `git merge origin/main` produces **101** conflicted paths, **84** of them under
  `app/` (for example `UU app/src/app.rs` with 116 conflict hunks), plus
  `Cargo.toml`, both `Cargo.lock`s, `packaging/deb/control`, `web/Cargo.toml`,
  `web/version.json`, `xtask/Cargo.toml`, the Aegis baseline and 6 docs.
- Cherry-picking main's commits one by one does not avoid this: the first
  architecture commit (b45c9751, #244 "consolidate editor trees") already
  conflicts as add/add on whole modules (`app/src/api_server.rs`,
  `app/src/doc/*.rs`, `app/src/harness_tests/*.rs`, ...).

## Why it is large

Both lines restructured the same tree independently:

- main reached **v0.4.3**: it consolidated the editor trees (#244), polished
  the CS6 UI and decoupled F11/Tab fullscreen (#252), expanded the Filters menu
  to the full CS6 categories, rustfmt-ed the standalone app crate, and bumped
  dependencies.
- this branch made 281 commits of its own on top of an older base: the
  god-struct partition, the command-registry convergence, the a11y batches, the
  document-model mapping, and the adapter fixes.

The conflicts are therefore semantic as well as stylistic: taking one side
wholesale would either drop main's features or undo this branch's architecture.

Dependencies add a second dimension: main is on **eframe/egui 0.38** (the app
crate was migrated and released with it), this branch is on **0.37**. The app
code on each side is written against its own version, so the merge must also
decide the target version and migrate the other side's code - a major-version
UI migration on top of the structural merge.

## Chosen strategy (2026-12-15): port forward, do not resolve the merge

Attempting the merge showed the conflicts are two divergent restructurings plus
a UI dependency split (egui 0.37 here, 0.38 on main), so a big-bang resolution
is both risky and hard to review. Instead the branch's changes are being
re-applied onto `main` one verified commit at a time on
`integrate/hill-climb-onto-main` (PR #260): each port is cherry-picked,
adapted to main's models, gated with the app test suite, and pushed. The
hill-climb PR stays open as the record of the original work.

Ported so far (PR #260, each commit gated with the app test suite):
the adapter fidelity fixes (shared layers, rect primitive, gradient, bitmap
tiles, symbols, instance scale, schema versioning); `#![deny(missing_docs)]`
in every library crate; the accessibility naming of the hand-drawn controls;
configurable grid subdivisions and the palette's grid colour; the
saved-command fixes; multi-selection CSS; and command-registry dispatch for
the View/Edit/Modify rows and shortcut verbs whose registry arms are exact
equivalents. Still to port: the god-struct partition and the remaining
harness tests, both of which are app-internal and would be redone against
main's flat structure rather than replayed.

## Approach for the integration session (if the merge is ever needed)

1. **Establish the canonical structure first.** Compare `app/src` layouts on
   both sides (main moved/renamed modules; this branch split `doc/mod.rs` into
   submodules). Decide per directory which layout wins, and record it.
2. **Merge, do not rebase**: `git merge origin/main` keeps both histories and
   the PR's merge-base advances.
3. **Resolve add/add files by ownership**: files only one side changed take
   that side; files both changed are hand-merged hunk by hunk (the branch's
  state groups and registry work against main's UI changes).
4. **Take main's version stamps** (`web/Cargo.toml`, `web/version.json`,
   `xtask/Cargo.toml`, `packaging/deb/control`, both `Cargo.lock`s): the stamp
   gate requires all 17 manifests to agree, and main released 0.4.3.
5. **Never resolve by dropping a feature**: after the merge, check that main's
   #252 and filter-menu work and this branch's partition and registry work are
   both present.
6. **Gate it**: `cargo run -p xtask -- ci` must be green, then push.

## Suggested order of work

- Files: version/stamp files, then `crates/*` (few conflicts), then `docs/*`,
  then `app/` module by module (doc, panels, app, layout, formats), then
  `app.rs` and its tests last.

## What is already known to be safe

- The 6 docs conflicts are planning documents both sides edited; the merge
  keeps both texts.
- `.aegis-baseline.tsv` is generated: re-bless after the merge and review the
  diff (never bless wholesale).
