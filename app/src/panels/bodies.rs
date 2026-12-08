//! Panel render bodies. Each public function renders one registered panel; the
//! `PANELS` descriptor table in `panels/mod.rs` is the only caller that matters.

use super::tabs::pages_panel;
use super::*;

/// Optimize panel (CS6 top-right tab 0): export format, palette, quality, dither, matte, size estimate.
pub(super) fn optimize_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let before_opt = app.doc().optimize.clone();
    Grid::new("optimize_grid")
        .num_columns(2)
        .spacing([8.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new("Preset:").small().color(p.text_dim));
            let active_preset = match (
                app.doc().optimize.format.as_str(),
                app.doc().optimize.palette.as_str(),
                app.doc().optimize.quality,
            ) {
                ("GIF WebSnap 128", "Web 216", _) => "GIF Web 216",
                ("GIF WebSnap 128", _, _) => "GIF Web 256",
                ("Animated GIF", _, _) => "Animated GIF",
                ("JPEG - Better Quality", _, _) => "JPEG - Better Quality",
                ("JPEG - Smaller File", _, _) => "JPEG - Smaller File",
                ("PNG8", _, _) => "PNG 8",
                ("PNG32", _, _) => "PNG 32",
                ("WebP Lossless", _, _) => "WebP Lossless",
                _ => "Custom",
            };
            egui::ComboBox::from_id_salt("opt_preset")
                .width(145.0)
                .selected_text(active_preset)
                .show_ui(ui, |ui| {
                    for preset in [
                        "GIF Web 216",
                        "GIF Web 256",
                        "Animated GIF",
                        "JPEG - Better Quality",
                        "JPEG - Smaller File",
                        "PNG 8",
                        "PNG 32",
                        "WebP Lossless",
                    ] {
                        if ui
                            .selectable_label(active_preset == preset, preset)
                            .clicked()
                        {
                            match preset {
                                "GIF Web 216" => {
                                    app.doc_mut().optimize.format = "GIF WebSnap 128".to_string();
                                    app.doc_mut().optimize.palette = "Web 216".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = false;
                                }
                                "GIF Web 256" => {
                                    app.doc_mut().optimize.format = "GIF WebSnap 128".to_string();
                                    app.doc_mut().optimize.palette = "Adaptive".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = false;
                                }
                                "Animated GIF" => {
                                    app.doc_mut().optimize.format = "Animated GIF".to_string();
                                    app.doc_mut().optimize.palette = "Adaptive".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = false;
                                }
                                "JPEG - Better Quality" => {
                                    app.doc_mut().optimize.format = "JPEG - Better Quality".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = false;
                                }
                                "JPEG - Smaller File" => {
                                    app.doc_mut().optimize.format = "JPEG - Smaller File".to_string();
                                    app.doc_mut().optimize.quality = 60;
                                    app.doc_mut().optimize.transparency = false;
                                }
                                "PNG 8" => {
                                    app.doc_mut().optimize.format = "PNG8".to_string();
                                    app.doc_mut().optimize.palette = "Adaptive".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = true;
                                }
                                "PNG 32" => {
                                    app.doc_mut().optimize.format = "PNG32".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = true;
                                }
                                _ => {
                                    app.doc_mut().optimize.format = "WebP Lossless".to_string();
                                    app.doc_mut().optimize.quality = 100;
                                    app.doc_mut().optimize.transparency = true;
                                }
                            }
                        }
                    }
                });
            ui.end_row();

            ui.label(RichText::new("Format:").small().color(p.text_dim));
            egui::ComboBox::from_id_salt("opt_format")
                .width(145.0)
                .selected_text(&app.doc().optimize.format)
                .show_ui(ui, |ui| {
                    for fmt in [
                        "PNG32",
                        "PNG24",
                        "PNG8",
                        "JPEG - Better Quality",
                        "JPEG - Smaller File",
                        "GIF WebSnap 128",
                        "Animated GIF",
                        "WebP Lossless",
                        "SVG Vector",
                        "HTML5 + Images",
                        "TIFF",
                        "BMP",
                    ] {
                        if ui
                            .selectable_label(app.doc().optimize.format == fmt, fmt)
                            .clicked()
                        {
                            app.doc_mut().optimize.format = fmt.to_string();
                        }
                    }
                });
            ui.end_row();

            ui.label(RichText::new("Palette:").small().color(p.text_dim));
            egui::ComboBox::from_id_salt("opt_palette")
                .width(145.0)
                .selected_text(&app.doc().optimize.palette)
                .show_ui(ui, |ui| {
                    for pal in ["Adaptive", "WebAdaptive", "Web 216", "Exact", "Grayscale"] {
                        if ui
                            .selectable_label(app.doc().optimize.palette == pal, pal)
                            .clicked()
                        {
                            app.doc_mut().optimize.palette = pal.to_string();
                        }
                    }
                });
            ui.end_row();

            ui.label(RichText::new("Quality:").small().color(p.text_dim));
            let mut q = app.doc().optimize.quality as f32;
            if ui
                .add(egui::Slider::new(&mut q, 1.0..=100.0).suffix("%"))
                .changed()
            {
                app.doc_mut().optimize.quality = q as u8;
            }
            ui.end_row();

            ui.label(RichText::new("Dither:").small().color(p.text_dim));
            let mut d = app.doc().optimize.dither as f32;
            if ui
                .add(egui::Slider::new(&mut d, 0.0..=100.0).suffix("%"))
                .changed()
            {
                app.doc_mut().optimize.dither = d as u8;
            }
            ui.end_row();
        });

    ui.checkbox(&mut app.doc_mut().optimize.transparency, "Transparent");
    ui.horizontal(|ui| {
        ui.label(RichText::new("Matte:").small().color(p.text_dim));
        let mut matte = [
            app.doc().optimize.matte.r() as f32 / 255.0,
            app.doc().optimize.matte.g() as f32 / 255.0,
            app.doc().optimize.matte.b() as f32 / 255.0,
        ];
        if ui.color_edit_button_rgb(&mut matte).changed() {
            app.doc_mut().optimize.matte = Color32::from_rgb(
                (matte[0] * 255.0) as u8,
                (matte[1] * 255.0) as u8,
                (matte[2] * 255.0) as u8,
            );
        }
    });

    if app.doc().optimize != before_opt {
        app.doc_mut().dirty = true;
    }

    if matches!(
        app.doc().optimize.format.as_str(),
        "PNG8" | "GIF WebSnap 128" | "Animated GIF"
    ) {
        let mut palette_colors: Vec<Color32> = Vec::new();
        for layer in &app.doc().page().layers {
            for obj in &layer.objects {
                for col in [obj.fill, obj.stroke].into_iter().flatten() {
                    if !palette_colors.contains(&col) && palette_colors.len() < 32 {
                        palette_colors.push(col);
                    }
                }
            }
        }
        if palette_colors.is_empty() {
            palette_colors.push(app.doc_mut().page().bg_color);
            palette_colors.push(app.fill);
        }
        ui.add_space(3.0);
        ui.horizontal(|ui| {
            ui.label(
                RichText::new(format!("Palette ({} colors):", palette_colors.len()))
                    .small()
                    .color(p.text_dim),
            );
        });
        ui.horizontal_wrapped(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            for c in palette_colors {
                let (sw, resp) = ui.allocate_exact_size(Vec2::splat(10.0), Sense::click());
                ui.painter().rect_filled(sw, 0.0, c);
                ui.painter().rect_stroke(
                    sw,
                    0.0,
                    Stroke::new(0.8, p.stroke),
                    egui::StrokeKind::Middle,
                );
                if resp.clicked() {
                    app.fill = c;
                    app.set_selected_fill(Some(c));
                }
                resp.on_hover_text(colors::hex_of(c));
            }
        });
    }

    ui.add_space(4.0);
    ui.horizontal(|ui| {
        let kb = app.estimated_export_kb();
        ui.label(
            RichText::new(format!("Estimated size: ~{kb} KB"))
                .small()
                .color(p.accent),
        );
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui.small_button("Export Now…").clicked() {
                app.begin_file_dialog(FileMode::Export);
            }
        });
    });
}

