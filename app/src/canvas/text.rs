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

/// Builds a `LayoutJob` for canvas and inline text so bold, italic, underline,
/// alignment, font family, and wrapping render identically while editing and resting.
#[allow(clippy::too_many_arguments)]
pub(super) fn inline_text_layout_job(
    text: &str,
    font_id: FontId,
    bold: bool,
    italic: bool,
    underline: bool,
    align: crate::doc::TextAlign,
    color: Color32,
    wrap_width: f32,
) -> egui::text::LayoutJob {
    let mut job = egui::text::LayoutJob::default();
    let format = egui::TextFormat {
        font_id: font_id.clone(),
        color,
        italics: italic,
        underline: if underline {
            Stroke::new((font_id.size * 0.065).max(1.0), color)
        } else {
            Stroke::NONE
        },
        ..Default::default()
    };
    let _ = bold;
    job.append(text, 0.0, format);
    job.wrap.max_width = wrap_width.max(40.0);
    job.halign = match align {
        crate::doc::TextAlign::Left => egui::Align::LEFT,
        crate::doc::TextAlign::Center => egui::Align::Center,
        crate::doc::TextAlign::Right => egui::Align::RIGHT,
    };
    job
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
    let (bold, italic) = match &obj.kind {
        Shape::Text { bold, italic, .. } => (*bold, *italic),
        _ => (false, false),
    };
    let wrap_w = obj
        .text_style
        .wrap_width
        .filter(|w| w.is_finite() && *w > 0.0)
        .map_or(f32::INFINITY, |w| (w * zoom).max(1.0));
    let job = inline_text_layout_job(
        text,
        font_id.clone(),
        bold,
        italic,
        obj.text_style.underline,
        obj.text_style.align,
        color,
        wrap_w,
    );
    let galley = painter.layout_job(job);
    let rect = align.anchor_size(p, galley.size());
    if bold {
        // Synthetic bold pass so bundled fonts without a dedicated Bold TTF still render bold.
        let dx = (font_id.size * 0.03).clamp(0.6, 2.5);
        painter.galley(rect.min + Vec2::new(dx, 0.0), galley.clone(), color);
        painter.galley(rect.min + Vec2::new(dx * 0.5, 0.0), galley.clone(), color);
    }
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

/// Lightweight built-in spell-check & duplicate-word scanner for the floating Text toolbar.
pub(super) fn find_text_spelling_issues(text: &str) -> Vec<(String, String)> {
    const COMMON_TYPOS: &[(&str, &str)] = &[
        ("teh", "the"),
        ("recieve", "receive"),
        ("seperate", "separate"),
        ("occured", "occurred"),
        ("untill", "until"),
        ("wich", "which"),
        ("thier", "their"),
        ("definately", "definitely"),
        ("accomodate", "accommodate"),
        ("wierd", "weird"),
        ("alot", "a lot"),
        ("dont", "don't"),
        ("cant", "can't"),
        ("wont", "won't"),
        ("didnt", "didn't"),
        ("doesnt", "doesn't"),
        ("isnt", "isn't"),
        ("arent", "aren't"),
        ("wasnt", "wasn't"),
        ("werent", "werent"),
        ("shouldnt", "shouldn't"),
        ("wouldnt", "wouldn't"),
        ("couldnt", "couldn't"),
        ("havent", "haven't"),
        ("hasnt", "hasn't"),
        ("youre", "you're"),
        ("theyre", "they're"),
        ("adress", "address"),
        ("becuase", "because"),
        ("beleive", "believe"),
        ("calender", "calendar"),
        ("commited", "committed"),
        ("concious", "conscious"),
        ("enviroment", "environment"),
        ("goverment", "government"),
        ("independant", "independent"),
        ("neccessary", "necessary"),
        ("occurence", "occurrence"),
        ("persistant", "persistent"),
        ("publically", "publicly"),
        ("recomend", "recommend"),
        ("refered", "referred"),
        ("sucessful", "successful"),
        ("tommorow", "tomorrow"),
        ("truely", "truly"),
    ];
    let mut issues = Vec::new();
    let mut prev_lower = String::new();
    for raw in text.split_whitespace() {
        let word = raw.trim_matches(|c: char| !c.is_alphabetic() && c != '\'');
        if word.is_empty() {
            continue;
        }
        let lower = word.to_ascii_lowercase();
        if !prev_lower.is_empty() && lower == prev_lower {
            let dup = format!("{word} {word}");
            if !issues.iter().any(|(w, _)| w == &dup) {
                issues.push((dup, word.to_string()));
            }
        }
        for &(typo, fix) in COMMON_TYPOS {
            if lower == typo && fix != typo && !issues.iter().any(|(w, _)| w == word) {
                issues.push((word.to_string(), fix.to_string()));
            }
        }
        prev_lower = lower;
    }
    issues
}

/// Draws a compact 2×3 drag grip (`⋮⋮`) and returns the doc-space drag delta.
pub(super) fn draw_toolbar_move_grip(
    ui: &mut egui::Ui,
    p: crate::theme::Palette,
    zoom: f32,
) -> Vec2 {
    let (grip_r, grip_resp) = ui.allocate_exact_size(Vec2::new(14.0, 18.0), Sense::drag());
    for row in 0..3 {
        for col in 0..2 {
            ui.painter().circle_filled(
                pos2(
                    grip_r.left() + 4.0 + col as f32 * 5.0,
                    grip_r.top() + 4.0 + row as f32 * 5.0,
                ),
                1.1,
                if grip_resp.hovered() || grip_resp.dragged() {
                    p.accent
                } else {
                    p.text_dim
                },
            );
        }
    }
    let dragged = grip_resp.dragged();
    let delta = if dragged {
        grip_resp.drag_delta() / zoom.max(0.01)
    } else {
        Vec2::ZERO
    };
    grip_resp
        .on_hover_cursor(if dragged {
            egui::CursorIcon::Grabbing
        } else {
            egui::CursorIcon::Grab
        })
        .on_hover_text("Drag to move text object");
    delta
}

/// Applies text case transformations from the floating text toolbar `⋯` menu.
pub(super) fn apply_text_case_action(text: &mut String, action: Option<u8>) {
    match action {
        Some(1) => *text = text.to_uppercase(),
        Some(2) => *text = text.to_lowercase(),
        Some(3) => {
            *text = text
                .split_inclusive(char::is_whitespace)
                .map(|w| {
                    let mut chars = w.chars();
                    chars
                        .next()
                        .map(|c| c.to_uppercase().collect::<String>() + chars.as_str())
                        .unwrap_or_default()
                })
                .collect();
        }
        _ => {}
    }
}
