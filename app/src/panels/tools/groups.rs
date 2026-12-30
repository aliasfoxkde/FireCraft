//! Tool group definitions: CS6's six tool categories, grouped tools with flyout triangles,
//! Auto Shape controls, and the pinned color/display footer.

use super::*;

#[derive(Clone, Copy)]
pub struct ToolSpec {
    pub icon: icons::Icon,
    pub tool: Tool,
    pub tip: &'static str,
}

pub struct ToolGroup {
    pub name: &'static str,
    pub members: &'static [ToolSpec],
}

impl ToolGroup {
    fn leader(&self) -> ToolSpec {
        self.members[0]
    }

    pub fn displayed(&self, active: Tool) -> ToolSpec {
        self.members
            .iter()
            .copied()
            .find(|spec| spec.tool == active)
            .unwrap_or_else(|| self.leader())
    }

    pub fn contains(&self, tool: Tool) -> bool {
        self.members.iter().any(|spec| spec.tool == tool)
    }
}

pub struct ToolSection {
    pub name: &'static str,
    pub groups: &'static [ToolGroup],
}

const fn spec(icon: icons::Icon, tool: Tool, tip: &'static str) -> ToolSpec {
    ToolSpec { icon, tool, tip }
}

pub static SECTIONS: &[ToolSection] = &[
    ToolSection {
        name: "SELECT",
        groups: &[
            ToolGroup {
                name: "Pointer",
                members: &[
                    spec(
                        icons::Icon::Select,
                        Tool::Select,
                        "Pointer (V) — select and move",
                    ),
                    spec(
                        icons::Icon::FlipH,
                        Tool::Mirror,
                        "Mirror — flip selected raster or vector object",
                    ),
                ],
            },
            ToolGroup {
                name: "Subselection",
                members: &[spec(
                    icons::Icon::Subselect,
                    Tool::Subselect,
                    "Subselection (A) — edit path nodes",
                )],
            },
            ToolGroup {
                name: "Scale",
                members: &[
                    spec(icons::Icon::Scale, Tool::Scale, "Scale / Transform (Q)"),
                    spec(icons::Icon::Scale, Tool::Skew, "Skew (Q) — drag to shear"),
                    spec(
                        icons::Icon::Scale,
                        Tool::Distort,
                        "Distort (Q) — drag a corner",
                    ),
                    spec(
                        icons::Icon::Slice,
                        Tool::NineSlice,
                        "9-Slice Scaling (Q) — drag the slice guides",
                    ),
                ],
            },
            ToolGroup {
                name: "Crop",
                members: &[
                    spec(
                        icons::Icon::Crop,
                        Tool::Crop,
                        "Crop (C) — drag to crop the canvas",
                    ),
                    spec(icons::Icon::Fit, Tool::Fit, "Fit in Window (Ctrl+Alt+0)"),
                ],
            },
        ],
    },
    ToolSection {
        name: "BITMAP",
        groups: &[
            ToolGroup {
                name: "Marquee",
                members: &[
                    spec(icons::Icon::Marquee, Tool::Marquee, "Marquee Select (M)"),
                    spec(icons::Icon::Ellipse, Tool::OvalMarquee, "Oval Marquee"),
                ],
            },
            ToolGroup {
                name: "Lasso",
                members: &[
                    spec(icons::Icon::Lasso, Tool::Lasso, "Lasso tool (L)"),
                    spec(
                        icons::Icon::PolygonLasso,
                        Tool::PolygonLasso,
                        "Polygon Lasso tool (L)",
                    ),
                ],
            },
            ToolGroup {
                name: "Magic Wand",
                members: &[spec(icons::Icon::Wand, Tool::Wand, "Magic Wand (W)")],
            },
            ToolGroup {
                name: "Brush",
                members: &[spec(icons::Icon::Brush, Tool::Brush, "Brush (B)")],
            },
            ToolGroup {
                name: "Pencil",
                members: &[spec(
                    icons::Icon::Pencil,
                    Tool::Pencil,
                    "Pencil (B — cycles with Brush)",
                )],
            },
            ToolGroup {
                name: "Eraser",
                members: &[spec(icons::Icon::Eraser, Tool::Eraser, "Eraser (E)")],
            },
            ToolGroup {
                name: "Blur / Sharpen / Retouch",
                members: &[
                    spec(icons::Icon::Blur, Tool::Blur, "Blur"),
                    spec(icons::Icon::Sharpen, Tool::Sharpen, "Sharpen"),
                    spec(icons::Icon::Dodge, Tool::Dodge, "Dodge — lighten"),
                    spec(icons::Icon::Burn, Tool::Burn, "Burn — darken"),
                    spec(
                        icons::Icon::Dodge,
                        Tool::Smudge,
                        "Smudge — pull pixels along the drag",
                    ),
                ],
            },
            ToolGroup {
                name: "Rubber Stamp",
                members: &[
                    spec(
                        icons::Icon::Stamp,
                        Tool::Stamp,
                        "Rubber Stamp (S) — duplicate at cursor",
                    ),
                    spec(
                        icons::Icon::Fill,
                        Tool::ReplaceColor,
                        "Replace Color — click a fill to find/replace it",
                    ),
                    spec(
                        icons::Icon::Eye,
                        Tool::RedEye,
                        "Red Eye Removal — correct red-dominant pixels",
                    ),
                ],
            },
        ],
    },
    ToolSection {
        name: "VECTOR",
        // CS6 visible order: Line | Pen / Auto Shapes | Text / Freeform | Knife.
        groups: &[
            ToolGroup {
                name: "Line",
                members: &[spec(icons::Icon::Line, Tool::Line, "Line (N)")],
            },
            ToolGroup {
                name: "Pen",
                members: &[
                    spec(
                        icons::Icon::Pen,
                        Tool::Path,
                        "Pen tool (P) — click points; double-click or Enter finishes",
                    ),
                    spec(
                        icons::Icon::VectorPath,
                        Tool::VectorPath,
                        "Vector Path tool (P) — freehand draw a vector path",
                    ),
                    spec(
                        icons::Icon::Redo,
                        Tool::RedrawPath,
                        "Redraw Path tool (P) — drag across a selected path to redraw it",
                    ),
                ],
            },
            ToolGroup {
                name: "Shapes",
                members: &[
                    spec(
                        icons::Icon::Rectangle,
                        Tool::Rectangle,
                        "Rectangle tool (U)",
                    ),
                    spec(icons::Icon::Ellipse, Tool::Ellipse, "Ellipse tool (U)"),
                    spec(icons::Icon::Polygon, Tool::Polygon, "Polygon tool (U)"),
                    spec(
                        icons::Icon::Rounded,
                        Tool::RoundedRect,
                        "Rounded Rectangle (U)",
                    ),
                    spec(icons::Icon::Star, Tool::Star, "Star (U)"),
                ],
            },
            ToolGroup {
                name: "Text",
                members: &[
                    spec(icons::Icon::Text, Tool::Text, "Text (T) — horizontal type"),
                    spec(
                        icons::Icon::Text,
                        Tool::VerticalText,
                        "Vertical Text (T) — stacked vertical type",
                    ),
                    spec(
                        icons::Icon::Pen,
                        Tool::TextOnPath,
                        "Text on Path (T) — attach type along any vector path",
                    ),
                    spec(
                        icons::Icon::Rectangle,
                        Tool::AreaText,
                        "Area Text (T) — multi-line text frame",
                    ),
                ],
            },
            ToolGroup {
                name: "Freeform",
                members: &[
                    spec(
                        icons::Icon::Pencil,
                        Tool::Freeform,
                        "Freeform tool (O) — draw or push vector paths",
                    ),
                    spec(
                        icons::Icon::Subselect,
                        Tool::ReshapeArea,
                        "Reshape Area tool (O) — reshape path vertices smoothly",
                    ),
                    spec(
                        icons::Icon::Subselect,
                        Tool::PathScrubberAdd,
                        "Path Scrubber tool - additive (O) — widen stroke along path",
                    ),
                    spec(
                        icons::Icon::Eraser,
                        Tool::PathScrubberSub,
                        "Path Scrubber tool - subtractive (O) — narrow stroke along path",
                    ),
                ],
            },
            ToolGroup {
                name: "Knife",
                members: &[
                    spec(
                        icons::Icon::Knife,
                        Tool::Knife,
                        "Knife (Y) — straight cut across vector paths",
                    ),
                    spec(
                        icons::Icon::Pencil,
                        Tool::FreehandKnife,
                        "Freehand Knife (Y) — curved cut across vector paths",
                    ),
                    spec(
                        icons::Icon::Subselect,
                        Tool::Scissors,
                        "Scissors (Y) — click a path to split at that point",
                    ),
                    spec(
                        icons::Icon::Eraser,
                        Tool::PathEraser,
                        "Path Eraser (Y) — slice and remove vector segments",
                    ),
                ],
            },
        ],
    },
    ToolSection {
        name: "WEB",
        groups: &[
            ToolGroup {
                name: "Hotspot",
                members: &[spec(
                    icons::Icon::Hotspot,
                    Tool::Hotspot,
                    "Rectangle Hotspot (J)",
                )],
            },
            ToolGroup {
                name: "Slice",
                members: &[spec(icons::Icon::Slice, Tool::Slice, "Rectangle Slice (K)")],
            },
        ],
    },
    ToolSection {
        name: "COLORS",
        groups: &[
            ToolGroup {
                name: "Color Picker",
                members: &[spec(
                    icons::Icon::Picker,
                    Tool::Picker,
                    "Color Picker / Eyedropper (I)",
                )],
            },
            ToolGroup {
                name: "Paint Bucket / Gradient",
                members: &[
                    spec(icons::Icon::Fill, Tool::Fill, "Paint Bucket (G)"),
                    spec(icons::Icon::Gradient, Tool::Gradient, "Gradient (G)"),
                ],
            },
        ],
    },
    ToolSection {
        name: "VIEW",
        groups: &[
            ToolGroup {
                name: "Hand",
                members: &[spec(
                    icons::Icon::Hand,
                    Tool::Hand,
                    "Hand (H) — scroll canvas",
                )],
            },
            ToolGroup {
                name: "Zoom",
                members: &[spec(
                    icons::Icon::Zoom,
                    Tool::Zoom,
                    "Zoom (Z) — click to zoom in, Alt+click out",
                )],
            },
        ],
    },
];
