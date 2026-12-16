# FireCraft session-recovery snapshot

Refreshed: 2026-11-03 ~20:05. Recovery scratch, never committed. Refresh by
writing `session-snapshot.md.tmp` then `mv` over this file.

## Current front (2026-11-03)

- 19.6 burn-down: batches 6–9 landed. 111 → 79 inert of 289.
  - `72aa1d7` batches 6+7 (View + Text, 85)
  - `a8c86af` batch 8 (Attach to Path, 83; vertical-align rows evidence-gated)
  - `466ab7f` docs/TASKS.md + docs/tasks/ scaffold (+ docs/history/)
  - `5feca40` batch 9 (Free Transform/Distort modes + Split + Remove
    Transformations, 79)
  - aegis baseline regen commit in flight (line shifts; all FPs, 519 ids stable)
- Full gate #3 running in background (`/var/tmp/xtask-ci3.log`), includes the
  baseline commit.
- Next 19.6 batch: File family + remaining Modify rows (Group as Mask needs a
  new engine verb; Repeat Filter needs last-filter tracking; fill-edge rows
  have no wire node).
- Then: task #18 ship v0.2.5 — gated on #23 (asset breadth: dmg/AppImage/
  Flatpak/win installer per photocraft v0.20.1) and web deploy (user noted
  firecraft-web.pages.dev is ~7h stale).
- Also queued: #26 atomic plan expansion + Phase 22 modernization backlog;
  #25 responsive/adaptive audit; #22 screenshot audit; #21 kittest gates.

## Gotchas hit this session

- Aegis baseline is line-keyed: any menus.rs/docs edit shifts lines and fails
  the gate — regenerate from a fresh scan, don't hand-edit.
- Affine is kurbo's: `inverse()` + `as_coeffs()` (not rows/invert).
- Hook blocks: python3 -c inline, .md writes outside docs/, writes outside
  repo. `cargo test --workspace` is hook-denied.
- Census: `cargo test -p app inert_count_never_rises -- --nocapture` prints
  the count; `inert_worklist` prints the rows.
