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

/// Lay out canvas text, wrapping cleanly at `wrap_width * zoom` when a text box
/// width is set, or laying out on explicit newlines otherwise.
pub(super) fn layout_text_galley(
    painter: &egui::Painter,
    text: &str,
    font_id: FontId,
    color: Color32,
    wrap_width: Option<f32>,
    zoom: f32,
) -> std::sync::Arc<egui::Galley> {
    match wrap_width.filter(|w| w.is_finite() && *w > 0.0) {
        Some(max_w) => painter.layout(text.to_string(), font_id, color, (max_w * zoom).max(1.0)),
        None => painter.layout_no_wrap(text.to_string(), font_id, color),
    }
}

/// Paint text using [`layout_text_galley`] anchored at `p` via `align`, returning
/// the painted screen rect so underline/decorations match wrapped lines.
#[allow(clippy::too_many_arguments)]
pub(super) fn paint_text_box(
    painter: &egui::Painter,
    p: egui::Pos2,
    align: Align2,
    text: &str,
    font_id: FontId,
    color: Color32,
    obj: &Obj,
    zoom: f32,
) -> Rect {
    let galley = layout_text_galley(
        painter,
        text,
        font_id,
        color,
        obj.text_style.wrap_width,
        zoom,
    );
    let rect = align.anchor_size(p, galley.size());
    painter.galley(rect.min, galley, color);
    rect
}

/// Lay out canvas text using `obj.text_style.wrap_width`.
pub(super) fn obj_text_galley(
    painter: &egui::Painter,
    text: &str,
    font_id: FontId,
    color: Color32,
    obj: &Obj,
    zoom: f32,
) -> std::sync::Arc<egui::Galley> {
    layout_text_galley(
        painter,
        text,
        font_id,
        color,
        obj.text_style.wrap_width,
        zoom,
    )
}
