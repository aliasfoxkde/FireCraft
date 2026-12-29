//! Left tool palette: CS6's six tool categories, grouped tools with flyout triangles,
//! Auto Shape controls, and the pinned color/display footer.

use super::*;

#[derive(Clone, Copy)]
struct ToolSpec {
    icon: icons::Icon,
    tool: Tool,
    tip: &'static str,
}

struct ToolGroup {
    name: &'static str,
    members: &'static [ToolSpec],
}

impl ToolGroup {
    fn leader(&self) -> ToolSpec {
        self.members[0]
    }

    fn displayed(&self, active: Tool) -> ToolSpec {
        self.members
            .iter()
            .copied()
            .find(|spec| spec.tool == active)
            .unwrap_or_else(|| self.leader())
    }

    fn contains(&self, tool: Tool) -> bool {
        self.members.iter().any(|spec| spec.tool == tool)
    }
}

struct ToolSection {
    name: &'static str,
    groups: &'static [ToolGroup],
}

const fn spec(icon: icons::Icon, tool: Tool, tip: &'static str) -> ToolSpec {
    ToolSpec { icon, tool, tip }
}

static SECTIONS: &[ToolSection] = &[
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

/// Ordered tool entries used by compact responsive tool shelves and overflow menus.
/// This view is derived from the same grouped registry as the desktop palette.
pub fn mobile_tool_specs() -> impl Iterator<Item = (Tool, icons::Icon, &'static str, &'static str)>
{
    SECTIONS.iter().flat_map(|section| {
        section.groups.iter().flat_map(move |group| {
            group
                .members
                .iter()
                .map(move |entry| (entry.tool, entry.icon, entry.tip, section.name))
        })
    })
}

fn all_groups() -> Vec<&'static ToolGroup> {
    SECTIONS
        .iter()
        .flat_map(|section| section.groups.iter())
        .collect()
}

/// Uniform active/hover chrome shared across every button in the Tools rail
/// (main tool groups, screen-mode buttons, slice visibility toggles, and bottom rail buttons).
fn paint_tool_selection_chrome(
    painter: &egui::Painter,
    rect: Rect,
    active: bool,
    hovered: bool,
    visuals: &egui::Visuals,
) {
    const RADIUS: f32 = 2.0;
    if active {
        painter.rect_filled(rect, RADIUS, visuals.selection.bg_fill);
        painter.rect_stroke(
            rect,
            RADIUS,
            Stroke::new(1.0, visuals.selection.stroke.color),
            egui::StrokeKind::Inside,
        );
    } else if hovered {
        painter.rect_filled(rect, RADIUS, visuals.widgets.hovered.bg_fill);
        painter.rect_stroke(
            rect,
            RADIUS,
            Stroke::new(1.0, visuals.widgets.hovered.bg_stroke.color),
            egui::StrokeKind::Inside,
        );
    }
}

fn palette_tool_button(
    ui: &mut Ui,
    spec: ToolSpec,
    active: bool,
    flyout: bool,
    compact: bool,
) -> (egui::Response, egui::Rect) {
    let p = ui.visuals().clone();
    let side = if compact { 20.0 } else { 24.0 };
    let size = Vec2::new(side, side);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if ui.is_rect_visible(rect) {
        paint_tool_selection_chrome(ui.painter(), rect, active, response.hovered(), &p);
        let color = if active {
            Color32::WHITE
        } else {
            p.text_color()
        };
        icons::draw(ui.painter(), rect, spec.icon, color, 1.35);
        // CS6 corner flyout triangle marks an expandable tool group.
        if flyout {
            let a = pos2(rect.right() - 6.5, rect.bottom() - 1.5);
            ui.painter().add(egui::Shape::convex_polygon(
                vec![a, pos2(a.x + 5.0, a.y), pos2(a.x + 5.0, a.y - 5.0)],
                if active {
                    Color32::WHITE.gamma_multiply(0.85)
                } else {
                    p.weak_text_color()
                },
                Stroke::NONE,
            ));
        }
    }
    (response, rect)
}

fn flyout_corner_hit(rect: Rect, pointer: egui::Pos2) -> bool {
    let corner_hit_size = (rect.width().min(rect.height()) * 0.32).clamp(6.0, 7.0);
    pointer.x >= rect.right() - corner_hit_size && pointer.y >= rect.bottom() - corner_hit_size
}

fn tool_has_vector_options(tool: Tool) -> bool {
    matches!(tool, Tool::Polygon | Tool::Star)
}

fn vector_options(ui: &mut Ui, app: &mut FireCraft, compact: bool) {
    let p = app.palette;
    ui.add_space(if compact { 1.0 } else { 2.0 });
    let mut sides = app.polygon_sides;
    let mut percent = app.star_ratio * 100.0;
    if compact {
        // One narrow row keeps the Auto Shape controls visible without pushing the
        // Colors and View categories out of a 960x640 dock.
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
            ui.label(RichText::new("S").small().color(p.text_dim));
            ui.add(
                egui::DragValue::new(&mut sides)
                    .speed(1.0)
                    .range(3..=24)
                    .max_decimals(0),
            )
            .on_hover_text("Polygon / Star point count");
            if app.tool == Tool::Star {
                ui.label(RichText::new("★").small().color(p.text_dim));
                ui.add(
                    egui::DragValue::new(&mut percent)
                        .speed(1.0)
                        .range(10.0..=100.0)
                        .suffix("%")
                        .max_decimals(0),
                )
                .on_hover_text("Star inner radius percentage");
            }
        });
    } else {
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(if app.tool == Tool::Star {
                    "Points"
                } else {
                    "Sides"
                })
                .small()
                .color(p.text_dim),
            );
            ui.add(
                egui::DragValue::new(&mut sides)
                    .speed(1.0)
                    .range(3..=24)
                    .max_decimals(0),
            )
            .on_hover_text("Polygon / Star point count");
        });
        if app.tool == Tool::Star {
            ui.horizontal(|ui| {
                ui.label(RichText::new("Inner").small().color(p.text_dim));
                ui.add(
                    egui::DragValue::new(&mut percent)
                        .speed(1.0)
                        .range(10.0..=100.0)
                        .suffix("%")
                        .max_decimals(0),
                )
                .on_hover_text("Star inner radius as a percentage of the outer radius");
            });
        }
        ui.label(RichText::new("Drag to draw").small().color(p.text_dim))
            .on_hover_text("Drag a shape on canvas; the amber diamond adjusts it.");
    }
    app.polygon_sides = sides;
    app.star_ratio = percent / 100.0;
}

