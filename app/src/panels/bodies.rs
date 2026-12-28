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
        .spacing([6.0, 2.0])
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
                                    app.doc_mut().optimize.format =
                                        "JPEG - Better Quality".to_string();
                                    app.doc_mut().optimize.quality = 80;
                                    app.doc_mut().optimize.transparency = false;
                                }
                                "JPEG - Smaller File" => {
                                    app.doc_mut().optimize.format =
                                        "JPEG - Smaller File".to_string();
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

    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(6.0, 2.0);
        ui.checkbox(&mut app.doc_mut().optimize.transparency, "Transparent");
        ui.add_space(6.0);
        ui.label(RichText::new("Matte:").small().color(p.text_dim));
        let mut matte = app.doc().optimize.matte;
        if cs6_color_button(ui, "opt_matte_swatch", p, &mut matte, None) {
            app.doc_mut().optimize.matte = matte;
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
                .color(p.selection),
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
        // Chronological history: applied steps, then the redoable future in order.
        let undo_labels: Vec<String> = app.session().undo.iter().map(|s| s.label.clone()).collect();
        let redo_labels: Vec<String> = app
            .session()
            .redo
            .iter()
            .rev()
            .map(|s| s.label.clone())
            .collect();
        let current = undo_labels.len();
        egui::ScrollArea::vertical()
            .id_salt("history_panel_scroll")
            .max_height((ui.available_height() - 30.0).max(80.0))
            .show(ui, |ui| {
                for idx in 0..(undo_labels.len() + redo_labels.len()) {
                    let label = if idx < undo_labels.len() {
                        &undo_labels[idx]
                    } else {
                        &redo_labels[idx - undo_labels.len()]
                    };
                    let is_current = idx + 1 == current;
                    let marker = if idx < current { "" } else { " (redo)" };
                    let step_resp =
                        ui.selectable_label(is_current, format!("{}. {label}{marker}", idx + 1));
                    if step_resp.clicked() {
                        let steps_back = current.saturating_sub(idx + 1);
                        let steps_forward = (idx + 1).saturating_sub(current);
                        for _ in 0..steps_back {
                            app.undo_action();
                        }
                        for _ in 0..steps_forward {
                            app.redo_action();
                        }
                    }
                    step_resp.context_menu(|ui| {
                        if ui.button("Jump to This Step").clicked() {
                            let steps_back = current.saturating_sub(idx + 1);
                            let steps_forward = (idx + 1).saturating_sub(current);
                            for _ in 0..steps_back {
                                app.undo_action();
                            }
                            for _ in 0..steps_forward {
                                app.redo_action();
                            }
                            ui.close();
                        }
                        if ui
                            .add_enabled(!app.session().undo.is_empty(), egui::Button::new("Undo"))
                            .clicked()
                        {
                            app.undo_action();
                            ui.close();
                        }
                        if ui
                            .add_enabled(!app.session().redo.is_empty(), egui::Button::new("Redo"))
                            .clicked()
                        {
                            app.redo_action();
                            ui.close();
                        }
                        ui.separator();
                        if ui.button("Clear History").clicked() {
                            app.session_mut().undo.clear();
                            app.session_mut().redo.clear();
                            app.status = "Cleared history steps".to_string();
                            ui.close();
                        }
                    });
                }
            });
    }
    ui.horizontal(|ui| {
        if ui
            .add_enabled(
                !app.session().undo.is_empty(),
                egui::Button::new("Undo").small(),
            )
            .clicked()
        {
            app.undo_action();
        }
        if ui
            .add_enabled(
                !app.session().redo.is_empty(),
                egui::Button::new("Redo").small(),
            )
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
pub(super) fn align_panel(ui: &mut Ui, app: &mut FireCraft) {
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
        let gap = ((ui.available_width() - 88.0).clamp(16.0, 44.0)).round();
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
        let gap = ((ui.available_width() - 88.0).clamp(16.0, 44.0)).round();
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

/// Path panel (CS6 top-right tab 3): responsive 4-group icon grid that adapts
/// column count and button widths cleanly to the available panel space.
pub(super) fn paths_panel(ui: &mut Ui, app: &mut FireCraft) {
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

    ui.separator();

    // 3. Edit Points (14 icons)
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

    // 4. Select Points (5 icons + framed CS6 node-chain visual indicator)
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

/// Side length of one swatch cell so that `cols` of them always fit `width`.
/// CS6's look caps the cell at 14 px; the floor is 1 px so the grid can never
/// be wider than the space it was given.
fn swatch_cell(width: f32, cols: usize) -> f32 {
    (width.max(1.0) / cols.max(1) as f32)
        .floor()
        .clamp(1.0, 14.0)
}

/// Colour swatches, laid out as Fireworks CS6's 21×12 Color Cubes ramp.
pub(super) fn swatches_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    let cols = constants::SWATCH_COLS;
    // Never force the grid wider than the panel: when the dock is narrow the
    // cells shrink below CS6's ideal 8 px instead of spilling out of the panel.
    let cell = swatch_cell(ui.available_width(), cols);
    let swatches = app.swatches.clone();
    let rows = swatches.len().div_ceil(cols);
    let (grid_rect, response) = ui.allocate_exact_size(
        Vec2::new(cols as f32 * cell, rows as f32 * cell),
        Sense::click(),
    );
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Swatches"));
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

/// Info panel (CS6 middle-right tab 3): live cursor coordinates, RGBA readout, selection bounds.
pub(super) fn info_panel(ui: &mut Ui, app: &mut FireCraft) {
    let p = app.palette;
    // Fireworks CS6 2x2 Quadrant Layout:
    // Top-Left: Eyedropper R/G/B/A | Top-Right: Crosshair cursor X/Y
    // Bottom-Left: Editable W/H    | Bottom-Right: Editable X/Y
    ui.columns(2, |cols| {
        // Top-Left: Color readout
        cols[0].horizontal(|ui| {
            let (ic_r, _) = ui.allocate_exact_size(Vec2::splat(16.0), Sense::hover());
            icons::draw(
                ui.painter(),
                ic_r.shrink(1.0),
                icons::Icon::Picker,
                p.text_dim,
                1.0,
            );
            Grid::new("info_rgba_grid")
                .num_columns(2)
                .spacing([6.0, 1.0])
                .show(ui, |ui| {
                    for (lbl, val) in [
                        ("R:", app.fill.r()),
                        ("G:", app.fill.g()),
                        ("B:", app.fill.b()),
                        ("A:", app.fill.a()),
                    ] {
                        ui.label(RichText::new(lbl).small().color(p.text_dim));
                        ui.label(
                            RichText::new(format!("{val:02X} ({val})"))
                                .monospace()
                                .small(),
                        );
                        ui.end_row();
                    }
                });
        });

        // Top-Right: Live cursor coordinates
        cols[1].horizontal(|ui| {
            ui.label(RichText::new("┼").color(p.text_dim));
            let (cx, cy) = app
                .cursor_doc_pos
                .map(|v| (format!("{:.0}", v.x), format!("{:.0}", v.y)))
                .unwrap_or_else(|| ("—".to_string(), "—".to_string()));
            Grid::new("info_cursor_grid")
                .num_columns(2)
                .spacing([6.0, 2.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("X:").small().color(p.text_dim));
                    ui.label(RichText::new(cx).monospace().small());
                    ui.end_row();
                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                    ui.label(RichText::new(cy).monospace().small());
                    ui.end_row();
                });
        });
    });

    ui.separator();

    // Bottom 2 quadrants: Editable W/H & X/Y of the aggregate selection (or canvas size)
    let sel_bounds = app.selected_bounds();
    let (mut x, mut y, mut w, mut h, editable) = if let Some((lo, hi)) = sel_bounds {
        (
            lo.x,
            lo.y,
            (hi.x - lo.x).max(1.0),
            (hi.y - lo.y).max(1.0),
            true,
        )
    } else {
        (
            0.0,
            0.0,
            app.doc().page().width,
            app.doc().page().height,
            false,
        )
    };
    let mut changed = false;
    ui.columns(2, |cols| {
        cols[0].horizontal(|ui| {
            ui.label(RichText::new("⤢").small().color(p.text_dim));
            Grid::new("info_wh_grid")
                .num_columns(2)
                .spacing([4.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("W:").small().color(p.text_dim));
                    let wr = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut w).speed(1.0).range(1.0..=16384.0),
                    );
                    if wr.drag_started() || wr.gained_focus() {
                        app.push_undo("Resize Object");
                    }
                    changed |= wr.changed();
                    ui.end_row();

                    ui.label(RichText::new("H:").small().color(p.text_dim));
                    let hr = ui.add_enabled(
                        editable,
                        egui::DragValue::new(&mut h).speed(1.0).range(1.0..=16384.0),
                    );
                    if hr.drag_started() || hr.gained_focus() {
                        app.push_undo("Resize Object");
                    }
                    changed |= hr.changed();
                    ui.end_row();
                });
        });

        cols[1].horizontal(|ui| {
            ui.label(RichText::new("⌜").small().color(p.text_dim));
            Grid::new("info_xy_grid")
                .num_columns(2)
                .spacing([4.0, 3.0])
                .show(ui, |ui| {
                    ui.label(RichText::new("X:").small().color(p.text_dim));
                    let xr = ui.add_enabled(editable, egui::DragValue::new(&mut x).speed(1.0));
                    if xr.drag_started() || xr.gained_focus() {
                        app.push_undo("Move Object");
                    }
                    changed |= xr.changed();
                    ui.end_row();

                    ui.label(RichText::new("Y:").small().color(p.text_dim));
                    let yr = ui.add_enabled(editable, egui::DragValue::new(&mut y).speed(1.0));
                    if yr.drag_started() || yr.gained_focus() {
                        app.push_undo("Move Object");
                    }
                    changed |= yr.changed();
                    ui.end_row();
                });
        });
    });
    if editable && changed {
        app.set_selected_bounds(Vec2::new(x, y), Vec2::new(x + w, y + h));
    }
}

pub(super) fn small_icon_cell(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::Icon,
    active: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, resp) = ui.allocate_exact_size(Vec2::splat(20.0), Sense::click());
    resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, tooltip));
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

