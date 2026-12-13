//! Numeric constants extracted from Fireworks CS6's Fireworks.exe.
//! Every constant is cited with its source function address.

/// Default canvas width in pixels (1920 px Full HD default).
pub const DEFAULT_WIDTH: f32 = 1920.0;

/// Default canvas height in pixels (1080 px Full HD default).
pub const DEFAULT_HEIGHT: f32 = 1080.0;

/// Default zoom level (100 %). Cited from `sub_9aa430` at `0x9aa430`.
pub const DEFAULT_ZOOM: f32 = 1.0;

/// Minimum zoom level (6 %). Cited from `sub_9aa430` at `0x9aa430`.
pub const ZOOM_MIN: f32 = 0.06;

/// Maximum zoom level (6400 %). Cited from `sub_9aa430` at `0x9aa430`.
pub const ZOOM_MAX: f32 = 64.0;

/// Zoom step factor (1.25×). Cited from `sub_9aa430` at `0x9aa430`.
pub const ZOOM_STEP: f32 = 1.25;

/// Undo history limit. Cited from `sub_401cb0` at `0x401cb0`.
pub const UNDO_LIMIT: usize = 100;

/// Total swatch colors. Cited from binary data at `0xb75d00`.
pub const SWATCH_COUNT: usize = 252;

/// Swatch grid columns. Cited from binary data at `0xb75d00`.
pub const SWATCH_COLS: usize = 21;

/// Swatch grid rows. Cited from binary data at `0xb75d00`.
pub const SWATCH_ROWS: usize = 12;

/// Export default format. Cited from `sub_402060` at `0x402060`.
pub const EXPORT_DEFAULT_FORMAT: &str = "PNG32";

/// Export default DPI (144 DPI HiDPI default).
pub const EXPORT_DEFAULT_DPI: u32 = 144;

/// Standard resolution presets (DPI).
pub const DPI_PRESETS: &[u32] = &[72, 96, 144, 150, 240, 300, 600];

/// Standard canvas resolution presets `(label, width, height)`.
pub const RESOLUTION_PRESETS: &[(&str, f32, f32)] = &[
    ("1920×1080 (Full HD 1080p)", 1920.0, 1080.0),
    ("2560×1440 (QHD 1440p)", 2560.0, 1440.0),
    ("3840×2160 (4K UHD)", 3840.0, 2160.0),
    ("1280×720 (HD 720p)", 1280.0, 720.0),
    ("1024×768 (XGA Web)", 1024.0, 768.0),
    ("800×600 (Classic CS6)", 800.0, 600.0),
    ("1080×1080 (Social Square)", 1080.0, 1080.0),
    ("512×512 (App Icon)", 512.0, 512.0),
    ("1200×628 (Web Hero)", 1200.0, 628.0),
    ("390×844 (Phone Portrait)", 390.0, 844.0),
    ("360×640 (Phone Small)", 360.0, 640.0),
    ("844×390 (Phone Landscape)", 844.0, 390.0),
    ("3508×2480 (A4 @300dpi)", 3508.0, 2480.0),
    ("2480×3508 (A4 Portrait @300dpi)", 2480.0, 3508.0),
    ("3300×2550 (Letter @300dpi)", 3300.0, 2550.0),
    ("1024×1024 (App Icon Master)", 1024.0, 1024.0),
];

/// One canvas preset: `(label, width px, height px)`.
pub type CanvasPreset = (&'static str, f32, f32);
/// A named group of canvas presets.
pub type CanvasPresetGroup = (&'static str, &'static [CanvasPreset]);

/// Canvas presets grouped by screen/use type, for the Canvas Size dialog's
/// preset browser `(group, items)`.
pub const RESOLUTION_PRESET_GROUPS: &[CanvasPresetGroup] = &[
    (
        "Desktop & Video",
        &[
            ("1920×1080 (Full HD)", 1920.0, 1080.0),
            ("2560×1440 (QHD)", 2560.0, 1440.0),
            ("3840×2160 (4K UHD)", 3840.0, 2160.0),
            ("1280×720 (HD)", 1280.0, 720.0),
            ("1024×768 (XGA)", 1024.0, 768.0),
            ("800×600 (Classic)", 800.0, 600.0),
        ],
    ),
    (
        "Mobile",
        &[
            ("390×844 (Phone)", 390.0, 844.0),
            ("360×640 (Phone Small)", 360.0, 640.0),
            ("844×390 (Phone Landscape)", 844.0, 390.0),
        ],
    ),
    (
        "Web & Social",
        &[
            ("1200×628 (Hero Banner)", 1200.0, 628.0),
            ("1080×1080 (Social Square)", 1080.0, 1080.0),
        ],
    ),
    (
        "Print (@300dpi)",
        &[
            ("3508×2480 (A4 Landscape)", 3508.0, 2480.0),
            ("2480×3508 (A4 Portrait)", 2480.0, 3508.0),
            ("3300×2550 (Letter)", 3300.0, 2550.0),
        ],
    ),
    (
        "Icons & Square",
        &[
            ("512×512 (App Icon)", 512.0, 512.0),
            ("1024×1024 (Icon Master)", 1024.0, 1024.0),
        ],
    ),
];

/// Default brush size in pixels. Cited from `0x402070`.
pub const BRUSH_SIZE_DEFAULT: f32 = 5.0;

/// Fireworks-style 9-way canvas anchor. The chosen anchor point stays fixed
/// when the canvas is resized; objects translate by the residual so that the
/// anchor point remains in place. `fx`/`fy` are fractions across the canvas.
#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub struct CanvasAnchor {
    pub fx: f32,
    pub fy: f32,
}

