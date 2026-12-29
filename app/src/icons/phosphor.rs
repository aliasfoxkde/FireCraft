//! Phosphor Regular icon-font glyph mapping for consistent, crisp iconography
//! across the tools rail, main toolbar, and panels.

use super::Icon;

pub(super) fn glyph(icon: Icon) -> Option<&'static str> {
    Some(match icon {
        Icon::New => "\u{E236}",
        Icon::Open | Icon::Folder => "\u{E256}",
        Icon::Save => "\u{E248}",
        // Custom CS6 vector icons in draw_legacy for crisp dark-theme Main Toolbar parity.
        Icon::Import | Icon::Export => return None,
        // No printer glyph in the bundled subset: fall through to draw_legacy.
        Icon::Print => return None,
        Icon::Cut => "\u{EAE0}",
        Icon::Copy => "\u{E1CA}",
        Icon::Paste => "\u{E196}",
        Icon::Duplicate => "\u{E466}",
        Icon::Group
        | Icon::Ungroup
        | Icon::Mask
        | Icon::Unmask
        | Icon::AttachTextToPath
        | Icon::AlignMenu => return None,
        Icon::Undo => "\u{E038}",
        Icon::Redo => "\u{E036}",
        Icon::Select => "\u{E1DC}",
        Icon::Subselect | Icon::Hotspot => "\u{E7C8}",
        Icon::Scale => "\u{E0A2}",
        Icon::Marquee => "\u{E69A}",
        // Custom vector Lasso / PolygonLasso loops read much more clearly than
        // Phosphor's square selection glyph.
        Icon::Lasso | Icon::PolygonLasso => return None,
        Icon::Wand => "\u{E6B6}",
        Icon::Crop | Icon::Slice => "\u{E1D4}",
        Icon::Hand => "\u{E298}",
        Icon::Zoom => "\u{E30C}",
        Icon::ZoomIn => "\u{E310}",
        Icon::ZoomOut => "\u{E30E}",
        Icon::Fit => "\u{E09A}",
        Icon::Brush => "\u{E6F0}",
        Icon::Pencil => "\u{E3B4}",
        Icon::Eraser => "\u{E21E}",
        Icon::Stamp => "\u{EA48}",
        Icon::Line => "\u{E6D2}",
        Icon::Rectangle | Icon::Rounded => "\u{E3F0}",
        Icon::Ellipse => "\u{E18A}",
        Icon::Polygon => "\u{E2AE}",
        Icon::Star => "\u{E46A}",
        Icon::Pen => "\u{E3AC}",
        // Custom vector Bezier curve with anchor squares reads cleanly vs Brush.
        Icon::VectorPath => return None,
        Icon::Knife => "\u{E636}",
        Icon::Text => "\u{E48A}",
        Icon::Picker => "\u{E568}",
        Icon::Fill => "\u{E392}",
        Icon::Gradient => "\u{EB42}",
        Icon::Blur => "\u{E210}",
        Icon::Sharpen | Icon::Dodge => "\u{E472}",
        Icon::Burn => "\u{E18C}",
        // Custom CS6 vector icons in draw_legacy for distinct z-order and transform clarity.
        Icon::BringFront
        | Icon::BringForward
        | Icon::SendBackward
        | Icon::SendBack
        | Icon::RotateCCW
        | Icon::RotateCW
        | Icon::FlipH
        | Icon::FlipV => return None,
        Icon::Eye => "\u{E220}",
        Icon::EyeOff => "\u{E224}",
        Icon::Lock => "\u{E2FA}",
        Icon::Unlock => "\u{E306}",
        Icon::Trash => "\u{E4A6}",
        Icon::StateFirst => "\u{E5A4}",
        Icon::StatePrev => "\u{E138}",
        Icon::StatePlay => "\u{E3D0}",
        Icon::StatePause => "\u{E39E}",
        Icon::StateNext => "\u{E13A}",
        Icon::StateLast => "\u{E5A6}",
        Icon::StateStop => return None,
        Icon::Swap => "\u{E83C}",
        Icon::SquareHalf => "\u{E462}",
        Icon::DropSlash => "\u{E954}",
        Icon::CornersOut => "\u{E1D0}",
        Icon::AiChat => "\u{E176}",
        Icon::AiMemory => "\u{E610}",
        // Custom crisp vector icons in draw_legacy:
        Icon::AiImage | Icon::CodeNotebook | Icon::CodeEdit | Icon::Terminal => return None,
    })
}