pub fn tools_panel_body(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let width = ui.available_width();
    let narrow = tool_categories_are_abbreviated(width);
    let compact = width < 50.0;
    let columns = tool_grid_columns(width);
    let mut open_flyout: Option<(usize, egui::Pos2)> = None;
    let mut flat_index = 0usize;

    for (sec_idx, section) in SECTIONS.iter().enumerate() {
        if sec_idx > 0 {
            ui.add_space(if compact { 2.0 } else { 4.0 });
            let (sep_r, _) =
                ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
            let y = sep_r.center().y.round() + 0.5;
            ui.painter().line_segment(
                [pos2(sep_r.left() + 2.0, y), pos2(sep_r.right() - 2.0, y)],
                Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
            );
        }
        ui.add_space(if compact { 2.0 } else { 3.0 });
        let band_h = if compact { 14.0 } else { 15.0 };
        let (band, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), band_h), Sense::hover());
        response.on_hover_text(section_hover_text(section.name));
        let title = section_title(section.name, narrow);
        ui.painter().text(
            pos2(band.center().x, band.center().y),
            egui::Align2::CENTER_CENTER,
            title,
            egui::FontId::proportional(11.0),
            p.text_dim,
        );
        ui.add_space(if compact { 1.0 } else { 2.0 });

        if section.name == "VIEW" && !narrow {
            // CS6 3-button Screen Mode row above Hand / Zoom:
            // Standard Screen Mode | Full Screen with Menus | Full Screen Mode.
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
                let btn_w = ((ui.available_width() - 4.0) / 3.0).clamp(14.0, 18.0);
                for (mode_idx, tip) in [
                    (0u8, "Standard Screen Mode"),
                    (1u8, "Full Screen with Menus Mode (Tab / F4)"),
                    (2u8, "Full Screen Mode (F11)"),
                ] {
                    let is_active = match mode_idx {
                        0 => !app.full_screen_canvas && !app.window_fullscreen,
                        1 => app.full_screen_canvas && !app.window_fullscreen,
                        _ => app.window_fullscreen,
                    };
                    let (rect, resp) =
                        ui.allocate_exact_size(Vec2::new(btn_w, 16.0), Sense::click());
                    let visuals = ui.visuals().clone();
                    let painter = ui.painter();
                    paint_tool_selection_chrome(painter, rect, is_active, resp.hovered(), &visuals);
                    let fg = if is_active {
                        Color32::WHITE
                    } else {
                        p.text_dim
                    };
                    let inner = rect.shrink(3.0);
                    painter.rect_stroke(inner, 0.0, Stroke::new(1.0, fg), egui::StrokeKind::Inside);
                    if mode_idx == 0 {
                        // Standard: title bar + inner window box
                        painter.line_segment(
                            [
                                pos2(inner.left(), inner.top() + 3.0),
                                pos2(inner.right(), inner.top() + 3.0),
                            ],
                            Stroke::new(1.0, fg),
                        );
                        painter.rect_stroke(
                            inner.shrink2(Vec2::new(2.0, 4.0)),
                            0.0,
                            Stroke::new(0.8, fg),
                            egui::StrokeKind::Inside,
                        );
                    } else if mode_idx == 1 {
                        // Full Screen with Menus: top menu bar line
                        painter.line_segment(
                            [
                                pos2(inner.left(), inner.top() + 2.5),
                                pos2(inner.right(), inner.top() + 2.5),
                            ],
                            Stroke::new(1.2, fg),
                        );
                    }
                    if resp.on_hover_text(tip).clicked() {
                        match mode_idx {
                            0 => {
                                if app.window_fullscreen {
                                    app.toggle_window_fullscreen();
                                }
                                if app.full_screen_canvas {
                                    app.toggle_full_screen_canvas();
                                }
                                app.status = "Standard Screen Mode".to_string();
                            }
                            1 => {
                                if app.window_fullscreen {
                                    app.toggle_window_fullscreen();
                                }
                                if !app.full_screen_canvas {
                                    app.toggle_full_screen_canvas();
                                }
                                app.status = "Full Screen Canvas Mode (Tab)".to_string();
                            }
                            _ => {
                                app.toggle_window_fullscreen();
                            }
                        }
                    }
                }
            });
            ui.add_space(2.0);
        }

        let mut cells: Vec<Option<&ToolGroup>> = section.groups.iter().map(Some).collect();
        // Fill the grid row-major so the reading order matches CS6's left-to-right flow.
        let rows = cells.len().div_ceil(columns);
        for _ in cells.len()..rows * columns {
            cells.push(None);
        }
        for row in cells.chunks(columns) {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                for group in row {
                    let Some(group) = group else {
                        continue;
                    };
                    let group_index = flat_index;
                    flat_index += 1;
                    let shown = group.displayed(app.tool);
                    let active = group.contains(app.tool);
                    let flyout = group.members.len() > 1
                        || matches!(
                            group.name,
                            "Hotspot" | "Magic Wand" | "Brush" | "Pencil" | "Eraser" | "Line"
                        );
                    let (response, rect) =
                        palette_tool_button(ui, shown, active, flyout, compact);
                    let tip = if flyout && group.members.len() > 1 {
                        let n = group.members.len();
                        format!(
                            "{} — {n} tools. Click the corner triangle, right-click, or press and hold for the group.",
                            group.name
                        )
                    } else if flyout {
                        format!(
                            "{} · {} — click corner triangle or right-click for presets.",
                            shown.tip, group.name
                        )
                    } else {
                        format!("{} · {}", shown.tip, group.name)
                    };
                    // The button paints only an icon: without an accessible name a
                    // screen reader sees an unlabeled button, and the headless tree
                    // cannot address it. The tooltip is the name.
                    let response = response.on_hover_text(&tip);
                    response.widget_info(|| {
                        egui::WidgetInfo::labeled(egui::Role::Button, true, &tip)
                    });
                    let corner_click = response
                        .interact_pointer_pos()
                        .is_some_and(|pos| flyout_corner_hit(rect, pos));
                    let flyout_x = if rect.right() + 190.0 > ui.ctx().content_rect().right() {
                        (rect.left() - 190.0).max(4.0)
                    } else {
                        rect.right() + 2.0
                    };
                    // CS6 press-and-hold opens the group flyout without
                    // selecting the leader on release.
                    let hold_id = egui::Id::unique(("tool_hold", group_index));
                    let mut consumed_by_hold = false;
                    if flyout {
                        let now = ui.ctx().input(|i| i.time);
                        let (since, consumed) = ui
                            .ctx()
                            .data(|d| d.get_temp::<(f64, bool)>(hold_id).unwrap_or((now, false)));
                        if response.is_pointer_button_down_on() {
                            if now - since >= 0.35 && !consumed {
                                open_flyout = Some((
                                    group_index,
                                    pos2(flyout_x, rect.top() - 2.0),
                                ));
                                ui.ctx()
                                    .data_mut(|d| d.insert_temp(hold_id, (since, true)));
                            }
                            consumed_by_hold = consumed;
                        } else {
                            // Release frame: honor the consumed flag once so
                            // the leader is not selected after a hold-open.
                            consumed_by_hold = consumed;
                            ui.ctx().data_mut(|d| d.remove::<(f64, bool)>(hold_id));
                        }
                    }
                    if response.clicked() && !consumed_by_hold {
                        if flyout && corner_click {
                            open_flyout = Some((
                                group_index,
                                pos2(flyout_x, rect.top() - 2.0),
                            ));
                        } else if shown.tool == Tool::Fit {
                            app.fit_in_window();
                        } else {
                            app.set_tool(shown.tool);
                            app.status = format!("{} selected", shown.tool.name());
                        }
                    }
                    if flyout && response.secondary_clicked() {
                        open_flyout = Some((group_index, pos2(flyout_x, rect.top() - 2.0)));
                    }
                }
            });
        }
        if section.name == "VECTOR" && tool_has_vector_options(app.tool) {
            vector_options(ui, app, compact);
        }
        if section.name == "WEB" {
            let web_layout = |ui: &mut Ui, app: &mut FireCraft, side: f32| {
                for (show_val, icon, tip) in [
                    (false, icons::Icon::EyeOff, "Hide Slices and Hotspots"),
                    (true, icons::Icon::Slice, "Show Slices and Hotspots"),
                ] {
                    let active = app.show_slices == show_val;
                    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
                    if ui.is_rect_visible(rect) {
                        let visuals = ui.visuals().clone();
                        let painter = ui.painter();
                        paint_tool_selection_chrome(
                            painter,
                            rect,
                            active,
                            resp.hovered(),
                            &visuals,
                        );
                        let col = if active {
                            Color32::WHITE
                        } else {
                            app.palette.text_dim
                        };
                        icons::draw(painter, rect.shrink(3.0), icon, col, 1.0);
                    }
                    if resp.on_hover_text(tip).clicked() {
                        app.show_slices = show_val;
                        app.status = if show_val {
                            "Slices and Hotspots visible".to_string()
                        } else {
                            "Slices and Hotspots hidden".to_string()
                        };
                    }
                }
            };
            let side = if compact { 20.0 } else { 24.0 };
            if columns == 1 {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                    web_layout(ui, app, side);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                    web_layout(ui, app, side);
                });
            }
        }
        if section.name == "COLORS" && !narrow {
            ui.add_space(3.0);
            cs6_color_controls_in_rail(ui, app, p);
        }
    }

    ai_tools_section(ui, app, p, compact, narrow, columns);

    let opened_now = open_flyout.is_some();
    if let Some(open) = open_flyout {
        app.tool_flyout = Some(open);
    }
    tool_group_flyout(ui, app, opened_now);
}

