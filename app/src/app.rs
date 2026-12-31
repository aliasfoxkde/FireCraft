//! The application state, tool & pointer interaction, live effects,
//! multi-document tab controller, and editing commands.

use crate::canvas::{self, TextureCache};
use crate::colors;
use crate::constants;
use crate::demo;
use crate::doc::{
    AnimationState, AutoShapeKind, Document, GradientFill, Layer, LiveEffect, Obj, Page,
    PathHandles, Shape, StylePreset, SymbolDef,
};
use crate::theme::{self, Palette, ThemeMode};

use serde::{Deserialize, Serialize};

mod mobile;
use mobile::{orient_default_document_dimensions, snap_touch_rotation_delta};

use image::GenericImageView;

use eframe::egui::{self, Color32, Context, TextureHandle, Vec2};
use eframe::glow;

use std::path::PathBuf;

mod ai_chat;
mod arrange;
mod edit;
mod files;
pub mod upscale;
pub mod vectorize;
#[cfg(test)]
pub(crate) use files::FileService;
mod find_replace;
mod object;
mod pointer;
pub use object::symbol_union_bounds;

pub use files::FileIntent;
#[cfg(test)]
pub use files::FileOutcome;

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct BridgeTransferItem {
    pub id: u64,
    pub target_app: String,
    pub kind: String,
    pub name: String,
    pub payload: String,
    pub bytes: usize,
}

/// A single error entry for the error history log.
#[derive(Clone, Debug)]
pub struct ErrorEntry {
    pub timestamp: String,
    pub message: String,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct CustomShapeItem {
    pub id: u64,
    pub name: String,
    pub object: crate::doc::Obj,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum DraggedShape {
    Builtin(crate::doc::AutoShapeKind),
    Custom(usize),
}

/// What the file dialog is being used for.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FileMode {
    Open,
    Import,
    Save,
    Export,
}

pub use ai_chat::{AiChatRole, AiChatTurn, AiContextScope};

/// Find & Replace can operate on text/object names or on the color channels
/// the editing tools depend on (flat fills, gradient stops, strokes, and live-effect colors).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum FindReplaceMode {
    Text,
    FillColor,
    StrokeColor,
    AnyColor,
}

impl FindReplaceMode {
    pub const ALL: [FindReplaceMode; 4] = [
        FindReplaceMode::Text,
        FindReplaceMode::FillColor,
        FindReplaceMode::StrokeColor,
        FindReplaceMode::AnyColor,
    ];

    pub fn label(self) -> &'static str {
        match self {
            FindReplaceMode::Text => "Text & object names",
            FindReplaceMode::FillColor => "Fill colors",
            FindReplaceMode::StrokeColor => "Stroke colors",
            FindReplaceMode::AnyColor => "Any object color",
        }
    }
}

/// Canvas view mode (top document bar: Original | Preview | 2-Up | 4-Up).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum CanvasViewMode {
    Original,
    Preview,
    TwoUp,
    FourUp,
}

/// Mode of the corner canvas preview overlay (Window ▸ Canvas Preview).
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum PreviewOverlayMode {
    /// Miniature of the current document, fitted to the box.
    #[default]
    Overview,
    /// A user-chosen reference image, fitted to the preview box.
    Reference,
    /// Reference image under a paper wash and tracing grid: a sketching preset.
    Sketch,
}

impl PreviewOverlayMode {
    pub fn label(self) -> &'static str {
        match self {
            Self::Overview => "Overview",
            Self::Reference => "Reference",
            Self::Sketch => "Sketch",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Tool {
    Select,
    Subselect,
    Scale,
    Mirror,
    Skew,
    Distort,
    NineSlice,
    Marquee,
    OvalMarquee,
    Lasso,
    PolygonLasso,
    Wand,
    Crop,
    Hand,
    Zoom,
    Fit,
    Brush,
    Pencil,
    Eraser,
    Blur,
    Sharpen,
    Dodge,
    Burn,
    Stamp,
    Smudge,
    ReplaceColor,
    RedEye,
    Line,
    Rectangle,
    RoundedRect,
    Ellipse,
    Polygon,
    Star,
    Path,
    VectorPath,
    RedrawPath,
    Freeform,
    ReshapeArea,
    PathScrubberAdd,
    PathScrubberSub,
    Knife,
    FreehandKnife,
    Scissors,
    PathEraser,
    Text,
    VerticalText,
    TextOnPath,
    AreaText,
    Slice,
    Hotspot,
    Picker,
    Fill,
    Gradient,
}

impl Tool {
    pub fn name(self) -> &'static str {
        match self {
            Tool::Select => "Pointer",
            Tool::Subselect => "Subselection",
            Tool::Scale => "Scale / Transform",
            Tool::Mirror => "Mirror",
            Tool::Marquee => "Marquee Select",
            Tool::OvalMarquee => "Oval Marquee",
            Tool::Lasso => "Lasso",
            Tool::PolygonLasso => "Polygon Lasso",
            Tool::Wand => "Magic Wand",
            Tool::Crop => "Crop",
            Tool::Hand => "Hand",
            Tool::Zoom => "Zoom",
            Tool::Fit => "Fit in Window",
            Tool::Brush => "Brush",
            Tool::Pencil => "Pencil",
            Tool::Eraser => "Eraser",
            Tool::Blur => "Blur",
            Tool::Sharpen => "Sharpen",
            Tool::Dodge => "Dodge",
            Tool::Burn => "Burn",
            Tool::Stamp => "Rubber Stamp",
            Tool::Skew => "Skew",
            Tool::Distort => "Distort",
            Tool::NineSlice => "9-Slice Scaling",
            Tool::Smudge => "Smudge",
            Tool::ReplaceColor => "Replace Color",
            Tool::RedEye => "Red Eye Removal",
            Tool::Line => "Line",
            Tool::Rectangle => "Rectangle",
            Tool::RoundedRect => "Rounded Rectangle",
            Tool::Ellipse => "Ellipse",
            Tool::Polygon => "Polygon",
            Tool::Star => "Star",
            Tool::Path => "Pen",
            Tool::VectorPath => "Vector Path",
            Tool::RedrawPath => "Redraw Path",
            Tool::Freeform => "Freeform",
            Tool::ReshapeArea => "Reshape Area",
            Tool::PathScrubberAdd => "Path Scrubber (Additive)",
            Tool::PathScrubberSub => "Path Scrubber (Subtractive)",
            Tool::Knife => "Knife",
            Tool::FreehandKnife => "Freehand Knife",
            Tool::Scissors => "Scissors",
            Tool::PathEraser => "Path Eraser",
            Tool::Text => "Text",
            Tool::VerticalText => "Vertical Text",
            Tool::TextOnPath => "Text on Path",
            Tool::AreaText => "Area Text",
            Tool::Slice => "Slice",
            Tool::Hotspot => "Hotspot",
            Tool::Picker => "Color Picker",
            Tool::Fill => "Paint Bucket",
            Tool::Gradient => "Gradient",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug, Serialize, Deserialize)]
pub enum PanelId {
    Optimize,
    History,
    Align,
    Path,
    Pages,
    States,
    Layers,
    Styles,
    ColorPalette,
    ColorMixer,
    Swatches,
    Info,
    SpecialChars,
    ImageEditing,
    AutoShapes,
    AutoShapeProps,
    DocumentLibrary,
    CommonLibrary,
    CssProperties,
    Url,
    Behaviors,
}

#[allow(dead_code)]
impl PanelId {
    pub const ALL: [PanelId; 21] = [
        PanelId::Optimize,
        PanelId::History,
        PanelId::Align,
        PanelId::Path,
        PanelId::Pages,
        PanelId::States,
        PanelId::Layers,
        PanelId::Styles,
        PanelId::ColorPalette,
        PanelId::ColorMixer,
        PanelId::Swatches,
        PanelId::Info,
        PanelId::SpecialChars,
        PanelId::ImageEditing,
        PanelId::AutoShapes,
        PanelId::AutoShapeProps,
        PanelId::DocumentLibrary,
        PanelId::CommonLibrary,
        PanelId::CssProperties,
        PanelId::Url,
        PanelId::Behaviors,
    ];

    pub fn title(self) -> &'static str {
        match self {
            PanelId::Optimize => "Optimize",
            PanelId::History => "History",
            PanelId::Align => "Align",
            PanelId::Path => "Path",
            PanelId::Pages => "Pages",
            PanelId::States => "States",
            PanelId::Layers => "Layers",
            PanelId::Styles => "Styles",
            PanelId::ColorPalette => "Color Palette",
            PanelId::ColorMixer => "Color Mixer",
            PanelId::Swatches => "Swatches",
            PanelId::Info => "Info",
            PanelId::SpecialChars => "Special Characters",
            PanelId::ImageEditing => "Image Editing",
            PanelId::AutoShapes => "Auto Shapes",
            PanelId::AutoShapeProps => "Auto Shape Properties",
            PanelId::DocumentLibrary => "Document Library",
            PanelId::CommonLibrary => "Common Library",
            PanelId::CssProperties => "CSS Properties",
            PanelId::Url => "URL",
            PanelId::Behaviors => "Behaviors",
        }
    }

    pub fn short_tab(self) -> &'static str {
        match self {
            PanelId::ColorPalette => "Palette",
            PanelId::ColorMixer => "Mixer",
            PanelId::SpecialChars => "Chars",
            PanelId::ImageEditing => "Image",
            PanelId::AutoShapes => "Shapes",
            PanelId::AutoShapeProps => "Props",
            PanelId::DocumentLibrary => "Doc Lib",
            PanelId::CommonLibrary => "Common",
            PanelId::CssProperties => "CSS",
            PanelId::Behaviors => "Behaviors",
            other => other.title(),
        }
    }

    pub fn shortcut(self) -> &'static str {
        match self {
            PanelId::Optimize => "F6",
            PanelId::Layers => "F2",
            PanelId::CommonLibrary => "F7",
            PanelId::CssProperties => "Ctrl+F7",
            PanelId::Pages => "F5",
            PanelId::States => "Shift+F2",
            PanelId::History => "Shift+F10",
            PanelId::Styles => "Ctrl+F11",
            PanelId::DocumentLibrary => "Shift+F11",
            PanelId::Url => "Alt+Shift+F10",
            PanelId::ColorMixer => "Shift+F9",
            PanelId::Swatches => "Ctrl+F9",
            PanelId::Info => "Alt+Shift+F12",
            PanelId::Behaviors => "Shift+F3",
            _ => "",
        }
    }

    pub fn default_height(self) -> f32 {
        crate::panels::default_panel_height(self)
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RulerUnit {
    Pixels,
    Inches,
    Centimeters,
    Millimeters,
}

impl RulerUnit {
    pub const ALL: [RulerUnit; 4] = [
        RulerUnit::Pixels,
        RulerUnit::Inches,
        RulerUnit::Centimeters,
        RulerUnit::Millimeters,
    ];

    pub fn label(self) -> &'static str {
        match self {
            RulerUnit::Pixels => "Pixels (px)",
            RulerUnit::Inches => "Inches (Imperial)",
            RulerUnit::Centimeters => "Centimeters (Metric)",
            RulerUnit::Millimeters => "Millimeters (Metric)",
        }
    }

    pub fn short_code(self) -> &'static str {
        match self {
            RulerUnit::Pixels => "px",
            RulerUnit::Inches => "in",
            RulerUnit::Centimeters => "cm",
            RulerUnit::Millimeters => "mm",
        }
    }

    pub fn px_per_unit(self, dpi: f32) -> f32 {
        let d = dpi.max(72.0);
        match self {
            RulerUnit::Pixels => 1.0,
            RulerUnit::Inches => d,
            RulerUnit::Centimeters => d / 2.54,
            RulerUnit::Millimeters => d / 25.4,
        }
    }

    pub fn subdivisions(self) -> usize {
        match self {
            RulerUnit::Pixels => 5,
            RulerUnit::Inches => 8,       // 1/8", 1/4", 1/2"
            RulerUnit::Centimeters => 10, // 1mm, 5mm
            RulerUnit::Millimeters => 5,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug, Serialize, Deserialize)]
pub enum DockZone {
    RightOuter,
    RightInner,
    LeftInner,
    Floating,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct PanelGroup {
    pub id: u64,
    pub tabs: Vec<PanelId>,
    pub active_tab: usize,
    pub zone: DockZone,
    pub collapsed: bool,
    pub body_height: f32,
    pub floating_pos: egui::Pos2,
    pub floating_width: f32,
    /// When set, this floating group is vertically stacked under the referenced group and
    /// follows it when that group moves.
    pub stack_parent: Option<u64>,
}

pub use crate::doc::{HotspotShape, WebBehavior};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum DragKind {
    Marquee,
    Create,
    Move,
    MoveNode(usize),
    /// Pointer pressed on a smart shape with Subselect: convert only on a real drag.
    PendingSmartNode,
    Skew,
    Distort(usize),
    NineSlice(usize),
    MovePathHandle(usize, bool),
    AdjustCornerRadius,
    AdjustStarInner,
    AdjustSmartParam,
    GradientStart,
    GradientEnd,
    GradientBar,
    Resize(usize),
    Rotate,
    Pan,
    Paint,
    Lasso,
    KnifeCut,
    Mirror,
}

/// Distance from `p` to the closed segment `a`-`b` (the Subselect
/// outline-proximity gate for smart shapes).
fn point_segment_distance(p: Vec2, a: Vec2, b: Vec2) -> f32 {
    let ab = b - a;
    let len_sq = ab.length_sq();
    let t = if len_sq <= f32::EPSILON {
        0.0
    } else {
        ((p - a).dot(ab) / len_sq).clamp(0.0, 1.0)
    };
    (p - (a + ab * t)).length()
}

pub struct Drag {
    pub kind: DragKind,
    pub start: Vec2,
    pub current: Vec2,
    pub orig_bounds: Option<(Vec2, Vec2)>,
    pub path: Vec<Vec2>,
}

#[derive(Clone, Debug, PartialEq)]
pub enum BitmapSelectionOutline {
    Rect { min: Vec2, max: Vec2 },
    Oval { min: Vec2, max: Vec2 },
    Lasso(Vec<Vec2>),
    PixelBounds { min: Vec2, max: Vec2 },
}

#[derive(Clone, Debug)]
pub struct BitmapSelection {
    pub layer: usize,
    pub object: usize,
    pub width: usize,
    pub height: usize,
    pub mask: Vec<bool>,
    pub outline: BitmapSelectionOutline,
}

/// Snapshot of the full selection state for Select > Save/Restore Selection.
#[derive(Clone, Debug, Default)]
pub struct SavedSelection {
    pub selected: Option<usize>,
    pub selected_set: Vec<usize>,
    pub selected_layer: usize,
    pub selected_extra_layers: Vec<(usize, usize)>,
    pub selected_path_nodes: Vec<usize>,
    pub selected_group_path: Vec<usize>,
    pub bitmap_selection: Option<BitmapSelection>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PageUnit {
    #[default]
    Inches,
    #[allow(dead_code)]
    Millimeters,
    #[allow(dead_code)]
    Centimeters,
}

impl PageUnit {
    #[allow(dead_code)]
    pub fn suffix(self) -> &'static str {
        match self {
            PageUnit::Inches => " in",
            PageUnit::Millimeters => " mm",
            PageUnit::Centimeters => " cm",
        }
    }

    #[allow(dead_code)]
    pub fn inches_to_unit(self, inches: f32) -> f32 {
        match self {
            PageUnit::Inches => inches,
            PageUnit::Millimeters => inches * 25.4,
            PageUnit::Centimeters => inches * 2.54,
        }
    }

    #[allow(dead_code)]
    pub fn to_inches(self, val: f32) -> f32 {
        match self {
            PageUnit::Inches => val,
            PageUnit::Millimeters => val / 25.4,
            PageUnit::Centimeters => val / 2.54,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
#[allow(dead_code)]
pub enum PaperSize {
    #[default]
    Letter,
    Legal,
    Tabloid,
    Executive,
    A2,
    A3,
    A4,
    A5,
    Photo4x6,
    Photo5x7,
    Poster18x24,
    Poster24x36,
    Custom,
}

impl PaperSize {
    #[allow(dead_code)]
    pub const ALL: &'static [PaperSize] = &[
        PaperSize::Letter,
        PaperSize::Legal,
        PaperSize::Tabloid,
        PaperSize::Executive,
        PaperSize::A5,
        PaperSize::A4,
        PaperSize::A3,
        PaperSize::A2,
        PaperSize::Photo4x6,
        PaperSize::Photo5x7,
        PaperSize::Poster18x24,
        PaperSize::Poster24x36,
        PaperSize::Custom,
    ];

    pub fn label(self) -> &'static str {
        match self {
            PaperSize::Letter => "Letter (8.5 × 11 in)",
            PaperSize::Legal => "Legal (8.5 × 14 in)",
            PaperSize::Tabloid => "Tabloid / Ledger (11 × 17 in)",
            PaperSize::Executive => "Executive (7.25 × 10.5 in)",
            PaperSize::A5 => "A5 (148 × 210 mm)",
            PaperSize::A4 => "A4 (210 × 297 mm)",
            PaperSize::A3 => "A3 (297 × 420 mm)",
            PaperSize::A2 => "A2 (420 × 594 mm)",
            PaperSize::Photo4x6 => "Photo 4 × 6 in",
            PaperSize::Photo5x7 => "Photo 5 × 7 in",
            PaperSize::Poster18x24 => "Poster 18 × 24 in",
            PaperSize::Poster24x36 => "Poster 24 × 36 in",
            PaperSize::Custom => "Custom Size…",
        }
    }

    /// Physical portrait dimensions `(width_in, height_in)` in inches.
    pub fn size_in(self) -> (f32, f32) {
        match self {
            PaperSize::Letter => (8.5, 11.0),
            PaperSize::Legal => (8.5, 14.0),
            PaperSize::Tabloid => (11.0, 17.0),
            PaperSize::Executive => (7.25, 10.5),
            PaperSize::A5 => (5.83, 8.27),
            PaperSize::A4 => (8.27, 11.69),
            PaperSize::A3 => (11.69, 16.54),
            PaperSize::A2 => (16.54, 23.39),
            PaperSize::Photo4x6 => (4.0, 6.0),
            PaperSize::Photo5x7 => (5.0, 7.0),
            PaperSize::Poster18x24 => (18.0, 24.0),
            PaperSize::Poster24x36 => (24.0, 36.0),
            PaperSize::Custom => (8.5, 11.0),
        }
    }
}

#[derive(Clone, Debug)]
pub struct PageSetupConfig {
    pub paper: PaperSize,
    pub custom_width_in: f32,
    pub custom_height_in: f32,
    #[allow(dead_code)]
    pub unit: PageUnit,
    pub landscape: bool,
    pub margin_in: f32,
    pub margin_top_in: f32,
    pub margin_right_in: f32,
    pub margin_bottom_in: f32,
    pub margin_left_in: f32,
    #[allow(dead_code)]
    pub margins_linked: bool,
    #[allow(dead_code)]
    pub bleed_in: f32,
    pub crop_marks: bool,
    pub registration_marks: bool,
    pub color_bars: bool,
    pub page_info_label: bool,
    pub print_background: bool,
    pub fit_to_page: bool,
    pub scale_pct: f32,
    pub center_horizontal: bool,
    pub center_vertical: bool,
    pub print_guides_slices: bool,
}

impl PageSetupConfig {
    /// Effective sheet `(width_in, height_in)` accounting for Custom size and orientation.
    pub fn effective_size_in(&self) -> (f32, f32) {
        let (w, h) = if self.paper == PaperSize::Custom {
            (
                self.custom_width_in.clamp(1.0, 100.0),
                self.custom_height_in.clamp(1.0, 100.0),
            )
        } else {
            self.paper.size_in()
        };
        if self.landscape { (h, w) } else { (w, h) }
    }

    /// Effective printable area `(width_in, height_in)` after subtracting margins.
    pub fn printable_size_in(&self) -> (f32, f32) {
        let (w, h) = self.effective_size_in();
        let pw = (w - self.margin_left_in - self.margin_right_in).max(0.5);
        let ph = (h - self.margin_top_in - self.margin_bottom_in).max(0.5);
        (pw, ph)
    }
}

impl Default for PageSetupConfig {
    fn default() -> Self {
        Self {
            paper: PaperSize::Letter,
            custom_width_in: 8.5,
            custom_height_in: 11.0,
            unit: PageUnit::Inches,
            landscape: false,
            margin_in: 0.5,
            margin_top_in: 0.5,
            margin_right_in: 0.5,
            margin_bottom_in: 0.5,
            margin_left_in: 0.5,
            margins_linked: true,
            bleed_in: 0.0,
            crop_marks: false,
            registration_marks: false,
            color_bars: false,
            page_info_label: false,
            print_background: true,
            fit_to_page: true,
            scale_pct: 100.0,
            center_horizontal: true,
            center_vertical: false,
            print_guides_slices: false,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PrintColorMode {
    #[default]
    Color,
    #[allow(dead_code)]
    Grayscale,
    #[allow(dead_code)]
    BlackAndWhite,
}

impl PrintColorMode {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            PrintColorMode::Color => "Color (Full RGB)",
            PrintColorMode::Grayscale => "Grayscale",
            PrintColorMode::BlackAndWhite => "Black & White",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PrintDuplexMode {
    #[default]
    Simplex,
    #[allow(dead_code)]
    LongEdge,
    #[allow(dead_code)]
    ShortEdge,
}

impl PrintDuplexMode {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            PrintDuplexMode::Simplex => "Single-Sided",
            PrintDuplexMode::LongEdge => "Double-Sided (Long Edge)",
            PrintDuplexMode::ShortEdge => "Double-Sided (Short Edge)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PrintQuality {
    #[allow(dead_code)]
    Draft150,
    #[default]
    Normal300,
    #[allow(dead_code)]
    High600,
}

impl PrintQuality {
    #[allow(dead_code)]
    pub fn label(self) -> &'static str {
        match self {
            PrintQuality::Draft150 => "Draft (150 DPI)",
            PrintQuality::Normal300 => "Normal (300 DPI)",
            PrintQuality::High600 => "High (600 DPI)",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum PrintPageRange {
    #[default]
    All,
    Current,
    #[allow(dead_code)]
    Custom,
}

#[derive(Clone, Debug)]
pub struct PrintConfig {
    pub printer_name: String,
    pub copies: u32,
    #[allow(dead_code)]
    pub collate: bool,
    pub page_range: PrintPageRange,
    pub custom_pages: String,
    pub color_mode: PrintColorMode,
    pub duplex: PrintDuplexMode,
    pub quality: PrintQuality,
    pub tile_enabled: bool,
    pub tile_cols: u32,
    pub tile_rows: u32,
    pub tile_overlap_in: f32,
    pub tile_cut_marks: bool,
    pub tile_labels: bool,
}

impl Default for PrintConfig {
    fn default() -> Self {
        Self {
            printer_name: "System Default Printer".to_string(),
            copies: 1,
            collate: true,
            page_range: PrintPageRange::Current,
            custom_pages: "1".to_string(),
            color_mode: PrintColorMode::Color,
            duplex: PrintDuplexMode::Simplex,
            quality: PrintQuality::Normal300,
            tile_enabled: false,
            tile_cols: 2,
            tile_rows: 2,
            tile_overlap_in: 0.25,
            tile_cut_marks: true,
            tile_labels: true,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum ToolsDockMode {
    #[default]
    Left,
    Right,
    Floating,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default, Serialize, Deserialize)]
pub enum BrushShape {
    #[default]
    Round,
    Square,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct SupportTicketDraft {
    pub id: u64,
    pub category: String,
    pub summary: String,
    pub steps: String,
    pub expected: String,
    pub actual: String,
    pub auto_detected: bool,
    pub selected_for_submit: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct AppNotification {
    pub id: u64,
    pub title: String,
    pub detail: String,
    pub unread: bool,
    pub ticket_id: Option<u64>,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct SavedWorkspace {
    pub name: String,
    pub panel_groups: Vec<PanelGroup>,
    pub right_dock_collapsed: bool,
    pub tools_collapsed: bool,
    pub bottom_height: f32,
    pub bottom_floating: bool,
}

/// Remembers which color slot requested a one-shot Eyedropper sample so
/// clicking the canvas applies the sampled color without losing selection
/// or leaving the user stuck in `Tool::Picker`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum EyedropperTarget {
    SelectedFill,
    SelectedStroke,
    CanvasBg,
    GradientStop,
    LiveEffectColor { effect_idx: usize, secondary: bool },
}

pub struct FireCraft {
    pub ctx: Context,
    /// Document I/O boundary; defaults to `FormatFileService` (real disk I/O).
    pub file_io: Box<dyn files::FileService>,
    /// Canonical per-document sessions (each owns its `Document`, undo/redo history, and revision).
    pub sessions: Vec<crate::session::DocumentSession>,
    pub active_session: usize,
    pub next_session_id: u64,
    /// Most-recently-used document indices, newest first. The tab strip uses this to keep the
    /// newest documents visible and fold the rest into the overflow menu.
    pub doc_tab_history: Vec<usize>,
    pub theme_mode: ThemeMode,
    /// User-tweaked palette used when `theme_mode == ThemeMode::Custom`.
    pub custom_palette: Palette,
    pub palette: Palette,
    pub show_custom_theme_dialog: bool,
    /// Clipboard image size pre-filled when the New Document dialog opens from the clipboard.
    pub clipboard_prefill: Option<(f32, f32)>,
    pub view_mode: CanvasViewMode,
    /// Corner canvas preview overlay (Window ▸ Canvas Preview).
    pub show_canvas_preview: bool,
    pub preview_overlay_mode: PreviewOverlayMode,
    /// Decoded RGBA reference image for Reference/Sketch preview modes.
    pub preview_reference: Option<(Vec<u8>, u32, u32)>,
    /// GPU texture for the reference image, rebuilt when the reference changes.
    pub preview_reference_tex: Option<TextureHandle>,
    /// Set while the file browser is open to capture a reference image instead of importing it.
    pub preview_reference_pending: bool,
    pub tool: Tool,
    /// The last distinct tool selected, used by the Previous Tool shortcut.
    pub previous_tool: Option<Tool>,
    pub fill: Color32,
    pub stroke: Color32,
    pub swatches: Vec<Color32>,
    pub selected: Option<usize>,
    pub selected_set: Vec<usize>,
    /// Anchor indices selected with the Subselection tool on the active path.
    pub selected_path_nodes: Vec<usize>,
    /// Nested child path inside a `Shape::Group` targeted by Subselection without ungrouping.
    pub selected_group_path: Vec<usize>,
    pub selected_extra_layers: Vec<(usize, usize)>,
    pub selected_layer: usize,
    pub context_menu_pos: Option<egui::Pos2>,
    pub show_command_palette: bool,
    /// Opens the isolated shared-component review surface.
    pub component_catalog_mode: bool,
    pub palette_filter: String,
    pub show_mcp_dialog: bool,
    /// Opt-in gate for interactive MCP JSON-RPC dispatch inside the GUI console (disabled by default).
    pub mcp_enabled: bool,
    pub mcp_input: String,
    pub mcp_output: String,
    pub drag: Option<Drag>,
    pub rotate_pivot: Vec2,
    pub rotate_start_angle: f32,
    pub rotate_last_angle: f32,
    /// Last URL the app asked the host to open (test-visible; set by `open_external_url`).
    pub last_open_url: std::cell::Cell<Option<String>>,
    pub status: String,
    /// Recent error messages for debugging (most recent first, capped at 50).
    pub error_history: Vec<ErrorEntry>,
    /// Whether the error history dialog is open.
    pub show_error_history: bool,

    pub layers_tab: usize,

    pub library_tab: usize,
    pub bottom_tab: usize,
    pub color_tab: usize,
    pub color_subtab: usize,
    pub active_menu: Option<usize>,
    pub active_menu_item: usize,
    pub show_main_toolbar: bool,
    pub show_tools_dock: bool,
    pub tools_collapsed: bool,
    pub tools_zone: ToolsDockMode,
    pub tools_floating_pos: egui::Pos2,
    pub show_right_dock: bool,
    pub right_dock_collapsed: bool,
    pub right_dock_zone: ToolsDockMode,
    pub right_dock_floating_pos: egui::Pos2,
    pub iconic_flyout_panel: Option<PanelId>,
    pub floating_doc_tabs: Vec<usize>,
    pub show_bottom_inspector: bool,
    pub bottom_collapsed: bool,
    pub bottom_floating: bool,
    pub bottom_height: f32,
    #[cfg(test)]
    pub properties_collapse_rect: Option<egui::Rect>,
    #[cfg(test)]
    pub tools_drag_grip_rect: Option<egui::Rect>,
    #[cfg(test)]
    pub main_toolbar_grip_rect: Option<egui::Rect>,
    #[cfg(test)]
    pub main_toolbar_grip_drag_seen: bool,
    pub full_screen_canvas: bool,
    pub window_fullscreen: bool,
    pub panel_groups: Vec<PanelGroup>,
    pub next_panel_group_id: u64,
    /// Last UI time (seconds) an automatic workspace snapshot was written.
    pub last_persist: f64,
    /// Workspace hash written during the last snapshot.
    pub last_workspace_sig: u64,
    /// Document session revision signature written during the last snapshot.
    pub last_saved_doc_sig: u64,
    /// Last `firecraft:dirty` flag value pushed to the browser.
    pub last_dirty_flag: bool,
    pub dragging_panel: Option<PanelId>,
    pub dragging_group: Option<u64>,
    pub panel_title_rects: Vec<(u64, egui::Rect)>,
    /// Screen rects of floating panel windows recorded by the previous frame;
    /// used by the canvas to ignore presses aimed at a floating window.
    pub floating_window_rects: Vec<egui::Rect>,
    /// Open tool-group flyout: flattened group index and screen anchor.
    pub tool_flyout: Option<(usize, egui::Pos2)>,
    /// Nodes placed by the Pen tool before the path is committed.
    pub pen_nodes: Vec<Vec2>,
    /// Vertices placed by the Polygon Lasso tool before closing the selection loop.
    pub polygon_lasso_nodes: Vec<Vec2>,
    /// Relative control handles for the in-progress Pen contour.
    pub pen_handles: Vec<PathHandles>,
    /// Anchor currently receiving a Pen drag handle, until its pointer release.
    pub pen_drag_anchor: Option<usize>,
    /// Ask the canvas to take keyboard focus after a tab/view activation.
    pub focus_canvas: bool,
    pub workspace_preset: &'static str,
    pub anim_playing: bool,
    /// Ping-pong playback direction (true = forward).
    pub anim_ping_forward: bool,
    pub anim_last_tick: f64,
    pub anim_fps: u32,
    pub anim_loop_mode: crate::doc::AnimationLoopMode,
    /// Overrides the auto-detected AI request dialect; `None` = detect from URL.
    pub ai_style_override: Option<crate::ai_models::AiApiStyle>,
    pub tween_frames: usize,
    pub tween_easing: crate::doc::EasingKind,
    pub tween_delta: Vec2,
    pub tween_end_opacity: f32,
    pub tween_end_scale: f32,
    pub prop_aspect_lock: bool,
    pub new_url_input: String,
    #[allow(dead_code)]
    pub rename_page_idx: Option<usize>,
    #[allow(dead_code)]
    pub rename_page_buf: String,
    #[allow(dead_code)]
    pub inline_text_edit_obj: Option<usize>,
    /// True on the frame the inline editor was opened, so it can grab focus
    /// and receive typed text immediately (the canvas is an egui widget, so
    /// the usual "pointer not over egui" guard would never fire).
    pub inline_text_edit_just_opened: bool,
    pub smart_guides_lines: Vec<(Vec2, Vec2)>,
    pub textures: TextureCache,
    pub logo_tex: Option<egui::TextureHandle>,
    pub frames: u32,
    pub screenshot_path: Option<String>,
    pub screenshot_saved: bool,
    pub show_rulers: bool,
    pub ruler_unit: RulerUnit,
    pub show_grid: bool,
    pub snap_to_grid: bool,
    pub snap_to_guides: bool,
    pub snap_to_objects: bool,
    /// On touch-capable devices, snap rotation drags near common angles.
    pub snap_rotation_angles: bool,
    /// Snap distance in screen pixels (scaled by zoom).
    pub snap_tolerance: f32,
    /// Whether canvas edges and centre are snap targets alongside guides.
    pub snap_to_canvas_center: bool,
    /// Subdivision of the raster Distort mesh (1 = four corners).
    pub distort_grid: usize,
    pub show_guides: bool,
    pub show_slices: bool,
    /// Colored slice/hotspot overlay fills (View > Slice Overlay).
    pub show_slice_overlay: bool,
    /// Selection edges overlay for every object (View > Edges, Ctrl+H).
    pub show_edges: bool,
    /// egui tooltips master switch (View > Tooltips).
    pub show_tooltips: bool,
    /// File > File Info dialog visibility.
    pub show_file_info: bool,
    /// Session templates saved via File > Save As Template (name, document).
    pub user_templates: Vec<(String, crate::doc::Document)>,
    pub infinite_canvas: bool,
    pub onion_skin: bool,
    pub align_to_canvas: bool,
    pub font_catalog: crate::fonts::FontCatalog,
    pub space_mode: String,
    pub alt_hand_pan: bool,
    pub canvas_size: Vec2,
    /// Set when a view should be fitted once the canvas rect is known. Consumed at the top of
    /// the next canvas frame, after `canvas_size` is set to the live rect, so the fit always
    /// uses the real available size. Also set on launch so the canvas opens fitted.
    pub pending_fit: bool,
    pub viewport_preset_initialized: bool,
    pub last_viewport_size: Option<Vec2>,
    pub cursor_doc_pos: Option<Vec2>,
    pub brush_size: f32,
    /// Soft edge width as a fraction of the brush radius (0 = hard edge).
    pub brush_feather: f32,
    /// Brush stroke opacity in 0.0..=1.0.
    pub brush_opacity: f32,
    /// Krita-inspired per-dab flow accumulation in 0.05..=1.0.
    pub brush_flow: f32,
    pub stroke_smoothing: f32,
    pub brush_pressure_size: bool,
    pub brush_pressure_opacity: bool,
    pub brush_pressure_flow: bool,
    /// Krita-inspired dab spacing as a fraction of brush diameter (0.05..=2.0).
    pub brush_spacing: f32,
    /// Krita-inspired deterministic dab scatter radius factor (0.0..=2.0).
    pub brush_scatter: f32,
    /// Brush tip rotation angle in degrees (0.0..=360.0).
    pub brush_angle_deg: f32,
    /// Brush tip roundness / aspect ratio (0.1..=1.0; 1.0 = circle/square).
    pub brush_roundness: f32,
    /// Active brush preset label shown in the Brush Properties inspector.
    pub brush_preset_name: String,
    pub freeform_strength: f32,
    pub brush_shape: BrushShape,
    /// Soft edge width as a fraction of the eraser radius (0 = hard edge).
    pub eraser_feather: f32,
    pub eraser_magic_mode: bool,
    pub wand_tolerance: u8,
    pub wand_contiguous: bool,
    pub magic_eraser_preview: bool,
    pub magic_eraser_feather: u8,
    pub magic_eraser_filter: u8,
    pub eraser_shape: BrushShape,
    /// Sampled clone source point for the Rubber Stamp tool (Alt+Click).
    pub stamp_source: Option<Vec2>,
    /// Offset between destination cursor and clone source during a Stamp stroke.
    pub stamp_offset: Option<Vec2>,
    /// Keep the Rubber Stamp source offset aligned across separate strokes (CS6 Source Aligned).
    pub stamp_aligned: bool,
    pub grid_size: f32,
    /// Minor lines drawn between two grid cells (the CS6 subdivisions).
    pub grid_subdivisions: u32,
    pub grid_color: Color32,
    pub eraser_stroke_orig_alpha: Vec<u8>,
    pub eraser_stroke_max_strength: Vec<f32>,
    pub polygon_sides: u32,
    pub star_ratio: f32,
    /// Active shape variant for newly drawn Hotspots (Rectangle / Circle / Polygon).
    pub hotspot_shape: HotspotShape,
    pub current_path: Option<PathBuf>,
    pub recent_files: Vec<PathBuf>,
    pub show_new_dialog: bool,
    pub show_canvas_size_dialog: bool,
    /// "Save Current" workspace dialog: open flag, label being edited, and the
    /// committed label shown in the presets menu.
    pub show_save_workspace_dialog: bool,
    pub workspace_label_draft: String,
    pub workspace_label: String,
    pub saved_workspaces: Vec<SavedWorkspace>,
    pub show_image_size_dialog: bool,
    pub image_size_resample: bool,
    pub show_preferences_dialog: bool,
    pub prefs_tab: usize,
    pub prefs_import_json: String,
    pub prefs_draft_theme: ThemeMode,
    pub prefs_draft_grid: f32,
    pub prefs_draft_grid_subdiv: u32,
    pub prefs_draft_snap_grid: bool,
    pub prefs_draft_snap_guides: bool,
    pub prefs_draft_snap_objects: bool,
    pub prefs_draft_snap_rotation_angles: bool,
    pub prefs_draft_align_canvas: bool,
    pub show_image_preview_dialog: bool,
    pub preview_draft_format: String,
    pub preview_draft_quality: u8,
    pub preview_draft_scale: f32,
    pub show_shortcuts_dialog: bool,
    pub shortcuts_filter: String,
    pub show_html_setup_dialog: bool,
    pub show_page_setup_dialog: bool,
    pub show_print_dialog: bool,
    pub html_setup: crate::formats::HtmlExportOptions,
    pub page_setup: PageSetupConfig,
    pub print_config: PrintConfig,
    pub installed_printers: Vec<String>,
    pub style_library: crate::doc::StyleLibrary,
    pub selected_style_idx: Option<usize>,
    pub selected_effect_idx: Option<usize>,
    pub api_config: crate::api_server::ApiAccessConfig,
    #[cfg(not(target_arch = "wasm32"))]
    pub api_server: Option<crate::api_server::ApiServerHandle>,
    pub intel_subtab: usize,
    pub rag_enabled: bool,
    pub rag_knowledge_dir: String,
    pub rag_max_snippets: usize,
    pub memory_entries: Vec<String>,
    pub memory_draft: String,
    pub mcp_third_party_servers: Vec<(String, String, bool)>,
    pub mcp_name_draft: String,
    pub mcp_endpoint_draft: String,
    pub show_find_replace: bool,
    pub show_commands_dialog: bool,
    pub show_about_dialog: bool,
    pub show_support_ticket_dialog: bool,
    pub ticket_queue: Vec<SupportTicketDraft>,
    pub editing_ticket_id: Option<u64>,
    pub notifications: Vec<AppNotification>,
    pub next_support_id: u64,
    pub show_update_dialog: bool,
    pub show_pwa_install_dialog: bool,
    pub show_brush_studio: bool,
    pub show_animation_studio: bool,
    pub show_image_upscaler: bool,
    pub upscale_options: upscale::UpscaleOptions,
    pub bridge_target_app: String,
    pub bridge_items: Vec<BridgeTransferItem>,
    pub next_bridge_item_id: u64,
    pub bridge_import_draft: String,
    pub file_info_author: String,
    pub file_info_description: String,
    pub file_info_keywords: String,
    pub file_info_copyright: String,
    pub show_img2svg_studio: bool,
    pub img2svg_options: crate::app::vectorize::TraceOptions,
    pub img2svg_hide_source: bool,
    pub img2svg_last_svg: String,
    pub img2svg_last_count: usize,
    pub custom_shapes: Vec<CustomShapeItem>,
    pub next_custom_shape_id: u64,
    pub shapes_search: String,
    pub dragged_shape: Option<DraggedShape>,
    pub shapes_panel_rect: Option<egui::Rect>,
    pub shapes_import_pending: bool,
    pub pending_eyedropper: Option<(EyedropperTarget, Tool)>,
    pub pending_close_tab: Option<usize>,
    /// Remaining tabs in a multi-tab close, already ordered highest index first so an earlier
    /// close cannot invalidate the next target.
    pub pending_close_tabs: Vec<usize>,
    /// A tab close waiting on the Save As browser. Cleared if the browser is cancelled so an
    /// unsaved document is never discarded by accident.
    pub pending_close_after_save: Option<usize>,
    /// The quit flow is waiting for one or more Save As choices before it can close the app.
    pub pending_quit_after_save: bool,
    pub show_quit_confirm: bool,
    /// The latest error from the Save All & Quit action, shown in its confirmation dialog.
    pub quit_save_error: Option<String>,
    /// The user explicitly discarded unsaved work. The next OS close request must be honored
    /// instead of being cancelled by the unsaved-work interceptor.
    pub allow_close: bool,
    pub update_status: String,
    pub update_latest_version: Option<String>,
    pub update_release_url: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub update_download_url: Option<String>,
    #[cfg(not(target_arch = "wasm32"))]
    pub update_download_progress: Option<f32>,
    pub find_query: String,
    pub replace_query: String,
    pub find_replace_mode: FindReplaceMode,
    pub find_color: Color32,
    pub replace_color: Color32,
    pub find_case_sensitive: bool,
    pub saved_commands: Vec<String>,
    pub new_command_name: String,
    pub new_doc_width: f32,
    pub new_doc_height: f32,
    pub canvas_unit: constants::CanvasSizeUnit,
    pub canvas_anchor: constants::CanvasAnchor,
    pub canvas_constrain: bool,
    pub canvas_size_original: (f32, f32),
    pub new_doc_dpi: u32,
    /// Staged Resolution for the Canvas Size dialog; committed only on Apply so
    /// Cancel really cancels.
    pub canvas_dpi_draft: u32,
    /// User-saved canvas size presets from the Canvas Size dialog
    /// (name, width px, height px); persisted with the session snapshot.
    pub custom_canvas_presets: Vec<(String, f32, f32)>,
    /// Name field for saving the current draft as a custom canvas preset.
    pub canvas_preset_name_draft: String,
    pub new_doc_bg: [f32; 3],
    pub new_doc_transparent: bool,
    pub show_file_dialog: bool,
    pub file_dialog_needs_position: bool,
    pub file_dialog_last_viewport_size: Option<Vec2>,
    pub file_mode: FileMode,
    pub file_dialog_dir: PathBuf,
    pub file_dialog_entries: Vec<PathBuf>,
    pub file_dialog_name: String,
    pub file_dialog_export_quality: u8,
    pub file_dialog_export_transparent_bg: bool,
    /// Export scale in percent (25-400); 100 = same size as the page.
    pub file_dialog_export_scale: u16,
    pub file_dialog_address: String,
    pub file_dialog_filter: String,
    pub file_dialog_type_filter: usize,
    pub clipboard: Option<Obj>,
    pub clipboard_set: Vec<Obj>,
    /// Fingerprint `(width, height, fnv1a_hash)` of the last RGBA image written to the system
    /// clipboard by FireCraft, so pasting back into FireCraft preserves internal objects while
    /// external clipboard images still take precedence.
    pub clipboard_image_hash: Option<(u32, u32, u64)>,
    /// Object identities captured while a browser clipboard write is pending for Cut.
    #[cfg(target_arch = "wasm32")]
    pub pending_browser_cut: Vec<(usize, usize, Obj)>,
    #[cfg(target_arch = "wasm32")]
    pub pending_browser_bitmap_cut: Option<(BitmapSelection, Obj)>,
    /// Active pixel-level marquee/lasso/wand selection targeting a `Shape::Bitmap`.
    pub bitmap_selection: Option<BitmapSelection>,
    /// Selected stop index in the Properties inspector gradient ramp editor.
    /// Last selection saved with Select > Save Selection.
    pub saved_selection: Option<SavedSelection>,
    /// Last bitmap selection saved via Modify > Selective JPEG > Save Selection as JPEG Mask.
    pub selective_jpeg_mask: Option<BitmapSelection>,
    pub selected_gradient_stop: usize,
    pub last_effect: Option<LiveEffect>,
    pub ai_base_url: String,
    pub ai_model: String,
    pub ai_key: String,
    pub ai_system_prompt: String,
    pub ai_temperature: f32,
    pub ai_max_tokens: u32,
    pub ai_max_history_turns: usize,
    pub ai_prompt: String,
    pub ai_status: String,
    pub ai_rx: Option<std::sync::mpsc::Receiver<Result<String, String>>>,
    pub show_ai_settings: bool,
    pub ai_chat_open: bool,
    pub code_workspace: crate::panels::CodeWorkspaceState,
    pub ai_chat_messages: Vec<AiChatTurn>,
    pub ai_context_scope: AiContextScope,
    pub ai_include_context: bool,
    pub show_welcome: bool,
    pub dont_show_welcome_again: bool,
    /// OpenColorIO color management state.
    pub ocio: crate::ocio::OcioState,
    /// Color management dialog visibility.
    pub show_color_management_dialog: bool,
    /// Host protocol: the app has announced itself ready to the WebOS shell.
    #[cfg(target_arch = "wasm32")]
    pub host_ready_sent: bool,
}

impl FireCraft {
    pub fn new(screenshot_path: Option<String>) -> Self {
        // Fresh sessions follow the OS (System Theme): light where the system
        // is light, CS6 Charcoal where it is dark. CS6 Classic Light, CS6
        // Charcoal Dark and Custom stay one click away in the header/Window
        // menu, and a persisted choice always wins over this default.
        let theme_mode = ThemeMode::System;
        let custom_palette = theme::DARK;
        let palette = theme::resolve(theme_mode, &custom_palette);
        let mut initial_doc = Document::new(constants::DEFAULT_WIDTH, constants::DEFAULT_HEIGHT);
        // Pre-first-frame fallback zoom; the first canvas frame fits the page to the live
        // canvas rect via `pending_fit` (set below), so this is only seen for one frame.
        initial_doc.zoom = 0.50;
        let mut app = Self {
            ctx: Context::default(),
            file_io: Box::new(files::FormatFileService),
            sessions: vec![crate::session::DocumentSession::new(
                crate::session::SessionId(1),
                initial_doc,
            )],
            active_session: 0,
            next_session_id: 2,
            doc_tab_history: vec![0],
            theme_mode,
            custom_palette,
            palette,
            show_custom_theme_dialog: false,
            clipboard_prefill: None,
            view_mode: CanvasViewMode::Original,
            show_canvas_preview: false,
            preview_overlay_mode: PreviewOverlayMode::default(),
            preview_reference: None,
            preview_reference_tex: None,
            preview_reference_pending: false,
            tool: Tool::Select,
            previous_tool: None,
            fill: Color32::from_rgb(56, 132, 244),
            stroke: Color32::from_rgb(24, 24, 28),
            swatches: colors::swatch_grid(),
            selected: None,
            selected_set: Vec::new(),
            selected_path_nodes: Vec::new(),
            selected_group_path: Vec::new(),
            selected_extra_layers: Vec::new(),
            selected_layer: 0,
            context_menu_pos: None,
            show_command_palette: false,
            component_catalog_mode: false,
            palette_filter: String::new(),
            show_mcp_dialog: false,
            mcp_enabled: false,
            mcp_input: r#"{"jsonrpc":"2.0","id":1,"method":"tools/list"}"#.to_string(),
            mcp_output: String::new(),
            drag: None,
            rotate_pivot: Vec2::ZERO,
            rotate_start_angle: 0.0,
            rotate_last_angle: 0.0,
            last_open_url: std::cell::Cell::new(None),
            status: "Ready — FireCraft".to_string(),
            error_history: Vec::new(),
            show_error_history: false,

            layers_tab: 2,

            library_tab: 2,
            bottom_tab: 0,
            color_tab: 0,
            color_subtab: 0,
            active_menu: None,
            active_menu_item: 0,
            show_main_toolbar: true,
            show_tools_dock: true,
            tools_collapsed: false,
            tools_zone: ToolsDockMode::Left,
            tools_floating_pos: egui::pos2(12.0, 96.0),
            show_right_dock: true,
            right_dock_collapsed: false,
            right_dock_zone: ToolsDockMode::Right,
            right_dock_floating_pos: egui::pos2(860.0, 96.0),
            iconic_flyout_panel: None,
            floating_doc_tabs: Vec::new(),
            show_bottom_inspector: true,
            bottom_collapsed: false,
            bottom_floating: false,
            bottom_height: 134.0,
            #[cfg(test)]
            properties_collapse_rect: None,
            #[cfg(test)]
            tools_drag_grip_rect: None,
            #[cfg(test)]
            main_toolbar_grip_rect: None,
            #[cfg(test)]
            main_toolbar_grip_drag_seen: false,
            full_screen_canvas: false,
            window_fullscreen: false,
            // Expanded Mode is the default workspace: one right dock with five
            // stacked tab-groups, the full main toolbar, and the Properties inspector.
            panel_groups: Self::default_panel_groups(),
            next_panel_group_id: 100,
            last_persist: 0.0,
            last_workspace_sig: 0,
            last_saved_doc_sig: 0,
            last_dirty_flag: false,
            dragging_panel: None,
            dragging_group: None,
            panel_title_rects: Vec::new(),
            floating_window_rects: Vec::new(),
            tool_flyout: None,
            pen_nodes: Vec::new(),
            polygon_lasso_nodes: Vec::new(),
            pen_handles: Vec::new(),
            pen_drag_anchor: None,
            focus_canvas: false,
            workspace_preset: "Expanded Mode",
            anim_playing: false,
            anim_ping_forward: true,
            anim_last_tick: 0.0,
            anim_fps: 12,
            anim_loop_mode: crate::doc::AnimationLoopMode::Loop,
            ai_style_override: None,
            tween_frames: 6,
            tween_easing: crate::doc::EasingKind::EaseInOut,
            tween_delta: Vec2::new(120.0, 0.0),
            tween_end_opacity: 1.0,
            tween_end_scale: 1.0,
            prop_aspect_lock: false,
            new_url_input: "https://github.com/aliasfoxkde/FireCraft".to_string(),
            rename_page_idx: None,
            rename_page_buf: String::new(),
            inline_text_edit_obj: None,
            inline_text_edit_just_opened: false,
            smart_guides_lines: Vec::new(),
            textures: TextureCache::new(),
            logo_tex: None,
            frames: 0,
            screenshot_path,
            screenshot_saved: false,
            show_rulers: true,
            ruler_unit: RulerUnit::Pixels,
            show_grid: false,
            snap_to_grid: false,
            snap_to_guides: true,
            snap_to_objects: true,
            snap_rotation_angles: true,
            snap_tolerance: 6.0,
            snap_to_canvas_center: true,
            distort_grid: 1,
            show_guides: true,
            show_slices: true,
            show_slice_overlay: true,
            show_edges: false,
            show_tooltips: true,
            show_file_info: false,
            user_templates: Vec::new(),
            pending_fit: true,
            viewport_preset_initialized: false,
            last_viewport_size: None,
            infinite_canvas: false,
            onion_skin: false,
            align_to_canvas: false,
            font_catalog: {
                let mut fc = crate::fonts::FontCatalog::new();
                fc.discover_system_fonts();
                fc
            },
            space_mode: "Evenly".to_string(),
            alt_hand_pan: false,
            canvas_size: Vec2::new(980.0, 660.0),
            cursor_doc_pos: None,
            brush_size: constants::BRUSH_SIZE_DEFAULT,
            brush_feather: 0.25,
            brush_opacity: 1.0,
            brush_flow: 1.0,
            stroke_smoothing: 0.0,
            brush_pressure_size: true,
            brush_pressure_opacity: false,
            brush_pressure_flow: false,
            brush_spacing: 0.25,
            brush_scatter: 0.0,
            brush_angle_deg: 0.0,
            brush_roundness: 1.0,
            brush_preset_name: "Soft Round".to_string(),
            freeform_strength: 0.75,
            brush_shape: BrushShape::Round,
            eraser_feather: 0.2,
            eraser_magic_mode: false,
            wand_tolerance: 32,
            wand_contiguous: true,
            magic_eraser_preview: false,
            magic_eraser_feather: 0,
            magic_eraser_filter: 0,
            eraser_shape: BrushShape::Round,
            stamp_source: None,
            stamp_offset: None,
            stamp_aligned: true,
            grid_size: 20.0,
            grid_subdivisions: 4,
            grid_color: Color32::from_rgb(138, 146, 160),
            eraser_stroke_orig_alpha: Vec::new(),
            eraser_stroke_max_strength: Vec::new(),
            polygon_sides: 5,
            star_ratio: 0.48,
            hotspot_shape: HotspotShape::Rectangle,
            current_path: None,
            recent_files: Vec::new(),
            show_new_dialog: false,
            show_canvas_size_dialog: false,
            show_save_workspace_dialog: false,
            workspace_label_draft: String::new(),
            workspace_label: "Expanded Mode".to_string(),
            saved_workspaces: Vec::new(),
            show_image_size_dialog: false,
            image_size_resample: true,
            show_preferences_dialog: false,
            prefs_tab: 0,
            prefs_import_json: String::new(),
            prefs_draft_theme: ThemeMode::Dark,
            prefs_draft_grid: 20.0,
            prefs_draft_grid_subdiv: 4,
            prefs_draft_snap_grid: true,
            prefs_draft_snap_guides: true,
            prefs_draft_snap_objects: true,
            prefs_draft_snap_rotation_angles: true,
            prefs_draft_align_canvas: false,
            show_image_preview_dialog: false,
            preview_draft_format: "PNG32".to_string(),
            preview_draft_quality: 85,
            preview_draft_scale: 100.0,
            show_shortcuts_dialog: false,
            shortcuts_filter: String::new(),
            show_html_setup_dialog: false,
            show_page_setup_dialog: false,
            show_print_dialog: false,
            html_setup: crate::formats::HtmlExportOptions::default(),
            page_setup: PageSetupConfig::default(),
            print_config: PrintConfig::default(),
            installed_printers: vec![
                "System Default Printer".to_string(),
                "Save as PDF".to_string(),
            ],
            style_library: crate::doc::StyleLibrary::DarkChrome,
            selected_style_idx: None,
            selected_effect_idx: None,
            api_config: crate::api_server::ApiAccessConfig::default(),
            #[cfg(not(target_arch = "wasm32"))]
            api_server: None,
            intel_subtab: 0,
            rag_enabled: true,
            rag_knowledge_dir: "docs/".to_string(),
            rag_max_snippets: 10,
            memory_entries: crate::panels::builtin_knowledge_entries(),
            memory_draft: String::new(),
            mcp_third_party_servers: Vec::new(),
            mcp_name_draft: String::new(),
            mcp_endpoint_draft: String::new(),
            show_find_replace: false,
            show_commands_dialog: false,
            show_about_dialog: false,
            show_support_ticket_dialog: false,
            ticket_queue: Vec::new(),
            editing_ticket_id: None,
            notifications: Vec::new(),
            next_support_id: 1,
            show_update_dialog: false,
            show_pwa_install_dialog: false,
            show_brush_studio: false,
            show_animation_studio: false,
            show_image_upscaler: false,
            upscale_options: upscale::UpscaleOptions::default(),
            bridge_target_app: "VectorCraft".to_string(),
            bridge_items: Vec::new(),
            next_bridge_item_id: 1,
            bridge_import_draft: String::new(),
            file_info_author: String::new(),
            file_info_description: String::new(),
            file_info_keywords: String::new(),
            file_info_copyright: String::new(),
            show_img2svg_studio: false,
            img2svg_options: crate::app::vectorize::TraceOptions::default(),
            img2svg_hide_source: false,
            img2svg_last_svg: String::new(),
            img2svg_last_count: 0,
            custom_shapes: Vec::new(),
            next_custom_shape_id: 1,
            shapes_search: String::new(),
            dragged_shape: None,
            shapes_panel_rect: None,
            shapes_import_pending: false,
            pending_eyedropper: None,
            pending_close_tab: None,
            pending_close_tabs: Vec::new(),
            pending_close_after_save: None,
            pending_quit_after_save: false,
            show_quit_confirm: false,
            quit_save_error: None,
            allow_close: false,
            update_status: format!(
                "Current version: v{}",
                crate::product_copy::display_version()
            ),
            update_latest_version: None,
            update_release_url: Some(
                "https://github.com/aliasfoxkde/FireCraft/releases/latest".to_string(),
            ),
            #[cfg(not(target_arch = "wasm32"))]
            update_download_url: None,
            #[cfg(not(target_arch = "wasm32"))]
            update_download_progress: None,
            find_query: String::new(),
            replace_query: String::new(),
            find_replace_mode: FindReplaceMode::Text,
            find_color: Color32::from_rgb(232, 163, 61),
            replace_color: Color32::from_rgb(56, 152, 255),
            find_case_sensitive: true,
            saved_commands: vec![
                "Add Drop Shadow Card".to_string(),
                "Add Picture Frame".to_string(),
                "Distribute 3×3 Guides".to_string(),
                "Convert Selection to Grayscale".to_string(),
                "Create Slice from Selection".to_string(),
            ],
            new_command_name: String::new(),
            new_doc_width: constants::DEFAULT_WIDTH,
            new_doc_height: constants::DEFAULT_HEIGHT,
            canvas_unit: constants::CanvasSizeUnit::Pixels,
            canvas_anchor: constants::CanvasAnchor::CENTER,
            canvas_constrain: false,
            canvas_size_original: (constants::DEFAULT_WIDTH, constants::DEFAULT_HEIGHT),
            new_doc_dpi: constants::EXPORT_DEFAULT_DPI,
            canvas_dpi_draft: constants::EXPORT_DEFAULT_DPI,
            custom_canvas_presets: Vec::new(),
            canvas_preset_name_draft: String::new(),
            new_doc_bg: [1.0, 1.0, 1.0],
            new_doc_transparent: false,
            show_file_dialog: false,
            file_dialog_needs_position: true,
            file_dialog_last_viewport_size: None,
            file_mode: FileMode::Open,
            file_dialog_dir: std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")),
            file_dialog_entries: Vec::new(),
            file_dialog_name: String::new(),
            file_dialog_export_quality: 90,
            file_dialog_export_transparent_bg: false,
            file_dialog_export_scale: 100,
            file_dialog_address: String::new(),
            file_dialog_filter: String::new(),
            file_dialog_type_filter: 0,
            clipboard: None,
            clipboard_set: Vec::new(),
            clipboard_image_hash: None,
            #[cfg(target_arch = "wasm32")]
            pending_browser_cut: Vec::new(),
            #[cfg(target_arch = "wasm32")]
            pending_browser_bitmap_cut: None,
            bitmap_selection: None,
            saved_selection: None,
            selective_jpeg_mask: None,
            selected_gradient_stop: 0,
            last_effect: None,
            ai_base_url: std::env::var("FIRECRAFT_AI_BASE_URL")
                .unwrap_or_else(|_| "https://api.openai.com/v1".to_string()),
            ai_model: std::env::var("FIRECRAFT_AI_MODEL").unwrap_or_default(),
            ai_key: String::new(),
            ai_system_prompt: "You are FireCraft's design assistant. Answer concisely and use the supplied editor context. Never claim to have changed the document.".to_string(),
            ai_temperature: 0.7,
            ai_max_tokens: 1024,
            ai_max_history_turns: 16,
            ai_prompt: String::new(),
            ai_status: "Configure an OpenAI-compatible endpoint to enable AI assistance."
                .to_string(),
            ai_rx: None,
            show_ai_settings: false,
            ai_chat_open: false,
            code_workspace: crate::panels::CodeWorkspaceState::default(),
            ai_chat_messages: Vec::new(),
            ai_context_scope: AiContextScope::Selection,
            ai_include_context: true,
            show_welcome: false,
            dont_show_welcome_again: false,
            ocio: crate::ocio::OcioState::new(),
            show_color_management_dialog: false,
            #[cfg(target_arch = "wasm32")]
            host_ready_sent: false,
        };
        app.create_default_button_symbol();
        #[cfg(not(test))]
        app.bootstrap_portable_config();
        app
    }

    pub fn default_panel_groups() -> Vec<PanelGroup> {
        vec![
            PanelGroup {
                id: 1,
                tabs: vec![
                    PanelId::Optimize,
                    PanelId::History,
                    PanelId::Align,
                    PanelId::Path,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 202.0,
                floating_pos: egui::pos2(740.0, 62.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 2,
                tabs: vec![
                    PanelId::Layers,
                    PanelId::Pages,
                    PanelId::States,
                    PanelId::Styles,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 210.0,
                floating_pos: egui::pos2(740.0, 270.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 3,
                tabs: vec![
                    PanelId::ColorPalette,
                    PanelId::ColorMixer,
                    PanelId::Swatches,
                    PanelId::CssProperties,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                // Tallest tab wins (Color Palette content) so no tab clips.
                body_height: 208.0,
                floating_pos: egui::pos2(740.0, 440.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 4,
                tabs: vec![
                    PanelId::AutoShapes,
                    PanelId::ImageEditing,
                    PanelId::Behaviors,
                    PanelId::Info,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 256.0,
                floating_pos: egui::pos2(740.0, 600.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 5,
                tabs: vec![
                    PanelId::SpecialChars,
                    PanelId::DocumentLibrary,
                    PanelId::Url,
                    PanelId::AutoShapeProps,
                ],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 212.0,
                floating_pos: egui::pos2(740.0, 720.0),
                floating_width: 286.0,
                stack_parent: None,
            },
        ]
    }

    pub fn dual_column_groups() -> Vec<PanelGroup> {
        // Exact dual-column right dock
        vec![
            // Inner Right Column
            PanelGroup {
                id: 11,
                tabs: vec![PanelId::Swatches],
                active_tab: 0,
                zone: DockZone::RightInner,
                collapsed: false,
                body_height: 142.0,
                floating_pos: egui::pos2(680.0, 62.0),
                floating_width: 268.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 12,
                tabs: vec![PanelId::ColorPalette, PanelId::ColorMixer, PanelId::Info],
                active_tab: 0,
                zone: DockZone::RightInner,
                collapsed: false,
                body_height: 175.0,
                floating_pos: egui::pos2(680.0, 232.0),
                floating_width: 268.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 13,
                tabs: vec![PanelId::Align],
                active_tab: 0,
                zone: DockZone::RightInner,
                collapsed: false,
                body_height: 158.0,
                floating_pos: egui::pos2(680.0, 434.0),
                floating_width: 268.0,
                stack_parent: None,
            },
            // Outer Right Column
            PanelGroup {
                id: 14,
                tabs: vec![PanelId::Optimize, PanelId::History, PanelId::Path],
                active_tab: 2,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 316.0,
                floating_pos: egui::pos2(960.0, 62.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 15,
                tabs: vec![PanelId::Pages, PanelId::States, PanelId::Layers],
                active_tab: 2,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 220.0,
                floating_pos: egui::pos2(960.0, 274.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 16,
                tabs: vec![PanelId::Styles],
                active_tab: 0,
                zone: DockZone::RightOuter,
                collapsed: false,
                body_height: 210.0,
                floating_pos: egui::pos2(960.0, 440.0),
                floating_width: 286.0,
                stack_parent: None,
            },
            PanelGroup {
                id: 17,
                tabs: vec![
                    PanelId::SpecialChars,
                    PanelId::ImageEditing,
                    PanelId::AutoShapes,
                    PanelId::AutoShapeProps,
                    PanelId::DocumentLibrary,
                    PanelId::CommonLibrary,
                    PanelId::Url,
                    PanelId::Behaviors,
                    PanelId::CssProperties,
                ],
                active_tab: 2,
                zone: DockZone::RightOuter,
                collapsed: false,
                // Tallest tab wins (Path panel rows) so no tab clips.
                body_height: 260.0,
                floating_pos: egui::pos2(960.0, 564.0),
                floating_width: 286.0,
                stack_parent: None,
            },
        ]
    }

    pub fn all_panels_floating_groups() -> Vec<PanelGroup> {
        // Exact multi-column snapped floating panels
        let mut groups = Self::dual_column_groups();
        let floating_specs: &[(u64, PanelId, f32, f32, f32)] = &[
            (21, PanelId::ColorMixer, 290.0, 68.0, 128.0),
            (22, PanelId::Info, 290.0, 224.0, 96.0),
            (23, PanelId::Url, 290.0, 348.0, 110.0),
            (24, PanelId::Behaviors, 290.0, 486.0, 110.0),
            (25, PanelId::ImageEditing, 536.0, 68.0, 152.0),
            (26, PanelId::SpecialChars, 536.0, 248.0, 134.0),
            (27, PanelId::CommonLibrary, 536.0, 410.0, 118.0),
            (28, PanelId::AutoShapeProps, 74.0, 540.0, 108.0),
        ];
        for &(gid, pid, x, y, h) in floating_specs {
            for g in &mut groups {
                g.tabs.retain(|&t| t != pid);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
            groups.retain(|g| !g.tabs.is_empty());
            groups.push(PanelGroup {
                id: gid,
                tabs: vec![pid],
                active_tab: 0,
                zone: DockZone::Floating,
                collapsed: false,
                body_height: h,
                floating_pos: egui::pos2(x, y),
                floating_width: 236.0,
                stack_parent: None,
            });
        }
        groups
    }

    pub fn apply_workspace_preset(&mut self, preset: &'static str) {
        self.workspace_preset = preset;
        match preset {
            "Expanded Mode" => {
                let toolbar_floating = egui::Id::unique("main_toolbar_floating");
                let toolbar_position = egui::Id::unique("main_toolbar_floating_pos");
                self.ctx.data_mut(|data| {
                    data.insert_temp(toolbar_floating, false);
                    data.insert_temp(toolbar_position, egui::pos2(90.0, 68.0));
                });
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = false;
                self.tools_zone = ToolsDockMode::Left;
                self.tools_floating_pos = egui::pos2(12.0, 96.0);
                self.show_right_dock = true;
                self.right_dock_collapsed = false;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = false;
                self.panel_groups = Self::default_panel_groups();
                self.status = "Workspace set to Expanded Mode (Single Right Dock)".to_string();
            }
            "CS6 Dual-Column" | "Dual-Column" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = false;
                self.show_right_dock = true;
                self.right_dock_collapsed = false;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = false;
                self.panel_groups = Self::dual_column_groups();
                self.status =
                    "Workspace set to Dual-Column Dock (Swatches/Color/Align + Optimize/Path/Layers)"
                        .to_string();
            }
            "All Panels Floating" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.show_right_dock = true;
                self.right_dock_collapsed = false;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.show_welcome = false;
                self.panel_groups = Self::all_panels_floating_groups();
                self.status =
                    "Opened all Window Panels (drag headers to snap, drag tabs to group, or click 📌 to dock)"
                        .to_string();
            }
            "Iconic Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = true;
                self.right_dock_collapsed = true;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = true;
                self.panel_groups = Self::default_panel_groups();
                self.status =
                    "Workspace set to Iconic Mode (click any dock icon to open flyout, or << to expand)"
                        .to_string();
            }
            "Iconic Mode With Panel Names" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = true;
                self.right_dock_collapsed = true;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = true;
                self.panel_groups = Self::default_panel_groups();
                self.status =
                    "Workspace set to Iconic Mode With Panel Names (click any row or << to expand)"
                        .to_string();
            }
            "Netbook Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.show_right_dock = false;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = false;
                self.pending_fit = true;
                self.status = "Workspace set to Netbook Mode".to_string();
            }
            "Tablet Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = true;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = true;
                self.right_dock_collapsed = true;
                self.right_dock_zone = ToolsDockMode::Right;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = true;
                self.bottom_collapsed = true;
                self.pending_fit = true;
                self.status =
                    "Workspace set to Tablet Mode (compact rail + iconic drawer)".to_string();
            }
            "Mobile Mode" => {
                self.full_screen_canvas = false;
                self.show_main_toolbar = false;
                self.show_tools_dock = true;
                self.tools_collapsed = true;
                self.tools_zone = ToolsDockMode::Left;
                self.show_right_dock = false;
                self.right_dock_collapsed = true;
                self.iconic_flyout_panel = None;
                self.show_bottom_inspector = false;
                self.pending_fit = true;
                self.status =
                    "Workspace set to Mobile Mode (max canvas + compact tools)".to_string();
            }
            "Full Screen" => {
                self.full_screen_canvas = false;
                self.toggle_full_screen_canvas();
            }
            _ => {}
        }
    }

    #[allow(dead_code)]
    pub fn is_panel_open(&self, id: PanelId) -> bool {
        self.panel_groups.iter().any(|g| g.tabs.contains(&id))
    }

    /// True when `id` is the active tab of an uncollapsed panel group in the visible right dock.
    pub fn is_panel_visible(&self, id: PanelId) -> bool {
        !self.full_screen_canvas
            && self.show_right_dock
            && self
                .panel_groups
                .iter()
                .any(|g| !g.collapsed && g.tabs.get(g.active_tab) == Some(&id))
    }

    #[allow(dead_code)]
    pub fn focus_or_open_panel(&mut self, id: PanelId) {
        self.full_screen_canvas = false;
        self.show_right_dock = true;
        for g in &mut self.panel_groups {
            if let Some(pos) = g.tabs.iter().position(|&t| t == id) {
                g.active_tab = pos;
                g.collapsed = false;
                self.status = format!("Focused {} panel", id.title());
                return;
            }
        }
        // Panel wasn't in any open group; add it as a new docked group or into the closest group
        let gid = self.next_panel_group_id;
        self.next_panel_group_id += 1;
        self.panel_groups.push(PanelGroup {
            id: gid,
            tabs: vec![id],
            active_tab: 0,
            zone: DockZone::RightOuter,
            collapsed: false,
            body_height: id.default_height(),
            floating_pos: egui::pos2(420.0, 96.0),
            floating_width: 272.0,
            stack_parent: None,
        });
        self.status = format!("Opened {} panel", id.title());
    }

    #[allow(dead_code)]
    pub fn toggle_panel_visibility(&mut self, id: PanelId) {
        if self.is_panel_open(id) {
            // If it's already the active tab of an expanded group, close it; otherwise focus it
            let already_active = self
                .panel_groups
                .iter()
                .any(|g| !g.collapsed && g.tabs.get(g.active_tab).copied() == Some(id));
            if already_active {
                self.close_panel(id);
            } else {
                self.focus_or_open_panel(id);
            }
        } else {
            self.focus_or_open_panel(id);
        }
    }

    pub fn close_panel(&mut self, id: PanelId) {
        for g in &mut self.panel_groups {
            if let Some(pos) = g.tabs.iter().position(|&t| t == id) {
                g.tabs.remove(pos);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        self.status = format!(
            "Closed {} panel (reopen anytime via Window menu)",
            id.title()
        );
    }

    pub fn ungroup_panel_to_floating(&mut self, id: PanelId, pos: egui::Pos2) {
        for g in &mut self.panel_groups {
            if g.tabs.len() == 1 && g.tabs[0] == id {
                g.zone = DockZone::Floating;
                g.floating_pos = pos;
                g.collapsed = false;
                self.status = format!(
                    "Undocked {} to Floating Window (drag edges to snap, or click 📌 to dock)",
                    id.title()
                );
                return;
            }
            if let Some(idx) = g.tabs.iter().position(|&t| t == id) {
                g.tabs.remove(idx);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        let gid = self.next_panel_group_id;
        self.next_panel_group_id += 1;
        self.panel_groups.push(PanelGroup {
            id: gid,
            tabs: vec![id],
            active_tab: 0,
            zone: DockZone::Floating,
            collapsed: false,
            body_height: id.default_height(),
            floating_pos: pos,
            floating_width: 274.0,
            stack_parent: None,
        });
        self.status = format!(
            "Split {} into a Floating Window (drag onto any panel's tab bar to re-group)",
            id.title()
        );
    }

    pub fn ungroup_panel_below(&mut self, id: PanelId) {
        let mut target_zone = DockZone::RightOuter;
        let mut insert_after = None;
        for (gi, g) in self.panel_groups.iter_mut().enumerate() {
            if g.tabs.len() > 1
                && let Some(ti) = g.tabs.iter().position(|&t| t == id)
            {
                g.tabs.remove(ti);
                if g.active_tab >= g.tabs.len() {
                    g.active_tab = g.tabs.len() - 1;
                }
                target_zone = g.zone;
                insert_after = Some(gi + 1);
                break;
            }
        }
        if let Some(ins) = insert_after {
            let gid = self.next_panel_group_id;
            self.next_panel_group_id += 1;
            let new_group = PanelGroup {
                id: gid,
                tabs: vec![id],
                active_tab: 0,
                zone: target_zone,
                collapsed: false,
                body_height: id.default_height(),
                floating_pos: egui::pos2(440.0, 120.0),
                floating_width: 274.0,
                stack_parent: None,
            };
            if ins <= self.panel_groups.len() {
                self.panel_groups.insert(ins, new_group);
            } else {
                self.panel_groups.push(new_group);
            }
            self.status = format!("Ungrouped {} into its own panel section", id.title());
        }
    }

    pub fn group_panel_into(&mut self, panel: PanelId, target_group_id: u64) {
        if self
            .panel_groups
            .iter()
            .any(|g| g.id == target_group_id && g.tabs.len() == 1 && g.tabs[0] == panel)
        {
            return;
        }
        // Remove `panel` from its current group
        for g in &mut self.panel_groups {
            if g.id != target_group_id
                && let Some(pos) = g.tabs.iter().position(|&t| t == panel)
            {
                g.tabs.remove(pos);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        // Add `panel` to `target_group_id`
        if let Some(target) = self
            .panel_groups
            .iter_mut()
            .find(|g| g.id == target_group_id)
        {
            if let Some(existing) = target.tabs.iter().position(|&t| t == panel) {
                target.active_tab = existing;
            } else {
                target.tabs.push(panel);
                target.active_tab = target.tabs.len() - 1;
            }
            target.collapsed = false;
            self.status = format!("Grouped {} into tab group", panel.title());
        }
    }

    pub fn merge_groups(&mut self, src_id: u64, dst_id: u64) {
        if src_id == dst_id {
            return;
        }
        let Some(src_idx) = self.panel_groups.iter().position(|g| g.id == src_id) else {
            return;
        };
        let src_tabs = self.panel_groups[src_idx].tabs.clone();
        self.panel_groups.remove(src_idx);
        for g in &mut self.panel_groups {
            if g.stack_parent == Some(src_id) {
                g.stack_parent = None;
            }
        }
        if let Some(dst) = self.panel_groups.iter_mut().find(|g| g.id == dst_id) {
            for t in src_tabs {
                if !dst.tabs.contains(&t) {
                    dst.tabs.push(t);
                }
            }
            dst.active_tab = dst.tabs.len().saturating_sub(1);
            dst.collapsed = false;
            self.status = "Merged panel groups".to_string();
        }
    }

    pub fn move_group_to_zone(
        &mut self,
        group_id: u64,
        zone: DockZone,
        floating_pos: Option<egui::Pos2>,
    ) {
        if let Some(g) = self.panel_groups.iter_mut().find(|g| g.id == group_id) {
            g.zone = zone;
            g.stack_parent = None;
            if let Some(pos) = floating_pos {
                g.floating_pos = pos;
            }
            let title = g
                .tabs
                .get(g.active_tab)
                .copied()
                .map(|t| t.title())
                .unwrap_or("Panel");
            self.status = match zone {
                DockZone::RightOuter => format!("Pinned {title} to Primary Right Dock"),
                DockZone::RightInner => format!("Pinned {title} to Secondary Inner-Right Dock"),
                DockZone::LeftInner => format!("Pinned {title} to Left Dock"),
                DockZone::Floating => format!("Undocked {title} to Floating Window"),
            };
        }
    }

    /// Pop out an entire panel group (all its tabs) into a floating window.
    pub fn popout_group_to_floating(&mut self, group_id: u64, pos: egui::Pos2) {
        if let Some(g) = self.panel_groups.iter_mut().find(|g| g.id == group_id) {
            g.zone = DockZone::Floating;
            g.floating_pos = pos;
            g.collapsed = false;
            g.stack_parent = None;
            self.status = "Popped out panel group to floating window".to_string();
        }
    }

    pub fn all_panels_collapsed(&self) -> bool {
        let mut has_any = false;
        for g in &self.panel_groups {
            if !g.tabs.is_empty() {
                has_any = true;
                if !g.collapsed {
                    return false;
                }
            }
        }
        has_any
    }

    pub fn toggle_collapse_all_panels(&mut self) {
        let next_collapsed = !self.all_panels_collapsed();
        self.collapse_all_panels(next_collapsed);
    }

    pub fn collapse_all_panels(&mut self, collapsed: bool) {
        for g in &mut self.panel_groups {
            g.collapsed = collapsed;
        }
        self.status = if collapsed {
            "Collapsed all panel groups (click any header arrow ▸ to expand)".to_string()
        } else {
            "Expanded all panel groups".to_string()
        };
    }

    /// Magnetically snaps a floating panel window (`group_id`) within 12px of other floating windows
    /// or the canvas/dock edges.
    pub fn panel_group_height(group: &PanelGroup) -> f32 {
        crate::panels::geometry::group_height(group.collapsed, group.body_height)
    }

    /// Stacks `child_id` directly above or below `target_id`. Stacked windows follow their root
    /// when it moves and are rendered as one visual column.
    pub fn stack_group(&mut self, child_id: u64, target_id: u64, below: bool) -> bool {
        if child_id == target_id {
            return false;
        }
        let Some((target_parent, target_pos, target_width, target_h)) = self
            .panel_groups
            .iter()
            .find(|g| g.id == target_id)
            .map(|g| {
                (
                    g.stack_parent,
                    g.floating_pos,
                    g.floating_width,
                    Self::panel_group_height(g),
                )
            })
        else {
            return false;
        };
        if below || target_parent.is_some() {
            if let Some(child) = self.panel_groups.iter_mut().find(|g| g.id == child_id) {
                child.stack_parent = Some(target_id);
                child.zone = DockZone::Floating;
                child.floating_pos =
                    crate::panels::geometry::stacked_below(crate::panels::geometry::Slot {
                        pos: target_pos,
                        size: Vec2::new(target_width, target_h),
                    });
                child.floating_width = target_width;
            }
            self.status = "Stacked panel below target window".to_string();
        } else {
            // Place the dragged group above the target and make the target its child. Only safe
            // when the target is a stack root; otherwise fall back to stacking below.
            let child_h = self
                .panel_groups
                .iter()
                .find(|g| g.id == child_id)
                .map(Self::panel_group_height)
                .unwrap_or(160.0);
            if let Some(child) = self.panel_groups.iter_mut().find(|g| g.id == child_id) {
                child.stack_parent = None;
                child.zone = DockZone::Floating;
                child.floating_pos = target_pos;
                child.floating_width = target_width;
            }
            if let Some(target) = self.panel_groups.iter_mut().find(|g| g.id == target_id) {
                target.stack_parent = Some(child_id);
                target.floating_pos =
                    crate::panels::geometry::shifted_for_window_above(target_pos, child_h);
                target.floating_width = target_width;
            }
            self.status = "Stacked panel above target window".to_string();
        }
        true
    }

    pub fn detach_stack(&mut self, group_id: u64) {
        if let Some(g) = self.panel_groups.iter_mut().find(|g| g.id == group_id)
            && g.stack_parent.take().is_some()
        {
            g.floating_pos += Vec2::new(18.0, 18.0);
            g.zone = DockZone::Floating;
            self.status = "Detached panel from its window stack".to_string();
        }
    }

    pub fn snap_floating_pos(
        &self,
        group_id: u64,
        pos: egui::Pos2,
        size: Vec2,
        bounds: egui::Rect,
    ) -> egui::Pos2 {
        let others: Vec<crate::panels::geometry::Slot> = self
            .panel_groups
            .iter()
            .filter(|other| {
                other.id != group_id
                    && other.zone == DockZone::Floating
                    && other.stack_parent.is_none()
            })
            .map(|other| crate::panels::geometry::Slot {
                pos: other.floating_pos,
                size: Vec2::new(
                    other.floating_width,
                    if other.collapsed {
                        26.0
                    } else {
                        other.body_height + 30.0
                    },
                ),
            })
            .collect();
        crate::panels::geometry::snap_pos(pos, size, bounds, &others)
    }
    /// Freshly computed rectangles for every floating panel group, derived from app state
    /// rather than the published previous-frame list. Used by the canvas guard so a freshly
    /// unpinned window blocks canvas gestures in its very first frame, before the egui Area
    /// that draws it has published its rect back to `floating_window_rects`.
    pub fn floating_group_rects(&self) -> Vec<egui::Rect> {
        self.panel_groups
            .iter()
            .filter(|g| g.zone == DockZone::Floating && !g.tabs.is_empty())
            .map(|g| {
                let collapsed = g.collapsed;
                let fwidth = g.floating_width.max(160.0);
                let fheight = if collapsed {
                    24.0
                } else {
                    g.body_height + 28.0
                };
                egui::Rect::from_min_size(
                    g.floating_pos,
                    egui::Vec2::new(fwidth, fheight.max(60.0)),
                )
            })
            .collect()
    }

    pub fn selected_object(&self) -> Option<Obj> {
        let idx = self.selected?;
        self.doc()
            .page()
            .layers
            .get(self.selected_layer)
            .and_then(|l| l.objects.get(idx))
            .cloned()
    }

    /// Returns the object targeted by Subselection: if `selected_group_path` points into a
    /// `Shape::Group`, returns that nested child without ungrouping; otherwise `selected_object()`.
    pub fn selected_subselect_object(&self) -> Option<Obj> {
        let top = self.selected_object()?;
        if self.selected_group_path.is_empty() {
            Some(top)
        } else {
            top.nested_child(&self.selected_group_path).cloned()
        }
    }

    /// Every selected object on the active layer, in selection order
    /// (the primary object when only it is selected).
    pub fn selected_objects(&self) -> Vec<Obj> {
        let Some(layer) = self.doc().page().layers.get(self.selected_layer) else {
            return Vec::new();
        };
        let mut indices = self.selected_set.clone();
        if let Some(primary) = self.selected
            && !indices.contains(&primary)
        {
            indices.push(primary);
        }
        indices
            .into_iter()
            .filter_map(|idx| layer.objects.get(idx).cloned())
            .collect()
    }

    pub fn is_selected(&self, idx: usize) -> bool {
        self.selected == Some(idx) || self.selected_set.contains(&idx)
    }

    pub fn is_layer_object_selected(&self, layer_idx: usize, object_idx: usize) -> bool {
        if layer_idx == self.selected_layer {
            self.is_selected(object_idx)
        } else {
            self.selected_extra_layers
                .contains(&(layer_idx, object_idx))
        }
    }

    pub fn selected_object_locations(&self) -> Vec<(usize, usize)> {
        let mut locations = Vec::new();
        for &index in &self.selected_set {
            let location = (self.selected_layer, index);
            if !locations.contains(&location) {
                locations.push(location);
            }
        }
        if let Some(index) = self.selected {
            let location = (self.selected_layer, index);
            if !locations.contains(&location) {
                locations.push(location);
            }
        }
        for &location in &self.selected_extra_layers {
            if !locations.contains(&location) {
                locations.push(location);
            }
        }
        locations
    }

    pub fn selected_bounds(&self) -> Option<(Vec2, Vec2)> {
        let mut bounds: Option<(Vec2, Vec2)> = None;
        for (layer, index) in self.selected_object_locations() {
            let Some((lo, hi)) = self
                .doc()
                .page()
                .layers
                .get(layer)
                .and_then(|l| l.objects.get(index))
                .and_then(Obj::bounds)
            else {
                continue;
            };
            bounds = Some(match bounds {
                Some((current_lo, current_hi)) => (current_lo.min(lo), current_hi.max(hi)),
                None => (lo, hi),
            });
        }
        bounds
    }

    pub fn selected_object_count(&self) -> usize {
        self.selected_object_locations().len()
    }

    pub(crate) fn clear_nested_selection(&mut self) {
        self.selected_path_nodes.clear();
        self.selected_group_path.clear();
    }

    /// Samples a quadratic Bezier curve from `p0` to `p2` guided by `p1` into closely spaced
    /// points so fast freehand Pencil/Brush sweeps render as smooth curves instead of straight lines.
    pub fn quad_bezier_points(p0: Vec2, p1: Vec2, p2: Vec2, step_px: f32) -> Vec<Vec2> {
        let approx_len = (p1 - p0).length() + (p2 - p1).length();
        let steps = ((approx_len / step_px.max(0.5)).ceil() as usize).clamp(2, 64);
        let mut out = Vec::with_capacity(steps + 1);
        for i in 0..=steps {
            let t = i as f32 / steps as f32;
            let inv = 1.0 - t;
            out.push(p0 * (inv * inv) + p1 * (2.0 * inv * t) + p2 * (t * t));
        }
        out
    }

    pub fn select_single(&mut self, idx: Option<usize>) {
        self.selected = idx;
        self.selected_set = idx.into_iter().collect();
        self.clear_nested_selection();
        self.selected_extra_layers.clear();
        self.bitmap_selection = None;
    }

    pub fn toggle_select(&mut self, idx: usize) {
        let prev = self.selected;
        if let Some(pos) = self.selected_set.iter().position(|&i| i == idx) {
            self.selected_set.remove(pos);
        } else {
            self.selected_set.push(idx);
        }
        self.selected = self.selected_set.last().copied();
        if self.selected != prev {
            self.clear_nested_selection();
        }
    }

    /// Add or remove an object from the complete selection without changing the
    /// primary layer. Objects on other layers are tracked by their layer/object pair.
    pub fn toggle_select_layer_object(&mut self, layer_idx: usize, object_idx: usize) {
        if self.selected.is_none()
            && self.selected_set.is_empty()
            && self.selected_extra_layers.is_empty()
        {
            self.selected_layer = layer_idx;
            self.select_single(Some(object_idx));
            return;
        }
        if layer_idx == self.selected_layer {
            self.toggle_select(object_idx);
            if self.selected.is_none() && !self.selected_extra_layers.is_empty() {
                let mut remaining = std::mem::take(&mut self.selected_extra_layers);
                let (next_layer, next_object) = remaining.remove(0);
                self.selected_layer = next_layer;
                self.select_single(Some(next_object));
                self.selected_extra_layers = remaining;
            }
            return;
        }
        if let Some(pos) = self
            .selected_extra_layers
            .iter()
            .position(|&location| location == (layer_idx, object_idx))
        {
            self.selected_extra_layers.remove(pos);
        } else {
            self.selected_extra_layers.push((layer_idx, object_idx));
        }
    }

    pub fn clear_selection(&mut self) {
        self.selected = None;
        self.selected_set.clear();
        self.clear_nested_selection();
        self.selected_extra_layers.clear();
        self.bitmap_selection = None;
    }

    /// True when any modal/popup dialog is currently open and should own keyboard navigation.
    pub fn has_open_modal(&self) -> bool {
        self.show_command_palette
            || self.show_find_replace
            || self.show_new_dialog
            || self.show_canvas_size_dialog
            || self.show_image_size_dialog
            || self.show_preferences_dialog
            || self.show_image_preview_dialog
            || self.show_shortcuts_dialog
            || self.show_html_setup_dialog
            || self.show_page_setup_dialog
            || self.show_print_dialog
            || self.show_custom_theme_dialog
            || self.show_color_management_dialog
            || self.show_ai_settings
            || self.ai_chat_open
            || self.show_commands_dialog
            || self.show_mcp_dialog
            || self.show_about_dialog
            || self.show_support_ticket_dialog
            || self.show_update_dialog
            || self.show_pwa_install_dialog
            || self.show_brush_studio
            || self.show_animation_studio
            || self.show_image_upscaler
            || self.show_img2svg_studio
            || self.show_quit_confirm
            || self.pending_close_tab.is_some()
            || self.show_file_dialog
            || self.show_save_workspace_dialog
            || self.show_welcome
    }

    /// Log an error message to the error history for debugging.
    pub fn log_error(&mut self, message: impl Into<String>) {
        let timestamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| format!("{}s", d.as_secs()))
            .unwrap_or_else(|_| "unknown".to_string());
        self.error_history.insert(
            0,
            ErrorEntry {
                timestamp,
                message: message.into(),
            },
        );
        // Keep only the 50 most recent errors.
        if self.error_history.len() > 50 {
            self.error_history.pop();
        }
    }

    fn find_bitmap_target_in_bounds(&self, lo: Vec2, hi: Vec2) -> Option<(usize, usize)> {
        let intersects =
            |a: Vec2, b: Vec2| b.x >= lo.x && a.x <= hi.x && b.y >= lo.y && a.y <= hi.y;
        let page = self.doc().page();
        if let Some(sel) = self.selected
            && let Some(obj) = page
                .layers
                .get(self.selected_layer)
                .and_then(|l| l.objects.get(sel))
            && obj.visible
            && !obj.locked
            && matches!(obj.kind, Shape::Bitmap { .. })
            && let Some((a, b)) = obj.bounds()
            && intersects(a, b)
        {
            return Some((self.selected_layer, sel));
        }
        for (li, layer) in page.layers.iter().enumerate().rev() {
            if !layer.visible || layer.locked {
                continue;
            }
            for (oi, obj) in layer.objects.iter().enumerate().rev() {
                if !obj.visible || obj.locked || !matches!(obj.kind, Shape::Bitmap { .. }) {
                    continue;
                }
                if let Some((a, b)) = obj.bounds()
                    && intersects(a, b)
                {
                    return Some((li, oi));
                }
            }
        }
        None
    }

    fn commit_bitmap_selection(&mut self, mut sel: BitmapSelection, union: bool) -> bool {
        if union
            && let Some(prev) = &self.bitmap_selection
            && prev.layer == sel.layer
            && prev.object == sel.object
            && prev.width == sel.width
            && prev.height == sel.height
            && prev.mask.len() == sel.mask.len()
        {
            for (dst, &src) in sel.mask.iter_mut().zip(prev.mask.iter()) {
                *dst |= src;
            }
            if let (Some((pa, pb)), Some((na, nb))) = (
                Self::outline_bounds(&prev.outline),
                Self::outline_bounds(&sel.outline),
            ) {
                sel.outline = BitmapSelectionOutline::PixelBounds {
                    min: pa.min(na),
                    max: pb.max(nb),
                };
            }
        }
        let count = sel.mask.iter().filter(|&&b| b).count();
        if count == 0 {
            return false;
        }
        let layer = sel.layer;
        let object = sel.object;
        self.selected_layer = layer;
        self.select_single(Some(object));
        self.bitmap_selection = Some(sel);
        let name = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(object))
            .map(|o| o.name.as_str())
            .unwrap_or("Bitmap");
        self.status = format!("Selected {count} pixel(s) in {name}");
        true
    }

    fn outline_bounds(outline: &BitmapSelectionOutline) -> Option<(Vec2, Vec2)> {
        match outline {
            BitmapSelectionOutline::Rect { min, max }
            | BitmapSelectionOutline::Oval { min, max }
            | BitmapSelectionOutline::PixelBounds { min, max } => Some((*min, *max)),
            BitmapSelectionOutline::Lasso(pts) => {
                let first = *pts.first()?;
                let mut lo = first;
                let mut hi = first;
                for &p in pts {
                    lo = lo.min(p);
                    hi = hi.max(p);
                }
                Some((lo, hi))
            }
        }
    }

    fn try_select_bitmap_marquee(&mut self, lo: Vec2, hi: Vec2, oval: bool, union: bool) -> bool {
        let Some((li, oi)) = self.find_bitmap_target_in_bounds(lo, hi) else {
            return false;
        };
        let Some((at, size, pw, ph)) = self
            .doc()
            .page()
            .layers
            .get(li)
            .and_then(|l| l.objects.get(oi))
            .and_then(|obj| match &obj.kind {
                Shape::Bitmap {
                    at,
                    size,
                    pixel_size,
                    ..
                } => {
                    let pw = (pixel_size.x.round() as usize).max(1);
                    let ph = (pixel_size.y.round() as usize).max(1);
                    Some((*at, *size, pw, ph))
                }
                _ => None,
            })
        else {
            return false;
        };
        let sx = size.x.max(1e-3) / pw as f32;
        let sy = size.y.max(1e-3) / ph as f32;
        let center = (lo + hi) * 0.5;
        let radius = ((hi - lo) * 0.5).max(Vec2::splat(1.0));
        let mut mask = vec![false; pw * ph];
        for py in 0..ph {
            let doc_y = at.y + (py as f32 + 0.5) * sy;
            for px in 0..pw {
                let doc_x = at.x + (px as f32 + 0.5) * sx;
                let inside = if oval {
                    let d = (Vec2::new(doc_x, doc_y) - center) / radius;
                    d.x * d.x + d.y * d.y <= 1.0
                } else {
                    doc_x >= lo.x && doc_x <= hi.x && doc_y >= lo.y && doc_y <= hi.y
                };
                mask[py * pw + px] = inside;
            }
        }
        let outline = if oval {
            BitmapSelectionOutline::Oval { min: lo, max: hi }
        } else {
            BitmapSelectionOutline::Rect {
                min: lo.max(at),
                max: hi.min(at + size),
            }
        };
        self.commit_bitmap_selection(
            BitmapSelection {
                layer: li,
                object: oi,
                width: pw,
                height: ph,
                mask,
                outline,
            },
            union,
        )
    }

    fn try_select_bitmap_lasso(&mut self, poly: &[Vec2], union: bool) -> bool {
        if poly.len() < 3 {
            return false;
        }
        let mut lo = poly[0];
        let mut hi = poly[0];
        for &p in poly {
            lo = lo.min(p);
            hi = hi.max(p);
        }
        let Some((li, oi)) = self.find_bitmap_target_in_bounds(lo, hi) else {
            return false;
        };
        let Some((at, size, pw, ph)) = self
            .doc()
            .page()
            .layers
            .get(li)
            .and_then(|l| l.objects.get(oi))
            .and_then(|obj| match &obj.kind {
                Shape::Bitmap {
                    at,
                    size,
                    pixel_size,
                    ..
                } => {
                    let pw = (pixel_size.x.round() as usize).max(1);
                    let ph = (pixel_size.y.round() as usize).max(1);
                    Some((*at, *size, pw, ph))
                }
                _ => None,
            })
        else {
            return false;
        };
        let sx = size.x.max(1e-3) / pw as f32;
        let sy = size.y.max(1e-3) / ph as f32;
        let mut mask = vec![false; pw * ph];
        for py in 0..ph {
            let doc_y = at.y + (py as f32 + 0.5) * sy;
            if doc_y < lo.y || doc_y > hi.y {
                continue;
            }
            for px in 0..pw {
                let doc_x = at.x + (px as f32 + 0.5) * sx;
                if doc_x >= lo.x && doc_x <= hi.x && point_in_polygon(Vec2::new(doc_x, doc_y), poly)
                {
                    mask[py * pw + px] = true;
                }
            }
        }
        self.commit_bitmap_selection(
            BitmapSelection {
                layer: li,
                object: oi,
                width: pw,
                height: ph,
                mask,
                outline: BitmapSelectionOutline::Lasso(poly.to_vec()),
            },
            union,
        )
    }

    fn try_select_bitmap_wand(
        &mut self,
        layer: usize,
        index: usize,
        raw_doc_pos: Vec2,
        union: bool,
    ) -> bool {
        let Some((at, size, pw, ph, pixels)) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(index))
            .and_then(|obj| match &obj.kind {
                Shape::Bitmap {
                    at,
                    size,
                    pixel_size,
                    pixels,
                } => {
                    let pw = (pixel_size.x.round() as usize).max(1);
                    let ph = (pixel_size.y.round() as usize).max(1);
                    Some((*at, *size, pw, ph, pixels.clone()))
                }
                _ => None,
            })
        else {
            return false;
        };
        if pixels.len() < pw * ph * 4 {
            return false;
        }
        let rel_x = ((raw_doc_pos.x - at.x) / size.x.max(1e-3) * pw as f32).floor() as isize;
        let rel_y = ((raw_doc_pos.y - at.y) / size.y.max(1e-3) * ph as f32).floor() as isize;
        let sx = rel_x.clamp(0, pw as isize - 1) as usize;
        let sy = rel_y.clamp(0, ph as isize - 1) as usize;
        let seed_off = (sy * pw + sx) * 4;
        let seed = [
            pixels[seed_off],
            pixels[seed_off + 1],
            pixels[seed_off + 2],
            pixels[seed_off + 3],
        ];
        let max_diff = (self.wand_tolerance as i32) * 3;
        let mut mask = vec![false; pw * ph];
        let mut min_px = sx;
        let mut min_py = sy;
        let mut max_px = sx;
        let mut max_py = sy;
        if self.wand_contiguous {
            let mut queue = std::collections::VecDeque::new();
            mask[sy * pw + sx] = true;
            queue.push_back((sx, sy));
            while let Some((x, y)) = queue.pop_front() {
                min_px = min_px.min(x);
                min_py = min_py.min(y);
                max_px = max_px.max(x);
                max_py = max_py.max(y);
                let neighbors = [
                    x.checked_sub(1).map(|nx| (nx, y)),
                    (x + 1 < pw).then_some((x + 1, y)),
                    y.checked_sub(1).map(|ny| (x, ny)),
                    (y + 1 < ph).then_some((x, y + 1)),
                ];
                for (nx, ny) in neighbors.into_iter().flatten() {
                    let idx = ny * pw + nx;
                    if mask[idx] {
                        continue;
                    }
                    let off = idx * 4;
                    let diff = (pixels[off] as i32 - seed[0] as i32).abs()
                        + (pixels[off + 1] as i32 - seed[1] as i32).abs()
                        + (pixels[off + 2] as i32 - seed[2] as i32).abs()
                        + (pixels[off + 3] as i32 - seed[3] as i32).abs();
                    if diff <= max_diff {
                        mask[idx] = true;
                        queue.push_back((nx, ny));
                    }
                }
            }
        } else {
            for y in 0..ph {
                for x in 0..pw {
                    let idx = y * pw + x;
                    let off = idx * 4;
                    let diff = (pixels[off] as i32 - seed[0] as i32).abs()
                        + (pixels[off + 1] as i32 - seed[1] as i32).abs()
                        + (pixels[off + 2] as i32 - seed[2] as i32).abs()
                        + (pixels[off + 3] as i32 - seed[3] as i32).abs();
                    if diff <= max_diff {
                        mask[idx] = true;
                        min_px = min_px.min(x);
                        min_py = min_py.min(y);
                        max_px = max_px.max(x);
                        max_py = max_py.max(y);
                    }
                }
            }
        }
        let px_w = size.x.max(1e-3) / pw as f32;
        let px_h = size.y.max(1e-3) / ph as f32;
        let outline = BitmapSelectionOutline::PixelBounds {
            min: at + Vec2::new(min_px as f32 * px_w, min_py as f32 * px_h),
            max: at + Vec2::new((max_px + 1) as f32 * px_w, (max_py + 1) as f32 * px_h),
        };
        self.commit_bitmap_selection(
            BitmapSelection {
                layer,
                object: index,
                width: pw,
                height: ph,
                mask,
                outline,
            },
            union,
        )
    }

    /// Replace the selection with the picked `(layer, index)` objects, keeping any existing
    /// selection when `union` is set. Objects in the primary layer land in `selected_set`;
    /// the rest land in `selected_extra_layers`. When the primary layer ends up with no
    /// picks, it is switched to the first extra layer so `selected` stays meaningful.
    fn set_picked_selection(&mut self, picked: &[(usize, usize)], union: bool) {
        let mut primary: Vec<usize> = Vec::new();
        let mut extras: Vec<(usize, usize)> = Vec::new();
        if union {
            primary.extend(self.selected_set.iter().copied());
            extras.extend(self.selected_extra_layers.iter().copied());
        }
        let primary_layer = self.selected_layer;
        for &(li, oi) in picked {
            if li == primary_layer {
                if !primary.contains(&oi) {
                    primary.push(oi);
                }
            } else {
                let key = (li, oi);
                if !extras.contains(&key) {
                    extras.push(key);
                }
            }
        }
        // Rebalance: with no picks in the primary layer, make the first extra layer the
        // primary so `selected` and primary-object interactions stay meaningful.
        if primary.is_empty() && !extras.is_empty() {
            let first_li = extras[0].0;
            let mut new_primary = Vec::new();
            let mut new_extras = Vec::new();
            for (li, oi) in extras {
                if li == first_li {
                    new_primary.push(oi);
                } else {
                    new_extras.push((li, oi));
                }
            }
            extras = new_extras;
            primary = new_primary;
            self.selected_layer = first_li;
        }
        self.selected_set = primary;
        self.selected_extra_layers = extras;
        self.selected = self.selected_set.last().copied();
        self.clear_nested_selection();
    }

    pub fn push_object(&mut self, obj: Obj) -> usize {
        let target_layer = if matches!(obj.kind, Shape::Slice { .. }) {
            self.doc()
                .page()
                .layers
                .iter()
                .position(|l| l.is_web_layer)
                .unwrap_or(self.selected_layer)
        } else if self
            .doc()
            .page()
            .layers
            .get(self.selected_layer)
            .is_some_and(|l| l.is_web_layer)
        {
            self.doc()
                .page()
                .layers
                .iter()
                .position(|l| !l.is_web_layer)
                .unwrap_or(self.selected_layer)
        } else {
            self.selected_layer
        };
        let page = self.doc_mut().page_mut();
        let layer_idx = target_layer.min(page.layers.len().saturating_sub(1));
        let Some(layer) = page.layers.get_mut(layer_idx) else {
            return 0;
        };
        layer.objects.push(obj);
        let obj_idx = layer.objects.len() - 1;
        page.sync_state();
        self.selected_layer = layer_idx;
        self.doc_mut().dirty = true;
        obj_idx
    }

    pub fn load_logo(ctx: &Context) -> Option<egui::TextureHandle> {
        let bytes = include_bytes!("../assets/logo.png");
        if let Ok(img) = image::load_from_memory(bytes) {
            let w = img.width() as usize;
            let h = img.height() as usize;
            let mut pixels = Vec::with_capacity(w * h);
            for (_x, _y, c) in img.pixels() {
                pixels.push(Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]));
            }
            let image = egui::ColorImage::new([w, h], pixels);
            return Some(ctx.load_texture("firecraft-logo", image, egui::TextureOptions::LINEAR));
        }
        None
    }

    pub fn bitmap_texture_key(pixels: &[u8], w: usize, h: usize) -> (u64, usize, usize) {
        use std::hash::{Hash, Hasher};
        let mut hasher = std::collections::hash_map::DefaultHasher::new();
        pixels.hash(&mut hasher);
        (hasher.finish(), w, h)
    }

    pub fn bitmap_texture(
        ctx: &Context,
        textures: &mut TextureCache,
        pixels: &[u8],
        size: Vec2,
    ) -> Option<TextureHandle> {
        let w = size.x.max(1.0) as usize;
        let h = size.y.max(1.0) as usize;
        if pixels.len() < w * h * 4 {
            return None;
        }
        // The canvas renderer takes a document snapshot before drawing. Vec addresses therefore
        // change every frame, while object indices change on reorder. Content identity survives
        // both. Hashing also invalidates the texture when bitmap pixels change in place.
        let key = Self::bitmap_texture_key(pixels, w, h);
        let identity = key.0;
        if let Some(tex) = textures.get(&key) {
            return Some(tex.clone());
        }
        let mut data = Vec::with_capacity(w * h);
        for i in 0..w * h {
            data.push(Color32::from_rgba_unmultiplied(
                pixels[i * 4],
                pixels[i * 4 + 1],
                pixels[i * 4 + 2],
                pixels[i * 4 + 3],
            ));
        }
        let image = egui::ColorImage::new([w, h], data);
        let tex = ctx.load_texture(
            format!("bitmap-{identity:x}-{w}x{h}"),
            image,
            egui::TextureOptions::LINEAR,
        );
        textures.insert(key, tex.clone());
        Some(tex)
    }

    // ---- Property mutators -------------------------------------------------

    pub(crate) fn with_selected_mut(&mut self, f: impl FnOnce(&mut Obj)) {
        if let Some(index) = self.selected {
            let layer = self.selected_layer;
            let page = self.doc_mut().page_mut();
            if let Some(obj) = page
                .layers
                .get_mut(layer)
                .and_then(|l| l.objects.get_mut(index))
            {
                f(obj);
                page.sync_state();
                self.doc_mut().dirty = true;
            }
        }
    }

    pub(crate) fn with_selected_subselect_mut(&mut self, f: impl FnOnce(&mut Obj)) {
        let path = self.selected_group_path.clone();
        self.with_selected_mut(|obj| {
            if path.is_empty() {
                f(obj);
            } else if let Some(child) = obj.nested_child_mut(&path) {
                f(child);
            }
        });
    }

    pub fn set_selected_name(&mut self, name: String) {
        self.with_selected_mut(|obj| obj.name = name);
    }

    /// Applies an appearance edit to every member of the selection on the active layer, plus any
    /// multi-layer selection entries. Used for fill/stroke/effects so multi-selection is not stale.
    fn with_selection_mut(&mut self, mut f: impl FnMut(&mut Obj)) {
        let mut targets: Vec<usize> = self.selected_set.clone();
        if let Some(s) = self.selected
            && !targets.contains(&s)
        {
            targets.push(s);
        }
        targets.sort_unstable();
        targets.dedup();
        let layer = self.selected_layer;
        if let Some(objs) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .map(|l| &mut l.objects)
        {
            for idx in targets {
                if let Some(obj) = objs.get_mut(idx) {
                    f(obj);
                }
            }
        }
        let extras = self.selected_extra_layers.clone();
        for (li, oi) in extras {
            if let Some(obj) = self
                .doc_mut()
                .page_mut()
                .layers
                .get_mut(li)
                .and_then(|l| l.objects.get_mut(oi))
            {
                f(obj);
            }
        }
        self.doc_mut().page_mut().sync_state();
        self.doc_mut().dirty = true;
    }

    pub fn set_selected_fill(&mut self, color: Option<Color32>) {
        self.push_undo("Edit Fill");
        self.with_selection_mut(|obj| {
            obj.fill = color;
            // Editing the solid Fill swatch switches the object back to a flat fill.
            obj.gradient = None;
        });
    }

    pub fn set_selected_stroke(&mut self, color: Option<Color32>) {
        self.push_undo("Edit Stroke");
        self.with_selection_mut(|obj| obj.stroke = color);
    }

    pub fn set_selected_width(&mut self, width: f32) {
        self.with_selection_mut(|obj| obj.width = width);
    }

    pub fn set_selected_opacity(&mut self, opacity: f32) {
        self.with_selection_mut(|obj| obj.opacity = opacity.clamp(0.0, 1.0));
    }

    pub fn set_selected_blend_mode(&mut self, mode: crate::doc::BlendMode) {
        self.push_undo("Change Blend Mode");
        self.with_selection_mut(|obj| obj.blend_mode = mode);
    }

    pub fn set_selected_gradient(&mut self, gradient: Option<GradientFill>) {
        self.push_undo("Edit Gradient");
        self.with_selection_mut(|obj| {
            obj.gradient = gradient.clone();
            if let Some(g) = &gradient {
                obj.fill = Some(g.start);
            }
        });
    }

    pub fn set_selected_bounds(&mut self, lo: Vec2, hi: Vec2) {
        let locations = self.selected_object_locations();
        if locations.len() < 2 {
            self.with_selected_mut(|obj| obj.set_bounds(lo, hi));
            return;
        }
        let Some((old_lo, old_hi)) = self.selected_bounds() else {
            return;
        };
        let epsilon = f32::EPSILON;
        let old_size = Vec2::new(
            (old_hi.x - old_lo.x).abs().max(epsilon),
            (old_hi.y - old_lo.y).abs().max(epsilon),
        );
        let new_lo = lo.min(hi);
        let new_hi = lo.max(hi);
        let new_size = Vec2::new(
            (new_hi.x - new_lo.x).max(epsilon),
            (new_hi.y - new_lo.y).max(epsilon),
        );
        let page = self.doc_mut().page_mut();
        for (layer, index) in locations {
            let Some(obj) = page
                .layers
                .get_mut(layer)
                .and_then(|l| l.objects.get_mut(index))
            else {
                continue;
            };
            let Some((obj_lo, obj_hi)) = obj.bounds() else {
                continue;
            };
            let mapped_lo = new_lo + ((obj_lo - old_lo) / old_size) * new_size;
            let mapped_hi = new_lo + ((obj_hi - old_lo) / old_size) * new_size;

            if matches!(&obj.kind, Shape::Polygon { .. }) {
                let old_width = (obj_hi.x - obj_lo.x).abs().max(f32::EPSILON);
                let old_height = (obj_hi.y - obj_lo.y).abs().max(f32::EPSILON);
                let scale_x = (mapped_hi.x - mapped_lo.x).abs() / old_width;
                let scale_y = (mapped_hi.y - mapped_lo.y).abs() / old_height;
                if (scale_x - scale_y).abs() <= 1.0e-4 * scale_x.max(scale_y).max(1.0) {
                    // Uniform scaling keeps the polygon parametric and preserves its
                    // side count, star ratio, rotation and exact radius.
                    if let Shape::Polygon { center, radius, .. } = &mut obj.kind {
                        *center = new_lo + ((*center - old_lo) / old_size) * new_size;
                        *radius *= (scale_x + scale_y) * 0.5;
                    }
                } else {
                    // A regular polygon cannot represent an affine non-uniform scale
                    // with one radius. Preserve the transformed vertices exactly by
                    // converting only this transformed instance to a custom path.
                    let source = Self::obj_to_polygon_points(obj);
                    let points = source
                        .into_iter()
                        .map(|point| new_lo + ((point - old_lo) / old_size) * new_size)
                        .collect::<Vec<_>>();
                    obj.kind = Shape::Path {
                        handles: vec![crate::doc::PathHandles::default(); points.len()],
                        points,
                        closed: true,
                    };
                }
            } else {
                obj.set_bounds(mapped_lo, mapped_hi);
            }
        }
        page.sync_state();
        self.doc_mut().dirty = true;
    }

    pub fn set_selected_corner_radius(&mut self, radius: f32) {
        self.with_selected_mut(|obj| {
            if let Shape::Rect { corner_radius, .. } = &mut obj.kind {
                *corner_radius = radius.max(0.0);
            }
        });
    }

    pub fn set_selected_polygon_params(&mut self, new_sides: u32, new_inner: f32) {
        self.polygon_sides = new_sides.clamp(3, 100);
        self.star_ratio = new_inner.clamp(0.1, 1.0);
        self.with_selected_mut(|obj| {
            if let Shape::Polygon {
                sides, star_inner, ..
            } = &mut obj.kind
            {
                *sides = new_sides.clamp(3, 100);
                *star_inner = new_inner.clamp(0.1, 1.0);
            }
        });
    }

    pub fn set_selected_polygon_angle(&mut self, angle_deg: f32) {
        let rad = angle_deg.to_radians();
        self.with_selected_mut(|obj| {
            if let Shape::Polygon { angle_rad, .. } = &mut obj.kind {
                *angle_rad = rad;
            }
        });
    }

    pub fn set_selected_text(&mut self, text: String) {
        self.with_selected_mut(|obj| {
            if let Shape::Text { text: t, .. } = &mut obj.kind {
                *t = text.clone();
            }
            obj.name = text;
        });
    }

    pub fn set_selected_text_size(&mut self, new_size: f32) {
        self.with_selected_mut(|obj| {
            if let Shape::Text { size, .. } = &mut obj.kind {
                *size = new_size.clamp(6.0, 240.0);
            }
        });
    }

    pub fn set_selected_font_family(&mut self, family: &str) {
        self.push_undo("Text Font");
        self.font_catalog.activate_family(family);
        let fam = family.to_string();
        self.with_selected_mut(|obj| {
            if let Shape::Text { font_family, .. } = &mut obj.kind {
                *font_family = fam;
            }
        });
        self.status = format!("Font set to {family}");
    }

    pub fn reload_system_fonts(&mut self) -> usize {
        let count = self.font_catalog.discover_system_fonts();
        self.status = format!(
            "Loaded {count} system font(s) ({} total in catalog)",
            self.font_catalog.entries.len()
        );
        count
    }

    #[allow(dead_code)]
    pub fn load_font_from_path(&mut self, path: &std::path::Path) -> Result<String, String> {
        let fam = self.font_catalog.load_font_file(path)?;
        self.status = format!("Dynamically loaded font \"{fam}\"");
        Ok(fam)
    }

    pub fn toggle_selected_text_bold(&mut self) {
        self.push_undo("Text Bold");
        self.with_selected_mut(|obj| {
            if let Shape::Text { bold, .. } = &mut obj.kind {
                *bold = !*bold;
            }
        });
    }

    pub fn toggle_selected_text_italic(&mut self) {
        self.push_undo("Text Italic");
        self.with_selected_mut(|obj| {
            if let Shape::Text { italic, .. } = &mut obj.kind {
                *italic = !*italic;
            }
        });
    }

    pub fn toggle_selected_text_underline(&mut self) {
        self.push_undo("Text Underline");
        self.with_selected_mut(|obj| {
            if matches!(obj.kind, Shape::Text { .. }) {
                obj.text_style.underline = !obj.text_style.underline;
            }
        });
    }

    pub fn set_selected_text_align(&mut self, align: crate::doc::TextAlign) {
        self.push_undo("Text Alignment");
        self.with_selected_mut(|obj| {
            if matches!(obj.kind, Shape::Text { .. }) {
                obj.text_style.align = align;
            }
        });
    }

    pub fn set_selected_slice_meta(&mut self, new_url: String, new_alt: String) {
        let changed = match self.selected_object().map(|obj| obj.kind) {
            Some(Shape::Slice { url, alt, .. }) => url != new_url || alt != new_alt,
            _ => false,
        };
        if !changed {
            return;
        }
        self.push_undo("Slice URL");
        self.with_selected_mut(|obj| {
            if let Shape::Slice { url, alt, .. } = &mut obj.kind {
                *url = new_url;
                *alt = new_alt;
            }
        });
    }

    pub fn set_selected_slice_details(
        &mut self,
        new_url: String,
        new_alt: String,
        new_target: String,
        new_format: String,
    ) {
        self.with_selected_mut(|obj| {
            if let Shape::Slice {
                url,
                alt,
                target,
                format,
                ..
            } = &mut obj.kind
            {
                *url = new_url;
                *alt = new_alt;
                *target = new_target;
                *format = new_format;
            }
        });
    }

    pub fn set_selected_gradient_radial(&mut self, is_radial: bool) {
        self.push_undo("Toggle Radial Gradient");
        self.with_selected_mut(|obj| {
            if let Shape::Gradient { radial, .. } = &mut obj.kind {
                *radial = is_radial;
            }
        });
    }

    pub fn set_selected_hotspot_shape(&mut self, shape: HotspotShape) {
        self.push_undo("Change Hotspot Shape");
        self.with_selected_mut(|obj| {
            if let Shape::Slice {
                hotspot_shape,
                is_hotspot: true,
                ..
            } = &mut obj.kind
            {
                *hotspot_shape = shape;
            }
        });
    }

    pub fn add_selected_slice_behavior(&mut self, behavior: WebBehavior) {
        let Some(idx) = self.selected else {
            self.status = "Select a Web Slice or Hotspot first".to_string();
            return;
        };
        let is_slice = self
            .doc()
            .page()
            .layers
            .get(self.selected_layer)
            .and_then(|l| l.objects.get(idx))
            .is_some_and(|o| matches!(o.kind, Shape::Slice { .. }));
        if !is_slice {
            self.status = "Select a Web Slice or Hotspot first".to_string();
            return;
        }
        self.push_undo("Add Web Behavior");
        self.with_selected_mut(|obj| {
            if let Shape::Slice { behaviors, .. } = &mut obj.kind {
                behaviors.push(behavior);
            }
        });
    }

    pub fn remove_selected_slice_behavior(&mut self, behavior_index: Option<usize>) {
        let Some(idx) = self.selected else {
            return;
        };
        let has_behaviors = self
            .doc()
            .page()
            .layers
            .get(self.selected_layer)
            .and_then(|l| l.objects.get(idx))
            .is_some_and(
                |o| matches!(&o.kind, Shape::Slice { behaviors, .. } if !behaviors.is_empty()),
            );
        if !has_behaviors {
            return;
        }
        self.push_undo("Remove Web Behavior");
        self.with_selected_mut(|obj| {
            if let Shape::Slice { behaviors, .. } = &mut obj.kind
                && !behaviors.is_empty()
            {
                match behavior_index {
                    Some(i) if i < behaviors.len() => {
                        behaviors.remove(i);
                    }
                    _ => {
                        behaviors.pop();
                    }
                }
            }
        });
    }

    // ---- Live Effects & Filters --------------------------------------------

    pub fn add_live_effect(&mut self, effect: LiveEffect) {
        if self.selected.is_none() && self.selected_set.is_empty() {
            self.status = "Select an object first to attach a Live Filter".to_string();
            return;
        }
        let label = effect.label();
        self.push_undo(&format!("Add {label}"));
        self.last_effect = Some(effect.clone());
        self.with_selection_mut(|obj| obj.effects.push(effect.clone()));
        if let Some(new_idx) = self
            .selected_object()
            .and_then(|obj| obj.effects.len().checked_sub(1))
        {
            self.selected_effect_idx = Some(new_idx);
            self.ctx.data_mut(|d| {
                d.insert_temp(
                    egui::Id::unique("firecraft_open_effect_dialog_idx"),
                    new_idx,
                );
            });
        }
        self.status = format!("Added Live Filter: {label}");
    }

    pub fn remove_live_effect(&mut self, eff_idx: usize) {
        self.push_undo("Remove Live Effect");
        self.with_selection_mut(|obj| {
            if eff_idx < obj.effects.len() {
                obj.effects.remove(eff_idx);
            }
        });
        if let Some(sel) = self.selected_effect_idx {
            if sel == eff_idx {
                self.selected_effect_idx = None;
            } else if sel > eff_idx {
                self.selected_effect_idx = Some(sel - 1);
            }
        }
        self.textures.clear();
        self.status = "Removed live effect".to_string();
    }

    pub fn move_live_effect(&mut self, from: usize, to: usize) {
        if from == to {
            return;
        }
        self.push_undo("Reorder Live Filter");
        self.with_selection_mut(|obj| {
            if from < obj.effects.len() && to < obj.effects.len() {
                let eff = obj.effects.remove(from);
                obj.effects.insert(to, eff);
            }
        });
        self.selected_effect_idx = Some(to);
        self.textures.clear();
        self.status = "Reordered live filter".to_string();
    }

    pub fn reset_application_data(&mut self) {
        self.set_theme(ThemeMode::System);
        self.set_api_access_enabled(false);
        let clear_res = crate::persistence::clear_stored_data();
        let sid = self.allocate_session_id();
        self.sessions = vec![crate::session::DocumentSession::new(
            sid,
            crate::doc::Document::new(1920.0, 1080.0),
        )];
        self.active_session = 0;
        self.selected_layer = 0;
        self.clear_selection();
        self.selected_style_idx = None;
        self.selected_effect_idx = None;
        self.show_rulers = true;
        self.show_grid = false;
        self.snap_to_grid = false;
        self.snap_to_guides = true;
        self.snap_to_objects = true;
        self.snap_rotation_angles = true;
        self.show_guides = true;
        self.show_slices = true;
        self.infinite_canvas = false;
        self.onion_skin = false;
        self.api_config = crate::api_server::ApiAccessConfig::default();
        self.memory_entries.clear();
        self.memory_draft.clear();
        self.mcp_third_party_servers.clear();
        self.textures.clear();
        self.workspace_preset = "Expanded Mode";
        self.pending_fit = true;
        let suffix = match clear_res {
            Ok(()) => "and cleared stored workspace/browser data",
            Err(ref e) => {
                return self.status = format!("Reset session defaults (storage note: {e})");
            }
        };
        self.update_status = format!("Application data reset to defaults ({suffix}).");
        self.status = "Application data reset to factory defaults".to_string();
        // The browser keeps its in-memory state (and the cleared storage is
        // only re-read at startup), so reload to make the reset take effect.
        #[cfg(target_arch = "wasm32")]
        if let Some(window) = web_sys::window() {
            let _ = window.location().reload();
        }
    }

    pub fn set_api_access_enabled(&mut self, enable: bool) {
        self.api_config.enabled = enable;
        #[cfg(not(target_arch = "wasm32"))]
        {
            if enable {
                if self.api_server.is_none() {
                    match crate::api_server::ApiServerHandle::start(self.api_config.clone()) {
                        Ok(handle) => {
                            let url = format!("http://{}/docs", handle.bound_addr);
                            self.api_server = Some(handle);
                            self.status = format!("Local API docs live at {url}");
                        }
                        Err(err) => {
                            self.api_config.enabled = false;
                            self.status = format!("API server failed: {err}");
                        }
                    }
                }
            } else {
                self.api_server = None;
                self.status = "Local API server stopped".to_string();
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            self.status = if enable {
                "Browser build: use WebOS postMessage host bridge or run native `firecraft mcp`"
                    .to_string()
            } else {
                "Local API access disabled".to_string()
            };
        }
    }

    pub fn toggle_live_effect(&mut self, eff_idx: usize, enabled: bool) {
        self.push_undo("Toggle Live Filter");
        self.with_selection_mut(|obj| {
            if let Some(eff) = obj.effects.get_mut(eff_idx) {
                eff.set_enabled(enabled);
            }
        });
    }

    pub fn update_live_effect(&mut self, eff_idx: usize, effect: LiveEffect) {
        self.push_undo("Edit Live Filter");
        self.with_selection_mut(|obj| {
            if let Some(current) = obj.effects.get_mut(eff_idx) {
                *current = effect.clone();
            }
        });
        self.textures.clear();
    }

    pub fn clear_live_effects(&mut self) {
        self.push_undo("Clear Filters");
        self.with_selection_mut(|obj| obj.effects.clear());
        self.status = "Cleared live filters on selection".to_string();
    }

    /// Removes only the feather (Gaussian blur) effects from the selection - the
    /// Path panel's Hard Edge action must not discard shadows, glows or bevels.
    pub fn remove_selected_feather(&mut self) {
        let has_feather = self.selected_object().is_some_and(|obj| {
            obj.effects
                .iter()
                .any(|effect| matches!(effect, LiveEffect::GaussianBlur { .. }))
        });
        if !has_feather {
            return;
        }
        self.push_undo("Hard Edge");
        self.with_selection_mut(|obj| {
            obj.effects
                .retain(|effect| !matches!(effect, LiveEffect::GaussianBlur { .. }));
        });
        self.status = "Removed path feather (hard edge)".to_string();
    }

    pub fn repeat_last_filter(&mut self) {
        if let Some(eff) = self.last_effect.clone() {
            self.add_live_effect(eff);
        } else {
            self.run_bitmap_filter(Tool::Sharpen);
        }
    }

    // ---- Tool state --------------------------------------------------------

    /// Switch tools through one seam so leaving the Pen commits its in-progress contour
    /// instead of leaving stray preview nodes on the canvas.
    pub fn set_tool(&mut self, tool: Tool) {
        if tool != self.tool {
            self.previous_tool = Some(self.tool);
        }
        if tool != Tool::Path && !self.pen_nodes.is_empty() {
            self.finish_pen_path(false);
        }
        if tool != Tool::PolygonLasso && !self.polygon_lasso_nodes.is_empty() {
            self.polygon_lasso_nodes.clear();
        }
        if tool != Tool::Picker {
            self.pending_eyedropper = None;
        }
        self.tool = tool;
    }

    /// Add one vertex to the active Polygon Lasso loop. Clicking near the first vertex
    /// with at least 3 vertices closes and commits the selection.
    pub fn polygon_lasso_add_node(&mut self, raw_pos: Vec2, shift: bool) {
        let zoom = self.doc().zoom.max(0.1);
        let close_tol = 12.0 / zoom;
        if self.polygon_lasso_nodes.len() >= 3
            && (self.polygon_lasso_nodes[0] - raw_pos).length() <= close_tol
        {
            self.finish_polygon_lasso(shift);
            return;
        }
        self.polygon_lasso_nodes.push(raw_pos);
        let count = self.polygon_lasso_nodes.len();
        self.status = if count >= 3 {
            format!(
                "Polygon Lasso: {count} points — click start point, double-click, or Enter to close"
            )
        } else {
            format!("Polygon Lasso: {count} point(s) — click to add vertices (Esc to cancel)")
        };
    }

    pub fn polygon_lasso_pop_node(&mut self) -> bool {
        if self.polygon_lasso_nodes.pop().is_some() {
            let count = self.polygon_lasso_nodes.len();
            self.status = if count == 0 {
                "Polygon Lasso cleared".to_string()
            } else {
                format!("Polygon Lasso: removed last point ({count} remaining)")
            };
            true
        } else {
            false
        }
    }

    pub fn finish_polygon_lasso(&mut self, shift: bool) {
        let poly = std::mem::take(&mut self.polygon_lasso_nodes);
        if poly.len() < 3 {
            self.status = "Polygon Lasso needs at least 3 points".to_string();
            return;
        }
        self.commit_lasso_selection(&poly, shift);
    }

    /// Commits a closed lasso polygon (used by both freehand Lasso and Polygon Lasso).
    /// 1. Selects bitmap pixels if a bitmap object is under the polygon.
    /// 2. Selects individual path anchor points if a Path/Line is selected and has vertices inside.
    /// 3. Otherwise selects all vector objects with any vertex, corner, or center inside the loop.
    pub fn commit_lasso_selection(&mut self, poly: &[Vec2], shift: bool) {
        if poly.len() >= 3 && self.try_select_bitmap_lasso(poly, shift) {
            return;
        }
        if poly.len() >= 3
            && let Some(obj) = self.selected_object()
        {
            let node_pts: Option<Vec<Vec2>> = match &obj.kind {
                Shape::Path { points, .. } => Some(points.clone()),
                Shape::Line { a, b } => Some(vec![*a, *b]),
                _ => None,
            };
            if let Some(pts) = node_pts {
                let mut inside_nodes: Vec<usize> = if shift {
                    self.selected_path_nodes.clone()
                } else {
                    Vec::new()
                };
                for (ni, pt) in pts.iter().enumerate() {
                    if point_in_polygon(*pt, poly) && !inside_nodes.contains(&ni) {
                        inside_nodes.push(ni);
                    }
                }
                if !inside_nodes.is_empty() {
                    inside_nodes.sort_unstable();
                    let count = inside_nodes.len();
                    self.selected_path_nodes = inside_nodes;
                    self.status = format!("Lasso selected {count} anchor point(s)");
                    return;
                }
            }
        }
        let mut picked: Vec<(usize, usize)> = Vec::new();
        if poly.len() >= 3 {
            let page = self.doc().page();
            for (li, layer) in page.layers.iter().enumerate() {
                if !layer.visible || layer.locked {
                    continue;
                }
                for (oi, obj) in layer.objects.iter().enumerate() {
                    if !obj.visible || obj.locked {
                        continue;
                    }
                    let mut hit = false;
                    match &obj.kind {
                        Shape::Path { points, .. } => {
                            hit = points.iter().any(|&pt| point_in_polygon(pt, poly));
                        }
                        Shape::Line { a, b } => {
                            hit = point_in_polygon(*a, poly)
                                || point_in_polygon(*b, poly)
                                || point_in_polygon((*a + *b) * 0.5, poly);
                        }
                        Shape::Polygon {
                            center,
                            radius,
                            sides,
                            star_inner,
                            angle_rad,
                        } => {
                            let verts = Obj::polygon_vertices(
                                *center,
                                *radius,
                                *sides,
                                *star_inner,
                                *angle_rad,
                            );
                            hit = point_in_polygon(*center, poly)
                                || verts.iter().any(|&pt| point_in_polygon(pt, poly));
                        }
                        _ => {}
                    }
                    if !hit && let Some((a, b)) = obj.bounds() {
                        let center = (a + b) * 0.5;
                        let corners = [center, a, Vec2::new(b.x, a.y), b, Vec2::new(a.x, b.y)];
                        hit = corners.iter().any(|&pt| point_in_polygon(pt, poly));
                    }
                    if hit {
                        picked.push((li, oi));
                    }
                }
            }
        }
        self.set_picked_selection(&picked, shift);
        let total = self.selected_set.len() + self.selected_extra_layers.len();
        self.status = if total > 0 {
            format!("Lasso selected {total} object(s)")
        } else {
            "Lasso: no objects or points inside loop".to_string()
        };
    }

    /// Toggle between the current tool and the last distinct tool selected.
    pub fn select_previous_tool(&mut self) {
        if let Some(previous) = self.previous_tool
            && previous != self.tool
        {
            let current = self.tool;
            self.set_tool(previous);
            self.previous_tool = Some(current);
            self.status = format!("{} selected", self.tool.name());
        }
    }

    /// Add one Pen anchor. Clicking the first anchor closes a path with at least three nodes.
    pub fn pen_add_node(&mut self, raw_pos: Vec2) {
        // Check close-to-first-node BEFORE general snapping so grid/guide snaps
        // never pull the pointer away from the starting anchor.
        let zoom = self.doc().zoom.max(0.1);
        let close_tol = 14.0 / zoom;
        if self.pen_nodes.len() >= 3 && (self.pen_nodes[0] - raw_pos).length() <= close_tol {
            self.finish_pen_path(true);
            return;
        }
        // Snap to existing pen anchors' X/Y axes for crisp orthogonal edges,
        // then apply general grid/guide/object snapping.
        let mut doc_pos = self.snap_pos(raw_pos);
        let axis_tol = 8.0 / zoom;
        let mut best_dx = axis_tol;
        let mut best_dy = axis_tol;
        let mut snap_x = None;
        let mut snap_y = None;
        for &node in &self.pen_nodes {
            let dx = (node.x - raw_pos.x).abs();
            if dx < best_dx {
                best_dx = dx;
                snap_x = Some(node.x);
            }
            let dy = (node.y - raw_pos.y).abs();
            if dy < best_dy {
                best_dy = dy;
                snap_y = Some(node.y);
            }
        }
        if let Some(x) = snap_x {
            doc_pos.x = x;
        }
        if let Some(y) = snap_y {
            doc_pos.y = y;
        }
        if self.pen_nodes.len() >= 3 && (self.pen_nodes[0] - doc_pos).length() <= close_tol {
            self.finish_pen_path(true);
            return;
        }
        let dup_tol = 2.0 / zoom;
        if self
            .pen_nodes
            .last()
            .is_some_and(|last| (*last - doc_pos).length() <= dup_tol)
        {
            return;
        }
        self.pen_nodes.push(doc_pos);
        self.pen_handles.push(PathHandles::default());
        self.status = if self.pen_nodes.len() == 1 {
            "Pen: click to place the next point · Ctrl+Z undoes last point · click first point to close".to_string()
        } else {
            format!(
                "Pen: {} points · Ctrl+Z to undo point · click first point to close",
                self.pen_nodes.len()
            )
        };
    }

    /// Undo only the most recently placed Pen anchor instead of undoing the
    /// prior document commit (matching Fireworks CS6).
    pub fn pen_undo_last_node(&mut self) {
        if self.pen_nodes.pop().is_some() {
            let _ = self.pen_handles.pop();
            self.pen_drag_anchor = None;
            self.status = if self.pen_nodes.is_empty() {
                "Pen path cleared".to_string()
            } else {
                format!("Pen: undid last point ({} remaining)", self.pen_nodes.len())
            };
        }
    }

    /// Update the symmetric control handles for the anchor being created by a Pen drag.
    pub fn pen_update_active_handle(&mut self, doc_pos: Vec2) {
        let Some(index) = self.pen_drag_anchor else {
            return;
        };
        let Some(anchor) = self.pen_nodes.get(index).copied() else {
            self.pen_drag_anchor = None;
            return;
        };
        let Some(handles) = self.pen_handles.get_mut(index) else {
            return;
        };
        *handles = PathHandles::from_symmetric_drag(doc_pos - anchor);
    }

    pub fn pen_end_active_handle_drag(&mut self) {
        self.pen_drag_anchor = None;
    }

    /// Commit the in-progress Pen contour. A closed contour needs three points; an open one
    /// needs two. Short or empty paths are discarded rather than creating degenerate objects.
    pub fn finish_pen_path(&mut self, closed: bool) {
        let closed = closed && self.pen_nodes.len() >= 3;
        if self.pen_nodes.len() < 2 {
            self.pen_nodes.clear();
            self.pen_handles.clear();
            self.pen_drag_anchor = None;
            return;
        }
        self.push_undo("Draw Path");
        let points = std::mem::take(&mut self.pen_nodes);
        let mut handles = std::mem::take(&mut self.pen_handles);
        handles.resize(points.len(), PathHandles::default());
        self.pen_drag_anchor = None;
        let obj = Obj::new(
            Shape::Path {
                points,
                closed,
                handles,
            },
            if closed { Some(self.fill) } else { None },
            Some(self.stroke),
        );
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
        self.status = if closed {
            "Closed vector path created".to_string()
        } else {
            "Open vector path created — use Subselection (A) to edit nodes".to_string()
        };
    }

    /// Font families present in the active document, plus the built-in choices.
    /// Menus use this instead of a fixed list so imported and edited documents surface
    /// the fonts they actually contain.
    pub fn text_font_families(&self) -> Vec<String> {
        let mut families = Vec::new();
        for layer in &self.doc().page().layers {
            for obj in &layer.objects {
                if let Shape::Text { font_family, .. } = &obj.kind
                    && !families.iter().any(|f| f == font_family)
                {
                    families.push(font_family.clone());
                }
            }
        }
        for built_in in ["Sans-Serif", "Serif", "Monospace", "Display", "Geometric"] {
            if !families.iter().any(|f| f == built_in) {
                families.push(built_in.to_string());
            }
        }
        families
    }

    /// Text sizes used by the active document, ordered and de-duplicated, followed by
    /// The common preset ladder. The menu marks the selected text's size.
    pub fn text_sizes(&self) -> Vec<f32> {
        let mut sizes = Vec::new();
        for layer in &self.doc().page().layers {
            for obj in &layer.objects {
                if let Shape::Text { size, .. } = &obj.kind
                    && !sizes.iter().any(|s: &f32| (*s - *size).abs() < 0.01)
                {
                    sizes.push(*size);
                }
            }
        }
        for preset in [12.0, 18.0, 24.0, 36.0, 48.0, 72.0] {
            if !sizes.iter().any(|s| (*s - preset).abs() < 0.01) {
                sizes.push(preset);
            }
        }
        sizes.sort_by(|a, b| a.total_cmp(b));
        sizes
    }

    /// The currently selected text style, when the selection is a text object.
    pub fn selected_text_style(&self) -> Option<(String, f32)> {
        match &self.selected_object()?.kind {
            Shape::Text {
                font_family, size, ..
            } => Some((font_family.clone(), *size)),
            _ => None,
        }
    }

    // ---- Pointer handling --------------------------------------------------

    pub fn snap_pos(&self, mut p: Vec2) -> Vec2 {
        let tol = self.snap_tolerance.max(0.5) / self.doc().zoom.max(0.25);
        let page = self.doc().page();
        let mut best_dx = tol;
        let mut best_dy = tol;
        let mut snap_x = p.x;
        let mut snap_y = p.y;
        let mut x_targets: Vec<f32> = Vec::new();
        let mut y_targets: Vec<f32> = Vec::new();
        if self.snap_to_guides {
            x_targets.extend(page.guides_v.clone());
            y_targets.extend(page.guides_h.clone());
        }
        if self.snap_to_canvas_center {
            x_targets.extend([0.0, page.width * 0.5, page.width]);
            y_targets.extend([0.0, page.height * 0.5, page.height]);
        }
        if !x_targets.is_empty() || !y_targets.is_empty() {
            for vx in x_targets {
                let d = (p.x - vx).abs();
                if d < best_dx {
                    best_dx = d;
                    snap_x = vx;
                }
            }
            for hy in y_targets {
                let d = (p.y - hy).abs();
                if d < best_dy {
                    best_dy = d;
                    snap_y = hy;
                }
            }
            p = Vec2::new(snap_x, snap_y);
        }
        if self.snap_to_grid && self.grid_size >= 2.0 {
            let g = self.grid_size;
            let grid_tol = self.snap_tolerance.max(0.5).min(g * 0.5);
            let gx = (p.x / g).round() * g;
            let gy = (p.y / g).round() * g;
            let sx = if (p.x - gx).abs() <= grid_tol {
                gx
            } else {
                p.x
            };
            let sy = if (p.y - gy).abs() <= grid_tol {
                gy
            } else {
                p.y
            };
            Vec2::new(sx, sy)
        } else {
            p
        }
    }

    /// Ensures a vector object is selected (picking the hit object or nearest vector within
    /// `search_radius` if needed) and converts vector primitives in-place to `Shape::Path`
    /// without changing the active tool or pushing an extra undo entry.
    fn ensure_selected_vector_as_path(&mut self, pos: Vec2, search_radius: f32) -> bool {
        let is_vector = |o: &Obj| {
            matches!(
                o.kind,
                Shape::Path { .. }
                    | Shape::Rect { .. }
                    | Shape::Ellipse { .. }
                    | Shape::Polygon { .. }
                    | Shape::Line { .. }
                    | Shape::Gradient { .. }
            )
        };
        if !self.selected_object().as_ref().is_some_and(is_vector) {
            if let Some((layer, index)) = canvas::hit_test(self, pos)
                && self
                    .doc()
                    .page()
                    .layers
                    .get(layer)
                    .and_then(|l| l.objects.get(index))
                    .is_some_and(is_vector)
            {
                self.selected_layer = layer;
                self.select_single(Some(index));
            } else {
                // Fallback: find the closest vector outline within `search_radius` across visible layers.
                let mut best: Option<(f32, usize, usize)> = None;
                let layers = &self.doc().page().layers;
                for (li, layer) in layers.iter().enumerate().rev() {
                    if !crate::doc::layer_effective_visible(layers, li) || layer.locked {
                        continue;
                    }
                    for (oi, obj) in layer.objects.iter().enumerate().rev() {
                        if !obj.visible || obj.locked || !is_vector(obj) {
                            continue;
                        }
                        let pts = Self::obj_to_polygon_points(obj);
                        if pts.len() < 2 {
                            continue;
                        }
                        let closed = !matches!(
                            obj.kind,
                            Shape::Line { .. } | Shape::Path { closed: false, .. }
                        );
                        let seg_count = if closed { pts.len() } else { pts.len() - 1 };
                        for i in 0..seg_count {
                            let d = point_segment_distance(pos, pts[i], pts[(i + 1) % pts.len()]);
                            if d <= search_radius && best.is_none_or(|(bd, _, _)| d < bd) {
                                best = Some((d, li, oi));
                            }
                        }
                    }
                }
                if let Some((_, li, oi)) = best {
                    self.selected_layer = li;
                    self.select_single(Some(oi));
                }
            }
        }
        let Some(obj) = self.selected_object() else {
            return false;
        };
        if matches!(obj.kind, Shape::Path { .. }) {
            return true;
        }
        if !is_vector(&obj) {
            return false;
        }
        let (pts, hdls) = Self::obj_to_path_with_handles(&obj);
        if pts.len() < 2 {
            return false;
        }
        let closed = !matches!(obj.kind, Shape::Line { .. });
        let override_fill = match &obj.kind {
            Shape::Gradient { from, .. } => Some(Some(*from)),
            _ => None,
        };
        self.with_selected_mut(|o| {
            o.smart_shape = None;
            o.kind = Shape::Path {
                points: pts,
                closed,
                handles: hdls,
            };
            if let Some(f) = override_fill {
                o.fill = f;
            }
            o.path_triangulation_cache = crate::geometry::PathTriangulationCache::default();
        });
        true
    }

    /// Subdivides segments near the brush and smoothly displaces vertices along `cur - prev`
    /// (Fireworks CS6 Freeform push/pull & Reshape Area behavior).
    fn deform_path_with_brush(
        points: &mut Vec<Vec2>,
        handles: &mut Vec<PathHandles>,
        closed: bool,
        prev: Vec2,
        cur: Vec2,
        radius: f32,
        strength: f32,
    ) -> bool {
        if points.len() < 2 || radius <= 1.0 {
            return false;
        }
        let delta = cur - prev;
        if delta.length_sq() < 1e-4 {
            return false;
        }
        let max_seg_len = (radius * 0.28).max(4.0);
        const MAX_POINTS: usize = 512;

        // Pass 1: subdivide long segments passing through the brush footprint so edges bend smoothly.
        if points.len() < MAX_POINTS {
            let n = points.len();
            let seg_count = if closed { n } else { n - 1 };
            let mut subdivided = Vec::with_capacity(n + 16);
            for i in 0..seg_count {
                let a = points[i];
                let b = points[(i + 1) % n];
                subdivided.push(a);
                let seg_len = (b - a).length();
                if seg_len > max_seg_len && subdivided.len() < MAX_POINTS {
                    let near = point_segment_distance(prev, a, b) <= radius * 1.15
                        || point_segment_distance(cur, a, b) <= radius * 1.15;
                    if near {
                        let steps = ((seg_len / max_seg_len).ceil() as usize)
                            .min(MAX_POINTS.saturating_sub(subdivided.len()).max(1));
                        for s in 1..steps {
                            let t = s as f32 / steps as f32;
                            subdivided.push(a + (b - a) * t);
                        }
                    }
                }
            }
            if !closed && let Some(&last) = points.last() {
                subdivided.push(last);
            }
            if subdivided.len() != points.len() {
                let count = subdivided.len();
                *points = subdivided;
                *handles = vec![PathHandles::default(); count];
            }
        }

        // Pass 2: smoothstep displacement of vertices within `radius`.
        let mut moved = false;
        for (i, p) in points.iter_mut().enumerate() {
            let dist = (*p - prev).length().min((*p - cur).length());
            if dist < radius {
                let u = (1.0 - dist / radius).clamp(0.0, 1.0);
                let falloff = u * u * (3.0 - 2.0 * u) * strength;
                *p += delta * falloff;
                if let Some(h) = handles.get_mut(i) {
                    // Scale down stale Bezier handles on deformed vertices so they don't loop back.
                    h.incoming *= 1.0 - falloff * 0.5;
                    h.outgoing *= 1.0 - falloff * 0.5;
                }
                moved = true;
            }
        }
        moved
    }

    /// Replaces the segment of `points` between the closest projections of `stroke[0]` and
    /// `stroke[last]` (choosing the shorter arc on closed paths).
    fn redraw_path_segment(
        points: &mut Vec<Vec2>,
        handles: &mut Vec<PathHandles>,
        closed: bool,
        stroke: &[Vec2],
    ) -> bool {
        if points.len() < 2 || stroke.len() < 2 {
            return false;
        }
        let project_onto_path = |pts: &[Vec2], target: Vec2| -> (usize, f32, Vec2) {
            let n = pts.len();
            let segs = if closed { n } else { n - 1 };
            let mut best = (0usize, 0.0f32, pts[0], f32::INFINITY);
            for i in 0..segs {
                let a = pts[i];
                let b = pts[(i + 1) % n];
                let ab = b - a;
                let len_sq = ab.length_sq();
                let t = if len_sq > 1e-6 {
                    ((target - a).dot(ab) / len_sq).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let proj = a + ab * t;
                let d2 = (proj - target).length_sq();
                if d2 < best.3 {
                    best = (i, t, proj, d2);
                }
            }
            (best.0, best.1, best.2)
        };

        let mut work = points.clone();
        let insert_cut = |pts: &mut Vec<Vec2>, target: Vec2| -> usize {
            let (seg, t, proj) = project_onto_path(pts, target);
            if t <= 0.02 {
                seg
            } else if t >= 0.98 {
                (seg + 1) % pts.len()
            } else {
                let idx = seg + 1;
                pts.insert(idx, proj);
                idx
            }
        };

        let i0 = insert_cut(&mut work, stroke[0]);
        let i1 = insert_cut(&mut work, stroke[stroke.len() - 1]);
        if i0 == i1 {
            return false;
        }
        let n = work.len();

        let next_pts = if closed {
            // Measure forward (i0 -> i1) vs backward (i1 -> i0) arc lengths and replace the shorter one.
            let arc_len = |from: usize, to: usize| -> f32 {
                let mut cur = from;
                let mut total = 0.0f32;
                while cur != to {
                    let next = (cur + 1) % n;
                    total += (work[next] - work[cur]).length();
                    cur = next;
                }
                total
            };
            let fwd_len = arc_len(i0, i1);
            let bwd_len = arc_len(i1, i0);
            let mut out = Vec::with_capacity(n + stroke.len());
            if fwd_len <= bwd_len {
                // Replace forward arc (i0 -> i1) with `stroke`, keep backward arc (i1 -> i0).
                out.extend_from_slice(stroke);
                let mut cur = (i1 + 1) % n;
                while cur != i0 {
                    out.push(work[cur]);
                    cur = (cur + 1) % n;
                }
            } else {
                // Replace backward arc (i1 -> i0) with reversed `stroke`, keep forward arc (i0 -> i1).
                for &pt in stroke.iter().rev() {
                    out.push(pt);
                }
                let mut cur = (i0 + 1) % n;
                while cur != i1 {
                    out.push(work[cur]);
                    cur = (cur + 1) % n;
                }
            }
            out
        } else {
            let (lo, hi, replacement): (usize, usize, Vec<Vec2>) = if i0 <= i1 {
                (i0, i1, stroke.to_vec())
            } else {
                let mut rev = stroke.to_vec();
                rev.reverse();
                (i1, i0, rev)
            };
            let mut out = Vec::with_capacity(n + replacement.len());
            out.extend_from_slice(&work[..lo]);
            out.extend(replacement);
            if hi + 1 < n {
                out.extend_from_slice(&work[hi + 1..]);
            }
            out
        };

        if next_pts.len() < 2 {
            return false;
        }
        let count = next_pts.len();
        *points = next_pts;
        *handles = vec![PathHandles::default(); count];
        true
    }

    pub fn on_pointer_down(
        &mut self,
        raw_doc_pos: Vec2,
        screen: Vec2,
        alt: bool,
        ctrl: bool,
        shift: bool,
    ) {
        self.on_pointer_down_with_touch(raw_doc_pos, screen, alt, ctrl, shift, false);
    }

    pub fn on_pointer_down_with_touch(
        &mut self,
        raw_doc_pos: Vec2,
        _screen: Vec2,
        alt: bool,
        ctrl: bool,
        shift: bool,
        touch: bool,
    ) {
        // Freehand samples must retain pointer precision; guide/grid snapping belongs to placed
        // geometry and would make brush and eraser dabs jump to nearby guides.
        let doc_pos = if matches!(
            self.tool,
            Tool::Brush
                | Tool::Pencil
                | Tool::Eraser
                | Tool::Stamp
                | Tool::Smudge
                | Tool::Blur
                | Tool::Sharpen
                | Tool::Dodge
                | Tool::Burn
                | Tool::Freeform
                | Tool::VectorPath
                | Tool::RedrawPath
                | Tool::ReshapeArea
                | Tool::PathScrubberAdd
                | Tool::PathScrubberSub
                | Tool::Lasso
                | Tool::PolygonLasso
        ) {
            raw_doc_pos
        } else {
            self.snap_pos(raw_doc_pos)
        };
        match self.tool {
            Tool::Hand => {
                self.drag = Some(Drag {
                    kind: DragKind::Pan,
                    start: raw_doc_pos,
                    current: raw_doc_pos,
                    orig_bounds: None,
                    path: vec![],
                });
            }
            Tool::Zoom => {
                let factor = if alt {
                    1.0 / constants::ZOOM_STEP
                } else {
                    constants::ZOOM_STEP
                };
                self.set_zoom(self.doc().zoom * factor);
            }
            Tool::Fit => {
                self.fit_in_window();
            }
            Tool::Select | Tool::Subselect | Tool::Scale => {
                if matches!(self.tool, Tool::Select | Tool::Scale | Tool::Subselect)
                    && let Some(handle) =
                        canvas::hit_test_gradient_handle_for_pointer(self, raw_doc_pos, touch)
                {
                    self.push_undo("Edit Gradient Direction");
                    let kind = match handle {
                        canvas::GradientHandle::Start => DragKind::GradientStart,
                        canvas::GradientHandle::End => DragKind::GradientEnd,
                        canvas::GradientHandle::Bar => DragKind::GradientBar,
                    };
                    self.drag = Some(Drag {
                        kind,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: None,
                        path: vec![],
                    });
                    return;
                }
                // Check active path's Bezier handles & anchor nodes BEFORE re-picking another
                // object so clicking a handle that overlaps a neighbor never steals selection.
                if self.tool == Tool::Subselect
                    && let Some((node_idx, incoming)) = if touch {
                        canvas::hit_test_path_control_handle_for_pointer(self, raw_doc_pos, true)
                    } else {
                        canvas::hit_test_path_control_handle(self, raw_doc_pos)
                    }
                {
                    self.selected_path_nodes.clear();
                    self.selected_path_nodes.push(node_idx);
                    self.push_undo("Move Path Handle");
                    self.drag = Some(Drag {
                        kind: DragKind::MovePathHandle(node_idx, incoming),
                        start: doc_pos,
                        current: doc_pos,
                        orig_bounds: None,
                        path: vec![],
                    });
                    return;
                }
                if self.tool == Tool::Subselect
                    && let Some(node_idx) =
                        self.selected_path_node_at_for_pointer(raw_doc_pos, touch)
                {
                    self.begin_path_node_drag(node_idx, doc_pos, shift);
                    return;
                }
                if self.tool == Tool::Subselect {
                    // Keep the current path when a point or handle was hit above. Otherwise
                    // let Subselection switch to the path (or grouped child) under the pointer.
                    if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                        if layer != self.selected_layer || !self.is_selected(index) {
                            self.selected_layer = layer;
                            self.select_single(Some(index));
                        }
                        self.bottom_tab = 0;
                        let zoom = self.doc().zoom.max(0.1);
                        let group_path = self
                            .selected_object()
                            .map(|o| canvas::hit_test_group_child(&o, raw_doc_pos, zoom))
                            .unwrap_or_default();
                        if group_path != self.selected_group_path {
                            self.selected_group_path = group_path;
                            self.selected_path_nodes.clear();
                        }
                    } else if self.selected_object().is_none() {
                        let _ = self.ensure_selection_at(raw_doc_pos);
                    }
                    if let Some(node_idx) =
                        self.selected_path_node_at_for_pointer(raw_doc_pos, touch)
                    {
                        self.begin_path_node_drag(node_idx, doc_pos, shift);
                        return;
                    }
                }
                if self.tool == Tool::Subselect
                    && let Some(obj) = self.selected_subselect_object()
                    && matches!(
                        &obj.kind,
                        Shape::Rect { .. } | Shape::Ellipse { .. } | Shape::Polygon { .. }
                    )
                    && {
                        // Only a press near the outline may convert the smart
                        // shape: an interior press must fall through to plain
                        // selection/move instead of converting the shape and
                        // dragging whichever corner happens to be nearest.
                        let outline = Self::obj_to_polygon_points(&obj);
                        let tol = (if touch { 20.0 } else { 14.0 }) / self.doc().zoom.max(0.1);
                        outline
                            .windows(2)
                            .any(|seg| point_segment_distance(raw_doc_pos, seg[0], seg[1]) <= tol)
                            || (outline.first().is_some_and(|first| {
                                outline.last().is_some_and(|last| {
                                    point_segment_distance(raw_doc_pos, *last, *first) <= tol
                                })
                            }))
                    }
                {
                    // Do not destroy the smart shape on a click: hold the press as a
                    // pending node edit and convert only once a real drag starts.
                    self.drag = Some(Drag {
                        kind: DragKind::PendingSmartNode,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: None,
                        path: vec![],
                    });
                    return;
                }
                if let Some(auto_h) =
                    canvas::hit_test_auto_handle_for_pointer(self, raw_doc_pos, touch)
                {
                    let kind = match auto_h {
                        0 => {
                            self.push_undo("Adjust Corner Radius");
                            DragKind::AdjustCornerRadius
                        }
                        2 => {
                            self.push_undo("Adjust Smart Shape");
                            DragKind::AdjustSmartParam
                        }
                        _ => {
                            self.push_undo("Adjust Star Pointiness");
                            DragKind::AdjustStarInner
                        }
                    };
                    self.drag = Some(Drag {
                        kind,
                        start: doc_pos,
                        current: doc_pos,
                        orig_bounds: None,
                        path: vec![],
                    });
                    return;
                }
                if canvas::hit_test_rotate_handle_for_pointer(self, raw_doc_pos, touch)
                    && let Some((lo, hi)) = self.selected_bounds()
                {
                    let center = (lo + hi) * 0.5;
                    let start_ang = (raw_doc_pos.y - center.y).atan2(raw_doc_pos.x - center.x);
                    self.rotate_pivot = center;
                    self.rotate_start_angle = start_ang;
                    self.rotate_last_angle = start_ang;
                    self.push_undo("Rotate");
                    self.drag = Some(Drag {
                        kind: DragKind::Rotate,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: Some((lo, hi)),
                        path: vec![],
                    });
                    return;
                }
                if let Some(handle_idx) =
                    canvas::hit_test_handle_for_pointer(self, raw_doc_pos, touch)
                {
                    let orig = self.selected_bounds();
                    self.push_undo("Resize");
                    self.drag = Some(Drag {
                        kind: DragKind::Resize(handle_idx),
                        start: doc_pos,
                        current: doc_pos,
                        orig_bounds: orig,
                        path: vec![],
                    });
                    return;
                }
                let hit = canvas::hit_test(self, raw_doc_pos);
                match hit {
                    Some((layer, index)) => {
                        self.bottom_tab = 0;
                        if (shift || ctrl) && !alt {
                            // Compose the multi-selection across layers without starting a
                            // move drag: shift/ctrl+click toggles membership in place.
                            if self.selected_layer != layer {
                                // Cross-layer toggle: add/remove in the extras, never collapse.
                                let existing = self
                                    .selected_extra_layers
                                    .iter()
                                    .position(|&(li, oi)| li == layer && oi == index);
                                if let Some(pos) = existing {
                                    self.selected_extra_layers.remove(pos);
                                } else {
                                    self.selected_extra_layers.push((layer, index));
                                }
                                // Promote the first extra layer to primary when the primary
                                // layer holds no picks.
                                if self.selected_set.is_empty()
                                    && !self.selected_extra_layers.is_empty()
                                {
                                    let first_li = self.selected_extra_layers[0].0;
                                    let mut new_primary = Vec::new();
                                    let mut new_extras = Vec::new();
                                    for (li, oi) in self.selected_extra_layers.drain(..) {
                                        if li == first_li {
                                            new_primary.push(oi);
                                        } else {
                                            new_extras.push((li, oi));
                                        }
                                    }
                                    self.selected_extra_layers = new_extras;
                                    self.selected_set = new_primary;
                                    self.selected_layer = first_li;
                                }
                                self.selected = self.selected_set.last().copied();
                            } else {
                                self.toggle_select(index);
                            }
                            self.status = format!(
                                "{} object(s) selected",
                                self.selected_set.len() + self.selected_extra_layers.len()
                            );
                            return;
                        } else if !self.is_selected(index) || self.selected_layer != layer {
                            self.selected_layer = layer;
                            self.select_single(Some(index));
                        }
                        if alt {
                            self.duplicate_selected();
                        } else {
                            self.push_undo("Move");
                        }
                        self.drag = Some(Drag {
                            kind: DragKind::Move,
                            start: doc_pos,
                            current: doc_pos,
                            orig_bounds: None,
                            path: vec![],
                        });
                    }
                    None => {
                        let keep_path_for_subselect = self.tool == Tool::Subselect
                            && self.selected_subselect_object().is_some_and(|o| {
                                matches!(o.kind, Shape::Path { .. } | Shape::Line { .. })
                            });
                        if !shift && !ctrl && !keep_path_for_subselect {
                            self.clear_selection();
                        }
                        self.drag = Some(Drag {
                            kind: DragKind::Marquee,
                            start: doc_pos,
                            current: doc_pos,
                            orig_bounds: None,
                            path: vec![],
                        });
                    }
                }
            }
            Tool::Marquee | Tool::OvalMarquee | Tool::Crop => {
                self.drag = Some(Drag {
                    kind: DragKind::Marquee,
                    start: doc_pos,
                    current: doc_pos,
                    orig_bounds: None,
                    path: vec![],
                });
            }
            Tool::Lasso => {
                self.drag = Some(Drag {
                    kind: DragKind::Lasso,
                    start: raw_doc_pos,
                    current: raw_doc_pos,
                    orig_bounds: None,
                    path: vec![raw_doc_pos],
                });
            }
            Tool::PolygonLasso => {
                self.polygon_lasso_add_node(raw_doc_pos, shift);
            }
            Tool::Wand => {
                if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                    if matches!(
                        self.doc().page().layers[layer].objects[index].kind,
                        Shape::Bitmap { .. }
                    ) && self.try_select_bitmap_wand(layer, index, raw_doc_pos, shift)
                    {
                        return;
                    }
                    let target_fill = self.doc().page().layers[layer].objects[index].fill;
                    let mut picked = if shift {
                        self.selected_set.clone()
                    } else {
                        Vec::new()
                    };
                    self.selected_layer = layer;
                    for (idx, obj) in self.doc().page().layers[layer].objects.iter().enumerate() {
                        if !obj.visible || obj.locked {
                            continue;
                        }
                        let matches_color = match (target_fill, obj.fill) {
                            (Some(a), Some(b)) => {
                                (a.r() as i32 - b.r() as i32).abs()
                                    + (a.g() as i32 - b.g() as i32).abs()
                                    + (a.b() as i32 - b.b() as i32).abs()
                                    <= 48
                            }
                            (None, None) => true,
                            _ => false,
                        };
                        if matches_color && !picked.contains(&idx) {
                            picked.push(idx);
                        }
                    }
                    self.selected = Some(index);
                    self.selected_set = picked;
                    self.status = format!(
                        "Magic Wand selected {} color-matched object(s)",
                        self.selected_set.len()
                    );
                } else {
                    self.clear_selection();
                    self.status =
                        "Magic Wand: click an object to select matching colors".to_string();
                }
            }
            Tool::Rectangle
            | Tool::RoundedRect
            | Tool::Ellipse
            | Tool::Line
            | Tool::Polygon
            | Tool::Star
            | Tool::Slice
            | Tool::Hotspot => {
                self.drag = Some(Drag {
                    kind: DragKind::Create,
                    start: doc_pos,
                    current: doc_pos,
                    orig_bounds: None,
                    path: vec![],
                });
            }
            Tool::Path => {
                // Pen anchors are click-placed, not a freehand drag. The canvas owns the
                // click path and calls `pen_add_node`; this branch handles pointer-down from
                // non-canvas callers (tests and accessibility paths) as a single anchor.
                if self.pen_nodes.is_empty() {
                    self.pen_add_node(doc_pos);
                }
            }
            Tool::Knife | Tool::FreehandKnife | Tool::PathEraser => {
                self.drag = Some(Drag {
                    kind: DragKind::KnifeCut,
                    start: doc_pos,
                    current: doc_pos,
                    orig_bounds: None,
                    path: vec![doc_pos],
                });
            }
            Tool::Scissors => {
                if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                    self.selected_layer = layer;
                    self.select_single(Some(index));
                    self.split_selected_path();
                    self.status = "Scissors: split selected path at clicked point".to_string();
                } else {
                    self.status =
                        "Scissors: click on a vector shape or path to split it".to_string();
                }
            }
            Tool::Mirror => {
                if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                    self.selected_layer = layer;
                    self.select_single(Some(index));
                }
                self.drag = Some(Drag {
                    kind: DragKind::Mirror,
                    start: doc_pos,
                    current: doc_pos,
                    orig_bounds: None,
                    path: vec![],
                });
            }
            Tool::Text | Tool::VerticalText | Tool::TextOnPath | Tool::AreaText => {
                let text_tool = self.tool;
                let clicked_path_pts = if text_tool == Tool::TextOnPath {
                    canvas::hit_test(self, raw_doc_pos).and_then(|(li, oi)| {
                        let target = &self.doc().page().layers[li].objects[oi];
                        let pts = Self::obj_to_polygon_points(target);
                        if pts.len() >= 2 { Some(pts) } else { None }
                    })
                } else {
                    None
                };
                self.push_undo(match text_tool {
                    Tool::VerticalText => "Add Vertical Text",
                    Tool::TextOnPath => "Add Text on Path",
                    Tool::AreaText => "Add Area Text",
                    _ => "Add Text",
                });
                let mut obj = Obj::new(
                    Shape::Text {
                        at: doc_pos,
                        text: match text_tool {
                            Tool::TextOnPath => "Text on Path".to_string(),
                            Tool::VerticalText => "Vertical".to_string(),
                            Tool::AreaText => "Area text\nSecond line".to_string(),
                            _ => String::new(),
                        },
                        size: 24.0,
                        bold: false,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(self.fill),
                    None,
                );
                if text_tool == Tool::VerticalText {
                    obj.effects.push(LiveEffect::TextOnPath {
                        points: vec![doc_pos, doc_pos + Vec2::new(0.0, 320.0)],
                        offset: 0.0,
                        orientation: 1,
                        enabled: true,
                    });
                } else if text_tool == Tool::TextOnPath {
                    let spine = clicked_path_pts.unwrap_or_else(|| {
                        // Smooth 240px curved arc when clicking empty canvas.
                        (0..=16)
                            .map(|i| {
                                let t = i as f32 / 16.0;
                                let x = doc_pos.x + t * 240.0;
                                let y = doc_pos.y - (t * std::f32::consts::PI).sin() * 44.0;
                                Vec2::new(x, y)
                            })
                            .collect()
                    });
                    obj.effects.push(LiveEffect::TextOnPath {
                        points: spine,
                        offset: 0.0,
                        orientation: 0,
                        enabled: true,
                    });
                }
                let index = self.push_object(obj);
                self.select_single(Some(index));
                self.inline_text_edit_obj = Some(index);
                self.inline_text_edit_just_opened = true;
                self.textures.clear();
                self.status = match text_tool {
                    Tool::VerticalText => {
                        "Vertical Text: type directly on canvas (Esc or click outside to finish)"
                            .to_string()
                    }
                    Tool::TextOnPath => {
                        "Text on Path: type directly on canvas (Esc or click outside to finish)"
                            .to_string()
                    }
                    Tool::AreaText => {
                        "Area Text: type multi-line text (Enter for new line, Esc to finish)"
                            .to_string()
                    }
                    _ => {
                        "Type text directly on canvas (Esc or click outside to finish)".to_string()
                    }
                };
            }
            Tool::ReplaceColor => {
                if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                    self.selected_layer = layer;
                    self.select_single(Some(index));
                    if let Some(color) = self.doc().page().layers[layer].objects[index].fill {
                        self.find_color = color;
                        self.find_replace_mode = FindReplaceMode::FillColor;
                        self.show_find_replace = true;
                        self.status = format!(
                            "Replace Color: {} primed from {} — choose a replacement color",
                            colors::hex_of(color),
                            self.doc().page().layers[layer].objects[index].name
                        );
                    } else {
                        self.status =
                            "This object has no flat fill to replace — use Find & Replace > Any object color for gradients/effects".to_string();
                    }
                }
            }
            Tool::RedEye => {
                self.run_red_eye_removal();
            }
            Tool::Picker => {
                let (picked, hit) = self.sample_color_at(raw_doc_pos);
                if let Some((target, prev_tool)) = self.pending_eyedropper.take() {
                    match target {
                        EyedropperTarget::SelectedFill => {
                            self.push_undo("Sample Fill Color");
                            self.fill = picked;
                            if self.selected.is_some() || !self.selected_set.is_empty() {
                                self.set_selected_fill(Some(picked));
                            }
                            self.status = format!(
                                "Sampled Fill color {} (selection preserved)",
                                colors::hex_of(picked)
                            );
                        }
                        EyedropperTarget::SelectedStroke => {
                            self.push_undo("Sample Stroke Color");
                            self.stroke = picked;
                            if self.selected.is_some() || !self.selected_set.is_empty() {
                                self.set_selected_stroke(Some(picked));
                            }
                            self.status = format!(
                                "Sampled Stroke color {} (selection preserved)",
                                colors::hex_of(picked)
                            );
                        }
                        EyedropperTarget::CanvasBg => {
                            self.push_undo("Canvas Background");
                            let page = self.doc_mut().page_mut();
                            page.bg_color = picked;
                            page.transparent_bg = false;
                            self.status = format!(
                                "Set Canvas Background to {} (selection preserved)",
                                colors::hex_of(picked)
                            );
                        }
                        EyedropperTarget::GradientStop => {
                            if let Some(mut g) =
                                self.selected_object().and_then(|o| o.gradient.clone())
                            {
                                g.normalize_stops();
                                let idx = self
                                    .selected_gradient_stop
                                    .min(g.stops.len().saturating_sub(1));
                                if let Some(stop) = g.stops.get_mut(idx) {
                                    let [pr, pg, pb, _] = picked.to_srgba_unmultiplied();
                                    stop.color =
                                        Color32::from_rgba_unmultiplied(pr, pg, pb, stop.color.a());
                                    g.normalize_stops();
                                    self.push_undo("Sample Gradient Stop Color");
                                    self.set_selected_gradient(Some(g));
                                    self.status = format!(
                                        "Sampled Gradient Stop {} color {}",
                                        idx + 1,
                                        colors::hex_of(picked)
                                    );
                                }
                            }
                        }
                        EyedropperTarget::LiveEffectColor {
                            effect_idx,
                            secondary,
                        } => {
                            let [pr, pg, pb, _] = picked.to_srgba_unmultiplied();
                            let applied = if let Some(obj) = self.selected_object()
                                && let Some(eff) = obj.effects.get(effect_idx).cloned()
                            {
                                let mut updated = eff;
                                let set_rgb = |c: &mut Color32| {
                                    *c = Color32::from_rgba_unmultiplied(pr, pg, pb, c.a());
                                };
                                let matched = match &mut updated {
                                    LiveEffect::SolidShadow { color, .. }
                                    | LiveEffect::DropShadow { color, .. }
                                    | LiveEffect::InnerShadow { color, .. }
                                    | LiveEffect::Glow { color, .. } => {
                                        set_rgb(color);
                                        true
                                    }
                                    LiveEffect::Bevel {
                                        highlight, shadow, ..
                                    } => {
                                        if secondary {
                                            set_rgb(shadow);
                                        } else {
                                            set_rgb(highlight);
                                        }
                                        true
                                    }
                                    _ => false,
                                };
                                if matched {
                                    self.push_undo("Sample Filter Color");
                                    self.update_live_effect(effect_idx, updated);
                                    true
                                } else {
                                    false
                                }
                            } else {
                                false
                            };
                            if applied {
                                self.status = format!(
                                    "Sampled Filter color {} (selection preserved)",
                                    colors::hex_of(picked)
                                );
                            } else {
                                self.fill = picked;
                                self.status =
                                    format!("Picked Fill color {}", colors::hex_of(picked));
                            }
                        }
                    }
                    self.set_tool(prev_tool);
                } else {
                    if let Some((layer, index)) = hit {
                        self.selected_layer = layer;
                        self.select_single(Some(index));
                    }
                    if shift {
                        self.stroke = picked;
                        self.status = format!("Picked Stroke color {}", colors::hex_of(picked));
                    } else {
                        self.fill = picked;
                        self.status = format!("Picked Fill color {}", colors::hex_of(picked));
                    }
                }
            }
            Tool::Fill => {
                if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                    self.selected_layer = layer;
                    self.select_single(Some(index));
                    let is_bitmap = matches!(
                        self.doc().page().layers[layer].objects[index].kind,
                        Shape::Bitmap { .. }
                    );
                    if is_bitmap {
                        let filled =
                            self.flood_fill_bitmap_at(layer, index, raw_doc_pos, self.fill);
                        self.status = if filled > 0 {
                            format!(
                                "Flood-filled {filled} pixel(s) with {}",
                                colors::hex_of(self.fill)
                            )
                        } else {
                            "Paint Bucket: clicked area already matches fill color".to_string()
                        };
                    } else {
                        self.push_undo("Fill Object");
                        self.set_selected_fill(Some(self.fill));
                        self.status =
                            format!("Filled selected object with {}", colors::hex_of(self.fill));
                    }
                } else if self.selected.is_some() || !self.selected_set.is_empty() {
                    self.clear_selection();
                    self.status =
                        "Deselected — click an object to fill it, or click empty canvas again to fill background"
                            .to_string();
                } else {
                    self.push_undo("Fill Canvas Background");
                    let fill = if self.tool == Tool::Pencil {
                        self.stroke
                    } else {
                        self.fill
                    };
                    self.doc_mut().page_mut().bg_color = fill;
                    self.doc_mut().page_mut().sync_state();
                    self.textures.clear();
                    self.status = "Filled canvas background".to_string();
                }
            }
            Tool::Gradient => {
                if let Some(handle) = canvas::hit_test_gradient_handle(self, raw_doc_pos) {
                    self.push_undo("Edit Gradient Direction");
                    let kind = match handle {
                        canvas::GradientHandle::Start => DragKind::GradientStart,
                        canvas::GradientHandle::End => DragKind::GradientEnd,
                        canvas::GradientHandle::Bar => DragKind::GradientBar,
                    };
                    self.drag = Some(Drag {
                        kind,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: None,
                        path: vec![],
                    });
                } else {
                    self.drag = Some(Drag {
                        kind: DragKind::Create,
                        start: doc_pos,
                        current: doc_pos,
                        orig_bounds: None,
                        path: vec![],
                    });
                }
            }
            Tool::Brush | Tool::Pencil => {
                let is_pencil = self.tool == Tool::Pencil;
                self.push_undo(if is_pencil { "Pencil" } else { "Brush Stroke" });
                self.ensure_bitmap_target_at(doc_pos);
                self.paint_brush_at_with_feather(doc_pos, is_pencil.then_some(0.0));
                self.drag = Some(Drag {
                    kind: DragKind::Paint,
                    start: doc_pos,
                    current: doc_pos,
                    orig_bounds: None,
                    path: vec![doc_pos],
                });
            }
            Tool::Smudge => {
                if self.bitmap_target_at(doc_pos) {
                    self.push_undo("Smudge");
                    self.drag = Some(Drag {
                        kind: DragKind::Paint,
                        start: doc_pos,
                        current: doc_pos,
                        orig_bounds: None,
                        path: vec![doc_pos],
                    });
                }
            }
            Tool::VectorPath => {
                self.push_undo("Vector Path");
                self.drag = Some(Drag {
                    kind: DragKind::Paint,
                    start: raw_doc_pos,
                    current: raw_doc_pos,
                    orig_bounds: None,
                    path: vec![raw_doc_pos],
                });
            }
            Tool::Freeform | Tool::ReshapeArea => {
                let radius = if self.tool == Tool::Freeform {
                    (self.brush_size * 1.6).max(16.0)
                } else {
                    (self.brush_size * 2.5).max(24.0)
                };
                self.push_undo(self.tool.name());
                if !self.ensure_selected_vector_as_path(raw_doc_pos, radius) {
                    self.session_mut().undo.pop();
                    self.status = format!(
                        "{}: select or drag across a vector path/shape to deform it",
                        self.tool.name()
                    );
                    return;
                }
                self.drag = Some(Drag {
                    kind: DragKind::Paint,
                    start: raw_doc_pos,
                    current: raw_doc_pos,
                    orig_bounds: None,
                    path: vec![raw_doc_pos],
                });
            }
            Tool::RedrawPath => {
                self.push_undo("Redraw Path");
                let _ = self.ensure_selected_vector_as_path(raw_doc_pos, 24.0);
                self.drag = Some(Drag {
                    kind: DragKind::Paint,
                    start: raw_doc_pos,
                    current: raw_doc_pos,
                    orig_bounds: None,
                    path: vec![raw_doc_pos],
                });
            }
            Tool::PathScrubberAdd | Tool::PathScrubberSub => {
                let delta = if self.tool == Tool::PathScrubberAdd {
                    0.75
                } else {
                    -0.75
                };
                self.push_undo("Path Scrubber");
                if !self.ensure_selected_vector_as_path(raw_doc_pos, 24.0) {
                    self.session_mut().undo.pop();
                    self.status = "Path Scrubber: select or click a vector path".to_string();
                    return;
                }
                let fallback_stroke = self.stroke;
                self.with_selected_mut(|obj| {
                    if delta > 0.0 && obj.stroke.is_none() {
                        obj.stroke = Some(fallback_stroke);
                    }
                    obj.width = (obj.width + delta).clamp(0.5, 48.0);
                });
                self.status = if delta > 0.0 {
                    "Path Scrubber (+): stroke widened".to_string()
                } else {
                    "Path Scrubber (-): stroke narrowed".to_string()
                };
                self.drag = Some(Drag {
                    kind: DragKind::Paint,
                    start: raw_doc_pos,
                    current: raw_doc_pos,
                    orig_bounds: None,
                    path: vec![raw_doc_pos],
                });
            }
            Tool::Eraser => {
                if self.eraser_magic_mode {
                    if self.magic_eraser_preview {
                        self.magic_eraser_preview_at(raw_doc_pos);
                    } else {
                        self.magic_erase_at(raw_doc_pos);
                    }
                } else {
                    self.eraser_stroke_orig_alpha.clear();
                    self.eraser_stroke_max_strength.clear();
                    if self.bitmap_target_at(raw_doc_pos) {
                        self.push_undo("Erase Pixels");
                        self.snapshot_eraser_stroke(raw_doc_pos);
                        self.erase_at(raw_doc_pos);
                    }
                    self.drag = Some(Drag {
                        kind: DragKind::Paint,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: None,
                        path: vec![raw_doc_pos],
                    });
                }
            }
            Tool::Stamp => {
                // First click (or Alt+click) picks the clone source; the tool then
                // behaves as a brush that clones from that point.
                if alt || self.stamp_source.is_none() {
                    self.stamp_source = Some(raw_doc_pos);
                    self.stamp_offset = None;
                    self.status = format!(
                        "Rubber Stamp source set at ({:.0}, {:.0}) — drag to clone pixels",
                        raw_doc_pos.x, raw_doc_pos.y
                    );
                } else if let Some(src) = self.stamp_source {
                    self.push_undo("Rubber Stamp");
                    let offset = if self.stamp_aligned {
                        self.stamp_offset.unwrap_or(src - raw_doc_pos)
                    } else {
                        src - raw_doc_pos
                    };
                    self.stamp_offset = Some(offset);
                    self.ensure_bitmap_target_at(raw_doc_pos);
                    self.stamp_at(raw_doc_pos, offset);
                    self.drag = Some(Drag {
                        kind: DragKind::Paint,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: None,
                        path: vec![raw_doc_pos],
                    });
                }
            }
            Tool::NineSlice => {
                // Compare exact distance to the 8 outer resize handles vs the 4 inner 9-slice
                // guides and pick whichever is closer (default guides sit at the thirds).
                let hit_tol = 12.0 / self.doc().zoom.max(0.1);
                let mut handled_existing = false;
                if let Some(obj) = self.selected_object()
                    && let Some((lo, hi)) = obj.bounds()
                {
                    let size = hi - lo;
                    let ref_size = obj.bitmap_pixel_size().unwrap_or(size);
                    let scale =
                        Vec2::new(size.x / ref_size.x.max(1.0), size.y / ref_size.y.max(1.0));
                    let insets = obj.nine_slice.unwrap_or([
                        ref_size.x / 3.0,
                        ref_size.y / 3.0,
                        ref_size.x / 3.0,
                        ref_size.y / 3.0,
                    ]);
                    let lines = [
                        lo.x + insets[0] * scale.x,
                        lo.y + insets[1] * scale.y,
                        hi.x - insets[2] * scale.x,
                        hi.y - insets[3] * scale.y,
                    ];
                    let in_x_span =
                        raw_doc_pos.x >= lo.x - hit_tol && raw_doc_pos.x <= hi.x + hit_tol;
                    let in_y_span =
                        raw_doc_pos.y >= lo.y - hit_tol && raw_doc_pos.y <= hi.y + hit_tol;
                    let guide_hit = [
                        (0usize, (raw_doc_pos.x - lines[0]).abs(), in_y_span),
                        (1, (raw_doc_pos.y - lines[1]).abs(), in_x_span),
                        (2, (raw_doc_pos.x - lines[2]).abs(), in_y_span),
                        (3, (raw_doc_pos.y - lines[3]).abs(), in_x_span),
                    ]
                    .into_iter()
                    .filter(|(_, d, valid)| *valid && *d <= hit_tol)
                    .min_by(|a, b| a.1.total_cmp(&b.1));

                    let sel = egui::Rect::from_min_max(lo.to_pos2(), hi.to_pos2());
                    let handle_hit = canvas::hit_test_handle(self, raw_doc_pos).map(|idx| {
                        let hpos = canvas::selection_handles(sel)[idx].to_vec2();
                        (idx, (hpos - raw_doc_pos).length())
                    });

                    match (handle_hit, guide_hit) {
                        (Some((handle_idx, hd)), Some((_, gd, _))) if hd <= gd => {
                            self.push_undo("9-Slice Scale");
                            if obj.nine_slice.is_none() {
                                self.set_selected_nine_slice(Some(insets));
                            }
                            self.drag = Some(Drag {
                                kind: DragKind::Resize(handle_idx),
                                start: doc_pos,
                                current: doc_pos,
                                orig_bounds: Some((lo, hi)),
                                path: vec![],
                            });
                            handled_existing = true;
                        }
                        (_, Some((edge, _, _))) => {
                            self.push_undo("9-Slice Guides");
                            if obj.nine_slice.is_none() {
                                self.set_selected_nine_slice(Some(insets));
                            }
                            self.drag = Some(Drag {
                                kind: DragKind::NineSlice(edge),
                                start: raw_doc_pos,
                                current: raw_doc_pos,
                                orig_bounds: Some((lo, hi)),
                                path: vec![],
                            });
                            handled_existing = true;
                        }
                        (Some((handle_idx, _)), None) => {
                            self.push_undo("9-Slice Scale");
                            if obj.nine_slice.is_none() {
                                self.set_selected_nine_slice(Some(insets));
                            }
                            self.drag = Some(Drag {
                                kind: DragKind::Resize(handle_idx),
                                start: doc_pos,
                                current: doc_pos,
                                orig_bounds: Some((lo, hi)),
                                path: vec![],
                            });
                            handled_existing = true;
                        }
                        (None, None) => {}
                    }
                }
                if !handled_existing {
                    if !self.ensure_selection_at(raw_doc_pos) {
                        return;
                    }
                    if let Some(obj) = self.selected_object()
                        && let Some((lo, hi)) = obj.bounds()
                    {
                        let size = hi - lo;
                        let ref_size = obj.bitmap_pixel_size().unwrap_or(size);
                        if obj.nine_slice.is_none() {
                            self.set_selected_nine_slice(Some([
                                ref_size.x * 0.25,
                                ref_size.y * 0.25,
                                ref_size.x * 0.25,
                                ref_size.y * 0.25,
                            ]));
                        }
                        self.status =
                            "9-Slice Scaling: drag green dashed guides to set corners, or drag outer handles to scale"
                                .to_string();
                    }
                }
            }
            Tool::Skew => {
                // Check rotation knob and transform handles on the current selection BEFORE
                // ensure_selection_at so edge/corner handles outside tight fills are always grabbable.
                if self.selected.is_some()
                    && canvas::hit_test_rotate_handle(self, raw_doc_pos)
                    && let Some((lo, hi)) = self.selected_bounds()
                {
                    let center = (lo + hi) * 0.5;
                    let start_ang = (raw_doc_pos.y - center.y).atan2(raw_doc_pos.x - center.x);
                    self.rotate_pivot = center;
                    self.rotate_start_angle = start_ang;
                    self.rotate_last_angle = start_ang;
                    self.push_undo("Rotate");
                    self.drag = Some(Drag {
                        kind: DragKind::Rotate,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: Some((lo, hi)),
                        path: vec![],
                    });
                    return;
                }
                let grabbed_handle = if self.selected.is_some() {
                    canvas::hit_test_handle(self, raw_doc_pos)
                } else {
                    None
                };
                if grabbed_handle.is_none() && !self.ensure_selection_at(raw_doc_pos) {
                    return;
                }
                if self.selected.is_none() && self.selected_set.is_empty() {
                    self.status = "Select an object to skew".to_string();
                } else {
                    let was_path = matches!(
                        self.selected_object().map(|o| o.kind),
                        Some(Shape::Path { .. })
                    );
                    if self.ensure_editable_path() {
                        if was_path {
                            self.push_undo("Skew");
                        }
                        let orig = self.selected_object().and_then(|o| o.bounds());
                        // Encode the grabbed handle index in path[0].x (-1.0 for body drag)
                        // so side handles shear purely along their axis.
                        let handle_marker = grabbed_handle.map(|h| h as f32).unwrap_or(-1.0);
                        self.drag = Some(Drag {
                            kind: DragKind::Skew,
                            start: raw_doc_pos,
                            current: raw_doc_pos,
                            orig_bounds: orig,
                            path: vec![Vec2::new(handle_marker, 0.0)],
                        });
                    }
                }
            }
            Tool::Distort => {
                // Check if clicking near any corner/mesh handle of the already-selected object
                // BEFORE ensure_selection_at so corner handles outside rounded/curved shapes work.
                let hit_tol = 14.0 / self.doc().zoom.max(0.1);
                let near_selected_handle = self
                    .selected_object()
                    .and_then(|o| o.bounds())
                    .is_some_and(|(lo, hi)| {
                        raw_doc_pos.x >= lo.x - hit_tol
                            && raw_doc_pos.x <= hi.x + hit_tol
                            && raw_doc_pos.y >= lo.y - hit_tol
                            && raw_doc_pos.y <= hi.y + hit_tol
                    });
                if !near_selected_handle && !self.ensure_selection_at(raw_doc_pos) {
                    return;
                }
                if self.selected.is_none() && self.selected_set.is_empty() {
                    self.status = "Select an object to distort".to_string();
                } else if matches!(
                    self.selected_object().map(|o| o.kind),
                    Some(Shape::Bitmap { .. })
                ) {
                    if let Some((lo, hi)) = self.selected_object().and_then(|o| o.bounds()) {
                        let n = self.distort_grid.clamp(1, 4);
                        let size = hi - lo;
                        let mut handles = Vec::with_capacity((n + 1) * (n + 1));
                        for row in 0..=n {
                            for col in 0..=n {
                                handles.push(
                                    lo + Vec2::new(
                                        size.x * col as f32 / n as f32,
                                        size.y * row as f32 / n as f32,
                                    ),
                                );
                            }
                        }
                        let handle = handles
                            .iter()
                            .enumerate()
                            .min_by(|(_, a), (_, b)| {
                                (**a - raw_doc_pos)
                                    .length_sq()
                                    .total_cmp(&(**b - raw_doc_pos).length_sq())
                            })
                            .map(|(index, _)| index)
                            .unwrap_or(0);
                        self.push_undo("Distort Bitmap");
                        self.drag = Some(Drag {
                            kind: DragKind::Distort(handle),
                            start: raw_doc_pos,
                            current: raw_doc_pos,
                            orig_bounds: Some((lo, hi)),
                            path: handles,
                        });
                    }
                } else {
                    let was_path = matches!(
                        self.selected_object().map(|o| o.kind),
                        Some(Shape::Path { .. })
                    );
                    if self.ensure_editable_path() {
                        if was_path {
                            self.push_undo("Distort");
                        }
                        if let Some((lo, hi)) = self
                            .selected_object()
                            .and_then(|o| o.bounds())
                            .filter(|(lo, hi)| (hi.x - lo.x) > 1.0 && (hi.y - lo.y) > 1.0)
                        {
                            let corners = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
                            let corner = corners
                                .iter()
                                .enumerate()
                                .min_by(|(_, a), (_, b)| {
                                    (**a - raw_doc_pos)
                                        .length_sq()
                                        .total_cmp(&(**b - raw_doc_pos).length_sq())
                                })
                                .map(|(index, _)| index)
                                .unwrap_or(0);
                            let original = match self.selected_object().map(|o| o.kind) {
                                Some(Shape::Path {
                                    points, handles, ..
                                }) => {
                                    let mut snapshot = points.clone();
                                    snapshot.extend((0..points.len()).map(|i| {
                                        handles.get(i).copied().unwrap_or_default().incoming
                                    }));
                                    snapshot.extend((0..points.len()).map(|i| {
                                        handles.get(i).copied().unwrap_or_default().outgoing
                                    }));
                                    snapshot
                                }
                                _ => Vec::new(),
                            };
                            self.drag = Some(Drag {
                                kind: DragKind::Distort(corner),
                                start: raw_doc_pos,
                                current: raw_doc_pos,
                                orig_bounds: Some((lo, hi)),
                                path: original,
                            });
                        }
                    }
                }
            }
            Tool::Blur | Tool::Sharpen | Tool::Dodge | Tool::Burn => {
                // Cursor-local retouch: hold the brush and dab along the drag using raw_doc_pos.
                if self.bitmap_target_at(raw_doc_pos) {
                    self.push_undo(self.tool.name());
                    self.retouch_at(raw_doc_pos);
                    self.drag = Some(Drag {
                        kind: DragKind::Paint,
                        start: raw_doc_pos,
                        current: raw_doc_pos,
                        orig_bounds: None,
                        path: vec![raw_doc_pos],
                    });
                } else {
                    self.status =
                        "No bitmap under cursor — click a bitmap (or Flatten to Bitmap) to retouch"
                            .to_string();
                }
            }
        }
    }

    fn bitmap_target_at(&self, pos: Vec2) -> bool {
        let Some(layer) = self.doc().page().layers.get(self.selected_layer) else {
            return false;
        };
        if layer.is_web_layer || !layer.visible || layer.locked {
            return false;
        }
        layer.objects.iter().rev().any(|obj| {
            matches!(obj.kind, Shape::Bitmap { .. })
                && obj.bounds().is_some_and(|(lo, hi)| {
                    pos.x >= lo.x && pos.x <= hi.x && pos.y >= lo.y && pos.y <= hi.y
                })
                && !obj.locked
                && obj.visible
        })
    }

    fn resolve_paint_layer_index(&mut self) -> Option<usize> {
        let layers = &self.doc().page().layers;
        if let Some(layer) = layers.get(self.selected_layer)
            && !layer.is_web_layer
            && layer.visible
            && !layer.locked
        {
            return Some(self.selected_layer);
        }
        let fallback = layers
            .iter()
            .enumerate()
            .rev()
            .find(|(_, layer)| !layer.is_web_layer && layer.visible && !layer.locked)
            .map(|(i, _)| i);
        if let Some(idx) = fallback {
            self.selected_layer = idx;
            let name = self.doc().page().layers[idx].name.clone();
            self.status = format!("Switched paint target to {name}");
            Some(idx)
        } else {
            self.status = "No visible unlocked paint layer available (Web Layer cannot be painted)"
                .to_string();
            None
        }
    }

    /// Weighted average colour of the bitmap under `doc_pos`, used by Smudge.
    fn sample_bitmap_color(&self, doc_pos: Vec2) -> Option<Color32> {
        let radius = (self.brush_size / 2.0).max(0.5);
        let layer = self.doc().page().layers.get(self.selected_layer)?;
        let obj = layer.objects.iter().rev().find(|obj| {
            matches!(obj.kind, Shape::Bitmap { .. })
                && obj.bounds().is_some_and(|(lo, hi)| {
                    doc_pos.x >= lo.x && doc_pos.x <= hi.x && doc_pos.y >= lo.y && doc_pos.y <= hi.y
                })
                && !obj.locked
                && obj.visible
        })?;
        let pixel_size = obj.bitmap_pixel_size().unwrap_or(Vec2::ZERO);
        let Shape::Bitmap {
            at, pixels, size, ..
        } = &obj.kind
        else {
            return None;
        };
        let pixel_w = pixel_size.x as usize;
        let pixel_h = pixel_size.y as usize;
        if pixel_w == 0 || pixel_h == 0 || size.x <= 0.0 || size.y <= 0.0 {
            return None;
        }
        let px_per_doc_x = pixel_w as f32 / size.x;
        let px_per_doc_y = pixel_h as f32 / size.y;
        let center_x = (doc_pos.x - at.x) * px_per_doc_x;
        let center_y = (doc_pos.y - at.y) * px_per_doc_y;
        let radius_x = (radius * px_per_doc_x).ceil() as isize;
        let radius_y = (radius * px_per_doc_y).ceil() as isize;
        let mut sum = [0.0_f32; 3];
        let mut weight_sum = 0.0_f32;
        for y in (center_y.floor() as isize - radius_y).max(0)
            ..=(center_y.ceil() as isize + radius_y).min(pixel_h as isize - 1)
        {
            for x in (center_x.floor() as isize - radius_x).max(0)
                ..=(center_x.ceil() as isize + radius_x).min(pixel_w as isize - 1)
            {
                let dx = (x as f32 + 0.5 - center_x) / px_per_doc_x;
                let dy = (y as f32 + 0.5 - center_y) / px_per_doc_y;
                let distance = dx.hypot(dy);
                if distance > radius {
                    continue;
                }
                let index = (y as usize * pixel_w + x as usize) * 4;
                let alpha = pixels.get(index + 3).copied().unwrap_or(0) as f32 / 255.0;
                let weight = (1.0 - distance / radius).max(0.0) * alpha;
                if weight <= 0.0 {
                    continue;
                }
                for (channel, slot) in sum.iter_mut().enumerate() {
                    *slot += pixels.get(index + channel).copied().unwrap_or(0) as f32 * weight;
                }
                weight_sum += weight;
            }
        }
        if weight_sum <= f32::EPSILON {
            return None;
        }
        Some(Color32::from_rgb(
            (sum[0] / weight_sum).round().clamp(0.0, 255.0) as u8,
            (sum[1] / weight_sum).round().clamp(0.0, 255.0) as u8,
            (sum[2] / weight_sum).round().clamp(0.0, 255.0) as u8,
        ))
    }

    /// Smudge dab: pulls the colour under `from` to `to` using the brush's
    /// feather and opacity.
    fn smudge_at(&mut self, from: Vec2, to: Vec2) -> bool {
        if !self.bitmap_target_at(to) {
            return false;
        }
        let Some(color) = self.sample_bitmap_color(from) else {
            return false;
        };
        let saved_stroke = self.stroke;
        self.stroke = color;
        let painted = self.paint_brush_at_with_feather(to, None);
        self.stroke = saved_stroke;
        painted
    }

    fn smudge_segment(&mut self, from: Vec2, to: Vec2) {
        let distance = (to - from).length();
        let spacing = (self.brush_size * 0.25).clamp(0.5, 8.0);
        let steps = (distance / spacing).ceil().max(1.0) as usize;
        for step in 0..steps {
            let t0 = step as f32 / steps as f32;
            let t1 = (step + 1) as f32 / steps as f32;
            self.smudge_at(from + (to - from) * t0, from + (to - from) * t1);
        }
    }

    /// Cursor-local retouch dab for Blur/Sharpen/Dodge/Burn: only pixels inside
    /// the brush disc change, blended by feather strength.
    fn retouch_at(&mut self, doc_pos: Vec2) -> bool {
        let radius = (self.brush_size / 2.0).max(0.5);
        let feather = self.eraser_feather.clamp(0.0, 1.0);
        let shape = self.eraser_shape;
        let tool = self.tool;
        let page = self.doc_mut().page_mut();
        let Some(obj) = page
            .layers
            .iter_mut()
            .rev()
            .filter(|layer| layer.visible && !layer.locked)
            .find_map(|layer| {
                layer.objects.iter_mut().rev().find(|obj| {
                    matches!(obj.kind, Shape::Bitmap { .. })
                        && obj.bounds().is_some_and(|(lo, hi)| {
                            doc_pos.x >= lo.x
                                && doc_pos.x <= hi.x
                                && doc_pos.y >= lo.y
                                && doc_pos.y <= hi.y
                        })
                        && !obj.locked
                        && obj.visible
                })
            })
        else {
            return false;
        };
        let pixel_size = obj.bitmap_pixel_size().unwrap_or(Vec2::ZERO);
        let Shape::Bitmap {
            at, pixels, size, ..
        } = &mut obj.kind
        else {
            return false;
        };
        let pixel_w = pixel_size.x as usize;
        let pixel_h = pixel_size.y as usize;
        if pixel_w == 0 || pixel_h == 0 || size.x <= 0.0 || size.y <= 0.0 {
            return false;
        }
        let px_per_doc_x = pixel_w as f32 / size.x;
        let px_per_doc_y = pixel_h as f32 / size.y;
        let center_x = (doc_pos.x - at.x) * px_per_doc_x;
        let center_y = (doc_pos.y - at.y) * px_per_doc_y;
        let radius_x = (radius * px_per_doc_x).ceil() as isize;
        let radius_y = (radius * px_per_doc_y).ceil() as isize;
        let y_min = (center_y.floor() as isize - radius_y).max(0);
        let y_max = (center_y.ceil() as isize + radius_y).min(pixel_h as isize - 1);
        let x_min = (center_x.floor() as isize - radius_x).max(0);
        let x_max = (center_x.ceil() as isize + radius_x).min(pixel_w as isize - 1);
        if y_min > y_max || x_min > x_max {
            return false;
        }
        // Snapshot the source pixels in the padded neighborhood so Blur/Sharpen never read
        // already-mutated neighbors (which caused diagonal smearing and sharpen ringing).
        let k_rad: isize = if tool == Tool::Blur { 2 } else { 1 };
        let snap_y0 = (y_min - k_rad).max(0) as usize;
        let snap_y1 = (y_max + k_rad).min(pixel_h as isize - 1) as usize;
        let snap_x0 = (x_min - k_rad).max(0) as usize;
        let snap_x1 = (x_max + k_rad).min(pixel_w as isize - 1) as usize;
        let snap_w = snap_x1 - snap_x0 + 1;
        let snap_h = snap_y1 - snap_y0 + 1;
        let mut src_patch = vec![0u8; snap_w * snap_h * 4];
        for sy in 0..snap_h {
            let row_src = ((snap_y0 + sy) * pixel_w + snap_x0) * 4;
            let row_dst = sy * snap_w * 4;
            let len = snap_w * 4;
            if row_src + len <= pixels.len() {
                src_patch[row_dst..row_dst + len].copy_from_slice(&pixels[row_src..row_src + len]);
            }
        }
        let sample_snap = |nx: isize, ny: isize, channel: usize| -> f32 {
            let cx = nx.clamp(snap_x0 as isize, snap_x1 as isize) as usize - snap_x0;
            let cy = ny.clamp(snap_y0 as isize, snap_y1 as isize) as usize - snap_y0;
            src_patch[(cy * snap_w + cx) * 4 + channel] as f32
        };

        let mut changed = false;
        let old_key = Self::bitmap_texture_key(pixels, pixel_w, pixel_h);
        for y in y_min..=y_max {
            for x in x_min..=x_max {
                let dx = (x as f32 + 0.5 - center_x) / px_per_doc_x;
                let dy = (y as f32 + 0.5 - center_y) / px_per_doc_y;
                let distance = match shape {
                    BrushShape::Round => dx.hypot(dy),
                    BrushShape::Square => dx.abs().max(dy.abs()),
                };
                if distance > radius {
                    continue;
                }
                let strength = if feather <= f32::EPSILON {
                    1.0
                } else {
                    let inner = radius * (1.0 - feather);
                    let t =
                        ((distance - inner) / (radius - inner).max(f32::EPSILON)).clamp(0.0, 1.0);
                    1.0 - t * t * (3.0 - 2.0 * t)
                } * 0.6;
                if strength <= 0.0 {
                    continue;
                }
                let index = y as usize * pixel_w + x as usize;
                let mut average = [0.0_f32; 3];
                if matches!(tool, Tool::Blur | Tool::Sharpen) {
                    for (channel, slot) in average.iter_mut().enumerate() {
                        let mut sum = 0.0_f32;
                        let mut wsum = 0.0_f32;
                        for dy_k in -k_rad..=k_rad {
                            for dx_k in -k_rad..=k_rad {
                                let w = if k_rad == 2 {
                                    // 5×5 Gaussian-like weight
                                    let d2 = (dx_k * dx_k + dy_k * dy_k) as f32;
                                    (-d2 / 4.5).exp()
                                } else {
                                    1.0
                                };
                                sum += sample_snap(x + dx_k, y + dy_k, channel) * w;
                                wsum += w;
                            }
                        }
                        *slot = sum / wsum.max(1e-6);
                    }
                }
                for (channel, average_value) in average.iter().enumerate() {
                    let idx = index * 4 + channel;
                    let base = sample_snap(x, y, channel);
                    let target = match tool {
                        Tool::Blur => *average_value,
                        Tool::Sharpen => base + (base - *average_value) * 1.4,
                        Tool::Dodge => base * 1.15,
                        Tool::Burn => base * 0.85,
                        _ => base,
                    };
                    let blended = (base + (target - base) * strength).clamp(0.0, 255.0) as u8;
                    if let Some(slot) = pixels.get_mut(idx)
                        && *slot != blended
                    {
                        *slot = blended;
                        changed = true;
                    }
                }
            }
        }
        if changed {
            page.sync_state();
            self.textures.remove(&old_key);
        }
        changed
    }

    fn retouch_segment(&mut self, from: Vec2, to: Vec2) {
        let distance = (to - from).length();
        let spacing = (self.brush_size * 0.25).clamp(0.5, 8.0);
        let steps = (distance / spacing).ceil().max(1.0) as usize;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            self.retouch_at(from + (to - from) * t);
        }
    }

    fn erase_at(&mut self, doc_pos: Vec2) -> bool {
        let radius = (self.brush_size / 2.0).max(0.5);
        let feather = self.eraser_feather.clamp(0.0, 1.0);
        let shape = self.eraser_shape;
        let orig_alphas = std::mem::take(&mut self.eraser_stroke_orig_alpha);
        let mut max_strengths = std::mem::take(&mut self.eraser_stroke_max_strength);
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        let Some(layer_ref) = page.layers.get_mut(layer) else {
            return false;
        };
        if !layer_ref.visible || layer_ref.locked {
            return false;
        }
        let Some(obj) = layer_ref.objects.iter_mut().rev().find(|obj| {
            matches!(obj.kind, Shape::Bitmap { .. })
                && obj.bounds().is_some_and(|(lo, hi)| {
                    doc_pos.x >= lo.x && doc_pos.x <= hi.x && doc_pos.y >= lo.y && doc_pos.y <= hi.y
                })
                && !obj.locked
                && obj.visible
        }) else {
            return false;
        };
        let pixel_size = obj.bitmap_pixel_size().unwrap_or(Vec2::ZERO);
        let Shape::Bitmap {
            at, pixels, size, ..
        } = &mut obj.kind
        else {
            return false;
        };
        let pixel_w = pixel_size.x as usize;
        let pixel_h = pixel_size.y as usize;
        if pixel_w == 0 || pixel_h == 0 || size.x <= 0.0 || size.y <= 0.0 {
            return false;
        }
        let px_per_doc_x = pixel_w as f32 / size.x;
        let px_per_doc_y = pixel_h as f32 / size.y;
        let center_x = (doc_pos.x - at.x) * px_per_doc_x;
        let center_y = (doc_pos.y - at.y) * px_per_doc_y;
        let radius_x = (radius * px_per_doc_x).ceil() as isize;
        let radius_y = (radius * px_per_doc_y).ceil() as isize;
        let mut changed = false;
        let old_key = Self::bitmap_texture_key(pixels, pixel_w, pixel_h);
        for y in (center_y.floor() as isize - radius_y).max(0)
            ..=(center_y.ceil() as isize + radius_y).min(pixel_h as isize - 1)
        {
            for x in (center_x.floor() as isize - radius_x).max(0)
                ..=(center_x.ceil() as isize + radius_x).min(pixel_w as isize - 1)
            {
                let dx = (x as f32 + 0.5 - center_x) / px_per_doc_x;
                let dy = (y as f32 + 0.5 - center_y) / px_per_doc_y;
                let distance = match shape {
                    BrushShape::Round => dx.hypot(dy),
                    BrushShape::Square => dx.abs().max(dy.abs()),
                };
                if distance > radius {
                    continue;
                }
                let strength = if feather <= f32::EPSILON {
                    1.0
                } else {
                    let inner = radius * (1.0 - feather);
                    let t =
                        ((distance - inner) / (radius - inner).max(f32::EPSILON)).clamp(0.0, 1.0);
                    1.0 - t * t * (3.0 - 2.0 * t)
                };
                let idx = (y as usize * pixel_w + x as usize) * 4 + 3;
                let px_idx = y as usize * pixel_w + x as usize;
                if let Some(alpha) = pixels.get_mut(idx) {
                    let next = if let (Some(orig), Some(max_s)) = (
                        orig_alphas.get(px_idx).copied(),
                        max_strengths.get_mut(px_idx),
                    ) {
                        if strength <= *max_s {
                            *alpha
                        } else {
                            *max_s = strength;
                            (orig as f32 * (1.0 - *max_s)).round() as u8
                        }
                    } else {
                        (*alpha as f32 * (1.0 - strength)).round() as u8
                    };
                    changed |= next != *alpha;
                    *alpha = next;
                }
            }
        }
        if changed {
            page.sync_state();
            self.textures.remove(&old_key);
        }
        self.eraser_stroke_orig_alpha = orig_alphas;
        self.eraser_stroke_max_strength = max_strengths;
        changed
    }

    fn snapshot_eraser_stroke(&mut self, doc_pos: Vec2) {
        let layer = self.selected_layer;
        let page = self.doc().page();
        let Some(layer_ref) = page.layers.get(layer) else {
            return;
        };
        let Some(obj) = layer_ref.objects.iter().rev().find(|obj| {
            matches!(obj.kind, Shape::Bitmap { .. })
                && obj.bounds().is_some_and(|(lo, hi)| {
                    doc_pos.x >= lo.x && doc_pos.x <= hi.x && doc_pos.y >= lo.y && doc_pos.y <= hi.y
                })
                && !obj.locked
                && obj.visible
        }) else {
            return;
        };
        if let Shape::Bitmap {
            pixels, pixel_size, ..
        } = &obj.kind
        {
            let count = (pixel_size.x as usize) * (pixel_size.y as usize);
            self.eraser_stroke_orig_alpha = (0..count)
                .map(|i| pixels.get(i * 4 + 3).copied().unwrap_or(255))
                .collect();
            self.eraser_stroke_max_strength = vec![0.0; count];
        }
    }

    fn erase_segment(&mut self, from: Vec2, to: Vec2) {
        let distance = (to - from).length();
        let spacing = (self.brush_size * 0.25).clamp(0.5, 8.0);
        let steps = (distance / spacing).ceil().max(1.0) as usize;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            self.erase_at(from + (to - from) * t);
        }
    }

    fn ensure_bitmap_target_at(&mut self, doc_pos: Vec2) {
        let Some(layer_idx) = self.resolve_paint_layer_index() else {
            return;
        };
        let needs_new_top = {
            let layer = &self.doc().page().layers[layer_idx];
            let top_bitmap = layer.objects.iter().enumerate().rev().find(|(_, obj)| {
                matches!(obj.kind, Shape::Bitmap { .. })
                    && obj.bounds().is_some_and(|(lo, hi)| {
                        doc_pos.x >= lo.x
                            && doc_pos.x <= hi.x
                            && doc_pos.y >= lo.y
                            && doc_pos.y <= hi.y
                    })
                    && !obj.locked
                    && obj.visible
            });
            match top_bitmap {
                None => true,
                Some((bmp_idx, _)) => {
                    let explicitly_selected =
                        self.is_selected(bmp_idx) && self.selected_set.len() == 1;
                    let occluded_above = layer.objects[bmp_idx + 1..]
                        .iter()
                        .any(|obj| obj.visible && !matches!(obj.kind, Shape::Bitmap { .. }));
                    occluded_above && !explicitly_selected
                }
            }
        };
        if !needs_new_top {
            return;
        }
        let (pw, ph) = (
            self.doc().page().width.round().clamp(1.0, 4096.0) as usize,
            self.doc().page().height.round().clamp(1.0, 4096.0) as usize,
        );
        let mut obj = Obj::new(
            Shape::Bitmap {
                at: Vec2::ZERO,
                pixels: vec![0u8; pw * ph * 4].into(),
                size: Vec2::new(pw as f32, ph as f32),
                pixel_size: Vec2::new(pw as f32, ph as f32),
            },
            None,
            None,
        );
        obj.name = format!("Paint Layer ({pw}×{ph})");
        let idx = self.push_object(obj);
        self.select_single(Some(idx));
    }

    fn paint_brush_at_with_feather(
        &mut self,
        doc_pos: Vec2,
        feather_override: Option<f32>,
    ) -> bool {
        self.paint_brush_dab_with_feather(doc_pos, feather_override, true)
    }

    fn paint_brush_dab_with_feather(
        &mut self,
        doc_pos: Vec2,
        feather_override: Option<f32>,
        flush: bool,
    ) -> bool {
        let radius = (self.brush_size / 2.0).max(0.5);
        let feather = feather_override
            .unwrap_or(self.brush_feather)
            .clamp(0.0, 1.0);
        let opacity = self.brush_opacity.clamp(0.01, 1.0);
        let flow = self.brush_flow.clamp(0.05, 1.0);
        let roundness = self.brush_roundness.clamp(0.1, 1.0);
        let angle_rad = self.brush_angle_deg.to_radians();
        let (cos_a, sin_a) = (angle_rad.cos(), angle_rad.sin());
        let shape = self.brush_shape;
        let fill = self.stroke;
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        let Some(layer_ref) = page.layers.get_mut(layer) else {
            return false;
        };
        if layer_ref.is_web_layer || !layer_ref.visible || layer_ref.locked {
            return false;
        }
        let Some(obj) = layer_ref.objects.iter_mut().rev().find(|obj| {
            matches!(obj.kind, Shape::Bitmap { .. })
                && obj.bounds().is_some_and(|(lo, hi)| {
                    doc_pos.x >= lo.x && doc_pos.x <= hi.x && doc_pos.y >= lo.y && doc_pos.y <= hi.y
                })
                && !obj.locked
                && obj.visible
        }) else {
            return false;
        };
        let pixel_size = obj.bitmap_pixel_size().unwrap_or(Vec2::ZERO);
        let Shape::Bitmap {
            at, pixels, size, ..
        } = &mut obj.kind
        else {
            return false;
        };
        let pixel_w = pixel_size.x as usize;
        let pixel_h = pixel_size.y as usize;
        if pixel_w == 0 || pixel_h == 0 || size.x <= 0.0 || size.y <= 0.0 {
            return false;
        }
        let px_per_doc_x = pixel_w as f32 / size.x;
        let px_per_doc_y = pixel_h as f32 / size.y;
        let center_x = (doc_pos.x - at.x) * px_per_doc_x;
        let center_y = (doc_pos.y - at.y) * px_per_doc_y;
        let radius_x = (radius * px_per_doc_x).ceil() as isize;
        let radius_y = (radius * px_per_doc_y).ceil() as isize;
        let src_a = (fill.a() as f32 / 255.0) * opacity * flow;
        let [sr, sg, sb, _] = fill.to_srgba_unmultiplied();
        let old_key = flush.then(|| Self::bitmap_texture_key(pixels, pixel_w, pixel_h));
        let mut changed = false;
        for y in (center_y.floor() as isize - radius_y).max(0)
            ..=(center_y.ceil() as isize + radius_y).min(pixel_h as isize - 1)
        {
            for x in (center_x.floor() as isize - radius_x).max(0)
                ..=(center_x.ceil() as isize + radius_x).min(pixel_w as isize - 1)
            {
                let dx = (x as f32 + 0.5 - center_x) / px_per_doc_x;
                let dy = (y as f32 + 0.5 - center_y) / px_per_doc_y;
                let rx = dx * cos_a + dy * sin_a;
                let ry = (-dx * sin_a + dy * cos_a) / roundness;
                let distance = match shape {
                    BrushShape::Round => rx.hypot(ry),
                    BrushShape::Square => rx.abs().max(ry.abs()),
                };
                if distance > radius {
                    continue;
                }
                let falloff = if feather <= f32::EPSILON {
                    1.0
                } else {
                    let inner = radius * (1.0 - feather);
                    let t =
                        ((distance - inner) / (radius - inner).max(f32::EPSILON)).clamp(0.0, 1.0);
                    1.0 - t * t * (3.0 - 2.0 * t)
                };
                let sa = (src_a * falloff).clamp(0.0, 1.0);
                if sa <= 0.0 {
                    continue;
                }
                let idx = (y as usize * pixel_w + x as usize) * 4;
                let da = pixels[idx + 3] as f32 / 255.0;
                let out_a = sa + da * (1.0 - sa);
                if out_a > 0.0 {
                    let blend = |s: u8, d: u8| -> u8 {
                        (((s as f32 * sa) + (d as f32 * da * (1.0 - sa))) / out_a)
                            .round()
                            .clamp(0.0, 255.0) as u8
                    };
                    pixels[idx] = blend(sr, pixels[idx]);
                    pixels[idx + 1] = blend(sg, pixels[idx + 1]);
                    pixels[idx + 2] = blend(sb, pixels[idx + 2]);
                    pixels[idx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    changed = true;
                }
            }
        }
        if changed && flush {
            page.sync_state();
            if let Some(key) = old_key {
                self.textures.remove(&key);
            }
        }
        changed
    }

    fn paint_brush_segment_with_feather(
        &mut self,
        from: Vec2,
        to: Vec2,
        feather_override: Option<f32>,
    ) {
        let distance = (to - from).length();
        let spacing = (self.brush_size * self.brush_spacing.clamp(0.05, 2.0)).clamp(0.5, 48.0);
        let scatter = self.brush_scatter.clamp(0.0, 2.0) * (self.brush_size * 0.5);
        let steps = (distance / spacing).ceil().max(1.0) as usize;
        let old_key = self
            .doc()
            .page()
            .layers
            .get(self.selected_layer)
            .filter(|l| !l.is_web_layer && l.visible && !l.locked)
            .and_then(|l| {
                l.objects.iter().rev().find(|obj| {
                    matches!(obj.kind, Shape::Bitmap { .. })
                        && obj.bounds().is_some_and(|(lo, hi)| {
                            from.x >= lo.x && from.x <= hi.x && from.y >= lo.y && from.y <= hi.y
                        })
                        && !obj.locked
                        && obj.visible
                })
            })
            .and_then(|obj| {
                if let Shape::Bitmap {
                    pixels, pixel_size, ..
                } = &obj.kind
                {
                    Some(Self::bitmap_texture_key(
                        pixels,
                        pixel_size.x as usize,
                        pixel_size.y as usize,
                    ))
                } else {
                    None
                }
            });
        let mut any_changed = false;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            let mut pos = from + (to - from) * t;
            if scatter > 0.01 {
                // Deterministic pseudo-random offset derived from step & position (no RNG state needed).
                let h1 = ((pos.x * 12.9898 + pos.y * 78.233 + step as f32 * 37.719).sin()
                    * 43_758.547)
                    .fract()
                    * 2.0
                    - 1.0;
                let h2 = ((pos.x * 93.9898 + pos.y * 67.345 + step as f32 * 19.19).sin()
                    * 24_634.635)
                    .fract()
                    * 2.0
                    - 1.0;
                pos += Vec2::new(h1 * scatter, h2 * scatter);
            }
            any_changed |= self.paint_brush_dab_with_feather(pos, feather_override, false);
        }
        if any_changed {
            self.doc_mut().page_mut().sync_state();
            if let Some(key) = old_key {
                self.textures.remove(&key);
            }
        }
    }

    fn stamp_at(&mut self, doc_pos: Vec2, offset: Vec2) -> bool {
        let radius = (self.brush_size / 2.0).max(0.5);
        let feather = self.brush_feather.clamp(0.0, 1.0);
        let intensity = self.brush_opacity.clamp(0.05, 1.0);
        let layer = self.selected_layer;
        let page = self.doc_mut().page_mut();
        let Some(layer_ref) = page.layers.get_mut(layer) else {
            return false;
        };
        if !layer_ref.visible || layer_ref.locked {
            return false;
        }
        let Some(obj) = layer_ref.objects.iter_mut().rev().find(|obj| {
            matches!(obj.kind, Shape::Bitmap { .. })
                && obj.bounds().is_some_and(|(lo, hi)| {
                    doc_pos.x >= lo.x && doc_pos.x <= hi.x && doc_pos.y >= lo.y && doc_pos.y <= hi.y
                })
                && !obj.locked
                && obj.visible
        }) else {
            return false;
        };
        let pixel_size = obj.bitmap_pixel_size().unwrap_or(Vec2::ZERO);
        let Shape::Bitmap {
            at, pixels, size, ..
        } = &mut obj.kind
        else {
            return false;
        };
        let pixel_w = pixel_size.x as usize;
        let pixel_h = pixel_size.y as usize;
        if pixel_w == 0 || pixel_h == 0 || size.x <= 0.0 || size.y <= 0.0 {
            return false;
        }
        let snapshot = pixels.clone();
        let px_per_doc_x = pixel_w as f32 / size.x;
        let px_per_doc_y = pixel_h as f32 / size.y;
        let old_key = Self::bitmap_texture_key(pixels, pixel_w, pixel_h);
        let center_x = (doc_pos.x - at.x) * px_per_doc_x;
        let center_y = (doc_pos.y - at.y) * px_per_doc_y;
        let off_px_x = offset.x * px_per_doc_x;
        let off_px_y = offset.y * px_per_doc_y;
        let radius_x = (radius * px_per_doc_x).ceil() as isize;
        let radius_y = (radius * px_per_doc_y).ceil() as isize;
        let mut changed = false;
        for y in (center_y.floor() as isize - radius_y).max(0)
            ..=(center_y.ceil() as isize + radius_y).min(pixel_h as isize - 1)
        {
            for x in (center_x.floor() as isize - radius_x).max(0)
                ..=(center_x.ceil() as isize + radius_x).min(pixel_w as isize - 1)
            {
                let dx = (x as f32 + 0.5 - center_x) / px_per_doc_x;
                let dy = (y as f32 + 0.5 - center_y) / px_per_doc_y;
                let distance = dx.hypot(dy);
                if distance > radius {
                    continue;
                }
                let sx = (x as f32 + off_px_x).round() as isize;
                let sy = (y as f32 + off_px_y).round() as isize;
                if sx < 0 || sy < 0 || sx >= pixel_w as isize || sy >= pixel_h as isize {
                    continue;
                }
                let falloff = if feather <= f32::EPSILON {
                    1.0
                } else {
                    let inner = radius * (1.0 - feather);
                    let t =
                        ((distance - inner) / (radius - inner).max(f32::EPSILON)).clamp(0.0, 1.0);
                    1.0 - t * t * (3.0 - 2.0 * t)
                };
                let sidx = (sy as usize * pixel_w + sx as usize) * 4;
                let didx = (y as usize * pixel_w + x as usize) * 4;
                let sa = (snapshot[sidx + 3] as f32 / 255.0) * falloff * intensity;
                if sa <= 0.0 {
                    continue;
                }
                let da = pixels[didx + 3] as f32 / 255.0;
                let out_a = sa + da * (1.0 - sa);
                if out_a > 0.0 {
                    for c in 0..3 {
                        pixels[didx + c] = (((snapshot[sidx + c] as f32 * sa)
                            + (pixels[didx + c] as f32 * da * (1.0 - sa)))
                            / out_a)
                            .round()
                            .clamp(0.0, 255.0) as u8;
                    }
                    pixels[didx + 3] = (out_a * 255.0).round().clamp(0.0, 255.0) as u8;
                    changed = true;
                }
            }
        }
        if changed {
            page.sync_state();
            self.textures.remove(&old_key);
        }
        changed
    }

    fn stamp_segment(&mut self, from: Vec2, to: Vec2, offset: Vec2) {
        let distance = (to - from).length();
        let spacing = (self.brush_size * 0.25).clamp(0.5, 8.0);
        let steps = (distance / spacing).ceil().max(1.0) as usize;
        for step in 1..=steps {
            let t = step as f32 / steps as f32;
            self.stamp_at(from + (to - from) * t, offset);
        }
    }

    pub fn run_bitmap_filter(&mut self, filter_tool: Tool) {
        let Some(index) = self.selected else {
            self.status = "Select an object first".to_string();
            return;
        };
        let layer = self.selected_layer;
        let Some(obj) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(index))
        else {
            return;
        };
        // Check if the bitmap has valid pixel dimensions before applying the filter.
        let pixel_size = obj.bitmap_pixel_size();
        if pixel_size.is_none() {
            self.status = format!(
                "{}: bitmap has no valid pixel dimensions",
                filter_tool.name()
            );
            return;
        }
        // All bitmap filters are now non-destructive live effects. They appear in the
        // filter list, can be toggled/removed, and are reversible via undo.
        match filter_tool {
            Tool::Blur => self.add_live_effect(LiveEffect::GaussianBlur {
                radius: 4.0,
                enabled: true,
            }),
            Tool::Sharpen => self.add_live_effect(LiveEffect::Sharpen {
                amount: 1.0,
                enabled: true,
            }),
            Tool::Dodge => self.add_live_effect(LiveEffect::ColorAdjust {
                brightness: 0.15,
                contrast: 0.0,
                saturation: 0.0,
                enabled: true,
            }),
            Tool::Burn => self.add_live_effect(LiveEffect::ColorAdjust {
                brightness: -0.15,
                contrast: 0.0,
                saturation: 0.0,
                enabled: true,
            }),
            _ => {
                self.status = format!("{}: no live filter equivalent", filter_tool.name());
            }
        }
    }

    /// Real red-eye reduction for the selected bitmap: neutralizes strongly red-dominant pixels
    /// (the same signature a camera flash leaves on a subject's pupils).
    pub fn run_red_eye_removal(&mut self) {
        let Some(index) = self.selected else {
            self.status = "Red Eye Removal: select a bitmap object first".to_string();
            return;
        };
        let layer = self.selected_layer;
        let is_bitmap = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(index))
            .is_some_and(|o| matches!(o.kind, Shape::Bitmap { .. }));
        if !is_bitmap {
            self.status =
                "Red Eye Removal works on bitmap objects (flatten or import a photo first)"
                    .to_string();
            return;
        }
        self.push_undo("Red Eye Removal");
        let mut corrected = 0usize;
        if let Some(obj) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(index))
            && let Shape::Bitmap { pixels, .. } = &mut obj.kind
        {
            for px in pixels.as_chunks_mut::<4>().0 {
                let r = px[0] as u32;
                let g = px[1] as u32;
                let b = px[2] as u32;
                if r > 65 && r > g * 3 / 2 && r > b * 3 / 2 {
                    px[0] = ((g + b) / 2).min(255) as u8;
                    corrected += 1;
                }
            }
        }
        self.textures.clear();
        self.doc_mut().dirty = true;
        self.status = format!("Red Eye Removal corrected {corrected} red-dominant pixel(s)");
    }

    pub fn on_pointer_drag(&mut self, raw_doc_pos: Vec2, shift: bool) {
        let doc_pos = if matches!(
            self.tool,
            Tool::Brush
                | Tool::Pencil
                | Tool::Eraser
                | Tool::Stamp
                | Tool::Smudge
                | Tool::Blur
                | Tool::Sharpen
                | Tool::Dodge
                | Tool::Burn
                | Tool::Freeform
                | Tool::VectorPath
                | Tool::RedrawPath
                | Tool::ReshapeArea
                | Tool::PathScrubberAdd
                | Tool::PathScrubberSub
                | Tool::Lasso
                | Tool::PolygonLasso
        ) {
            raw_doc_pos
        } else {
            self.snap_pos(raw_doc_pos)
        };
        if let Some(
            kind @ (DragKind::GradientStart | DragKind::GradientEnd | DragKind::GradientBar),
        ) = self.drag.as_ref().map(|drag| drag.kind)
        {
            let prev_pos = self
                .drag
                .as_ref()
                .map(|drag| drag.current)
                .unwrap_or(raw_doc_pos);
            if let Some(drag) = self.drag.as_mut() {
                drag.current = raw_doc_pos;
            }
            let Some((lo, hi)) = self.selected_object().and_then(|obj| obj.bounds()) else {
                return;
            };
            let size = hi - lo;
            if size.x <= f32::EPSILON || size.y <= f32::EPSILON {
                return;
            }
            let normalized = Vec2::new(
                ((raw_doc_pos.x - lo.x) / size.x).clamp(-4.0, 5.0),
                ((raw_doc_pos.y - lo.y) / size.y).clamp(-4.0, 5.0),
            );
            let norm_delta = Vec2::new(
                (raw_doc_pos.x - prev_pos.x) / size.x,
                (raw_doc_pos.y - prev_pos.y) / size.y,
            );
            self.with_selected_mut(|obj| {
                // Ensure tool-created Shape::Gradient objects also carry a live
                // GradientFill so dragging handles rotates the gradient angle
                // freely instead of distorting the shape bounds.
                if obj.gradient.is_none()
                    && let Shape::Gradient { from, to, .. } = obj.kind
                {
                    obj.gradient = Some(GradientFill::new(from, to));
                }
                if let Some(gradient) = &mut obj.gradient {
                    match kind {
                        DragKind::GradientStart => gradient.start_pos = normalized,
                        DragKind::GradientEnd => gradient.end_pos = normalized,
                        DragKind::GradientBar => {
                            gradient.start_pos = Vec2::new(
                                (gradient.start_pos.x + norm_delta.x).clamp(-4.0, 5.0),
                                (gradient.start_pos.y + norm_delta.y).clamp(-4.0, 5.0),
                            );
                            gradient.end_pos = Vec2::new(
                                (gradient.end_pos.x + norm_delta.x).clamp(-4.0, 5.0),
                                (gradient.end_pos.y + norm_delta.y).clamp(-4.0, 5.0),
                            );
                        }
                        _ => {}
                    }
                    if let Shape::Gradient { from, to, .. } = &mut obj.kind {
                        *from = gradient.start;
                        *to = gradient.end;
                    }
                }
            });
            self.status = "Gradient direction updated".to_string();
            return;
        }
        let selected_locations = self.selected_object_locations();
        let Some(drag) = self.drag.as_mut() else {
            return;
        };
        match drag.kind {
            DragKind::Pan => {
                // Screen-space panning is applied directly in canvas::show via pointer_delta.
            }
            DragKind::AdjustCornerRadius => {
                drag.current = doc_pos;
                let mut new_r = 0.0_f32;
                self.with_selected_mut(|obj| {
                    if let Shape::Rect {
                        min,
                        max,
                        corner_radius,
                        ..
                    } = &mut obj.kind
                    {
                        let lo = min.min(*max);
                        let hi = min.max(*max);
                        let max_r = ((hi.x - lo.x).min(hi.y - lo.y) * 0.5).max(0.0);
                        new_r = (doc_pos.x - lo.x).clamp(0.0, max_r);
                        *corner_radius = new_r;
                    }
                });
                self.status = format!("Corner Radius: {new_r:.0} px");
            }
            DragKind::AdjustStarInner => {
                drag.current = doc_pos;
                let mut new_ratio = 0.45_f32;
                self.with_selected_mut(|obj| {
                    if let Shape::Polygon {
                        center,
                        radius,
                        star_inner,
                        ..
                    } = &mut obj.kind
                    {
                        let dist = (doc_pos - *center).length();
                        new_ratio = (dist / radius.max(1.0)).clamp(0.10, 1.0);
                        *star_inner = new_ratio;
                    }
                });
                self.star_ratio = new_ratio;
                self.status = format!("Star Inner Ratio: {:.0}%", new_ratio * 100.0);
            }
            DragKind::AdjustSmartParam => {
                drag.current = doc_pos;
                let mut status_msg = String::new();
                self.with_selected_mut(|obj| {
                    if let Some(mut smart) = obj.smart_shape {
                        status_msg = smart.update_from_drag(doc_pos);
                        obj.kind = smart.build_shape();
                        obj.smart_shape = Some(smart);
                    }
                });
                if !status_msg.is_empty() {
                    self.status = status_msg;
                }
            }
            DragKind::PendingSmartNode => {
                let press = drag.start;
                if (doc_pos - press).length() > 3.0 {
                    // First real movement: convert once, then drag the nearest node.
                    self.convert_selected_to_path();
                    let points: Vec<Vec2> = match self.selected_object() {
                        Some(o) => match o.kind {
                            Shape::Path { points, .. } => points,
                            _ => Vec::new(),
                        },
                        None => Vec::new(),
                    };
                    if let Some((node_idx, _)) =
                        points.iter().enumerate().min_by(|(_, a), (_, b)| {
                            (**a - press)
                                .length_sq()
                                .total_cmp(&(**b - press).length_sq())
                        })
                    {
                        self.selected_path_nodes = vec![node_idx];
                        if let Some(active) = self.drag.as_mut() {
                            active.kind = DragKind::MoveNode(node_idx);
                            active.current = doc_pos;
                        }
                        self.with_selected_mut(|obj| {
                            if let Shape::Path { points, .. } = &mut obj.kind
                                && let Some(point) = points.get_mut(node_idx)
                            {
                                *point = doc_pos;
                            }
                        });
                    }
                }
            }
            DragKind::NineSlice(edge) => {
                drag.current = doc_pos;
                let Some((lo, hi)) = drag.orig_bounds else {
                    return;
                };
                let Some(obj) = self.selected_object() else {
                    return;
                };
                let size = hi - lo;
                let ref_size = obj.bitmap_pixel_size().unwrap_or(size);
                let scale = Vec2::new(size.x / ref_size.x.max(1.0), size.y / ref_size.y.max(1.0));
                let mut insets = obj.nine_slice.unwrap_or([
                    ref_size.x * 0.25,
                    ref_size.y * 0.25,
                    ref_size.x * 0.25,
                    ref_size.y * 0.25,
                ]);
                match edge {
                    0 => {
                        insets[0] = ((doc_pos.x - lo.x) / scale.x.max(0.01))
                            .clamp(0.0, (ref_size.x - insets[2]).max(0.0))
                    }
                    1 => {
                        insets[1] = ((doc_pos.y - lo.y) / scale.y.max(0.01))
                            .clamp(0.0, (ref_size.y - insets[3]).max(0.0))
                    }
                    2 => {
                        insets[2] = ((hi.x - doc_pos.x) / scale.x.max(0.01))
                            .clamp(0.0, (ref_size.x - insets[0]).max(0.0))
                    }
                    _ => {
                        insets[3] = ((hi.y - doc_pos.y) / scale.y.max(0.01))
                            .clamp(0.0, (ref_size.y - insets[1]).max(0.0))
                    }
                }
                self.set_selected_nine_slice(if insets.iter().all(|v| *v <= 0.0) {
                    None
                } else {
                    Some(insets)
                });
                self.status = format!(
                    "9-Slice Insets: L {:.0}, T {:.0}, R {:.0}, B {:.0}",
                    insets[0], insets[1], insets[2], insets[3]
                );
                self.doc_mut().dirty = true;
            }
            DragKind::Distort(corner) => {
                let Some((lo, hi)) = drag.orig_bounds else {
                    return;
                };
                let original = drag.path.clone();
                drag.current = doc_pos;
                if matches!(
                    self.selected_object().map(|o| o.kind),
                    Some(Shape::Bitmap { .. })
                ) {
                    // Bitmaps are warped once on release, not per frame.
                    return;
                }
                let (w, h) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
                let mut quad = [lo, Vec2::new(hi.x, lo.y), hi, Vec2::new(lo.x, hi.y)];
                quad[corner.min(3)] = doc_pos;
                self.with_selected_mut(|obj| {
                    if let Shape::Path {
                        points, handles, ..
                    } = &mut obj.kind
                    {
                        let count = points.len();
                        if original.len() >= count * 3 {
                            let (source_points, rest) = original.split_at(count);
                            let (source_in, source_out) = rest.split_at(count);
                            for index in 0..count {
                                let source = source_points[index];
                                let u = ((source.x - lo.x) / w).clamp(0.0, 1.0);
                                let v = ((source.y - lo.y) / h).clamp(0.0, 1.0);
                                let top = quad[0] + (quad[1] - quad[0]) * u;
                                let bottom = quad[3] + (quad[2] - quad[3]) * u;
                                // Local Jacobian of the bilinear warp maps handle
                                // offsets with the same distortion as their anchor.
                                let du =
                                    ((quad[1] - quad[0]) * (1.0 - v) + (quad[2] - quad[3]) * v) / w;
                                let dv =
                                    ((quad[3] - quad[0]) * (1.0 - u) + (quad[2] - quad[1]) * u) / h;
                                if let Some(point) = points.get_mut(index) {
                                    *point = top + (bottom - top) * v;
                                }
                                if let Some(handle) = handles.get_mut(index) {
                                    let warp = |offset: Vec2| {
                                        Vec2::new(
                                            du.x * offset.x + dv.x * offset.y,
                                            du.y * offset.x + dv.y * offset.y,
                                        )
                                    };
                                    handle.incoming = warp(source_in[index]);
                                    handle.outgoing = warp(source_out[index]);
                                }
                            }
                        }
                    }
                });
                self.textures.clear();
            }
            DragKind::Skew => {
                let delta = doc_pos - drag.current;
                drag.current = doc_pos;
                let handle_idx = drag.path.first().and_then(|v| {
                    if v.x >= 0.0 {
                        Some(v.x.round() as usize)
                    } else {
                        None
                    }
                });
                let Some((lo, hi)) = self.selected_object().and_then(|o| o.bounds()) else {
                    return;
                };
                let (w, h) = ((hi.x - lo.x).max(1.0), (hi.y - lo.y).max(1.0));
                let centre = (lo + hi) * 0.5;
                match handle_idx {
                    // Top edge: shear X anchored at bottom edge (dragging right tilts top right)
                    Some(1) => {
                        if delta.x.abs() > f32::EPSILON {
                            self.shear_around(Vec2::new(centre.x, hi.y), true, -delta.x / h);
                        }
                    }
                    // Bottom edge: shear X anchored at top edge (dragging right tilts bottom right)
                    Some(5) => {
                        if delta.x.abs() > f32::EPSILON {
                            self.shear_around(Vec2::new(centre.x, lo.y), true, delta.x / h);
                        }
                    }
                    // Left edge: shear Y anchored at right edge
                    Some(7) => {
                        if delta.y.abs() > f32::EPSILON {
                            self.shear_around(Vec2::new(hi.x, centre.y), false, -delta.y / w);
                        }
                    }
                    // Right edge: shear Y anchored at left edge
                    Some(3) => {
                        if delta.y.abs() > f32::EPSILON {
                            self.shear_around(Vec2::new(lo.x, centre.y), false, delta.y / w);
                        }
                    }
                    _ => {
                        if delta.x.abs() > f32::EPSILON {
                            self.shear_around(centre, true, delta.x / h);
                        }
                        if delta.y.abs() > f32::EPSILON {
                            self.shear_around(centre, false, delta.y / w);
                        }
                    }
                }
            }
            DragKind::MoveNode(node_idx) => {
                // Move every shift-selected node by the same delta; moving only
                // the grabbed node made multi-node selection useless.
                let delta = doc_pos - drag.current;
                drag.current = doc_pos;
                let nodes = if self.selected_path_nodes.contains(&node_idx) {
                    self.selected_path_nodes.clone()
                } else {
                    vec![node_idx]
                };
                self.with_selected_subselect_mut(|obj| match &mut obj.kind {
                    Shape::Path { points, .. } => {
                        for &idx in &nodes {
                            if let Some(point) = points.get_mut(idx) {
                                *point += delta;
                            }
                        }
                    }
                    Shape::Line { a, b } => {
                        for &idx in &nodes {
                            if idx == 0 {
                                *a += delta;
                            } else if idx == 1 {
                                *b += delta;
                            }
                        }
                    }
                    _ => {}
                });
            }
            DragKind::MovePathHandle(node_idx, incoming) => {
                drag.current = doc_pos;
                self.with_selected_subselect_mut(|obj| {
                    if let Shape::Path {
                        points, handles, ..
                    } = &mut obj.kind
                        && let (Some(anchor), Some(handle)) =
                            (points.get(node_idx).copied(), handles.get_mut(node_idx))
                    {
                        let offset = doc_pos - anchor;
                        if incoming {
                            handle.incoming = offset;
                        } else {
                            handle.outgoing = offset;
                        }
                    }
                });
            }
            DragKind::Move => {
                let delta = doc_pos - drag.current;
                drag.current = doc_pos;
                let locations = selected_locations;
                {
                    let page = self.sessions[self.active_session].doc.page_mut();
                    for &(layer, index) in &locations {
                        if let Some(obj) = page
                            .layers
                            .get_mut(layer)
                            .and_then(|l| l.objects.get_mut(index))
                        {
                            obj.translate(delta);
                        }
                    }
                    page.sync_state();
                }
                self.smart_guides_lines.clear();
                if self.snap_to_guides || self.snap_to_objects {
                    let selected_bounds: Option<(Vec2, Vec2)> = {
                        let page = self.sessions[self.active_session].doc.page();
                        locations
                            .iter()
                            .filter_map(|&(layer, index)| {
                                page.layers
                                    .get(layer)
                                    .and_then(|l| l.objects.get(index))
                                    .and_then(Obj::bounds)
                            })
                            .fold(None, |bounds, (lo, hi)| {
                                Some(match bounds {
                                    Some((current_lo, current_hi)) => {
                                        (current_lo.min(lo), current_hi.max(hi))
                                    }
                                    None => (lo, hi),
                                })
                            })
                    };
                    if let Some((lo, hi)) = selected_bounds {
                        let tol = (8.0 / self.sessions[self.active_session].doc.zoom.max(0.25))
                            .clamp(5.0, 16.0);
                        let page_ref = self.sessions[self.active_session].doc.page();
                        let pw = page_ref.width;
                        let ph = page_ref.height;
                        let mut x_targets: Vec<f32> = vec![0.0, pw * 0.5, pw];
                        let mut y_targets: Vec<f32> = vec![0.0, ph * 0.5, ph];
                        if self.snap_to_guides {
                            x_targets.extend(page_ref.guides_v.iter().copied());
                            y_targets.extend(page_ref.guides_h.iter().copied());
                        }
                        if self.snap_to_objects {
                            for (li, l) in page_ref.layers.iter().enumerate() {
                                if !l.visible {
                                    continue;
                                }
                                for (oi, other) in l.objects.iter().enumerate() {
                                    if locations.contains(&(li, oi)) || !other.visible {
                                        continue;
                                    }
                                    if let Some((oa, ob)) = other.bounds() {
                                        x_targets.extend([oa.x, (oa.x + ob.x) * 0.5, ob.x]);
                                        y_targets.extend([oa.y, (oa.y + ob.y) * 0.5, ob.y]);
                                    }
                                    // Real outline vertices and edge midpoints, so odd
                                    // shapes snap at their actual corners and edges rather
                                    // than only at the bounding box.
                                    let outline = Self::obj_to_polygon_points(other);
                                    for (index, point) in outline.iter().enumerate() {
                                        x_targets.push(point.x);
                                        y_targets.push(point.y);
                                        if let Some(next) = outline.get((index + 1) % outline.len())
                                        {
                                            x_targets.push((point.x + next.x) * 0.5);
                                            y_targets.push((point.y + next.y) * 0.5);
                                        }
                                    }
                                }
                            }
                        }
                        let sel_xs = [lo.x, (lo.x + hi.x) * 0.5, hi.x];
                        let sel_ys = [lo.y, (lo.y + hi.y) * 0.5, hi.y];
                        let mut best_dx: Option<(f32, f32)> = None;
                        for &sx in &sel_xs {
                            for &tx in &x_targets {
                                let diff = tx - sx;
                                if diff.abs() <= tol
                                    && best_dx.is_none_or(|(bd, _)| diff.abs() < bd.abs())
                                {
                                    best_dx = Some((diff, tx));
                                }
                            }
                        }
                        let mut best_dy: Option<(f32, f32)> = None;
                        for &sy in &sel_ys {
                            for &ty in &y_targets {
                                let diff = ty - sy;
                                if diff.abs() <= tol
                                    && best_dy.is_none_or(|(bd, _)| diff.abs() < bd.abs())
                                {
                                    best_dy = Some((diff, ty));
                                }
                            }
                        }
                        let snap_delta = Vec2::new(
                            best_dx.map_or(0.0, |(d, _)| d),
                            best_dy.map_or(0.0, |(d, _)| d),
                        );
                        if snap_delta != Vec2::ZERO {
                            drag.current += snap_delta;
                            let page = self.doc_mut().page_mut();
                            for &(layer, index) in &locations {
                                if let Some(obj) = page
                                    .layers
                                    .get_mut(layer)
                                    .and_then(|l| l.objects.get_mut(index))
                                {
                                    obj.translate(snap_delta);
                                }
                            }
                            page.sync_state();
                        }
                        if let Some((_, tx)) = best_dx {
                            self.smart_guides_lines
                                .push((Vec2::new(tx, 0.0), Vec2::new(tx, ph)));
                        }
                        if let Some((_, ty)) = best_dy {
                            self.smart_guides_lines
                                .push((Vec2::new(0.0, ty), Vec2::new(pw, ty)));
                        }
                    }
                }
            }
            DragKind::Rotate => {
                drag.current = raw_doc_pos;
                let pivot = self.rotate_pivot;
                if (raw_doc_pos - pivot).length_sq() > 1e-4 {
                    let raw_ang = (raw_doc_pos.y - pivot.y).atan2(raw_doc_pos.x - pivot.x);
                    let mut target_ang = raw_ang;
                    if shift {
                        let step = 15.0_f32.to_radians();
                        let rel = (raw_ang - self.rotate_start_angle + std::f32::consts::PI)
                            .rem_euclid(std::f32::consts::TAU)
                            - std::f32::consts::PI;
                        target_ang = self.rotate_start_angle + (rel / step).round() * step;
                    } else if self.snap_rotation_angles
                        && self.ctx.input(|input| input.has_touch_screen())
                    {
                        let rel =
                            (raw_ang - self.rotate_start_angle).rem_euclid(std::f32::consts::TAU);
                        if let Some(snapped) = snap_touch_rotation_delta(rel) {
                            target_ang = self.rotate_start_angle + snapped;
                        }
                    }
                    let delta = (target_ang - self.rotate_last_angle + std::f32::consts::PI)
                        .rem_euclid(std::f32::consts::TAU)
                        - std::f32::consts::PI;
                    if delta.abs() > 1e-5 {
                        self.rotate_last_angle = target_ang;
                        let locations = self.selected_object_locations();
                        let page = self.doc_mut().page_mut();
                        for (layer, idx) in locations {
                            if let Some(obj) = page
                                .layers
                                .get_mut(layer)
                                .and_then(|l| l.objects.get_mut(idx))
                            {
                                Self::rotate_obj_by_angle(obj, pivot, delta);
                            }
                        }
                        page.sync_state();
                        let total_deg = ((target_ang - self.rotate_start_angle
                            + std::f32::consts::PI)
                            .rem_euclid(std::f32::consts::TAU)
                            - std::f32::consts::PI)
                            .to_degrees();
                        self.status = format!("Rotate: {total_deg:.1}° (hold Shift for 15° snap)");
                    }
                }
            }
            DragKind::Resize(handle_idx) => {
                drag.current = doc_pos;
                if let Some((mut lo, mut hi)) = drag.orig_bounds {
                    match handle_idx {
                        0 => lo = doc_pos,
                        1 => lo.y = doc_pos.y,
                        2 => {
                            hi.x = doc_pos.x;
                            lo.y = doc_pos.y;
                        }
                        3 => hi.x = doc_pos.x,
                        4 => hi = doc_pos,
                        5 => hi.y = doc_pos.y,
                        6 => {
                            lo.x = doc_pos.x;
                            hi.y = doc_pos.y;
                        }
                        7 => lo.x = doc_pos.x,
                        _ => {}
                    }
                    if shift {
                        // Preserve the original aspect ratio: scale the smaller
                        // dimension to match the larger one proportionally.
                        if let Some((orig_lo, orig_hi)) = drag.orig_bounds {
                            let orig_w = (orig_hi.x - orig_lo.x).abs();
                            let orig_h = (orig_hi.y - orig_lo.y).abs();
                            // A horizontal or vertical line has no meaningful aspect ratio.
                            // Keep the directly dragged bounds for degenerate selections rather
                            // than replacing a zero dimension with EPSILON and exploding the
                            // other dimension by several orders of magnitude.
                            if orig_w > f32::EPSILON && orig_h > f32::EPSILON {
                                let cur_w = (hi.x - lo.x).abs();
                                let cur_h = (hi.y - lo.y).abs();
                                // Use whichever dimension has the larger proportional change
                                // to drive the other, keeping the original w:h ratio.
                                let ratio_x = cur_w / orig_w;
                                let ratio_y = cur_h / orig_h;
                                // Side handles must use their own dragged axis even
                                // when the user moves inward (a ratio below 1.0).
                                // Corner handles use whichever axis changed furthest
                                // from its original scale, in either direction.
                                let drive_x = match handle_idx {
                                    3 | 7 => true,
                                    1 | 5 => false,
                                    _ => (ratio_x - 1.0).abs() >= (ratio_y - 1.0).abs(),
                                };
                                let orig_center_x = (orig_lo.x + orig_hi.x) * 0.5;
                                let orig_center_y = (orig_lo.y + orig_hi.y) * 0.5;
                                // Anchor the opposite edge/corner based on the dragged handle so
                                // Shift+Resize never drifts the shape away from its fixed side.
                                let anchor_right = matches!(handle_idx, 0 | 6 | 7);
                                let anchor_bottom = matches!(handle_idx, 0..=2);
                                if drive_x {
                                    let new_h = orig_h * ratio_x;
                                    match handle_idx {
                                        3 | 7 => {
                                            lo.y = orig_center_y - new_h * 0.5;
                                            hi.y = orig_center_y + new_h * 0.5;
                                        }
                                        _ if anchor_bottom => {
                                            lo.y = orig_hi.y - new_h;
                                            hi.y = orig_hi.y;
                                        }
                                        _ => {
                                            lo.y = orig_lo.y;
                                            hi.y = orig_lo.y + new_h;
                                        }
                                    }
                                } else {
                                    let new_w = orig_w * ratio_y;
                                    match handle_idx {
                                        1 | 5 => {
                                            lo.x = orig_center_x - new_w * 0.5;
                                            hi.x = orig_center_x + new_w * 0.5;
                                        }
                                        _ if anchor_right => {
                                            lo.x = orig_hi.x - new_w;
                                            hi.x = orig_hi.x;
                                        }
                                        _ => {
                                            lo.x = orig_lo.x;
                                            hi.x = orig_lo.x + new_w;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    self.set_selected_bounds(lo, hi);
                }
            }
            DragKind::Paint | DragKind::Lasso => {
                // Freehand painting, erasing, retouching, and lasso strokes must
                // follow raw pointer coordinates without snapping to the grid.
                let prev_last = drag.path.last().copied().unwrap_or(raw_doc_pos);
                let is_smooth_tool = matches!(self.tool, Tool::Brush | Tool::Pencil);
                let smooth = if is_smooth_tool {
                    self.stroke_smoothing.clamp(0.0, 0.9)
                } else {
                    0.0
                };
                let pt = if is_smooth_tool && smooth > 0.0 && !drag.path.is_empty() {
                    prev_last + (raw_doc_pos - prev_last) * (1.0 - smooth)
                } else {
                    raw_doc_pos
                };
                drag.current = pt;
                let min_step = if is_smooth_tool { 0.75 } else { 2.0 };
                if (pt - prev_last).length() > min_step {
                    let previous = prev_last;
                    let prev_prev = if drag.path.len() >= 2 {
                        Some(drag.path[drag.path.len() - 2])
                    } else {
                        None
                    };
                    drag.path.push(pt);
                    if self.tool == Tool::Eraser {
                        self.erase_segment(prev_last, pt);
                    } else if is_smooth_tool {
                        let feather = (self.tool == Tool::Pencil).then_some(0.0);
                        if let Some(p0) = prev_prev {
                            // Quadratic midpoint spline keeps fast cursor sweeps silky smooth
                            // instead of producing jagged straight polygon segments.
                            let m0 = (p0 + prev_last) * 0.5;
                            let m1 = (prev_last + pt) * 0.5;
                            let curve = Self::quad_bezier_points(m0, prev_last, m1, 2.0);
                            for seg in curve.windows(2) {
                                self.paint_brush_segment_with_feather(seg[0], seg[1], feather);
                            }
                        } else {
                            self.paint_brush_segment_with_feather(prev_last, pt, feather);
                        }
                    } else if self.tool == Tool::Smudge {
                        self.smudge_segment(prev_last, pt);
                    } else if matches!(self.tool, Tool::Freeform | Tool::ReshapeArea) {
                        let base_strength = self.freeform_strength.clamp(0.1, 1.0);
                        let (radius, strength) = if self.tool == Tool::Freeform {
                            ((self.brush_size * 1.6).max(16.0), base_strength)
                        } else {
                            (
                                (self.brush_size * 2.5).max(24.0),
                                (base_strength * 0.85).clamp(0.1, 1.0),
                            )
                        };
                        self.with_selected_mut(|obj| {
                            if let Shape::Line { a, b } = obj.kind {
                                let segs = 8usize;
                                let pts: Vec<Vec2> = (0..=segs)
                                    .map(|i| a + (b - a) * (i as f32 / segs as f32))
                                    .collect();
                                let handles = vec![crate::doc::PathHandles::default(); pts.len()];
                                obj.kind = Shape::Path {
                                    points: pts,
                                    closed: false,
                                    handles,
                                };
                                obj.path_triangulation_cache =
                                    crate::geometry::PathTriangulationCache::default();
                            }
                            if let Shape::Path {
                                points,
                                closed,
                                handles,
                            } = &mut obj.kind
                                && Self::deform_path_with_brush(
                                    points, handles, *closed, previous, pt, radius, strength,
                                )
                            {
                                obj.path_triangulation_cache =
                                    crate::geometry::PathTriangulationCache::default();
                            }
                        });
                    } else if matches!(self.tool, Tool::PathScrubberAdd | Tool::PathScrubberSub) {
                        let step = if self.tool == Tool::PathScrubberAdd {
                            0.35
                        } else {
                            -0.35
                        };
                        let fallback_stroke = self.stroke;
                        self.with_selected_mut(|obj| {
                            if step > 0.0 && obj.stroke.is_none() {
                                obj.stroke = Some(fallback_stroke);
                            }
                            obj.width = (obj.width + step).clamp(0.5, 48.0);
                        });
                    } else if matches!(
                        self.tool,
                        Tool::Blur | Tool::Sharpen | Tool::Dodge | Tool::Burn
                    ) {
                        self.retouch_segment(previous, pt);
                    } else if self.tool == Tool::Stamp
                        && let Some(offset) = self.stamp_offset
                    {
                        self.stamp_segment(previous, pt, offset);
                    }
                }
            }
            _ => {
                let mut cur = doc_pos;
                if shift {
                    let d = cur - drag.start;
                    let side = d.x.abs().max(d.y.abs());
                    cur = drag.start + Vec2::new(side * d.x.signum(), side * d.y.signum());
                }
                drag.current = cur;
            }
        }
    }

    pub fn on_pointer_up(&mut self, raw_doc_pos: Vec2, shift: bool) {
        self.smart_guides_lines.clear();
        let Some(drag) = self.drag.take() else {
            return;
        };
        // Bitmap distortion is applied once on release: warp the original quad
        // into the pixels instead of resampling every frame.
        if let DragKind::Distort(corner) = drag.kind
            && let Some((lo, _)) = drag.orig_bounds
            && let Some(index) = self.selected
            && let Some(obj) = self.selected_object()
            && let Shape::Bitmap { pixels, size, .. } = &obj.kind
        {
            let pixel_size = obj.bitmap_pixel_size().unwrap_or(*size);
            let w = pixel_size.x.max(1.0) as usize;
            let h = pixel_size.y.max(1.0) as usize;
            let scale = Vec2::new(w as f32 / size.x.max(0.01), h as f32 / size.y.max(0.01));
            let edge = ((drag.path.len() as f32).sqrt().round() as usize).saturating_sub(1);
            if edge == 0 || (edge + 1) * (edge + 1) != drag.path.len() {
                return;
            }
            let mut handles: Vec<(f32, f32)> = drag
                .path
                .iter()
                .map(|point| ((point.x - lo.x) * scale.x, (point.y - lo.y) * scale.y))
                .collect();
            let released = (
                (raw_doc_pos.x - lo.x) * scale.x,
                (raw_doc_pos.y - lo.y) * scale.y,
            );
            if let Some(slot) = handles.get_mut(corner) {
                *slot = released;
            }
            let warped = if edge == 1 {
                crate::doc::warp_bitmap_quad(
                    pixels.as_slice(),
                    w,
                    h,
                    [handles[0], handles[1], handles[3], handles[2]],
                )
            } else {
                crate::doc::warp_bitmap_grid(pixels.as_slice(), w, h, &handles, edge, edge)
            };
            if let Some((new_pixels, nw, nh, min_x, min_y)) = warped {
                let doc_per_px = Vec2::new(size.x / w as f32, size.y / h as f32);
                let layer_index = self.selected_layer;
                if let Some(target) = self
                    .doc_mut()
                    .page_mut()
                    .layers
                    .get_mut(layer_index)
                    .and_then(|layer| layer.objects.get_mut(index))
                {
                    target.kind = Shape::Bitmap {
                        at: lo + Vec2::new(min_x, min_y) * doc_per_px,
                        pixels: new_pixels.into(),
                        size: Vec2::new(nw as f32 * doc_per_px.x, nh as f32 * doc_per_px.y),
                        pixel_size: Vec2::new(nw as f32, nh as f32),
                    };
                }
                self.textures.clear();
            }
            return;
        }
        let mut doc_pos = if matches!(drag.kind, DragKind::Paint | DragKind::Lasso) {
            raw_doc_pos
        } else {
            self.snap_pos(raw_doc_pos)
        };
        if shift && matches!(drag.kind, DragKind::Create) {
            let d = doc_pos - drag.start;
            if self.tool == Tool::Line {
                let len = d.length();
                if len > 0.01 {
                    let step = std::f32::consts::FRAC_PI_4;
                    let ang = (d.y.atan2(d.x) / step).round() * step;
                    doc_pos = drag.start + Vec2::new(ang.cos() * len, ang.sin() * len);
                }
            } else {
                let side = d.x.abs().max(d.y.abs());
                doc_pos = drag.start + Vec2::new(side * d.x.signum(), side * d.y.signum());
            }
        }
        match drag.kind {
            DragKind::Lasso => {
                if drag.path.len() >= 3 {
                    self.commit_lasso_selection(&drag.path, shift);
                } else {
                    let mut picked: Vec<(usize, usize)> = Vec::new();
                    if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                        picked.push((layer, index));
                    }
                    self.set_picked_selection(&picked, shift);
                    let total = self.selected_set.len() + self.selected_extra_layers.len();
                    self.status = if total > 0 {
                        format!("Lasso selected {total} object(s)")
                    } else {
                        "Lasso: drag a loop around objects or points".to_string()
                    };
                }
            }
            DragKind::Marquee => {
                let lo = drag.start.min(doc_pos);
                let hi = drag.start.max(doc_pos);
                if self.tool == Tool::Crop && (hi.x - lo.x) >= 16.0 && (hi.y - lo.y) >= 16.0 {
                    self.crop_canvas_to_rect(lo, hi);
                    return;
                }
                let is_box = (hi.x - lo.x) > 4.0 || (hi.y - lo.y) > 4.0;
                if self.tool == Tool::Subselect
                    && let Some(obj) = self.selected_subselect_object()
                {
                    let node_pts: Option<Vec<Vec2>> = match &obj.kind {
                        Shape::Path { points, .. } => Some(points.clone()),
                        Shape::Line { a, b } => Some(vec![*a, *b]),
                        _ => None,
                    };
                    if let Some(pts) = node_pts {
                        if is_box {
                            let mut inside_nodes: Vec<usize> = if shift {
                                self.selected_path_nodes.clone()
                            } else {
                                Vec::new()
                            };
                            for (ni, pt) in pts.iter().enumerate() {
                                if pt.x >= lo.x
                                    && pt.x <= hi.x
                                    && pt.y >= lo.y
                                    && pt.y <= hi.y
                                    && !inside_nodes.contains(&ni)
                                {
                                    inside_nodes.push(ni);
                                }
                            }
                            if !inside_nodes.is_empty() {
                                inside_nodes.sort_unstable();
                                let count = inside_nodes.len();
                                self.selected_path_nodes = inside_nodes;
                                self.status =
                                    format!("Subselection: selected {count} anchor point(s)");
                                return;
                            }
                        } else if !shift {
                            self.selected_path_nodes.clear();
                        }
                    }
                }
                let oval = self.tool == Tool::OvalMarquee;
                if is_box
                    && matches!(self.tool, Tool::Marquee | Tool::OvalMarquee)
                    && self.try_select_bitmap_marquee(lo, hi, oval, shift)
                {
                    return;
                }
                let mut picked: Vec<(usize, usize)> = Vec::new();
                if !is_box {
                    if let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) {
                        picked.push((layer, index));
                    }
                } else {
                    let center = (lo + hi) * 0.5;
                    let radius = ((hi - lo) * 0.5).max(Vec2::splat(1.0));
                    let inside_oval = |p: Vec2| {
                        let d = (p - center) / radius;
                        d.x * d.x + d.y * d.y <= 1.0
                    };
                    let page = self.doc().page();
                    for (li, layer) in page.layers.iter().enumerate() {
                        if !layer.visible || layer.locked {
                            continue;
                        }
                        for (oi, obj) in layer.objects.iter().enumerate() {
                            if !obj.visible || obj.locked {
                                continue;
                            }
                            if let Some((a, b)) = obj.bounds() {
                                let hit = if oval {
                                    [
                                        (a + b) * 0.5,
                                        a,
                                        Vec2::new(b.x, a.y),
                                        b,
                                        Vec2::new(a.x, b.y),
                                    ]
                                    .into_iter()
                                    .any(inside_oval)
                                } else {
                                    b.x >= lo.x && a.x <= hi.x && b.y >= lo.y && a.y <= hi.y
                                };
                                if hit {
                                    picked.push((li, oi));
                                }
                            }
                        }
                    }
                }
                self.set_picked_selection(&picked, shift);
                let total = self.selected_set.len() + self.selected_extra_layers.len();
                self.status = if total > 0 {
                    format!("{} selected {} object(s)", self.tool.name(), total)
                } else {
                    "Nothing selected".to_string()
                };
            }
            DragKind::Create => {
                let lo = drag.start.min(doc_pos);
                let hi = drag.start.max(doc_pos);
                if hi.x - lo.x < 2.0 && hi.y - lo.y < 2.0 {
                    return;
                }
                self.push_undo("Draw");
                let kind = match self.tool {
                    Tool::Rectangle => Shape::Rect {
                        min: lo,
                        max: hi,
                        corner_radius: 0.0,
                        filled: true,
                    },
                    Tool::RoundedRect => Shape::Rect {
                        min: lo,
                        max: hi,
                        corner_radius: 12.0,
                        filled: true,
                    },
                    Tool::Ellipse => Shape::Ellipse {
                        center: (lo + hi) / 2.0,
                        radius: (hi - lo) / 2.0,
                        filled: true,
                    },
                    Tool::Line => Shape::Line {
                        a: drag.start,
                        b: doc_pos,
                    },
                    Tool::Polygon => Shape::Polygon {
                        center: (lo + hi) * 0.5,
                        radius: ((hi - lo).length() * 0.5).max(4.0),
                        sides: self.polygon_sides,
                        star_inner: 1.0,
                        angle_rad: 0.0,
                    },
                    Tool::Star => Shape::Polygon {
                        center: (lo + hi) * 0.5,
                        radius: ((hi - lo).length() * 0.5).max(4.0),
                        sides: self.polygon_sides,
                        star_inner: self.star_ratio,
                        angle_rad: 0.0,
                    },
                    Tool::Slice | Tool::Hotspot => {
                        self.show_slices = true;
                        Shape::Slice {
                            min: lo,
                            max: hi,
                            url: String::new(),
                            alt: if self.tool == Tool::Hotspot {
                                "Hotspot".to_string()
                            } else {
                                "Web Slice".to_string()
                            },
                            target: "_self".to_string(),
                            format: "PNG32".to_string(),
                            is_hotspot: self.tool == Tool::Hotspot,
                            hotspot_shape: self.hotspot_shape,
                            behaviors: Vec::new(),
                        }
                    }
                    Tool::Gradient => Shape::Gradient {
                        min: lo,
                        max: hi,
                        from: self.fill,
                        to: self.stroke,
                        radial: false,
                    },
                    _ => return,
                };
                let (fill, stroke) = match self.tool {
                    Tool::Line => (None, Some(self.stroke)),
                    Tool::Slice | Tool::Hotspot | Tool::Gradient => (None, None),
                    _ => (Some(self.fill), Some(self.stroke)),
                };
                let mut obj = Obj::new(kind, fill, stroke);
                if self.tool == Tool::Gradient {
                    obj.gradient = Some(GradientFill::new(self.fill, self.stroke));
                }
                let index = self.push_object(obj);
                self.select_single(Some(index));
                self.status = format!("{} created", self.tool.name());
            }
            DragKind::Paint
                if drag.path.len() >= 2
                    && matches!(self.tool, Tool::VectorPath | Tool::RedrawPath) =>
            {
                // Thin near-duplicate samples so vector paths stay clean and editable.
                let mut simplified = Vec::with_capacity(drag.path.len());
                for pt in &drag.path {
                    if simplified
                        .last()
                        .is_none_or(|prev: &Vec2| (*pt - *prev).length() >= 3.0)
                    {
                        simplified.push(*pt);
                    }
                }
                if let Some(&last) = drag.path.last()
                    && simplified
                        .last()
                        .is_none_or(|prev| (last - *prev).length() > 0.5)
                {
                    simplified.push(last);
                }
                if self.tool == Tool::RedrawPath
                    && self
                        .selected_object()
                        .is_some_and(|o| matches!(o.kind, Shape::Path { .. }))
                    && simplified.len() >= 2
                {
                    let mut redrawn = false;
                    self.with_selected_mut(|obj| {
                        if let Shape::Path {
                            points,
                            closed,
                            handles,
                        } = &mut obj.kind
                            && Self::redraw_path_segment(points, handles, *closed, &simplified)
                        {
                            obj.path_triangulation_cache =
                                crate::geometry::PathTriangulationCache::default();
                            redrawn = true;
                        }
                    });
                    if redrawn {
                        self.status = "Redrew selected vector path segment".to_string();
                    }
                } else {
                    let (stroke, width) = if self.tool == Tool::VectorPath {
                        (self.stroke, self.brush_size.clamp(1.0, 24.0))
                    } else {
                        (self.stroke, 1.0)
                    };
                    let handle_count = simplified.len();
                    let mut obj = Obj::new(
                        Shape::Path {
                            points: simplified,
                            closed: false,
                            handles: vec![PathHandles::default(); handle_count],
                        },
                        None,
                        Some(stroke),
                    );
                    obj.width = width;
                    let index = self.push_object(obj);
                    self.select_single(Some(index));
                    self.status = match self.tool {
                        Tool::VectorPath => "Vector path created".to_string(),
                        Tool::RedrawPath => "Redraw Path created new vector path".to_string(),
                        _ => "Vector path created".to_string(),
                    };
                }
            }
            DragKind::KnifeCut => {
                let before_count = self
                    .doc()
                    .page()
                    .layers
                    .get(self.selected_layer)
                    .map_or(0, |l| l.objects.len());
                if (doc_pos - drag.start).length() >= 4.0 {
                    self.knife_cut_along_segment(drag.start, doc_pos);
                } else {
                    if self.selected.is_none()
                        && let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos)
                    {
                        self.selected_layer = layer;
                        self.select_single(Some(index));
                    }
                    self.split_selected_path();
                }
                if self.tool == Tool::PathEraser {
                    let after_count = self
                        .doc()
                        .page()
                        .layers
                        .get(self.selected_layer)
                        .map_or(0, |l| l.objects.len());
                    if after_count > before_count {
                        // Path Eraser removes the newly severed piece cleanly.
                        let layer_idx = self.selected_layer;
                        if let Some(layer) =
                            self.doc_mut().page_mut().layers.get_mut(layer_idx)
                        {
                            layer.objects.pop();
                        }
                        self.status = "Path Eraser: removed sliced segment".to_string();
                    }
                }
            }
            DragKind::Mirror => {
                let d = doc_pos - drag.start;
                if d.length() >= 6.0 {
                    if d.x.abs() > d.y.abs() {
                        self.flip_vertical();
                    } else {
                        self.flip_horizontal();
                    }
                } else if shift {
                    self.flip_vertical();
                } else {
                    self.flip_horizontal();
                }
            }
            DragKind::Move
            | DragKind::Resize(_)
            | DragKind::Rotate
            | DragKind::AdjustCornerRadius
            | DragKind::AdjustStarInner
            | DragKind::AdjustSmartParam
            | DragKind::MoveNode(_)
            | DragKind::MovePathHandle(_, _)
            | DragKind::GradientStart
            | DragKind::GradientEnd
            | DragKind::GradientBar
            // A gesture that never moved must not leave a phantom undo step
            // or a dirty document behind (ADR-0135 cancel semantics).
            if (doc_pos - drag.start).length() < 0.5 =>
            {
                self.discard_gesture_snapshot();
            }
            _ => {}
        }
    }

    /// Explicit gesture lifecycle phase (`CT-33`).
    #[allow(dead_code)]
    /// Cancels an active pointer gesture (on `Escape` or window focus loss),
    /// restoring any pre-drag snapshot so no partial mutation or stray undo remains.
    pub fn cancel_active_gesture(&mut self) -> bool {
        if !self.polygon_lasso_nodes.is_empty() {
            self.polygon_lasso_nodes.clear();
            self.status = "Polygon Lasso cancelled".to_string();
            return true;
        }
        let Some(drag) = self.drag.take() else {
            return false;
        };
        self.smart_guides_lines.clear();
        let pushed_snapshot = matches!(
            drag.kind,
            DragKind::Move
                | DragKind::Resize(_)
                | DragKind::Rotate
                | DragKind::AdjustCornerRadius
                | DragKind::AdjustStarInner
                | DragKind::AdjustSmartParam
                | DragKind::MoveNode(_)
                | DragKind::MovePathHandle(_, _)
                | DragKind::GradientStart
                | DragKind::GradientEnd
                | DragKind::GradientBar
                | DragKind::Paint
        );
        if pushed_snapshot {
            self.discard_gesture_snapshot();
        }
        self.status = "Gesture cancelled".to_string();
        true
    }

    /// Drops the undo step a gesture pushed at begin and restores the
    /// pre-gesture dirty/revision state, so cancel leaves no trace (ADR-0135).
    fn discard_gesture_snapshot(&mut self) {
        if let Some(snap) = self.session_mut().undo.pop() {
            self.doc_mut().restore(&snap);
            self.textures.clear();
            let session = self.session_mut();
            session.revision = session.revision.saturating_sub(1);
            session.doc.dirty = session.revision != session.saved_revision;
        }
    }

    // ---- Multi-Document Tabs & Document Lifecycle --------------------------

    #[inline]
    pub fn session(&self) -> &crate::session::DocumentSession {
        let idx = self
            .active_session
            .min(self.sessions.len().saturating_sub(1));
        &self.sessions[idx]
    }

    #[inline]
    pub fn session_mut(&mut self) -> &mut crate::session::DocumentSession {
        let idx = self
            .active_session
            .min(self.sessions.len().saturating_sub(1));
        &mut self.sessions[idx]
    }

    #[inline]
    pub fn doc(&self) -> &Document {
        &self.session().doc
    }

    #[inline]
    pub fn doc_mut(&mut self) -> &mut Document {
        &mut self.session_mut().doc
    }

    pub fn allocate_session_id(&mut self) -> crate::session::SessionId {
        let id = crate::session::SessionId(self.next_session_id);
        self.next_session_id = self.next_session_id.saturating_add(1);
        id
    }

    pub fn swap_document_tabs(&mut self, a: usize, b: usize) {
        if a == b || a >= self.sessions.len() || b >= self.sessions.len() {
            return;
        }
        self.sessions.swap(a, b);
        if self.active_session == a {
            self.active_session = b;
        } else if self.active_session == b {
            self.active_session = a;
        }
        for fi in &mut self.floating_doc_tabs {
            if *fi == a {
                *fi = b;
            } else if *fi == b {
                *fi = a;
            }
        }
        for recent in &mut self.doc_tab_history {
            if *recent == a {
                *recent = b;
            } else if *recent == b {
                *recent = a;
            }
        }
    }

    /// Move a document to the front of the tab MRU list. Missing or stale indices are ignored;
    /// `active_session` is always reinserted so an overflow strip can never hide every tab.
    pub fn touch_document_tab(&mut self, idx: usize) {
        if idx >= self.sessions.len() {
            return;
        }
        self.doc_tab_history
            .retain(|&i| i != idx && i < self.sessions.len());
        self.doc_tab_history.insert(0, idx);
    }

    /// Allocates the lowest unused `Untitled-N.fw.png` filename across all open tabs.
    pub fn next_untitled_document_name(&self) -> String {
        let mut n = 1usize;
        loop {
            let candidate = format!("Untitled-{n}.fw.png");
            if !self.sessions.iter().any(|s| s.doc.name == candidate) {
                return candidate;
            }
            n += 1;
        }
    }

    pub fn new_document_tab(&mut self, width: f32, height: f32) {
        let mut d = Document::new(width, height);
        d.name = self.next_untitled_document_name();
        let id = self.allocate_session_id();
        self.sessions
            .push(crate::session::DocumentSession::new(id, d));
        self.active_session = self.sessions.len() - 1;
        self.touch_document_tab(self.active_session);
        self.clear_selection();
        self.selected_layer = 0;
        self.textures.clear();
        self.status = format!("New document tab: {}", self.doc().name);
    }

    pub fn switch_document_tab(&mut self, idx: usize) {
        if idx < self.sessions.len() {
            self.active_session = idx;
            self.touch_document_tab(idx);
            self.current_path = self.doc().file_path.clone();
            self.clear_selection();
            self.selected_layer = 0;
            self.textures.clear();
            // Return keyboard ownership to the canvas so the next shortcut or view toggle
            // is not swallowed by the tab strip that was just clicked.
            self.focus_canvas = true;
            self.status = format!("Switched to {}", self.doc().name);
        }
    }

    pub fn has_unsaved_changes(&self) -> bool {
        self.sessions.iter().any(|s| s.is_dirty())
    }

    /// Saves every dirty document that already has a file path. Untitled documents cannot be
    /// saved without asking for a path, so they are reported rather than silently discarded.
    /// Pixel size of an image the clipboard currently holds, if any. Uses the OS
    /// clipboard for native images and an internal FireCraft copy otherwise.
    pub fn clipboard_image_size(&self) -> Option<(f32, f32)> {
        // Native clipboard image (Win+Shift+S screenshot, browser Copy Image, etc.)
        #[cfg(all(not(target_arch = "wasm32"), not(test)))]
        {
            if let Ok(mut cb) = arboard::Clipboard::new()
                && let Ok(img) = cb.get_image()
                && img.width > 0
                && img.height > 0
            {
                return Some((img.width as f32, img.height as f32));
            }
        }
        #[cfg(any(target_arch = "wasm32", test))]
        {
            let _ = ();
        }
        // Internal FireCraft copy: size of the bounding box of copied objects.
        if !self.clipboard_set.is_empty() {
            let mut lo = Vec2::splat(f32::MAX);
            let mut hi = Vec2::splat(f32::MIN);
            for obj in &self.clipboard_set {
                if let Some((o_lo, o_hi)) = obj.bounds() {
                    lo = lo.min(o_lo);
                    hi = hi.max(o_hi);
                }
            }
            if lo.x <= hi.x
                && lo.y <= hi.y
                && (hi.x - lo.x).abs() > 0.5
                && (hi.y - lo.y).abs() > 0.5
            {
                return Some((hi.x - lo.x, hi.y - lo.y));
            }
        }
        None
    }

    /// Open the New Document dialog, pre-sizing it to the clipboard image when one
    /// is available. The caller should show the dialog after this returns.
    pub fn open_new_document_dialog(&mut self) {
        let clipboard_size = self.clipboard_image_size();
        if let Some((w, h)) = clipboard_size {
            self.new_doc_width = w.round().max(1.0);
            self.new_doc_height = h.round().max(1.0);
            self.clipboard_prefill = Some((w, h));
            self.status = format!("New Document pre-sized to clipboard ({:.0}×{:.0} px)", w, h);
        } else {
            self.clipboard_prefill = None;
            let (width, height) = orient_default_document_dimensions(
                self.new_doc_width,
                self.new_doc_height,
                self.ctx.content_rect().size(),
                self.ctx.input(|input| input.has_touch_screen()),
            );
            self.new_doc_width = width;
            self.new_doc_height = height;
        }
        self.show_new_dialog = true;
    }

    pub fn new_document(&mut self, width: f32, height: f32) {
        self.new_document_with_options(
            width,
            height,
            constants::EXPORT_DEFAULT_DPI,
            Color32::WHITE,
            false,
        );
    }

    pub fn new_document_with_options(
        &mut self,
        width: f32,
        height: f32,
        dpi: u32,
        bg_color: Color32,
        transparent: bool,
    ) {
        let mut doc = Document::new(width, height);
        doc.name = self.next_untitled_document_name();
        doc.dpi = dpi;
        doc.page_mut().bg_color = bg_color;
        doc.page_mut().transparent_bg = transparent;
        let id = self.allocate_session_id();
        self.sessions
            .push(crate::session::DocumentSession::new(id, doc));
        self.active_session = self.sessions.len() - 1;
        self.touch_document_tab(self.active_session);
        self.clear_selection();
        self.selected_layer = 0;
        self.textures.clear();
        self.current_path = None;
        // Frame the new canvas to the window so a resized document is visible immediately.
        self.pending_fit = true;
        self.status = format!("New document: {width:.0} × {height:.0} px @ {dpi} dpi");
    }

    pub fn close_document(&mut self) {
        let id = self.allocate_session_id();
        let doc = Document::new(constants::DEFAULT_WIDTH, constants::DEFAULT_HEIGHT);
        self.sessions = vec![crate::session::DocumentSession::new(id, doc)];
        self.floating_doc_tabs.clear();
        self.active_session = 0;
        self.doc_tab_history = vec![0];
        self.clear_selection();
        self.selected_layer = 0;
        self.current_path = None;
        self.textures.clear();
        self.status = "Document closed".to_string();
        let _ = crate::persistence::save(self);
    }

    pub fn open_canvas_size_dialog(&mut self) {
        self.new_doc_width = self.doc().page().width;
        self.new_doc_height = self.doc().page().height;
        self.canvas_size_original = (
            self.doc().page().width.max(1.0),
            self.doc().page().height.max(1.0),
        );
        self.canvas_dpi_draft = self.doc().dpi;
        self.show_canvas_size_dialog = true;
    }

    /// Commits the Canvas Size dialog: staged DPI plus the anchored resize, as
    /// one action. Cancel simply closes the dialog without calling this.
    pub fn apply_canvas_size_dialog(&mut self) {
        self.doc_mut().dpi = self.canvas_dpi_draft;
        self.resize_canvas_anchored(
            self.new_doc_width.max(1.0),
            self.new_doc_height.max(1.0),
            self.canvas_anchor,
        );
        // Reframe the view to the resized canvas so the result is visible.
        self.pending_fit = true;
    }

    pub fn open_image_size_dialog(&mut self) {
        self.new_doc_width = self.doc().page().width;
        self.new_doc_height = self.doc().page().height;
        self.canvas_size_original = (
            self.doc().page().width.max(1.0),
            self.doc().page().height.max(1.0),
        );
        self.new_doc_dpi = self.doc().dpi;
        self.image_size_resample = true;
        self.show_image_size_dialog = true;
    }

    #[cfg(test)]
    pub fn apply_image_size(&mut self, new_w: f32, new_h: f32, new_dpi: u32, resample: bool) {
        self.apply_image_size_advanced(new_w, new_h, new_dpi, resample, 0, false, true, 0.0);
    }

    /// Advanced Image Size operation supporting explicit interpolation filters
    /// (`0=Bicubic`, `1=Bicubic Smoother`, `2=Bicubic Sharper`, `3=Bilinear`, `4=Nearest`),
    /// proportional scaling of strokes/corner radii/live effects, and optional post-downscale sharpen.
    #[allow(clippy::too_many_arguments)]
    pub fn apply_image_size_advanced(
        &mut self,
        new_w: f32,
        new_h: f32,
        new_dpi: u32,
        resample: bool,
        resample_mode: u8,
        scale_styles: bool,
        scale_text: bool,
        sharpen_pct: f32,
    ) {
        let new_w = new_w.max(1.0);
        let new_h = new_h.max(1.0);
        let new_dpi = new_dpi.clamp(36, 1200);
        self.push_undo("Image Size");
        let page = self.doc_mut().page_mut();
        let sx = new_w / page.width.max(1.0);
        let sy = new_h / page.height.max(1.0);
        let uniform_scale = (sx * sy).sqrt().max(0.01);
        let filter = match resample_mode {
            1 => image::imageops::FilterType::Gaussian,
            2 => image::imageops::FilterType::Lanczos3,
            3 => image::imageops::FilterType::Triangle,
            4 => image::imageops::FilterType::Nearest,
            _ => image::imageops::FilterType::CatmullRom,
        };
        for layer in &mut page.layers {
            for obj in &mut layer.objects {
                let saved_text_size = match &obj.kind {
                    Shape::Text { size, .. } => Some(*size),
                    _ => None,
                };
                let saved_corner_radius = match &obj.kind {
                    Shape::Rect { corner_radius, .. } => Some(*corner_radius),
                    _ => None,
                };
                if let Some((lo, hi)) = obj.bounds() {
                    obj.set_bounds(
                        Vec2::new(lo.x * sx, lo.y * sy),
                        Vec2::new(hi.x * sx, hi.y * sy),
                    );
                }
                if !scale_text
                    && let (Some(orig_sz), Shape::Text { size, .. }) =
                        (saved_text_size, &mut obj.kind)
                {
                    *size = orig_sz;
                }
                // `Obj::set_bounds` already scales `Shape::Rect::corner_radius` once.
                // Restore it when `scale_styles` is off instead of double-scaling when on.
                if !scale_styles
                    && let (Some(orig_r), Shape::Rect { corner_radius, .. }) =
                        (saved_corner_radius, &mut obj.kind)
                {
                    *corner_radius = orig_r;
                }
                if scale_styles {
                    obj.width = (obj.width * uniform_scale).clamp(0.25, 256.0);
                    for effect in &mut obj.effects {
                        match effect {
                            crate::doc::LiveEffect::DropShadow { distance, blur, .. }
                            | crate::doc::LiveEffect::InnerShadow { distance, blur, .. } => {
                                *distance *= uniform_scale;
                                *blur *= uniform_scale;
                            }
                            crate::doc::LiveEffect::Glow { radius, .. }
                            | crate::doc::LiveEffect::GaussianBlur { radius, .. } => {
                                *radius *= uniform_scale;
                            }
                            crate::doc::LiveEffect::Bevel { width, .. } => {
                                *width *= uniform_scale;
                            }
                            _ => {}
                        }
                    }
                }
                if resample
                    && let Shape::Bitmap {
                        pixels,
                        size,
                        pixel_size,
                        ..
                    } = &mut obj.kind
                {
                    let src_w = if pixel_size.x >= 1.0 {
                        pixel_size.x
                    } else {
                        size.x
                    }
                    .max(1.0)
                    .round() as u32;
                    let src_h = if pixel_size.y >= 1.0 {
                        pixel_size.y
                    } else {
                        size.y
                    }
                    .max(1.0)
                    .round() as u32;
                    let dst_w = ((src_w as f32 * sx).round() as u32).clamp(1, 8192);
                    let dst_h = ((src_h as f32 * sy).round() as u32).clamp(1, 8192);
                    if src_w > 0
                        && src_h > 0
                        && pixels.len()
                            == (src_w as usize)
                                .saturating_mul(src_h as usize)
                                .saturating_mul(4)
                        && (dst_w != src_w || dst_h != src_h)
                        && let Some(src_img) =
                            image::RgbaImage::from_raw(src_w, src_h, pixels.as_slice().to_vec())
                    {
                        let mut resized = image::imageops::resize(&src_img, dst_w, dst_h, filter);
                        if sharpen_pct > 0.5 && uniform_scale < 0.99 {
                            let sigma = 0.6 + (sharpen_pct / 100.0) * 1.2;
                            let threshold = ((100.0 - sharpen_pct) * 0.08).round() as i32;
                            resized = image::imageops::unsharpen(&resized, sigma, threshold);
                        }
                        *pixels = resized.into_raw().into();
                        *pixel_size = Vec2::new(dst_w as f32, dst_h as f32);
                    }
                }
            }
        }
        page.width = new_w;
        page.height = new_h;
        page.sync_state();
        self.doc_mut().dpi = new_dpi;
        self.doc_mut().dirty = true;
        self.textures.clear();
        self.status = format!(
            "Image resized to {:.0}×{:.0} px @ {} DPI",
            new_w, new_h, new_dpi
        );
    }

    pub fn open_preferences_dialog(&mut self) {
        self.open_preferences_tab(0);
    }

    pub fn open_preferences_tab(&mut self, tab: usize) {
        self.prefs_tab = tab.min(4);
        self.prefs_draft_theme = self.theme_mode;
        self.prefs_draft_grid = self.grid_size;
        self.prefs_draft_grid_subdiv = self.grid_subdivisions;
        self.prefs_draft_snap_grid = self.snap_to_grid;
        self.prefs_draft_snap_guides = self.snap_to_guides;
        self.prefs_draft_snap_objects = self.snap_to_objects;
        self.prefs_draft_snap_rotation_angles = self.snap_rotation_angles;
        self.prefs_draft_align_canvas = self.align_to_canvas;
        self.prefs_import_json = self.export_preferences_json();
        self.show_preferences_dialog = true;
    }

    /// Exports all global workspace, snapping, grid, and ruler/guide preferences as pretty JSON.
    pub fn export_preferences_json(&self) -> String {
        let payload = serde_json::json!({
            "schema": "firecraft.preferences.v1",
            "theme": match self.theme_mode {
                ThemeMode::Dark => "dark",
                ThemeMode::Light => "light",
                ThemeMode::System => "system",
                ThemeMode::Custom => "custom",
            },
            "show_rulers": self.show_rulers,
            "show_grid": self.show_grid,
            "grid_size": self.grid_size,
            "grid_subdivisions": self.grid_subdivisions,
            "show_guides": self.show_guides,
            "snap_to_grid": self.snap_to_grid,
            "snap_to_guides": self.snap_to_guides,
            "snap_to_objects": self.snap_to_objects,
            "snap_rotation_angles": self.snap_rotation_angles,
            "snap_to_canvas_center": self.snap_to_canvas_center,
            "snap_tolerance": self.snap_tolerance,
            "align_to_canvas": self.align_to_canvas,
            "infinite_canvas": self.infinite_canvas,
            "show_edges": self.show_edges,
            "show_tooltips": self.show_tooltips,
        });
        serde_json::to_string_pretty(&payload).unwrap_or_else(|_| "{}".to_string())
    }

    /// Imports global preferences from a JSON payload exported by `export_preferences_json`.
    pub fn import_preferences_json(&mut self, raw: &str) -> Result<(), String> {
        let val: serde_json::Value =
            serde_json::from_str(raw).map_err(|e| format!("Invalid JSON: {e}"))?;
        let obj = val
            .as_object()
            .ok_or_else(|| "Preferences JSON must be an object".to_string())?;
        if let Some(theme) = obj.get("theme").and_then(|v| v.as_str()) {
            let mode = match theme.to_ascii_lowercase().as_str() {
                "dark" => ThemeMode::Dark,
                "light" => ThemeMode::Light,
                "custom" => ThemeMode::Custom,
                _ => ThemeMode::System,
            };
            self.set_theme(mode);
            self.prefs_draft_theme = mode;
        }
        if let Some(v) = obj.get("show_rulers").and_then(|v| v.as_bool()) {
            self.show_rulers = v;
        }
        if let Some(v) = obj.get("show_grid").and_then(|v| v.as_bool()) {
            self.show_grid = v;
        }
        if let Some(v) = obj.get("grid_size").and_then(|v| v.as_f64()) {
            let g = (v as f32).clamp(2.0, 256.0);
            self.grid_size = g;
            self.prefs_draft_grid = g;
        }
        if let Some(v) = obj.get("grid_subdivisions").and_then(|v| v.as_u64()) {
            let n = u32::try_from(v).unwrap_or(4).clamp(1, 16);
            self.grid_subdivisions = n;
            self.prefs_draft_grid_subdiv = n;
        }
        if let Some(v) = obj.get("show_guides").and_then(|v| v.as_bool()) {
            self.show_guides = v;
        }
        if let Some(v) = obj.get("snap_to_grid").and_then(|v| v.as_bool()) {
            self.snap_to_grid = v;
            self.prefs_draft_snap_grid = v;
        }
        if let Some(v) = obj.get("snap_to_guides").and_then(|v| v.as_bool()) {
            self.snap_to_guides = v;
            self.prefs_draft_snap_guides = v;
        }
        if let Some(v) = obj.get("snap_to_objects").and_then(|v| v.as_bool()) {
            self.snap_to_objects = v;
            self.prefs_draft_snap_objects = v;
        }
        if let Some(v) = obj.get("snap_rotation_angles").and_then(|v| v.as_bool()) {
            self.snap_rotation_angles = v;
            self.prefs_draft_snap_rotation_angles = v;
        }
        if let Some(v) = obj.get("snap_to_canvas_center").and_then(|v| v.as_bool()) {
            self.snap_to_canvas_center = v;
        }
        if let Some(v) = obj.get("snap_tolerance").and_then(|v| v.as_f64()) {
            self.snap_tolerance = (v as f32).clamp(1.0, 32.0);
        }
        if let Some(v) = obj.get("align_to_canvas").and_then(|v| v.as_bool()) {
            self.align_to_canvas = v;
            self.prefs_draft_align_canvas = v;
        }
        if let Some(v) = obj.get("infinite_canvas").and_then(|v| v.as_bool()) {
            self.infinite_canvas = v;
        }
        if let Some(v) = obj.get("show_edges").and_then(|v| v.as_bool()) {
            self.show_edges = v;
        }
        if let Some(v) = obj.get("show_tooltips").and_then(|v| v.as_bool()) {
            self.show_tooltips = v;
        }
        self.status = "Imported FireCraft preferences".to_string();
        Ok(())
    }

    pub fn reset_preferences_defaults(&mut self) {
        self.set_theme(ThemeMode::System);
        self.show_rulers = true;
        self.show_grid = false;
        self.grid_size = 16.0;
        self.show_guides = true;
        self.snap_to_grid = false;
        self.snap_to_guides = true;
        self.snap_to_objects = true;
        self.snap_rotation_angles = true;
        self.snap_to_canvas_center = true;
        self.snap_tolerance = 6.0;
        self.align_to_canvas = false;
        self.infinite_canvas = false;
        self.show_edges = true;
        self.show_tooltips = true;
        self.prefs_draft_theme = self.theme_mode;
        self.prefs_draft_grid = self.grid_size;
        self.prefs_draft_snap_grid = self.snap_to_grid;
        self.prefs_draft_snap_guides = self.snap_to_guides;
        self.prefs_draft_snap_objects = self.snap_to_objects;
        self.prefs_draft_snap_rotation_angles = self.snap_rotation_angles;
        self.prefs_draft_align_canvas = self.align_to_canvas;
        self.prefs_import_json = self.export_preferences_json();
        self.status = "Preferences reset to defaults".to_string();
    }

    /// Resolves the portable `FireCraft.config` path on native (next to the executable,
    /// falling back to the current working directory if needed).
    #[cfg(not(target_arch = "wasm32"))]
    pub fn portable_config_path() -> PathBuf {
        if let Ok(exe) = std::env::current_exe()
            && let Some(dir) = exe.parent()
        {
            return dir.join("FireCraft.config");
        }
        std::env::current_dir()
            .unwrap_or_else(|_| PathBuf::from("."))
            .join("FireCraft.config")
    }

    /// Human-readable location of `FireCraft.config` (filesystem path on native,
    /// sandboxed `localStorage://FireCraft.config` key on Web/WASM for Web OS visibility).
    pub fn portable_config_location(&self) -> String {
        #[cfg(not(target_arch = "wasm32"))]
        {
            Self::portable_config_path().display().to_string()
        }
        #[cfg(target_arch = "wasm32")]
        {
            "localStorage://FireCraft.config".to_string()
        }
    }

    /// Loads `FireCraft.config` from `path` if present, or creates a fresh default one on first launch.
    /// Returns `Ok(true)` when an existing config was loaded, `Ok(false)` when newly generated.
    #[cfg(not(target_arch = "wasm32"))]
    pub fn bootstrap_portable_config_at(&mut self, path: &std::path::Path) -> Result<bool, String> {
        if path.exists() {
            let raw = std::fs::read_to_string(path)
                .map_err(|e| format!("Could not read {}: {e}", path.display()))?;
            self.import_preferences_json(&raw)?;
            Ok(true)
        } else {
            let json = self.export_preferences_json();
            std::fs::write(path, json)
                .map_err(|e| format!("Could not create {}: {e}", path.display()))?;
            Ok(false)
        }
    }

    /// Startup hook: loads existing `FireCraft.config` or generates one automatically on first launch.
    pub fn bootstrap_portable_config(&mut self) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let primary = Self::portable_config_path();
            if self.bootstrap_portable_config_at(&primary).is_err()
                && let Ok(cwd) = std::env::current_dir()
            {
                let fallback = cwd.join("FireCraft.config");
                if fallback != primary {
                    let _ = self.bootstrap_portable_config_at(&fallback);
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                if let Ok(Some(raw)) = storage.get_item("FireCraft.config") {
                    let _ = self.import_preferences_json(&raw);
                } else {
                    let json = self.export_preferences_json();
                    let _ = storage.set_item("FireCraft.config", &json);
                }
            }
        }
    }

    /// Writes the current preferences JSON to `FireCraft.config`.
    pub fn save_portable_config(&mut self) -> Result<String, String> {
        let json = self.export_preferences_json();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = Self::portable_config_path();
            match std::fs::write(&path, &json) {
                Ok(()) => Ok(path.display().to_string()),
                Err(primary_err) => {
                    if let Ok(cwd) = std::env::current_dir() {
                        let fallback = cwd.join("FireCraft.config");
                        if std::fs::write(&fallback, &json).is_ok() {
                            return Ok(fallback.display().to_string());
                        }
                    }
                    Err(format!("Failed to write {}: {primary_err}", path.display()))
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let storage = web_sys::window()
                .and_then(|w| w.local_storage().ok().flatten())
                .ok_or_else(|| "Browser localStorage unavailable".to_string())?;
            storage
                .set_item("FireCraft.config", &json)
                .map_err(|_| "Failed to save FireCraft.config in localStorage".to_string())?;
            Ok("localStorage://FireCraft.config".to_string())
        }
    }

    /// Deletes `FireCraft.config`, resets preferences to defaults, and regenerates a clean config.
    pub fn delete_and_reset_portable_config(&mut self) -> Result<String, String> {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = Self::portable_config_path();
            if path.exists() {
                let _ = std::fs::remove_file(&path);
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(storage) = web_sys::window().and_then(|w| w.local_storage().ok().flatten())
            {
                let _ = storage.remove_item("FireCraft.config");
            }
        }
        self.reset_preferences_defaults();
        self.save_portable_config()
    }

    pub fn open_image_preview_dialog(&mut self) {
        self.preview_draft_format = self.doc().optimize.format.clone();
        self.preview_draft_quality = self.doc().optimize.quality;
        self.preview_draft_scale = 100.0;
        self.show_image_preview_dialog = true;
    }

    pub fn open_shortcuts_dialog(&mut self) {
        self.shortcuts_filter.clear();
        self.show_shortcuts_dialog = true;
    }

    /// Resize the canvas keeping the chosen anchor point fixed (the
    /// Canvas Size anchor). Objects translate by the residual so the anchor
    /// point stays exactly in place; a zero anchor preserves top-left placement.
    pub fn resize_canvas_anchored(
        &mut self,
        width: f32,
        height: f32,
        anchor: constants::CanvasAnchor,
    ) {
        self.push_undo("Canvas Size");
        let page = self.doc_mut().page_mut();
        let delta_w = width - page.width;
        let delta_h = height - page.height;
        let tx = delta_w * anchor.fx;
        let ty = delta_h * anchor.fy;
        if tx.abs() > 0.001 || ty.abs() > 0.001 {
            let offset = Vec2::new(tx, ty);
            for layer in &mut page.layers {
                for obj in &mut layer.objects {
                    obj.translate(offset);
                }
            }
            page.sync_state();
        }
        self.doc_mut().width = width;
        self.doc_mut().height = height;
        let page = self.doc_mut().page_mut();
        page.width = width;
        page.height = height;
        self.status = format!("Canvas resized to {width:.0} × {height:.0} px");
    }

    pub fn preview_in_browser(&mut self) {
        let html = crate::formats::export_html_with_options(self.doc(), &self.html_setup);
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::env::temp_dir()
                .join(format!("firecraft_preview{}", self.html_setup.extension));
            match std::fs::write(&path, html) {
                Ok(()) => {
                    open_in_default_app(&path);
                    self.status = format!("Opened browser preview: {}", path.display());
                }
                Err(e) => {
                    self.status = format!("Preview failed: {e}");
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            let filename = format!("firecraft_preview{}", self.html_setup.extension);
            match crate::open_browser_html_preview(&html, &filename) {
                Ok(true) => {
                    self.status = "Opened HTML preview in a new browser tab".to_string();
                }
                Ok(false) => {
                    self.status =
                        format!("Popup blocked — downloaded {filename} for browser preview");
                }
                Err(e) => {
                    self.status = format!("Preview failed: {e}");
                }
            }
        }
    }

    pub fn open_print_dialog(&mut self) {
        self.refresh_installed_printers();
        self.show_print_dialog = true;
    }

    pub fn refresh_installed_printers(&mut self) {
        #[cfg_attr(target_arch = "wasm32", allow(unused_mut))]
        let mut list = vec![
            "System Default Printer".to_string(),
            "Save as PDF".to_string(),
        ];
        #[cfg(all(not(target_arch = "wasm32"), target_os = "windows"))]
        {
            if let Ok(out) = std::process::Command::new("powershell")
                .args([
                    "-NoProfile",
                    "-NonInteractive",
                    "-Command",
                    "Get-Printer | Select-Object -ExpandProperty Name",
                ])
                .output()
                && out.status.success()
            {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && !list.iter().any(|p| p == trimmed) {
                        list.push(trimmed.to_string());
                    }
                }
            }
        }
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "windows")))]
        {
            if let Ok(out) = std::process::Command::new("lpstat").arg("-e").output()
                && out.status.success()
            {
                for line in String::from_utf8_lossy(&out.stdout).lines() {
                    let trimmed = line.trim();
                    if !trimmed.is_empty() && !list.iter().any(|p| p == trimmed) {
                        list.push(trimmed.to_string());
                    }
                }
            }
        }
        self.installed_printers = list;
    }

    fn selected_print_pages(&self) -> Vec<usize> {
        let total = self.doc().pages.len().max(1);
        match self.print_config.page_range {
            PrintPageRange::All => (0..total).collect(),
            PrintPageRange::Current => vec![self.doc().current_page.min(total - 1)],
            PrintPageRange::Custom => {
                let mut indices = Vec::new();
                for part in self.print_config.custom_pages.split(',') {
                    let part = part.trim();
                    if part.is_empty() {
                        continue;
                    }
                    if let Some((a, b)) = part.split_once('-') {
                        if let (Ok(lo), Ok(hi)) =
                            (a.trim().parse::<usize>(), b.trim().parse::<usize>())
                        {
                            for p in lo.min(hi)..=lo.max(hi) {
                                if p >= 1 && p <= total && !indices.contains(&(p - 1)) {
                                    indices.push(p - 1);
                                }
                            }
                        }
                    } else if let Ok(p) = part.parse::<usize>()
                        && p >= 1
                        && p <= total
                        && !indices.contains(&(p - 1))
                    {
                        indices.push(p - 1);
                    }
                }
                if indices.is_empty() {
                    vec![self.doc().current_page.min(total - 1)]
                } else {
                    indices
                }
            }
        }
    }

    pub fn build_print_html(&self) -> String {
        let svg = crate::formats::export_svg(self.doc());
        let (sheet_w, sheet_h) = self.page_setup.effective_size_in();
        let (print_w, print_h) = self.page_setup.printable_size_in();
        let mt = self.page_setup.margin_top_in.clamp(0.0, 3.0);
        let mr = self.page_setup.margin_right_in.clamp(0.0, 3.0);
        let mb = self.page_setup.margin_bottom_in.clamp(0.0, 3.0);
        let ml = self.page_setup.margin_left_in.clamp(0.0, 3.0);
        let orient = if self.page_setup.landscape {
            "landscape"
        } else {
            "portrait"
        };
        let filter_css = match self.print_config.color_mode {
            PrintColorMode::Color => "",
            PrintColorMode::Grayscale => "filter: grayscale(100%);",
            PrintColorMode::BlackAndWhite => "filter: grayscale(100%) contrast(400%);",
        };
        let justify = if self.page_setup.center_horizontal {
            "center"
        } else {
            "flex-start"
        };
        let align = if self.page_setup.center_vertical {
            "center"
        } else {
            "flex-start"
        };
        let marks_css = if self.page_setup.crop_marks {
            "border: 1px dashed #666;"
        } else {
            ""
        };
        let color_bar_html = if self.page_setup.color_bars {
            "<div class=\"fc-color-bars\"><span style=\"background:#00a8e8\"></span><span style=\"background:#ec008c\"></span><span style=\"background:#fff200\"></span><span style=\"background:#111\"></span></div>"
        } else {
            ""
        };
        let reg_html = if self.page_setup.registration_marks {
            "<span class=\"fc-reg fc-reg-tl\">+</span><span class=\"fc-reg fc-reg-tr\">+</span><span class=\"fc-reg fc-reg-bl\">+</span><span class=\"fc-reg fc-reg-br\">+</span>"
        } else {
            ""
        };
        let bg_css = if self.page_setup.print_background {
            ""
        } else {
            "background: #fff !important;"
        };
        let pages = self.selected_print_pages();
        let copies = self.print_config.copies.clamp(1, 99);
        let mut body_sheets = String::new();
        for _copy in 0..copies {
            for &pi in &pages {
                let page_name = self
                    .doc()
                    .pages
                    .get(pi)
                    .map(|pg| pg.name.as_str())
                    .unwrap_or("Page");
                if self.print_config.tile_enabled {
                    let cols = self.print_config.tile_cols.clamp(1, 12);
                    let rows = self.print_config.tile_rows.clamp(1, 12);
                    let overlap = self.print_config.tile_overlap_in.clamp(0.0, 1.0);
                    let tile_scale = format!(
                        "width: {:.3}in; height: {:.3}in;",
                        print_w * cols as f32 - overlap * cols.saturating_sub(1) as f32,
                        print_h * rows as f32 - overlap * rows.saturating_sub(1) as f32,
                    );
                    for r in 0..rows {
                        for c in 0..cols {
                            let ox = c as f32 * (print_w - overlap);
                            let oy = r as f32 * (print_h - overlap);
                            let label = if self.print_config.tile_labels {
                                format!(
                                    "<div class=\"fc-tile-label\">{} — Tile R{}C{} ({}/{})</div>",
                                    self.doc().name,
                                    r + 1,
                                    c + 1,
                                    r * cols + c + 1,
                                    rows * cols
                                )
                            } else {
                                String::new()
                            };
                            let cut_css = if self.print_config.tile_cut_marks {
                                "outline: 1px dashed #888;"
                            } else {
                                ""
                            };
                            body_sheets.push_str(&format!(
                                "<section class=\"fc-sheet\" style=\"justify-content:flex-start;align-items:flex-start;{cut_css}\">{reg_html}{color_bar_html}<div class=\"fc-tile-clip\" style=\"width:{print_w:.3}in;height:{print_h:.3}in;overflow:hidden;position:relative;\"><div style=\"position:absolute;left:-{ox:.3}in;top:-{oy:.3}in;{tile_scale}{filter_css}\">{svg}</div></div>{label}</section>\n"
                            ));
                        }
                    }
                } else {
                    let scale_css = if self.page_setup.fit_to_page {
                        "max-width: 100%; max-height: 100%; width: auto; height: auto;".to_string()
                    } else {
                        let s = (self.page_setup.scale_pct / 100.0).clamp(0.1, 4.0);
                        format!("transform: scale({s:.3}); transform-origin: top left;")
                    };
                    let info = if self.page_setup.page_info_label {
                        format!(
                            "<div class=\"fc-tile-label\">{} — {} ({})</div>",
                            self.doc().name,
                            page_name,
                            self.page_setup.paper.label()
                        )
                    } else {
                        String::new()
                    };
                    body_sheets.push_str(&format!(
                        "<section class=\"fc-sheet\" style=\"justify-content:{justify};align-items:{align};{marks_css}\">{reg_html}{color_bar_html}<div class=\"fc-art\" style=\"{scale_css}{filter_css}{bg_css}\">{svg}</div>{info}</section>\n"
                    ));
                }
            }
        }
        let duplex_note = self.print_config.duplex.label();
        let quality_note = self.print_config.quality.label();
        let printer_note = &self.print_config.printer_name;
        format!(
            "<!DOCTYPE html>\n<html>\n<head>\n  <meta charset=\"utf-8\">\n  <title>Print — {}</title>\n  <style>\n    @page {{ size: {sheet_w:.3}in {sheet_h:.3}in; margin: {mt:.3}in {mr:.3}in {mb:.3}in {ml:.3}in; }}\n    * {{ box-sizing: border-box; }}\n    body {{ margin: 0; background: #e6e7ea; font-family: system-ui, sans-serif; }}\n    .fc-toolbar {{ position: sticky; top: 0; z-index: 10; display: flex; gap: 12px; align-items: center; justify-content: space-between; padding: 10px 16px; background: #1c1f24; color: #f2f3f5; font-size: 13px; }}\n    .fc-toolbar button {{ background: #f28c28; color: #111; border: 0; border-radius: 5px; padding: 6px 14px; font-weight: 700; cursor: pointer; }}\n    .fc-sheet {{ position: relative; display: flex; flex-direction: column; width: {print_w:.3}in; min-height: {print_h:.3}in; margin: 18px auto; background: #fff; box-shadow: 0 6px 24px rgba(0,0,0,0.2); page-break-after: always; overflow: hidden; }}\n    .fc-art svg, .fc-tile-clip svg {{ display: block; width: 100%; height: 100%; }}\n    .fc-tile-label {{ position: absolute; bottom: 4px; right: 6px; font-size: 9px; color: #444; background: rgba(255,255,255,0.85); padding: 1px 4px; border-radius: 2px; }}\n    .fc-color-bars {{ position: absolute; top: 4px; left: 6px; display: flex; gap: 2px; z-index: 3; }}\n    .fc-color-bars span {{ width: 10px; height: 6px; display: inline-block; }}\n    .fc-reg {{ position: absolute; font-size: 11px; color: #333; line-height: 1; z-index: 3; }}\n    .fc-reg-tl {{ top: 2px; left: 2px; }} .fc-reg-tr {{ top: 2px; right: 2px; }} .fc-reg-bl {{ bottom: 2px; left: 2px; }} .fc-reg-br {{ bottom: 2px; right: 2px; }}\n    @media print {{ body {{ background: #fff; }} .fc-toolbar {{ display: none !important; }} .fc-sheet {{ margin: 0; box-shadow: none; }} }}\n  </style>\n</head>\n<body>\n  <div class=\"fc-toolbar\"><span><strong>{}</strong> · {} ({orient}) · {printer_note} · {duplex_note} · {quality_note} · {copies} copy/copies</span><button onclick=\"window.print()\">Print Now</button></div>\n  {body_sheets}\n</body>\n</html>\n",
            self.doc().name,
            self.doc().name,
            self.page_setup.paper.label()
        )
    }

    pub fn print_document(&mut self) {
        let html = self.build_print_html();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let path = std::env::temp_dir().join("firecraft_print.html");
            match std::fs::write(&path, html) {
                Ok(()) => {
                    open_in_default_app(&path);
                    self.status = format!(
                        "Sent {} to print preview ({})",
                        self.doc().name,
                        self.page_setup.paper.label()
                    );
                }
                Err(e) => {
                    self.status = format!("Print setup failed: {e}");
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            match crate::print_browser_html(&html) {
                Ok(()) => {
                    self.status = format!(
                        "Opened print dialog for {} ({})",
                        self.doc().name,
                        self.page_setup.paper.label()
                    );
                }
                Err(_) => match crate::open_browser_html_preview(&html, "firecraft_print.html") {
                    Ok(_) => {
                        self.status = format!(
                            "Opened print preview for {} ({})",
                            self.doc().name,
                            self.page_setup.paper.label()
                        );
                    }
                    Err(e) => {
                        self.status = format!("Print setup failed: {e}");
                    }
                },
            }
        }
    }

    pub fn save_all_documents(&mut self) {
        let mut saved = 0usize;
        let mut failures: Vec<String> = Vec::new();
        let mut first_untitled: Option<usize> = None;
        for idx in 0..self.sessions.len() {
            if !self.sessions[idx].doc.dirty {
                continue;
            }
            if let Some(path) = self.sessions[idx].doc.file_path.clone() {
                match self.file_io.save(&self.sessions[idx].doc, &path) {
                    Ok(()) => {
                        self.sessions[idx].doc.dirty = false;
                        if idx == self.active_session {
                            self.doc_mut().dirty = false;
                        }
                        saved += 1;
                    }
                    Err(error) => failures.push(format!("{}: {error}", path.display())),
                }
            } else if first_untitled.is_none() {
                first_untitled = Some(idx);
            }
        }
        if let Some(idx) = first_untitled {
            self.switch_document_tab(idx);
            self.begin_file_dialog(FileMode::Save);
        }
        let clean_count = self.sessions.iter().filter(|s| !s.is_dirty()).count();
        self.status = if failures.is_empty() {
            format!(
                "Saved {saved} document(s) ({clean_count}/{} open tabs clean)",
                self.sessions.len()
            )
        } else {
            format!(
                "Saved {saved}; {} failed: {} ({clean_count}/{} open tabs clean)",
                failures.len(),
                failures.join("; "),
                self.sessions.len()
            )
        };
    }

    pub fn fit_canvas_to_contents(&mut self) {
        let mut min_pt = Vec2::splat(f32::MAX);
        let mut max_pt = Vec2::splat(f32::MIN);
        let mut found = false;
        for layer in &self.doc().page().layers {
            if !layer.visible {
                continue;
            }
            for obj in &layer.objects {
                if let Some((lo, hi)) = obj.bounds() {
                    min_pt = min_pt.min(lo);
                    max_pt = max_pt.max(hi);
                    found = true;
                }
            }
        }
        if !found {
            self.status = "No objects on canvas to fit".to_string();
            return;
        }
        self.push_undo("Fit Canvas");
        let offset = -min_pt;
        let new_w = (max_pt.x - min_pt.x).max(16.0);
        let new_h = (max_pt.y - min_pt.y).max(16.0);
        let page = self.doc_mut().page_mut();
        for layer in &mut page.layers {
            for obj in &mut layer.objects {
                obj.translate(offset);
            }
        }
        page.width = new_w;
        page.height = new_h;
        page.sync_state();
        self.doc_mut().width = new_w;
        self.doc_mut().height = new_h;
        // Reframe the view to the fitted canvas so the result is visible immediately.
        self.pending_fit = true;
        self.status = format!("Fit canvas to {new_w:.0} × {new_h:.0} px");
    }

    pub fn crop_canvas_to_rect(&mut self, lo: Vec2, hi: Vec2) {
        self.push_undo("Crop Canvas");
        let offset = -lo;
        let new_w = (hi.x - lo.x).max(16.0);
        let new_h = (hi.y - lo.y).max(16.0);
        let page = self.doc_mut().page_mut();
        for layer in &mut page.layers {
            for obj in &mut layer.objects {
                obj.translate(offset);
            }
        }
        page.width = new_w;
        page.height = new_h;
        page.sync_state();
        self.doc_mut().width = new_w;
        self.doc_mut().height = new_h;
        self.set_tool(Tool::Select);
        self.status = format!("Cropped canvas to {new_w:.0} × {new_h:.0} px");
    }

    pub fn rotate_canvas_90(&mut self) {
        self.rotate_canvas_quarter(true);
    }

    pub fn rotate_canvas_ccw_90(&mut self) {
        self.rotate_canvas_quarter(false);
    }

    /// Rotates every object on the page around the canvas centre and swaps the
    /// page dimensions, as one undoable step.
    fn rotate_canvas_quarter(&mut self, clockwise: bool) {
        let (w, h) = (self.doc().page().width, self.doc().page().height);
        let centre = Vec2::new(w, h) * 0.5;
        self.push_undo(if clockwise {
            "Rotate Canvas 90° CW"
        } else {
            "Rotate Canvas 90° CCW"
        });
        for layer in self.doc_mut().page_mut().layers.iter_mut() {
            for obj in layer.objects.iter_mut() {
                Self::rotate_obj_quarter(obj, centre, clockwise);
            }
        }
        self.doc_mut().page_mut().width = h;
        self.doc_mut().page_mut().height = w;
        self.doc_mut().width = h;
        self.doc_mut().height = w;
        self.textures.clear();
        self.status = if clockwise {
            "Rotated canvas 90° CW"
        } else {
            "Rotated canvas 90° CCW"
        }
        .to_string();
    }

    pub fn rotate_canvas_180(&mut self) {
        let (w, h) = (self.doc().page().width, self.doc().page().height);
        let centre = Vec2::new(w, h) * 0.5;
        self.push_undo("Rotate Canvas 180°");
        for layer in self.doc_mut().page_mut().layers.iter_mut() {
            for obj in layer.objects.iter_mut() {
                Self::rotate_obj_quarter(obj, centre, true);
                Self::rotate_obj_quarter(obj, centre, true);
            }
        }
        self.textures.clear();
        self.status = "Rotated canvas 180°".to_string();
    }

    pub fn estimated_export_kb(&self) -> usize {
        // Preview estimate for the optimize panel: keyed off the Optimize dialog's format key.
        self.estimated_kb_for(
            self.doc().optimize.format.as_str(),
            self.doc().optimize.quality,
        )
    }

    /// Estimate for the export dialog, keyed off the file format chosen there so the
    /// displayed size matches the format the user is about to save.
    pub fn estimated_export_kb_for(&self, format: crate::formats::Format, quality: u8) -> usize {
        let key = match format {
            crate::formats::Format::Png => "PNG32",
            crate::formats::Format::Jpeg => "JPEG - Better Quality",
            crate::formats::Format::Gif | crate::formats::Format::Ico => "PNG8",
            crate::formats::Format::WebP => "JPEG - Smaller File",
            crate::formats::Format::Bmp | crate::formats::Format::Tiff => "PNG32",
            crate::formats::Format::Svg | crate::formats::Format::Html => "SVG Vector",
            crate::formats::Format::Mp4
            | crate::formats::Format::Webm
            | crate::formats::Format::Avif
            | crate::formats::Format::Heic
            | crate::formats::Format::Psd
            | crate::formats::Format::Ai => "PNG32",
        };
        self.estimated_kb_for(key, quality)
    }

    fn estimated_kb_for(&self, format_key: &str, quality: u8) -> usize {
        // Rough sizing heuristic; scale each page dimension by the export scale.
        let scale = self.file_dialog_export_scale as f32 / 100.0;
        let (w, h) = (
            self.doc().page().width * scale,
            self.doc().page().height * scale,
        );
        let pixels = (w * h) as usize;
        let obj_factor = self.doc().total_objects_on_page().max(1) * 3;
        let base = match format_key {
            "PNG32" => pixels / 3200 + obj_factor,
            "PNG24" => pixels / 4000 + obj_factor,
            "PNG8" | "GIF WebSnap 128" => pixels / 7500 + obj_factor,
            "JPEG - Better Quality" => (pixels / 6000) * (quality as usize).max(10) / 80,
            "JPEG - Smaller File" => pixels / 11000,
            "SVG Vector" | "HTML5 + Images" => obj_factor.max(2),
            _ => pixels / 4500 + obj_factor,
        };
        base.max(2)
    }

    // ---- Pages, Layers, States, Symbols, Styles, Auto Shapes ---------------

    pub fn add_layer(&mut self) {
        self.push_undo("New Layer");
        let n = self.doc().page().layers.len() + 1;
        let layer = Layer::new(&format!("Layer {n}"));
        let page = self.doc_mut().page_mut();
        // Insert below the Web Layer if present
        let insert_idx = page
            .layers
            .iter()
            .position(|l| l.is_web_layer)
            .unwrap_or(page.layers.len());
        page.layers.insert(insert_idx, layer);
        page.sync_state();
        self.selected_layer = insert_idx;
        self.status = format!("Added Layer {n}");
    }

    pub fn add_sublayer(&mut self) {
        let parent = self.selected_layer;
        let parent_name = self
            .doc()
            .page()
            .layers
            .get(parent)
            .map(|l| l.name.clone())
            .unwrap_or_default();
        self.push_undo("New Sublayer");
        let n = self.doc().page().layers.len() + 1;
        let mut layer = Layer::new(&format!("Sublayer {n}"));
        layer.parent = Some(parent);
        // Appended at the end so existing layer indices (and parent links) stay valid.
        self.doc_mut().page_mut().layers.push(layer);
        let idx = self.doc().page().layers.len() - 1;
        self.doc_mut().page_mut().sync_state();
        self.selected_layer = idx;
        self.clear_selection();
        self.doc_mut().dirty = true;
        self.status = format!("Added sublayer under {parent_name}");
    }

    /// Duplicates a page and selects the copy.
    pub fn duplicate_page(&mut self, index: usize) {
        if index >= self.doc().pages.len() {
            return;
        }
        self.push_undo_all_pages("Duplicate Page");
        let page = self.doc().pages[index].clone();
        let mut copy = page.clone();
        copy.name = format!("{} copy", page.name);
        self.doc_mut().pages.insert(index + 1, copy);
        self.doc_mut().current_page = index + 1;
        self.status = format!("Duplicated page {}", index + 1);
    }

    /// Deletes a page unless it is the last one, then selects the nearest.
    pub fn delete_page(&mut self, index: usize) {
        let count = self.doc().pages.len();
        if count <= 1 || index >= count {
            self.status = "Cannot delete the last page".to_string();
            return;
        }
        self.push_undo_all_pages("Delete Page");
        self.doc_mut().pages.remove(index);
        let remaining = self.doc().pages.len();
        self.doc_mut().current_page = index.min(remaining - 1);
        self.status = format!("Deleted page {}", index + 1);
    }

    pub fn add_page(&mut self) {
        self.push_undo_all_pages("New Page");
        let (w, h) = (self.doc().page().width, self.doc().page().height);
        let n = self.doc().pages.len() + 1;
        self.doc_mut()
            .pages
            .push(Page::new(&format!("Page {n}"), w, h));
        self.doc_mut().current_page = self.doc_mut().pages.len() - 1;
        self.clear_selection();
        self.selected_layer = 0;
        self.status = format!("Added Page {n}");
    }

    pub fn add_state(&mut self) {
        self.push_undo("New State");
        let page = self.doc_mut().page_mut();
        page.sync_state();
        let n = page.states.len() + 1;
        let st = AnimationState::new(&format!("State {n}"));
        page.states.push(st);
        let last = page.states.len() - 1;
        page.select_state(last);
        self.clear_selection();
        self.status = format!("Added Animation State {n}");
    }

    pub fn create_template_document(&mut self, title: &str, w: f32, h: f32) {
        if self.sessions.len() == 1 && crate::persistence::is_untouched_blank_doc(self.doc()) {
            // Replace the single untouched blank tab in place so template
            // load does not leave a stray blank tab behind.
            let session = &mut self.sessions[self.active_session];
            session.doc = Document::new(w, h);
            session.undo.clear();
            session.redo.clear();
            session.revision = 0;
            session.saved_revision = 0;
            self.doc_mut().name = format!("{}.fw.png", title.replace(' ', "_"));
            self.load_demo_showcase();
        } else {
            self.new_document(w, h);
            self.doc_mut().name = format!("{}.fw.png", title.replace(' ', "_"));
            self.load_demo_showcase();
        }
        self.status = format!("Created document from template: {title}");
    }

    /// Load the showcase without replacing real work: reuse the active document
    /// only when it is a single untouched blank tab, otherwise open a new tab.
    pub fn load_demo_showcase_preserving_work(&mut self) {
        if !(self.sessions.len() == 1 && crate::persistence::is_untouched_blank_doc(self.doc())) {
            let (w, h) = (self.doc().page().width, self.doc().page().height);
            self.new_document_tab(w, h);
        }
        self.load_demo_showcase();
    }

    /// Start a blank 1080p canvas without replacing real work: reuse the active
    /// document only when it is a single untouched blank tab.
    pub fn start_blank_canvas_preserving_work(&mut self, width: f32, height: f32) {
        if !(self.sessions.len() == 1 && crate::persistence::is_untouched_blank_doc(self.doc())) {
            self.new_document_tab(width, height);
        }
    }

    /// Populate the active page with a rich vector + live-effect + web slice showcase.
    pub fn load_demo_showcase(&mut self) {
        self.push_undo("Load Demo Showcase");
        let (w, h) = (self.doc().page().width, self.doc().page().height);
        for obj in demo::showcase(w, h) {
            self.push_object(obj);
        }
        self.selected_layer = 0;
        self.select_single(None);
        self.pending_fit = true;
        self.status = "Loaded FireCraft 1920×1080 Brand & Feature Showcase".to_string();
    }

    // ---- File Browser & I/O ------------------------------------------------

    pub fn begin_file_dialog(&mut self, mode: FileMode) {
        self.file_mode = mode;
        self.file_dialog_export_quality = self.doc().optimize.quality;
        self.file_dialog_export_transparent_bg = self.doc().page().transparent_bg;
        self.file_dialog_export_scale = 100;
        // Windows File > Open / Import / Save use the native shell dialogs
        // (float outside the app bounding box, network/UNC paths, places bar,
        // recent folders, overwrite prompt). Never run a modal OS dialog under
        // `cargo test`: it would block the suite.
        #[cfg(all(windows, not(test)))]
        match mode {
            FileMode::Open | FileMode::Import => {
                let title = if mode == FileMode::Open {
                    "Open Document"
                } else {
                    "Import Image or Vector"
                };
                match crate::shell_windows::open_file_dialog(title) {
                    Ok(Some(path)) => {
                        let res = if mode == FileMode::Open {
                            self.open_path(&path)
                        } else {
                            self.import_path(&path)
                        };
                        if let Err(error) = res {
                            self.status = error;
                        }
                        return;
                    }
                    Ok(None) => return,
                    Err(error) => {
                        self.status = format!("{error} - using the built-in file browser");
                    }
                }
            }
            FileMode::Save => {
                let default_name = self
                    .current_path
                    .as_ref()
                    .and_then(|p| p.file_name())
                    .map(|n| n.to_string_lossy().to_string())
                    .unwrap_or_else(|| format!("{}.fw.png", self.doc().name));
                match crate::shell_windows::save_file_dialog("Save Document As", &default_name) {
                    Ok(Some(path)) => {
                        if let Err(error) = self.save_to(&path) {
                            self.status = error;
                        }
                        return;
                    }
                    Ok(None) => return,
                    Err(error) => {
                        self.status = format!("{error} - using the built-in file browser");
                    }
                }
            }
            FileMode::Export => {}
        }
        #[cfg(target_arch = "wasm32")]
        if matches!(mode, FileMode::Open | FileMode::Import) {
            self.show_file_dialog = false;
            let label = if mode == FileMode::Open {
                "open"
            } else {
                "import"
            };
            self.status = format!("Choose a file to {label}");
            if let Err(error) = crate::open_browser_file_picker(mode) {
                if mode == FileMode::Import && self.preview_reference_pending {
                    self.preview_reference_pending = false;
                }
                self.status = format!("Could not open the browser file picker: {error}");
            }
            return;
        }
        self.file_dialog_name = match mode {
            FileMode::Open | FileMode::Import => String::new(),
            FileMode::Save => self
                .current_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| {
                    let s = n.to_string_lossy();
                    if s.to_ascii_lowercase().ends_with(".fw.png") {
                        s.to_string()
                    } else {
                        let stem = std::path::Path::new(s.as_ref())
                            .file_stem()
                            .and_then(|st| st.to_str())
                            .filter(|st| !st.is_empty())
                            .unwrap_or("untitled");
                        format!("{stem}.fw.png")
                    }
                })
                .unwrap_or_else(|| self.doc().name.clone()),
            FileMode::Export => self
                .current_path
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "export.png".to_string()),
        };
        let dir = self
            .current_path
            .as_ref()
            .and_then(|p| p.parent())
            .map(|p| p.to_path_buf())
            .unwrap_or_else(|| self.file_dialog_dir.clone());
        self.set_file_dialog_dir(dir);
        self.file_dialog_needs_position = true;
        self.show_file_dialog = true;
    }

    pub fn set_file_dialog_dir(&mut self, dir: PathBuf) {
        self.file_dialog_dir = dir.clone();
        self.file_dialog_address = dir.display().to_string();
        let mut entries: Vec<PathBuf> = std::fs::read_dir(&dir)
            .map(|rd| {
                rd.filter_map(|e| e.ok())
                    .map(|e| e.path())
                    .filter(|p| p.is_dir() || !p.to_string_lossy().ends_with(".exe"))
                    .collect()
            })
            .unwrap_or_default();
        entries.sort_by_key(|p| (!p.is_dir(), p.to_string_lossy().to_lowercase()));
        self.file_dialog_entries = entries;
    }

    /// Handle one validated host-initiated request. Every request type replies with a
    /// correlated `requestId`; outcomes are also queued as typed notifications the shell
    /// uses for restore (`opened`), autosave (`applied`), and save dialogs (`png`/`document`).
    #[cfg(any(target_arch = "wasm32", test))]
    pub fn handle_host_request(
        &mut self,
        request: &crate::host_client::HostRequest,
    ) -> crate::host_client::HostReply {
        use crate::host_client::{HostNotification, HostReply, HostRequestType};
        let request_id = request.request_id.as_deref();
        match request.message_type {
            HostRequestType::Ping => {
                crate::queue_host_notification(HostNotification::ready());
                HostReply::ok(request_id)
            }
            HostRequestType::OpenDocument => {
                let Some(bytes) = request.document_bytes.as_ref() else {
                    let error = "openDocument requires bytes";
                    crate::queue_host_notification(HostNotification::opened(false, Some(error)));
                    return HostReply::error(request_id, error);
                };
                match self.open_browser_file(FileMode::Open, "document.fw.png", bytes) {
                    Ok(()) => {
                        crate::queue_host_notification(HostNotification::opened(true, None));
                        HostReply::ok(request_id)
                    }
                    Err(error) => {
                        crate::queue_host_notification(HostNotification::opened(
                            false,
                            Some(&error),
                        ));
                        HostReply::error(request_id, error)
                    }
                }
            }
            HostRequestType::Apply => self.apply_host_request(request),
            HostRequestType::ExportPng => {
                match crate::formats::save_bytes(
                    self.doc(),
                    std::path::Path::new("firecraft-export.png"),
                ) {
                    Ok(bytes) => {
                        crate::queue_host_notification(HostNotification::png(bytes.clone()));
                        HostReply::ok_bytes(request_id, bytes)
                    }
                    Err(error) => HostReply::error(request_id, error),
                }
            }
            HostRequestType::ExportDocument => {
                match crate::formats::save_bytes(
                    self.doc(),
                    std::path::Path::new("firecraft-document.fw.png"),
                ) {
                    Ok(bytes) => {
                        crate::queue_host_notification(HostNotification::document(bytes.clone()));
                        HostReply::ok_bytes(request_id, bytes)
                    }
                    Err(error) => HostReply::error(request_id, error),
                }
            }
        }
    }

    /// Apply a host-requested command and reply. `object.createPath` is the payload-aware
    /// bridge command the WebOS probe drives; any other catalog command runs through the
    /// canonical registry (same commands the CLI/MCP/palette use) and ignores the payload.
    #[cfg(any(target_arch = "wasm32", test))]
    pub(crate) fn apply_host_request(
        &mut self,
        request: &crate::host_client::HostRequest,
    ) -> crate::host_client::HostReply {
        use crate::host_client::{HostNotification, HostReply};
        let request_id = request.request_id.as_deref();
        let name = request.apply_name.as_deref().unwrap_or("");
        let outcome: std::result::Result<String, String> = if name == "object.createPath" {
            match request.apply_payload.as_ref() {
                Some(payload) => self.create_path_from_payload(payload),
                None => Err("object.createPath requires a payload".to_string()),
            }
        } else {
            crate::commands::CommandRegistry::execute(self, name).map_err(|e| e.to_string())
        };
        match outcome {
            Ok(_message) => {
                crate::queue_host_notification(HostNotification::applied(true, None));
                HostReply::ok(request_id)
            }
            Err(error) => {
                crate::queue_host_notification(HostNotification::applied(false, Some(&error)));
                HostReply::error(request_id, error)
            }
        }
    }

    /// Create an object from the WebOS `object.createPath` payload.
    ///
    /// Recognized fields: `kind` (`"rect"` | `"ellipse"`), `x`, `y`, `width`, `height`,
    /// optional `corner_radius` (rect only), `page` (0-based index) and `layer`
    /// (0-based index). `cell` is accepted for legacy forward compatibility and ignored.
    #[cfg(any(target_arch = "wasm32", test))]
    fn create_path_from_payload(&mut self, payload: &serde_json::Value) -> Result<String, String> {
        #[derive(serde::Deserialize)]
        #[serde(deny_unknown_fields)]
        struct PathCommandPayload {
            kind: String,
            x: f32,
            y: f32,
            width: f32,
            height: f32,
            #[serde(default)]
            corner_radius: f32,
            #[serde(default)]
            page: Option<usize>,
            #[serde(default)]
            layer: Option<usize>,
            #[serde(default)]
            cell: Option<usize>, // legacy WebOS field; accepted, ignored
        }

        let payload: PathCommandPayload = serde_json::from_value(payload.clone())
            .map_err(|e| format!("object.createPath: invalid payload: {e}"))?;
        let _cell = payload.cell; // legacy field, accepted for forward compatibility and ignored

        if !payload.x.is_finite() || !payload.y.is_finite() {
            return Err("object.createPath: x and y must be finite".to_string());
        }
        if !payload.width.is_finite()
            || !payload.height.is_finite()
            || payload.width <= 0.0
            || payload.height <= 0.0
        {
            return Err(
                "object.createPath: width and height must be finite and positive".to_string(),
            );
        }
        if let Some(page) = payload.page {
            if page >= self.doc().pages.len() {
                return Err(format!(
                    "object.createPath: page {page} out of range (0..{})",
                    self.doc().pages.len()
                ));
            }
            self.doc_mut().current_page = page;
        }
        let layer_count = self.doc().page().layers.len();
        if let Some(layer) = payload.layer {
            if layer >= layer_count {
                return Err(format!(
                    "object.createPath: layer {layer} out of range (0..{layer_count})"
                ));
            }
            self.selected_layer = layer;
        }

        let lo = egui::Vec2::new(payload.x, payload.y);
        let hi = egui::Vec2::new(payload.x + payload.width, payload.y + payload.height);
        let kind = match payload.kind.as_str() {
            "rect" => Shape::Rect {
                min: lo,
                max: hi,
                corner_radius: payload.corner_radius.max(0.0),
                filled: true,
            },
            "ellipse" => Shape::Ellipse {
                center: (lo + hi) / 2.0,
                radius: (hi - lo) / 2.0,
                filled: true,
            },
            other => {
                return Err(format!(
                    "object.createPath: unsupported kind '{other}' (expected 'rect' or 'ellipse')"
                ));
            }
        };
        let obj = Obj::new(kind, Some(self.fill), None);
        self.push_undo("Create host path");
        self.push_object(obj);
        Ok("created object".to_string())
    }

    /// Decodes an image and installs it as the canvas preview reference.
    pub fn set_preview_reference(&mut self, bytes: &[u8]) -> Result<(), String> {
        let img = image::load_from_memory(bytes)
            .map_err(|e| format!("Could not decode reference image: {e}"))?;
        let rgba = img.to_rgba8();
        let (w, h) = (rgba.width().max(1) as usize, rgba.height().max(1) as usize);
        let raw = rgba.into_raw();
        let pixels: Vec<Color32> = raw
            .chunks(4)
            .map(|c| Color32::from_rgba_unmultiplied(c[0], c[1], c[2], c[3]))
            .collect();
        let image = egui::ColorImage::new([w, h], pixels);
        self.preview_reference_tex = Some(self.ctx.load_texture(
            "firecraft-preview-reference",
            image,
            egui::TextureOptions::LINEAR,
        ));
        self.preview_reference = Some((raw, w as u32, h as u32));
        self.preview_overlay_mode = PreviewOverlayMode::Reference;
        self.status = format!("Preview reference set ({w}×{h})");
        Ok(())
    }

    pub fn commit_file_dialog(&mut self) {
        if self.file_dialog_name.trim().is_empty() {
            self.status = "No file name given".to_string();
            return;
        }
        let path = self.file_dialog_dir.join(self.file_dialog_name.trim());
        // The browser build delivers picked bytes through `open_browser_file`, which
        // intercepts the pending reference there; only the native path reads from disk.
        #[cfg(not(target_arch = "wasm32"))]
        if self.shapes_import_pending && self.file_mode == FileMode::Import {
            self.shapes_import_pending = false;
            self.show_file_dialog = false;
            match std::fs::read(&path) {
                Ok(bytes) => {
                    let name = path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .unwrap_or("shape.svg");
                    if let Err(err) = self.import_shapes_from_bytes(name, &bytes) {
                        self.status = err;
                    }
                }
                Err(err) => self.status = format!("Could not read {}: {err}", path.display()),
            }
            return;
        }
        #[cfg(not(target_arch = "wasm32"))]
        if self.preview_reference_pending && self.file_mode == FileMode::Import {
            self.preview_reference_pending = false;
            self.show_file_dialog = false;
            match std::fs::read(&path) {
                Ok(bytes) => {
                    if let Err(err) = self.set_preview_reference(&bytes) {
                        self.status = err;
                    }
                }
                Err(err) => self.status = format!("Could not read {}: {err}", path.display()),
            }
            return;
        }
        let export_quality = self.file_dialog_export_quality;
        let export_transparent_bg = self.file_dialog_export_transparent_bg;
        let export_scale = self.file_dialog_export_scale;
        let result = match self.file_mode {
            #[cfg(target_arch = "wasm32")]
            FileMode::Open | FileMode::Import => {
                Err("Choose a file from the browser file picker".to_string())
            }
            #[cfg(target_arch = "wasm32")]
            FileMode::Save => self.save_browser_file(&path, true),
            #[cfg(target_arch = "wasm32")]
            FileMode::Export => self.export_browser_file_with_options(
                &path,
                export_quality,
                export_transparent_bg,
                export_scale,
            ),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Open => self
                .run_file_intent(FileIntent::Open(path.clone()))
                .result(),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Save => self
                .run_file_intent(FileIntent::SaveAs(path.clone()))
                .result(),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Import => self.import_path(&path),
            #[cfg(not(target_arch = "wasm32"))]
            FileMode::Export => self.export_to_with_options(
                &path,
                export_quality,
                export_transparent_bg,
                export_scale,
            ),
        };
        if result.is_ok() {
            self.show_file_dialog = false;
            if let Some(idx) = self.pending_close_after_save.take() {
                self.close_document_tab(idx);
                self.continue_pending_tab_closes();
            }
            if self.pending_quit_after_save {
                self.pending_quit_after_save = false;
                self.quit_save_error = None;
                match self.save_all_and_quit_step() {
                    Ok(true) => {}
                    Ok(false) => self.ctx.send_viewport_cmd(egui::ViewportCommand::Close),
                    Err(err) => {
                        self.quit_save_error = Some(err);
                        self.show_quit_confirm = true;
                    }
                }
            }
        }
    }

    pub fn handle_dropped_files(&mut self, ctx: &egui::Context) {
        let (hovered, dropped, shift, primary_down) = ctx.input(|i| {
            (
                i.raw.hovered_files.clone(),
                i.raw.dropped_files.clone(),
                i.modifiers.shift,
                i.pointer.primary_down(),
            )
        });
        if !hovered.is_empty() && self.drag.is_none() && !primary_down {
            let screen = ctx.content_rect();
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::from(egui::ViewportId::from_hash_of("firecraft_drop_overlay")),
            ));
            p.rect_filled(screen, 0.0, self.palette.selection.gamma_multiply(0.10));
            p.rect_stroke(
                screen.shrink(4.0),
                4.0,
                egui::Stroke::new(2.0, self.palette.accent),
                egui::StrokeKind::Inside,
            );
            let hint_r = egui::Rect::from_center_size(screen.center(), Vec2::new(340.0, 44.0));
            p.rect_filled(hint_r, 4.0, self.palette.panel.gamma_multiply(0.95));
            p.rect_stroke(
                hint_r,
                4.0,
                egui::Stroke::new(1.0, self.palette.accent),
                egui::StrokeKind::Middle,
            );
            p.text(
                hint_r.center(),
                egui::Align2::CENTER_CENTER,
                "Drop Image / SVG to Import onto Canvas (Shift: Open Tab)",
                egui::FontId::proportional(12.5),
                self.palette.text,
            );
        }
        if dropped.is_empty() {
            return;
        }
        for file in dropped {
            #[cfg(not(target_arch = "wasm32"))]
            {
                let path = file.path();
                if !path.as_os_str().is_empty() {
                    let is_fw = path
                        .file_name()
                        .and_then(|n| n.to_str())
                        .is_some_and(|n| n.to_ascii_lowercase().ends_with(".fw.png"));
                    let res = if shift || is_fw {
                        self.open_path(path)
                    } else {
                        self.import_path(path)
                    };
                    if res.is_ok() {
                        self.show_welcome = false;
                    }
                } else if let Ok(bytes) = file.bytes() {
                    let drop_name = file
                        .path()
                        .file_name()
                        .and_then(|n| n.to_str())
                        .map(str::to_string)
                        .unwrap_or_else(|| {
                            if crate::formats::looks_like_svg(&bytes) {
                                "Dropped.svg".to_string()
                            } else {
                                "Dropped.png".to_string()
                            }
                        });
                    if crate::formats::looks_like_svg(&bytes)
                        && let Ok(imported) =
                            crate::formats::open_bytes(std::path::Path::new(&drop_name), &bytes)
                    {
                        self.push_undo("Drop SVG");
                        let mut count = 0usize;
                        let mut last_idx = None;
                        for layer in imported.page().layers.clone() {
                            if layer.is_web_layer {
                                continue;
                            }
                            for object in layer.objects {
                                let idx = self.push_object(object);
                                last_idx = Some(idx);
                                count += 1;
                            }
                        }
                        self.select_single(last_idx);
                        self.textures.clear();
                        self.show_welcome = false;
                        self.status = format!("Imported dropped SVG ({count} object(s))");
                    } else if let Ok(img) = image::load_from_memory(&bytes) {
                        let rgba = img.to_rgba8();
                        let (w, h) = (rgba.width().max(1), rgba.height().max(1));
                        self.push_undo("Drop Image");
                        let mut obj = Obj::new(
                            Shape::Bitmap {
                                at: Vec2::new(40.0, 40.0),
                                size: Vec2::new(w as f32, h as f32),
                                pixels: rgba.into_raw().into(),
                                pixel_size: Vec2::new(w as f32, h as f32),
                            },
                            None,
                            None,
                        );
                        obj.name = "Bitmap".to_string();
                        let idx = self.push_object(obj);
                        self.select_single(Some(idx));
                        self.textures.clear();
                        self.show_welcome = false;
                        self.status = format!("Imported dropped image ({w}×{h})");
                    }
                }
            }

            #[cfg(target_arch = "wasm32")]
            {
                let path = file.path();
                let name = path
                    .file_name()
                    .and_then(|part| part.to_str())
                    .unwrap_or("Dropped image")
                    .to_string();
                let is_layered = name.to_ascii_lowercase().ends_with(".fw.png");
                let mode = if shift || is_layered {
                    FileMode::Open
                } else {
                    FileMode::Import
                };
                let file = file.clone();
                let ctx = ctx.clone();
                wasm_bindgen_futures::spawn_local(async move {
                    let bytes = file.bytes_async().await.unwrap_or_default();
                    crate::queue_browser_file(mode, name, bytes);
                    ctx.request_repaint();
                });
            }
        }
    }

    // ---- Clipboard & Selection ---------------------------------------------

    pub fn set_zoom(&mut self, zoom: f32) {
        self.doc_mut().zoom = zoom.clamp(constants::ZOOM_MIN, constants::ZOOM_MAX);
        self.status = format!("Zoom: {:.0}%", self.doc().zoom * 100.0);
    }

    pub fn zoom_by(&mut self, factor: f32) {
        let zoom = self.doc().zoom * factor;
        self.set_zoom(zoom);
    }

    pub fn fit_in_window(&mut self) {
        self.apply_fit();
        self.status = "Fit in window".to_string();
    }

    pub fn fit_selection_in_window(&mut self) {
        let mut min = Vec2::splat(f32::INFINITY);
        let mut max = Vec2::splat(f32::NEG_INFINITY);
        let mut found = false;
        let indices: Vec<usize> = if !self.selected_set.is_empty() {
            self.selected_set.clone()
        } else {
            self.selected.into_iter().collect()
        };
        for idx in indices {
            if let Some((lo, hi)) = self
                .doc()
                .page()
                .layers
                .get(self.selected_layer)
                .and_then(|l| l.objects.get(idx))
                .and_then(|o| o.bounds())
            {
                min = min.min(lo);
                max = max.max(hi);
                found = true;
            }
        }
        if !found {
            self.fit_in_window();
            return;
        }
        let bw = (max.x - min.x).max(16.0);
        let bh = (max.y - min.y).max(16.0);
        let (cw, ch) = (self.canvas_size.x.max(1.0), self.canvas_size.y.max(1.0));
        let zoom = ((cw * 0.80) / bw).min((ch * 0.80) / bh);
        self.set_zoom(zoom);
        let page = self.doc().page();
        let sel_center = (min + max) * 0.5;
        let page_center = Vec2::new(page.width * 0.5, page.height * 0.5);
        let doc = self.doc_mut();
        doc.pan = (page_center - sel_center) * doc.zoom;
        self.status = "Fit selection in window".to_string();
    }

    /// Fit the page once the live canvas rect is known (first frame after a demo/open).
    pub fn apply_fit_from_canvas(&mut self) {
        self.apply_fit();
    }

    /// Frame the page in the current canvas rect without touching the status text.
    fn apply_fit(&mut self) {
        let page = self.doc().page();
        let (pw, ph) = (page.width.max(1.0), page.height.max(1.0));
        let (cw, ch) = (self.canvas_size.x.max(1.0), self.canvas_size.y.max(1.0));
        let zoom = ((cw * 0.90) / pw).min((ch * 0.90) / ph);
        self.set_zoom(zoom);
        self.doc_mut().pan = Vec2::ZERO;
    }

    pub fn insert_common_library_item(&mut self, item: &str) {
        self.push_undo("Insert Common Library Widget");
        let cx = self.doc().page().width * 0.5;
        let cy = self.doc().page().height * 0.5;
        let mut children = Vec::new();
        match item {
            "Primary Button" => {
                let mut bg = Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 72.0, cy - 20.0),
                        max: Vec2::new(cx + 72.0, cy + 20.0),
                        corner_radius: 6.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(56, 132, 238)),
                    Some(Color32::from_rgb(35, 96, 190)),
                );
                bg.name = "Button Background".to_string();
                let mut lbl = Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 42.0, cy - 10.0),
                        text: "Get Started".to_string(),
                        size: 16.0,
                        bold: true,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::WHITE),
                    None,
                );
                lbl.name = "Button Label".to_string();
                children.push(bg);
                children.push(lbl);
            }
            "Secondary Button" => {
                let mut bg = Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 72.0, cy - 20.0),
                        max: Vec2::new(cx + 72.0, cy + 20.0),
                        corner_radius: 6.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(245, 247, 250)),
                    Some(Color32::from_rgb(176, 184, 196)),
                );
                bg.name = "Secondary Button BG".to_string();
                let mut lbl = Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 38.0, cy - 10.0),
                        text: "Learn More".to_string(),
                        size: 15.0,
                        bold: true,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::from_rgb(42, 48, 58)),
                    None,
                );
                lbl.name = "Secondary Button Label".to_string();
                children.push(bg);
                children.push(lbl);
            }
            "Pill Button" => {
                let mut bg = Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 72.0, cy - 20.0),
                        max: Vec2::new(cx + 72.0, cy + 20.0),
                        corner_radius: 20.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(38, 42, 50)),
                    Some(Color32::from_rgb(20, 24, 30)),
                );
                bg.name = "Pill Button BG".to_string();
                let mut lbl = Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 34.0, cy - 10.0),
                        text: "Continue".to_string(),
                        size: 15.0,
                        bold: true,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::WHITE),
                    None,
                );
                lbl.name = "Pill Button Label".to_string();
                children.push(bg);
                children.push(lbl);
            }
            "Checkbox (Checked)" => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 10.0, cy - 10.0),
                        max: Vec2::new(cx + 10.0, cy + 10.0),
                        corner_radius: 4.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(56, 132, 238)),
                    Some(Color32::from_rgb(35, 96, 190)),
                ));
                children.push(Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx + 18.0, cy - 9.0),
                        text: "Enable option".to_string(),
                        size: 14.0,
                        bold: false,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::from_rgb(40, 44, 52)),
                    None,
                ));
            }
            "Radio Button" => {
                children.push(Obj::new(
                    Shape::Ellipse {
                        center: Vec2::new(cx, cy),
                        radius: Vec2::splat(10.0),
                        filled: true,
                    },
                    Some(Color32::WHITE),
                    Some(Color32::from_rgb(56, 132, 238)),
                ));
                children.push(Obj::new(
                    Shape::Ellipse {
                        center: Vec2::new(cx, cy),
                        radius: Vec2::splat(4.5),
                        filled: true,
                    },
                    Some(Color32::from_rgb(56, 132, 238)),
                    None,
                ));
            }
            "Text Input Field" | "Dropdown ComboBox" => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 110.0, cy - 18.0),
                        max: Vec2::new(cx + 110.0, cy + 18.0),
                        corner_radius: 4.0,
                        filled: true,
                    },
                    Some(Color32::WHITE),
                    Some(Color32::from_rgb(160, 166, 178)),
                ));
                children.push(Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 98.0, cy - 8.0),
                        text: if item == "Dropdown ComboBox" {
                            "Select option...  ▾".to_string()
                        } else {
                            "Enter text...".to_string()
                        },
                        size: 13.0,
                        bold: false,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::from_rgb(120, 126, 138)),
                    None,
                ));
            }
            "Toggle Switch" => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 24.0, cy - 12.0),
                        max: Vec2::new(cx + 24.0, cy + 12.0),
                        corner_radius: 12.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(52, 180, 110)),
                    None,
                ));
                children.push(Obj::new(
                    Shape::Ellipse {
                        center: Vec2::new(cx + 12.0, cy),
                        radius: Vec2::splat(9.0),
                        filled: true,
                    },
                    Some(Color32::WHITE),
                    None,
                ));
            }
            "Modal Card" => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 160.0, cy - 100.0),
                        max: Vec2::new(cx + 160.0, cy + 100.0),
                        corner_radius: 8.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(248, 249, 252)),
                    Some(Color32::from_rgb(190, 196, 208)),
                ));
                children.push(Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 138.0, cy - 78.0),
                        text: "Card Title".to_string(),
                        size: 18.0,
                        bold: true,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::from_rgb(30, 34, 42)),
                    None,
                ));
            }
            "Progress Bar" => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 120.0, cy - 6.0),
                        max: Vec2::new(cx + 120.0, cy + 6.0),
                        corner_radius: 6.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(220, 224, 232)),
                    None,
                ));
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 120.0, cy - 6.0),
                        max: Vec2::new(cx + 40.0, cy + 6.0),
                        corner_radius: 6.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(56, 132, 238)),
                    None,
                ));
            }
            "Navigation Bar" => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 240.0, cy - 22.0),
                        max: Vec2::new(cx + 240.0, cy + 22.0),
                        corner_radius: 4.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(36, 40, 48)),
                    None,
                ));
                children.push(Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 220.0, cy - 9.0),
                        text: "Brand   Home   Features   Pricing   Docs".to_string(),
                        size: 14.0,
                        bold: true,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::WHITE),
                    None,
                ));
            }
            _ => {
                children.push(Obj::new(
                    Shape::Rect {
                        min: Vec2::new(cx - 46.0, cy - 13.0),
                        max: Vec2::new(cx + 46.0, cy + 13.0),
                        corner_radius: 13.0,
                        filled: true,
                    },
                    Some(Color32::from_rgb(232, 163, 61)),
                    None,
                ));
                children.push(Obj::new(
                    Shape::Text {
                        at: Vec2::new(cx - 24.0, cy - 8.0),
                        text: "NEW".to_string(),
                        size: 12.0,
                        bold: true,
                        italic: false,
                        font_family: "Sans-Serif".to_string(),
                    },
                    Some(Color32::WHITE),
                    None,
                ));
            }
        }
        let mut grp = Obj::new(Shape::Group { children }, None, None);
        grp.name = item.to_string();
        let idx = self.push_object(grp);
        self.select_single(Some(idx));
        self.status = format!("Inserted Common Library widget: {item}");
    }

    pub fn tick_animation(&mut self, ctx: &Context, now: f64) {
        if !self.anim_playing {
            return;
        }
        let state_count = self.doc().page().states.len();
        if state_count <= 1 {
            self.anim_playing = false;
            return;
        }
        let cur = self.doc().page().current_state.min(state_count - 1);
        let delay_sec = (self.doc().page().states[cur].delay_cs as f64 * 0.01).max(0.05);
        if now - self.anim_last_tick >= delay_sec {
            self.anim_last_tick = now;
            let mode = self.anim_loop_mode;
            let forward = self.anim_ping_forward;
            let next = match mode {
                crate::doc::AnimationLoopMode::Loop => (cur + 1) % state_count,
                crate::doc::AnimationLoopMode::Once => {
                    if cur + 1 >= state_count {
                        self.anim_playing = false;
                        return;
                    }
                    cur + 1
                }
                crate::doc::AnimationLoopMode::PingPong => {
                    if forward {
                        if cur + 1 >= state_count {
                            self.anim_ping_forward = false;
                            cur.saturating_sub(1)
                        } else {
                            cur + 1
                        }
                    } else if cur == 0 {
                        self.anim_ping_forward = true;
                        1.min(state_count - 1)
                    } else {
                        cur - 1
                    }
                }
            };
            self.doc_mut().page_mut().select_state(next);
            self.clear_selection();
        }
        ctx.request_repaint_after(std::time::Duration::from_millis(40));
    }

    pub fn toggle_window_fullscreen(&mut self) {
        self.window_fullscreen = !self.window_fullscreen;
        #[cfg(not(target_arch = "wasm32"))]
        self.ctx
            .send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.window_fullscreen));
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            if let Some(w) = web_sys::window() {
                if let Ok(f) = js_sys::Reflect::get(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftToggleFullscreen"),
                ) && let Some(func) = f.dyn_ref::<js_sys::Function>()
                {
                    let _ = func.call0(&w);
                }
            }
        }
        self.status = if self.window_fullscreen {
            "Application Full Screen ON (F11 to exit)".to_string()
        } else {
            "Application Full Screen OFF".to_string()
        };
    }

    /// Builds the editor-context block sent with the prompt. Honest about what it
    /// knows: Selection scope falls back to a document summary when nothing is
    /// selected, and RAG/memory retrieval is not wired up — the context is purely
    /// structural editor metadata, never fabricated retrieval results.
    pub fn ai_context_summary(&self) -> String {
        let page = self.doc().page();
        let mut parts = Vec::new();
        match self.ai_context_scope {
            AiContextScope::Selection => {
                if let Some(obj) = self.selected_object() {
                    parts.push(format!(
                        "Selection: {} ({}) at bounds {:?}, fill {:?}, stroke {:?}, opacity {:.0}%, {} live filter(s).",
                        obj.name,
                        obj.type_label(),
                        obj.bounds(),
                        obj.fill,
                        obj.stroke,
                        obj.opacity * 100.0,
                        obj.effects.len()
                    ));
                } else {
                    parts.push(format!(
                        "No object selected. Document '{}' is {:.0}x{:.0} px at {} dpi with {} layer(s) and {} state(s).",
                        self.doc().name,
                        page.width,
                        page.height,
                        self.doc().dpi,
                        page.layers.len(),
                        page.states.len()
                    ));
                }
            }
            AiContextScope::Page => {
                parts.push(format!(
                    "Page '{}' — {:.0}x{:.0} px at {} ppi, {} layer(s), {} object(s), {} state(s), {} background.",
                    self.doc().name,
                    page.width,
                    page.height,
                    self.doc().dpi,
                    page.layers.len(),
                    self.doc().total_objects_on_page(),
                    page.states.len(),
                    if page.transparent_bg { "transparent" } else { "opaque" },
                ));
            }
            AiContextScope::Document => {
                parts.push(format!(
                    "Document '{}' — page {:.0}x{:.0} px at {} ppi, {} layer(s), {} object(s), {} state(s).",
                    self.doc().name,
                    page.width,
                    page.height,
                    self.doc().dpi,
                    page.layers.len(),
                    self.doc().total_objects_on_page(),
                    page.states.len(),
                ));
                let layer_names: Vec<&str> = page
                    .layers
                    .iter()
                    .take(8)
                    .map(|l| l.name.as_str())
                    .collect();
                if !layer_names.is_empty() {
                    parts.push(format!("Layers: {}", layer_names.join(", ")));
                }
                if let Some(obj) = self.selected_object() {
                    parts.push(format!("Selection: {} ({})", obj.name, obj.type_label()));
                }
            }
        }
        parts.join("\n")
    }

    pub fn ai_key_present(&self) -> bool {
        !self.ai_key.trim().is_empty()
            || std::env::var("FIRECRAFT_AI_API_KEY")
                .map(|k| !k.trim().is_empty())
                .unwrap_or(false)
    }

    /// True when the AI endpoint can accept chat requests. Local/LAN endpoints
    /// (e.g. `192.168.0.202:8082/v1`, Ollama, llama.cpp, LM Studio) do not require an API key.
    pub fn ai_is_configured(&self) -> bool {
        let base = crate::ai_models::normalize_base_url(&self.ai_base_url);
        !base.is_empty()
            && !self.ai_model.trim().is_empty()
            && (self.ai_key_present() || crate::ai_models::is_local_endpoint(&base))
    }

    /// Cancel an in-flight AI chat request.
    pub fn cancel_ai_request(&mut self) {
        if self.ai_rx.take().is_some() {
            self.ai_status = "Request cancelled.".to_string();
        }
    }

    /// Query `{endpoint}/models` (or `/v1/models` for Anthropic) on both Desktop and Web/WASM.
    /// Populates `ai_models_cache` and auto-selects the first discovered model when empty.
    pub fn trigger_ai_model_discovery(
        &mut self,
        endpoint: &str,
        key: &str,
        style_override: Option<crate::ai_models::AiApiStyle>,
    ) {
        let normalized = crate::ai_models::normalize_base_url(endpoint);
        if normalized.is_empty() {
            return;
        }
        let style =
            style_override.unwrap_or_else(|| crate::ai_models::detect_api_style(&normalized));
        let anthropic = style == crate::ai_models::AiApiStyle::AnthropicMessages;
        let url = crate::ai_models::models_url(&normalized, anthropic);
        let key_owned = key.trim().to_string();
        let ctx = self.ctx.clone();
        let models_cache_id = egui::Id::unique("ai_models_cache");
        let models_error_id = egui::Id::unique("ai_models_error");
        let models_auto_id = egui::Id::unique("ai_models_auto_selected");
        let models_busy_id = egui::Id::unique("ai_models_fetching");
        ctx.data_mut(|d| {
            d.remove::<String>(models_error_id);
            d.insert_temp(models_busy_id, true);
        });
        self.ai_status = format!("Discovering models at {url}…");

        #[cfg(target_arch = "wasm32")]
        {
            let mut headers: Vec<(String, String)> = Vec::new();
            if anthropic {
                if !key_owned.is_empty() {
                    headers.push(("x-api-key".to_string(), key_owned.clone()));
                }
                headers.push(("anthropic-version".to_string(), "2023-06-01".to_string()));
            } else if !key_owned.is_empty() {
                headers.push(("Authorization".to_string(), format!("Bearer {key_owned}")));
            }
            wasm_bindgen_futures::spawn_local(async move {
                let result = match crate::browser_fetch_text(&url, "GET", &headers, None).await {
                    Ok(body) => crate::ai_models::parse_models_response(&body),
                    Err(e) => Err(e),
                };
                ctx.data_mut(|d| {
                    d.insert_temp(models_busy_id, false);
                    match result {
                        Ok(list) => {
                            if let Some(first) = list.first() {
                                d.insert_temp(models_auto_id, first.id.clone());
                            }
                            let mut cache = d
                                .get_temp::<crate::ai_models::ModelDiscoveryCache>(models_cache_id)
                                .unwrap_or_default();
                            cache.insert(&normalized, &key_owned, list);
                            d.insert_temp(models_cache_id, cache);
                        }
                        Err(e) => {
                            d.insert_temp(models_error_id, e);
                        }
                    }
                });
                ctx.request_repaint();
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            std::thread::spawn(move || {
                let mut cmd = std::process::Command::new("curl");
                cmd.args(["-sS", "--max-time", "10", &url]);
                if anthropic {
                    if !key_owned.is_empty() {
                        cmd.args(["-H", &format!("x-api-key: {key_owned}")]);
                    }
                    cmd.args(["-H", "anthropic-version: 2023-06-01"]);
                } else if !key_owned.is_empty() {
                    cmd.args(["-H", &format!("Authorization: Bearer {key_owned}")]);
                }
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                let result = match cmd.output() {
                    Ok(out) => {
                        let body = String::from_utf8_lossy(&out.stdout).to_string();
                        if out.status.success() {
                            crate::ai_models::parse_models_response(&body)
                        } else {
                            let err = String::from_utf8_lossy(&out.stderr);
                            Err(format!(
                                "Model discovery failed ({}): {}",
                                out.status,
                                err.trim()
                            ))
                        }
                    }
                    Err(e) => Err(format!("Could not run curl: {e}")),
                };
                ctx.data_mut(|d| {
                    d.insert_temp(models_busy_id, false);
                    match result {
                        Ok(list) => {
                            if let Some(first) = list.first() {
                                d.insert_temp(models_auto_id, first.id.clone());
                            }
                            let mut cache = d
                                .get_temp::<crate::ai_models::ModelDiscoveryCache>(models_cache_id)
                                .unwrap_or_default();
                            cache.insert(&normalized, &key_owned, list);
                            d.insert_temp(models_cache_id, cache);
                        }
                        Err(e) => {
                            d.insert_temp(models_error_id, e);
                        }
                    }
                });
                ctx.request_repaint();
            });
        }
    }

    pub fn start_ai_request(&mut self) {
        if self.ai_rx.is_some() {
            return;
        }
        let base = crate::ai_models::normalize_base_url(&self.ai_base_url);
        if base.is_empty() {
            self.ai_status = "Missing API base URL.".to_string();
            return;
        }
        let is_local = crate::ai_models::is_local_endpoint(&base);
        if !is_local && !self.ai_key_present() {
            self.ai_status =
                "Missing API key: set FIRECRAFT_AI_API_KEY or enter a key.".to_string();
            return;
        }
        if self.ai_model.trim().is_empty() {
            self.ai_status =
                "Missing model name — click Settings > Get models to auto-detect.".to_string();
            return;
        }
        let prompt = self.ai_prompt.trim().to_string();
        if prompt.is_empty() {
            self.ai_status = "Enter a question or instruction first.".to_string();
            return;
        }
        let key = if !self.ai_key.trim().is_empty() {
            self.ai_key.trim().to_string()
        } else {
            std::env::var("FIRECRAFT_AI_API_KEY").unwrap_or_default()
        };
        let model = self.ai_model.trim().to_string();
        // Push the user turn up front so the transcript reflects the send even while
        // the request is in flight; failures are recorded as an assistant-side note.
        self.ai_chat_messages.push(AiChatTurn {
            role: AiChatRole::User,
            text: prompt.clone(),
        });
        if self.ai_chat_messages.len() > 40 {
            let excess = self.ai_chat_messages.len() - 40;
            self.ai_chat_messages.drain(0..excess);
        }
        let context = if self.ai_include_context {
            self.ai_context_summary()
        } else {
            String::new()
        };
        let user_content = if context.is_empty() {
            prompt
        } else {
            format!("{prompt}\n\nEditor context:\n{context}")
        };
        // Send recent multi-turn conversation history (excluding failure banners) so the
        // assistant remembers prior turns.
        let history_len = self.ai_chat_messages.len();
        let max_turns = self.ai_max_history_turns.clamp(1, 40);
        let history_start = history_len.saturating_sub(max_turns);
        let mut owned_turns: Vec<(&'static str, String)> = Vec::new();
        for (i, turn) in self.ai_chat_messages[history_start..].iter().enumerate() {
            let abs_idx = history_start + i;
            if abs_idx + 1 == history_len {
                // Current user turn with optional editor context attached.
                owned_turns.push(("user", user_content.clone()));
            } else if !turn.text.starts_with("[request failed]") {
                let role = match turn.role {
                    AiChatRole::User => "user",
                    AiChatRole::Assistant => "assistant",
                };
                owned_turns.push((role, turn.text.clone()));
            }
        }
        let turn_refs: Vec<(&str, &str)> =
            owned_turns.iter().map(|(r, t)| (*r, t.as_str())).collect();
        let mut system_msg = if self.ai_system_prompt.trim().is_empty() {
            "You are FireCraft's design assistant. Answer concisely and use the supplied editor context. Never claim to have changed the document.".to_string()
        } else {
            self.ai_system_prompt.trim().to_string()
        };
        if self.rag_enabled && !self.memory_entries.is_empty() {
            let cap = self.rag_max_snippets.clamp(1, 20);
            let notes: Vec<String> = self
                .memory_entries
                .iter()
                .rev()
                .take(cap)
                .enumerate()
                .map(|(i, n)| format!("{}. {n}", i + 1))
                .collect();
            system_msg.push_str("\n\nSession memory notes:\n");
            system_msg.push_str(&notes.join("\n"));
        }
        let style = self
            .ai_style_override
            .unwrap_or_else(|| crate::ai_models::detect_api_style(&base));
        let request = crate::ai_models::build_chat_request_with_options(
            style,
            &base,
            &key,
            &model,
            &system_msg,
            &turn_refs,
            self.ai_temperature,
            self.ai_max_tokens,
        );
        let (tx, rx) = std::sync::mpsc::channel();
        self.ai_rx = Some(rx);
        self.ai_status = format!("Requesting response from {model}…");

        #[cfg(target_arch = "wasm32")]
        {
            let ctx = self.ctx.clone();
            wasm_bindgen_futures::spawn_local(async move {
                let result = match crate::browser_fetch_text(
                    &request.url,
                    "POST",
                    &request.headers,
                    Some(&request.body),
                )
                .await
                {
                    Ok(body) => match crate::ai_models::extract_reply(style, &body) {
                        Some(text) if !text.trim().is_empty() => Ok(text),
                        _ => Err(format!(
                            "Provider returned no assistant message. Response: {}",
                            body.trim()
                        )),
                    },
                    Err(e) => Err(e),
                };
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let ctx = self.ctx.clone();
            std::thread::spawn(move || {
                let mut cmd = std::process::Command::new("curl");
                cmd.args(["-sS", "--max-time", "90", "-X", "POST", &request.url]);
                for (name, value) in &request.headers {
                    cmd.args(["-H", &format!("{name}: {value}")]);
                }
                cmd.args(["--data-raw", &request.body]);
                #[cfg(target_os = "windows")]
                {
                    use std::os::windows::process::CommandExt;
                    const CREATE_NO_WINDOW: u32 = 0x0800_0000;
                    cmd.creation_flags(CREATE_NO_WINDOW);
                }
                let result = match cmd.output() {
                    Ok(out) => {
                        let body = String::from_utf8_lossy(&out.stdout).to_string();
                        if out.status.success() {
                            match crate::ai_models::extract_reply(style, &body) {
                                Some(text) if !text.trim().is_empty() => Ok(text),
                                _ => Err(format!(
                                    "Provider returned no assistant message. Response: {}",
                                    body.trim()
                                )),
                            }
                        } else {
                            let err = String::from_utf8_lossy(&out.stderr);
                            Err(format!(
                                "Request failed ({}). {}{}",
                                out.status,
                                err.trim(),
                                if body.trim().is_empty() {
                                    String::new()
                                } else {
                                    format!(" Body: {}", body.trim())
                                }
                            ))
                        }
                    }
                    Err(e) => Err(format!("Could not run curl: {e}")),
                };
                let _ = tx.send(result);
                ctx.request_repaint();
            });
        }
    }

    pub fn clear_ai_chat(&mut self) {
        self.ai_chat_messages.clear();
        self.ai_prompt.clear();
        self.ai_status = "Transcript cleared.".to_string();
    }

    /// Sends the current prompt through the configured endpoint and records the
    /// transcript. Prompt text is consumed; failures surface as an assistant-side
    /// error turn so the widget never shows a phantom success.
    pub fn send_ai_chat_prompt(&mut self) {
        if self.ai_prompt.trim().is_empty() {
            self.ai_status = "Enter a question or instruction first.".to_string();
            return;
        }
        self.start_ai_request();
    }

    pub fn poll_ai(&mut self) {
        let Some(rx) = &self.ai_rx else {
            return;
        };
        match rx.try_recv() {
            Ok(Ok(text)) => {
                self.ai_chat_messages.push(AiChatTurn {
                    role: AiChatRole::Assistant,
                    text,
                });
                self.ai_status = "Response received.".to_string();
                self.ai_rx = None;
            }
            Ok(Err(err)) => {
                self.ai_chat_messages.push(AiChatTurn {
                    role: AiChatRole::Assistant,
                    text: format!("[request failed] {err}"),
                });
                self.ai_status = err;
                self.ai_rx = None;
            }
            Err(std::sync::mpsc::TryRecvError::Empty) => {
                self.ctx
                    .request_repaint_after(std::time::Duration::from_millis(120));
            }
            Err(std::sync::mpsc::TryRecvError::Disconnected) => {
                self.ai_status = "AI request worker stopped unexpectedly.".to_string();
                self.ai_rx = None;
            }
        }
    }

    #[cfg(any(not(target_arch = "wasm32"), test))]
    pub(crate) fn parse_semver_tuple(v: &str) -> (u64, u64, u64) {
        let clean = v
            .trim_start_matches('v')
            .split(['-', '+'])
            .next()
            .unwrap_or("");
        let mut parts = clean.split('.').filter_map(|p| p.parse::<u64>().ok());
        (
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
            parts.next().unwrap_or(0),
        )
    }

    pub fn check_for_updates(&mut self) {
        let cur = env!("CARGO_PKG_VERSION");
        let display = crate::product_copy::display_version();
        #[cfg(not(target_arch = "wasm32"))]
        {
            let mut cmd = std::process::Command::new("curl");
            cmd.args([
                "-sL",
                "--max-time",
                "6",
                "-H",
                "User-Agent: FireCraft-Updater",
                "https://api.github.com/repos/aliasfoxkde/FireCraft/releases/latest",
            ]);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }
            match cmd.output() {
                Ok(out) if out.status.success() => {
                    let body = String::from_utf8_lossy(&out.stdout);
                    if let Some(tag) = crate::mcp::extract_json_str(&body, "tag_name") {
                        let url =
                            crate::mcp::extract_json_str(&body, "html_url").unwrap_or_else(|| {
                                "https://github.com/aliasfoxkde/FireCraft/releases/latest"
                                    .to_string()
                            });
                        let clean_tag = tag.trim_start_matches('v');
                        self.update_release_url = Some(url);
                        if Self::parse_semver_tuple(clean_tag) > Self::parse_semver_tuple(cur) {
                            self.update_latest_version = Some(tag.clone());
                            self.update_status =
                                format!("Update available: {tag} (installed: v{display})");
                        } else if Self::parse_semver_tuple(clean_tag)
                            == Self::parse_semver_tuple(cur)
                        {
                            self.update_latest_version = None;
                            self.update_status = format!("You are up to date (v{display}).");
                        } else {
                            // Local build is ahead of the latest release (dev/nightly).
                            self.update_latest_version = None;
                            self.update_status = format!(
                                "You are ahead of latest release {tag} (dev build v{display})."
                            );
                        }
                    } else {
                        self.update_status = format!(
                            "Current: v{display} — check GitHub Releases for latest builds."
                        );
                    }
                }
                _ => {
                    self.update_status =
                        format!("Offline or API rate-limited (installed: v{display}).");
                }
            }
        }
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            self.update_status =
                format!("Checking GitHub Releases & PWA Service Worker (installed: v{display})…");
            if let Some(w) = web_sys::window() {
                let _ = js_sys::Reflect::set(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftUpdateResult"),
                    &wasm_bindgen::JsValue::NULL,
                );
                if let Ok(f) = js_sys::Reflect::get(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftCheckForUpdate"),
                ) && let Some(func) = f.dyn_ref::<js_sys::Function>()
                {
                    if func
                        .call1(&w, &wasm_bindgen::JsValue::from_str(cur))
                        .is_err()
                    {
                        self.update_status = format!(
                            "Update check failed to start (v{display}) — click \"Update & Reload PWA\" to refresh."
                        );
                    }
                } else {
                    self.update_status = format!(
                        "Cached web shell is outdated (v{display}) — click \"Update & Reload PWA\" to refresh."
                    );
                }
            }
        }
        self.status = self.update_status.clone();
    }

    pub fn poll_pwa_update_result(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(w) = web_sys::window()
                && let Ok(val) = js_sys::Reflect::get(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftUpdateResult"),
                )
                && let Some(json_str) = val.as_string()
            {
                let _ = js_sys::Reflect::set(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftUpdateResult"),
                    &wasm_bindgen::JsValue::NULL,
                );
                if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(&json_str) {
                    if let Some(st) = parsed.get("status").and_then(|v| v.as_str()) {
                        self.update_status = st.to_string();
                        self.status = st.to_string();
                    }
                    if let Some(tag) = parsed
                        .get("latestTag")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                    {
                        self.update_latest_version = Some(tag.to_string());
                    }
                    if let Some(url) = parsed
                        .get("releaseUrl")
                        .and_then(|v| v.as_str())
                        .filter(|s| !s.is_empty())
                    {
                        self.update_release_url = Some(url.to_string());
                    }
                }
            }
        }
    }

    pub fn apply_pwa_update(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            self.update_status = "Clearing PWA cache and reloading latest build…".to_string();
            self.status = self.update_status.clone();
            if let Some(w) = web_sys::window()
                && let Ok(f) = js_sys::Reflect::get(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftApplyPwaUpdate"),
                )
                && let Some(func) = f.dyn_ref::<js_sys::Function>()
            {
                let _ = func.call0(&w);
                return;
            }
        }
        self.open_update_release_page();
    }

    pub fn open_external_url(&self, url: &str) {
        self.last_open_url.set(Some(url.to_string()));
        // Harnesses verify the requested destination above. Never launch the
        // user's browser while tests are running.
        if cfg!(test) {
            return;
        }
        #[cfg(target_os = "windows")]
        {
            let _ = std::process::Command::new("explorer.exe")
                .arg(url)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
        #[cfg(all(not(target_os = "windows"), not(target_arch = "wasm32")))]
        {
            let _ = std::process::Command::new("xdg-open")
                .arg(url)
                .stdin(std::process::Stdio::null())
                .stdout(std::process::Stdio::null())
                .stderr(std::process::Stdio::null())
                .spawn();
        }
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(w) = web_sys::window() {
                let _ = w.open_with_url_and_target(url, "_blank");
            }
        }
    }

    /// Queue an automatically detected application issue as a support-ticket draft
    /// and add an unread notification linked to it. Deduplicates identical summaries
    /// already waiting in the queue so repeated failures never spam the user.
    pub fn queue_detected_issue(
        &mut self,
        summary: impl Into<String>,
        detail: impl Into<String>,
    ) -> u64 {
        let summary = summary.into();
        let detail = detail.into();
        if let Some(existing) = self
            .ticket_queue
            .iter()
            .find(|t| t.auto_detected && t.summary == summary)
        {
            return existing.id;
        }
        let ticket_id = self.next_support_id;
        self.next_support_id = self.next_support_id.saturating_add(1);
        self.ticket_queue.push(SupportTicketDraft {
            id: ticket_id,
            category: "Auto-Detected Issue".to_string(),
            summary: summary.clone(),
            steps: "Detected automatically by FireCraft during runtime.".to_string(),
            expected: "Operation should succeed without error.".to_string(),
            actual: detail.clone(),
            auto_detected: true,
            selected_for_submit: true,
        });
        let notif_id = self.next_support_id;
        self.next_support_id = self.next_support_id.saturating_add(1);
        self.notifications.insert(
            0,
            AppNotification {
                id: notif_id,
                title: format!("Issue queued: {summary}"),
                detail,
                unread: true,
                ticket_id: Some(ticket_id),
            },
        );
        ticket_id
    }

    pub fn save_ticket_draft(
        &mut self,
        category: String,
        summary: String,
        steps: String,
        expected: String,
        actual: String,
    ) -> u64 {
        if let Some(edit_id) = self.editing_ticket_id
            && let Some(existing) = self.ticket_queue.iter_mut().find(|t| t.id == edit_id)
        {
            existing.category = category;
            existing.summary = summary;
            existing.steps = steps;
            existing.expected = expected;
            existing.actual = actual;
            self.editing_ticket_id = None;
            return edit_id;
        }
        let id = self.next_support_id;
        self.next_support_id = self.next_support_id.saturating_add(1);
        self.ticket_queue.push(SupportTicketDraft {
            id,
            category,
            summary,
            steps,
            expected,
            actual,
            auto_detected: false,
            selected_for_submit: true,
        });
        id
    }

    pub fn unread_notification_count(&self) -> usize {
        self.notifications.iter().filter(|n| n.unread).count()
    }

    pub fn mark_all_notifications_read(&mut self) {
        for n in &mut self.notifications {
            n.unread = false;
        }
    }

    pub fn clear_notifications(&mut self) {
        self.notifications.clear();
    }

    pub fn build_github_issue_url(title: &str, body: &str) -> String {
        fn encode_component(s: &str) -> String {
            let mut out = String::with_capacity(s.len());
            for b in s.bytes() {
                if b.is_ascii_alphanumeric() || matches!(b, b'-' | b'_' | b'.' | b'~') {
                    out.push(b as char);
                } else if b == b' ' {
                    out.push_str("%20");
                } else {
                    out.push_str(&format!("%{b:02X}"));
                }
            }
            out
        }
        format!(
            "https://github.com/aliasfoxkde/FireCraft/issues/new?title={}&body={}",
            encode_component(title),
            encode_component(body),
        )
    }

    pub fn save_current_workspace(&mut self, name: String) {
        let trimmed = name.trim();
        let label = if trimmed.is_empty() {
            "Custom Layout".to_string()
        } else {
            trimmed.to_string()
        };
        let snap = SavedWorkspace {
            name: label.clone(),
            panel_groups: self.panel_groups.clone(),
            right_dock_collapsed: self.right_dock_collapsed,
            tools_collapsed: self.tools_collapsed,
            bottom_height: self.bottom_height,
            bottom_floating: self.bottom_floating,
        };
        if let Some(existing) = self.saved_workspaces.iter_mut().find(|w| w.name == label) {
            *existing = snap;
        } else {
            self.saved_workspaces.push(snap);
        }
        self.workspace_label = label.clone();
        let _ = crate::persistence::save(self);
        self.status = format!("Saved custom workspace mode \"{label}\"");
    }

    pub fn apply_saved_workspace(&mut self, idx: usize) {
        let Some(ws) = self.saved_workspaces.get(idx).cloned() else {
            return;
        };
        self.full_screen_canvas = false;
        self.panel_groups = ws.panel_groups;
        self.right_dock_collapsed = ws.right_dock_collapsed;
        self.tools_collapsed = ws.tools_collapsed;
        self.bottom_height = ws.bottom_height;
        self.bottom_floating = ws.bottom_floating;
        self.workspace_label = ws.name.clone();
        self.status = format!("Switched to custom mode \"{}\"", ws.name);
    }

    pub fn add_panel_to_group(&mut self, panel: PanelId, group_id: u64) {
        for g in &mut self.panel_groups {
            if let Some(pos) = g.tabs.iter().position(|&t| t == panel) {
                g.tabs.remove(pos);
                if g.active_tab >= g.tabs.len() && !g.tabs.is_empty() {
                    g.active_tab = g.tabs.len() - 1;
                }
            }
        }
        self.panel_groups.retain(|g| !g.tabs.is_empty());
        if let Some(target) = self.panel_groups.iter_mut().find(|g| g.id == group_id) {
            target.tabs.push(panel);
            target.active_tab = target.tabs.len() - 1;
            target.collapsed = false;
            self.status = format!("Added {} panel", panel.title());
        } else {
            self.focus_or_open_panel(panel);
        }
    }

    /// Samples the visible color at `doc_pos` from bitmaps, gradients, vector fills/strokes,
    /// or the page background, returning `(color, hit_layer_and_index)`.
    pub fn sample_color_at(&self, doc_pos: Vec2) -> (Color32, Option<(usize, usize)>) {
        if let Some((layer, index)) = canvas::hit_test(self, doc_pos) {
            let obj = &self.doc().page().layers[layer].objects[index];
            if let Shape::Bitmap {
                at,
                pixels,
                size,
                pixel_size,
            } = &obj.kind
            {
                let pw = (pixel_size.x.round() as usize).max(1);
                let ph = (pixel_size.y.round() as usize).max(1);
                if size.x > 0.0 && size.y > 0.0 && pixels.len() >= pw * ph * 4 {
                    let px = (((doc_pos.x - at.x) / size.x) * pw as f32)
                        .floor()
                        .clamp(0.0, (pw - 1) as f32) as usize;
                    let py = (((doc_pos.y - at.y) / size.y) * ph as f32)
                        .floor()
                        .clamp(0.0, (ph - 1) as f32) as usize;
                    let off = (py * pw + px) * 4;
                    let a = pixels[off + 3];
                    if a > 0 {
                        return (
                            Color32::from_rgba_unmultiplied(
                                pixels[off],
                                pixels[off + 1],
                                pixels[off + 2],
                                a,
                            ),
                            Some((layer, index)),
                        );
                    }
                }
            }
            if let Some(g) = obj.gradient.as_ref()
                && let Some((lo, hi)) = obj.bounds()
            {
                let span = (hi - lo).max(Vec2::splat(1.0));
                let u = ((doc_pos.x - lo.x) / span.x).clamp(0.0, 1.0);
                let v = ((doc_pos.y - lo.y) / span.y).clamp(0.0, 1.0);
                let s = g.start_pos;
                let e = g.end_pos;
                let d = e - s;
                let len2 = d.length_sq();
                let t = if len2 > 1e-6 {
                    ((Vec2::new(u, v) - s).dot(d) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                return (g.sample_t(t), Some((layer, index)));
            }
            if let Some(c) = obj.fill.or(obj.stroke) {
                return (c, Some((layer, index)));
            }
            return (self.doc().page().bg_color, Some((layer, index)));
        }
        (self.doc().page().bg_color, None)
    }

    /// Flood-fills matching pixels in a bitmap object at `raw_doc_pos` using `wand_tolerance`
    /// and `wand_contiguous`, returning the number of pixels recolored.
    pub fn flood_fill_bitmap_at(
        &mut self,
        layer: usize,
        index: usize,
        raw_doc_pos: Vec2,
        fill_color: Color32,
    ) -> usize {
        let Some(obj) = self
            .doc()
            .page()
            .layers
            .get(layer)
            .and_then(|l| l.objects.get(index))
        else {
            return 0;
        };
        let Shape::Bitmap {
            at,
            pixels,
            size,
            pixel_size,
        } = &obj.kind
        else {
            return 0;
        };
        let pw = (pixel_size.x.round() as usize).max(1);
        let ph = (pixel_size.y.round() as usize).max(1);
        if size.x <= 0.0 || size.y <= 0.0 || pixels.len() < pw * ph * 4 {
            return 0;
        }
        let sx = (((raw_doc_pos.x - at.x) / size.x) * pw as f32)
            .floor()
            .clamp(0.0, (pw - 1) as f32) as usize;
        let sy = (((raw_doc_pos.y - at.y) / size.y) * ph as f32)
            .floor()
            .clamp(0.0, (ph - 1) as f32) as usize;
        let seed_off = (sy * pw + sx) * 4;
        let seed = [
            pixels[seed_off],
            pixels[seed_off + 1],
            pixels[seed_off + 2],
            pixels[seed_off + 3],
        ];
        let target = [
            fill_color.r(),
            fill_color.g(),
            fill_color.b(),
            fill_color.a(),
        ];
        if seed == target {
            return 0;
        }
        let tol = self.wand_tolerance as i32;
        let matches_seed = |off: usize| -> bool {
            (pixels[off] as i32 - seed[0] as i32).abs() <= tol
                && (pixels[off + 1] as i32 - seed[1] as i32).abs() <= tol
                && (pixels[off + 2] as i32 - seed[2] as i32).abs() <= tol
                && (pixels[off + 3] as i32 - seed[3] as i32).abs() <= tol
        };
        let mut mask = vec![false; pw * ph];
        if self.wand_contiguous {
            let mut stack = vec![(sx, sy)];
            mask[sy * pw + sx] = true;
            while let Some((x, y)) = stack.pop() {
                for (nx, ny) in [
                    (x.wrapping_sub(1), y),
                    (x + 1, y),
                    (x, y.wrapping_sub(1)),
                    (x, y + 1),
                ] {
                    if nx < pw && ny < ph {
                        let ni = ny * pw + nx;
                        if !mask[ni] && matches_seed(ni * 4) {
                            mask[ni] = true;
                            stack.push((nx, ny));
                        }
                    }
                }
            }
        } else {
            for (i, slot) in mask.iter_mut().enumerate() {
                if matches_seed(i * 4) {
                    *slot = true;
                }
            }
        }
        let count = mask.iter().filter(|&&m| m).count();
        if count == 0 {
            return 0;
        }
        self.push_undo("Paint Bucket Fill");
        let page = self.doc_mut().page_mut();
        if let Some(obj) = page
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(index))
            && let Shape::Bitmap { pixels, .. } = &mut obj.kind
        {
            for (i, &hit) in mask.iter().enumerate() {
                if hit {
                    let off = i * 4;
                    pixels[off..off + 4].copy_from_slice(&target);
                }
            }
        }
        page.sync_state();
        self.textures.clear();
        count
    }

    /// Magic Eraser: erases all pixels on the bitmap under `raw_doc_pos` whose
    /// color matches the clicked pixel within `wand_tolerance` (contiguous flood-fill
    /// or whole-bitmap match), setting them to transparent in one undoable step.
    pub fn magic_erase_at(&mut self, raw_doc_pos: Vec2) -> usize {
        let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) else {
            self.status = "Magic Eraser: click a bitmap to erase matching color".to_string();
            return 0;
        };
        let is_bitmap = matches!(
            self.doc().page().layers[layer].objects[index].kind,
            Shape::Bitmap { .. }
        );
        if !is_bitmap {
            self.status =
                "Magic Eraser operates on bitmaps — rasterize or select a bitmap first".to_string();
            return 0;
        }
        self.push_undo("Magic Erase");
        let tol = (self.wand_tolerance as i32) * 3;
        let contiguous = self.wand_contiguous;
        let mut erased = 0usize;
        if let Some(obj) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(index))
            && let Shape::Bitmap {
                at,
                size,
                pixel_size,
                pixels,
            } = &mut obj.kind
        {
            let pw = (pixel_size.x.round() as usize).max(1);
            let ph = (pixel_size.y.round() as usize).max(1);
            if pixels.len() >= pw * ph * 4 {
                let rel_x =
                    ((raw_doc_pos.x - at.x) / size.x.max(1e-3) * pw as f32).floor() as isize;
                let rel_y =
                    ((raw_doc_pos.y - at.y) / size.y.max(1e-3) * ph as f32).floor() as isize;
                let sx = rel_x.clamp(0, pw as isize - 1) as usize;
                let sy = rel_y.clamp(0, ph as isize - 1) as usize;
                let seed_off = (sy * pw + sx) * 4;
                let seed = [
                    pixels[seed_off],
                    pixels[seed_off + 1],
                    pixels[seed_off + 2],
                    pixels[seed_off + 3],
                ];
                let mut mask = vec![false; pw * ph];
                if contiguous {
                    let mut queue = std::collections::VecDeque::new();
                    mask[sy * pw + sx] = true;
                    queue.push_back((sx, sy));
                    while let Some((x, y)) = queue.pop_front() {
                        let neighbors = [
                            x.checked_sub(1).map(|nx| (nx, y)),
                            (x + 1 < pw).then_some((x + 1, y)),
                            y.checked_sub(1).map(|ny| (x, ny)),
                            (y + 1 < ph).then_some((x, y + 1)),
                        ];
                        for (nx, ny) in neighbors.into_iter().flatten() {
                            let idx = ny * pw + nx;
                            if mask[idx] {
                                continue;
                            }
                            let off = idx * 4;
                            let diff = (pixels[off] as i32 - seed[0] as i32).abs()
                                + (pixels[off + 1] as i32 - seed[1] as i32).abs()
                                + (pixels[off + 2] as i32 - seed[2] as i32).abs()
                                + (pixels[off + 3] as i32 - seed[3] as i32).abs();
                            if diff <= tol {
                                mask[idx] = true;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                } else {
                    for (idx, m) in mask.iter_mut().enumerate() {
                        let off = idx * 4;
                        let diff = (pixels[off] as i32 - seed[0] as i32).abs()
                            + (pixels[off + 1] as i32 - seed[1] as i32).abs()
                            + (pixels[off + 2] as i32 - seed[2] as i32).abs()
                            + (pixels[off + 3] as i32 - seed[3] as i32).abs();
                        if diff <= tol {
                            *m = true;
                        }
                    }
                }
                for (idx, &hit) in mask.iter().enumerate() {
                    if hit {
                        let off = idx * 4;
                        pixels[off] = 0;
                        pixels[off + 1] = 0;
                        pixels[off + 2] = 0;
                        pixels[off + 3] = 0;
                        erased += 1;
                    }
                }
            }
        }
        if erased > 0 {
            let trimmed = self.trim_bitmap_transparent(layer, index);
            self.doc_mut().page_mut().sync_state();
            self.textures.clear();
            let trim_note = trimmed
                .map(|(ow, oh, nw, nh)| format!(" · trimmed bounds {ow}×{oh} → {nw}×{nh}"))
                .unwrap_or_default();
            self.status = format!(
                "Magic Eraser cleared {erased} pixel(s) (tolerance {}, {}){trim_note}",
                self.wand_tolerance,
                if contiguous { "contiguous" } else { "global" }
            );
        }
        erased
    }

    /// Crops fully transparent outer rows/columns from the given bitmap object,
    /// shifting `at` and scaling `size` proportionally so visible pixels stay pinned.
    pub fn trim_bitmap_transparent(
        &mut self,
        layer: usize,
        index: usize,
    ) -> Option<(usize, usize, usize, usize)> {
        let obj = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(index))?;
        let Shape::Bitmap {
            at,
            size,
            pixel_size,
            pixels,
        } = &mut obj.kind
        else {
            return None;
        };
        let pw = (pixel_size.x.round() as usize).max(1);
        let ph = (pixel_size.y.round() as usize).max(1);
        if pixels.len() < pw * ph * 4 {
            return None;
        }
        let mut min_x = pw;
        let mut min_y = ph;
        let mut max_x = 0usize;
        let mut max_y = 0usize;
        let mut any = false;
        for y in 0..ph {
            for x in 0..pw {
                if pixels[(y * pw + x) * 4 + 3] > 0 {
                    any = true;
                    min_x = min_x.min(x);
                    min_y = min_y.min(y);
                    max_x = max_x.max(x);
                    max_y = max_y.max(y);
                }
            }
        }
        if !any {
            return None;
        }
        let nw = max_x - min_x + 1;
        let nh = max_y - min_y + 1;
        if nw == pw && nh == ph {
            return None;
        }
        let mut cropped = vec![0u8; nw * nh * 4];
        for row in 0..nh {
            let src_start = ((min_y + row) * pw + min_x) * 4;
            let dst_start = row * nw * 4;
            cropped[dst_start..dst_start + nw * 4]
                .copy_from_slice(&pixels[src_start..src_start + nw * 4]);
        }
        let sx = size.x / pw as f32;
        let sy = size.y / ph as f32;
        at.x += min_x as f32 * sx;
        at.y += min_y as f32 * sy;
        size.x = nw as f32 * sx;
        size.y = nh as f32 * sy;
        *pixel_size = Vec2::new(nw as f32, nh as f32);
        *pixels = cropped.into();
        Some((pw, ph, nw, nh))
    }

    /// Trims fully transparent outer margins from the currently selected bitmap.
    pub fn trim_selected_bitmap_transparent(&mut self) {
        let Some(index) = self.selected else {
            return;
        };
        let layer = self.selected_layer;
        self.push_undo("Trim Transparent Bounds");
        if let Some((ow, oh, nw, nh)) = self.trim_bitmap_transparent(layer, index) {
            self.doc_mut().page_mut().sync_state();
            self.textures.clear();
            self.status = format!("Trimmed transparent bounds: {ow}×{oh} → {nw}×{nh}");
        } else {
            self.status = "No transparent outer margins to trim".to_string();
        }
    }

    /// Magic Eraser preview: highlights pixels that would be erased without actually erasing them.
    pub fn magic_eraser_preview_at(&mut self, raw_doc_pos: Vec2) {
        let Some((layer, index)) = canvas::hit_test(self, raw_doc_pos) else {
            self.status = "Magic Eraser: click a bitmap to erase matching color".to_string();
            return;
        };
        let is_bitmap = matches!(
            self.doc().page().layers[layer].objects[index].kind,
            Shape::Bitmap { .. }
        );
        if !is_bitmap {
            self.status =
                "Magic Eraser operates on bitmaps — rasterize or select a bitmap first".to_string();
            return;
        }
        let tol = (self.wand_tolerance as i32) * 3;
        let contiguous = self.wand_contiguous;
        let mut preview_count = 0usize;
        if let Some(obj) = self
            .doc_mut()
            .page_mut()
            .layers
            .get_mut(layer)
            .and_then(|l| l.objects.get_mut(index))
            && let Shape::Bitmap {
                at,
                size,
                pixel_size,
                pixels,
            } = &mut obj.kind
        {
            let pw = (pixel_size.x.round() as usize).max(1);
            let ph = (pixel_size.y.round() as usize).max(1);
            if pixels.len() >= pw * ph * 4 {
                let rel_x =
                    ((raw_doc_pos.x - at.x) / size.x.max(1e-3) * pw as f32).floor() as isize;
                let rel_y =
                    ((raw_doc_pos.y - at.y) / size.y.max(1e-3) * ph as f32).floor() as isize;
                let sx = rel_x.clamp(0, pw as isize - 1) as usize;
                let sy = rel_y.clamp(0, ph as isize - 1) as usize;
                let seed_off = (sy * pw + sx) * 4;
                let seed = [
                    pixels[seed_off],
                    pixels[seed_off + 1],
                    pixels[seed_off + 2],
                    pixels[seed_off + 3],
                ];
                let mut mask = vec![false; pw * ph];
                if contiguous {
                    let mut queue = std::collections::VecDeque::new();
                    mask[sy * pw + sx] = true;
                    queue.push_back((sx, sy));
                    while let Some((x, y)) = queue.pop_front() {
                        let neighbors = [
                            x.checked_sub(1).map(|nx| (nx, y)),
                            (x + 1 < pw).then_some((x + 1, y)),
                            y.checked_sub(1).map(|ny| (x, ny)),
                            (y + 1 < ph).then_some((x, y + 1)),
                        ];
                        for (nx, ny) in neighbors.into_iter().flatten() {
                            let idx = ny * pw + nx;
                            if mask[idx] {
                                continue;
                            }
                            let off = idx * 4;
                            let diff = (pixels[off] as i32 - seed[0] as i32).abs()
                                + (pixels[off + 1] as i32 - seed[1] as i32).abs()
                                + (pixels[off + 2] as i32 - seed[2] as i32).abs()
                                + (pixels[off + 3] as i32 - seed[3] as i32).abs();
                            if diff <= tol {
                                mask[idx] = true;
                                queue.push_back((nx, ny));
                            }
                        }
                    }
                } else {
                    for (idx, m) in mask.iter_mut().enumerate() {
                        let off = idx * 4;
                        let diff = (pixels[off] as i32 - seed[0] as i32).abs()
                            + (pixels[off + 1] as i32 - seed[1] as i32).abs()
                            + (pixels[off + 2] as i32 - seed[2] as i32).abs()
                            + (pixels[off + 3] as i32 - seed[3] as i32).abs();
                        if diff <= tol {
                            *m = true;
                        }
                    }
                }
                for (idx, &hit) in mask.iter().enumerate() {
                    if hit {
                        let off = idx * 4;
                        pixels[off] = 255;
                        pixels[off + 1] = 0;
                        pixels[off + 2] = 0;
                        pixels[off + 3] = 128;
                        preview_count += 1;
                    }
                }
            }
        }
        if preview_count > 0 {
            self.doc_mut().page_mut().sync_state();
            self.textures.clear();
            self.status = format!(
                "Magic Eraser preview: {preview_count} pixel(s) would be erased (tolerance {}, {})",
                self.wand_tolerance,
                if contiguous { "contiguous" } else { "global" }
            );
        }
    }

    pub fn trigger_pwa_install(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            use wasm_bindgen::JsCast;
            if let Some(w) = web_sys::window() {
                if let Ok(f) = js_sys::Reflect::get(
                    &w,
                    &wasm_bindgen::JsValue::from_str("__firecraftInstallPwa"),
                ) && let Some(func) = f.dyn_ref::<js_sys::Function>()
                {
                    let res = func.call0(&w);
                    if res.ok().and_then(|v| v.as_bool()).unwrap_or(false) {
                        self.status = "Opened browser install prompt for FireCraft".to_string();
                        return;
                    }
                }
            }
        }
        self.show_pwa_install_dialog = true;
        self.status = "Install FireCraft via your browser's Install App / Add to Home Screen menu"
            .to_string();
    }

    pub fn navigate_or_open_version(&self, url: &str) {
        #[cfg(target_arch = "wasm32")]
        {
            if let Some(w) = web_sys::window() {
                if w.location().set_href(url).is_ok() {
                    return;
                }
            }
        }
        self.open_external_url(url);
    }

    pub fn open_update_release_page(&self) {
        let url = self
            .update_release_url
            .as_deref()
            .unwrap_or("https://github.com/aliasfoxkde/FireCraft/releases/latest");
        self.open_external_url(url);
    }

    /// Download the latest release asset for the current platform and launch it.
    /// Falls back to opening the releases page if the asset cannot be determined.
    pub fn download_and_install_update(&mut self) {
        #[cfg(target_arch = "wasm32")]
        {
            // PWA: delegate to the service worker update flow.
            self.apply_pwa_update();
            return;
        }

        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(tag) = &self.update_latest_version else {
                self.update_status = "No update available to download.".to_string();
                return;
            };

            // Determine the platform-specific asset name.
            let asset_name = {
                #[cfg(target_os = "windows")]
                {
                    format!("FireCraft-{}-x86_64.msi", tag.trim_start_matches('v'))
                }
                #[cfg(target_os = "macos")]
                {
                    format!(
                        "FireCraft-{}-macos-universal.dmg",
                        tag.trim_start_matches('v')
                    )
                }
                #[cfg(target_os = "linux")]
                {
                    format!(
                        "FireCraft-{}-linux-x86_64.AppImage",
                        tag.trim_start_matches('v')
                    )
                }
                #[cfg(not(any(target_os = "windows", target_os = "macos", target_os = "linux")))]
                {
                    String::new()
                }
            };

            if asset_name.is_empty() {
                self.update_status = "Unsupported platform for in-app update.".to_string();
                self.open_update_release_page();
                return;
            }

            let download_url = format!(
                "https://github.com/aliasfoxkde/FireCraft/releases/download/{}/{}",
                tag, asset_name
            );
            self.update_download_url = Some(download_url.clone());
            self.update_status = format!("Downloading {asset_name}…");

            // Download to a temporary file.
            let temp_dir = std::env::temp_dir();
            let dest = temp_dir.join(&asset_name);

            let mut cmd = std::process::Command::new("curl");
            cmd.args(["-fsSL", "--max-time", "120", "-o"]);
            cmd.arg(&dest);
            cmd.arg(&download_url);
            #[cfg(target_os = "windows")]
            {
                use std::os::windows::process::CommandExt;
                cmd.creation_flags(0x0800_0000);
            }

            match cmd.output() {
                Ok(out) if out.status.success() => {
                    self.update_status = format!("Download complete: {}", dest.display());
                    self.update_download_progress = Some(1.0);

                    // Launch the installer.
                    #[cfg(target_os = "windows")]
                    {
                        let _ = std::process::Command::new("msiexec")
                            .args(["/i", dest.to_str().unwrap_or_default()])
                            .spawn();
                    }
                    #[cfg(target_os = "macos")]
                    {
                        let _ = std::process::Command::new("open").arg(&dest).spawn();
                    }
                    #[cfg(target_os = "linux")]
                    {
                        // Make executable and run.
                        let _ = std::process::Command::new("chmod")
                            .args(["+x", dest.to_str().unwrap_or_default()])
                            .output();
                        let _ = std::process::Command::new(&dest).spawn();
                    }
                }
                _ => {
                    self.update_status = "Download failed. Opening releases page.".to_string();
                    self.open_update_release_page();
                }
            }
        }
    }

    /// Keep System Theme tracking the OS while the app runs: egui
    /// reports the OS light/dark mode live (including in the browser, where
    /// the registry read cannot work), so re-resolve whenever it flips.
    pub fn sync_system_theme(&mut self) {
        if self.theme_mode != ThemeMode::System {
            return;
        }
        let Some(system) = self.ctx.system_theme() else {
            return;
        };
        let want_dark = system == egui::Theme::Dark;
        if want_dark != self.palette.is_dark() {
            self.palette = if want_dark { theme::DARK } else { theme::LIGHT };
        }
    }

    pub fn set_theme(&mut self, mode: ThemeMode) {
        self.theme_mode = mode;
        self.palette = theme::resolve(mode, &self.custom_palette);
        self.status = format!("Theme: {}", mode.label());
    }

    /// Apply a tweaked custom palette to the app and switch to Custom mode.
    pub fn apply_custom_palette(&mut self, palette: Palette) {
        self.custom_palette = palette;
        self.theme_mode = ThemeMode::Custom;
        self.palette = palette;
        self.status = "Theme: Custom".to_string();
    }
}

impl eframe::App for FireCraft {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        self.font_catalog.sync_to_egui(ui.ctx());
        crate::layout::show(ui, self);
        let ctx = ui.ctx().clone();
        let now = ctx.input(|i| i.time);
        crate::persistence::maybe_persist(self, now);
        if crate::persistence::has_pending_changes(self, now) {
            ctx.request_repaint_after(std::time::Duration::from_millis(250));
        }
    }

    fn on_exit(&mut self, _gl: Option<&glow::Context>) {
        // Flush the workspace snapshot once, at quit, so nothing is lost.
        crate::panels::code_workspace::flush_hybrid_editor_before_shutdown(
            &mut self.code_workspace,
        );
        crate::persistence::save(self);
    }

    /// Keep the native backbuffer the same dark tone as the workspace. Without this the default
    /// light clear color can appear for a frame on Windows when the window is resized (entering or
    /// leaving full-screen) or when DWM re-composites after an app switch.
    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        let p = self.palette.bg;
        [
            p.r() as f32 / 255.0,
            p.g() as f32 / 255.0,
            p.b() as f32 / 255.0,
            1.0,
        ]
    }
}

#[cfg(not(target_arch = "wasm32"))]
fn open_in_default_app(path: &std::path::Path) {
    // Tests must never launch the user's browser: the menu harness triggers every
    // row, including File > Preview in Browser.
    if cfg!(test) {
        return;
    }
    #[cfg(target_os = "windows")]
    {
        let _ = std::process::Command::new("cmd")
            .args(["/C", "start", "", &path.to_string_lossy()])
            .spawn();
    }
    #[cfg(target_os = "macos")]
    {
        let _ = std::process::Command::new("open").arg(path).spawn();
    }
    #[cfg(all(unix, not(target_os = "macos")))]
    {
        let _ = std::process::Command::new("xdg-open").arg(path).spawn();
    }
    #[cfg(target_arch = "wasm32")]
    let _ = path;
}

fn point_in_polygon(pt: Vec2, poly: &[Vec2]) -> bool {
    if poly.len() < 3 {
        return false;
    }
    let mut inside = false;
    let mut j = poly.len() - 1;
    for i in 0..poly.len() {
        let pi = poly[i];
        let pj = poly[j];
        let intersects = ((pi.y > pt.y) != (pj.y > pt.y))
            && (pt.x < (pj.x - pi.x) * (pt.y - pi.y) / (pj.y - pi.y + 1e-6) + pi.x);
        if intersects {
            inside = !inside;
        }
        j = i;
    }
    inside
}

#[cfg(test)]
#[path = "app/tests/mod.rs"]
mod tests;
