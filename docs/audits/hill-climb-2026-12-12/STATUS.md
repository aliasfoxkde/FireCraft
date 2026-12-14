# Hill-Climb Ledger

Goal: every feature/tool/widget working, audited, fixed, polished; strict lints.
Trunk: `plan/two-tree-editor-consolidation-2026-12` (local; reconciled with
`origin/main` in `746b7cd` after the upstream plan branch was deleted).

## Gates (latest verified)

- App suite: 404 unit + 12 CLI + 4 hygiene + 10 MCP passing, 1 ignored.
- `cargo clippy --all-targets -- -D warnings`: clean (app crate).
- `cargo clippy --workspace --all-targets --offline -- -D warnings`: clean (root).
- `cargo fmt --check`: clean (app crate and root workspace).

## Verified fixes (high level)

Web/WASM: builds and runs locally; PWA manifest/service worker shipped; wasm
clock panics fixed (API token default, file-browser modified time); bundle
regenerated each time.
Canvas: CW/CCW/180 quarter turns rotate content; rotate-canvas operates on every
layer in one undo; gradient handles move tool-created gradient axes; skew added.
Text: text-on-path (rotated per-glyph meshes, attach/detach, SVG textPath
export), Text > Align and Underline rows, underline/alignment undo.
Filters: Levels and Curves live effects with shared preview/export math,
Properties controls, MCP catalog ids.
Groups: mask groups (offscreen composite, top object as alpha mask, Modify >
Group as Mask, Properties toggle).
Layers: CS6 columns/header/thumbnails, disclosure, inline rename, Alt reorder,
pointer drag-reorder, drag-to-nest, sublayers with reparenting on delete/move,
State selector.
Intelligence: memory and MCP server lists with remove, entropy-backed token
regen, API port/token staged behind Apply, header wrapping.
API: no token leak at /docs, constant-time compare, no shared default secret.
Windows: native File > Open dialog (UNC/network paths), never opened in tests.
Build: per-commit patch stamp `v0.3.19.N` in About; release-tests.
Cleanup: local branches consolidated, deleted SHAs recorded below.

## Open / blocked

- Tools-palette ordering: further changes need an owner decision (curated CS6
  doc vs screenshot transcription); the screenshot-driven reorders done so far
  are committed.
- Two-tree frontend duplication: consolidation is owner-gated (AGENTS.md).
- Trunk push and remote branch deletion: awaiting authorization.
- Text-on-path vector export covers SVG textPath; HTML export inherits it.
- Mask preview is rasterized at document resolution (soft when zoomed), mask
  uses the top child's alpha (not luminance).
- Remaining parity: Layers/Styles/Align visual details, popup spacing beyond the
  normalized constants.

## Deleted branches (recover from the reflog)

audit/maintainability 03bc488, audit/parity-hardening bdabc54,
experiment/10x 7223b05, fix/release-pipeline ebee172, perf/cow-pixels 16c0614,
work/v1-fit-finish ec011a2, fix/startup-tab-restore 7362994,
fix/ui-menus-taste c13cf36.
Kept: audit/handoff-2026-12-10 (worktree, unmerged docs + user edit).