#[path = "bodies_styles.rs"]
mod bodies_styles;
pub(in crate::panels) use bodies_styles::styles_panel;

#[path = "bodies_intelligence.rs"]
mod bodies_intelligence;
pub use bodies_intelligence::intelligence_panel;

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
            egui::ScrollArea::vertical()
                .id_salt("special_chars_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    let glyph_w = ((ui.available_width() - 8.0 * 2.0) / 9.0).clamp(20.0, 30.0);
                    for row in glyphs.chunks(9) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(2.0, 2.0);
                            for g in row {
                                let (r, resp) = ui
                                    .allocate_exact_size(Vec2::new(glyph_w, 20.0), Sense::click());
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        format!("Insert '{g}'"),
                                    )
                                });
                                ui.painter().rect_filled(
                                    r,
                                    0.0,
                                    if resp.hovered() { p.well } else { p.panel_alt },
                                );
                                ui.painter().rect_stroke(
                                    r,
                                    0.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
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
                                    .on_hover_text(format!(
                                        "Insert '{g}' into canvas or selected text"
                                    ))
                                    .clicked()
                                {
                                    app.insert_special_glyph(g);
                                }
                            }
                        });
                    }
                    ui.add_space(8.0);
                });
        }
        1 => {
            // Image Editing — Fireworks CS6 top quick-tool bar + 5 collapsible accordion sections
            egui::Frame::new()
                .fill(p.panel_alt)
                .stroke(Stroke::new(1.0, p.stroke))
                .corner_radius(2.0)
                .inner_margin(egui::Margin::symmetric(6, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 0.0);
                        for (ic, tool, tip) in [
                            (
                                icons::Icon::Wand,
                                Tool::Wand,
                                "Red Eye / Magic Selection (W)",
                            ),
                            (icons::Icon::Crop, Tool::Crop, "Crop Tool (C)"),
                            (
                                icons::Icon::Scale,
                                Tool::Scale,
                                "Scale / Transform Tool (Q)",
                            ),
                            (icons::Icon::Blur, Tool::Blur, "Blur Tool"),
                            (icons::Icon::Sharpen, Tool::Sharpen, "Sharpen Tool"),
                            (icons::Icon::Dodge, Tool::Dodge, "Dodge Tool"),
                            (icons::Icon::Burn, Tool::Burn, "Burn Tool"),
                        ] {
                            if crate::canvas::tool_button(ui, ic, app.tool == tool, tip).clicked() {
                                app.set_tool(tool);
                            }
                        }
                    });
                });
            ui.add_space(4.0);
            egui::ScrollArea::vertical()
                .id_salt("image_edit_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 3.0);
                    let active_acc_key = ui.make_persistent_id("img_edit_active_accordion");
                    let accordion =
                        |ui: &mut Ui,
                         id: &str,
                         title: &str,
                         default_open: bool,
                         body: &mut dyn FnMut(&mut Ui)| {
                            let active_opt = ui
                                .ctx()
                                .data(|d| d.get_temp::<Option<String>>(active_acc_key));
                            let open = match &active_opt {
                                Some(Some(cur)) => cur == id,
                                Some(None) => false,
                                None => default_open,
                            };
                            let (hdr_r, hdr_resp) = ui.allocate_exact_size(
                                Vec2::new(ui.available_width().max(120.0), 22.0),
                                Sense::click(),
                            );
                            let hp = ui.painter();
                            hp.rect_filled(
                                hdr_r,
                                2.0,
                                if hdr_resp.hovered() {
                                    p.well
                                } else {
                                    p.panel_alt
                                },
                            );
                            hp.line_segment(
                                [hdr_r.left_bottom(), hdr_r.right_bottom()],
                                Stroke::new(0.8, p.stroke),
                            );
                            hp.text(
                                pos2(hdr_r.left() + 8.0, hdr_r.center().y),
                                Align2::LEFT_CENTER,
                                title,
                                FontId::proportional(11.0),
                                p.text,
                            );
                            hp.text(
                                pos2(hdr_r.right() - 10.0, hdr_r.center().y),
                                Align2::RIGHT_CENTER,
                                if open { "▴" } else { "▾" },
                                FontId::proportional(10.0),
                                p.text_dim,
                            );
                            if hdr_resp.clicked() {
                                let next = if open { None } else { Some(id.to_string()) };
                                ui.ctx().data_mut(|d| d.insert_temp(active_acc_key, next));
                            }
                            if open {
                                egui::Frame::new()
                                    .fill(p.well.gamma_multiply(0.5))
                                    .inner_margin(egui::Margin::symmetric(6, 5))
                                    .show(ui, |ui| body(ui));
                            }
                        };

                    accordion(ui, "transform_tools", "TRANSFORM TOOLS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            for (label, tool) in [
                                ("Scale", Tool::Scale),
                                ("Skew", Tool::Skew),
                                ("Distort", Tool::Distort),
                                ("Crop", Tool::Crop),
                            ] {
                                if ui.selectable_label(app.tool == tool, label).clicked() {
                                    app.set_tool(tool);
                                }
                            }
                        });
                    });

                    accordion(
                        ui,
                        "transform_cmds",
                        "TRANSFORM COMMANDS",
                        true,
                        &mut |ui| {
                            ui.horizontal_wrapped(|ui| {
                                if ui.small_button("Rotate 90° CW").clicked() {
                                    app.rotate_90();
                                }
                                if ui.small_button("Flip Horizontal").clicked() {
                                    app.flip_horizontal();
                                }
                                if ui.small_button("Flip Vertical").clicked() {
                                    app.flip_vertical();
                                }
                                if ui.small_button("Flatten Bitmap").clicked() {
                                    app.flatten_selected_to_bitmap();
                                }
                            });
                        },
                    );

                    accordion(ui, "adjust_colors", "ADJUST COLORS", true, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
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
                    });

                    accordion(ui, "filters", "FILTERS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Blur Pass").clicked() {
                                app.run_bitmap_filter(Tool::Blur);
                            }
                            if ui.small_button("Sharpen Pass").clicked() {
                                app.run_bitmap_filter(Tool::Sharpen);
                            }
                            if ui.small_button("+ Gaussian Blur").clicked() {
                                app.add_live_effect(crate::doc::LiveEffect::GaussianBlur {
                                    radius: 4.0,
                                    enabled: true,
                                });
                            }
                            if ui.small_button("+ Levels").clicked() {
                                app.add_live_effect(crate::doc::LiveEffect::Levels {
                                    black: 0.0,
                                    white: 255.0,
                                    gamma: 1.0,
                                    enabled: true,
                                });
                            }
                        });
                    });

                    accordion(ui, "view_options", "VIEW OPTIONS", false, &mut |ui| {
                        ui.horizontal_wrapped(|ui| {
                            if ui.small_button("Fit All").clicked() {
                                app.fit_in_window();
                            }
                            if ui.small_button("100%").clicked() {
                                app.set_zoom(1.0);
                            }
                            ui.checkbox(&mut app.show_grid, "Grid");
                            ui.checkbox(&mut app.show_rulers, "Rulers");
                        });
                    });
                });
        }
        2 => {
            // Auto Shapes — square CS6 tile grid with centered vector preview icons
            ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
            egui::ScrollArea::vertical()
                .id_salt("auto_shapes_scroll")
                .auto_shrink([false, false])
                .max_height(ui.available_height())
                .show(ui, |ui| {
                    let gap = 4.0;
                    let min_card_w = 68.0;
                    let avail_w = ui.available_width().max(min_card_w);
                    let cols = ((avail_w + gap) / (min_card_w + gap)).floor().max(2.0) as usize;
                    let card_w =
                        ((avail_w - gap * (cols.saturating_sub(1)) as f32) / cols as f32).max(58.0);
                    let card_h = card_w.clamp(58.0, 82.0);
                    let icon_sz = (card_h - 24.0).clamp(24.0, 36.0);
                    for row in AutoShapeKind::ALL.chunks(cols) {
                        ui.horizontal(|ui| {
                            ui.spacing_mut().item_spacing = Vec2::new(gap, gap);
                            for kind in row {
                                let (r, resp) = ui.allocate_exact_size(
                                    Vec2::new(card_w, card_h),
                                    Sense::click_and_drag(),
                                );
                                let label = kind.label();
                                resp.widget_info(|| {
                                    egui::WidgetInfo::labeled(
                                        egui::Role::Button,
                                        true,
                                        format!("Insert {} onto canvas", label),
                                    )
                                });
                                let painter = ui.painter();
                                painter.rect_filled(
                                    r,
                                    3.0,
                                    if resp.hovered() { p.well } else { p.panel_alt },
                                );
                                painter.rect_stroke(
                                    r,
                                    3.0,
                                    Stroke::new(
                                        1.0,
                                        if resp.hovered() { p.accent } else { p.stroke },
                                    ),
                                    egui::StrokeKind::Middle,
                                );
                                let preview_r = Rect::from_center_size(
                                    pos2(r.center().x, r.top() + (card_h - 18.0) * 0.5),
                                    Vec2::splat(icon_sz),
                                );
                                draw_auto_shape_preview(
                                    painter, preview_r, *kind, p.accent, p.text,
                                );
                                let short_label = match kind {
                                    AutoShapeKind::RoundedRect => "Rounded",
                                    AutoShapeKind::BeveledRect => "Beveled",
                                    AutoShapeKind::ChamferRect => "Chamfer",
                                    AutoShapeKind::ArrowLine => "Arrow Line",
                                    AutoShapeKind::ConnectorLine => "Connector",
                                    AutoShapeKind::MeasureTool => "Measure",
                                    AutoShapeKind::Polygon => "Polygon",
                                    AutoShapeKind::Callout => "Callout",
                                    AutoShapeKind::Gear => "Gear",
                                    _ => kind.label(),
                                };
                                painter.text(
                                    pos2(r.center().x, r.bottom() - 9.0),
                                    Align2::CENTER_CENTER,
                                    short_label,
                                    FontId::proportional(11.0),
                                    p.text,
                                );
                                let tip = format!(
                                    "Click to insert {} or drag onto the canvas",
                                    kind.label()
                                );
                                if resp.drag_started() {
                                    ui.ctx().data_mut(|d| {
                                        d.insert_temp(
                                            egui::Id::unique("dragging_auto_shape"),
                                            *kind,
                                        );
                                    });
                                } else if resp.on_hover_text(tip).clicked() {
                                    app.insert_auto_shape(*kind);
                                }
                            }
                        });
                    }
                    ui.add_space(12.0);
                });
        }
        3 => {
            // Document Library & Symbols (responsive, filterable, full actions)
            let filter_id = ui.make_persistent_id("doc_library_filter");
            let mut filter = ui
                .ctx()
                .data(|d| d.get_temp::<String>(filter_id).unwrap_or_default());
            let total_symbols = app.doc().symbols.len();
            let graphic_count = app
                .doc()
                .symbols
                .iter()
                .filter(|s| s.kind.eq_ignore_ascii_case("graphic"))
                .count();
            let button_count = app
                .doc()
                .symbols
                .iter()
                .filter(|s| s.kind.eq_ignore_ascii_case("button"))
                .count();

            // Summary + quick actions header
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(format!(
                        "{total_symbols} symbol{}",
                        if total_symbols == 1 { "" } else { "s" }
                    ))
                    .small()
                    .strong()
                    .color(p.text),
                );
                if total_symbols > 0 {
                    ui.label(
                        RichText::new(format!("({graphic_count} graphic · {button_count} button)"))
                            .small()
                            .color(p.text_dim),
                    );
                }
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    if ui
                        .add_enabled(
                            app.selected.is_some(),
                            egui::Button::new("+ Symbol (F8)").small(),
                        )
                        .on_hover_text("Convert current selection to a reusable Symbol (F8)")
                        .clicked()
                    {
                        app.convert_selection_to_symbol();
                    }
                });
            });

            if total_symbols > 0 {
                ui.add_space(2.0);
                ui.add(
                    egui::TextEdit::singleline(&mut filter)
                        .desired_width(ui.available_width())
                        .hint_text("Filter symbols…"),
                );
                ui.ctx()
                    .data_mut(|d| d.insert_temp(filter_id, filter.clone()));
            }
            ui.separator();

            let needle = filter.trim().to_ascii_lowercase();
            let visible_symbols: Vec<_> = app
                .doc()
                .symbols
                .iter()
                .filter(|s| {
                    needle.is_empty()
                        || s.name.to_ascii_lowercase().contains(&needle)
                        || s.kind.to_ascii_lowercase().contains(&needle)
                })
                .cloned()
                .collect();

            if total_symbols == 0 {
                egui::Frame::new()
                    .fill(p.well.gamma_multiply(0.55))
                    .stroke(Stroke::new(1.0, p.stroke))
                    .corner_radius(3.0)
                    .inner_margin(egui::Margin::symmetric(10, 10))
                    .show(ui, |ui| {
                        ui.set_min_width((ui.available_width() - 4.0).max(120.0));
                        ui.vertical(|ui| {
                            ui.label(
                                RichText::new("Document Library is empty")
                                    .small()
                                    .strong()
                                    .color(p.text),
                            );
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(
                                    "Select any object(s) on the canvas and press F8 to turn them into reusable Graphic, Button, or Animation symbols.",
                                )
                                .small()
                                .color(p.text_dim),
                            );
                            ui.add_space(6.0);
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
                    });
            } else if visible_symbols.is_empty() {
                ui.label(
                    RichText::new("No symbols match the current filter.")
                        .small()
                        .color(p.text_dim),
                );
            } else {
                egui::ScrollArea::vertical()
                    .id_salt("doc_library_scroll")
                    .auto_shrink([false, true])
                    .max_height((ui.available_height() - 4.0).max(96.0))
                    .show(ui, |ui| {
                        for sym in visible_symbols {
                            let sym_id = sym.id;
                            let sym_name = sym.name.clone();
                            egui::Frame::new()
                                .fill(p.panel_alt)
                                .stroke(Stroke::new(1.0, p.stroke))
                                .corner_radius(2.0)
                                .inner_margin(egui::Margin::symmetric(6, 4))
                                .show(ui, |ui| {
                                    ui.horizontal(|ui| {
                                        let lbl_resp = ui.add(
                                            egui::Label::new(
                                                RichText::new(format!("◊ {sym_name}"))
                                                    .small()
                                                    .strong(),
                                            )
                                            .sense(Sense::click()),
                                        );
                                        ui.label(
                                            RichText::new(format!("[{}]", sym.kind))
                                                .small()
                                                .color(p.text_dim),
                                        );
                                        if lbl_resp.double_clicked() {
                                            app.place_symbol_instance(sym_id);
                                        }
                                        lbl_resp.context_menu(|ui| {
                                            if ui.button("Place Instance").clicked() {
                                                app.place_symbol_instance(sym_id);
                                                ui.close();
                                            }
                                            if ui.button("Duplicate Symbol").clicked() {
                                                app.push_undo("Duplicate Symbol");
                                                let mut dup = sym.clone();
                                                let next_id = app
                                                    .doc()
                                                    .symbols
                                                    .iter()
                                                    .map(|s| s.id)
                                                    .max()
                                                    .unwrap_or(0)
                                                    .saturating_add(1);
                                                dup.id = next_id;
                                                dup.name = format!("{} Copy", sym.name);
                                                app.doc_mut().symbols.push(dup);
                                                app.status =
                                                    format!("Duplicated symbol '{}'", sym.name);
                                                ui.close();
                                            }
                                            ui.separator();
                                            if ui.button("Delete Symbol").clicked() {
                                                app.push_undo("Delete Symbol");
                                                app.doc_mut().symbols.retain(|s| s.id != sym_id);
                                                app.status =
                                                    format!("Deleted symbol '{}'", sym.name);
                                                ui.close();
                                            }
                                        });
                                        ui.with_layout(
                                            egui::Layout::right_to_left(egui::Align::Center),
                                            |ui| {
                                                if ui
                                                    .small_button("×")
                                                    .on_hover_text("Delete Symbol")
                                                    .clicked()
                                                {
                                                    app.push_undo("Delete Symbol");
                                                    app.doc_mut()
                                                        .symbols
                                                        .retain(|s| s.id != sym_id);
                                                    app.status =
                                                        format!("Deleted symbol '{sym_name}'");
                                                }
                                                if ui
                                                    .small_button("Dup")
                                                    .on_hover_text("Duplicate Symbol")
                                                    .clicked()
                                                {
                                                    app.push_undo("Duplicate Symbol");
                                                    let mut dup = sym.clone();
                                                    let next_id = app
                                                        .doc()
                                                        .symbols
                                                        .iter()
                                                        .map(|s| s.id)
                                                        .max()
                                                        .unwrap_or(0)
                                                        .saturating_add(1);
                                                    dup.id = next_id;
                                                    dup.name = format!("{sym_name} Copy");
                                                    app.doc_mut().symbols.push(dup);
                                                    app.status =
                                                        format!("Duplicated symbol '{sym_name}'");
                                                }
                                                if ui
                                                    .small_button("Place")
                                                    .on_hover_text("Place Instance on Canvas")
                                                    .clicked()
                                                {
                                                    app.place_symbol_instance(sym_id);
                                                }
                                            },
                                        );
                                    });
                                });
                            ui.add_space(2.0);
                        }
                    });
            }
        }
        _ => {
            // CSS Properties panel (isolated from URL panel links)
            let selected = app.selected_objects();
            if selected.is_empty() {
                ui.label(
                    RichText::new("Select an object to inspect its live CSS3 rules.")
                        .small()
                        .color(p.text_dim),
                );
            } else {
                let generated_css = selected
                    .iter()
                    .map(crate::formats::generate_css_for_object)
                    .collect::<Vec<_>>()
                    .join("\n");
                let generated_html = selected
                    .iter()
                    .map(crate::formats::generate_html_for_object)
                    .collect::<Vec<_>>()
                    .join("\n");
                let draft_id = ui.make_persistent_id("css_props_edit_draft");
                let src_id = ui.make_persistent_id("css_props_last_generated");
                let last_gen: String = ui.ctx().data(|d| d.get_temp(src_id).unwrap_or_default());
                let mut draft: String = ui
                    .ctx()
                    .data(|d| d.get_temp(draft_id))
                    .unwrap_or_else(|| generated_css.clone());
                // Refresh draft automatically when selection or live properties change.
                if last_gen != generated_css {
                    draft = generated_css.clone();
                    ui.ctx().data_mut(|d| {
                        d.insert_temp(src_id, generated_css.clone());
                        d.insert_temp(draft_id, draft.clone());
                    });
                }
                ui.horizontal_wrapped(|ui| {
                    ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                    let title = if selected.len() > 1 {
                        format!("CSS3 · {} objects", selected.len())
                    } else {
                        "CSS3".to_string()
                    };
                    ui.label(RichText::new(title).small().strong().color(p.text_dim));
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("Copy HTML").clicked() {
                            app.ctx.copy_text(generated_html.clone());
                            app.status = "HTML + CSS snippet copied to clipboard".to_string();
                        }
                        if ui.small_button("Copy CSS").clicked() {
                            app.ctx.copy_text(draft.clone());
                            app.status = "CSS properties copied to clipboard".to_string();
                        }
                        if selected.len() == 1 && ui.small_button("Apply").clicked() {
                            let css_to_apply = draft.clone();
                            app.push_undo("Apply CSS Properties");
                            let mut count = 0usize;
                            app.with_selected_mut(|obj| {
                                count = crate::formats::apply_css_declarations_to_object(
                                    obj,
                                    &css_to_apply,
                                );
                            });
                            app.doc_mut().page_mut().sync_state();
                            app.doc_mut().dirty = true;
                            let noun = if count == 1 { "property" } else { "properties" };
                            app.status = format!("Applied {count} CSS {noun}");
                        }
                    });
                });
                egui::ScrollArea::vertical()
                    .id_salt("library_panel_scroll")
                    .max_height((ui.available_height() - 4.0).max(88.0))
                    .show(ui, |ui| {
                        let te = ui.add(
                            egui::TextEdit::multiline(&mut draft)
                                .font(egui::TextStyle::Monospace)
                                .desired_width(f32::INFINITY)
                                .desired_rows(5),
                        );
                        let css_snapshot = draft.clone();
                        let html_snapshot = generated_html.clone();
                        let gen_snapshot = generated_css.clone();
                        let single_sel = selected.len() == 1;
                        let mut reset_draft = false;
                        te.context_menu(|ui| {
                            if ui.button("Copy CSS").clicked() {
                                app.ctx.copy_text(css_snapshot.clone());
                                app.status = "CSS properties copied to clipboard".to_string();
                                ui.close();
                            }
                            if ui.button("Copy HTML").clicked() {
                                app.ctx.copy_text(html_snapshot.clone());
                                app.status = "HTML + CSS snippet copied to clipboard".to_string();
                                ui.close();
                            }
                            if single_sel && ui.button("Apply CSS to Object").clicked() {
                                app.push_undo("Apply CSS Properties");
                                let mut count = 0usize;
                                app.with_selected_mut(|obj| {
                                    count = crate::formats::apply_css_declarations_to_object(
                                        obj,
                                        &css_snapshot,
                                    );
                                });
                                app.doc_mut().page_mut().sync_state();
                                app.doc_mut().dirty = true;
                                let noun = if count == 1 { "property" } else { "properties" };
                                app.status = format!("Applied {count} CSS {noun}");
                                ui.close();
                            }
                            ui.separator();
                            if ui.button("Reset to Object CSS").clicked() {
                                reset_draft = true;
                                ui.close();
                            }
                        });
                        if reset_draft {
                            draft = gen_snapshot;
                            ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
                        } else if te.changed() {
                            ui.ctx().data_mut(|d| d.insert_temp(draft_id, draft));
                        }
                    });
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

    // 1. Top FireCraft Orange Welcome Banner (78px tall, rich ember gradient + accent edge + version pill)
    let title_bar = Rect::from_min_size(panel_rect.left_top(), Vec2::new(width, 78.0));
    let grad_left = Color32::from_rgb(0x7c, 0x2d, 0x12);
    let grad_mid = Color32::from_rgb(0x43, 0x18, 0x08);
    let grad_right = Color32::from_rgb(0x22, 0x14, 0x0e);
    let steps = 32usize;
    for s in 0..steps {
        let t0 = s as f32 / steps as f32;
        let t1 = (s + 1) as f32 / steps as f32;
        let tm = (t0 + t1) * 0.5;
        let col = if tm < 0.5 {
            grad_left.lerp_to_gamma(grad_mid, tm * 2.0)
        } else {
            grad_mid.lerp_to_gamma(grad_right, (tm - 0.5) * 2.0)
        };
        let seg = Rect::from_min_max(
            pos2(title_bar.left() + title_bar.width() * t0, title_bar.top()),
            pos2(
                title_bar.left() + title_bar.width() * t1 + 0.5,
                title_bar.bottom(),
            ),
        );
        painter.rect_filled(seg, 0.0, col);
    }
    // Crisp FireCraft ember-orange bottom accent bar
    painter.rect_filled(
        Rect::from_min_max(
            pos2(title_bar.left(), title_bar.bottom() - 2.5),
            title_bar.right_bottom(),
        ),
        0.0,
        Color32::from_rgb(0xf9, 0x73, 0x16),
    );
    // Subtle diagonal studio texture lines
    for i in 0..24 {
        let x0 = title_bar.left() + 180.0 + i as f32 * 18.0;
        painter.line_segment(
            [
                pos2(x0.min(title_bar.right()), title_bar.top()),
                pos2(
                    (x0 - 38.0).clamp(title_bar.left(), title_bar.right()),
                    title_bar.bottom() - 2.5,
                ),
            ],
            Stroke::new(1.0, Color32::from_rgba_unmultiplied(251, 146, 60, 16)),
        );
    }
    // Version badge pill in top-right (left of close button)
    let ver_pill = Rect::from_min_size(
        pos2(panel_rect.right() - 108.0, title_bar.top() + 9.0),
        Vec2::new(72.0, 18.0),
    );
    painter.rect_filled(
        ver_pill,
        9.0,
        Color32::from_rgba_unmultiplied(249, 115, 22, 42),
    );
    painter.rect_stroke(
        ver_pill,
        9.0,
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(251, 146, 60, 140)),
        egui::StrokeKind::Inside,
    );
    painter.text(
        ver_pill.center(),
        Align2::CENTER_CENTER,
        format!("v{}", env!("CARGO_PKG_VERSION")),
        FontId::proportional(11.0),
        Color32::from_rgb(0xfd, 0xba, 0x74),
    );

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
    // CS6's "Fw" mark is a simple serif wordmark with an inset feel: a dark lower
    // shadow and a light upper edge rather than a flat silhouette.
    let logo_pos = pos2(text_left, title_bar.top() + 27.0);
    painter.text(
        logo_pos + Vec2::new(1.0, 1.0),
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(33.0),
        Color32::from_black_alpha(140),
    );
    painter.text(
        logo_pos - Vec2::new(1.0, 1.0),
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(33.0),
        Color32::from_white_alpha(55),
    );
    painter.text(
        logo_pos,
        Align2::LEFT_CENTER,
        "Fc",
        FontId::proportional(33.0),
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
    close_resp.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, "Close welcome"));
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
        painter.rect_filled(b, 2.0, Color32::from_rgb(0x4a, 0x1e, 0x0a));
        painter.rect_stroke(
            b,
            2.0,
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
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Open {label}"))
        });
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
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Create {label}"))
        });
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
        "Extensions & Plugins Marketplace »",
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
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Extend {label}"))
        });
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
            } else if idx == 1 {
                app.show_command_palette = true;
            } else {
                app.show_bottom_inspector = true;
                app.bottom_collapsed = false;
                app.bottom_tab = 2;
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
        resp.widget_info(|| {
            egui::WidgetInfo::labeled(egui::Role::Button, true, format!("Open {label}"))
        });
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

pub(super) fn draw_auto_shape_preview(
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
        AutoShapeKind::ChamferRect | AutoShapeKind::BeveledRect => {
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
                let a =
                    -std::f32::consts::FRAC_PI_2 + std::f32::consts::TAU * 0.75 * (i as f32 / 14.0);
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
        AutoShapeKind::ArrowLine => {
            let b = rect.shrink(2.0);
            let tip = pos2(b.right(), c.y);
            painter.line_segment([pos2(b.left(), c.y), tip], st);
            painter.line_segment([tip, pos2(tip.x - 5.0, c.y - 4.0)], st);
            painter.line_segment([tip, pos2(tip.x - 5.0, c.y + 4.0)], st);
        }
        AutoShapeKind::ConnectorLine => {
            let b = rect.shrink(2.0);
            painter.add(egui::Shape::line(
                vec![
                    b.left_top(),
                    pos2(c.x, b.top()),
                    pos2(c.x, b.bottom()),
                    b.right_bottom(),
                ],
                st,
            ));
        }
        AutoShapeKind::MeasureTool => {
            let b = rect.shrink(2.0);
            painter.line_segment([pos2(b.left(), c.y), pos2(b.right(), c.y)], st);
            painter.line_segment([pos2(b.left(), c.y - 4.5), pos2(b.left(), c.y + 4.5)], st);
            painter.line_segment([pos2(b.right(), c.y - 4.5), pos2(b.right(), c.y + 4.5)], st);
        }
        AutoShapeKind::Crescent => {
            let mut pts = Vec::with_capacity(20);
            let r = rect.width().min(rect.height()) * 0.42;
            for i in 0..=10 {
                let a = -std::f32::consts::FRAC_PI_2 + (i as f32 / 10.0) * std::f32::consts::PI;
                pts.push(pos2(c.x + a.cos() * r, c.y + a.sin() * r));
            }
            for i in (0..=10).rev() {
                let a = -std::f32::consts::FRAC_PI_2 + (i as f32 / 10.0) * std::f32::consts::PI;
                pts.push(pos2(c.x + a.cos() * r * 0.55 + r * 0.25, c.y + a.sin() * r));
            }
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Heart => {
            let r = rect.width().min(rect.height()) * 0.44;
            let pts: Vec<egui::Pos2> = (0..24)
                .map(|i| {
                    let t = (i as f32 / 24.0) * std::f32::consts::TAU;
                    let x = t.sin().powi(3);
                    let y = -(13.0 * t.cos()
                        - 5.0 * (2.0 * t).cos()
                        - 2.0 * (3.0 * t).cos()
                        - (4.0 * t).cos())
                        / 16.0;
                    pos2(c.x + x * r, c.y + y * r)
                })
                .collect();
            painter.add(egui::Shape::closed_line(pts, st));
        }
        AutoShapeKind::Cube => {
            let b = rect.shrink(2.0);
            let d = 5.0;
            let f =
                Rect::from_min_max(pos2(b.left(), b.top() + d), pos2(b.right() - d, b.bottom()));
            painter.rect_stroke(f, 0.0, st, egui::StrokeKind::Middle);
            painter.line_segment([f.left_top(), pos2(f.left() + d, b.top())], st);
            painter.line_segment([f.right_top(), pos2(b.right(), b.top())], st);
            painter.line_segment([pos2(f.left() + d, b.top()), pos2(b.right(), b.top())], st);
            painter.line_segment(
                [pos2(b.right(), b.top()), pos2(b.right(), f.bottom() - d)],
                st,
            );
            painter.line_segment([f.right_bottom(), pos2(b.right(), f.bottom() - d)], st);
        }
        AutoShapeKind::Cylinder => {
            let b = rect.shrink(2.5);
            let r = b.width() * 0.45;
            painter.rect_stroke(
                Rect::from_min_max(
                    pos2(c.x - r, b.top() + 3.0),
                    pos2(c.x + r, b.bottom() - 3.0),
                ),
                3.0,
                st,
                egui::StrokeKind::Middle,
            );
            painter.line_segment(
                [pos2(c.x - r, b.top() + 6.0), pos2(c.x + r, b.top() + 6.0)],
                st,
            );
        }
        AutoShapeKind::Frame => {
            let b = rect.shrink(1.5);
            painter.rect_stroke(b, 0.0, st, egui::StrokeKind::Middle);
            painter.rect_stroke(b.shrink(4.5), 0.0, st, egui::StrokeKind::Middle);
        }
        AutoShapeKind::Pinwheel => {
            let r = rect.width().min(rect.height()) * 0.42;
            for i in 0..6 {
                let a = (i as f32 / 6.0) * std::f32::consts::TAU;
                painter.line_segment([c, pos2(c.x + a.cos() * r, c.y + a.sin() * r)], st);
            }
        }
        AutoShapeKind::Wave => {
            let b = rect.shrink(2.0);
            let pts: Vec<egui::Pos2> = (0..18)
                .map(|i| {
                    let f = i as f32 / 17.0;
                    pos2(
                        b.left() + f * b.width(),
                        c.y + (f * 2.0 * std::f32::consts::TAU).sin() * (b.height() * 0.35),
                    )
                })
                .collect();
            painter.add(egui::Shape::line(pts, st));
        }
        AutoShapeKind::Thinking => {
            let r = rect.width().min(rect.height()) * 0.32;
            painter.circle_stroke(pos2(c.x, c.y - 1.5), r, st);
            painter.circle_filled(pos2(c.x - 5.0, rect.bottom() - 3.5), 1.8, stroke);
            painter.circle_filled(pos2(c.x - 8.0, rect.bottom() - 1.5), 1.2, stroke);
        }
        AutoShapeKind::Clock => {
            let r = rect.width().min(rect.height()) * 0.42;
            painter.circle_stroke(c, r, st);
            painter.line_segment([c, pos2(c.x, c.y - r * 0.65)], st);
            painter.line_segment([c, pos2(c.x + r * 0.48, c.y)], st);
        }
        AutoShapeKind::Ruler => {
            let b = rect.shrink2(Vec2::new(1.5, 5.0));
            painter.rect_stroke(b, 0.0, st, egui::StrokeKind::Middle);
            for i in 1..5 {
                let tx = b.left() + b.width() * (i as f32 / 5.0);
                painter.line_segment([pos2(tx, b.top()), pos2(tx, b.top() + 4.5)], st);
            }
        }
    }
}

#[cfg(test)]
#[path = "bodies_tests.rs"]
mod body_render_tests;