/// Clean `AI` section at the bottom of the left tools rail: AI Chat, AI Memory,
/// and a grouped AI Image Tools flyout (Upscale, Expand, Edit/Inpaint, Remove BG).
fn ai_tools_section(
    ui: &mut Ui,
    app: &mut FireCraft,
    p: crate::theme::Palette,
    compact: bool,
    narrow: bool,
    columns: usize,
) {
    let side = if compact { 20.0 } else { 24.0 };
    let draw_rail_btn = |ui: &mut Ui,
                         icon: icons::Icon,
                         active: bool,
                         flyout: bool,
                         tip: &str|
     -> (egui::Response, Rect) {
        let (rect, resp) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        if ui.is_rect_visible(rect) {
            let visuals = ui.visuals().clone();
            let painter = ui.painter();
            paint_tool_selection_chrome(painter, rect, active, resp.hovered(), &visuals);
            let fg = if active { Color32::WHITE } else { p.text };
            icons::draw(painter, rect, icon, fg, 1.3);
            if flyout {
                let a = pos2(rect.right() - 6.5, rect.bottom() - 1.5);
                painter.add(egui::Shape::convex_polygon(
                    vec![a, pos2(a.x + 5.0, a.y), pos2(a.x + 5.0, a.y - 5.0)],
                    if active {
                        Color32::WHITE.gamma_multiply(0.85)
                    } else {
                        p.text_dim
                    },
                    Stroke::NONE,
                ));
            }
        }
        (resp.on_hover_text(tip), rect)
    };

    // ── CODE section (placed directly above AI): Notebook & Markdown Edit ──
    let show_notebook = app.code_workspace.extension_enabled("core.notebook");
    let show_diagram = app.code_workspace.extension_enabled("core.diagram-studio");
    let show_whiteboard = app.code_workspace.extension_enabled("core.whiteboard");
    let show_hybrid_editor = app.code_workspace.extension_enabled("core.hybrid-editor");
    let show_agentic_ide = app.code_workspace.extension_enabled("core.agentic-ide");
    let show_simple_sculpt3d = app
        .code_workspace
        .extension_enabled(super::simple_sculpt3d::EXTENSION_ID);
    let show_code_section = show_notebook
        || show_diagram
        || show_whiteboard
        || show_hybrid_editor
        || show_agentic_ide
        || show_simple_sculpt3d;
    let band_h = if compact { 14.0 } else { 15.0 };

    if show_code_section {
        ui.add_space(if compact { 2.0 } else { 4.0 });
        let (code_sep, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
        let cy = code_sep.center().y.round() + 0.5;
        ui.painter().line_segment(
            [
                pos2(code_sep.left() + 2.0, cy),
                pos2(code_sep.right() - 2.0, cy),
            ],
            Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
        );
        ui.add_space(if compact { 2.0 } else { 3.0 });
        let (code_band, code_band_resp) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), band_h), Sense::hover());
        code_band_resp.on_hover_text("Optional code and creative workspaces");
        ui.painter().text(
            pos2(code_band.center().x, code_band.center().y),
            egui::Align2::CENTER_CENTER,
            if narrow { "WS" } else { "WORKSPACES" },
            egui::FontId::proportional(11.0),
            p.text_dim,
        );
        ui.add_space(if compact { 1.0 } else { 2.0 });

        let nb_open = app.code_workspace.split_pane == crate::panels::CodeSplitPane::Notebook;
        let md_open = app.code_workspace.split_pane == crate::panels::CodeSplitPane::Markdown;
        let mut run_code_row = |ui: &mut Ui| {
            if show_notebook {
                let (nb_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::CodeNotebook,
                    nb_open,
                    false,
                    "Notebook — Jupyter-style live canvas scripting editor (split-screen)",
                );
                if nb_resp.clicked() {
                    app.code_workspace.split_pane = if nb_open {
                        crate::panels::CodeSplitPane::None
                    } else {
                        crate::panels::CodeSplitPane::Notebook
                    };
                    app.status = if app.code_workspace.split_pane
                        == crate::panels::CodeSplitPane::Notebook
                    {
                        "Opened split-screen Notebook editor".to_string()
                    } else {
                        "Closed Notebook editor".to_string()
                    };
                }
                let (md_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::CodeEdit,
                    md_open,
                    false,
                    "Edit — Markdown editor with formatting toolbar, fonts & live preview",
                );
                if md_resp.clicked() {
                    app.code_workspace.split_pane = if md_open {
                        crate::panels::CodeSplitPane::None
                    } else {
                        crate::panels::CodeSplitPane::Markdown
                    };
                    app.status = if app.code_workspace.split_pane
                        == crate::panels::CodeSplitPane::Markdown
                    {
                        "Opened split-screen Markdown editor".to_string()
                    } else {
                        "Closed Markdown editor".to_string()
                    };
                }
            }
            if show_diagram {
                let diagram_open = app.code_workspace.diagram_studio.open;
                let (diagram_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::Group,
                    diagram_open,
                    false,
                    "Diagram Studio — flowcharts, org charts, mind maps, network diagrams, UML, floor plans and more",
                );
                diagram_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Diagram Studio")
                });
                if diagram_resp.clicked() {
                    app.code_workspace.diagram_studio.open = !diagram_open;
                    app.status = if app.code_workspace.diagram_studio.open {
                        "Opened Diagram Studio".to_string()
                    } else {
                        "Closed Diagram Studio".to_string()
                    };
                }
            }
            if show_whiteboard {
                let whiteboard_open = app.code_workspace.whiteboard.open;
                let (whiteboard_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::Group,
                    whiteboard_open,
                    false,
                    "Whiteboard — canvas-first sketching, notes, shapes, and connectors",
                );
                whiteboard_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Whiteboard")
                });
                if whiteboard_resp.clicked() {
                    app.code_workspace.whiteboard.open = !whiteboard_open;
                    app.status = if app.code_workspace.whiteboard.open {
                        "Opened Whiteboard".to_string()
                    } else {
                        "Closed Whiteboard".to_string()
                    };
                }
            }
            if show_hybrid_editor {
                let editor_open = app.code_workspace.hybrid_editor.open;
                let (editor_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::CodeEdit,
                    editor_open,
                    false,
                    "Hybrid Editor — Notepad, Markdown and formatted preview in one note",
                );
                editor_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Hybrid Editor")
                });
                if editor_resp.clicked() {
                    app.code_workspace.hybrid_editor.open = !editor_open;
                    app.status = if app.code_workspace.hybrid_editor.open {
                        "Opened Hybrid Editor".to_string()
                    } else {
                        "Closed Hybrid Editor".to_string()
                    };
                }
            }
            if show_agentic_ide {
                let (ide_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::CodeEdit,
                    false,
                    false,
                    "Agentic IDE — browser-only Monaco code editor",
                );
                ide_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "Agentic IDE")
                });
                if ide_resp.clicked() {
                    super::agentic_ide::open(app);
                }
            }
            if show_simple_sculpt3d {
                let sculpt_open = app.code_workspace.simple_sculpt3d_open;
                let (sculpt_resp, _) = draw_rail_btn(
                    ui,
                    icons::Icon::Polygon,
                    sculpt_open,
                    false,
                    "SimpleSculpt3D — standalone mesh sculpting and painting companion",
                );
                sculpt_resp.widget_info(|| {
                    egui::WidgetInfo::labeled(egui::Role::Button, true, "SimpleSculpt3D")
                });
                if sculpt_resp.clicked() {
                    app.code_workspace.simple_sculpt3d_open = !sculpt_open;
                    app.status = if app.code_workspace.simple_sculpt3d_open {
                        "Opened SimpleSculpt3D launcher".to_string()
                    } else {
                        "Closed SimpleSculpt3D launcher".to_string()
                    };
                }
            }
        };
        if columns == 1 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                run_code_row(ui);
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                run_code_row(ui);
            });
        }
    }

    // ── AI section: gated by enabled extensions (`core.intelligence`, `core.terminal`) ──
    let show_intel = app.code_workspace.extension_enabled("core.intelligence");
    let show_terminal = app.code_workspace.extension_enabled("core.terminal");
    let show_ai_section = show_intel || show_terminal;
    let ai_flyout_id = egui::Id::unique("ai_image_tools_flyout_anchor");
    let mut opened_ai_flyout = false;
    let _ = narrow;

    if show_ai_section {
        ui.add_space(if compact { 2.0 } else { 4.0 });
        let (sep_r, _) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), 2.0), Sense::hover());
        let y = sep_r.center().y.round() + 0.5;
        ui.painter().line_segment(
            [pos2(sep_r.left() + 2.0, y), pos2(sep_r.right() - 2.0, y)],
            Stroke::new(1.0, p.stroke.gamma_multiply(0.65)),
        );
        ui.add_space(if compact { 2.0 } else { 3.0 });
        let (band, response) =
            ui.allocate_exact_size(Vec2::new(ui.available_width(), band_h), Sense::hover());
        response.on_hover_text("AI Assistant, Memory, Image Tools & Terminal");
        ui.painter().text(
            pos2(band.center().x, band.center().y),
            egui::Align2::CENTER_CENTER,
            "AI",
            egui::FontId::proportional(11.0),
            p.text_dim,
        );
        ui.add_space(if compact { 1.0 } else { 2.0 });

        let draw_ai_btn = draw_rail_btn;
        let intel_open = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 3;

        if show_intel {
            let mut run_row_1 = |ui: &mut Ui| {
                let (chat_resp, _) = draw_ai_btn(
                    ui,
                    icons::Icon::AiChat,
                    app.ai_chat_open,
                    false,
                    "AI Chat — converse with the FireCraft assistant",
                );
                if chat_resp.clicked() {
                    app.ai_chat_open = !app.ai_chat_open;
                    app.status = if app.ai_chat_open {
                        "AI Chat opened".to_string()
                    } else {
                        "AI Chat closed".to_string()
                    };
                }
                let (mem_resp, _) = draw_ai_btn(
                    ui,
                    icons::Icon::AiMemory,
                    intel_open,
                    false,
                    "AI Memory & Intelligence — inspect context and models",
                );
                if mem_resp.clicked() {
                    app.show_bottom_inspector = true;
                    app.bottom_collapsed = false;
                    app.bottom_tab = 3;
                    app.status = "Opened Intelligence & Memory panel".to_string();
                }
            };
            if columns == 1 {
                ui.vertical(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                    run_row_1(ui);
                });
            } else {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                    run_row_1(ui);
                });
            }
        }

        let img_flyout_open = ui
            .ctx()
            .data(|d| d.get_temp::<egui::Pos2>(ai_flyout_id))
            .is_some();
        let term_open = app.show_bottom_inspector && !app.bottom_collapsed && app.bottom_tab == 5;
        let mut run_row_2 = |ui: &mut Ui| {
            if show_intel {
                let (img_resp, img_rect) = draw_ai_btn(
                    ui,
                    icons::Icon::AiImage,
                    img_flyout_open,
                    true,
                    "AI Image Tools — Upscale, Expand, Edit / Inpaint, Remove Background",
                );
                if img_resp.clicked() || img_resp.secondary_clicked() {
                    if img_flyout_open {
                        ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(ai_flyout_id));
                    } else {
                        let fx = if img_rect.right() + 210.0 > ui.ctx().content_rect().right() {
                            (img_rect.left() - 210.0).max(4.0)
                        } else {
                            img_rect.right() + 2.0
                        };
                        ui.ctx().data_mut(|d| {
                            d.insert_temp(ai_flyout_id, pos2(fx, img_rect.top() - 2.0));
                        });
                        opened_ai_flyout = true;
                    }
                }
            }
            if show_terminal {
                let (term_resp, _) = draw_ai_btn(
                    ui,
                    icons::Icon::Terminal,
                    term_open,
                    false,
                    "Terminal — interactive automation shell with Tab autocomplete",
                );
                if term_resp.clicked() {
                    if term_open {
                        app.bottom_collapsed = true;
                    } else {
                        app.show_bottom_inspector = true;
                        app.bottom_collapsed = false;
                        app.bottom_tab = 5;
                        if app.bottom_height < 160.0 {
                            app.bottom_height = 176.0;
                        }
                        app.status = "Opened Automation Terminal".to_string();
                    }
                }
            }
        };
        if columns == 1 {
            ui.vertical(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(2.0);
                run_row_2(ui);
            });
        } else {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::splat(if compact { 2.0 } else { 3.0 });
                run_row_2(ui);
            });
        }
    } else {
        ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(ai_flyout_id));
    }

    if let Some(anchor) = ui.ctx().data(|d| d.get_temp::<egui::Pos2>(ai_flyout_id)) {
        let mut close = false;
        let area = egui::Area::new(ui.make_persistent_id("ai_image_tools_flyout_area"))
            .order(egui::Order::Tooltip)
            .fixed_pos(anchor)
            .show(ui.ctx(), |ui| {
                egui::Frame::new()
                    .fill(p.panel)
                    .stroke(Stroke::new(1.0, p.stroke))
                    .shadow(egui::Shadow {
                        offset: [2, 4],
                        blur: 10,
                        spread: 0,
                        color: Color32::from_black_alpha(110),
                    })
                    .inner_margin(egui::Margin::symmetric(3, 4))
                    .show(ui, |ui| {
                        let fly_w = 204.0;
                        ui.set_width(fly_w);
                        ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                        let (hdr_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 18.0), Sense::hover());
                        ui.painter().text(
                            pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            "AI Image Tools",
                            egui::FontId::proportional(11.0),
                            p.text_dim,
                        );
                        let (sep_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 5.0), Sense::hover());
                        let sy = sep_r.center().y.round() + 0.5;
                        ui.painter().line_segment(
                            [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                            Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                        );
                        for (icon, label, tip) in [
                            (
                                icons::Icon::Scale,
                                "Upscale Image (2× / 4×)",
                                "AI super-resolution upscale for the active canvas or selection",
                            ),
                            (
                                icons::Icon::CornersOut,
                                "Expand Image (Outpaint)",
                                "AI generative canvas expansion beyond current bounds",
                            ),
                            (
                                icons::Icon::Wand,
                                "Generative Edit / Inpaint",
                                "Prompt-guided AI edit on the active selection",
                            ),
                            (
                                icons::Icon::Eraser,
                                "Remove Background",
                                "AI foreground isolation and transparent cutout",
                            ),
                        ] {
                            let (row_r, resp) =
                                ui.allocate_exact_size(Vec2::new(fly_w, 22.0), Sense::click());
                            let painter = ui.painter();
                            if resp.hovered() {
                                painter.rect_filled(row_r, 0.0, p.selection.gamma_multiply(0.38));
                                painter.rect_stroke(
                                    row_r,
                                    0.0,
                                    Stroke::new(1.0, p.selection),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let ic_r = Rect::from_min_size(
                                pos2(row_r.left() + 4.0, row_r.top() + 2.0),
                                Vec2::splat(18.0),
                            );
                            icons::draw(
                                painter,
                                ic_r,
                                icon,
                                if resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    p.text
                                },
                                1.2,
                            );
                            painter.text(
                                pos2(ic_r.right() + 6.0, row_r.center().y),
                                egui::Align2::LEFT_CENTER,
                                label,
                                egui::FontId::proportional(11.0),
                                if resp.hovered() {
                                    Color32::WHITE
                                } else {
                                    p.text
                                },
                            );
                            if resp.on_hover_text(tip).clicked() {
                                app.ai_chat_open = true;
                                app.status = format!("AI Image Tool ready: {label}");
                                close = true;
                            }
                        }
                    });
            });
        if ui.input(|i| i.key_pressed(egui::Key::Escape))
            || (!opened_ai_flyout
                && ui.ctx().pointer_interact_pos().is_some_and(|ptr| {
                    ui.input(|i| i.pointer.any_click()) && !area.response.rect.contains(ptr)
                }))
        {
            close = true;
        }
        if close {
            ui.ctx().data_mut(|d| d.remove::<egui::Pos2>(ai_flyout_id));
        }
    }
}

