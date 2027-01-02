//! Align and Paths panel bodies: CS6 Align panel (align/distribute/match/space)
//! and Paths panel (path operations, point editing, stroke-to-fill, etc.).

use crate::app::{FireCraft, Tool};
use crate::doc::LiveEffect;
use crate::icons;
use eframe::egui::{self, Rect, RichText, Sense, Stroke, Ui, Vec2, pos2};

pub(super) fn align_icon_btn(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::AlignIcon,
    enabled: bool,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    let painter = ui.painter();
    let bg = if active {
        palette.accent.gamma_multiply(0.32)
    } else if response.hovered() && enabled {
        palette.well
    } else {
        palette.panel_alt
    };
    painter.rect_filled(rect, 0.0, bg);
    painter.rect_stroke(
        rect,
        0.0,
        Stroke::new(
            1.0,
            if active {
                palette.selection
            } else if response.hovered() && enabled {
                palette.accent
            } else {
                palette.stroke
            },
        ),
        egui::StrokeKind::Middle,
    );
    let fg = if enabled {
        palette.text
    } else {
        palette.text_dim.gamma_multiply(0.6)
    };
    icons::draw_align(painter, rect, icon, fg);
    response.on_hover_text(tooltip)
}

fn path_icon_btn_sized(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::PathIcon,
    enabled: bool,
    tooltip: &str,
    size: Vec2,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
    let painter = ui.painter();
    let bg = if response.is_pointer_button_down_on() && enabled {
        palette.well
    } else if response.hovered() && enabled {
        palette.selection.gamma_multiply(0.28)
    } else {
        palette.panel_alt
    };
    painter.rect_filled(rect, 2.0, bg);
    painter.rect_stroke(
        rect,
        2.0,
        Stroke::new(
            1.0,
            if response.hovered() && enabled {
                palette.accent
            } else {
                palette.stroke
            },
        ),
        egui::StrokeKind::Inside,
    );
    let fg = if enabled {
        palette.text
    } else {
        palette.text_dim.gamma_multiply(0.6)
    };
    let icon_size = rect.height().min(rect.width()).min(24.0);
    let icon_rect = Rect::from_center_size(rect.center(), Vec2::new(icon_size, icon_size));
    icons::draw_path(painter, icon_rect, icon, fg);
    response.on_hover_text(tooltip)
}

fn path_section_header(ui: &mut Ui, p: crate::theme::Palette, label: &str) {
    ui.add_space(3.0);
    ui.label(RichText::new(label).size(10.0).strong().color(p.text_dim));
}

/// Computes balanced column count and button width so a path-tool group fills
/// the available panel width without dead right margins or lonely orphan buttons.
fn path_grid_metrics(avail_width: f32, item_count: usize, min_w: f32, gap: f32) -> (usize, f32) {
    if item_count == 0 {
        return (1, min_w);
    }
    let avail = avail_width.max(min_w);
    let max_cols = (((avail + gap) / (min_w + gap)).floor() as usize)
        .max(1)
        .min(item_count);
    let rows = item_count.div_ceil(max_cols);
    let cols = item_count.div_ceil(rows).max(1);
    let cell_w = ((avail - gap * (cols as f32 - 1.0)) / cols as f32).clamp(24.0, 56.0);
    (cols, cell_w)
}

/// Renders a dynamically wrapped, evenly stretched grid of path action buttons.
fn responsive_path_grid(
    ui: &mut Ui,
    p: crate::theme::Palette,
    items: &[(icons::PathIcon, bool, &str)],
) -> Option<usize> {
    let gap = 4.0;
    let btn_h = 24.0;
    let (cols, cell_w) = path_grid_metrics(ui.available_width(), items.len(), 28.0, gap);
    let mut clicked = None;
    for (row_idx, chunk) in items.chunks(cols).enumerate() {
        ui.horizontal(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
            for (col_idx, (icon, enabled, tip)) in chunk.iter().enumerate() {
                if path_icon_btn_sized(ui, p, *icon, *enabled, tip, Vec2::new(cell_w, btn_h))
                    .clicked()
                    && *enabled
                {
                    clicked = Some(row_idx * cols + col_idx);
                }
            }
        });
    }
    clicked
}