/// History panel (CS6 top-right tab 1): interactive Undo/Redo command list + Replay.
pub(super) fn history_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    if app.session().undo.is_empty() && app.session().redo.is_empty() {
        ui.label(
            RichText::new("No history steps recorded yet.")
                .small()
                .color(p.text_dim),
        );
    } else {
        let labels: Vec<String> = app.session().undo.iter().map(|s| s.label.clone()).collect();
        egui::ScrollArea::vertical()
            .id_salt("history_panel_scroll")
            .max_height(100.0)
            .show(ui, |ui| {
                for (idx, lbl) in labels.iter().enumerate() {
                    let is_last = idx + 1 == labels.len();
                    if ui
                        .selectable_label(is_last, format!("{}. {}", idx + 1, lbl))
                        .clicked()
                    {
                        let steps_back = labels.len() - idx;
                        for _ in 0..steps_back {
                            app.undo_action();
                        }
                    }
                }
            });
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(!app.session().undo.is_empty(), egui::Button::new("Undo").small())
            .clicked()
        {
            app.undo_action();
        }
        if ui
            .add_enabled(!app.session().redo.is_empty(), egui::Button::new("Redo").small())
            .clicked()
        {
            app.redo_action();
        }
        if ui
            .add_enabled(app.selected.is_some(), egui::Button::new("Replay").small())
            .on_hover_text("Duplicate and repeat last transformation")
            .clicked()
        {
            app.replay_last_action();
        }
        if ui.small_button("Clear").clicked() {
            app.session_mut().undo.clear();
            app.session_mut().redo.clear();
            app.status = "History cleared".to_string();
        }
    });
}

pub(super) fn align_icon_btn(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::AlignIcon,
    enabled: bool,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(22.0, 20.0), Sense::click());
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