fn tool_categories_are_abbreviated(width: f32) -> bool {
    width < 48.0
}

fn tool_grid_columns(width: f32) -> usize {
    if tool_categories_are_abbreviated(width) {
        1
    } else {
        2
    }
}

fn section_title(section: &str, narrow: bool) -> &'static str {
    match (section, narrow) {
        ("SELECT", true) => "SEL",
        ("BITMAP", true) => "BMP",
        ("VECTOR", true) => "VEC",
        ("WEB", true) => "WEB",
        ("COLORS", true) => "CLR",
        ("VIEW", true) => "NAV",
        ("SELECT", false) => "Select",
        ("BITMAP", false) => "Bitmap",
        ("VECTOR", false) => "Vector",
        ("WEB", false) => "Web",
        ("COLORS", false) => "Colors",
        ("VIEW", false) => "View",
        _ => "Tools",
    }
}

fn section_hover_text(section: &str) -> &'static str {
    match section {
        "SELECT" => "Selection tools",
        "BITMAP" => "Bitmap tools",
        "VECTOR" => "Vector tools",
        "WEB" => "Web tools",
        "COLORS" => "Color tools",
        "VIEW" => "View tools",
        _ => "Tools",
    }
}

/// CS6 Colors section rows inside the rail:
/// 1. Stroke row (Pencil icon + swatch with red no-stroke slash + dropdown triangle)
/// 2. Fill row (Bucket icon + swatch + dropdown triangle)
/// 3. 3-button quick row (Default Colors, No Fill/Stroke, Swap Fill & Stroke)
fn cs6_color_controls_in_rail(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let draw_swatch_row =
        |ui: &mut Ui, icon: icons::Icon, color: Color32, tip: &str| -> egui::Response {
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
                icons::draw(ui.painter(), ic_r, icon, p.text_dim, 1.0);
                let sw_w = (ui.available_width() - 2.0).clamp(22.0, 28.0);
                let (sw_r, resp) = ui.allocate_exact_size(Vec2::new(sw_w, 18.0), Sense::click());
                super::color_tools::paint_cs6_swatch(
                    ui.painter(),
                    sw_r,
                    color,
                    color.a() == 0,
                    resp.hovered(),
                    p,
                );
                let full_tip = if color.a() == 0 {
                    format!("{tip} (None)")
                } else {
                    format!("{tip} ({})", crate::colors::hex_of(color))
                };
                resp.on_hover_text(full_tip)
            })
            .inner
        };

    let stroke_resp = draw_swatch_row(
        ui,
        icons::Icon::Pencil,
        app.stroke,
        "Stroke Color — click to pick",
    );
    if stroke_resp.clicked() {
        app.begin_stroke_edit();
    }
    let mut stroke_pop_color = app.stroke;
    egui::Popup::from_toggle_button_response(&stroke_resp).show(|ui| {
        if crate::panels::color_tools::compact_sv_color_popup_ui(
            ui,
            app.palette,
            "Stroke Color",
            &mut stroke_pop_color,
            "tools_stroke_swatch",
        ) {
            app.stroke = stroke_pop_color;
            app.set_selected_stroke(Some(stroke_pop_color));
        }
    });

    ui.add_space(2.0);
    let fill_resp = draw_swatch_row(
        ui,
        icons::Icon::Fill,
        app.fill,
        "Fill Color — click to pick",
    );
    if fill_resp.clicked() {
        app.begin_fill_edit();
    }
    let mut fill_pop_color = app.fill;
    egui::Popup::from_toggle_button_response(&fill_resp).show(|ui| {
        if crate::panels::color_tools::compact_sv_color_popup_ui(
            ui,
            app.palette,
            "Fill Color",
            &mut fill_pop_color,
            "tools_fill_swatch",
        ) {
            app.fill = fill_pop_color;
            app.set_selected_fill(Some(fill_pop_color));
        }
    });

    ui.add_space(4.0);
    // CS6 3-button quick row: Default B&W | No Color (red slash box) | Swap Fill & Stroke
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        let btn_w = ((ui.available_width() - 4.0) / 3.0).clamp(15.0, 18.0);
        for (kind, tip, action) in [
            (0u8, "Default Colors — Black Stroke / White Fill (D)", 1u8),
            (1u8, "No Color — Clear Fill on Selection", 2u8),
            (2u8, "Swap Fill & Stroke Colors (X)", 0u8),
        ] {
            let (rect, resp) = ui.allocate_exact_size(Vec2::new(btn_w, 16.0), Sense::click());
            let painter = ui.painter();
            if resp.hovered() {
                painter.rect_filled(rect, 2.0, p.well);
                painter.rect_stroke(
                    rect,
                    2.0,
                    Stroke::new(1.0, p.accent),
                    egui::StrokeKind::Inside,
                );
            }
            let c = rect.center();
            match kind {
                0 => {
                    // Authentic CS6 overlapping black/white mini-squares
                    let back = Rect::from_min_size(pos2(c.x - 1.0, c.y - 1.0), Vec2::splat(7.0));
                    let front = Rect::from_min_size(pos2(c.x - 5.5, c.y - 5.5), Vec2::splat(7.0));
                    painter.rect_filled(back, 0.5, Color32::WHITE);
                    painter.rect_stroke(
                        back,
                        0.5,
                        Stroke::new(1.0, Color32::from_gray(80)),
                        egui::StrokeKind::Inside,
                    );
                    painter.rect_filled(front, 0.5, Color32::from_gray(18));
                    painter.rect_stroke(
                        front,
                        0.5,
                        Stroke::new(1.0, Color32::from_gray(165)),
                        egui::StrokeKind::Inside,
                    );
                }
                1 => {
                    // Authentic CS6 white mini-box with crisp diagonal red slash
                    let box_r = Rect::from_center_size(c, Vec2::splat(10.0));
                    painter.rect_filled(box_r, 1.0, Color32::from_rgb(245, 245, 245));
                    painter.line_segment(
                        [
                            pos2(box_r.left() + 1.5, box_r.bottom() - 1.5),
                            pos2(box_r.right() - 1.5, box_r.top() + 1.5),
                        ],
                        Stroke::new(1.6, Color32::from_rgb(220, 38, 38)),
                    );
                    painter.rect_stroke(
                        box_r,
                        1.0,
                        Stroke::new(1.0, Color32::from_gray(95)),
                        egui::StrokeKind::Inside,
                    );
                }
                _ => {
                    icons::draw(
                        painter,
                        rect.shrink(1.0),
                        icons::Icon::Swap,
                        p.text_dim,
                        1.1,
                    );
                }
            }
            if resp.on_hover_text(tip).clicked() {
                apply_color_view_action(app, action);
            }
        }
    });
}

