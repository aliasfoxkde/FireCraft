//! Phosphor icon-font glyph mapping (retired).
//!
//! Icons render through the hand-drawn legacy line set in
//! `super::draw_legacy` (thin monochrome strokes, CS6 spirit). The filled
//! Phosphor glyphs that used to take precedence here read as heavy clipart
//! next to Fireworks' fine line work, so the mapping is gone; the bundled
//! font is still registered in `super::install_phosphor_font` for any text
//! glyphs that reference it.