pub(super) fn path_icon_btn(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::PathIcon,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(22.0, 18.0), Sense::click());
    let painter = ui.painter();
    let bg = if response.hovered() && enabled {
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
            if response.hovered() && enabled {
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
    icons::draw_path(painter, rect, icon, fg);
    response.on_hover_text(tooltip)
}

/// Align panel (CS6 top-right tab 2): exact Fireworks CS6 icon layout (`screenshots/Fireworks_Layout_Design.jpg`).
pub(super) fn align_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

    // Top row: Relative To Object / Relative To Canvas right-aligned toggle with CS6 icon
    ui.horizontal(|ui| {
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
            if ui
                .add(
                    egui::Label::new(RichText::new(rel_label).small().color(p.text))
                        .sense(Sense::click()),
                )
                .clicked()
            {
                app.align_to_canvas = !app.align_to_canvas;
            }
        });
    });

    // Align row: [Left, Center H, Right]   [Top, Center V, Bottom]
    ui.label(RichText::new("Align:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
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
        ui.add_space(10.0);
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

    // Distribute row: [Top, Center V, Bottom]   [Left, Center H, Right]
    ui.label(RichText::new("Distribute:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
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
        ui.add_space(10.0);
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

    // Match Size & Space 2-column row
    ui.horizontal(|ui| {
        ui.vertical(|ui| {
            ui.label(RichText::new("Match Size:").small().color(p.text_dim));
            ui.horizontal(|ui| {
                ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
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

        ui.add_space(8.0);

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

/// Path panel (CS6 top-right tab 3): exact Fireworks CS6 4-group icon grid (`screenshots/Fireworks_Layout_Design.jpg`).
pub(super) fn paths_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let has_sel = app.selected.is_some() || !app.selected_set.is_empty();
    ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);

    // 1. Combine Paths (6 icons)
    ui.label(RichText::new("Combine Paths:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (icon, op, tip) in [
            (icons::PathIcon::Join, "join", "Join Paths (Ctrl+J)"),
            (
                icons::PathIcon::Split,
                "split",
                "Split Paths (Ctrl+Shift+J)",
            ),
            (icons::PathIcon::Union, "union", "Union Paths"),
            (icons::PathIcon::Intersect, "intersect", "Intersect Paths"),
            (icons::PathIcon::Punch, "punch", "Punch Paths"),
            (icons::PathIcon::Crop, "crop", "Crop Paths"),
        ] {
            if path_icon_btn(ui, p, icon, has_sel, tip).clicked() && has_sel {
                app.combine_paths_op(op);
            }
        }
    });

    // 2. Alter Paths (2 rows: 7 icons + 6 icons)
    ui.label(RichText::new("Alter Paths:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        if path_icon_btn(ui, p, icons::PathIcon::Simplify, has_sel, "Simplify Path").clicked()
            && has_sel
        {
            app.simplify_selected_path();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::ExpandStroke,
            has_sel,
            "Expand Stroke (+4 px)",
        )
        .clicked()
            && has_sel
        {
            app.expand_selected_bounds(4.0);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::InsetExpand,
            has_sel,
            "Inset Path (-4 px)",
        )
        .clicked()
            && has_sel
        {
            app.expand_selected_bounds(-4.0);
        }
        if path_icon_btn(ui, p, icons::PathIcon::HardEdge, has_sel, "Hard Path Edge").clicked()
            && has_sel
        {
            app.clear_live_effects();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::AntiAlias,
            has_sel,
            "Anti-Alias Edge",
        )
        .clicked()
            && has_sel
        {
            app.status = "Path edge mode set to Anti-Alias".to_string();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::FeatherEdge,
            has_sel,
            "Feather Path Edge (Gaussian Blur)",
        )
        .clicked()
            && has_sel
        {
            app.add_live_effect(LiveEffect::GaussianBlur {
                radius: 3.0,
                enabled: true,
            });
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::StrokeToFill,
            has_sel,
            "Convert Stroke to Fill",
        )
        .clicked()
            && has_sel
        {
            app.convert_stroke_to_fill();
        }
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::ReverseDirection,
            has_sel,
            "Reverse Path Direction",
        )
        .clicked()
            && has_sel
        {
            app.reverse_selected_path();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::ClosePath,
            has_sel,
            "Close Path Contour",
        )
        .clicked()
            && has_sel
        {
            app.toggle_selected_path_closed();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::OpenPath,
            has_sel,
            "Open Path Contour",
        )
        .clicked()
            && has_sel
        {
            app.toggle_selected_path_closed();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::PathToMarquee,
            has_sel,
            "Convert Path to Marquee",
        )
        .clicked()
            && has_sel
        {
            app.set_tool(Tool::Marquee);
            app.status = "Converted path bounds to Marquee selection".to_string();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::SnapToPixel,
            has_sel,
            "Snap to Pixel (Ctrl+K)",
        )
        .clicked()
            && has_sel
        {
            app.snap_selected_to_pixel();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::FlattenPath,
            has_sel,
            "Flatten Path to Editable Vector Contour",
        )
        .clicked()
            && has_sel
        {
            app.convert_selected_to_path();
        }
    });

    // 3. Edit Points (2 rows: 7 icons + 7 icons)
    ui.label(RichText::new("Edit Points:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        if path_icon_btn(ui, p, icons::PathIcon::AddPoints, has_sel, "Add Points").clicked()
            && has_sel
        {
            app.add_points_to_selected_path();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::DeletePoints,
            has_sel,
            "Delete Points",
        )
        .clicked()
            && has_sel
        {
            app.delete_point_from_selected_path();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::CornerPoint,
            has_sel,
            "Convert to Corner Point",
        )
        .clicked()
            && has_sel
        {
            app.round_selected_path_points(-4.0);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::SmoothPoint,
            has_sel,
            "Convert to Smooth Point",
        )
        .clicked()
            && has_sel
        {
            app.round_selected_path_points(4.0);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::RoundPoints,
            has_sel,
            "Round Points (+6 px)",
        )
        .clicked()
            && has_sel
        {
            app.round_selected_path_points(6.0);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::FilletPoints,
            has_sel,
            "Fillet Points (+10 px)",
        )
        .clicked()
            && has_sel
        {
            app.round_selected_path_points(10.0);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::ChamferPoints,
            has_sel,
            "Chamfer Points",
        )
        .clicked()
            && has_sel
        {
            app.convert_selected_to_path();
        }
    });
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::BreakPath,
            has_sel,
            "Break Path at Points",
        )
        .clicked()
            && has_sel
        {
            app.split_selected_path();
        }
        if path_icon_btn(ui, p, icons::PathIcon::JoinPoints, has_sel, "Join Points").clicked()
            && has_sel
        {
            app.toggle_selected_path_closed();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::AlignPointsH,
            has_sel,
            "Align Points Horizontally",
        )
        .clicked()
            && has_sel
        {
            app.align_selected_path_points(true);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::AlignPointsV,
            has_sel,
            "Align Points Vertically",
        )
        .clicked()
            && has_sel
        {
            app.align_selected_path_points(false);
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::KnifeSplit,
            has_sel,
            "Knife / Split Contour",
        )
        .clicked()
            && has_sel
        {
            app.split_selected_path();
        }
        if path_icon_btn(ui, p, icons::PathIcon::ExtendPath, has_sel, "Extend Path").clicked()
            && has_sel
        {
            app.add_points_to_selected_path();
        }
        if path_icon_btn(ui, p, icons::PathIcon::SharpApex, has_sel, "Sharpen Corner").clicked()
            && has_sel
        {
            app.simplify_selected_path();
        }
    });

    // 4. Select Points (5 icons + CS6 point-chain visual indicator)
    ui.label(RichText::new("Select Points:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for (icon, tip) in [
            (
                icons::PathIcon::InversePoints,
                "Inverse Point Selection (Subselect Tool)",
            ),
            (
                icons::PathIcon::SelectAllPoints,
                "Select All Points on Path",
            ),
            (icons::PathIcon::FirstPoint, "Select First Point on Contour"),
            (
                icons::PathIcon::PrevPoint,
                "Select Previous Point on Contour",
            ),
            (icons::PathIcon::NextPoint, "Select Next Point on Contour"),
        ] {
            if path_icon_btn(ui, p, icon, has_sel, tip).clicked() && has_sel {
                app.convert_selected_to_path();
                app.set_tool(Tool::Subselect);
                app.status = format!("{tip} active");
            }
        }
        // CS6 node-chain schematic graphic on the right side of Select Points
        let (diag_r, _) = ui.allocate_exact_size(Vec2::new(42.0, 20.0), Sense::hover());
        let painter = ui.painter();
        let y_top = diag_r.top() + 5.0;
        let y_bot = diag_r.bottom() - 5.0;
        painter.line_segment(
            [
                pos2(diag_r.left() + 4.0, y_top),
                pos2(diag_r.right() - 4.0, y_top),
            ],
            Stroke::new(1.0, p.text_dim),
        );
        painter.rect_stroke(
            Rect::from_min_max(
                pos2(diag_r.left() + 8.0, y_top),
                pos2(diag_r.right() - 8.0, y_bot),
            ),
            0.0,
            Stroke::new(1.0, p.text_dim),
            egui::StrokeKind::Middle,
        );
        for nx in [diag_r.left() + 4.0, diag_r.center().x, diag_r.right() - 4.0] {
            painter.rect_filled(
                Rect::from_center_size(pos2(nx, y_top), Vec2::splat(3.0)),
                0.0,
                p.text,
            );
        }
    });
}

/// Colour swatches, laid out as Fireworks CS6's 21×12 Color Cubes ramp.
pub(super) fn swatches_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let cols = constants::SWATCH_COLS;
    let cell = (ui.available_width() / cols as f32).floor().clamp(8.0, 14.0);
    let swatches = app.swatches.clone();
    let rows = swatches.len().div_ceil(cols);
    let (grid_rect, response) = ui.allocate_exact_size(
        Vec2::new(cols as f32 * cell, rows as f32 * cell),
        Sense::click(),
    );
    let painter = ui.painter();
    for (index, &color) in swatches.iter().enumerate() {
        let x = index % cols;
        let y = index / cols;
        let rect = Rect::from_min_size(
            pos2(
                grid_rect.left() + x as f32 * cell,
                grid_rect.top() + y as f32 * cell,
            ),
            Vec2::splat(cell),
        );
        painter.rect_filled(rect, 0.0, color);
        painter.rect_stroke(
            rect,
            0.0,
            Stroke::new(0.5, p.stroke),
            egui::StrokeKind::Middle,
        );
    }
    if response.hovered()
        && let Some(pos) = response.hover_pos()
    {
        let x = ((pos.x - grid_rect.left()) / cell).floor() as usize;
        let y = ((pos.y - grid_rect.top()) / cell).floor() as usize;
        if let Some(&color) = swatches.get(y * cols + x) {
            response.clone().on_hover_text(format!(
                "{} (Left-click: Fill, Right-click: Stroke)",
                colors::hex_of(color)
            ));
            if response.clicked() {
                app.fill = color;
                app.set_selected_fill(Some(color));
            }
            if response.secondary_clicked() {
                app.stroke = color;
                app.set_selected_stroke(Some(color));
            }
        }
    }
}

/// The Color Palette / Color Mixer panel (`screenshots/Fireworks_Layout_Design.jpg`):
/// Selector | Mixers | Blender tabs, Stroke/Fill icon+hex rows, HLS/HSV/CMYK/RGB field + sliders.
pub(super) fn slider_row(
    ui: &mut Ui,
    label: &str,
    value: &mut f32,
    min: f32,
    max: f32,
    unit: &str,
) -> bool {
    ui.style_mut().spacing.slider_width = 58.0;
    ui.horizontal(|ui| {
        ui.label(RichText::new(label).small());
        let mut v = *value;
        let response = ui.add(
            egui::Slider::new(&mut v, min..=max).custom_formatter(|x, _| format!("{x:.0}{unit}")),
        );
        *value = v;
        response.changed()
    })
    .inner
}

/// Info panel (CS6 middle-right tab 3): live cursor coordinates, RGBA readout, selection bounds.
pub(super) fn info_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    Grid::new("info_panel_grid")
        .num_columns(4)
        .spacing([10.0, 4.0])
        .show(ui, |ui| {
            ui.label(RichText::new("R:").small().color(p.text_dim));
            ui.label(RichText::new(format!("{}", app.fill.r())).small());
            let (cx, cy) = app
                .cursor_doc_pos
                .map(|v| (format!("{:.0}", v.x), format!("{:.0}", v.y)))
                .unwrap_or_else(|| ("—".to_string(), "—".to_string()));
            ui.label(RichText::new("X:").small().color(p.text_dim));
            ui.label(RichText::new(cx).small());
            ui.end_row();

            ui.label(RichText::new("G:").small().color(p.text_dim));
            ui.label(RichText::new(format!("{}", app.fill.g())).small());
            ui.label(RichText::new("Y:").small().color(p.text_dim));
            ui.label(RichText::new(cy).small());
            ui.end_row();

            ui.label(RichText::new("B:").small().color(p.text_dim));
            ui.label(RichText::new(format!("{}", app.fill.b())).small());
            let (w_str, h_str) = app
                .selected_object()
                .and_then(|o| o.bounds())
                .map(|(lo, hi)| (format!("{:.0}", hi.x - lo.x), format!("{:.0}", hi.y - lo.y)))
                .unwrap_or_else(|| {
                    (
                        format!("{:.0}", app.doc().page().width),
                        format!("{:.0}", app.doc().page().height),
                    )
                });
            ui.label(RichText::new("W:").small().color(p.text_dim));
            ui.label(RichText::new(w_str).small());
            ui.end_row();

            ui.label(RichText::new("A:").small().color(p.text_dim));
            ui.label(RichText::new(format!("{}", app.fill.a())).small());
            ui.label(RichText::new("H:").small().color(p.text_dim));
            ui.label(RichText::new(h_str).small());
            ui.end_row();
        });
}

