use serde::{Deserialize, Serialize};

/// Interactive JS/HTML behavior attached to a Web Slice or Hotspot.
#[derive(Clone, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub struct WebBehavior {
    pub event: String,
    pub action: String,
    pub info: String,
}

/// Blend modes supported by Fireworks CS6 layers and objects.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum BlendMode {
    Normal,
    Average,
    Dissolve,
    Darken,
    Multiply,
    ColorBurn,
    InverseColorBurn,
    SoftBurn,
    LinearBurn,
    Lighten,
    Screen,
    ColorDodge,
    InverseColorDodge,
    SoftDodge,
    LinearDodge,
    Overlay,
    SoftLight,
    FuzzyLight,
    HardLight,
    VividLight,
    LinearLight,
    PinLight,
    HardMix,
    Difference,
    Exclusion,
    Negation,
    Hue,
    Saturation,
    Color,
    Luminosity,
}

impl BlendMode {
    #[cfg(test)]
    pub const ALL: [BlendMode; 30] = [
        BlendMode::Normal,
        BlendMode::Average,
        BlendMode::Dissolve,
        BlendMode::Darken,
        BlendMode::Multiply,
        BlendMode::ColorBurn,
        BlendMode::InverseColorBurn,
        BlendMode::SoftBurn,
        BlendMode::LinearBurn,
        BlendMode::Lighten,
        BlendMode::Screen,
        BlendMode::ColorDodge,
        BlendMode::InverseColorDodge,
        BlendMode::SoftDodge,
        BlendMode::LinearDodge,
        BlendMode::Overlay,
        BlendMode::SoftLight,
        BlendMode::FuzzyLight,
        BlendMode::HardLight,
        BlendMode::VividLight,
        BlendMode::LinearLight,
        BlendMode::PinLight,
        BlendMode::HardMix,
        BlendMode::Difference,
        BlendMode::Exclusion,
        BlendMode::Negation,
        BlendMode::Hue,
        BlendMode::Saturation,
        BlendMode::Color,
        BlendMode::Luminosity,
    ];

    /// Fireworks CS6 grouped blend-mode sections separated by visual dividers in dropdowns.
    pub const GROUPS: [&'static [BlendMode]; 6] = [
        &[BlendMode::Normal, BlendMode::Average, BlendMode::Dissolve],
        &[
            BlendMode::Darken,
            BlendMode::Multiply,
            BlendMode::ColorBurn,
            BlendMode::InverseColorBurn,
            BlendMode::SoftBurn,
            BlendMode::LinearBurn,
        ],
        &[
            BlendMode::Lighten,
            BlendMode::Screen,
            BlendMode::ColorDodge,
            BlendMode::InverseColorDodge,
            BlendMode::SoftDodge,
            BlendMode::LinearDodge,
        ],
        &[
            BlendMode::Overlay,
            BlendMode::SoftLight,
            BlendMode::FuzzyLight,
            BlendMode::HardLight,
            BlendMode::VividLight,
            BlendMode::LinearLight,
            BlendMode::PinLight,
            BlendMode::HardMix,
        ],
        &[
            BlendMode::Difference,
            BlendMode::Exclusion,
            BlendMode::Negation,
        ],
        &[
            BlendMode::Hue,
            BlendMode::Saturation,
            BlendMode::Color,
            BlendMode::Luminosity,
        ],
    ];

    pub fn label(self) -> &'static str {
        match self {
            BlendMode::Normal => "Normal",
            BlendMode::Average => "Average",
            BlendMode::Dissolve => "Dissolve",
            BlendMode::Darken => "Darken",
            BlendMode::Multiply => "Multiply",
            BlendMode::ColorBurn => "Color Burn",
            BlendMode::InverseColorBurn => "Inverse Color Burn",
            BlendMode::SoftBurn => "Soft Burn",
            BlendMode::LinearBurn => "Linear Burn",
            BlendMode::Lighten => "Lighten",
            BlendMode::Screen => "Screen",
            BlendMode::ColorDodge => "Color Dodge",
            BlendMode::InverseColorDodge => "Inverse Color Dodge",
            BlendMode::SoftDodge => "Soft Dodge",
            BlendMode::LinearDodge => "Linear Dodge",
            BlendMode::Overlay => "Overlay",
            BlendMode::SoftLight => "Soft Light",
            BlendMode::FuzzyLight => "Fuzzy Light",
            BlendMode::HardLight => "Hard Light",
            BlendMode::VividLight => "Vivid Light",
            BlendMode::LinearLight => "Linear Light",
            BlendMode::PinLight => "Pin Light",
            BlendMode::HardMix => "Hard Mix",
            BlendMode::Difference => "Difference",
            BlendMode::Exclusion => "Exclusion",
            BlendMode::Negation => "Negation",
            BlendMode::Hue => "Hue",
            BlendMode::Saturation => "Saturation",
            BlendMode::Color => "Color",
            BlendMode::Luminosity => "Luminosity",
        }
    }
}