/// Align panel (CS6 top-right tab 2): exact Fireworks CS6 icon layout (`screenshots/Fireworks_Layout_Design.jpg`).
pub(in crate::panels) fn align_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);

    // Top row: Relative To Object / Relative To Canvas toggle aligned with panel width
    ui.horizontal(|ui| {
        ui.label(RichText::new("Align:").small().color(p.text_dim));
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let rel_icon = if app.align_to_canvas {
                icons::AlignIcon::RelativeToCanvas
            } else {
                icons::AlignIcon::RelativeToObject
            };
            let tip = if app.align_to_canvas {
                "Relative To Canvas (click to switch to Relative To Object)"
            } else {
                "Relative To Object (click to switch to Relative To Canvas)"
            };
            if align_icon_btn(ui, p, rel_icon, true, app.align_to_canvas, tip).clicked() {
                app.align_to_canvas = !app.align_to_canvas;
                app.status = if app.align_to_canvas {
                    "Align mode: Relative To Canvas".to_string()
                } else {
                    "Align mode: Relative To Object".to_string()
                };
            }
            let rel_label = if app.align_to_canvas {
                "Relative To Canvas"
            } else {
                "Relative To Object"
            };
            let rel_resp = ui.add(
                egui::Label::new(RichText::new(rel_label).small().color(p.text))
                    .sense(Sense::click()),
            );
            rel_resp.widget_info(|| {
                egui::WidgetInfo::selected(
                    egui::Role::CheckBox,
                    true,
                    app.align_to_canvas,
                    rel_label,
                )
            });
            if rel_resp.clicked() {
                app.align_to_canvas = !app.align_to_canvas;
            }
        });
    });

    // Align row: [Left, Center H, Right]   [Top, Center V, Bottom]
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        for (icon, mode, tip) in [
            (icons::AlignIcon::AlignLeft, "left", "Align Left Edge"),
            (
                icons::AlignIcon::AlignCenterH,
                "center_x",
                "Align Horizontal Center",
            ),
            (icons::AlignIcon::AlignRight, "right", "Align Right Edge"),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.align_selected_to_canvas(mode);
            }
        }
        let gap = (ui.available_width() - 84.0).max(8.0).round();
        ui.add_space(gap);
        for (icon, mode, tip) in [
            (icons::AlignIcon::AlignTop, "top", "Align Top Edge"),
            (
                icons::AlignIcon::AlignCenterV,
                "center_y",
                "Align Vertical Center",
            ),
            (icons::AlignIcon::AlignBottom, "bottom", "Align Bottom Edge"),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.align_selected_to_canvas(mode);
            }
        }
    });

    ui.add_space(4.0);
    // Distribute row: [Top, Center V, Bottom]   [Left, Center H, Right]
    ui.label(RichText::new("Distribute:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
        for (icon, mode, tip) in [
            (
                icons::AlignIcon::DistributeTop,
                "top",
                "Distribute Top Edges",
            ),
            (
                icons::AlignIcon::DistributeCenterV,
                "center_v",
                "Distribute Vertical Centers",
            ),
            (
                icons::AlignIcon::DistributeBottom,
                "bottom",
                "Distribute Bottom Edges",
            ),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.distribute_selected(mode);
            }
        }
        let gap = (ui.available_width() - 84.0).max(8.0).round();
        ui.add_space(gap);
        for (icon, mode, tip) in [
            (
                icons::AlignIcon::DistributeLeft,
                "left",
                "Distribute Left Edges",
            ),
            (
                icons::AlignIcon::DistributeCenterH,
                "center_h",
                "Distribute Horizontal Centers",
            ),
            (
                icons::AlignIcon::DistributeRight,
                "right",
                "Distribute Right Edges",
            ),
        ] {
            if align_icon_btn(ui, p, icon, has_sel, false, tip).clicked() && has_sel {
                app.distribute_selected(mode);
            }
        }
    });

    ui.add_space(4.0);
    // Match Size & Space 2-column row
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(14.0, 4.0);
        ui.vertical(|ui| {
            ui.label(RichText::new("Match Size:").small().color(p.text_dim));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(6.0, 4.0);
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::MatchWidth,
                    has_sel,
                    false,
                    "Match Width",
                )
                .clicked()
                    && has_sel
                {
                    app.match_canvas_dimension(true, false);
                }
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::MatchHeight,
                    has_sel,
                    false,
                    "Match Height",
                )
                .clicked()
                    && has_sel
                {
                    app.match_canvas_dimension(false, true);
                }
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::MatchBoth,
                    has_sel,
                    false,
                    "Match Width and Height",
                )
                .clicked()
                    && has_sel
                {
                    app.match_canvas_dimension(true, true);
                }
            });
        });

        ui.add_space((ui.available_width() - 150.0).max(8.0).round());

        ui.vertical(|ui| {
            ui.label(RichText::new("Space:").small().color(p.text_dim));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::SpaceVertical,
                    has_sel,
                    false,
                    "Space Vertically",
                )
                .clicked()
                    && has_sel
                {
                    app.space_selected(false);
                }
                if align_icon_btn(
                    ui,
                    p,
                    icons::AlignIcon::SpaceHorizontal,
                    has_sel,
                    false,
                    "Space Horizontally",
                )
                .clicked()
                    && has_sel
                {
                    app.space_selected(true);
                }
                egui::ComboBox::from_id_salt("align_space_mode_combo")
                    .width(64.0)
                    .selected_text(&app.space_mode)
                    .show_ui(ui, |ui| {
                        for opt in ["Evenly", "4 px", "8 px", "16 px", "24 px", "32 px"] {
                            if ui.selectable_label(app.space_mode == opt, opt).clicked() {
                                app.space_mode = opt.to_string();
                            }
                        }
                    });
            });
        });
    });
}

