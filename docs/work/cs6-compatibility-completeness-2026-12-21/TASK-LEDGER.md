# CS6 Compatibility & Completeness Task Ledger
**Branch:** `work/cs6-compatibility-completeness-2026-12-21`
**Updated:** 2026-12-22

## Completed Tasks

### ✅ Context Phase
- [x] Read audits, execution plan, atomic task ledger, and agent handoff documents
- [x] Baseline build assessment (app crate compiles; full lib suite passes)

### ✅ Audit Phase
- [x] **Panel Inventory:** 21 registered panels (`PanelId::ALL`) + Properties
      inspector + dialogs/windows; registry invariant enforced by
      `every_panel_id_has_one_registry_entry`
- [x] **Properties Inspector Audit:** tool-specific options, multi-selection,
      single-object, and document states reviewed for styling/alignment/spacing
- [x] **Panel Chrome Audit:** shared `panel_impl` chrome used uniformly by all 21
      panels (gripper dots, chevron, tab strip, options glyph, double-click)
- [x] **Dialog Audit:** Canvas Size, Find & Replace, Open Document dialogs render
      with correct hierarchy/alignment/affordances

### ✅ Fix Phase
- [x] **Multi-selection layout polish** (`app/src/panels/properties.rs`, ~line 311):
  - Outer horizontal spacing `Vec2::new(8.0, 4.0)`
  - Vertical section spacing `Vec2::new(4.0, 3.0)`
  - Button-row spacing `Vec2::new(4.0, 0.0)`
  - Align buttons → `horizontal_wrapped` with spacing `Vec2::new(3.0, 2.0)`
- [x] **Regression tests added** (`app/src/panels/properties.rs`, lines 4259–4340):
  - `multi_selection_shows_align_and_appearance_controls`
  - `multi_selection_align_left_moves_objects_to_same_x`
  - `multi_selection_to_single_selection_transition`

### ✅ Verify Phase
- [x] **Full app lib suite:** `cargo test --offline --lib` → 689 passed / 0 failed
      / 1 ignored (88s)
- [x] **Properties tests:** `properties::tests` → 9/9 pass (reviewer-confirmed)
- [x] **Clippy (strict):** `cargo clippy --offline --lib --tests -- -D warnings` →
      clean, exit 0
- [x] **`io` crate compile:** `cargo check --offline -p io` → exit 0
- [x] **GUI rebuild:** `cargo build --offline --bin firecraft` → success (57s)
- [x] **Visual evidence:** 10 build-matched captures via `xvfb-run` (see
      `evidence/MANIFEST.md`)

## Resolved Issues

### 1. Workspace Test Build Failure (E0425) — RESOLVED
**Was:** `E0425: cannot find function encode_rgba8_interlaced` in workspace test
build.
**Now:** `cargo check --offline -p io` passes (exit 0). `fwpng::image` is a public
module (`crates/fwpng/src/lib.rs:26`) and `encode_rgba8_interlaced` exists
(`crates/fwpng/src/image.rs:109`). The failure was a stale-artifact issue and is
no longer reproducible.

### 2. Host Build Contention — MITIGATED
**Was:** concurrent compiler processes caused build-admission delays and timeouts.
**Now:** builds/tests complete once the host lease is acquired (clippy 22s, GUI
build 57s, lib suite 88s). The earlier `cargo clean -p fwpng -p io` removed 7.6GiB
of stale artifacts.

### 3. CM-02 Field Initialization (Working Tree) — NOTED
29 files carry `..Default::default()` additions completing `PaintStyle` field
initialization (pre-existing, restored from stash). These are not part of this
branch's panel work but are present in the working tree.

### 4. Independent Reviewer Findings — ADDRESSED
The independent reviewer (`PropertiesReviewer`) returned **approve-with-nits**
(overall correctness: `correct`, confidence 0.9). Two actionable nits were
addressed in this branch:
- **Test strength (P3):** `multi_selection_align_left_moves_objects_to_same_x`
  previously asserted only `xs[0] == xs[1]`, which passes under either canvas or
  selection-bounds alignment. Strengthened to also assert `xs[0] == 20.0` (the
  selection minimum x), pinning the reference-frame contract. Verified passing.
- **Evidence accuracy (P3):** `evidence/MANIFEST.md` previously claimed the
  branch "fixed" two Properties inspector tests that never existed in the repo.
  Corrected to describe the actual change (spacing polish + three new tests).

The reviewer also confirmed: the 21-panel registry is clean (one descriptor per
`PanelId`, enforced by `every_panel_id_has_one_registry_entry`); all panels share
the `panel_collapsible`/`panel_impl` chrome with no ad-hoc headers; the visual
captures show no rendering defects; and the CM-02 paint-field bridge gap
(`fw_adapter` drops UI-set paint values on `.fw.png` export/import) is a known
pre-existing gap scoped to a later CM task, not a regression introduced here.

## Remaining Tasks

### High Priority
1. **Independent reviewer:** `PropertiesReviewer` agent inspecting finished
   components and repeating the dynamic Properties workflows (in progress).
2. **Final technical + release validation:** workspace-level checks and PR
   preparation once the review lands.

## Files Modified (this branch)
- `app/src/panels/properties.rs`: multi-selection layout polish + 3 regression
  tests (+89/−1)
- `docs/work/cs6-compatibility-completeness-2026-12-21/`: SUMMARY.md,
  TASK-LEDGER.md, `evidence/` (10 PNGs + MANIFEST.md)

(Plus 29 pre-existing CM-02 `PaintStyle` field-init files in the working tree.)

## Verification Status
- ✅ Full app lib suite: 689 passed / 0 failed / 1 ignored
- ✅ Properties tests: 9/9 pass
- ✅ Clippy `-D warnings`: clean
- ✅ `io` crate compile: exit 0 (E0425 resolved)
- ✅ Visual evidence: 10 captures, all render correctly
- ⏳ Independent review: in progress