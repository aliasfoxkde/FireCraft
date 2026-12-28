//! Document-level Properties Inspector shown when nothing is selected.

use super::*;

pub(super) fn draw_document_inspector(ui: &mut Ui, app: &mut FireCraft, p: crate::theme::Palette) {
    // Document-level Properties Inspector when nothing is selected (exact CS6 layout from screenshot)
    ui.horizontal(|ui| {
        let (doc_thumb, _) = ui.allocate_exact_size(Vec2::new(30.0, 38.0), Sense::hover());
        ui.painter()
            .rect_filled(doc_thumb, 0.0, app.doc().page().bg_color);
        ui.painter().rect_stroke(
            doc_thumb,
            0.0,
            Stroke::new(1.0, p.stroke),
            egui::StrokeKind::Middle,
        );
        ui.vertical(|ui| {
            ui.label(RichText::new("Document").small().strong().color(p.accent));
            ui.label(RichText::new(&app.doc().name).small().color(p.text_dim));
        });
        ui.separator();
        ui.vertical(|ui| {
            ui.spacing_mut().item_spacing = Vec2::new(6.0, 3.0);
            let label_w = 48.0;
            let combo_w = (ui.available_width() - label_w - 12.0).clamp(160.0, 360.0);
            ui.horizontal(|ui| {
                ui.add_sized(
                    [label_w, 18.0],
                    egui::Label::new(RichText::new("Canvas:").small().color(p.text_dim)),
                );
                let mut bg_c = app.doc().page().bg_color;
                let mut opaque_bg = !app.doc().page().transparent_bg;
                if cs6_color_button(
                    ui,
                    "prop_canvas_bg_swatch",
                    p,
                    &mut bg_c,
                    Some(&mut opaque_bg),
                ) {
                    let page = app.doc_mut().page_mut();
                    page.bg_color = bg_c;
                    page.transparent_bg = !opaque_bg;
                }
                if ui.button("Canvas Size…").clicked() {
                    app.open_canvas_size_dialog();
                }
                if ui.button("Image Size…").clicked() {
                    app.open_image_size_dialog();
                }
                if ui.button("Fit Canvas").clicked() {
                    app.fit_canvas_to_contents();
                }
            });
            ui.horizontal(|ui| {
                ui.add_sized(
                    [label_w, 18.0],
                    egui::Label::new(RichText::new("Export:").small().color(p.text_dim)),
                );
                egui::ComboBox::from_id_salt("inspector_export_format_combo")
                    .width(combo_w)
                    .selected_text(app.doc().optimize.format.as_str())
                    .show_ui(ui, |ui| {
                        for fmt in [
                            "PNG 32", "PNG 24", "PNG 8", "JPEG", "GIF", "WebP", "SVG", "AVIF",
                        ] {
                            let active = app.doc().optimize.format == fmt;
                            if ui.selectable_label(active, fmt).clicked() {
                                app.doc_mut().optimize.format = fmt.to_string();
                                app.status = format!("Export format set to {fmt}");
                            }
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.add_sized(
                    [label_w, 18.0],
                    egui::Label::new(RichText::new("State:").small().color(p.text_dim)),
                );
                let state_count = app.doc().page().states.len().max(1);
                let cur_state = app.doc().page().current_state.min(state_count - 1);
                let cur_state_name = app
                    .doc()
                    .page()
                    .states
                    .get(cur_state)
                    .map(|s| s.name.clone())
                    .unwrap_or_else(|| format!("State {}", cur_state + 1));
                egui::ComboBox::from_id_salt("inspector_state_combo")
                    .width(combo_w)
                    .selected_text(cur_state_name)
                    .show_ui(ui, |ui| {
                        for si in 0..state_count {
                            let sname = app
                                .doc()
                                .page()
                                .states
                                .get(si)
                                .map(|s| s.name.clone())
                                .unwrap_or_else(|| format!("State {}", si + 1));
                            if ui.selectable_label(cur_state == si, sname).clicked() {
                                app.doc_mut().page_mut().select_state(si);
                                app.clear_selection();
                            }
                        }
                        ui.separator();
                        if ui.button("+ Add State").clicked() {
                            app.add_state();
                            ui.close();
                        }
                    });
            });
            ui.horizontal(|ui| {
                ui.add_space(label_w + 6.0);
                let pg_count = app.doc().pages.len();
                let layer_count = app.doc().page().layers.len();
                ui.label(
                    RichText::new(format!(
                        "{:.0}×{:.0} px @ {} dpi  ·  {} {}  ·  {} {}",
                        app.doc().page().width,
                        app.doc().page().height,
                        app.doc().dpi,
                        pg_count,
                        if pg_count == 1 { "page" } else { "pages" },
                        layer_count,
                        if layer_count == 1 { "layer" } else { "layers" }
                    ))
                    .small()
                    .color(p.text_dim),
                );
            });
        });
        ui.separator();
        if matches!(
            app.tool,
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
                | Tool::ReshapeArea
        ) {
            ui.vertical(|ui| {
                ui.horizontal(|ui| {
                    let size_label = match app.tool {
                        Tool::Eraser => "Eraser Size:",
                        Tool::Stamp => "Stamp Size:",
                        Tool::Freeform | Tool::ReshapeArea => "Tool Size:",
                        _ => "Brush Size:",
                    };
                    ui.label(RichText::new(size_label).small().color(p.text_dim));
                    ui.add(egui::Slider::new(&mut app.brush_size, 1.0..=64.0).suffix(" px"));
                });
                if matches!(app.tool, Tool::Freeform | Tool::ReshapeArea) {
                    draw_freeform_tool_controls(ui, app, p, false);
                }
                if matches!(
                    app.tool,
                    Tool::Brush | Tool::Eraser | Tool::Stamp | Tool::Smudge
                ) {
                    let feather = if app.tool == Tool::Eraser {
                        &mut app.eraser_feather
                    } else {
                        &mut app.brush_feather
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Feather:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(feather, 0.0..=1.0)
                                .custom_formatter(|value, _| format!("{:.0}%", value * 100.0))
                                .custom_parser(|text| {
                                    text.trim_end_matches('%')
                                        .parse::<f64>()
                                        .ok()
                                        .map(|value| value / 100.0)
                                }),
                        );
                    });
                }
                if app.tool == Tool::Brush {
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Opacity:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.brush_opacity, 0.05..=1.0)
                                .custom_formatter(|value, _| format!("{:.0}%", value * 100.0))
                                .custom_parser(|text| {
                                    text.trim_end_matches('%')
                                        .parse::<f64>()
                                        .ok()
                                        .map(|value| value / 100.0)
                                }),
                        );
                        ui.label(RichText::new("Flow:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.brush_flow, 0.05..=1.0)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                .custom_parser(|t| {
                                    t.trim_end_matches('%')
                                        .parse::<f64>()
                                        .ok()
                                        .map(|v| v / 100.0)
                                }),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(4.0, 2.0);
                        ui.label(RichText::new("Spacing:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.brush_spacing, 0.05..=2.0)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                .custom_parser(|t| {
                                    t.trim_end_matches('%')
                                        .parse::<f64>()
                                        .ok()
                                        .map(|v| v / 100.0)
                                }),
                        );
                        ui.label(RichText::new("Scatter:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.brush_scatter, 0.0..=2.0)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                .custom_parser(|t| {
                                    t.trim_end_matches('%')
                                        .parse::<f64>()
                                        .ok()
                                        .map(|v| v / 100.0)
                                }),
                        );
                        ui.label(RichText::new("Angle:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.brush_angle_deg, 0.0..=360.0).suffix("°"),
                        );
                        ui.label(RichText::new("Roundness:").small().color(p.text_dim));
                        ui.add(
                            egui::Slider::new(&mut app.brush_roundness, 0.1..=1.0)
                                .custom_formatter(|v, _| format!("{:.0}%", v * 100.0))
                                .custom_parser(|t| {
                                    t.trim_end_matches('%')
                                        .parse::<f64>()
                                        .ok()
                                        .map(|v| v / 100.0)
                                }),
                        );
                    });
                    ui.horizontal_wrapped(|ui| {
                        ui.spacing_mut().item_spacing = Vec2::new(3.0, 2.0);
                        ui.label(RichText::new("Preset:").small().color(p.text_dim));
                        for (name, size, feather, op, flow, spacing, scatter, angle, round) in [
                            ("Soft Round", 20.0, 0.55, 1.0, 0.85, 0.18, 0.0, 0.0, 1.0),
                            ("Hard Ink", 8.0, 0.0, 1.0, 1.0, 0.10, 0.0, 0.0, 1.0),
                            ("Calligraphy", 18.0, 0.05, 1.0, 0.95, 0.08, 0.0, 42.0, 0.25),
                            ("Charcoal", 22.0, 0.45, 0.9, 0.45, 0.22, 0.65, 15.0, 0.6),
                            ("Airbrush", 42.0, 0.95, 0.75, 0.18, 0.12, 0.35, 0.0, 1.0),
                        ] {
                            let active = app.brush_preset_name == name;
                            if ui
                                .selectable_label(active, RichText::new(name).small())
                                .clicked()
                            {
                                app.brush_preset_name = name.to_string();
                                app.brush_size = size;
                                app.brush_feather = feather;
                                app.brush_opacity = op;
                                app.brush_flow = flow;
                                app.brush_spacing = spacing;
                                app.brush_scatter = scatter;
                                app.brush_angle_deg = angle;
                                app.brush_roundness = round;
                                app.status = format!("Brush preset: {name}");
                            }
                        }
                    });
                }
                if matches!(
                    app.tool,
                    Tool::Brush
                        | Tool::Eraser
                        | Tool::Smudge
                        | Tool::Blur
                        | Tool::Sharpen
                        | Tool::Dodge
                        | Tool::Burn
                ) {
                    let shape = if app.tool == Tool::Eraser {
                        &mut app.eraser_shape
                    } else {
                        &mut app.brush_shape
                    };
                    ui.horizontal(|ui| {
                        ui.label(RichText::new("Tip Shape:").small().color(p.text_dim));
                        ui.selectable_value(shape, crate::app::BrushShape::Round, "Round");
                        ui.selectable_value(shape, crate::app::BrushShape::Square, "Square");
                    });
                }
                if app.tool == Tool::Stamp {
                    let hint = if let Some(src) = app.stamp_source {
                        format!(
                            "Source: ({:.0}, {:.0}) — Alt+Click to resample",
                            src.x, src.y
                        )
                    } else {
                        "Alt+Click on a bitmap to set clone source".to_string()
                    };
                    ui.label(RichText::new(hint).small().color(p.text_dim));
                }
            });
        }
    });
}