/// Path panel (CS6 top-right tab 3): Combine Paths and Alter Paths groups; the
/// Edit Points / Select Points groups live in [`path_points_panel`].
pub(in crate::panels) fn paths_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

    // 1. Combine Paths (6 icons)
    path_section_header(ui, p, "COMBINE PATHS");
    let combine = [
        (icons::PathIcon::Join, has_sel, "Join Paths (Ctrl+J)"),
        (
            icons::PathIcon::Split,
            has_sel,
            "Split Paths (Ctrl+Shift+J)",
        ),
        (icons::PathIcon::Union, has_sel, "Union Paths"),
        (icons::PathIcon::Intersect, has_sel, "Intersect Paths"),
        (icons::PathIcon::Punch, has_sel, "Punch Paths"),
        (icons::PathIcon::Crop, has_sel, "Crop Paths"),
    ];
    if let Some(idx) = responsive_path_grid(ui, p, &combine) {
        let ops = ["join", "split", "union", "intersect", "punch", "crop"];
        app.combine_paths_op(ops[idx]);
    }

    ui.separator();

    // 2. Alter Paths (13 icons)
    path_section_header(ui, p, "ALTER PATHS");
    let alter = [
        (icons::PathIcon::Simplify, has_sel, "Simplify Path"),
        (
            icons::PathIcon::ExpandStroke,
            has_sel,
            "Expand Stroke (+4 px)",
        ),
        (icons::PathIcon::InsetExpand, has_sel, "Inset Path (-4 px)"),
        (icons::PathIcon::HardEdge, has_sel, "Hard Path Edge"),
        (
            icons::PathIcon::AntiAlias,
            false,
            "Anti-Alias Edge (always on)",
        ),
        (
            icons::PathIcon::FeatherEdge,
            has_sel,
            "Feather Path Edge (Gaussian Blur)",
        ),
        (
            icons::PathIcon::StrokeToFill,
            has_sel,
            "Convert Stroke to Fill",
        ),
        (
            icons::PathIcon::ReverseDirection,
            has_sel,
            "Reverse Path Direction",
        ),
        (icons::PathIcon::ClosePath, has_sel, "Close Path Contour"),
        (icons::PathIcon::OpenPath, has_sel, "Open Path Contour"),
        (
            icons::PathIcon::PathToMarquee,
            has_sel,
            "Convert Path to Marquee",
        ),
        (icons::PathIcon::SnapToPixel, has_sel, "Snap to Pixel"),
        (
            icons::PathIcon::FlattenPath,
            has_sel,
            "Flatten Path to Editable Vector Contour",
        ),
    ];
    if let Some(idx) = responsive_path_grid(ui, p, &alter) {
        match idx {
            0 => app.simplify_selected_path(),
            1 => app.expand_selected_bounds(4.0),
            2 => app.expand_selected_bounds(-4.0),
            3 => app.remove_selected_feather(),
            5 => app.add_live_effect(LiveEffect::GaussianBlur {
                radius: 3.0,
                enabled: true,
            }),
            6 => app.convert_stroke_to_fill(),
            7 => app.reverse_selected_path(),
            8 | 9 => app.toggle_selected_path_closed(),
            10 => {
                app.set_tool(Tool::Marquee);
                app.status = "Converted path bounds to Marquee selection".to_string();
            }
            11 => app.snap_selected_to_pixel(),
            12 => app.convert_selected_to_path(),
            _ => {}
        }
    }
}

