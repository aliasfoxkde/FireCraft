# Visual evidence: grouped rounded-rectangle resize

## Source

- Repository: FireCraft
- Branch: `fix/group-transform-reliability-2026-12-21`
- Fix commit: `d1872a1e` (rebased onto `main` `3a8a7d62`; the handoff's original
  `1396bbf8` was rebased without content change)
- Branch head at capture: `ab663b98aa62b839a53e0d2a80050273888030dd`
- Binary: `cargo build --offline --manifest-path app/Cargo.toml --bin firecraft`
  from this worktree (debug profile), built after the rebase.

## Capture

- Command (worktree root):

  ```sh
  FIRECRAFT_BIN=/nas/Temp/firecraft-target-cov/debug/firecraft \
    scripts/gui-shot.sh \
    docs/audits/visual/group-transform-resize-2026-12-21/group-resized.png \
    1280x800 -- --new --state group-transform
  ```

- Environment: Linux (Debian 13), isolated Xvfb display via `scripts/gui-shot.sh`,
  software rendering (`LIBGL_ALWAYS_SOFTWARE=1`), isolated `XDG_DATA_HOME` /
  `XDG_CONFIG_HOME`.
- Dimensions: 1280×800.
- The first attempt wrote a nonempty PNG but the app segfaulted during shutdown
  (Vulkan DRI3 warning under Xvfb), so the helper exited non-zero. One clean
  retry, per the handoff, captured successfully with no stale display owner.
- Image SHA-256: `841c9f0af2103569415834fce70e4484b13d9bcdccf86075632fb947b5add602`

## Review result (native size, 1280×800)

![Group resized](group-resized.png)

- [x] The selected group contains the hero rounded card and title: the Layers
  panel and status bar report `Group (2 objects)`; the `FireCraft` title renders
  inside the selection and the hero card bounds coincide with the selection
  outline (its amber stroke is covered by the cyan selection overlay at the same
  bounds; the card fill is visible as the lighter panel inside the outline).
- [x] The selection outline encloses the group rather than an unrelated object:
  the four feature cards below the hero are outside the outline.
- [x] The group is visibly scaled from the initial demo geometry: status bar
  reports `2061×483`, i.e. the demo hero card union (1792×420) scaled 1.15×.
- [x] The card and title remain separate and retain their relative placement:
  two objects in the group, title at the top of the card region.
- [~] Corner/edge resize handles and the rotation affordance: the left, top and
  bottom corner/edge squares and the circular rotation handle above the top edge
  are visible and correctly placed. The right-edge squares fall outside the
  1920px document because the capture state scales the group 1.15× anchored at
  the left edge (`set_selected_bounds(lo, lo + (hi - lo) * 1.15)`), so the canvas
  clips them at the document boundary. That is correct editor clipping, not a
  defect in the resize fix; the fix itself is covered by the new unit regressions.
- [x] No missing artwork or rendering errors; the only clipping is the
  document-boundary clip of the right-edge handles noted above.

Verdict: PASS for the resize fix (group scales as one selection, children keep
relative placement, outline encloses the group). The right-edge handles are
outside the document by capture geometry, not a source defect. No source changes
were made for the capture.