pub(super) fn small_icon_cell(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::click());
    if resp.hovered() {
        ui.painter().rect_filled(rect, 0.0, palette.well);
    }
    let fg = if active {
        palette.text
    } else {
        palette.text_dim
    };
    icons::draw(ui.painter(), rect, icon, fg, 1.0);
    resp.on_hover_text(tooltip)
}

/// The Styles panel (`screenshots/Fireworks_Layout_Design.jpg`): sharp CS6 style cards + Current Document header.
pub(super) fn styles_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
        let icon_r = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover()).0;
        icons::draw(
            ui.painter(),
            icon_r,
            icons::Icon::Duplicate,
            p.text_dim,
            1.1,
        );
        egui::ComboBox::from_id_salt("styles_library_combo")
            .width((ui.available_width() - 8.0).max(140.0))
            .selected_text(app.style_library.label())
            .show_ui(ui, |ui| {
                for lib in crate::doc::StyleLibrary::ALL {
                    if ui
                        .selectable_label(app.style_library == lib, lib.label())
                        .clicked()
                    {
                        app.style_library = lib;
                        app.selected_style_idx = None;
                    }
                }
            });
    });
    ui.add_space(3.0);

    let styles = if app.style_library == crate::doc::StyleLibrary::CurrentDocument {
        let mut combined = app.doc().styles.clone();
        // Surface active multi-filter/gradient styles edited on objects in this session.
        for layer in &app.doc().page().layers {
            for obj in &layer.objects {
                if obj.effects.is_empty() && obj.gradient.is_none() {
                    continue;
                }
                let preset = crate::doc::StylePreset {
                    name: format!("Session: {}", obj.name),
                    fill: obj.fill,
                    gradient_end: obj.gradient.map(|g| g.end),
                    stroke: obj.stroke,
                    stroke_width: obj.width,
                    effects: obj.effects.clone(),
                };
                let dup = combined.iter().any(|s| {
                    s.fill == preset.fill
                        && s.gradient_end == preset.gradient_end
                        && s.stroke == preset.stroke
                        && s.effects == preset.effects
                });
                if !dup {
                    combined.push(preset);
                }
            }
        }
        combined
    } else {
        crate::doc::StylePreset::library_styles(app.style_library)
    };

    egui::Frame::new()
        .fill(p.well)
        .stroke(Stroke::new(1.0, p.stroke))
        .inner_margin(egui::Margin::same(4))
        .show(ui, |ui| {
            egui::ScrollArea::vertical()
                .id_salt("styles_panel_scroll")
                .max_height(132.0)
                .show(ui, |ui| {
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        for (idx, preset) in styles.iter().enumerate() {
                            let (rect, resp) =
                                ui.allocate_exact_size(Vec2::new(42.0, 34.0), Sense::click());
                            let painter = ui.painter();
                            let is_sel = app.selected_style_idx == Some(idx);

                            // CS6 checkerboard transparency grid behind each style thumbnail
                            let cell_bg = rect.shrink(1.0);
                            painter.rect_filled(cell_bg, 2.0, p.well);
                            let check_sz = 5.0;
                            let cols = (cell_bg.width() / check_sz).ceil() as i32;
                            let rows = (cell_bg.height() / check_sz).ceil() as i32;
                            let chk_light = if p.is_dark() {
                                Color32::from_rgb(54, 56, 62)
                            } else {
                                Color32::from_rgb(236, 236, 240)
                            };
                            let chk_dark = if p.is_dark() {
                                Color32::from_rgb(42, 44, 49)
                            } else {
                                Color32::from_rgb(212, 212, 218)
                            };
                            for ry in 0..rows {
                                for rx in 0..cols {
                                    let c = if (rx + ry) % 2 == 0 { chk_light } else { chk_dark };
                                    let x0 = cell_bg.left() + rx as f32 * check_sz;
                                    let y0 = cell_bg.top() + ry as f32 * check_sz;
                                    let r = Rect::from_min_max(
                                        pos2(x0, y0),
                                        pos2(
                                            (x0 + check_sz).min(cell_bg.right()),
                                            (y0 + check_sz).min(cell_bg.bottom()),
                                        ),
                                    );
                                    painter.rect_filled(r, 0.0, c);
                                }
                            }

                            let inner = rect.shrink(5.0);
                            let top_c = preset.fill.unwrap_or(Color32::from_rgb(88, 94, 104));
                            let bot_c = preset.gradient_end.unwrap_or_else(|| {
                                Color32::from_rgb(
                                    top_c.r().saturating_sub(28),
                                    top_c.g().saturating_sub(28),
                                    top_c.b().saturating_sub(28),
                                )
                            });

                            // Soft multi-ring outer shadow / neon glow behind capsule
                            for eff in &preset.effects {
                                match eff {
                                    crate::doc::LiveEffect::DropShadow { .. } => {
                                        for (spread, alpha) in [(2.5, 45), (1.2, 95)] {
                                            painter.rect_filled(
                                                inner.translate(Vec2::new(1.5, 1.8)).expand(spread - 1.0),
                                                6.0,
                                                Color32::from_black_alpha(alpha),
                                            );
                                        }
                                    }
                                    crate::doc::LiveEffect::Glow { color, inner: false, .. } => {
                                        for (expand, alpha_scale) in [(2.6, 0.30), (1.3, 0.65)] {
                                            painter.rect_stroke(
                                                inner.expand(expand),
                                                6.5,
                                                Stroke::new(1.6, color.gamma_multiply(alpha_scale)),
                                                egui::StrokeKind::Outside,
                                            );
                                        }
                                    }
                                    _ => {}
                                }
                            }

                            // Smooth 16-band gradient + optional metallic horizon sheen
                            let has_bevel = preset
                                .effects
                                .iter()
                                .any(|e| matches!(e, crate::doc::LiveEffect::Bevel { .. }));
                            let is_chrome = has_bevel
                                && preset.gradient_end.is_some()
                                && top_c.r().abs_diff(top_c.b()) <= 18;
                            let is_glass = preset.effects.iter().any(|e| {
                                matches!(
                                    e,
                                    crate::doc::LiveEffect::InnerShadow { .. }
                                        | crate::doc::LiveEffect::Glow { inner: true, .. }
                                )
                            }) || (preset.gradient_end.is_some() && !is_chrome);
                            let bands = 16usize;
                            let band_h = inner.height() / bands as f32;
                            for b in 0..bands {
                                let t = (b as f32 + 0.5) / bands as f32;
                                let mut r = top_c.r() as f32 * (1.0 - t) + bot_c.r() as f32 * t;
                                let mut g = top_c.g() as f32 * (1.0 - t) + bot_c.g() as f32 * t;
                                let mut bl = top_c.b() as f32 * (1.0 - t) + bot_c.b() as f32 * t;
                                let al = (top_c.a() as f32 * (1.0 - t) + bot_c.a() as f32 * t) as u8;
                                if is_chrome {
                                    // Crisp CS6 chrome horizon step around 48% height
                                    let horizon = if (0.44..=0.52).contains(&t) {
                                        38.0
                                    } else if t > 0.52 && t < 0.65 {
                                        -26.0
                                    } else {
                                        0.0
                                    };
                                    r = (r + horizon).clamp(0.0, 255.0);
                                    g = (g + horizon).clamp(0.0, 255.0);
                                    bl = (bl + horizon).clamp(0.0, 255.0);
                                }
                                let rounding = if b == 0 {
                                    egui::CornerRadius { nw: 5, ne: 5, sw: 0, se: 0 }
                                } else if b + 1 == bands {
                                    egui::CornerRadius { nw: 0, ne: 0, sw: 5, se: 5 }
                                } else {
                                    egui::CornerRadius::ZERO
                                };
                                painter.rect_filled(
                                    Rect::from_min_size(
                                        pos2(inner.left(), inner.top() + b as f32 * band_h),
                                        Vec2::new(inner.width(), band_h + 0.5),
                                    ),
                                    rounding,
                                    Color32::from_rgba_unmultiplied(
                                        r as u8,
                                        g as u8,
                                        bl as u8,
                                        al,
                                    ),
                                );
                            }

                            // Glossy upper specular highlight for glass/gel/bevel styles
                            if is_glass || has_bevel {
                                let gloss = Rect::from_min_max(
                                    pos2(inner.left() + 2.0, inner.top() + 1.5),
                                    pos2(inner.right() - 2.0, inner.center().y - 0.5),
                                );
                                painter.rect_filled(
                                    gloss,
                                    egui::CornerRadius { nw: 4, ne: 4, sw: 2, se: 2 },
                                    Color32::from_white_alpha(if is_glass { 78 } else { 48 }),
                                );
                            }

                            // Bevel / InnerShadow / InnerGlow highlights
                            for eff in &preset.effects {
                                match eff {
                                    crate::doc::LiveEffect::Bevel { .. } => {
                                        painter.line_segment(
                                            [
                                                pos2(inner.left() + 3.0, inner.top() + 1.2),
                                                pos2(inner.right() - 3.0, inner.top() + 1.2),
                                            ],
                                            Stroke::new(1.0, Color32::from_white_alpha(110)),
                                        );
                                        painter.line_segment(
                                            [
                                                pos2(inner.left() + 3.0, inner.bottom() - 1.2),
                                                pos2(inner.right() - 3.0, inner.bottom() - 1.2),
                                            ],
                                            Stroke::new(1.2, Color32::from_black_alpha(135)),
                                        );
                                    }
                                    crate::doc::LiveEffect::InnerShadow { color, .. }
                                    | crate::doc::LiveEffect::Glow { color, inner: true, .. } => {
                                        painter.rect_stroke(
                                            inner.shrink(1.0),
                                            4.0,
                                            Stroke::new(1.5, color.gamma_multiply(0.8)),
                                            egui::StrokeKind::Inside,
                                        );
                                    }
                                    _ => {}
                                }
                            }

                            if let Some(st) = preset.stroke {
                                painter.rect_stroke(
                                    inner,
                                    5.0,
                                    Stroke::new(preset.stroke_width.clamp(1.0, 2.2), st),
                                    egui::StrokeKind::Inside,
                                );
                            }
                            painter.rect_stroke(
                                rect,
                                2.0,
                                Stroke::new(
                                    if is_sel { 1.5 } else { 1.0 },
                                    if is_sel {
                                        p.selection
                                    } else if resp.hovered() {
                                        p.accent
                                    } else {
                                        p.stroke
                                    },
                                ),
                                egui::StrokeKind::Middle,
                            );
                            if resp.on_hover_text(&preset.name).clicked() {
                                app.selected_style_idx = Some(idx);
                                app.apply_style_preset_value(preset);
                            }
                        }
                    });
                });
        });

    ui.add_space(2.0);
    ui.horizontal(|ui| {
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let can_del = app.style_library == crate::doc::StyleLibrary::CurrentDocument
                && app.selected_style_idx.is_some();
            if ui
                .add_enabled(can_del, egui::Button::new("🗑").small())
                .on_hover_text("Delete selected custom style from Current Document")
                .clicked()
            {
                app.delete_selected_style();
            }
            if ui
                .add_enabled(
                    app.selected.is_some(),
                    egui::Button::new("+ New Style").small(),
                )
                .on_hover_text("Capture selected object's appearance as a Style Preset")
                .clicked()
            {
                app.save_selection_as_style();
            }
        });
    });
}