/// Path Points panel: the Edit Points and Select Points sections split out of
/// the Path panel into a dedicated point-editing surface (CS6 keeps anchor
/// editing on its own panel).
pub(in crate::panels) fn path_points_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

    // 1. Edit Points (14 icons)
    path_section_header(ui, p, "EDIT POINTS");
    let edit_pts = [
        (icons::PathIcon::AddPoints, has_sel, "Add Points"),
        (icons::PathIcon::DeletePoints, has_sel, "Delete Points"),
        (
            icons::PathIcon::CornerPoint,
            has_sel,
            "Convert to Corner Point",
        ),
        (
            icons::PathIcon::SmoothPoint,
            has_sel,
            "Convert to Smooth Point",
        ),
        (
            icons::PathIcon::RoundPoints,
            has_sel,
            "Round Points (+6 px)",
        ),
        (
            icons::PathIcon::FilletPoints,
            has_sel,
            "Fillet Points (+10 px)",
        ),
        (icons::PathIcon::ChamferPoints, has_sel, "Chamfer Points"),
        (icons::PathIcon::BreakPath, has_sel, "Break Path at Points"),
        (icons::PathIcon::JoinPoints, has_sel, "Join Points"),
        (
            icons::PathIcon::AlignPointsH,
            has_sel,
            "Align Points Horizontally",
        ),
        (
            icons::PathIcon::AlignPointsV,
            has_sel,
            "Align Points Vertically",
        ),
        (
            icons::PathIcon::KnifeSplit,
            has_sel,
            "Knife / Split Contour",
        ),
        (icons::PathIcon::ExtendPath, has_sel, "Extend Path"),
        (icons::PathIcon::SharpApex, has_sel, "Sharpen Corner"),
    ];
    if let Some(idx) = responsive_path_grid(ui, p, &edit_pts) {
        match idx {
            0 => app.add_points_to_selected_path(),
            1 => app.delete_point_from_selected_path(),
            2 | 13 => app.convert_selected_path_points_to_corner(),
            3 => app.convert_selected_path_points_to_smooth(),
            4 => app.round_selected_path_points(6.0),
            5 => app.fillet_selected_path_points(10.0),
            6 => app.chamfer_selected_path_points(10.0),
            7 | 11 => app.split_selected_path(),
            8 => app.combine_paths_op("join"),
            9 => app.align_selected_path_points(true),
            10 => app.align_selected_path_points(false),
            12 => app.extend_selected_path(),
            _ => {}
        }
    }

    ui.separator();

    // 2. Select Points (5 icons + framed CS6 node-chain visual indicator)
    path_section_header(ui, p, "SELECT POINTS");
    let select_pts = [
        (
            icons::PathIcon::InversePoints,
            has_sel,
            "Inverse Point Selection (Subselect Tool)",
        ),
        (
            icons::PathIcon::SelectAllPoints,
            has_sel,
            "Select All Points on Path",
        ),
        (
            icons::PathIcon::FirstPoint,
            has_sel,
            "Select First Point on Contour",
        ),
        (
            icons::PathIcon::PrevPoint,
            has_sel,
            "Select Previous Point on Contour",
        ),
        (
            icons::PathIcon::NextPoint,
            has_sel,
            "Select Next Point on Contour",
        ),
    ];
    let gap = 4.0;
    let avail = ui.available_width().max(64.0);
    let show_diag_inline = avail >= 210.0;
    let diag_w = if show_diag_inline { 50.0 } else { 0.0 };
    let grid_w = if show_diag_inline {
        (avail - diag_w - gap).max(120.0)
    } else {
        avail
    };
    let (cols, cell_w) = path_grid_metrics(grid_w, select_pts.len(), 28.0, gap);
    let mut sel_clicked = None;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
            for (row_idx, chunk) in select_pts.chunks(cols).enumerate() {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                    for (col_idx, (icon, enabled, tip)) in chunk.iter().enumerate() {
                        if path_icon_btn_sized(ui, p, *icon, *enabled, tip, Vec2::new(cell_w, 24.0))
                            .clicked()
                            && *enabled
                        {
                            sel_clicked = Some(row_idx * cols + col_idx);
                        }
                    }
                });
            }
        });
        if show_diag_inline {
            let (diag_r, diag_resp) =
                ui.allocate_exact_size(Vec2::new(diag_w, 24.0), Sense::hover());
            let painter = ui.painter();
            painter.rect_filled(diag_r, 2.0, p.well);
            painter.rect_stroke(
                diag_r,
                2.0,
                Stroke::new(1.0, p.stroke),
                egui::StrokeKind::Inside,
            );
            let y_top = diag_r.top() + 7.0;
            let y_bot = diag_r.bottom() - 6.0;
            painter.line_segment(
                [
                    pos2(diag_r.left() + 7.0, y_top),
                    pos2(diag_r.right() - 7.0, y_top),
                ],
                Stroke::new(1.0, p.text_dim),
            );
            painter.rect_stroke(
                Rect::from_min_max(
                    pos2(diag_r.left() + 12.0, y_top),
                    pos2(diag_r.right() - 12.0, y_bot),
                ),
                0.0,
                Stroke::new(1.0, p.text_dim),
                egui::StrokeKind::Middle,
            );
            for nx in [diag_r.left() + 7.0, diag_r.center().x, diag_r.right() - 7.0] {
                painter.rect_filled(
                    Rect::from_center_size(pos2(nx, y_top), Vec2::splat(3.2)),
                    0.0,
                    p.text,
                );
            }
            diag_resp.on_hover_text("Point chain reference");
        }
    });
    if let Some(idx) = sel_clicked {
        match idx {
            0 => app.invert_path_point_selection(),
            1 => app.select_all_path_points(),
            2 => app.select_first_path_point(),
            3 => app.select_previous_path_point(),
            4 => app.select_next_path_point(),
            _ => {}
        }
    }
}
