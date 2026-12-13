# Session Handoff - Hill-Climb Close-Out

Date: 2026-12-13
Branch: `plan/two-tree-editor-consolidation-2026-12` (local; this session's close-out pushes it)
HEAD at handoff: `2c84721`
Repo: `C:\Repos\FireCraft`
Companion docs: `12-HANDOFF-TASKS.md` (request ledger), `00`-`11` audits, `STATUS.md`, `13-AUTONOMOUS-GOAL.md`

## 1. State of things

- 208 commits on top of `4bce3c3` (v0.3.19 prep).
- Gates green at the last code run: **433 unit + 12 CLI + 4 hygiene + 10 MCP** passing, 1 ignored;
  `cargo clippy --all-targets -- -D warnings` clean; `cargo fmt --check` clean.
- Web bundle: `scripts/build-web.ps1` builds `app/` for `wasm32-unknown-unknown` and refreshes
  `app/dist/wasm` + `app/dist/wasm2`, served by `python -m http.server` on ports 8765/8766/8767.
  The served WASM was verified by SHA-256 against the dist plus embedded marker strings; the last
  verified hash was `2EDEA538...62B`. **Rebuild before demoing** - the bundle is always behind the
  newest commits.
- The debug GUI is console-free (`firecraft.exe` PE subsystem 2); the CLI/MCP console binary is
  `firecraft-cli.exe` (subsystem 3). Library target: `app/src/lib.rs`.
- Untouched in the working tree: the owner's edit to
  `docs/archive/planning/release-compaign/Planning.md` and the untracked
  `assets/screenshots/` (CS6 reference images).

## 2. What was completed this session (checklist)

- [x] Web/WASM release build pipeline, PWA manifest + network-first service worker
- [x] WASM clock panics; build stamp made monotonic (commit count, not tag distance)
- [x] Canvas rotation (CW/CCW/180 rotate content), gradient handles, skew
- [x] Mask groups: screen-resolution preview, text/effect scaling, invert + luminance
- [x] Text-on-path (attach/detach, per-glyph layout, SVG textPath)
- [x] Levels and Curves live filters
- [x] Layers tree: CS6 columns, rename, drag-reorder, drag-to-nest, sublayers, State selector
- [x] Planar offset cleanup, largest-loop retention
- [x] All ten menus aligned to the CS6 structure (File, Edit, View, Select, Modify, Text,
      Commands, Filters, Window, Help)
- [x] Toolbar Open/Save order per the owner's CS6 screenshots
- [x] Right-click menus on Layers, Pages and States rows; States delete + trash button
- [x] Animation loop modes honored (Play Once stops, Ping-Pong reverses)
- [x] Undo: page add/delete/duplicate (full-page snapshots), state delay, object rename,
      special-glyph append, Properties opacity/roundness/polygon edits
- [x] Undo regression reverted (`2c84721`): label-based drag coalescing merged separate gestures
- [x] MCP: serde_json JSON-RPC parsing (hand-rolled scanner removed)
- [x] AI: model discovery + cache, provider-aware OpenAI/Anthropic requests and replies,
      provider chips, style override, persisted endpoint settings, mixed-content warning
- [x] SVG export: drop-shadow filters, embedded bitmap pixels
- [x] Path panel: Hard Edge only removes feather, disabled no-op Anti-Alias, real tangent-arc fillet
- [x] Support-ticket button with template + environment block
- [x] Application Bridge icon (exchange, not folder)
- [x] Console-free GUI split (C18) verified from PE headers
- [x] Screenshot capture mode used to actually view the rendered UI (`--screenshot`, `--state`, `--tab`)

## 3. Open tasks

- [ ] Full toolbar order against CS6 - **BLOCKED**: the CS6 toolbar reference is a vision
      transcription; needs a readable reference.
- [ ] Per-group tool order in the left palette - **BLOCKED**: same unreadable reference
      (the ~40 px CS6 tool rail yields contradictory transcriptions).
- [ ] C14 export gaps: SVG slices/hotspots (intentional? the HTML export owns them), symbol
      instance rendering (placeholders everywhere), PDF/PSD/AI/HEIC/AVIF import decoders.
- [ ] Paste duplication: paste can create two items instead of one.
- [ ] Move revert: a moved object can snap back to an older position on click/undo - the
      coalescing cause was reverted; re-test to confirm it is gone.
- [ ] C6 remaining unwired advertised chords: `Ctrl+Alt+Shift+I/V/D` are wired now; left:
      `F12` on non-browser paths?, `Shift+F7` (needs a real spell checker), see `12` for the exact list.
- [ ] AI settings: runtime CORS diagnostic (blocked - the web build has no AI transport).
- [ ] Two-tree consolidation (`app/` vs `crates/app`, `web/`) - **BLOCKED** (owner-gated).
- [ ] Remote branch cleanup - **BLOCKED** (owner authorization for deleting merged remote branches).

## 4. Owner decisions outstanding

1. Final toolbar order if it differs from `New, Save, Open`.
2. Whether `Ctrl+D` should stay Deselect (CS6) or return to Duplicate.
3. Styling direction: keep the dark theme and densify, or match the light CS6 look.
4. Two-tree consolidation and remote branch deletion.

## 5. How to continue

```powershell
# gate
cargo test --manifest-path app/Cargo.toml
cargo clippy --manifest-path app/Cargo.toml --all-targets -- -D warnings
cargo fmt --manifest-path app/Cargo.toml -- --check

# rebuild the web bundle (4-6 min)
$env:WASM_BINDGEN='...\audit_tools\wasm-bindgen-0.2.130-x86_64-pc-windows-msvc\wasm-bindgen.exe'
powershell -NoProfile -ExecutionPolicy Bypass -File scripts\build-web.ps1

# verify the served bundle (hash + marker strings), then hard-refresh http://127.0.0.1:8766/

# actually look at the UI
app\target\debug\firecraft.exe --screenshot out.png --state menu|flyout|find-replace|tools-floating|file-dialog --tab 0
# then read out.png with an image-capable reader
```

## 6. Lessons for the next agent

- Rebuild the web bundle before claiming a UI change is visible; verify the served WASM hash.
- Never commit in the same shell command as the gate.
- Do not run reorder scripts over `tools.rs`.
- Grep before adding an implementation.
- Undo coalescing must be gesture-scoped, never label-scoped.
- The CS6 screenshot assets are ground truth, but their filenames are unreliable - two of them
  are duplicates of other menus; verify by OCR content.
- Vision endpoint: `http://192.168.0.203:8082/v1/models` (`Turbo` = Qwen4-35B-A3B); it handles
  crops, not full-window screenshots.
