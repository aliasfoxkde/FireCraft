# Handoff - Request Ledger and Open Work

Date: 2026-12-13
Trunk: `plan/two-tree-editor-consolidation-2026-12` (local branch, not pushed)
HEAD at writing: `4536cdb`
Repo: `C:\Repos\FireCraft`
Working tools: `C:\Users\mkinney\Documents\Default Project\audit_tools`

Purpose: hand this to another model or engineer so it can continue the
hill-climb without repeating completed work or trusting stale claims.

Note on sources: the pre-checkpoint part of the conversation is only available
as a summary; the ledger below recovers requests from that summary, the recent
thread, and the committed audit set in `docs/audits/hill-climb-2026-12-12/`
(00-11 + STATUS). Items marked **[reconstructed]** come from the summary/audit
rather than a verbatim quote.

---

## 1. Verified facts about the system

- The web editor is built from `app/` by `scripts/build-web.ps1`
  (`cargo build --release --target wasm32-unknown-unknown`, then wasm-bindgen
  into `app/dist/wasm` and `app/dist/wasm2`).
- Ports 8765/8766/8767 are `python -m http.server` instances serving
  `app/dist/wasm` / `app/dist/wasm2`. The served `firecraft_bg.wasm` was proven
  byte-identical (SHA-256) to the locally built bundle, so there is exactly one
  implementation being served.
- The GUI renders from `app/src`. Proven two ways:
  - OCR of the live File menu matches the edited `app/src/menus.rs` rows exactly.
  - A controlled swap of the Open/Save toolbar buttons (`4536cdb`) was read back
    from a screenshot by the vision model as `New, Save, Open, Import, ...`, and
    the owner confirmed seeing it.
- A local vision endpoint is reachable at
  `http://192.168.0.203:8082/v1/models`, model id `Turbo`
  (Qwen4-35B-A3B). It is slow and has timed out once; crop/upscale the image and
  retry before concluding it is unavailable. Helper:
  `audit_tools/vision_probe.py IMAGE "PROMPT"`.
- OCR helper: `audit_tools/ocr.py IMAGE` (Windows.Media.Ocr via winocr).
- Browser automation limits: `browser.hover`/`click` need DOM refs; the egui
  canvas exposes no per-widget refs (the accessibility tree contains only the
  canvas). Synthetic pointer events dispatched from `evaluate` are ignored.
  Real key presses (`browser.press`, e.g. `Alt+f`) work.

## 2. Gate status

- App suite: **406 unit + 12 CLI + 4 hygiene + 10 MCP** passing, 1 ignored.
- `cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings`: clean.
- `cargo fmt --manifest-path app/Cargo.toml -- --check`: clean.
- Root workspace clippy/fmt: clean as of the last recorded run (re-run to confirm).

---

## 3. Request ledger

Status legend: DONE / PARTIAL / NOT DONE / BLOCKED (needs owner input).

### Standing objective

| id | Request | Status | Evidence / gap |
|---|---|---|---|
| A1 | Hill-climb until every feature, tool and widget works; fully audited, fixed, cleaned, polished for production and reliability. | PARTIAL | 132+ commits on top of `4bce3c3`; many verified fixes (see STATUS). Remaining parity and polish items below. |
| A2 | Match the Fireworks CS6 reference where it is clear; more features are fine but do not deviate just to be different. | PARTIAL | Shell, menus, panels, tools largely present. File menu aligned to CS6 (`9987e3f`). Nine other menus still to align. |
| A3 | Strictest linting: no `unsafe`, no `unwrap/expect/panic` in non-test code, never break `wasm32-unknown-unknown`. | DONE with one exception | Clippy `-D warnings`; hygiene tests. **Exception:** `app/src/shell_windows.rs` allows `unsafe_code` for COM (ADR-0002). The owner rule said "no unsafe" - needs an owner ruling. |
| A4 | Every fix includes a regression test; no rubber-stamping. | MOSTLY | Most commits carry tests; some style/UI commits cannot (documented). |
| A5 | Web-deploy and verify the WASM build. | DONE | `scripts/build-web.ps1`; served bundle verified by hash and content strings. |
| A6 | Test API/MCP support. | DONE | MCP live-tested over stdio (7 tools, 1 resource); API unit-tested and hardened. Known defects listed in `04-files-formats-mcp-api.md` (MCP double-wrapped `info` payload, hand-rolled JSON scanner, unrestricted MCP file/command access). |
| A7 | Consolidate branches. | PARTIAL | 8 merged local branches deleted (SHAs in STATUS). Trunk is unpushed and remote branches are untouched - **BLOCKED on owner authorization**. |
| A8 | Decide the tools-ordering source (screenshot transcription vs curated CS6 doc). | BLOCKED | Owner decision. The screenshot-driven reorders done so far are committed. |
| A9 | Layers/Align/Styles visual details, popup spacing, multi-contour offset output. | PARTIAL | Offset keeps the largest loop (`fd31acc`), planar split (`61ea61c`), square style swatches (`f7c00c8`). Remaining details open. |
| A10 | Two-tree frontend consolidation (`app/` vs `crates/app`, `web/`). | BLOCKED | Owner-gated (AGENTS.md). |