/// The open group flyout. It is anchored beside the tool strip and lists every member with
/// its shortcut, including members hidden behind the leader button.
fn tool_group_flyout(ui: &mut Ui, app: &mut FireCraft, opened_now: bool) {
    if app.tool_flyout.is_none() {
        return;
    }
    let groups = all_groups();
    let Some(&(group_index, anchor)) = app.tool_flyout.as_ref() else {
        return;
    };
    let Some(group) = groups.get(group_index).copied() else {
        app.tool_flyout = None;
        return;
    };
    let p = app.palette;
    let mut chosen = None;
    let mut chosen_smart_shape: Option<crate::doc::AutoShapeKind> = None;
    let mut chosen_hotspot_shape: Option<crate::doc::HotspotShape> = None;
    let mut close = false;
    let area = egui::Area::new(ui.make_persistent_id("tool_group_flyout"))
        .order(egui::Order::Tooltip)
        .fixed_pos(anchor)
        .show(ui.ctx(), |ui| {
            egui::Frame::new()
                .fill(p.panel)
                .stroke(Stroke::new(1.0, p.stroke))
                .shadow(egui::Shadow {
                    offset: [2, 4],
                    blur: 10,
                    spread: 0,
                    color: Color32::from_black_alpha(110),
                })
                .inner_margin(egui::Margin::symmetric(3, 4))
                .show(ui, |ui| {
                    let fly_w = 196.0;
                    ui.set_width(fly_w);
                    ui.spacing_mut().item_spacing = Vec2::new(0.0, 1.0);
                    let (hdr_r, _) = ui.allocate_exact_size(Vec2::new(fly_w, 18.0), Sense::hover());
                    ui.painter().text(
                        pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                        egui::Align2::LEFT_CENTER,
                        group.name,
                        egui::FontId::proportional(11.0),
                        p.text_dim,
                    );
                    let (sep_r, _) = ui.allocate_exact_size(Vec2::new(fly_w, 5.0), Sense::hover());
                    let sy = sep_r.center().y.round() + 0.5;
                    ui.painter().line_segment(
                        [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                        Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                    );
                    let mut custom_close = false;
                    let draw_flyout_row = |ui: &mut Ui,
                                           fly_w: f32,
                                           icon: icons::Icon,
                                           label: &str,
                                           tip: &str,
                                           selected: bool|
                     -> bool {
                        let (row_r, resp) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 22.0), Sense::click());
                        let painter = ui.painter();
                        if selected || resp.hovered() {
                            painter.rect_filled(row_r, 0.0, p.selection.gamma_multiply(0.38));
                            painter.rect_stroke(
                                row_r,
                                0.0,
                                Stroke::new(1.0, p.selection),
                                egui::StrokeKind::Inside,
                            );
                        }
                        let icon_rect = Rect::from_min_size(
                            pos2(row_r.left() + 4.0, row_r.top() + 2.0),
                            Vec2::splat(18.0),
                        );
                        let fg = if selected || resp.hovered() {
                            Color32::WHITE
                        } else {
                            p.text
                        };
                        icons::draw(painter, icon_rect, icon, fg, 1.2);
                        painter.text(
                            pos2(icon_rect.right() + 6.0, row_r.center().y),
                            egui::Align2::LEFT_CENTER,
                            label,
                            egui::FontId::proportional(11.0),
                            fg,
                        );
                        resp.on_hover_text(tip).clicked()
                    };
                    let draw_flyout_sep = |ui: &mut Ui, fly_w: f32| {
                        let (sep_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 5.0), Sense::hover());
                        let sy = sep_r.center().y.round() + 0.5;
                        ui.painter().line_segment(
                            [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                            Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                        );
                    };

                    if group.name == "Hotspot" {
                        for (hs, icon, label, tip) in [
                            (
                                crate::doc::HotspotShape::Rectangle,
                                icons::Icon::Hotspot,
                                "Rectangle Hotspot (J)",
                                "Draw a rectangular clickable image-map hotspot",
                            ),
                            (
                                crate::doc::HotspotShape::Circle,
                                icons::Icon::Ellipse,
                                "Circle Hotspot (J)",
                                "Draw a circular clickable image-map hotspot",
                            ),
                            (
                                crate::doc::HotspotShape::Polygon,
                                icons::Icon::Polygon,
                                "Polygon Hotspot (J)",
                                "Draw a polygonal clickable image-map hotspot",
                            ),
                        ] {
                            let selected = app.tool == Tool::Hotspot && app.hotspot_shape == hs;
                            if draw_flyout_row(ui, fly_w, icon, label, tip, selected) {
                                chosen_hotspot_shape = Some(hs);
                            }
                        }
                    } else if group.name == "Magic Wand" {
                        for (tol, label, tip) in [
                            (
                                0u8,
                                "Exact Match (Tol 0)",
                                "Select identical pixel colors only",
                            ),
                            (12u8, "Tight (Tol 12)", "Select closely matching tones"),
                            (32u8, "Balanced (Tol 32)", "Default Magic Wand tolerance"),
                            (64u8, "Wide (Tol 64)", "Select broad color ranges"),
                            (96u8, "Very Wide (Tol 96)", "Select wide tonal regions"),
                        ] {
                            let sel = app.tool == Tool::Wand && app.wand_tolerance == tol;
                            if draw_flyout_row(ui, fly_w, icons::Icon::Wand, label, tip, sel) {
                                app.wand_tolerance = tol;
                                app.set_tool(Tool::Wand);
                                app.status = format!("Magic Wand: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Lasso,
                            if app.wand_contiguous {
                                "Contiguous Only: On"
                            } else {
                                "Contiguous Only: Off"
                            },
                            "Restrict selection to connected pixels only",
                            app.wand_contiguous,
                        ) {
                            app.wand_contiguous = true;
                            app.set_tool(Tool::Wand);
                            app.status = "Magic Wand: Contiguous Only".to_string();
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Marquee,
                            if !app.wand_contiguous {
                                "Global Match: On"
                            } else {
                                "Global Match: Off"
                            },
                            "Select all matching colors across the entire bitmap",
                            !app.wand_contiguous,
                        ) {
                            app.wand_contiguous = false;
                            app.set_tool(Tool::Wand);
                            app.status = "Magic Wand: Global Match".to_string();
                            custom_close = true;
                        }
                    } else if group.name == "Brush" {
                        for preset in super::properties::BRUSH_PRESETS {
                            let sel =
                                app.tool == Tool::Brush && app.brush_preset_name == preset.name;
                            if draw_flyout_row(
                                ui,
                                fly_w,
                                icons::Icon::Brush,
                                preset.name,
                                preset.desc,
                                sel,
                            ) {
                                super::properties::apply_brush_preset(app, preset);
                                app.set_tool(Tool::Brush);
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Brush,
                            "Brush Settings…",
                            "Open the floating Brush Settings studio window",
                            app.show_brush_studio,
                        ) {
                            app.set_tool(Tool::Brush);
                            app.show_brush_studio = true;
                            app.status = "Opened Brush Settings studio".to_string();
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Ellipse,
                            "Round Tip",
                            "Use a round brush tip",
                            app.brush_shape == crate::app::BrushShape::Round,
                        ) {
                            app.brush_shape = crate::app::BrushShape::Round;
                            app.set_tool(Tool::Brush);
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Rectangle,
                            "Square Tip",
                            "Use a square brush tip",
                            app.brush_shape == crate::app::BrushShape::Square,
                        ) {
                            app.brush_shape = crate::app::BrushShape::Square;
                            app.set_tool(Tool::Brush);
                            custom_close = true;
                        }
                    } else if group.name == "Pencil" {
                        for (size, smooth, label, tip) in [
                            (
                                1.0_f32,
                                0.0_f32,
                                "Pixel (1 px, Sharp)",
                                "Crisp 1px pixel line",
                            ),
                            (2.0, 0.25, "Crisp Ink (2 px)", "Clean 2px drawing pencil"),
                            (3.0, 0.35, "Sketch (3 px)", "Smooth sketching pencil"),
                            (4.0, 0.55, "Smooth Line (4 px)", "Stabilized curve drawing"),
                            (
                                6.0,
                                0.40,
                                "Soft Graphite (6 px)",
                                "Wider soft pencil stroke",
                            ),
                            (8.0, 0.50, "Bold Marker (8 px)", "Thick smooth marker line"),
                        ] {
                            let sel = app.tool == Tool::Pencil
                                && (app.brush_size - size).abs() < 0.25
                                && (app.stroke_smoothing - smooth).abs() < 0.05;
                            if draw_flyout_row(ui, fly_w, icons::Icon::Pencil, label, tip, sel) {
                                app.brush_size = size;
                                app.stroke_smoothing = smooth;
                                app.set_tool(Tool::Pencil);
                                app.status = format!("Pencil preset: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        for (sm, label) in [
                            (0.0_f32, "Smoothing: Off (0%)"),
                            (0.25, "Smoothing: Light (25%)"),
                            (0.50, "Smoothing: Medium (50%)"),
                            (0.80, "Smoothing: High (80%)"),
                        ] {
                            let sel = (app.stroke_smoothing - sm).abs() < 0.04;
                            if draw_flyout_row(
                                ui,
                                fly_w,
                                icons::Icon::Pen,
                                label,
                                "Adjust freehand curve smoothing strength",
                                sel,
                            ) {
                                app.stroke_smoothing = sm;
                                app.set_tool(Tool::Pencil);
                                app.status = format!("Pencil {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Undo,
                            "Reset Pencil",
                            "Reset Pencil size (2 px) and smoothing (35%)",
                            false,
                        ) {
                            app.brush_size = 2.0;
                            app.stroke_smoothing = 0.35;
                            app.set_tool(Tool::Pencil);
                            app.status = "Reset Pencil to defaults (2 px, 35% smooth)".to_string();
                            custom_close = true;
                        }
                    } else if group.name == "Line" {
                        for (w, label, tip) in [
                            (0.5_f32, "Hairline (0.5 px)", "Ultra-fine crisp vector rule"),
                            (1.0, "Thin Solid (1 px)", "Clean 1px wireframe or divider"),
                            (2.0, "Standard (2 px)", "Balanced default vector line"),
                            (4.0, "Medium (4 px)", "Strong accent rule or connector"),
                            (6.0, "Bold (6 px)", "Heavy graphic stroke line"),
                            (10.0, "Heavy Rule (10 px)", "Thick banner or bar divider"),
                            (16.0, "Extra Heavy (16 px)", "Poster-scale bar line"),
                        ] {
                            let sel = app.tool == Tool::Line && (app.brush_size - w).abs() < 0.2;
                            if draw_flyout_row(ui, fly_w, icons::Icon::Line, label, tip, sel) {
                                app.brush_size = w;
                                app.set_selected_width(w);
                                app.set_tool(Tool::Line);
                                app.status = format!("Line preset: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        for (kind, icon, label, tip) in [
                            (
                                crate::doc::AutoShapeKind::ArrowLine,
                                icons::Icon::Line,
                                "Arrow Line",
                                "Insert a smart vector arrow line",
                            ),
                            (
                                crate::doc::AutoShapeKind::ConnectorLine,
                                icons::Icon::Pen,
                                "Connector Line",
                                "Insert a smart elbow connector line",
                            ),
                            (
                                crate::doc::AutoShapeKind::MeasureTool,
                                icons::Icon::Line,
                                "Measure / Dimension Line",
                                "Insert a smart dimension line with end ticks",
                            ),
                        ] {
                            if draw_flyout_row(ui, fly_w, icon, label, tip, false) {
                                chosen_smart_shape = Some(kind);
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Undo,
                            "Reset Line (2 px)",
                            "Reset Line stroke width to 2 px",
                            false,
                        ) {
                            app.brush_size = 2.0;
                            app.set_selected_width(2.0);
                            app.set_tool(Tool::Line);
                            app.status = "Reset Line tool to 2 px".to_string();
                            custom_close = true;
                        }
                    } else if group.name == "Eraser" {
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Eraser,
                            "Brush Eraser",
                            "Erase pixels freely along the brush stroke",
                            !app.eraser_magic_mode,
                        ) {
                            app.eraser_magic_mode = false;
                            app.set_tool(Tool::Eraser);
                            app.status = "Eraser mode: Brush".to_string();
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Wand,
                            "Magic Eraser",
                            "Click to erase matching colors using tolerance",
                            app.eraser_magic_mode,
                        ) {
                            app.eraser_magic_mode = true;
                            app.set_tool(Tool::Eraser);
                            app.status = "Eraser mode: Magic Eraser".to_string();
                            custom_close = true;
                        }
                        draw_flyout_sep(ui, fly_w);
                        for (size, feather, shape, magic, tol, label, tip) in [
                            (
                                4.0_f32,
                                0.0_f32,
                                crate::app::BrushShape::Round,
                                false,
                                32u8,
                                "Fine Tip (4 px)",
                                "Hard 4px precision eraser",
                            ),
                            (
                                16.0,
                                0.15,
                                crate::app::BrushShape::Round,
                                false,
                                32,
                                "Standard (16 px)",
                                "Balanced everyday eraser",
                            ),
                            (
                                32.0,
                                0.50,
                                crate::app::BrushShape::Round,
                                false,
                                32,
                                "Soft Wide (32 px)",
                                "Feathered wide soft eraser",
                            ),
                            (
                                48.0,
                                0.0,
                                crate::app::BrushShape::Square,
                                false,
                                32,
                                "Block (48 px, Square)",
                                "Large square hard-edge eraser",
                            ),
                            (
                                16.0,
                                0.0,
                                crate::app::BrushShape::Round,
                                true,
                                24,
                                "Magic Clean (Tol 24)",
                                "Tight color-removal Magic Eraser",
                            ),
                            (
                                16.0,
                                0.0,
                                crate::app::BrushShape::Round,
                                true,
                                64,
                                "Magic Aggressive (Tol 64)",
                                "Wide color-removal Magic Eraser",
                            ),
                        ] {
                            let sel = app.tool == Tool::Eraser
                                && app.eraser_magic_mode == magic
                                && if magic {
                                    app.wand_tolerance == tol
                                } else {
                                    (app.brush_size - size).abs() < 0.5 && app.eraser_shape == shape
                                };
                            if draw_flyout_row(ui, fly_w, icons::Icon::Eraser, label, tip, sel) {
                                app.eraser_magic_mode = magic;
                                if magic {
                                    app.wand_tolerance = tol;
                                } else {
                                    app.brush_size = size;
                                    app.eraser_feather = feather;
                                    app.eraser_shape = shape;
                                }
                                app.set_tool(Tool::Eraser);
                                app.status = format!("Eraser preset: {label}");
                                custom_close = true;
                            }
                        }
                        draw_flyout_sep(ui, fly_w);
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Ellipse,
                            "Round Tip",
                            "Use a round eraser tip",
                            app.eraser_shape == crate::app::BrushShape::Round,
                        ) {
                            app.eraser_shape = crate::app::BrushShape::Round;
                            app.set_tool(Tool::Eraser);
                            custom_close = true;
                        }
                        if draw_flyout_row(
                            ui,
                            fly_w,
                            icons::Icon::Rectangle,
                            "Square Tip",
                            "Use a square eraser tip",
                            app.eraser_shape == crate::app::BrushShape::Square,
                        ) {
                            app.eraser_shape = crate::app::BrushShape::Square;
                            app.set_tool(Tool::Eraser);
                            custom_close = true;
                        }
                    } else {
                        for spec in group.members {
                            let selected = app.tool == spec.tool;
                            if draw_flyout_row(
                                ui,
                                fly_w,
                                spec.icon,
                                spec.tool.name(),
                                spec.tip,
                                selected,
                            ) {
                                chosen = Some(spec.tool);
                            }
                        }
                    }
                    if custom_close {
                        close = true;
                    }
                    // In the CS6 "Shapes" flyout, list all 13 Fireworks CS6 smart shapes
                    // below a clean divider so every shape in the reference menu is 1 click away.
                    if group.name == "Shapes" {
                        let (sep_r, _) =
                            ui.allocate_exact_size(Vec2::new(fly_w, 6.0), Sense::hover());
                        let sy = sep_r.center().y.round() + 0.5;
                        ui.painter().line_segment(
                            [pos2(sep_r.left() + 4.0, sy), pos2(sep_r.right() - 4.0, sy)],
                            Stroke::new(1.0, p.stroke.gamma_multiply(0.75)),
                        );
                        for kind in crate::doc::AutoShapeKind::CS6_FLYOUT {
                            let (row_r, resp) =
                                ui.allocate_exact_size(Vec2::new(fly_w, 22.0), Sense::click());
                            let painter = ui.painter();
                            if resp.hovered() {
                                painter.rect_filled(row_r, 0.0, p.selection.gamma_multiply(0.38));
                                painter.rect_stroke(
                                    row_r,
                                    0.0,
                                    Stroke::new(1.0, p.selection),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            let icon_rect = Rect::from_min_size(
                                pos2(row_r.left() + 5.0, row_r.top() + 3.0),
                                Vec2::splat(16.0),
                            );
                            let fg = if resp.hovered() {
                                Color32::WHITE
                            } else {
                                p.text
                            };
                            super::bodies::draw_auto_shape_preview(
                                painter,
                                icon_rect,
                                kind,
                                fg.gamma_multiply(0.28),
                                fg,
                            );
                            painter.text(
                                pos2(icon_rect.right() + 7.0, row_r.center().y),
                                egui::Align2::LEFT_CENTER,
                                kind.label(),
                                egui::FontId::proportional(11.0),
                                fg,
                            );
                            if resp
                                .on_hover_text(format!("Insert {} parametric shape", kind.label()))
                                .clicked()
                            {
                                chosen_smart_shape = Some(kind);
                            }
                        }
                    }
                });
        });
    if let Some(hs) = chosen_hotspot_shape {
        app.hotspot_shape = hs;
        app.set_tool(Tool::Hotspot);
        app.status = format!("{} Hotspot tool selected", hs.label());
        close = true;
    } else if let Some(kind) = chosen_smart_shape {
        app.insert_auto_shape(kind);
        close = true;
    } else if let Some(tool) = chosen {
        if tool == Tool::Fit {
            app.fit_in_window();
        } else {
            app.set_tool(tool);
            app.status = format!("{} selected from {} group", tool.name(), group.name);
        }
        close = true;
    } else if ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        close = true;
    } else if !opened_now
        && let Some(pointer) = ui.ctx().pointer_interact_pos()
        && ui.input(|i| i.pointer.any_click())
        && !area.response.rect.contains(pointer)
    {
        close = true;
    }
    if close {
        app.tool_flyout = None;
    }
}

/// CS6's pinned color well: a fill-over-stroke swatch pair with swap/default/no-fill and
/// full-screen mini controls beside it. One row, icon-sized, so the rail never loses space.
pub fn tools_panel_footer(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.painter().line_segment(
        [
            ui.available_rect_before_wrap().left_top(),
            ui.available_rect_before_wrap().right_top(),
        ],
        Stroke::new(1.0, p.stroke),
    );
    let width = ui.available_width();
    // A 52px floating-canvas rail needs the complete footer in one menu control.
    let compact = width < 56.0;
    let narrow = width < 110.0;

    if compact {
        ui.menu_button("⋯", |ui| {
            color_wells(ui, app, p);
            ui.separator();
            color_and_view_actions(ui, app);
        })
        .response
        .on_hover_text("Fill, stroke, and canvas actions");
        return;
    }

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(2.0, 0.0);
        color_wells(ui, app, p);
        if narrow {
            ui.menu_button("⋯", |ui| color_and_view_actions(ui, app))
                .response
                .on_hover_text("Fill, stroke, and canvas actions");
        } else {
            for (icon, tip, action) in [
                (icons::Icon::Swap, "Swap Fill & Stroke (X)", 0u8),
                (icons::Icon::SquareHalf, "Default Colors (D)", 1),
                (icons::Icon::DropSlash, "No Fill on Selection", 2),
                (icons::Icon::CornersOut, "Full-Screen Canvas (Tab / F4)", 3),
            ] {
                let (rect, response) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
                if response.hovered() {
                    ui.painter().rect_filled(rect, 2.0, p.panel_alt);
                }
                icons::draw(ui.painter(), rect.shrink(1.0), icon, p.text, 1.1);
                if response.on_hover_text(tip).clicked() {
                    apply_color_view_action(app, action);
                }
            }
        }
    });
}

fn color_wells(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    let chip = 16.0f32;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(3.0, 1.0);
        // Overlapping fill-over-stroke pair like CS6's color well.
        let (fill_rect, fill_resp) = ui.allocate_exact_size(Vec2::splat(chip), Sense::click());
        let stroke_rect = Rect::from_min_size(
            pos2(fill_rect.right() - 6.0, fill_rect.bottom() - 6.0),
            Vec2::splat(chip),
        );
        let stroke_resp = ui.allocate_rect(stroke_rect, Sense::click());
        let painter = ui.painter();
        // Crisp CS6 well frames: a defined border so the swatch reads as a
        // control at any size, plus a checkerboard behind translucent
        // colors so alpha is visible instead of blending into the rail.
        let well = |painter: &egui::Painter, rect: Rect, color: Color32| {
            painter.rect_stroke(
                rect,
                0.0,
                Stroke::new(1.5, p.text_dim),
                egui::StrokeKind::Inside,
            );
            let inner = rect.shrink(1.5);
            if color.a() < 255 {
                let cell = 4.0;
                let cols = (inner.width() / cell).ceil() as i32;
                let rows = (inner.height() / cell).ceil() as i32;
                for ry in 0..rows {
                    for rx in 0..cols {
                        let c = if (rx + ry) % 2 == 0 {
                            Color32::from_gray(210)
                        } else {
                            Color32::from_gray(160)
                        };
                        painter.rect_filled(
                            Rect::from_min_size(
                                pos2(
                                    inner.left() + rx as f32 * cell,
                                    inner.top() + ry as f32 * cell,
                                ),
                                Vec2::splat(cell),
                            ),
                            0.0,
                            c,
                        );
                    }
                }
            }
            painter.rect_filled(inner, 0.0, color);
        };
        well(painter, stroke_rect, app.stroke);
        well(painter, fill_rect, app.fill);
        if fill_resp.clicked() {
            app.begin_fill_edit();
        }
        if stroke_resp.clicked() {
            app.begin_stroke_edit();
        }
        let mut fill_pop_color = app.fill;
        egui::Popup::from_toggle_button_response(&fill_resp).show(|ui| {
            if crate::panels::color_tools::compact_sv_color_popup_ui(
                ui,
                app.palette,
                "Fill Color",
                &mut fill_pop_color,
                "tools_fill_swatch",
            ) {
                app.fill = fill_pop_color;
                app.set_selected_fill(Some(fill_pop_color));
            }
        });
        let mut stroke_pop_color = app.stroke;
        egui::Popup::from_toggle_button_response(&stroke_resp).show(|ui| {
            if crate::panels::color_tools::compact_sv_color_popup_ui(
                ui,
                app.palette,
                "Stroke Color",
                &mut stroke_pop_color,
                "tools_stroke_swatch",
            ) {
                app.stroke = stroke_pop_color;
                app.set_selected_stroke(Some(stroke_pop_color));
            }
        });
        fill_resp.on_hover_text("Fill Color — click to pick");
        stroke_resp.on_hover_text("Stroke Color — click to pick");
    });
}

fn color_and_view_actions(ui: &mut Ui, app: &mut FireCraft) {
    for (label, action) in [
        ("Swap Fill & Stroke (X)", 0),
        ("Default Colors (D)", 1),
        ("No Fill on Selection", 2),
        ("Full-Screen Canvas (Tab / F4)", 3),
    ] {
        if ui.button(label).clicked() {
            apply_color_view_action(app, action);
            ui.close();
        }
    }
}

fn apply_color_view_action(app: &mut FireCraft, action: u8) {
    match action {
        0 => std::mem::swap(&mut app.fill, &mut app.stroke),
        1 => {
            app.fill = Color32::WHITE;
            app.stroke = Color32::BLACK;
        }
        2 => app.set_selected_fill(None),
        _ => app.toggle_full_screen_canvas(),
    }
}

impl FireCraft {
    fn begin_fill_edit(&mut self) {
        self.set_selected_fill(Some(self.fill));
    }
    fn begin_stroke_edit(&mut self) {
        self.set_selected_stroke(Some(self.stroke));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn categories_are_cs6s_six_in_order() {
        let names: Vec<&str> = SECTIONS.iter().map(|section| section.name).collect();
        assert_eq!(
            names,
            ["SELECT", "BITMAP", "VECTOR", "WEB", "COLORS", "VIEW"]
        );
    }

    #[test]
    fn pencil_picker_bucket_and_gradient_have_direct_visible_tool_buttons() {
        let groups = all_groups();
        for tool in [Tool::Pencil, Tool::Picker, Tool::Fill, Tool::Gradient] {
            let matches: Vec<_> = groups.iter().filter(|group| group.contains(tool)).collect();
            assert_eq!(matches.len(), 1, "{} must be represented once", tool.name());
        }
        for tool in [Tool::Pencil, Tool::Picker] {
            let matches: Vec<_> = groups.iter().filter(|group| group.contains(tool)).collect();
            assert_eq!(
                matches[0].members.len(),
                1,
                "{} must not be hidden",
                tool.name()
            );
        }
        assert_eq!(Tool::Picker.name(), "Color Picker");
    }

    #[test]
    fn narrow_category_labels_fit_the_collapsed_tools_rail() {
        let ctx = egui::Context::default();
        let mut too_wide = Vec::new();
        let input = egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(32.0, 640.0),
            )),
            ..Default::default()
        };
        let mut output = ctx.run_ui(input, |ui| {
            let available_width = ui.available_width();
            for section in SECTIONS {
                let label = section_title(section.name, true);
                let galley = ui.painter().layout_no_wrap(
                    label.to_string(),
                    egui::FontId::proportional(11.0),
                    Color32::WHITE,
                );
                if galley.size().x > available_width {
                    too_wide.push((label, galley.size().x, available_width));
                }
            }
        });
        output.textures_delta.clear();
        assert!(
            too_wide.is_empty(),
            "collapsed labels overflow: {too_wide:?}"
        );
        assert_eq!(section_title("COLORS", true), "CLR");
        assert_eq!(section_title("VIEW", true), "NAV");
        assert_eq!(section_title("COLORS", false), "Colors");
        assert_eq!(section_hover_text("COLORS"), "Color tools");
    }

    #[test]
    fn floating_canvas_inner_width_keeps_two_columns_and_full_category_names() {
        let width = 52.0;
        assert_eq!(tool_grid_columns(width), 2);
        assert!(!tool_categories_are_abbreviated(width));
        let labels: Vec<_> = SECTIONS
            .iter()
            .map(|section| section_title(section.name, false))
            .collect();
        assert_eq!(
            labels,
            ["Select", "Bitmap", "Vector", "Web", "Colors", "View"]
        );

        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 760.0),
                )),
                ..Default::default()
            },
            |ui| {
                ui.set_max_width(width);
                tools_panel_body(ui, &mut app);
            },
        );
        for label in labels {
            assert!(
                output
                    .shapes
                    .iter()
                    .any(|clipped| shape_contains_text(&clipped.shape, label)),
                "52px floating rail should render full category label {label}"
            );
        }
        output.textures_delta.clear();
    }

    #[test]
    fn collapsed_category_band_shows_its_full_name_on_hover() {
        let ctx = egui::Context::default();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |style| {
                style.interaction.tooltip_delay = 0.0;
                style.interaction.show_tooltips_only_when_still = false;
            });
        }
        let mut app = FireCraft::new(None);
        let input = |time, events| egui::RawInput {
            screen_rect: Some(Rect::from_min_size(
                egui::Pos2::ZERO,
                Vec2::new(400.0, 640.0),
            )),
            time: Some(time),
            events,
            ..Default::default()
        };
        let mut output = ctx.run_ui(input(0.0, Vec::new()), |ui| {
            ui.set_max_width(40.0);
            tools_panel_body(ui, &mut app)
        });
        let pointer = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "SEL"))
            .expect("the collapsed SELECT band should be painted");
        output.textures_delta.clear();

        let mut output = ctx.run_ui(input(0.1, vec![egui::Event::PointerMoved(pointer)]), |ui| {
            ui.set_max_width(40.0);
            tools_panel_body(ui, &mut app)
        });
        output.textures_delta.clear();
        let mut output = ctx.run_ui(input(1.2, Vec::new()), |ui| {
            ui.set_max_width(40.0);
            tools_panel_body(ui, &mut app)
        });
        let saw_full_category_name = output
            .shapes
            .iter()
            .any(|clipped| shape_contains_text(&clipped.shape, "Selection tools"));
        output.textures_delta.clear();

        assert!(
            saw_full_category_name,
            "hovering the collapsed SEL band must reveal its full category name"
        );
    }

    fn shape_contains_text(shape: &egui::Shape, expected: &str) -> bool {
        match shape {
            egui::Shape::Text(text) => text.galley.job.text == expected,
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .any(|shape| shape_contains_text(shape, expected)),
            _ => false,
        }
    }

    fn shape_text_center(shape: &egui::Shape, expected: &str) -> Option<egui::Pos2> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == expected => {
                Some(text.visual_bounding_rect().center())
            }
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|shape| shape_text_center(shape, expected)),
            _ => None,
        }
    }

    #[test]
    fn footer_controls_fit_the_collapsed_tools_rail() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        let width = 32.0;
        let mut content_rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 44.0),
                )),
                ..Default::default()
            },
            |ui| {
                tools_panel_footer(ui, &mut app);
                content_rect = ui.min_rect();
            },
        );
        output.textures_delta.clear();

        assert!(
            content_rect.max.x <= width,
            "collapsed footer content extends to x={} in a {}px rail",
            content_rect.max.x,
            width
        );
    }

    #[test]
    fn footer_actions_fit_the_narrow_expanded_tools_rail() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        let width = 68.0;
        let mut content_rect = Rect::NOTHING;
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(width, 70.0),
                )),
                ..Default::default()
            },
            |ui| {
                tools_panel_footer(ui, &mut app);
                content_rect = ui.min_rect();
            },
        );
        let has_overflow_button = output
            .shapes
            .iter()
            .any(|clipped| shape_contains_text(&clipped.shape, "⋯"));
        output.textures_delta.clear();

        assert!(
            content_rect.max.x <= width,
            "narrow footer content extends to x={} in a {}px rail",
            content_rect.max.x,
            width
        );
        assert!(
            has_overflow_button,
            "the narrow footer must render its actions overflow control"
        );
    }

    #[test]
    fn footer_wells_and_overflow_control_remain_inside_both_rail_widths() {
        let ctx = egui::Context::default();
        let fill = Color32::from_rgb(17, 89, 143);
        let stroke = Color32::from_rgb(199, 23, 71);
        let mut app = FireCraft::new(None);
        app.fill = fill;
        app.stroke = stroke;

        // A 40px collapsed dock has 32px after its horizontal frame margins. An expanded
        // 90px dock has 82px of content. Color wells stay directly visible in the expanded
        // rail; the collapsed rail exposes them from its overflow menu instead.
        for width in [32.0, 52.0, 68.0] {
            let mut output = ctx.run_ui(
                egui::RawInput {
                    screen_rect: Some(Rect::from_min_size(
                        egui::Pos2::ZERO,
                        Vec2::new(960.0, 240.0),
                    )),
                    ..Default::default()
                },
                |ui| {
                    ui.allocate_ui_with_layout(
                        Vec2::new(width, 44.0),
                        egui::Layout::top_down(egui::Align::Min),
                        |ui| tools_panel_footer(ui, &mut app),
                    );
                },
            );

            let overflow = output
                .shapes
                .iter()
                .find_map(|clipped| shape_text_rect(&clipped.shape, "⋯"))
                .expect("collapsed and expanded rails keep the footer overflow control visible");
            assert!(
                overflow.min.x >= 0.0 && overflow.max.x <= width,
                "footer overflow control at {overflow:?} escapes a {width}px rail"
            );

            if width >= 60.0 {
                for color in [fill, stroke] {
                    let well = output
                        .shapes
                        .iter()
                        .find_map(|clipped| shape_rect_with_fill(&clipped.shape, color))
                        .expect("both current color wells remain visible in the expanded rail");
                    assert!(
                        well.min.x >= 0.0 && well.max.x <= width,
                        "color well at {well:?} escapes a {width}px rail"
                    );
                }
            } else {
                for color in [fill, stroke] {
                    assert!(
                        output.shapes.iter().all(|clipped| shape_rect_with_fill(
                            &clipped.shape,
                            color
                        )
                        .is_none()),
                        "compact {width}px rail should put color well {color:?} in the overflow menu"
                    );
                }
            }
            output.textures_delta.clear();
        }
    }

    #[test]
    fn collapsed_footer_overflow_menu_keeps_actions_interactive() {
        let ctx = egui::Context::default();
        for theme in [egui::Theme::Light, egui::Theme::Dark] {
            ctx.style_mut_of(theme, |style| {
                style.interaction.tooltip_delay = 0.0;
                style.interaction.show_tooltips_only_when_still = false;
            });
        }
        let mut app = FireCraft::new(None);
        app.fill = Color32::from_rgb(17, 89, 143);
        app.stroke = Color32::from_rgb(199, 23, 71);

        let mut output = footer_frame(&ctx, &mut app, 32.0, 0.0, Vec::new());
        let overflow = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "⋯"))
            .expect("collapsed rail renders its overflow control");
        output.textures_delta.clear();

        footer_frame(
            &ctx,
            &mut app,
            32.0,
            0.5,
            vec![egui::Event::PointerMoved(overflow)],
        );
        let mut output = footer_frame(&ctx, &mut app, 32.0, 0.9, Vec::new());
        assert!(
            output.shapes.iter().any(|clipped| shape_contains_text(
                &clipped.shape,
                "Fill, stroke, and canvas actions"
            )),
            "the compact overflow control explains what is inside"
        );
        output.textures_delta.clear();

        let output = click_footer(&ctx, &mut app, 32.0, 1.2, overflow);
        let swap_action = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "Swap Fill & Stroke (X)"))
            .expect("opening the collapsed overflow control exposes the color actions");
        assert!(
            output.shapes.iter().any(|clipped| shape_contains_text(
                &clipped.shape,
                "Full-Screen Canvas (Tab / F4)"
            )),
            "the compact menu retains the full-screen action"
        );

        let fill_before = app.fill;
        let stroke_before = app.stroke;
        let _output = click_footer(&ctx, &mut app, 32.0, 2.0, swap_action);
        assert_eq!(app.fill, stroke_before, "overflow swap action is reachable");
        assert_eq!(app.stroke, fill_before, "overflow swap action is reachable");
    }

    #[test]
    fn collapsed_footer_menu_keeps_fill_and_stroke_wells_clickable() {
        let ctx = egui::Context::default();
        let mut app = FireCraft::new(None);
        app.load_demo_showcase();
        app.select_single(Some(0));
        let fill = Color32::from_rgb(17, 89, 143);
        let stroke = Color32::from_rgb(199, 23, 71);
        app.fill = fill;
        app.stroke = stroke;

        let mut output = footer_frame(&ctx, &mut app, 32.0, 0.0, Vec::new());
        let overflow = output
            .shapes
            .iter()
            .find_map(|clipped| shape_text_center(&clipped.shape, "⋯"))
            .expect("collapsed rail renders its overflow control");
        output.textures_delta.clear();

        let _output = click_footer(&ctx, &mut app, 32.0, 1.0, overflow);
        // egui fades popup contents in. Wait through the animation so the swatch paints
        // with its configured Color32 and the test locates the actual hit target.
        let mut output = footer_frame(&ctx, &mut app, 32.0, 1.5, Vec::new());
        let fill_well = output
            .shapes
            .iter()
            .find_map(|clipped| shape_rect_with_fill(&clipped.shape, fill))
            .expect("opening overflow exposes the Fill Color well")
            .center();
        output.textures_delta.clear();

        let mut output = click_footer(&ctx, &mut app, 32.0, 2.0, fill_well);
        assert_eq!(
            app.selected_object().and_then(|object| object.fill),
            Some(fill),
            "clicking the compact Fill Color well applies the active fill"
        );
        output.textures_delta.clear();

        let _output = click_footer(&ctx, &mut app, 32.0, 3.0, overflow);
        let mut output = footer_frame(&ctx, &mut app, 32.0, 3.5, Vec::new());
        let stroke_well = output
            .shapes
            .iter()
            .find_map(|clipped| shape_rect_with_fill(&clipped.shape, stroke))
            .expect("the open overflow retains the Stroke Color well")
            .center();
        output.textures_delta.clear();

        let _output = click_footer(&ctx, &mut app, 32.0, 4.0, stroke_well);
        assert_eq!(
            app.selected_object().and_then(|object| object.stroke),
            Some(stroke),
            "clicking the compact Stroke Color well applies the active stroke"
        );
    }

    fn footer_frame(
        ctx: &egui::Context,
        app: &mut FireCraft,
        width: f32,
        time: f64,
        events: Vec<egui::Event>,
    ) -> egui::FullOutput {
        let mut output = ctx.run_ui(
            egui::RawInput {
                screen_rect: Some(Rect::from_min_size(
                    egui::Pos2::ZERO,
                    Vec2::new(960.0, 240.0),
                )),
                time: Some(time),
                events,
                ..Default::default()
            },
            |ui| {
                ui.allocate_ui_with_layout(
                    Vec2::new(width, 44.0),
                    egui::Layout::top_down(egui::Align::Min),
                    |ui| tools_panel_footer(ui, app),
                );
            },
        );
        output.textures_delta.clear();
        output
    }

    fn click_footer(
        ctx: &egui::Context,
        app: &mut FireCraft,
        width: f32,
        time: f64,
        pos: egui::Pos2,
    ) -> egui::FullOutput {
        footer_frame(ctx, app, width, time, vec![egui::Event::PointerMoved(pos)]);
        footer_frame(
            ctx,
            app,
            width,
            time + 0.1,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: true,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        footer_frame(
            ctx,
            app,
            width,
            time + 0.2,
            vec![
                egui::Event::PointerMoved(pos),
                egui::Event::PointerButton {
                    pos,
                    button: egui::PointerButton::Primary,
                    pressed: false,
                    modifiers: egui::Modifiers::NONE,
                },
            ],
        );
        footer_frame(ctx, app, width, time + 0.3, Vec::new())
    }

    fn shape_text_rect(shape: &egui::Shape, expected: &str) -> Option<Rect> {
        match shape {
            egui::Shape::Text(text) if text.galley.job.text == expected => {
                Some(text.visual_bounding_rect())
            }
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|shape| shape_text_rect(shape, expected)),
            _ => None,
        }
    }

    fn shape_rect_with_fill(shape: &egui::Shape, fill: Color32) -> Option<Rect> {
        match shape {
            egui::Shape::Rect(rect) if rect.fill == fill => Some(rect.rect),
            egui::Shape::Vec(shapes) => shapes
                .iter()
                .find_map(|shape| shape_rect_with_fill(shape, fill)),
            _ => None,
        }
    }

    #[test]
    fn every_tool_appears_once_and_groups_resolve_the_active_member() {
        let mut seen = Vec::new();
        for group in all_groups() {
            assert!(!group.members.is_empty());
            for member in group.members {
                assert!(
                    !seen.contains(&member.tool),
                    "{} appears in more than one tool group",
                    member.tool.name()
                );
                seen.push(member.tool);
            }
            for member in group.members {
                assert_eq!(group.displayed(member.tool).tool, member.tool);
            }
        }
    }

    #[test]
    fn auto_shapes_group_exposes_the_dynamic_shape_tools() {
        let group = all_groups()
            .into_iter()
            .find(|group| group.name == "Shapes")
            .expect("Shapes group");
        for tool in [
            Tool::Rectangle,
            Tool::RoundedRect,
            Tool::Ellipse,
            Tool::Polygon,
            Tool::Star,
        ] {
            assert!(group.contains(tool), "{} missing", tool.name());
        }
    }

    #[test]
    fn grouped_tool_center_selects_tool_and_corner_opens_flyout() {
        for side in [20.0, 24.0] {
            let icon = Rect::from_min_size(egui::Pos2::ZERO, Vec2::splat(side));
            assert!(
                !flyout_corner_hit(icon, icon.center()),
                "the main tool glyph must remain a direct tool-selection target at {side}px"
            );
            assert!(
                flyout_corner_hit(icon, pos2(icon.right() - 3.0, icon.bottom() - 3.0)),
                "the visible corner triangle must open the grouped-tool flyout at {side}px"
            );
        }
    }

    #[test]
    fn vector_tool_options_are_scoped_to_polygon_and_star() {
        for tool in [Tool::Polygon, Tool::Star] {
            assert!(
                tool_has_vector_options(tool),
                "{} needs its shape controls",
                tool.name()
            );
        }
        for tool in [Tool::Select, Tool::Path, Tool::Rectangle, Tool::Line] {
            assert!(
                !tool_has_vector_options(tool),
                "{} should not reserve space for polygon/star controls",
                tool.name()
            );
        }
    }
}