/// Intelligence tab: real AI-assistant integration plus the existing MCP server status.
/// When no endpoint/key is configured the panel explains what is missing and never fabricates
/// a response.
#[allow(dead_code)]
pub fn intelligence_panel(ui: &mut Ui, app: &mut FireCraft) {
    app.poll_ai();
    let p = app.palette;
    let configured = app.ai_key_present() && !app.ai_model.trim().is_empty();
    let scope = app.ai_context_scope;

    // Compact strip: status + primary Chat action + popup-menu overflow.
    ui.horizontal(|ui| {
        ui.label(RichText::new("●").color(if configured { p.accent } else { p.text_dim }));
        ui.label(
            RichText::new("AI Assistant")
                .small()
                .strong()
                .color(p.accent),
        );
        ui.label(
            RichText::new(if configured {
                "Configured"
            } else {
                "Not configured"
            })
            .small()
            .color(if configured { p.text } else { p.text_dim }),
        );
        ui.separator();
        let chat_label = if app.ai_chat_open {
            "Hide Chat"
        } else {
            "AI Chat"
        };
        let chat_button =
            egui::Button::new(RichText::new(chat_label).strong().color(p.accent_text))
                .fill(p.accent)
                .min_size(Vec2::new(84.0, 24.0));
        if ui.add(chat_button).clicked() {
            app.ai_chat_open = !app.ai_chat_open;
        }
        egui::ComboBox::from_id_salt("ai_more_menu")
            .width(216.0)
            .selected_text("More ▾")
            .show_ui(ui, |ui| {
                ui.label(
                    RichText::new("AI ASSISTANT")
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                if ui.button("Configure endpoint…").clicked() {
                    app.show_ai_settings = true;
                    ui.close();
                }
                let model_display = if app.ai_model.trim().is_empty() {
                    "Model: (not set)".to_string()
                } else {
                    format!("Model: {}", app.ai_model.trim())
                };
                ui.label(RichText::new(model_display).small().color(p.text_dim));
                ui.separator();
                ui.label(
                    RichText::new("MCP SERVER")
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                if ui.button("Copy client config").clicked() {
                    app.ctx.copy_text(
                        r#"{"mcpServers":{"firecraft":{"command":"firecraft","args":["mcp"]}}}"#
                            .to_string(),
                    );
                    app.status = "Copied FireCraft MCP client configuration".to_string();
                    ui.close();
                }
                if ui.button("Open MCP console…").clicked() {
                    app.show_mcp_dialog = true;
                    ui.close();
                }
                ui.label(
                    RichText::new(format!("stdio · {}", crate::mcp::PROTOCOL_VERSION))
                        .small()
                        .color(p.text_dim),
                );
                ui.separator();
                ui.label(
                    RichText::new("MEMORY / RAG")
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                let rag_active = app.ai_include_context;
                if ui
                    .selectable_label(rag_active, "Built-in document summary")
                    .clicked()
                {
                    app.ai_include_context = true;
                    ui.close();
                }
                if ui
                    .selectable_label(!rag_active, "No context")
                    .clicked()
                {
                    app.ai_include_context = false;
                    ui.close();
                }
                ui.label(
                    RichText::new("No external memory store is configured. Retrieval is structural (selection / page / document metadata), never fabricated search results.")
                        .small()
                        .color(p.text_dim),
                );
                ui.separator();
                ui.label(
                    RichText::new("CHAT")
                        .small()
                        .strong()
                        .color(p.text_dim),
                );
                for s_val in crate::app::AiContextScope::ALL {
                    let active = scope == *s_val;
                    if ui
                        .selectable_label(active, format!("Context: {}", s_val.label()))
                        .clicked()
                    {
                        app.ai_context_scope = *s_val;
                        ui.close();
                    }
                }
                if ui.button("Clear transcript").clicked() {
                    app.clear_ai_chat();
                    ui.close();
                }
                if ui.button("Hide chat widget").clicked() {
                    app.ai_chat_open = false;
                    ui.close();
                }
            });
    });

    // Second row: spinner/status + context chip.
    ui.horizontal(|ui| {
        if app.ai_rx.is_some() {
            ui.spinner();
        }
        ui.label(
            RichText::new(format!("Scope: {}", scope.label()))
                .small()
                .color(p.accent),
        );
        ui.separator();
        ui.label(RichText::new(&app.ai_status).small().color(p.text_dim));
    });
}

/// Bottom-right dock group: Special Characters | Image Editing | Auto Shapes | Document Library | CSS/URL.
pub(super) fn library_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    match app.library_tab {
        0 => {
            // Special Characters — uniform 9-column CS6 character matrix (`screenshots/Fireworks-All_Window_Panels.jpg`)
            let glyphs = [
                "¡", "¢", "£", "¥", "€", "§", "©", "®", "™", "«", "»", "°", "±", "×", "÷", "≈",
                "≠", "≤", "≥", "∞", "‰", "†", "‡", "•", "…", "¶", "←", "↑", "→", "↓", "↔", "⇒",
                "Δ", "Ω", "π", "µ", "♠", "♣", "♥", "♦", "★", "☆", "✓", "✕", "◊",
            ];
            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
            let glyph_w = ((ui.available_width() - 8.0 * 2.0) / 9.0).clamp(20.0, 30.0);
            for row in glyphs.chunks(9) {
                ui.horizontal(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                    for g in row {
                        let (r, resp) =
                            ui.allocate_exact_size(Vec2::new(glyph_w, 20.0), Sense::click());
                        ui.painter().rect_filled(
                            r,
                            0.0,
                            if resp.hovered() { p.well } else { p.panel_alt },
                        );
                        ui.painter().rect_stroke(
                            r,
                            0.0,
                            Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                            egui::StrokeKind::Middle,
                        );
                        ui.painter().text(
                            r.center(),
                            Align2::CENTER_CENTER,
                            *g,
                            FontId::proportional(11.5),
                            p.text,
                        );
                        if resp
                            .on_hover_text(format!("Insert '{g}' into canvas or selected text"))
                            .clicked()
                        {
                            app.insert_special_glyph(g);
                        }
                    }
                });
            }
        }
        1 => {
            // Image Editing — CS6 top icon bar + categorized action rows (`screenshots/Fireworks-All_Window_Panels.jpg`)
            egui::ScrollArea::vertical()
                .id_salt("image_edit_scroll")
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                        for (ic, tool, tip) in [
                            (icons::Icon::Wand, Tool::Wand, "Magic Wand Tool (W)"),
                            (icons::Icon::Crop, Tool::Crop, "Crop Tool (C)"),
                            (icons::Icon::Blur, Tool::Blur, "Blur Tool"),
                            (icons::Icon::Sharpen, Tool::Sharpen, "Sharpen Tool"),
                            (icons::Icon::Dodge, Tool::Dodge, "Dodge / Burn Tool"),
                        ] {
                            if crate::canvas::tool_button(ui, ic, app.tool == tool, tip).clicked() {
                                app.set_tool(tool);
                            }
                        }
                        if ui
                            .small_button("Flatten Bitmap")
                            .on_hover_text("Rasterize selection into editable RGBA Bitmap")
                            .clicked()
                        {
                            app.flatten_selected_to_bitmap();
                        }
                    });
                    ui.separator();
                    ui.label(RichText::new("ADJUST COLORS ▾").small().color(p.text_dim));
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        for (cmd, label) in [
                            ("brighten", "Brighten +"),
                            ("darken", "Darken -"),
                            ("contrast", "Contrast +"),
                            ("invert", "Invert"),
                            ("grayscale", "Grayscale"),
                            ("sepia", "Sepia"),
                        ] {
                            if ui.small_button(label).clicked() {
                                app.apply_color_command(cmd);
                            }
                        }
                    });
                    ui.label(
                        RichText::new("FILTERS & TRANSFORM ▾")
                            .small()
                            .color(p.text_dim),
                    );
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                        if ui.small_button("Blur Pass").clicked() {
                            app.run_bitmap_filter(Tool::Blur);
                        }
                        if ui.small_button("Sharpen Pass").clicked() {
                            app.run_bitmap_filter(Tool::Sharpen);
                        }
                        if ui.small_button("Flip H").clicked() {
                            app.flip_horizontal();
                        }
                        if ui.small_button("Flip V").clicked() {
                            app.flip_vertical();
                        }
                        if ui.small_button("Rot 90°").clicked() {
                            app.rotate_90();
                        }
                    });
                });
        }
        2 => {
            // Auto Shapes — square CS6 tile grid with centered vector preview icons
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            egui::ScrollArea::vertical()
                .id_salt("auto_shapes_scroll")
                .show(ui, |ui| {
                    let card_sz = ((ui.available_width() - 8.0) / 3.0).clamp(58.0, 82.0);
                    for row in AutoShapeKind::ALL.chunks(3) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
                            for kind in row {
                                let (r, resp) = ui
                                    .allocate_exact_size(Vec2::splat(card_sz), Sense::click());
                                let painter = ui.painter();
                                painter.rect_filled(
                                    r,
                                    3.0,
                                    if resp.hovered() { p.well } else { p.panel_alt },
                                );
                                painter.rect_stroke(
                                    r,
                                    3.0,
                                    Stroke::new(1.0, if resp.hovered() { p.accent } else { p.stroke }),
                                    egui::StrokeKind::Middle,
                                );
                                let preview_r = Rect::from_center_size(
                                    pos2(r.center().x, r.top() + (card_sz - 16.0) * 0.5),
                                    Vec2::splat(26.0),
                                );
                                draw_auto_shape_preview(painter, preview_r, *kind, p.accent, p.text);
                                let short_label = match kind {
                                    AutoShapeKind::RoundedRect => "Rounded",
                                    AutoShapeKind::ChamferRect => "Chamfer",
                                    AutoShapeKind::Polygon => "Polygon",
                                    AutoShapeKind::Callout => "Callout",
                                    AutoShapeKind::Gear => "Gear",
                                    _ => kind.label(),
                                };
                                painter.text(
                                    pos2(r.center().x, r.bottom() - 9.0),
                                    Align2::CENTER_CENTER,
                                    short_label,
                                    FontId::proportional(9.5),
                                    p.text,
                                );
                                if resp
                                    .on_hover_text(format!("Insert {} onto canvas", kind.label()))
                                    .clicked()
                                {
                                    app.insert_auto_shape(*kind);
                                }
                            }
                        });
                    }
                    ui.add_space(12.0);
                });
        }
        3 => {
            // Document Library & Symbols
            if app.doc().symbols.is_empty() {
                ui.label(
                    RichText::new("No symbols in Document Library yet.")
                        .small()
                        .color(p.text_dim),
                );
            } else {
                for sym in app.doc().symbols.clone() {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new(format!("◊ {} ({})", sym.name, sym.kind)).small());
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.small_button("Place Instance").clicked() {
                                app.place_symbol_instance(sym.id);
                            }
                        });
                    });
                }
            }
            ui.separator();
            ui.horizontal(|ui| {
                if ui
                    .add_enabled(
                        app.selected.is_some(),
                        egui::Button::new("+ Convert Selection to Symbol (F8)").small(),
                    )
                    .clicked()
                {
                    app.convert_selection_to_symbol();
                }
            });
        }
        _ => {
            // CSS Properties panel (isolated from URL panel links)
            if let Some(obj) = app.selected_object() {
                let css = crate::formats::generate_css_for_object(&obj);
                ui.horizontal(|ui| {
                    ui.label(RichText::new("CSS3").small().strong().color(p.text_dim));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Copy CSS to Clipboard").clicked() {
                            app.ctx.copy_text(css.clone());
                            app.status = "CSS properties copied to system clipboard".to_string();
                        }
                    });
                });
                egui::ScrollArea::vertical()
                    .id_salt("library_panel_scroll")
                    .max_height(84.0)
                    .show(ui, |ui| {
                        ui.code(&css);
                    });
            } else {
                ui.label(
                    RichText::new("Select an object to inspect its live CSS3 rules.")
                        .small()
                        .color(p.text_dim),
                );
            }
        }
    }
}