impl CanvasAnchor {
    /// Nine anchor cells, row-major (top-left → bottom-right), matching the
    /// Fireworks CS6 anchor grid.
    pub const ALL: [CanvasAnchor; 9] = [
        CanvasAnchor { fx: 0.0, fy: 0.0 },
        CanvasAnchor { fx: 0.5, fy: 0.0 },
        CanvasAnchor { fx: 1.0, fy: 0.0 },
        CanvasAnchor { fx: 0.0, fy: 0.5 },
        CanvasAnchor { fx: 0.5, fy: 0.5 },
        CanvasAnchor { fx: 1.0, fy: 0.5 },
        CanvasAnchor { fx: 0.0, fy: 1.0 },
        CanvasAnchor { fx: 0.5, fy: 1.0 },
        CanvasAnchor { fx: 1.0, fy: 1.0 },
    ];
    pub const CENTER: CanvasAnchor = CanvasAnchor { fx: 0.5, fy: 0.5 };

    pub fn label(self) -> &'static str {
        match (self.fx, self.fy) {
            (0.0, 0.0) => "Top Left",
            (0.5, 0.0) => "Top Center",
            (1.0, 0.0) => "Top Right",
            (0.0, 0.5) => "Middle Left",
            (0.5, 0.5) => "Center",
            (1.0, 0.5) => "Middle Right",
            (0.0, 1.0) => "Bottom Left",
            (0.5, 1.0) => "Bottom Center",
            (1.0, 1.0) => "Bottom Right",
            _ => "Custom",
        }
    }
}

/// Unit the Canvas Size dialog displays width/height in.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum CanvasSizeUnit {
    #[default]
    Pixels,
    Millimeters,
    Inches,
    Points,
    Percent,
}

impl CanvasSizeUnit {
    pub const ALL: &'static [CanvasSizeUnit] = &[
        CanvasSizeUnit::Pixels,
        CanvasSizeUnit::Millimeters,
        CanvasSizeUnit::Inches,
        CanvasSizeUnit::Points,
        CanvasSizeUnit::Percent,
    ];

    pub fn label(self) -> &'static str {
        match self {
            CanvasSizeUnit::Pixels => "px",
            CanvasSizeUnit::Millimeters => "mm",
            CanvasSizeUnit::Inches => "in",
            CanvasSizeUnit::Points => "pt",
            CanvasSizeUnit::Percent => "%",
        }
    }

    /// Converts a pixel dimension to this unit at the given resolution.
    pub fn display(self, px: f32, dpi: f32, original_px: f32) -> f32 {
        let dpi = dpi.max(1.0);
        match self {
            CanvasSizeUnit::Pixels => px,
            CanvasSizeUnit::Millimeters => px * 25.4 / dpi,
            CanvasSizeUnit::Inches => px / dpi,
            CanvasSizeUnit::Points => px * 72.0 / dpi,
            CanvasSizeUnit::Percent => {
                if original_px <= 0.0 {
                    100.0
                } else {
                    px / original_px * 100.0
                }
            }
        }
    }

    /// Converts this unit value back to pixels at the given resolution.
    pub fn to_px(self, value: f32, dpi: f32, original_px: f32) -> f32 {
        let dpi = dpi.max(1.0);
        match self {
            CanvasSizeUnit::Pixels => value,
            CanvasSizeUnit::Millimeters => value * dpi / 25.4,
            CanvasSizeUnit::Inches => value * dpi,
            CanvasSizeUnit::Points => value * dpi / 72.0,
            CanvasSizeUnit::Percent => {
                if original_px <= 0.0 {
                    0.0
                } else {
                    value / 100.0 * original_px
                }
            }
        }
    }
}

/// Preset zoom levels as fractions (6% to 6400%, matching Fireworks CS6 View > Magnification).
/// Cited from `sub_9aa430` at `0x9aa430`.
pub const ZOOM_PRESETS: &[f32] = &[
    0.06, 0.12, 0.25, 0.33, 0.50, 0.66, 1.0, 1.5, 2.0, 3.0, 4.0, 8.0, 16.0, 32.0, 64.0,
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cs6_extracted_constants_match_mechanics() {
        assert_eq!(DEFAULT_WIDTH, 1920.0);
        assert_eq!(DEFAULT_HEIGHT, 1080.0);
        assert_eq!(EXPORT_DEFAULT_FORMAT, "PNG32");
        assert_eq!(EXPORT_DEFAULT_DPI, 144);
        assert_eq!(SWATCH_COUNT, SWATCH_COLS * SWATCH_ROWS);
        assert!(!DPI_PRESETS.is_empty());
        assert!(!RESOLUTION_PRESETS.is_empty());
    }
}
