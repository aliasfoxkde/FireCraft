//! Small text-fitting helpers used by canvas overlays.

use super::*;

/// Shorten `text` with an ellipsis so it fits `max_w` at `font`. Used for slice URL tabs,
/// which otherwise paint a 400 px bar across the artwork.
pub(super) fn elide_to_width(
    painter: &egui::Painter,
    text: &str,
    font: &FontId,
    max_w: f32,
) -> String {
    let width = |s: &str| {
        painter
            .layout_no_wrap(s.to_string(), font.clone(), Color32::WHITE)
            .size()
            .x
    };
    if width(text) <= max_w {
        return text.to_string();
    }
    let mut chars: Vec<char> = text.chars().collect();
    while !chars.is_empty() {
        chars.pop();
        let candidate = format!("{}…", chars.iter().collect::<String>());
        if width(&candidate) <= max_w {
            return candidate;
        }
    }
    "…".to_string()
}