### GUI requests in this thread

| id | Request | Status | Evidence / gap |
|---|---|---|---|
| B1 | Replace the Application Bridge folder icon. | DONE | `a8f4f0d` - now the exchange icon. |
| B2 | Add a Support Ticket button left of Application Bridge; record OS/build metadata, use a ticket template, allow a screenshot. | DONE | `9987e3f` - `?` button opens a form (Summary/Steps/Expected/Actual), copies a markdown ticket with OS, build and window size; screenshot is a checklist item. |
| B3 | Main Toolbar order is wrong; flip Open and Save as a render check. | DONE | `4536cdb`; owner confirmed the visible swap. **Note:** current order is `New, Save, Open` - inverted vs CS6 (`New, Open, Save`). Restore CS6 order after the experiment. |
| B4 | Menus are incorrect (all of them). | PARTIAL | File aligned and verified live (`9987e3f`). Edit, View, Select, Modify, Text, Commands, Filters, Window, Help still pending. |
| B5 | Widgets look bad - styling is incorrect. | PARTIAL | Panel tab labels now measured and elided with an ellipsis (`6029580`); swatch cells can no longer exceed the panel width (gated after this draft). Remaining audit items: 10-16 px hit targets, nested scroll areas, overlapping fill/stroke wells, mixed emoji/vector icons (`03-panels-widgets-dialogs.md`). |
| B6 | Left tools and Main Toolbar are incorrect. | PARTIAL | Toolbar experiment done. Palette is grouped in CS6 categories but CS6's two-column layout is not implemented, and the per-category order awaits A8. |
| B7 | "Get the GUI correct... dig deeper, first principles, track down and confirm the issue." | PARTIAL | Root cause established: a stale served bundle plus mostly non-visual changes - not a wrong code location. Bundle now rebuilt and verified. |
| B8 | Audit the thread and produce a task-list document for handoff. | DONE | This document. |

### Recovered from the audit set (owner-reported or audit findings)

Statuses from `STATUS.md` are marked "per ledger" - re-verify before trusting them.

| id | Item | Status |
|---|---|---|
| C1 | Non-square object shows a 4-point square bounding box under Subselect; it should be an editable polygon. | FIXED per ledger (Subselect shows editable anchors on auto shapes, `f42dae0`-era). |
| C2 | Dragging the tools widget to unsnap loses the grab/focus. | OPEN - proposed fix in `00-CONSOLIDATED-AUDIT.md` section 5 (persistent drag state keyed by panel id, commit zone on release). |
| C3 | Welcome-screen preset overwrites the open canvas; should open a new tab. | FIXED - `load_demo_showcase_preserving_work`, regression test `demo_and_blank_canvas_preserve_existing_work_by_opening_a_new_tab`. |
| C4 | Canvas rotation must rotate content, not just swap dimensions. | FIXED per ledger (CW/CCW/180 quarter turns rotate content). |
| C5 | `Ctrl+D` contradiction (Deselect advertises it, but it duplicates). | OPEN per audit - verify. |
| C6 | 12+ advertised accelerators not wired; submenus unreachable by keyboard. | OPEN per audit (01-menus-commands.md). |
| C7 | Text > Convert Text to Path is an enabled no-op. | Check - text-to-path was added later for text-on-path; verify this row. |
| C8 | Select commands act on objects instead of the marquee; selection lacks subtract/intersect, feather, save/restore, select-behind. | PARTIAL - Save/Restore added (`Select > Save Selection`); rest per audit. |
| C9 | Text size/font/bold/italic mutate without undo and only affect one object. | OPEN per audit - verify. |
| C10 | Duplicate menu rows (MCP console x3, Canvas Size x2, Welcome x2, Copy CSS x2, full screen x2, Trim/Fit identical). | OPEN per audit - verify. |
| C11 | Canvas Size "Cancel" applies DPI immediately; Page Setup/HTML Setup/Export HTML edit live state; Enter triggers the wrong button. | OPEN per audit. |
| C12 | Page/state/style/corner-radius/URL edits bypass undo; color/gradient drags create dozens of undo entries. | OPEN per audit. |
| C13 | Path panel buttons map to the same or wrong actions; Color Mixers tab duplicates Selector. | OPEN per audit. |
| C14 | Save All swallows write errors; plain PNG save silently flattens layers; SVG export drops slices/hotspots/symbols/effects. | OPEN per audit. |
| C15 | API hardening: default token, token leak on `/docs`, predictable regeneration, non-constant-time compare. | FIXED per ledger (no shared default secret, constant-time compare, no leak). |
| C16 | MCP `firecraft.info` returns a nested JSON-RPC envelope; fragile JSON scanner. | OPEN - verify in `app/src/mcp.rs`. |
| C17 | Mask preview soft when zoomed; mask used top child's alpha, not luminance. | FIXED - screen-resolution preview (`9b6a03f`), text/effect scaling (`a07ca42`); luminance option (`4146db5`). |
| C18 | Debug binary uses the console subsystem (terminal attached to the GUI in debug). | OPEN - proposed fix in the consolidated audit section 1. |
| C19 | Tools palette missing Smudge, Freeform/Knife placement; needs CS6 two-column grouping. | PARTIAL - Smudge added; two-column layout open. |