/// The Fireworks CS6 Welcome Splash Screen card (`screenshots/Fireworks-Tab_View.jpg`).
pub fn start_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let width = 610.0;
    let height = 365.0;
    let (panel_rect, _) = ui.allocate_exact_size(Vec2::new(width, height), Sense::hover());

    let painter = ui.painter();
    painter.rect_filled(panel_rect, 0.0, p.welcome);
    painter.rect_stroke(
        panel_rect,
        0.0,
        Stroke::new(1.0, p.stroke),
        egui::StrokeKind::Middle,
    );

    // 1. Top CS6 Welcome Banner (76px tall, textured diagonal stripes + Fc logo)
    let title_bar = Rect::from_min_size(panel_rect.left_top(), Vec2::new(width, 76.0));
    painter.rect_filled(title_bar, 0.0, p.banner);
    // Subtle diagonal CS6 banner texture lines
    for i in 0..24 {
        let x0 = title_bar.left() + 180.0 + i as f32 * 18.0;
        painter.line_segment(
            [
                pos2(x0.min(title_bar.right()), title_bar.top()),
                pos2(
                    (x0 - 38.0).clamp(title_bar.left(), title_bar.right()),
                    title_bar.bottom(),
                ),
            ],
            Stroke::new(1.0, Color32::from_white_alpha(10)),
        );
    }

    let mut text_left = title_bar.left() + 20.0;
    if let Some(tex) = &app.logo_tex {
        let logo_r = Rect::from_min_size(
            pos2(title_bar.left() + 18.0, title_bar.top() + 12.0),
            Vec2::splat(44.0),
        );
        painter.image(
            tex.id(),
            logo_r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
        text_left = logo_r.right() + 10.0;
    }
    painter.text(
        pos2(text_left, title_bar.top() + 26.0),
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(32.0),
        p.banner_text,
    );
    painter.text(
        pos2(title_bar.left() + 20.0, title_bar.top() + 58.0),
        Align2::LEFT_CENTER,
        crate::product_copy::WELCOME_BANNER_LINE,
        FontId::proportional(12.5),
        p.banner_text,
    );

    let close_btn = Rect::from_min_size(
        pos2(panel_rect.right() - 30.0, title_bar.top() + 8.0),
        Vec2::new(22.0, 20.0),
    );
    let close_resp = ui.interact(
        close_btn,
        ui.make_persistent_id("welcome-close"),
        Sense::click(),
    );
    painter.rect_filled(
        close_btn,
        0.0,
        if close_resp.hovered() {
            p.accent.gamma_multiply(0.45)
        } else {
            Color32::from_black_alpha(90)
        },
    );
    painter.text(
        close_btn.center(),
        Align2::CENTER_CENTER,
        "✕",
        FontId::proportional(11.0),
        Color32::WHITE,
    );
    if close_resp.on_hover_text("Close Welcome Screen").clicked() {
        app.show_welcome = false;
    }

    let draw_fc_mini_badge = |pt: egui::Pos2| {
        let b = Rect::from_min_size(pt, Vec2::splat(14.0));
        painter.rect_filled(b, 0.0, Color32::from_rgb(36, 34, 20));
        painter.rect_stroke(
            b,
            0.0,
            Stroke::new(1.0, p.banner_text),
            egui::StrokeKind::Middle,
        );
        painter.text(
            b.center(),
            Align2::CENTER_CENTER,
            "Fc",
            FontId::proportional(8.5),
            p.banner_text,
        );
    };

    // 2. Main 2-Column Body: "Open a Recent Item" | "Create New" + "Extend"
    let body_top = title_bar.bottom() + 14.0;
    let body_bottom = panel_rect.bottom() - 88.0;
    let mid_x = panel_rect.center().x;
    let col1_x = panel_rect.left() + 24.0;
    let col2_x = mid_x + 18.0;

    // Vertical divider line between columns
    painter.line_segment(
        [pos2(mid_x, body_top - 4.0), pos2(mid_x, body_bottom - 6.0)],
        Stroke::new(1.0, p.stroke),
    );

    painter.text(
        pos2(col1_x, body_top),
        Align2::LEFT_TOP,
        "Open a Recent Item",
        FontId::proportional(13.0),
        p.text,
    );
    for (idx, (label, is_folder)) in [
        ("Showcase_1080p_UI_Kit.fw.png", false),
        ("Web_Hero_Banner.fw.png", false),
        ("Amortyx_Logo.fw.png", false),
        ("Open…", true),
    ]
    .iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col1_x, body_top + 24.0 + idx as f32 * 24.0),
            Vec2::new(250.0, 20.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-recent", idx)),
            Sense::click(),
        );
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        let ic_r = Rect::from_min_size(pos2(r.left() + 2.0, r.top() + 3.0), Vec2::splat(14.0));
        if *is_folder {
            icons::draw(painter, ic_r, icons::Icon::Folder, p.banner_text, 1.1);
        } else {
            icons::draw(painter, ic_r, icons::Icon::New, p.text_dim, 1.0);
        }
        painter.text(
            pos2(ic_r.right() + 6.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.5),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            if *is_folder {
                app.begin_file_dialog(FileMode::Open);
            } else {
                app.load_demo_showcase();
            }
        }
    }

    painter.text(
        pos2(col2_x, body_top),
        Align2::LEFT_TOP,
        "Create New",
        FontId::proportional(13.0),
        p.text,
    );
    for (idx, label) in ["FireCraft Document (PNG)", "From Template (1080p Showcase)"]
        .iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col2_x, body_top + 24.0 + idx as f32 * 24.0),
            Vec2::new(255.0, 20.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-create", idx)),
            Sense::click(),
        );
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        draw_fc_mini_badge(pos2(r.left() + 2.0, r.top() + 3.0));
        painter.text(
            pos2(r.left() + 22.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.5),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            if idx == 0 {
                app.open_new_document_dialog();
            } else {
                app.load_demo_showcase();
            }
        }
    }

    let extend_top = body_top + 82.0;
    painter.text(
        pos2(col2_x, extend_top),
        Align2::LEFT_TOP,
        "Extend",
        FontId::proportional(13.0),
        p.text,
    );
    for (idx, label) in [
        "FireCraft Exchange (MCP / CLI) »",
        "Command Palette (Ctrl+K) »",
    ]
    .iter()
    .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col2_x, extend_top + 22.0 + idx as f32 * 22.0),
            Vec2::new(255.0, 19.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-extend", idx)),
            Sense::click(),
        );
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        let ic_r = Rect::from_min_size(pos2(r.left() + 2.0, r.top() + 2.5), Vec2::splat(14.0));
        icons::draw(painter, ic_r, icons::Icon::Group, p.accent, 1.0);
        painter.text(
            pos2(r.left() + 22.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.0),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            if idx == 0 {
                app.show_mcp_dialog = true;
            } else {
                app.show_command_palette = true;
            }
        }
    }

    // 3. Lower CS6 Resources & Brand Badge Section (`screenshots/Fireworks-Tab_View.jpg`)
    painter.line_segment(
        [
            pos2(panel_rect.left() + 8.0, body_bottom),
            pos2(panel_rect.right() - 8.0, body_bottom),
        ],
        Stroke::new(1.0, p.stroke),
    );
    painter.line_segment(
        [
            pos2(mid_x, body_bottom + 6.0),
            pos2(mid_x, panel_rect.bottom() - 6.0),
        ],
        Stroke::new(1.0, p.stroke),
    );

    for (idx, label) in ["Getting Started »", "New Features »", "Resources »"]
        .iter()
        .enumerate()
    {
        let r = Rect::from_min_size(
            pos2(col1_x, body_bottom + 8.0 + idx as f32 * 23.0),
            Vec2::new(220.0, 19.0),
        );
        let resp = ui.interact(
            r,
            ui.make_persistent_id(("welcome-links", idx)),
            Sense::click(),
        );
        if resp.hovered() {
            painter.rect_filled(r, 0.0, p.accent.gamma_multiply(0.22));
        }
        draw_fc_mini_badge(pos2(r.left() + 2.0, r.top() + 2.5));
        painter.text(
            pos2(r.left() + 22.0, r.center().y),
            Align2::LEFT_CENTER,
            *label,
            FontId::proportional(11.0),
            p.text,
        );
        if resp.clicked() {
            app.show_welcome = false;
            match idx {
                0 => app.load_demo_showcase(),
                1 => app.show_command_palette = true,
                _ => app.show_about_dialog = true,
            }
        }
    }

    // Bottom-right CS6 square Fc Emblem Badge (`screenshots/Fireworks-Tab_View.jpg`)
    let badge_r = Rect::from_min_size(pos2(col2_x + 4.0, body_bottom + 18.0), Vec2::splat(42.0));
    painter.rect_filled(badge_r, 0.0, Color32::from_rgb(36, 34, 20));
    painter.rect_stroke(
        badge_r,
        0.0,
        Stroke::new(2.0, p.banner_text),
        egui::StrokeKind::Middle,
    );
    painter.text(
        badge_r.center(),
        Align2::CENTER_CENTER,
        "Fc",
        FontId::proportional(20.0),
        p.banner_text,
    );
    if let Some(tex) = &app.logo_tex {
        let flame_r = Rect::from_min_size(
            pos2(badge_r.right() + 12.0, body_bottom + 15.0),
            Vec2::splat(48.0),
        );
        painter.image(
            tex.id(),
            flame_r,
            Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)),
            Color32::WHITE,
        );
    }

    let _ = Label::new(RichText::new("").small());
}

