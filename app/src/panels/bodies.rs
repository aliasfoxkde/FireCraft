//! Panel render bodies. Each public function renders one registered panel; the
//! `PANELS` descriptor table in `panels/mod.rs` is the only caller that matters.

mod library;
pub(super) use library::library_panel;

#[path = "bodies/start.rs"]
mod start;
pub use start::start_panel;
pub(super) use start::{
    auto_shapes_tab, css_properties_tab, document_library_tab, draw_auto_shape_preview,
    image_editing_tab, layers_tab, pages_tab, special_chars_tab, states_tab,
};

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

pub(super) fn path_icon_btn(
    ui: &mut Ui,
    palette: crate::theme::Palette,
    icon: icons::PathIcon,
    enabled: bool,
    tooltip: &str,
) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(24.0, 22.0), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, enabled, tooltip));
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

    ui.add_space(2.0);
    // Align row: [Left, Center H, Right]   [Top, Center V, Bottom]
    ui.label(RichText::new("Align:").small().color(p.text_dim));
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
        ui.add_space(16.0);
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

    ui.add_space(3.0);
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
        ui.add_space(16.0);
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

    ui.add_space(3.0);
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
            app.remove_selected_feather();
        }
        path_icon_btn(
            ui,
            p,
            icons::PathIcon::AntiAlias,
            false,
            "Anti-Alias Edge (always on)",
        );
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
            "Snap to Pixel",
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
            app.convert_selected_path_points_to_corner();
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
            app.convert_selected_path_points_to_smooth();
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
            app.fillet_selected_path_points(10.0);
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
            app.chamfer_selected_path_points(10.0);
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
            app.combine_paths_op("join");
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
            app.extend_selected_path();
        }
        if path_icon_btn(ui, p, icons::PathIcon::SharpApex, has_sel, "Sharpen Corner").clicked()
            && has_sel
        {
            app.convert_selected_path_points_to_corner();
        }
    });

    // 4. Select Points (5 icons + CS6 point-chain visual indicator)
    ui.label(RichText::new("Select Points:").small().color(p.text_dim));
    ui.horizontal(|ui| {
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::InversePoints,
            has_sel,
            "Inverse Point Selection (Subselect Tool)",
        )
        .clicked()
            && has_sel
        {
            app.invert_path_point_selection();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::SelectAllPoints,
            has_sel,
            "Select All Points on Path",
        )
        .clicked()
            && has_sel
        {
            app.select_all_path_points();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::FirstPoint,
            has_sel,
            "Select First Point on Contour",
        )
        .clicked()
            && has_sel
        {
            app.select_first_path_point();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::PrevPoint,
            has_sel,
            "Select Previous Point on Contour",
        )
        .clicked()
            && has_sel
        {
            app.select_previous_path_point();
        }
        if path_icon_btn(
            ui,
            p,
            icons::PathIcon::NextPoint,
            has_sel,
            "Select Next Point on Contour",
        )
        .clicked()
            && has_sel
        {
            app.select_next_path_point();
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


#[cfg(test)]
#[path = "bodies_tests.rs"]
mod body_render_tests;