---

## 4. Decisions needed from the owner

1. Tools-ordering source of truth: screenshot transcription or the curated CS6 doc (blocking palette work).
2. Two-tree consolidation: whether `app/` and `crates/app`/`web/` should merge, and which is canonical.
3. Push the trunk to the remote and delete merged remote branches?
4. `unsafe` ruling: keep the single COM exception in `shell_windows.rs` or forbid it entirely?
5. Toolbar final order: CS6 (`New, Open, Save`) vs the current experiment (`New, Save, Open`).
6. Styling direction: keep the dark theme and densify, or match the light CS6 Classic look in the reference screenshots?

---

## 5. Verification recipes

```powershell
# Gate
cargo test --manifest-path app/Cargo.toml
cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path app/Cargo.toml -- --check

# Web rebuild (4-5 min) and refresh both served bundles
$env:WASM_BINDGEN='...\audit_tools\wasm-bindgen-0.2.130-x86_64-pc-windows-msvc\wasm-bindgen.exe'
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-web.ps1

# Prove the served bundle is the one you built
# (hash the served wasm against app\dist\wasm\firecraft_bg.wasm)

# Prove a string made it into the served app
# download http://127.0.0.1:8766/firecraft_bg.wasm and search its bytes

# Read the rendered UI (the only reliable "eyes")
uv run --with winocr --with pillow python ocr.py screenshot.jpeg
uv run python vision_probe.py screenshot.jpeg "prompt"
```

CS6 ground truth: `assets/screenshots/Fireworks-Menu-*.jpg` (untracked local
files), `reference/picture-1.jpg`, and the notes in
`docs/audits/hill-climb-2026-12-12/08-CS6-VISUAL-REFERENCE.md`.

---

## 6. Lessons / anti-patterns for the next model

- Always rebuild the web bundle before claiming a UI change is visible; the
  bundle goes stale after every commit.
- Prove the served WASM matches your build (hash or embedded strings); do not
  assume the port serves what you think it serves.
- Do not commit in the same shell command as the gate - a failing clippy was
  committed twice that way.
- Do not run reorder scripts on `tools.rs`; it was corrupted twice. Reorder by
  hand.
- Grep for an existing implementation before adding one (a duplicate
  `match_canvas_dimension` had to be reverted).
- Stage files by explicit diff review; two files were once left uncommitted.
- OCR cannot read icons; use the vision model for icon-level questions and
  retry it with a cropped image when it times out.
- The audit set is a snapshot: re-verify every "FIXED" claim against the code
  and the running app before relying on it.

---

## 7. Suggested next steps, in priority order

1. Align the remaining nine menus against the CS6 screenshots, using the File
   menu as the pattern (CS6 rows in order, unimplemented rows disabled, extras
   in a trailing block). Verify each with a live-menu OCR.
2. Restore the CS6 toolbar order (`New, Open, Save`) after the render check.
3. Tools palette: CS6 two-column layout after the ordering decision.
4. Widget/theme polish pass against the CS6 reference (hit targets, tab labels,
   scroll nesting, wells, icons).
5. P0 defects from the audit: Save All errors, `Ctrl+D`, dialog Cancel
   semantics, undo coverage.
6. Then the owner decisions (push, consolidation) and the P1/P2 list.

---

## 8. Update log (after the first draft)

- 2026-12-13: End-to-end render pipeline confirmed with the owner. The
  Open/Save toolbar swap (`4536cdb`) is visible on screen, and the vision model
  read the live toolbar as `New, Save, Open, Import, Export, ...`.
- `6029580`: panel tab labels are measured with the real font and elided with an
  ellipsis instead of clipping.
- Swatch grid: the cell size can no longer force the grid wider than the panel
  (min cell was 8 px with 21 columns, i.e. a 168 px floor that overflowed
  narrow docks).
- Vision endpoint (T5500, Qwen4-35B-A3B, id `Turbo`): reachable and correct on
  cropped images; full-window screenshots time out after 900 s. Always send
  crops. Helper: `audit_tools/vision_probe.py`.
- The Main Toolbar currently reads `New, Save, Open` from the render-check
  experiment - restore CS6's `New, Open, Save` once the owner signs off.

