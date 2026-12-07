# Completed in the 2026-11-25 GUI / architecture pass

- [x] Radial gradient clipping and outer-stop fill (was bleeding outside its object).
- [x] Slice URL tab moved below the slice and elided; no longer covers a button label.
- [x] Showcase fits the live canvas rect on first frame at any window size.
- [x] Multi-line text measurement by longest line and line count (`doc::text_width`, `Text` bounds).
- [x] `demo::showcase(w, h)` extracted from `app.rs` with four layout tests.
- [x] Properties inspector scrolls instead of clipping at the 118 px dock height.
- [x] Tool-rail hint wraps; Optimize Matte control no longer covers its label; CTA label centred.
- [x] `scripts/gui-shot.sh` + `--size WxH` for deterministic review captures.
