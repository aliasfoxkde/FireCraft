use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Debug, Default, Serialize, Deserialize)]
pub struct TextStyle {
    #[serde(default)]
    pub align: TextAlign,
    #[serde(default)]
    pub underline: bool,
    /// Optional paragraph wrap width in document pixels. When `Some`, resizing
    /// the text box reflows lines inside this width instead of scaling the font.
    #[serde(default)]
    pub wrap_width: Option<f32>,
}

impl TextStyle {
    pub fn is_default(&self) -> bool {
        self.align == TextAlign::Left && !self.underline && self.wrap_width.is_none()
    }
}

/// Approximate rendered width of a single line at `size` points.
fn line_width(line: &str, size: f32) -> f32 {
    (0.55 * size * line.chars().count() as f32).max(0.0)
}

/// Approximate rendered width of a string at `size` points.
pub fn text_width(text: &str, size: f32) -> f32 {
    let widest = text
        .split('\n')
        .map(|line| line.chars().count())
        .max()
        .unwrap_or(1)
        .max(1);
    (0.55 * size * widest as f32).max(size * 0.5)
}

/// Word-wrap `text` into lines fitting `wrap_width` (document pixels) using the
/// same glyph width estimate as [`text_width`]. Respects explicit newlines.
pub fn wrap_text_lines(text: &str, size: f32, wrap_width: Option<f32>) -> Vec<String> {
    let Some(max_w) = wrap_width.filter(|w| w.is_finite() && *w > 0.0) else {
        return text.split('\n').map(str::to_owned).collect();
    };
    let char_w = (0.55 * size).max(1.0);
    let max_chars = (max_w / char_w).floor().max(1.0) as usize;
    let mut out = Vec::new();
    for para in text.split('\n') {
        if para.is_empty() {
            out.push(String::new());
            continue;
        }
        let mut current = String::new();
        for word in para.split_whitespace() {
            let word_len = word.chars().count();
            if current.is_empty() {
                if word_len <= max_chars {
                    current.push_str(word);
                } else {
                    // Break single oversized words so they stay inside the box.
                    let chars: Vec<char> = word.chars().collect();
                    for chunk in chars.chunks(max_chars) {
                        out.push(chunk.iter().collect());
                    }
                    if let Some(last) = out.pop() {
                        current = last;
                    }
                }
            } else if line_width(&format!("{current} {word}"), size) <= max_w {
                current.push(' ');
                current.push_str(word);
            } else {
                out.push(std::mem::take(&mut current));
                if word_len <= max_chars {
                    current.push_str(word);
                } else {
                    let chars: Vec<char> = word.chars().collect();
                    for chunk in chars.chunks(max_chars) {
                        out.push(chunk.iter().collect());
                    }
                    if let Some(last) = out.pop() {
                        current = last;
                    }
                }
            }
        }
        out.push(current);
    }
    if out.is_empty() {
        out.push(String::new());
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wrap_text_lines_reflows_words_and_preserves_explicit_newlines() {
        let lines = wrap_text_lines(
            "The Memory & RAG should automatically start with documentation",
            16.0,
            Some(200.0),
        );
        assert!(
            lines.len() >= 3,
            "expected wrapped lines at 200px, got {lines:?}"
        );
        let single = wrap_text_lines("Hello world", 16.0, Some(600.0));
        assert_eq!(single, vec!["Hello world"]);
        let explicit = wrap_text_lines("One\nTwo", 16.0, Some(600.0));
        assert_eq!(explicit, vec!["One", "Two"]);
    }

    #[test]
    fn resizing_long_text_box_wraps_instead_of_scaling_font_or_sliding() {
        use crate::doc::{Obj, Shape};
        use eframe::egui::{Color32, Vec2};

        let mut obj = Obj::new(
            Shape::Text {
                at: Vec2::new(40.0, 100.0),
                text:
                    "The Memory & RAG should automatically start with documentation and reference"
                        .to_string(),
                size: 20.0,
                bold: false,
                italic: false,
                font_family: "Sans-Serif".to_string(),
            },
            Some(Color32::BLACK),
            None,
        );
        let (orig_lo, orig_hi) = obj.bounds().expect("initial bounds");
        let orig_top = orig_lo.y;
        assert!((orig_hi.x - orig_lo.x) > 400.0);

        // Shrink width to 220px without changing vertical height.
        obj.set_bounds(orig_lo, Vec2::new(orig_lo.x + 220.0, orig_hi.y));
        match &obj.kind {
            Shape::Text { size, at, .. } => {
                assert_eq!(*size, 20.0, "font size must stay unchanged when wrapping");
                assert_eq!(at.x, orig_lo.x, "left edge must stay pinned");
            }
            _ => panic!("expected text shape"),
        }
        assert_eq!(obj.text_style.wrap_width, Some(220.0));
        let (wrapped_lo, wrapped_hi) = obj.bounds().expect("wrapped bounds");
        assert!(
            (wrapped_lo.y - orig_top).abs() < 0.01,
            "top edge must stay pinned while wrapping downward"
        );
        assert!(
            wrapped_hi.y > orig_hi.y,
            "wrapped box height must grow to hold wrapped lines"
        );
    }
}