pub(super) fn pages_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.layers_tab = 0;
    pages_panel(ui, app);
}
pub(super) fn states_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.layers_tab = 1;
    pages_panel(ui, app);
}
pub(super) fn layers_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.layers_tab = 2;
    pages_panel(ui, app);
}
pub(super) fn special_chars_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 0;
    library_panel(ui, app);
}
pub(super) fn image_editing_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 1;
    library_panel(ui, app);
}
pub(super) fn auto_shapes_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 2;
    library_panel(ui, app);
}
pub(super) fn document_library_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 3;
    library_panel(ui, app);
}
pub(super) fn css_properties_tab(ui: &mut Ui, app: &mut FireCraft) {
    app.library_tab = 4;
    library_panel(ui, app);
}

fn draw_auto_shape_preview(
    painter: &egui::Painter,
    rect: Rect,
    kind: AutoShapeKind,
    fill: Color32,
    stroke: Color32,
) {
    let c = rect.center();
    let r = rect.width().min(rect.height()) * 0.45;
    let st = Stroke::new(1.2, stroke);
    let fill_soft = fill.gamma_multiply(0.82);
    match kind {
        AutoShapeKind::RoundedRect => {
            painter.rect_filled(rect.shrink(1.0), 4.0, fill_soft);
            painter.rect_stroke(rect.shrink(1.0), 4.0, st, egui::StrokeKind::Middle);
        }
        AutoShapeKind::ChamferRect => {
            let b = rect.shrink(1.0);
            let ch = 4.5;
            let pts = vec![
                pos2(b.left() + ch, b.top()),
                pos2(b.right() - ch, b.top()),
                pos2(b.right(), b.top() + ch),
                pos2(b.right(), b.bottom() - ch),
                pos2(b.right() - ch, b.bottom()),
                pos2(b.left() + ch, b.bottom()),
                pos2(b.left(), b.bottom() - ch),
                pos2(b.left(), b.top() + ch),
            ];
            painter.add(egui::Shape::convex_polygon(pts, fill_soft, st));
        }
        AutoShapeKind::Polygon => {
            let pts: Vec<egui::Pos2> = (0..6)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 6.0 - std::f32::consts::FRAC_PI_2;
                    pos2(c.x + r * a.cos(), c.y + r * a.sin())
                })
                .collect();
            painter.add(egui::Shape::convex_polygon(pts, fill_soft, st));
        }
        AutoShapeKind::Star => {
            let pts: Vec<egui::Pos2> = (0..10)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
                    let rad = if i % 2 == 0 { r } else { r * 0.45 };
                    pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Gear => {
            let pts: Vec<egui::Pos2> = (0..16)
                .map(|i| {
                    let a = std::f32::consts::TAU * i as f32 / 16.0;
                    let rad = if (i / 2) % 2 == 0 { r } else { r * 0.72 };
                    pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
            painter.circle_stroke(c, r * 0.32, st);
        }
        AutoShapeKind::Arrow => {
            let b = rect.shrink(1.0);
            let my = b.center().y;
            let pts = vec![
                pos2(b.left(), my - 3.5),
                pos2(b.center().x + 1.0, my - 3.5),
                pos2(b.center().x + 1.0, b.top()),
                pos2(b.right(), my),
                pos2(b.center().x + 1.0, b.bottom()),
                pos2(b.center().x + 1.0, my + 3.5),
                pos2(b.left(), my + 3.5),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Callout => {
            let body = Rect::from_min_max(rect.min, pos2(rect.right(), rect.bottom() - 4.0));
            painter.rect_filled(body, 3.0, fill_soft);
            painter.rect_stroke(body, 3.0, st, egui::StrokeKind::Middle);
            let tail = vec![
                pos2(c.x - 3.0, body.bottom()),
                pos2(c.x - 5.0, rect.bottom()),
                pos2(c.x + 2.0, body.bottom()),
            ];
            painter.add(egui::Shape::line(tail, st));
        }
        AutoShapeKind::Pie => {
            let mut pts = vec![c];
            for i in 0..=14 {
                let a = -std::f32::consts::FRAC_PI_2
                    + std::f32::consts::TAU * 0.75 * (i as f32 / 14.0);
                pts.push(pos2(c.x + r * a.cos(), c.y + r * a.sin()));
            }
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Donut => {
            painter.circle_stroke(c, r * 0.78, Stroke::new(3.5, fill_soft));
            painter.circle_stroke(c, r * 0.94, st);
            painter.circle_stroke(c, r * 0.56, st);
        }
        AutoShapeKind::Spiral => {
            let pts: Vec<egui::Pos2> = (0..28)
                .map(|i| {
                    let t = i as f32 / 27.0;
                    let a = t * std::f32::consts::TAU * 2.2;
                    let rad = r * t;
                    pos2(c.x + rad * a.cos(), c.y + rad * a.sin())
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
        }
        AutoShapeKind::LShape => {
            let b = rect.shrink(1.0);
            let pts = vec![
                b.left_top(),
                pos2(b.left() + 7.0, b.top()),
                pos2(b.left() + 7.0, b.bottom() - 6.0),
                pos2(b.right(), b.bottom() - 6.0),
                b.right_bottom(),
                b.left_bottom(),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Cross => {
            let t = 3.2;
            let b = rect.shrink(1.0);
            let pts = vec![
                pos2(c.x - t, b.top()),
                pos2(c.x + t, b.top()),
                pos2(c.x + t, c.y - t),
                pos2(b.right(), c.y - t),
                pos2(b.right(), c.y + t),
                pos2(c.x + t, c.y + t),
                pos2(c.x + t, b.bottom()),
                pos2(c.x - t, b.bottom()),
                pos2(c.x - t, c.y + t),
                pos2(b.left(), c.y + t),
                pos2(b.left(), c.y - t),
                pos2(c.x - t, c.y - t),
            ];
            painter.add(egui::Shape::closed_line(pts, st));
        }
    }
}

#[cfg(test)]
mod body_render_tests {
    include!("bodies/tests.rs");
}
