use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub enum TextAlign {
    #[default]
    Left,
    Center,
    Right,
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Default, Serialize, Deserialize)]
pub struct TextStyle {
    #[serde(default)]
    pub align: TextAlign,
    #[serde(default)]
    pub underline: bool,
}

impl TextStyle {
    // serde calls this with `&TextStyle` for skip_serializing_if.
    #[allow(clippy::trivially_copy_pass_by_ref)]
    pub fn is_default(&self) -> bool {
        self.align == TextAlign::Left && !self.underline
    }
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
