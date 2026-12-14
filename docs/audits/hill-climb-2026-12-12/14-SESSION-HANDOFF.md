# Session Handoff - Hill-Climb Close-Out

Date: 2026-12-13
Branch: `plan/two-tree-editor-consolidation-2026-12` (local; this session's close-out pushes it)
HEAD at handoff: `2c84721`
Repo: `C:\Repos\FireCraft`
Companion docs: `12-HANDOFF-TASKS.md` (request ledger), `00`-`11` audits, `STATUS.md`, `13-AUTONOMOUS-GOAL.md`

## 1. State of things

- 208 commits on top of `4bce3c3` (v0.3.19 prep).
- Gates green at the last code run: **450 unit + 12 CLI + 4 hygiene + 10 MCP** passing, 1 ignored;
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
- [x] Browser audit session 2026-12-13: live app audited at `127.0.0.1:8766`, paste/
      Subselect/menu/theme fixes above, served bundle re-verified by SHA-256 and
      browser screenshots of the corrected Edit/View menus (`2379499`-`423f209`)

## 3. Open tasks

- [x] Full toolbar order against CS6: legible crops of the running CS6 captured and
      matched (`cf53943`); owner-confirmed Save-before-Open retained.
- [x] Per-group tool order in the left palette: same CS6 crops resolved it (`ad7cf6e`).
- [x] Symbol instance rendering: canvas (rasterized definition, content-cached
      texture), raster export compositing, and SVG `<g>` expansion (`c7cd7aa`).
- [x] PSD import: flattened composite (raw + PackBits RLE, RGB/Gray/Bitmap/CMYK) (`605ddca`).
- [ ] C14 remaining: SVG slices/hotspots are intentional (HTML export owns them);
      PDF/AI/HEIC/AVIF/MP4/WebM import decoders (**feature-scale**, none ship; honest errors).
- [x] Paste duplication: FIXED `2379499` - one Ctrl+V surfaces as Key::V plus a delayed
      Paste event; the 100 ms gate missed it and pasted a second offset copy. One
      0.75 s gate now covers every dispatch path; harness regression test added.
- [x] Move revert: root cause was label-based undo coalescing (reverted `2c84721`);
      the served bundle lagged that fix - rebuilt and verified by SHA-256 + live
      browser audit 2026-12-13 (browser-audit session, see `12` update log).
- [x] Subselect: interior presses on smart shapes no longer convert + drag the nearest
      corner (outline-proximity gate), and multi-node drags move every selected node
      (`55fc1e0`, tests added).
- [x] Palette/color-picker panel clipping: group defaults now fit the tallest tab and
      nested scrolls are bounded to the group viewport (`5914c17`); at short window
      heights the dock scrolls as one clean column.
- [x] GUI look/feel pass (owner priority #1): sideways CS6 submenu flyouts, CS6
      main-toolbar segments + Print, CS6 tool-rail presentation (centered section
      labels, hold-to-open flyouts, square corners), stable panel heights, Styles
      context menu/vector icons, completed Filters (Noise/Sharpen/Find Edges/
      Convert to Alpha/Motion Blur), all permanently-dead menu rows implemented or
      removed, Demos renamed/expanded to Examples (`37a5d63`-`2ef545a` + follow-ups).
- [ ] Behavioral bug pass (next, per owner): reproduce and fix interaction bugs
      end-to-end in the served app with the `13-AUTONOMOUS-GOAL.md` loop.
- [ ] C6 remaining unwired advertised chords: `Ctrl+Alt+Shift+I/V/D` are wired now; left:
      `F12` on non-browser paths?, `Shift+F7` (needs a real spell checker), see `12` for the exact list.
- [ ] AI settings: runtime CORS diagnostic (blocked - the web build has no AI transport).
- [ ] Two-tree consolidation (`app/` vs `crates/app`, `web/`) - **BLOCKED** (owner-gated).
- [ ] Remote branch cleanup - **BLOCKED** (owner authorization for deleting merged remote branches).

## 4. Owner decisions outstanding

1. Final toolbar order if it differs from `New, Save, Open`.
2. Whether `Ctrl+D` should stay Deselect (CS6) or return to Duplicate.
3. Styling direction: RESOLVED 2026-12-13 - keep every modern feature (themes,
   Intelligence, extensions, Show All canvas, snap, MCP/API) and polish the CS6
   look/spirit around them; default theme is System Theme (smart, follows the OS
   and tracks flips live, `a5f160f`).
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
