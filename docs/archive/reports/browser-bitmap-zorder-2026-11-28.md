# Browser bitmap z-order workflow — 2026-11-28

## Candidate and environment

- FireCraft v0.3.10 candidate editor source: `636c0c648d8e5ee718403b1f82f7a867b409ddbd`;
  later branch commits only update docs and evidence.
- `firecraft_bg.wasm` SHA-256:
  `fa811548ce93ecbe2075582c80c369783ecbbeb237e21af02e006af00fd3c005`.
- Fedora, Chromium 154, Xvfb `:96`, SwiftShader, 1360×860; browser clipboard read/write granted
  to the local test origin. The test used the real repository `app/favicon.png` as the bitmap.

## Interaction and observation

1. Pasted the 128×128 PNG onto the canvas.
2. Created a five-point Star overlapping the bitmap.
3. Pressed Ctrl+ArrowDown. Layers moved the bitmap above the Star; the visible bitmap pixels
   covered the overlapping portion of the Star.
4. Pressed Ctrl+ArrowUp. Layers moved the Star above the bitmap again; the Star covered the same
   bitmap region. Both objects remained present and visually consistent. No JavaScript or console
   errors occurred.

This is one end-to-end z-order scenario. It does not establish all bitmap cache lifecycle behavior,
cross-document/page operations, duplicate, flatten, delete/add, undo/redo combinations, or native
Windows/macOS rendering. Those remain in task [37.6](../tasks/phase-37-tool-navigation.md), alongside the existing
renderer-level texture-identity regressions.

## Evidence

- [Objects overlapping before reorder](../testing/evidence/v0.3.10-candidate/z-order/overlap-before-reorder.png),
  SHA-256 `b96378a0893ca02dbc6878932511afe613c7d332d6ed154802797718e53dfa76`.
- [Bitmap brought to front](../testing/evidence/v0.3.10-candidate/z-order/bitmap-front.png), SHA-256
  `51a980da344065a10e84377021c0e567043b9b4f4762cdc4a7b55ab8acc118a5`.
- [Star brought to front](../testing/evidence/v0.3.10-candidate/z-order/star-front.png), SHA-256
  `78380faacfd0356b37185d33027abced6cf6876f23aeaa72207ce8de25388af2`.
